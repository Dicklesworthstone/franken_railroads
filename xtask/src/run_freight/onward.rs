//! Execute selected original and recovered connections on physical onward trains.
//! The finite schedule is compiled privately. Only committed physical prefixes
//! and already issued itinerary revisions enter the observer report.
use super::*;

mod continuation;
mod dispatch;
mod journey;
use crate::run_physical::source;
use frr_core::{
    key::RailroadId,
    quantity::{DurationMs, Kg, Mm},
};
use frr_gen::{
    movement::{
        admission::RouteCalendar,
        corridor::Passage,
        freight::{FreightTrain, schedule_freight_route},
    },
    performance::{Makeup, RailCondition, ShortlinePerformance, VehicleClass},
};
use frr_kernel::{
    boarding::{BoardingInput, BoardingRow, ReadinessCause, ReadinessOrder, ScheduledReadiness},
    entity::{CarLocation, Consist},
    movement::{
        DepartureConsist, MovementReplay, MovementScript, MovementStage, ReplayGuards,
        ReplayOptions, RunStep, TrainCrewAssignment, TrainRun,
        connection::{TrainServiceBinding, YardAnchorBinding},
        dispatch::{DispatchRequest, ParkedTrain, compile_dispatch},
        execution::{ExecutionInput, ExecutionStatus, observe_execution},
    },
    terminal::{TerminalJob, TerminalReplay, TerminalSpec},
};
use frr_plan::check::{connections::Boarding, itinerary::CarryingLeg};

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Service {
    train: u64,
    movement: String,
    service_day: i32,
    /// Genuine cars already in the initial parked consist, before transfers.
    cars: Vec<u64>,
    locomotives: u32,
    powered: u32,
    locomotive_length_mm: u64,
    speed_limit_mm_s: u32,
    notch: u8,
    rail: Rail,
    ruling_grade_ppm: i32,
    #[serde(default)]
    departure_delay_ms: u64,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Rail {
    Dry,
    Wet,
    LowAdhesion,
}
impl From<Rail> for RailCondition {
    fn from(value: Rail) -> Self {
        match value {
            Rail::Dry => Self::Dry,
            Rail::Wet => Self::Wet,
            Rail::LowAdhesion => Self::LowAdhesion,
        }
    }
}

impl Service {
    pub(super) fn train(&self) -> Result<EntityKey, String> {
        physical::key(2, self.train)
    }
    pub(super) fn movement<'a>(&self, dated: &'a DatedGraph) -> Result<&'a CarryingLeg, String> {
        dated
            .labels
            .iter()
            .enumerate()
            .find_map(|(i, name)| {
                (name == &self.movement
                    && dated.movements[i].board.run().date.get() == self.service_day)
                    .then_some(&dated.movements[i])
            })
            .ok_or_else(|| {
                format!(
                    "unknown onward movement {:?} on day {}",
                    self.movement, self.service_day
                )
            })
    }
    fn binding(&self, dated: &DatedGraph) -> Result<TrainServiceBinding, String> {
        let movement = self.movement(dated)?;
        Ok(TrainServiceBinding {
            train: self.train()?,
            run: movement.board.run(),
            board_at_stop: movement.board.stop(),
            set_out_at_stop: movement.set_out.stop(),
        })
    }
}

/// Establish initial parked consists from explicitly supplied, conserved cars.
/// No car is invented to stand in for an empty locomotive-only train.
pub(super) fn park(
    source: &mut source::Source,
    services: &[Service],
    dated: &DatedGraph,
) -> Result<(), String> {
    let owner = RailroadId::new_checked(1);
    let mut segments = BTreeSet::new();
    for service in services {
        if service.train <= 2 {
            return Err("onward train identities must be greater than 2".into());
        }
        let binding = service.binding(dated)?;
        if !segments.insert((binding.run, binding.board_at_stop, binding.set_out_at_stop)) {
            return Err("a dated carrying segment has multiple onward physical trains".into());
        }
        if service.movement(dated)?.carrier != owner {
            return Err(
                "onward physical services currently require the declared synthetic owner carrier 1"
                    .into(),
            );
        }
        source
            .script
            .roster
            .assemble(
                Consist {
                    train: binding.train,
                    cars: service
                        .cars
                        .iter()
                        .map(|&id| physical::key(3, id))
                        .collect::<Result<_, _>>()?,
                },
                owner,
            )
            .map_err(|e| format!("initial parked onward consist: {e}"))?;
    }
    Ok(())
}

struct Selection {
    trip: CheckedTrip,
    leg: usize,
    service: TrainServiceBinding,
    activated: Tick,
    recovery: bool,
    observable_from: Tick,
}

struct DepartureTiming {
    train: EntityKey,
    run: frr_core::service::ServiceRun,
    requested: Tick,
    admitted: Tick,
    holds: Vec<DepartureHold>,
}

#[derive(Clone, Copy)]
enum HoldCause {
    Power,
    Traffic,
    Crew,
}

struct DepartureHold {
    from: Tick,
    to: Tick,
    cause: HoldCause,
}

impl DepartureTiming {
    /// Attribute only the elapsed part of each hold, never its future end.
    fn observed_wait(&self, until: Tick) -> (i128, i128, i128) {
        let mut power = 0;
        let mut traffic = 0;
        let mut crew = 0;
        for hold in &self.holds {
            let elapsed =
                (i128::from(until.min(hold.to).get()) - i128::from(hold.from.get())).max(0);
            match hold.cause {
                HoldCause::Power => power += elapsed,
                HoldCause::Traffic => traffic += elapsed,
                HoldCause::Crew => crew += elapsed,
            }
        }
        (power, traffic, crew)
    }

    fn hold_status(&self, until: Tick) -> &'static str {
        match self
            .holds
            .iter()
            .find(|hold| hold.from <= until && until < hold.to)
            .map(|hold| hold.cause)
        {
            Some(HoldCause::Power) => "held_for_power",
            Some(HoldCause::Crew) => "held_for_crew",
            _ => "held_for_traffic",
        }
    }
}

pub(super) struct Prepared {
    script: MovementScript,
    options: ReplayOptions,
    guards: ReplayGuards,
    named_crews: Option<Vec<TrainCrewAssignment>>,
    requested_departures: BTreeMap<EntityKey, Tick>,
    recovery_input: BoardingInput,
    recovery_causes: Vec<ReadinessCause>,
    selections: Vec<Selection>,
    yards: Vec<YardAnchorBinding>,
    onward_trains: BTreeSet<EntityKey>,
    moves: Vec<frr_kernel::movement::ScheduledSwitch>,
    dispatch_binding: Digest,
    departure_timings: Vec<DepartureTiming>,
    covered_itineraries: Vec<(Digest, Tick)>,
    terminal: Option<TerminalWork>,
}

struct TerminalWork {
    source: MovementReplay,
    terminals: Vec<TerminalSpec>,
    jobs: Vec<TerminalJob>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Saved {
    movement: Vec<u8>,
    movement_digest: Digest,
    recovery_boarding: Vec<u8>,
    recovery_boarding_digest: Digest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    terminal: Option<SavedTerminal>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedTerminal {
    bytes: Vec<u8>,
    digest: Digest,
}

pub(super) struct View {
    pub saved: Saved,
    pub report: Value,
    pub pending: usize,
    pub made: usize,
    pub missed: usize,
    /// Issued itineraries with physical final-leg coverage. A missing event
    /// means that no qualifying terminal arrival has committed by the horizon.
    pub final_legs: BTreeMap<Digest, Option<frr_kernel::EventKey>>,
}

fn preserve_work(previous: &TerminalReplay, next: &TerminalReplay) -> Result<(), String> {
    for completion in previous.completions() {
        if next.completion(completion.arrival.car, completion.arrival.train) != Some(completion) {
            return Err("onward stage changed an earlier terminal work completion".into());
        }
    }
    Ok(())
}

fn tick_after(at: Tick) -> Result<Tick, String> {
    at.checked_add(DurationMs::new(1))
        .map_err(|e| e.to_string())
}

fn segment(movement: &CarryingLeg) -> (frr_core::service::ServiceRun, u16, u16) {
    (
        movement.board.run(),
        movement.board.stop(),
        movement.set_out.stop(),
    )
}

fn retime_power(
    mut duty: frr_plan::power::PowerDuty,
    start: Tick,
) -> Result<frr_plan::power::PowerDuty, String> {
    let duration =
        u64::try_from(i128::from(duty.occupied.end.get()) - i128::from(duty.occupied.start.get()))
            .map_err(|_| "onward power duty has invalid duration")?;
    duty.occupied.start = start;
    duty.occupied.end = start
        .checked_add(DurationMs::new(duration))
        .map_err(|e| format!("onward power timing: {e}"))?;
    Ok(duty)
}

/// Alternate between the next complete power window and the next clear path.
/// Every retry strictly advances time to a resource boundary; neither calendar
/// is spent until both admit the same complete movement. In particular, a
/// traffic delay may invalidate a power gap before a later fixed incoming duty.
fn preview_departure(
    calendar: &RouteCalendar,
    power: Option<&super::power::Dispatch>,
    train: EntityKey,
    carrier: RailroadId,
    passages: &[Passage],
    requested: Tick,
) -> Result<
    (
        frr_gen::movement::admission::RouteAdmission,
        Vec<DepartureHold>,
    ),
    String,
> {
    let mut holds = Vec::new();
    let Some(power) = power else {
        let admitted = calendar
            .preview(passages, requested)
            .map_err(|e| format!("onward route admission: {e}"))?;
        if admitted.departure > requested {
            holds.push(DepartureHold {
                from: requested,
                to: admitted.departure,
                cause: HoldCause::Traffic,
            });
        }
        return Ok((admitted, holds));
    };
    let template = power.duty(train, carrier, passages)?;
    let mut candidate = requested;
    loop {
        let power_ready = power.earliest(&retime_power(template, candidate)?)?;
        if power_ready > candidate {
            holds.push(DepartureHold {
                from: candidate,
                to: power_ready,
                cause: HoldCause::Power,
            });
        }
        let admitted = calendar
            .preview(passages, power_ready)
            .map_err(|e| format!("onward route admission: {e}"))?;
        if admitted.departure > power_ready {
            holds.push(DepartureHold {
                from: power_ready,
                to: admitted.departure,
                cause: HoldCause::Traffic,
            });
        }
        let actual = power.duty(train, carrier, &admitted.passages)?;
        if power.earliest(&actual)? > admitted.departure {
            candidate = admitted.departure;
            continue;
        }
        return Ok((admitted, holds));
    }
}

/// An unissued call may retry on its declared finite grid. Each trial first
/// resolves the complete power/traffic timing, then checks the whole crew duty
/// from that trial's call basis through securement and handover. Failed trials
/// consume no track, locomotive or employee reservations.
fn admit_departure(
    calendar: &mut RouteCalendar,
    mut power: Option<&mut super::power::Dispatch>,
    mut crews: Option<&mut super::crews::Dispatch>,
    train: EntityKey,
    carrier: RailroadId,
    passages: &[Passage],
    requested: Tick,
) -> Result<
    (
        frr_gen::movement::admission::RouteAdmission,
        Vec<DepartureHold>,
    ),
    String,
> {
    let candidates = match crews.as_deref() {
        Some(crews) => crews.candidates(requested)?,
        None => vec![requested],
    };
    for basis in candidates {
        let (admitted, mut holds) =
            preview_departure(calendar, power.as_deref(), train, carrier, passages, basis)?;
        let assignment = if let Some(crews) = crews.as_deref() {
            let Some(assignment) = crews.preview(train, basis, &admitted.passages)? else {
                continue;
            };
            Some(assignment)
        } else {
            None
        };
        if basis > requested {
            holds.insert(
                0,
                DepartureHold {
                    from: requested,
                    to: basis,
                    cause: HoldCause::Crew,
                },
            );
        }
        if let (Some(crews), Some(assignment)) = (crews.as_deref_mut(), assignment) {
            crews.reserve(train, assignment)?;
        }
        if let Some(power) = power.as_deref_mut() {
            let duty = power.duty(train, carrier, &admitted.passages)?;
            power.reserve(duty)?;
        }
        calendar
            .reserve(&admitted.passages)
            .map_err(|e| format!("onward joint route reservation: {e}"))?;
        return Ok((admitted, holds));
    }
    Err(format!(
        "freight crew retry policy exhausted for train {}: no complete eligible crew without displacing a committed duty",
        train.serial(),
    ))
}

pub(super) fn prepare(
    physical: &physical::Prepared,
    initial: &input::Prepared,
    original: &BoardingReplay,
    planning: &FreightSession,
    dated: &DatedGraph,
    digest: Digest,
) -> Result<Option<Prepared>, String> {
    if physical.onward.is_empty() {
        return Ok(None);
    }
    let mut bindings = BTreeMap::new();
    let mut parked = Vec::new();
    for service in &physical.onward {
        let movement = service.movement(dated)?;
        let binding = service.binding(dated)?;
        bindings.insert(segment(movement), binding);
        parked.push(ParkedTrain {
            train: binding.train,
            yard: movement.from,
            custodian: movement.carrier,
        });
    }
    let binding_for = |trip: &CheckedTrip, leg: usize| -> Result<TrainServiceBinding, String> {
        let witness = trip
            .witnesses
            .get(leg)
            .ok_or("onward itinerary witness is missing")?;
        bindings
            .get(&segment(&dated.movements[witness.movement]))
            .copied()
            .ok_or_else(|| {
                format!(
                    "car {} has no onward physical service for its selected leg",
                    trip.trip.car.serial()
                )
            })
    };
    let mut selections = Vec::new();
    let mut recovery_input = BoardingInput {
        input: digest,
        epoch: physical.full.epoch(),
        rows: Vec::new(),
        readiness: Vec::new(),
    };
    let mut recovery_causes = Vec::new();
    for attempt in &initial.attempts {
        selections.push(Selection {
            trip: attempt.trip.clone(),
            leg: attempt.leg,
            service: binding_for(&attempt.trip, attempt.leg)?,
            activated: attempt.trip.trip.built_at,
            recovery: false,
            observable_from: attempt.trip.trip.built_at,
        });
        let active = planning
            .book()
            .active(attempt.car)
            .ok_or("onward car lost its active itinerary")?;
        if active.receipt.itinerary == attempt.trip.receipt.itinerary {
            continue;
        }
        let (activated, opening) = planning
            .decisions()
            .iter()
            .find_map(|decision| {
                if let SessionDecision::Report { at, decision } = decision
                    && let RecoveryOutcome::Replaced {
                        trip,
                        opening_transfer,
                        ..
                    } = &decision.outcome
                    && trip.receipt.itinerary == active.receipt.itinerary
                {
                    Some((*at, *opening_transfer))
                } else {
                    None
                }
            })
            .ok_or("replacement has no delivered planning decision")?;
        let movement = &dated.movements[active.witnesses[0].movement];
        let boarding = Boarding {
            run: movement.board.run(),
            stop: movement.board.stop(),
            block: movement.block,
        };
        let mut ready = attempt.ready.max(tick_after(activated)?);
        if let Some(index) = opening {
            let transfer = dated
                .transfers
                .get(index)
                .ok_or("replacement opening transfer is missing")?;
            if transfer.outbound != active.witnesses[0].movement {
                return Err(
                    "replacement opening transfer differs from the selected movement".into(),
                );
            }
            ready = ready.max(
                attempt
                    .arrived
                    .checked_add(transfer.standard)
                    .map_err(|e| e.to_string())?,
            );
            if let Some(handoff) = transfer.handoff {
                ready = ready.max(handoff.eligible_at);
            }
        }
        if let Some(row) = recovery_input
            .rows
            .iter_mut()
            .find(|row| row.boarding() == boarding)
        {
            if row.stop != movement.board {
                return Err("conflicting replacement boarding rows".into());
            }
            row.cars.push(attempt.car);
        } else {
            recovery_input.rows.push(BoardingRow {
                stop: movement.board.clone(),
                block: movement.block,
                cars: vec![attempt.car],
                superseded_at: None,
            });
        }
        recovery_input.readiness.push(ScheduledReadiness {
            boarding,
            car: attempt.car,
            at: ready,
            order: ReadinessOrder::BeforeClose,
        });
        let cause = initial
            .causes
            .iter()
            .find(|cause| cause.car == attempt.car && cause.boarding == attempt.boarding)
            .ok_or("physical replacement has no authenticated work completion")?;
        recovery_causes.push(ReadinessCause {
            boarding,
            car: attempt.car,
            committed_by: cause.committed_by,
        });
        selections.push(Selection {
            trip: active.clone(),
            leg: 0,
            service: binding_for(active, 0)?,
            activated,
            recovery: true,
            observable_from: activated,
        });
    }
    let journey = journey::Journey::new(physical, &selections, dated)?;
    continuation::seed(&journey, &mut recovery_input, dated)?;
    let mut recovery = BoardingReplay::with_causes(recovery_input.clone(), recovery_causes.clone())
        .map_err(|e| format!("recovery boarding inputs: {e}"))?;
    recovery
        .run(u64::MAX)
        .map_err(|e| format!("recovery boarding execution: {e}"))?;
    let mut builder = dispatch::Builder::new(physical, dated, digest)?;
    let mut full = builder.replay()?;
    let mut work = physical.work.clone();
    let mut work_jobs = physical.jobs.clone();
    let mut root_requests = Vec::new();
    for attempt in &initial.attempts {
        let index = selections
            .iter()
            .rposition(|row| row.trip.trip.car == attempt.car)
            .ok_or("onward selection missing")?;
        let previous = attempt
            .leg
            .checked_sub(1)
            .ok_or("onward transfer requires a physical inbound leg")?;
        let incoming = &dated.movements[attempt.trip.witnesses[previous].movement];
        let inbound = physical
            .bindings
            .get(&segment(incoming))
            .ok_or("onward inbound physical binding is absent")?
            .train;
        root_requests.push((index, inbound));
    }
    for (layer, services) in journey.layers.iter().enumerate() {
        let transfers = if layer == 0 {
            std::mem::take(&mut root_requests)
        } else {
            let used = selections
                .iter()
                .filter(|selected| selected.recovery)
                .map(|selected| {
                    let movement = &dated.movements[selected.trip.witnesses[selected.leg].movement];
                    (
                        Boarding {
                            run: movement.board.run(),
                            stop: movement.board.stop(),
                            block: movement.block,
                        },
                        selected.trip.trip.car,
                    )
                })
                .collect::<Vec<_>>();
            let transfers = continuation::prepare(
                layer,
                &journey,
                physical,
                &full,
                &work,
                original,
                &recovery,
                &mut selections,
                &mut recovery_input,
                &mut recovery_causes,
                dated,
            )?;
            let mut next =
                BoardingReplay::with_causes(recovery_input.clone(), recovery_causes.clone())
                    .map_err(|e| format!("onward continuation boarding inputs: {e}"))?;
            next.run(u64::MAX)
                .map_err(|e| format!("onward continuation boarding execution: {e}"))?;
            continuation::preserve_boarding(&recovery, &next, &used)?;
            recovery = next;
            transfers
        };
        let requests = transfers
            .iter()
            .map(|&(index, inbound)| {
                let selected = &selections[index];
                DispatchRequest {
                    car: selected.trip.trip.car,
                    inbound,
                    target: selected.service,
                    movement: dated.movements[selected.trip.witnesses[selected.leg].movement]
                        .clone(),
                    activated_at: selected.activated,
                    boarding: if selected.recovery {
                        &recovery
                    } else {
                        original
                    },
                }
            })
            .collect::<Vec<_>>();
        builder.stage(&full, &work, services, &requests)?;
        let next = builder.replay()?;
        for arrival in full.arrivals() {
            if !next.arrivals().any(|actual| actual == arrival) {
                return Err("onward stage changed a committed source arrival".into());
            }
        }
        full = next;
        // Resolve every declared job whose train has now actually arrived,
        // including final-leg handling with no further connection. A car that
        // missed its predecessor contributes no invented arrival or work.
        for job in physical
            .deferred_jobs
            .iter()
            .filter(|job| services.contains(&job.train))
        {
            if full
                .arrivals()
                .any(|arrival| arrival.car == job.car && arrival.train == job.train)
            {
                work_jobs.push(*job);
            }
        }
        let mut next_work =
            TerminalReplay::new(&full, physical.terminals.clone(), work_jobs.clone())
                .map_err(|e| format!("onward terminal inputs: {e:?}"))?;
        next_work
            .run(u64::MAX)
            .map_err(|e| format!("onward terminal execution: {e:?}"))?;
        preserve_work(&work, &next_work)?;
        work = next_work;
    }
    let dispatch::Builder {
        mut script,
        options,
        power_dispatch,
        crew_dispatch,
        complements,
        route_inputs,
        departure_timings,
        mut moves,
        dispatch_bindings,
        ..
    } = builder;
    moves.sort_unstable_by_key(|row| (row.at, row.work.train));
    let dispatch_binding = if let [only] = dispatch_bindings.as_slice() {
        *only
    } else {
        let mut bytes = b"frr.run-freight/staged-terminal-dispatch/v1\0".to_vec();
        for binding in &dispatch_bindings {
            bytes.extend_from_slice(binding.as_bytes());
        }
        Digest::hash(&bytes)
    };
    let mut binding = b"frr.run-freight/onward-physical/v3\0earliest-ready;dated-run-stop-train-ties;fixed-path-terminal-wait;complete-power-windows\0".to_vec();
    binding.extend_from_slice(physical.full.script_digest().as_bytes());
    binding.extend_from_slice(dispatch_binding.as_bytes());
    for input in route_inputs {
        binding.extend_from_slice(input.as_bytes());
    }
    for timing in &departure_timings {
        binding.extend_from_slice(&timing.train.to_bytes());
        binding.extend_from_slice(&timing.requested.to_bytes());
        binding.extend_from_slice(&timing.admitted.to_bytes());
        binding.extend_from_slice(&(timing.holds.len() as u64).to_be_bytes());
        for hold in &timing.holds {
            binding.extend_from_slice(&hold.from.to_bytes());
            binding.extend_from_slice(&hold.to.to_bytes());
            binding.push(match hold.cause {
                HoldCause::Power => 0,
                HoldCause::Traffic => 1,
                HoldCause::Crew => 2,
            });
        }
    }
    script.input = Digest::hash(&binding);
    let mut requested_departures = physical.source.requested_departures.clone();
    requested_departures.extend(
        departure_timings
            .iter()
            .map(|row| (row.train, row.requested)),
    );
    let power = if let Some(dispatch) = power_dispatch {
        Some(
            dispatch.finish(
                &script,
                options
                    .departures
                    .as_deref()
                    .ok_or("onward power has no departure basis")?,
                &complements,
                &physical.yards,
            )?,
        )
    } else {
        physical
            .power
            .as_ref()
            .map(|card| {
                super::power::bind(
                    card,
                    &script,
                    options
                        .departures
                        .as_deref()
                        .ok_or("onward power has no departure basis")?,
                    &complements,
                    &physical.yards,
                    digest,
                )
            })
            .transpose()?
    };
    let equipment = physical
        .equipment
        .as_ref()
        .map(|card| {
            super::equipment::bind(
                card,
                &script,
                options
                    .departures
                    .as_deref()
                    .ok_or("onward equipment has no departure basis")?,
                &complements,
                power.as_ref(),
                digest,
            )
        })
        .transpose()?;
    let (crews, named_crews) = if let Some(dispatch) = crew_dispatch {
        let (plan, names) = dispatch.finish()?;
        (Some(plan), Some(names))
    } else {
        (
            physical
                .crew
                .as_ref()
                .map(|card| {
                    super::crews::bind(
                        card,
                        &script,
                        &physical.yards,
                        &requested_departures,
                        digest,
                    )
                })
                .transpose()?,
            None,
        )
    };
    let guards = ReplayGuards {
        crews,
        power,
        equipment,
    };
    // Resolve private route witnesses without evaluating future actual-roster
    // findings. The guarded run below in states() enforces them at each entry
    // within the requested horizon, including checkpoint reconstruction.
    let mut full = MovementReplay::with_options(script.clone(), options.clone())
        .map_err(|e| format!("combined physical admission: {e}"))?;
    full.run(u64::MAX)
        .map_err(|e| format!("combined physical execution: {e}"))?;
    for arrival in physical.full.arrivals() {
        if !full.arrivals().any(|actual| actual == arrival) {
            return Err("onward execution changed a terminal-work source arrival".into());
        }
    }
    for selected in &selections {
        observe_execution(
            &full,
            if selected.recovery {
                &recovery
            } else {
                original
            },
            ExecutionInput {
                epoch: full.epoch().id(),
                service: selected.service,
                yards: &physical.yards,
                trip: &selected.trip.trip,
                witnesses: &selected.trip.witnesses,
                movements: &dated.movements,
                leg: selected.leg,
                activated_at: selected.activated,
            },
        )
        .map_err(|e| format!("onward executed-leg binding: {e}"))?;
    }
    let mut final_work = TerminalReplay::new(&full, physical.terminals.clone(), work_jobs.clone())
        .map_err(|e| format!("final onward terminal inputs: {e:?}"))?;
    final_work
        .run(u64::MAX)
        .map_err(|e| format!("final onward terminal execution: {e:?}"))?;
    preserve_work(&work, &final_work)?;
    let terminal = if physical.deferred_jobs.is_empty() {
        None
    } else {
        let jobs = work_jobs
            .into_iter()
            .filter(|job| job.train.serial() > 2)
            .collect::<Vec<_>>();
        // Runtime owns only onward work. Authenticate that removing the
        // disjoint incoming pools preserves every readiness cause exactly.
        let mut runtime_work = TerminalReplay::new(&full, physical.terminals.clone(), jobs.clone())
            .map_err(|e| format!("onward terminal prefix inputs: {e:?}"))?;
        runtime_work
            .run(u64::MAX)
            .map_err(|e| format!("onward terminal prefix execution: {e:?}"))?;
        preserve_work(&runtime_work, &final_work)?;
        Some(TerminalWork {
            source: full,
            terminals: physical.terminals.clone(),
            jobs,
        })
    };
    Ok(Some(Prepared {
        script,
        options,
        guards,
        named_crews,
        requested_departures,
        recovery_input,
        recovery_causes,
        selections,
        yards: physical.yards.clone(),
        onward_trains: parked.iter().map(|p| p.train).collect(),
        moves,
        dispatch_binding,
        departure_timings,
        covered_itineraries: journey.covered,
        terminal,
    }))
}

impl Prepared {
    fn states(
        &self,
        until: Tick,
        saved: Option<&Saved>,
    ) -> Result<
        (
            MovementReplay,
            BoardingReplay,
            Option<TerminalReplay>,
            Saved,
        ),
        String,
    > {
        let mut movement = match (saved, &self.named_crews) {
            (Some(saved), Some(names)) => MovementReplay::restore_with_named_crews(
                self.script.clone(),
                self.options.clone(),
                self.guards.clone(),
                names.clone(),
                &saved.movement,
                saved.movement_digest,
            ),
            (None, Some(names)) => MovementReplay::with_named_crews(
                self.script.clone(),
                self.options.clone(),
                self.guards.clone(),
                names.clone(),
            ),
            (Some(saved), None) => MovementReplay::restore_with_guards(
                self.script.clone(),
                self.options.clone(),
                self.guards.clone(),
                &saved.movement,
                saved.movement_digest,
            ),
            (None, None) => MovementReplay::with_guards(
                self.script.clone(),
                self.options.clone(),
                self.guards.clone(),
            ),
        }
        .map_err(|e| format!("onward movement checkpoint: {e}"))?;
        let mut recovery = match saved {
            Some(saved) => BoardingReplay::restore_with_causes(
                self.recovery_input.clone(),
                self.recovery_causes.clone(),
                &saved.recovery_boarding,
                saved.recovery_boarding_digest,
            ),
            None => BoardingReplay::with_causes(
                self.recovery_input.clone(),
                self.recovery_causes.clone(),
            ),
        }
        .map_err(|e| format!("onward recovery checkpoint: {e}"))?;
        let mut terminal = match (&self.terminal, saved.map(|row| row.terminal.as_ref())) {
            (Some(input), Some(Some(saved))) => Some(
                TerminalReplay::restore(
                    &input.source,
                    input.terminals.clone(),
                    input.jobs.clone(),
                    &saved.bytes,
                    saved.digest,
                )
                .map_err(|e| format!("onward terminal checkpoint: {e:?}"))?,
            ),
            (Some(input), None) => Some(
                TerminalReplay::new(&input.source, input.terminals.clone(), input.jobs.clone())
                    .map_err(|e| format!("onward terminal inputs: {e:?}"))?,
            ),
            (None, None | Some(None)) => None,
            _ => {
                return Err(
                    "checkpoint onward terminal execution disagrees with the scenario".into(),
                );
            }
        };
        movement
            .run_until(until, u64::MAX)
            .map_err(|e| format!("onward physical execution: {e}"))?;
        recovery
            .run_until(until, u64::MAX)
            .map_err(|e| format!("onward recovery boarding: {e}"))?;
        if let Some(terminal) = &mut terminal {
            terminal
                .run_until(until, u64::MAX)
                .map_err(|e| format!("onward terminal execution: {e:?}"))?;
        }
        let terminal_saved = terminal.as_ref().map(|terminal| {
            let checkpoint = terminal.checkpoint();
            SavedTerminal {
                bytes: checkpoint.bytes().to_vec(),
                digest: checkpoint.digest(),
            }
        });
        let m = movement.checkpoint();
        let b = recovery.checkpoint();
        let saved = Saved {
            movement: m.bytes().to_vec(),
            movement_digest: m.digest(),
            recovery_boarding: b.bytes().to_vec(),
            recovery_boarding_digest: b.digest(),
            terminal: terminal_saved,
        };
        Ok((movement, recovery, terminal, saved))
    }

    pub(super) fn verify_saved(&self, saved: &Saved, until: Tick) -> Result<(), String> {
        if self.states(until, None)?.3 != *saved {
            return Err(
                "onward checkpoint is not the exact committed prefix at its horizon".into(),
            );
        }
        Ok(())
    }

    pub(super) fn advance(
        &self,
        until: Tick,
        saved: Option<&Saved>,
        original: &BoardingReplay,
        dated: &DatedGraph,
        promises: &BTreeMap<EntityKey, Promise>,
    ) -> Result<View, String> {
        let (movement, recovery, terminal, saved) = self.states(until, saved)?;
        let mut executions = Vec::new();
        let mut made = 0;
        let mut missed = 0;
        let mut arrivals = Vec::new();
        let mut final_legs = self
            .covered_itineraries
            .iter()
            .filter(|(_, activated)| *activated <= until)
            .map(|(itinerary, _)| (*itinerary, None))
            .collect::<BTreeMap<_, _>>();
        for selected in self
            .selections
            .iter()
            .filter(|row| row.activated <= until && row.observable_from <= until)
        {
            let result = observe_execution(
                &movement,
                if selected.recovery {
                    &recovery
                } else {
                    original
                },
                ExecutionInput {
                    epoch: movement.epoch().id(),
                    service: selected.service,
                    yards: &self.yards,
                    trip: &selected.trip.trip,
                    witnesses: &selected.trip.witnesses,
                    movements: &dated.movements,
                    leg: selected.leg,
                    activated_at: selected.activated,
                },
            )
            .map_err(|e| format!("onward observed execution: {e}"))?;
            made += usize::from(result.connection.is_some());
            missed += usize::from(result.status == ExecutionStatus::Missed);
            let status = match result.status {
                ExecutionStatus::AwaitingBoarding => "awaiting_boarding",
                ExecutionStatus::Missed => "missed",
                ExecutionStatus::Superseded => "superseded",
                ExecutionStatus::EligibleAwaitingDeparture => "eligible_awaiting_departure",
                ExecutionStatus::NotCarried => "not_carried",
                ExecutionStatus::Departed => "departed",
                ExecutionStatus::Arrived => "arrived",
            };
            executions.push(json!({ "car": result.car.serial().to_string(), "train": result.train.serial().to_string(),
                "revision": selected.trip.trip.revision, "leg": selected.leg, "run": occurrence(result.boarding.run),
                "itinerary_digest": selected.trip.receipt.itinerary, "activated_ms": selected.activated.get(), "status": status,
                "departure_event": result.departure.map(|d| d.committed_by), "arrival_event": result.arrival.map(|a| a.committed_by),
                "made_connection": result.connection.is_some(), "binding_digest": result.binding }));
            if selected.leg + 1 == selected.trip.trip.legs.len() {
                let observed = result.connection.and(result.arrival);
                final_legs.insert(
                    selected.trip.receipt.itinerary,
                    observed.map(|arrival| arrival.committed_by),
                );
                let Some(arrival) = observed else { continue };
                let promise = promises[&result.car];
                arrivals.push(json!({ "car": result.car.serial().to_string(), "shipment": promise.shipment.to_string(),
                    "promise": promise.id.to_string(), "revision": selected.trip.trip.revision, "arrived_ms": arrival.committed_by.t.get(),
                    "promised_delivery_ms": promise.due, "planned_delivery_ms": selected.trip.trip.planned_delivery.get(),
                    "arrival_lateness_ms": (i128::from(arrival.committed_by.t.get()) - i128::from(promise.due)).max(0).to_string(),
                    "terminal_anchor": format!("{:032x}", arrival.at.get()), "committed_by": arrival.committed_by }));
            }
        }
        let moves: Vec<_> = self.moves.iter().filter(|m| m.at <= until).map(|m| json!({
            "at_ms": m.at.get(), "train": m.work.train.serial().to_string(), "custodian": m.work.custodian.get(),
            "set_out": m.work.set_out.iter().map(|c| c.serial().to_string()).collect::<Vec<_>>(),
            "pick_up": m.work.pick_up.iter().map(|c| c.serial().to_string()).collect::<Vec<_>>(),
        })).collect();
        let departures: Vec<_> = movement.departures().filter(|d| self.onward_trains.contains(&d.train))
            .map(|d| json!({ "car": d.car.serial().to_string(), "train": d.train.serial().to_string(), "committed_by": d.committed_by })).collect();
        let departed_trains: BTreeMap<_, _> = movement
            .observations()
            .filter_map(|(event, row)| {
                (row.step == 0 && row.stage == MovementStage::Enter).then_some((row.train, event))
            })
            .collect();
        let dispatch: Vec<_> = self
            .departure_timings
            .iter()
            .filter(|row| row.requested <= until)
            .map(|row| {
                let departure = departed_trains.get(&row.train).copied();
                let (power_wait, traffic_wait, crew_wait) = row.observed_wait(until);
                json!({
                    "train": row.train.serial().to_string(),
                    "run": occurrence(row.run),
                    "requested_departure_ms": row.requested.get(),
                    "status": if departure.is_some() { "departed" } else { row.hold_status(until) },
                    "power_wait_ms": power_wait.to_string(),
                    "traffic_wait_ms": traffic_wait.to_string(),
                    "crew_wait_ms": crew_wait.to_string(),
                    "departure_event": departure,
                })
            })
            .collect();
        let locations: Vec<_> = promises
            .keys()
            .filter_map(|&car| {
                movement.roster().location(car).map(|location| {
                    let location = match location {
                        CarLocation::Train(train) => json!({"train":train.serial().to_string()}),
                        CarLocation::External(owner) => json!({"external_custodian":owner.get()}),
                    };
                    json!({"car":car.serial().to_string(), "location":location})
                })
            })
            .collect();
        let report = movement.report();
        let pending = report.pending
            + recovery.report().pending
            + terminal.as_ref().map_or(0, |work| work.report().pending);
        let terminal_completions = terminal.as_ref().map(|work| {
            work.completions().iter().map(|c| json!({
                "car": c.arrival.car.serial().to_string(), "train": c.arrival.train.serial().to_string(),
                "yard": c.yard.get(), "server": c.server,
                "arrived_by": c.arrival.committed_by, "started_by": c.started, "finished_by": c.completed,
                "queue_ms": c.queued_ms.to_string(), "work_ms": c.work_ms.to_string(),
            })).collect::<Vec<_>>()
        }).unwrap_or_default();
        let mut crews = self
            .guards
            .crews
            .as_ref()
            .map(|plan| super::crews::report(&movement, plan, &self.requested_departures, until))
            .transpose()?;
        if let Some(coverage) = crews
            .as_mut()
            .and_then(|report| report["coverage"].as_array_mut())
        {
            for row in coverage {
                if let Some(timing) = self.departure_timings.iter().find(|timing| {
                    row["train"].as_str() == Some(timing.train.serial().to_string().as_str())
                }) {
                    let (power_wait, traffic_wait, crew_wait) = timing.observed_wait(until);
                    row["power_wait_ms"] = json!(power_wait.to_string());
                    row["traffic_wait_ms"] = json!(traffic_wait.to_string());
                    row["crew_wait_ms"] = json!(crew_wait.to_string());
                }
            }
        }
        let power = self
            .guards
            .power
            .as_ref()
            .map(|plan| super::power::report(&movement, plan, until))
            .transpose()?;
        let equipment = self
            .guards
            .equipment
            .as_ref()
            .map(|plan| super::equipment::report(&movement, plan, until));
        Ok(View {
            saved,
            pending,
            made,
            missed,
            final_legs,
            report: json!({ "scope": "finite_physical_onward_carriage_and_terminal_arrival",
            "movement_trace": report.trace, "dispatch_binding": self.dispatch_binding, "recovery_boarding_trace": recovery.report().trace,
            "connections_made": made, "missed": missed, "executions": executions, "destination_arrivals": arrivals, "dispatch": dispatch,
            "car_departures": departures, "committed_transfers": moves, "car_locations": locations,
            "terminal_completions": terminal_completions,
            "crews": crews, "power": power, "equipment": equipment }),
        })
    }
}
