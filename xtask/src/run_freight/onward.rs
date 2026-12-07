//! Execute selected original and recovered connections on physical onward trains.
//! The finite schedule is compiled privately. Only committed physical prefixes
//! and already issued itinerary revisions enter the observer report.
use super::*;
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
    fn train(&self) -> Result<EntityKey, String> {
        physical::key(2, self.train)
    }
    fn movement<'a>(&self, dated: &'a DatedGraph) -> Result<&'a CarryingLeg, String> {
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
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Saved {
    movement: Vec<u8>,
    movement_digest: Digest,
    recovery_boarding: Vec<u8>,
    recovery_boarding_digest: Digest,
}

pub(super) struct View {
    pub saved: Saved,
    pub report: Value,
    pub pending: usize,
    pub made: usize,
    /// Issued itineraries with physical final-leg coverage. A missing event
    /// means that no qualifying terminal arrival has committed by the horizon.
    pub final_legs: BTreeMap<Digest, Option<frr_kernel::EventKey>>,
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
        });
    }
    let mut recovery = BoardingReplay::with_causes(recovery_input.clone(), recovery_causes.clone())
        .map_err(|e| format!("recovery boarding inputs: {e}"))?;
    recovery
        .run(u64::MAX)
        .map_err(|e| format!("recovery boarding execution: {e}"))?;
    let mut requests = Vec::new();
    for attempt in &initial.attempts {
        let current = selections
            .iter()
            .rev()
            .find(|row| row.trip.trip.car == attempt.car)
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
        requests.push(DispatchRequest {
            car: attempt.car,
            inbound,
            target: current.service,
            movement: dated.movements[current.trip.witnesses[current.leg].movement].clone(),
            activated_at: current.activated,
            boarding: if current.recovery {
                &recovery
            } else {
                original
            },
        });
    }
    let dispatch = compile_dispatch(
        &physical.full,
        &physical.work,
        &physical.yards,
        &parked,
        &requests,
    )
    .map_err(|e| format!("onward terminal dispatch: {e}"))?;
    let model = ShortlinePerformance::load().map_err(|e| e.to_string())?;
    let mut script = physical.source.script.clone();
    let mut options = physical.source.options.clone();
    let mut runs = Vec::new();
    let mut departures = Vec::new();
    let mut route_inputs = Vec::new();
    let mut departure_timings = Vec::new();
    let mut complements = physical.source.complements.clone();
    for service in &physical.onward {
        complements.insert(service.train()?, (service.locomotives, service.powered));
    }
    let mut power_dispatch = physical
        .power
        .as_ref()
        .map(|card| {
            super::power::Dispatch::new(
                card,
                &script,
                options
                    .departures
                    .as_deref()
                    .ok_or("onward power has no incoming departure basis")?,
                &physical.source.complements,
                &complements,
                &physical.yards,
            )
        })
        .transpose()?
        .flatten();
    let mut crew_dispatch = physical
        .crew
        .as_ref()
        .map(|card| {
            super::crews::Dispatch::new(
                card,
                &script,
                &physical.yards,
                &physical.source.requested_departures,
                &complements.keys().copied().collect(),
                digest,
            )
        })
        .transpose()?
        .flatten();
    let units: BTreeMap<_, _> = script
        .resources
        .iter()
        .map(|r| (r.span.link().link, r.unit))
        .collect();
    let anchors: BTreeMap<_, _> = physical
        .yards
        .iter()
        .map(|row| (row.yard, row.anchor))
        .collect();
    let spans: BTreeMap<_, _> = script
        .resources
        .iter()
        .map(|resource| (resource.unit, resource.span))
        .collect();
    let mut calendar = RouteCalendar::default();
    for run in &script.runs {
        let passages = run
            .steps
            .iter()
            .map(|step| {
                Ok(Passage {
                    span: *spans
                        .get(&step.unit)
                        .ok_or("incoming occupation has no physical resource")?,
                    from: step.from,
                    to: step.to,
                    enter: step.enter,
                    exit: step.exit,
                    clear: step.clear,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        calendar
            .reserve(&passages)
            .map_err(|e| format!("incoming route occupation: {e}"))?;
    }
    // Retain every incoming movement that caused terminal work. Onward
    // services wait at their declared staging terminal for a complete path;
    // they never displace an earlier admitted service or stop on the main.
    let mut queued = physical
        .onward
        .iter()
        .map(|service| {
            let movement = service.movement(dated)?;
            let binding = service.binding(dated)?;
            let earliest = dispatch
                .departures()
                .iter()
                .find(|row| row.service.train == binding.train)
                .map_or(movement.board.departure(), |row| row.earliest_departure);
            let ready = earliest
                .checked_add(DurationMs::new(service.departure_delay_ms))
                .map_err(|e| e.to_string())?;
            Ok((ready, binding, service))
        })
        .collect::<Result<Vec<_>, String>>()?;
    queued.sort_unstable_by_key(|(ready, binding, _)| {
        (
            *ready,
            binding.run,
            binding.board_at_stop,
            binding.set_out_at_stop,
            binding.train,
        )
    });
    for (ready, binding, service) in queued {
        let movement = service.movement(dated)?;
        let train = service.train()?;
        let consist = dispatch
            .roster()
            .consist(train)
            .ok_or("onward parked train disappeared")?;
        let count = u32::try_from(consist.cars.len()).map_err(|_| "onward consist is too large")?;
        let loaded = u32::try_from(
            consist
                .cars
                .iter()
                .filter(|&&car| {
                    dispatch
                        .roster()
                        .car(car)
                        .is_some_and(|car| car.load != Kg::ZERO)
                })
                .count(),
        )
        .map_err(|_| "too many loaded cars")?;
        let makeup = Makeup {
            locomotives: service.locomotives,
            powered_locomotives: service.powered,
            loaded_cars: loaded,
            empty_cars: count - loaded,
        };
        let locomotive_mass = model
            .vehicle_mass_kg(VehicleClass::Locomotive)
            .get()
            .checked_mul(u64::from(service.locomotives))
            .ok_or("onward locomotive mass overflow")?;
        let locomotive_length = service
            .locomotive_length_mm
            .checked_mul(u64::from(service.locomotives))
            .ok_or("onward locomotive length overflow")?;
        let car_mass = dispatch
            .roster()
            .train_mass(train)
            .map_err(|e| e.to_string())?;
        let car_length = dispatch
            .roster()
            .train_length(train)
            .map_err(|e| e.to_string())?;
        if service.locomotives == 0 || locomotive_length == 0 {
            return Err("onward movement requires actual locomotive length and power".into());
        }
        let from = *anchors
            .get(&movement.from)
            .ok_or("onward origin has no physical yard mapping")?;
        let to = *anchors
            .get(&movement.to)
            .ok_or("onward destination has no physical yard mapping")?;
        let mut route = schedule_freight_route(
            &physical.source.topology,
            &model,
            from,
            to,
            FreightTrain {
                makeup,
                length: car_length
                    .checked_add(Mm::new(locomotive_length))
                    .map_err(|e| e.to_string())?,
                ready,
                speed_limit_mm_s: service.speed_limit_mm_s,
                notch: service.notch,
                rail: service.rail.into(),
                ruling_grade_ppm: service.ruling_grade_ppm,
            },
        )
        .map_err(|e| format!("onward physical route: {e}"))?;
        if car_mass
            .checked_add(Kg::new(locomotive_mass))
            .map_err(|e| e.to_string())?
            != route.setup.gross_mass
        {
            return Err("onward force-model mass differs from conserved physical cars".into());
        }
        route_inputs.push(route.input);
        let (admitted, holds) = admit_departure(
            &mut calendar,
            power_dispatch.as_mut(),
            crew_dispatch.as_mut(),
            train,
            movement.carrier,
            &route.passages,
            ready,
        )?;
        route_inputs.push(admitted.input);
        departure_timings.push(DepartureTiming {
            train,
            run: binding.run,
            requested: ready,
            admitted: admitted.departure,
            holds,
        });
        route.passages = admitted.passages;
        runs.push(TrainRun {
            train,
            railroad: movement.carrier,
            steps: route
                .passages
                .iter()
                .map(|p| {
                    Ok(RunStep {
                        unit: *units
                            .get(&p.span.link().link)
                            .ok_or("onward passage has no physical resource")?,
                        from: p.from,
                        to: p.to,
                        enter: p.enter,
                        exit: p.exit,
                        clear: p.clear,
                    })
                })
                .collect::<Result<_, String>>()?,
        });
        departures.push(DepartureConsist {
            train,
            cars: consist.cars.clone(),
            car_mass,
            car_length,
            locomotive_mass: Kg::new(locomotive_mass),
            locomotive_length: Mm::new(locomotive_length),
            speed_mm_per_s: route.setup.train.speed_mm_per_s,
        });
    }
    let mut operating = source::owner_plan(
        &physical.source.topology,
        script.epoch,
        &script.resources,
        &mut runs,
    )?;
    options
        .operating_plan
        .as_mut()
        .ok_or("onward source lacks operating rights")?
        .assignments
        .append(&mut operating.assignments);
    options
        .departures
        .as_mut()
        .ok_or("onward source lacks physical departure admission")?
        .extend(departures);
    options.switches.extend_from_slice(dispatch.switches());
    script.runs.extend(runs);
    let mut binding = b"frr.run-freight/onward-physical/v3\0earliest-ready;dated-run-stop-train-ties;fixed-path-terminal-wait;complete-power-windows\0".to_vec();
    binding.extend_from_slice(physical.full.script_digest().as_bytes());
    binding.extend_from_slice(dispatch.binding_digest().as_bytes());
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
        moves: dispatch.switches().to_vec(),
        dispatch_binding: dispatch.binding_digest(),
        departure_timings,
    }))
}

impl Prepared {
    fn states(
        &self,
        until: Tick,
        saved: Option<&Saved>,
    ) -> Result<(MovementReplay, BoardingReplay, Saved), String> {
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
        movement
            .run_until(until, u64::MAX)
            .map_err(|e| format!("onward physical execution: {e}"))?;
        recovery
            .run_until(until, u64::MAX)
            .map_err(|e| format!("onward recovery boarding: {e}"))?;
        let m = movement.checkpoint();
        let b = recovery.checkpoint();
        let saved = Saved {
            movement: m.bytes().to_vec(),
            movement_digest: m.digest(),
            recovery_boarding: b.bytes().to_vec(),
            recovery_boarding_digest: b.digest(),
        };
        Ok((movement, recovery, saved))
    }

    pub(super) fn verify_saved(&self, saved: &Saved, until: Tick) -> Result<(), String> {
        if self.states(until, None)?.2 != *saved {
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
        let (movement, recovery, saved) = self.states(until, saved)?;
        let mut executions = Vec::new();
        let mut made = 0;
        let mut arrivals = Vec::new();
        let mut final_legs = BTreeMap::new();
        for selected in self.selections.iter().filter(|row| row.activated <= until) {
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
        let pending = report.pending + recovery.report().pending;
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
            final_legs,
            report: json!({ "scope": "finite_physical_onward_carriage_and_terminal_arrival",
            "movement_trace": report.trace, "dispatch_binding": self.dispatch_binding, "recovery_boarding_trace": recovery.report().trace,
            "connections_made": made, "executions": executions, "destination_arrivals": arrivals, "dispatch": dispatch,
            "car_departures": departures, "committed_transfers": moves, "car_locations": locations,
            "crews": crews, "power": power, "equipment": equipment }),
        })
    }
}
