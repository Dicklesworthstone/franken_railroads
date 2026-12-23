//! Execute selected original and recovered connections on physical onward trains.
//! The finite schedule is compiled privately. Only committed physical prefixes
//! and already issued itinerary revisions enter the observer report.
use super::*;

mod continuation;
mod dispatch;
mod journey;
mod positioning;
mod recovery;
use crate::run_physical::source;
use frr_core::{
    key::RailroadId,
    quantity::{DurationMs, Kg, Mm},
};
use frr_gen::{
    movement::{
        admission::RouteCalendar,
        corridor::{Passage, RouteDwell},
        freight::{FreightTrain, schedule_freight_route},
    },
    performance::{Makeup, RailCondition, ShortlinePerformance, VehicleClass},
};
use frr_kernel::{
    boarding::{BoardingInput, BoardingRow, ReadinessCause, ReadinessOrder, ScheduledReadiness},
    entity::{CarLocation, Consist},
    movement::{
        CrewDutyProgram, CrewReleaseTransport, CrewRelief, CrewTransport, DepartureConsist,
        MovementReplay, MovementScript, MovementStage, ReplayGuards, ReplayOptions, RunStep,
        TrainCrewAssignment, TrainRun,
        connection::{TrainServiceBinding, YardAnchorBinding},
        dispatch::{DispatchHandoff, DispatchRequest, ParkedTrain, compile_dispatch_with_handoffs},
        execution::{ExecutionInput, ExecutionStatus, observe_execution},
    },
    terminal::{TerminalCalendar, TerminalCompletion, TerminalReplay, TerminalStart},
};
use frr_plan::check::{
    connections::Boarding,
    itinerary::{CarryingLeg, Handoff},
};

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Service {
    train: u64,
    movement: String,
    service_day: i32,
    #[serde(default)]
    kind: ServiceKind,
    /// Cars initially on the train. An empty list declares a freight formation
    /// that can depart only after a real terminal pickup.
    pub(super) cars: Vec<u64>,
    locomotives: u32,
    powered: u32,
    locomotive_length_mm: u64,
    speed_limit_mm_s: u32,
    notch: u8,
    rail: Rail,
    ruling_grade_ppm: i32,
    #[serde(default)]
    departure_delay_ms: u64,
    /// Fixed internal stops, numbered by the selected physical route's passages.
    #[serde(default)]
    dwells: Vec<Dwell>,
    /// The synthetic transit permission requested for this carrying service.
    /// Omission retains owner-carrier operation for existing scenarios.
    #[serde(default)]
    operation: Option<source::Operation>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct Dwell {
    after_step: u32,
    duration_ms: u64,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum ServiceKind {
    #[default]
    Freight,
    LocomotivePositioning,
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
    pub(super) fn route_dwells(&self, passages: &[Passage]) -> Result<Vec<RouteDwell>, String> {
        self.dwells
            .iter()
            .map(|dwell| {
                let index = usize::try_from(dwell.after_step)
                    .map_err(|_| "onward dwell step is outside the route")?;
                if index
                    .checked_add(1)
                    .is_none_or(|next| next >= passages.len())
                {
                    return Err("onward dwell must follow an internal physical route step".into());
                }
                Ok(RouteDwell {
                    at: passages[index].to,
                    duration_ms: dwell.duration_ms,
                })
            })
            .collect()
    }

    pub(super) fn is_positioning(&self) -> bool {
        self.kind == ServiceKind::LocomotivePositioning
    }

    pub(super) fn check_positioning_capacity(
        &self,
        dated: &DatedGraph,
        capacities: &CapacityTable<'_>,
    ) -> Result<(), String> {
        positioning::check_capacity(self, dated, capacities)
    }

    pub(super) fn train(&self) -> Result<EntityKey, String> {
        physical::key(2, self.train)
    }
    pub(super) fn fuel_notch(&self) -> Result<(EntityKey, u8), String> {
        Ok((self.train()?, self.notch))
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
    pub(super) fn operation(&self, dated: &DatedGraph) -> Result<source::Operation, String> {
        source::Operation::for_carrier(self.movement(dated)?.carrier, self.operation)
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

/// Establish parked freight and awaiting formations from conserved cars, and
/// separately identify explicit locomotive-only services.
pub(super) fn park(
    source: &mut source::Source,
    services: &[Service],
    dated: &DatedGraph,
) -> Result<(), String> {
    let mut roster = source.script.roster.clone();
    let mut segments = BTreeSet::new();
    for service in services {
        if service.train <= 2 {
            return Err("onward train identities must be greater than 2".into());
        }
        let binding = service.binding(dated)?;
        if !segments.insert((binding.run, binding.board_at_stop, binding.set_out_at_stop)) {
            return Err("a dated carrying segment has multiple onward physical trains".into());
        }
        service.operation(dated)?;
        if service.is_positioning() {
            if !service.cars.is_empty() {
                return Err("locomotive positioning cannot carry parked freight cars".into());
            }
            roster
                .assemble_locomotive_only(binding.train)
                .map_err(|e| format!("initial parked locomotive positioning train: {e}"))?;
            continue;
        }
        let custodian = service.movement(dated)?.carrier;
        if service.cars.is_empty() {
            roster
                .begin_formation(binding.train, custodian)
                .map_err(|e| format!("initial onward freight formation: {e}"))?;
            continue;
        }
        roster
            .assemble(
                Consist {
                    train: binding.train,
                    cars: service
                        .cars
                        .iter()
                        .map(|&id| physical::key(3, id))
                        .collect::<Result<_, _>>()?,
                },
                custodian,
            )
            .map_err(|e| format!("initial parked onward consist: {e}"))?;
    }
    // No earlier train is assembled if a later service has unsupported rights,
    // duplicate membership, or cars held by another custodian.
    source.script.roster = roster;
    Ok(())
}

#[cfg(test)]
mod parking_tests {
    use super::*;

    fn fixture(
        carrier: u32,
        custodian: Option<u32>,
        operation: Option<&str>,
    ) -> (source::Source, DatedGraph, Vec<Service>) {
        let mut scenario: Value = serde_json::from_slice(include_bytes!(
            "../../../fixtures/shortline/multileg-journey.json"
        ))
        .unwrap();
        scenario["timetable"]["services"][1]["carrier"] = json!(carrier);
        // These tests admit parked consists and rights declarations, not an
        // itinerary. No commercial handoff is inferred from a transit mode.
        scenario["timetable"]["connections"] = json!([]);
        if let Some(custodian) = custodian {
            scenario["physical"]["freight"]["cars"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|row| row["id"] == 30)
                .unwrap()["external_custodian"] = json!(custodian);
        }
        if let Some(operation) = operation {
            scenario["physical"]["onward"][0]["operation"] = json!(operation);
        }
        let table: crate::plan_trip::Timetable =
            serde_json::from_value(scenario["timetable"].clone()).unwrap();
        let (_, dated) = table.expand().unwrap();
        let source = source::freight(
            "shortline-mini/v1",
            42,
            &serde_json::to_vec(&scenario["physical"]["freight"]).unwrap(),
            table.epoch(),
        )
        .unwrap();
        let mut services: Vec<Service> =
            serde_json::from_value(scenario["physical"]["onward"].clone()).unwrap();
        // The owner train is assembled first, so a later tenant refusal also
        // exercises atomicity across the entire parking batch.
        services.reverse();
        (source, dated, services)
    }

    #[test]
    fn owner_and_tenant_park_only_their_own_initial_external_cars() {
        for operation in ["trackage", "haulage"] {
            let (mut source, dated, services) = fixture(2, Some(2), Some(operation));
            let count = source.script.roster.cars().len();
            assert_eq!(
                source.script.roster.location(physical::key(3, 30).unwrap()),
                Some(CarLocation::External(RailroadId::new_checked(2)))
            );
            park(&mut source, &services, &dated).unwrap();
            assert_eq!(
                source.script.roster.location(physical::key(3, 30).unwrap()),
                Some(CarLocation::Train(physical::key(2, 3).unwrap()))
            );
            assert_eq!(
                source.script.roster.location(physical::key(3, 21).unwrap()),
                Some(CarLocation::Train(physical::key(2, 4).unwrap()))
            );
            assert_eq!(source.script.roster.cars().len(), count);
            source.script.roster.verify().unwrap();
        }
        let (mut legacy, dated, services) = fixture(1, None, None);
        park(&mut legacy, &services, &dated).unwrap();
        assert_eq!(
            legacy.script.roster.location(physical::key(3, 30).unwrap()),
            Some(CarLocation::Train(physical::key(2, 3).unwrap()))
        );
        eprintln!(
            "owner and declared tenant parking conserve each named car without transferring another carrier's initial custody"
        );
    }

    #[test]
    fn later_parking_failures_preserve_the_complete_initial_roster() {
        for (carrier, custodian, operation, expected) in [
            (2, None, Some("trackage"), "initial parked onward consist"),
            (2, Some(2), None, "requires explicit trackage or haulage"),
            (
                2,
                Some(2),
                Some("owner"),
                "operation owner does not serve commercial carrier",
            ),
            (
                3,
                Some(2),
                Some("trackage"),
                "unsupported synthetic commercial carrier",
            ),
        ] {
            let (mut source, dated, services) = fixture(carrier, custodian, operation);
            let before = source.script.roster.clone();
            let error = park(&mut source, &services, &dated).unwrap_err();
            assert!(error.contains(expected), "{error}");
            assert_eq!(
                source.script.roster, before,
                "refusal partially assembled a prior owner train"
            );
        }
        eprintln!(
            "foreign custody, undeclared tenant rights, incompatible operations and unknown carriers leave parking unchanged"
        );
    }
}

struct Selection {
    trip: CheckedTrip,
    leg: usize,
    service: TrainServiceBinding,
    activated: Tick,
    recovery: bool,
    observable_from: Tick,
    /// The exact handoff checked for this leg, including a replacement's
    /// opening transfer whose previous leg is outside the replacement suffix.
    handoff: Option<Handoff>,
}

/// The declared inputs, fixed while the onward schedule is built.
#[derive(Clone, Copy)]
struct Declared<'a> {
    initial: &'a input::Prepared,
    physical: &'a physical::Prepared,
    dated: &'a DatedGraph,
}

/// The movement and terminal work committed so far.
#[derive(Clone, Copy)]
struct Actual<'a> {
    source: &'a MovementReplay,
    work: &'a TerminalReplay,
}

/// The legs selected so far, with the boarding inputs and delivery attempts
/// they add for the next boarding replay.
struct Progress {
    selections: Vec<Selection>,
    /// A selection's index and the train that brings its car in.
    transfers: Vec<(usize, EntityKey)>,
    input: BoardingInput,
    causes: Vec<ReadinessCause>,
    attempts: Vec<Attempt>,
}

struct DepartureTiming {
    train: EntityKey,
    run: frr_core::service::ServiceRun,
    kind: ServiceKind,
    requested: Tick,
    admitted: Tick,
    holds: Vec<DepartureHold>,
}

#[derive(Clone, Copy)]
pub(super) enum HoldCause {
    Power,
    Traffic,
    Crew,
}

pub(super) struct DepartureHold {
    pub(super) from: Tick,
    pub(super) to: Tick,
    pub(super) cause: HoldCause,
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
    pub(super) reports: Vec<MissReport>,
    pub(super) script: MovementScript,
    pub(super) options: ReplayOptions,
    pub(super) guards: ReplayGuards,
    power_prior: Option<super::power::Continuation>,
    empty_resource_boundary: Option<Tick>,
    named_crews: Option<Vec<TrainCrewAssignment>>,
    execute_crew_duties: bool,
    crew_reliefs: Vec<CrewRelief>,
    crew_transports: Vec<CrewTransport>,
    crew_release_transports: Vec<CrewReleaseTransport>,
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
    /// The complete incoming/onward handling calendar also authenticates
    /// destination setouts when no deferred jobs need a separate report.
    destination_calendar: TerminalCalendar,
    terminal: Option<TerminalWork>,
}

struct TerminalWork {
    source: MovementReplay,
    calendar: TerminalCalendar,
    onward_jobs: usize,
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
    pub crew_duties: Option<Vec<frr_kernel::movement::CrewDutyJournal>>,
    pub crew_coverage: Vec<frr_kernel::movement::CrewCoverage>,
    pub fuel: Option<super::fuel::View>,
    pub terminal_starts: Vec<TerminalStart>,
    pub terminal_completions: Vec<TerminalCompletion>,
    pub pending: usize,
    pub made: usize,
    pub missed: usize,
    /// Issued itineraries with physical final-leg coverage. A missing event
    /// means that no qualifying terminal arrival has committed by the horizon.
    pub final_legs: BTreeMap<Digest, Option<frr_kernel::EventKey>>,
}

pub(super) fn preserve_work(
    previous: &TerminalReplay,
    next: &TerminalReplay,
) -> Result<(), String> {
    for completion in previous.completions() {
        if next.completion(completion.arrival.car, completion.arrival.train) != Some(completion) {
            return Err("onward stage changed an earlier terminal work completion".into());
        }
    }
    Ok(())
}

pub(super) fn preserve_movement(
    previous: &MovementReplay,
    next: &MovementReplay,
) -> Result<(), String> {
    for arrival in previous.arrivals() {
        if !next.arrivals().any(|actual| actual == arrival) {
            return Err("onward stage changed a committed source arrival".into());
        }
    }
    for transfer in previous.committed_switches() {
        if !next.committed_switches().any(|actual| actual == transfer) {
            return Err("onward stage changed a committed custody transfer".into());
        }
    }
    for transfer in previous.custody_transfers() {
        if !next.custody_transfers().any(|actual| actual == transfer) {
            return Err("onward stage changed a committed interchange custody event".into());
        }
    }
    for event in previous.handoff_events() {
        if !next.handoff_events().any(|actual| actual == event) {
            return Err("onward stage changed a committed interchange workflow event".into());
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
pub(super) fn admit_departure(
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
            let Some(assignment) = crews.preview(train, carrier, basis, &admitted.passages)? else {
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
    initial_reports: &[MissReport],
    dated: &DatedGraph,
    digest: Digest,
) -> Result<Option<Prepared>, String> {
    if physical.onward.is_empty() {
        return Ok(None);
    }
    let mut journey = journey::Journey::new(physical, dated)?;
    let mut selections = Vec::new();
    let mut transfers = Vec::new();
    for attempt in &initial.attempts {
        let selected = Selection {
            trip: attempt.trip.clone(),
            leg: attempt.leg,
            service: journey.binding(&attempt.trip, attempt.leg, dated)?,
            activated: attempt.trip.trip.built_at,
            recovery: false,
            observable_from: attempt.trip.trip.built_at,
            handoff: attempt.trip.witnesses[attempt.leg]
                .transfer
                .and_then(|index| dated.transfers[index].handoff),
        };
        let previous = attempt
            .leg
            .checked_sub(1)
            .ok_or("onward transfer requires a physical inbound leg")?;
        let incoming = &dated.movements[attempt.trip.witnesses[previous].movement];
        let inbound = journey.incoming(physical, incoming)?.train;
        journey.include(&selected, dated)?;
        transfers.push((selections.len(), inbound));
        selections.push(selected);
    }
    let mut recovery_input = BoardingInput {
        input: digest,
        epoch: physical.full.epoch(),
        rows: Vec::new(),
        readiness: Vec::new(),
    };
    // Fix all alternative rows and memberships before assigning event targets.
    continuation::seed(physical, initial, &mut recovery_input, dated)?;
    let mut recovery = BoardingReplay::with_causes(recovery_input.clone(), Vec::new())
        .map_err(|e| format!("onward boarding inputs: {e}"))?;
    recovery
        .run(u64::MAX)
        .map_err(|e| format!("onward boarding execution: {e}"))?;
    let mut reports = initial_reports.to_vec();
    let mut planning = recovery::plan(initial, &reports, None)?;
    let declared = Declared {
        initial,
        physical,
        dated,
    };
    let mut progress = Progress {
        selections,
        transfers,
        input: recovery_input,
        causes: Vec::new(),
        attempts: Vec::new(),
    };
    let mut consumed = Vec::new();
    let mut builder = dispatch::Builder::new(physical, dated, digest)?;
    let mut full = builder.replay()?;
    let mut work = physical.work.clone();
    let mut calendar =
        TerminalCalendar::new(&full, physical.terminals.clone(), physical.jobs.clone())
            .map_err(|e| format!("initial terminal reservations: {e}"))?;
    let mut onward_jobs = 0_usize;
    recovery::install(
        &planning,
        declared,
        Actual {
            source: &full,
            work: &work,
        },
        &mut journey,
        &mut progress,
        0,
    )?;
    // Each new report authenticates a previously unused car/boarding pair.
    // The closed declared graph therefore gives a finite convergence bound.
    let closure_limit = progress.input.rows.iter().try_fold(1_usize, |count, row| {
        count
            .checked_add(row.cars.len())
            .ok_or("onward recovery bound overflow")
    })?;
    for layer in 0..journey.layers.len() {
        let services = journey.layers[layer].clone();
        continuation::prepare(
            layer,
            &journey,
            declared,
            Actual {
                source: &full,
                work: &work,
            },
            original,
            &recovery,
            &mut progress,
        )?;
        let mut settled = false;
        for _ in 0..closure_limit {
            let mut next =
                BoardingReplay::with_causes(progress.input.clone(), progress.causes.clone())
                    .map_err(|e| format!("onward continuation boarding inputs: {e}"))?;
            next.run(u64::MAX)
                .map_err(|e| format!("onward continuation boarding execution: {e}"))?;
            // Protect dispatched facts AND reports emitted in this same
            // closure. Adding another car's readiness can shift a row's
            // scheduler counters even when the row identity itself is fixed.
            continuation::preserve_boarding(&recovery, &next, &consumed)?;
            recovery = next;
            if !recovery::collect(
                &recovery,
                &progress.attempts,
                digest,
                &mut reports,
                &mut consumed,
            )? {
                settled = true;
                break;
            }
            let next_planning = recovery::plan(initial, &reports, Some(&planning))?;
            recovery::install(
                &next_planning,
                declared,
                Actual {
                    source: &full,
                    work: &work,
                },
                &mut journey,
                &mut progress,
                layer,
            )?;
            planning = next_planning;
        }
        if !settled {
            return Err("onward delivered-report recovery did not converge within its declared boarding bound".into());
        }
        // One custody operation per car in this stage. Earlier failed attempts
        // remain in selections and reports, while the last issued replacement
        // supplies the eventual pickup after its delivery/activation tick.
        let mut latest = BTreeMap::new();
        for &(index, inbound) in &progress.transfers {
            let selected = &progress.selections[index];
            if journey.stage(selected.service.train)? == layer {
                latest.insert(selected.trip.trip.car, (index, inbound));
            }
        }
        let requests = latest
            .values()
            .map(|&(index, inbound)| {
                let selected = &progress.selections[index];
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
        let handoffs = latest
            .values()
            .filter_map(|&(index, inbound)| {
                let selected = &progress.selections[index];
                selected.handoff.map(|handoff| DispatchHandoff {
                    car: selected.trip.trip.car,
                    inbound,
                    handoff,
                })
            })
            .collect::<Vec<_>>();
        builder.stage(&full, &work, &services, &requests, &handoffs)?;
        for selected in progress
            .selections
            .iter()
            .filter(|selected| selected.recovery && services.contains(&selected.service.train))
        {
            let movement = &dated.movements[selected.trip.witnesses[selected.leg].movement];
            let identity = (
                Boarding {
                    run: movement.board.run(),
                    stop: movement.board.stop(),
                    block: movement.block,
                },
                selected.trip.trip.car,
            );
            if !consumed.contains(&identity) {
                consumed.push(identity);
            }
        }
        let next = builder.replay()?;
        preserve_movement(&full, &next)?;
        full = next;
        let additions = physical
            .deferred_jobs
            .iter()
            .filter(|job| services.contains(&job.train))
            .filter(|job| {
                full.arrivals()
                    .any(|arrival| arrival.car == job.car && arrival.train == job.train)
            })
            .copied()
            .collect::<Vec<_>>();
        onward_jobs = onward_jobs
            .checked_add(additions.len())
            .ok_or("onward terminal job count overflow")?;
        calendar = calendar
            .extend(&full, additions)
            .map_err(|e| format!("onward terminal reservations: {e}"))?;
        let mut next_work = TerminalReplay::with_calendar(&full, calendar.clone())
            .map_err(|e| format!("onward terminal inputs: {e}"))?;
        next_work
            .run(u64::MAX)
            .map_err(|e| format!("onward terminal execution: {e:?}"))?;
        preserve_work(&work, &next_work)?;
        work = next_work;
        // A later connection consumes actual custody, so its handoff commits
        // after this stage's arrival/work and before the next boarding replay.
        if builder.admit_handoffs(&full, &work)? {
            let next = builder.replay()?;
            preserve_movement(&full, &next)?;
            full = next;
            let mut next_work = TerminalReplay::with_calendar(&full, calendar.clone())
                .map_err(|e| format!("interchange terminal reservations: {e}"))?;
            next_work
                .run(u64::MAX)
                .map_err(|e| format!("interchange terminal execution: {e:?}"))?;
            preserve_work(&work, &next_work)?;
            work = next_work;
        }
    }
    let dispatch::Builder {
        mut script,
        options,
        power_dispatch,
        crew_dispatch,
        mut complements,
        route_inputs,
        departure_timings,
        mut moves,
        dispatch_bindings,
        ..
    } = builder;
    // A freight formation with no eligible cars has no physical duty. Keep
    // its declared service and missed boardings, without reserving resources.
    complements.retain(|train, _| script.runs.iter().any(|run| run.train == *train));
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
                super::power::bind_with_prior(
                    card,
                    &script,
                    options
                        .departures
                        .as_deref()
                        .ok_or("onward power has no departure basis")?,
                    &complements,
                    &physical.yards,
                    digest,
                    physical.power_prior.as_ref(),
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
    let (crews, named_crews, crew_reliefs, crew_transports, crew_release_transports) =
        if let Some(dispatch) = crew_dispatch {
            let (plan, names) = dispatch.finish(&script)?;
            (Some(plan), Some(names), Vec::new(), Vec::new(), Vec::new())
        } else {
            physical
                .crew
                .as_ref()
                .map(|card| {
                    super::crews::bind_with_reliefs(
                        card,
                        &script,
                        &physical.yards,
                        &requested_departures,
                        physical.empty_crew_scenario.unwrap_or(digest),
                    )
                })
                .transpose()?
                .map_or(
                    (None, None, Vec::new(), Vec::new(), Vec::new()),
                    |binding| {
                        (
                            Some(binding.plan),
                            binding.assignments,
                            binding.reliefs,
                            binding.transports,
                            binding.release_transports,
                        )
                    },
                )
        };
    if let (Some(plan), Some(released_at)) = (&crews, physical.empty_crew_release) {
        super::crews::phase::validate_continuation(plan, released_at)?;
    }
    let guards = ReplayGuards {
        crews,
        fuel: physical
            .fuel
            .as_ref()
            .map(|card| card.bind(&script, &physical.yards, power.as_ref()))
            .transpose()?
            .flatten(),
        power,
        equipment,
    };
    // Resolve private route witnesses without evaluating future actual-roster
    // findings. The guarded run below in states() enforces them at each entry
    // within the requested horizon, including checkpoint reconstruction.
    let mut combined = MovementReplay::with_options(script.clone(), options.clone())
        .map_err(|e| format!("combined physical admission: {e}"))?;
    combined
        .run(u64::MAX)
        .map_err(|e| format!("combined physical execution: {e}"))?;
    preserve_movement(&full, &combined)?;
    preserve_movement(&physical.full, &combined)?;
    let full = combined;
    for selected in &progress.selections {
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
    let mut final_work = TerminalReplay::with_calendar(&full, calendar.clone())
        .map_err(|e| format!("final onward terminal inputs: {e:?}"))?;
    final_work
        .run(u64::MAX)
        .map_err(|e| format!("final onward terminal execution: {e:?}"))?;
    preserve_work(&work, &final_work)?;
    let terminal = if physical.deferred_jobs.is_empty() {
        None
    } else {
        // One calendar retains incoming reservations even when later jobs use
        // the same servers. The observer below counts only onward work here;
        // the physical source already reports its own initial jobs.
        Some(TerminalWork {
            source: full,
            calendar: calendar.clone(),
            onward_jobs,
        })
    };
    Ok(Some(Prepared {
        reports,
        script,
        options,
        guards,
        power_prior: physical.power_prior.clone(),
        empty_resource_boundary: physical.empty_resource_boundary,
        named_crews,
        execute_crew_duties: physical.execute_crew_duties,
        crew_reliefs,
        crew_transports,
        crew_release_transports,
        requested_departures,
        recovery_input: progress.input,
        recovery_causes: progress.causes,
        selections: progress.selections,
        yards: physical.yards.clone(),
        onward_trains: physical
            .onward
            .iter()
            .map(Service::train)
            .collect::<Result<_, _>>()?,
        moves,
        dispatch_binding,
        departure_timings,
        covered_itineraries: journey.covered,
        destination_calendar: calendar,
        terminal,
    }))
}

impl Prepared {
    /// The resource handoff consumes actual movement and duty commits.
    /// Future fuel metering and track protection remain on their calendars.
    pub(super) fn return_prefix(&self, until: Tick) -> Result<MovementReplay, String> {
        let (movement, boarding, terminal, _) = self.states(until, None)?;
        if boarding.report().pending != 0
            || self.options.switches.iter().any(|s| s.at > until)
            || self
                .script
                .runs
                .iter()
                .any(|run| run.steps.iter().any(|s| s.clear > until))
            || terminal.as_ref().is_some_and(|t| t.report().pending != 0)
        {
            return Err("earlier physical work still pending at return decision".into());
        }
        Ok(movement)
    }

    /// Complete private movement facts, without evaluating future guarded
    /// entry failures before states() reaches their observation horizon.
    pub(super) fn destination_source(&self) -> Result<MovementReplay, String> {
        let mut full = MovementReplay::with_options(self.script.clone(), self.options.clone())
            .map_err(|e| format!("destination onward inputs: {e}"))?;
        full.run(u64::MAX)
            .map_err(|e| format!("destination onward execution: {e}"))?;
        Ok(full)
    }

    pub(super) fn append_destination_setouts(
        &mut self,
        requests: &[physical::DestinationSetout],
    ) -> Result<MovementReplay, String> {
        let previous = self.destination_source()?;
        let mut previous_work =
            TerminalReplay::with_calendar(&previous, self.destination_calendar.clone())
                .map_err(|e| format!("destination onward terminal inputs: {e:?}"))?;
        previous_work
            .run(u64::MAX)
            .map_err(|e| format!("destination onward terminal execution: {e:?}"))?;
        let (options, full) = physical::compile_destination_setouts(
            &self.script,
            &self.options,
            &previous,
            &previous_work,
            requests,
        )?;
        let mut work = TerminalReplay::with_calendar(&full, self.destination_calendar.clone())
            .map_err(|e| format!("destination onward terminal binding: {e:?}"))?;
        work.run(u64::MAX)
            .map_err(|e| format!("destination onward terminal execution: {e:?}"))?;
        preserve_work(&previous_work, &work)?;
        let terminal_source = self
            .terminal
            .as_ref()
            .map(|_| {
                let checkpoint = full.checkpoint();
                MovementReplay::restore_with_options(
                    self.script.clone(),
                    options.clone(),
                    checkpoint.bytes(),
                    checkpoint.digest(),
                )
                .map_err(|e| format!("destination onward source: {e}"))
            })
            .transpose()?;
        if let (Some(terminal), Some(source)) = (&mut self.terminal, terminal_source) {
            terminal.source = source;
        }
        self.options = options;
        Ok(full)
    }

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
        let mut movement = if !self.crew_reliefs.is_empty()
            || !self.crew_transports.is_empty()
            || !self.crew_release_transports.is_empty()
        {
            match saved {
                Some(saved) => MovementReplay::restore_with_crew_program(
                    self.script.clone(),
                    self.options.clone(),
                    self.guards.clone(),
                    CrewDutyProgram {
                        reliefs: self.crew_reliefs.clone(),
                        transports: self.crew_transports.clone(),
                        release_transports: self.crew_release_transports.clone(),
                    },
                    self.named_crews.clone(),
                    &saved.movement,
                    saved.movement_digest,
                ),
                None => MovementReplay::with_crew_program(
                    self.script.clone(),
                    self.options.clone(),
                    self.guards.clone(),
                    CrewDutyProgram {
                        reliefs: self.crew_reliefs.clone(),
                        transports: self.crew_transports.clone(),
                        release_transports: self.crew_release_transports.clone(),
                    },
                    self.named_crews.clone(),
                ),
            }
        } else {
            match (saved, &self.named_crews, self.execute_crew_duties) {
                (Some(saved), Some(names), true) => MovementReplay::restore_with_named_crew_duties(
                    self.script.clone(),
                    self.options.clone(),
                    self.guards.clone(),
                    names.clone(),
                    &saved.movement,
                    saved.movement_digest,
                ),
                (None, Some(names), true) => MovementReplay::with_named_crew_duties(
                    self.script.clone(),
                    self.options.clone(),
                    self.guards.clone(),
                    names.clone(),
                ),
                (Some(saved), None, true) => MovementReplay::restore_with_crew_duties(
                    self.script.clone(),
                    self.options.clone(),
                    self.guards.clone(),
                    &saved.movement,
                    saved.movement_digest,
                ),
                (None, None, true) => MovementReplay::with_crew_duties(
                    self.script.clone(),
                    self.options.clone(),
                    self.guards.clone(),
                ),
                (Some(saved), Some(names), false) => MovementReplay::restore_with_named_crews(
                    self.script.clone(),
                    self.options.clone(),
                    self.guards.clone(),
                    names.clone(),
                    &saved.movement,
                    saved.movement_digest,
                ),
                (None, Some(names), false) => MovementReplay::with_named_crews(
                    self.script.clone(),
                    self.options.clone(),
                    self.guards.clone(),
                    names.clone(),
                ),
                (Some(saved), None, false) => MovementReplay::restore_with_guards(
                    self.script.clone(),
                    self.options.clone(),
                    self.guards.clone(),
                    &saved.movement,
                    saved.movement_digest,
                ),
                (None, None, false) => MovementReplay::with_guards(
                    self.script.clone(),
                    self.options.clone(),
                    self.guards.clone(),
                ),
            }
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
                TerminalReplay::restore_with_calendar(
                    &input.source,
                    input.calendar.clone(),
                    &saved.bytes,
                    saved.digest,
                )
                .map_err(|e| format!("onward terminal checkpoint: {e:?}"))?,
            ),
            (Some(input), None) => Some(
                TerminalReplay::with_calendar(&input.source, input.calendar.clone())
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
            .run_until_with_context(until, u64::MAX)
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
        let (terminal_starts, observed_completions) = if let Some(work) = &terminal {
            // TerminalWork carries the full calendar; only its legacy JSON
            // view is filtered to onward trains.
            physical::observed_terminal_work(&movement, work, until)?
        } else {
            // Incoming handling still occurs when no deferred jobs require
            // their own checkpoint. Reconstruct its exact observed prefix.
            let mut work = TerminalReplay::with_calendar(
                &self.destination_source()?,
                self.destination_calendar.clone(),
            )
            .map_err(|e| format!("observed terminal inputs: {e:?}"))?;
            work.run_until(until, u64::MAX)
                .map_err(|e| format!("observed terminal execution: {e:?}"))?;
            physical::observed_terminal_work(&movement, &work, until)?
        };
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
        let moves: Vec<_> = movement.committed_switches()
            .filter(|actual| self.moves.iter().any(|planned| {
                planned.at == actual.committed_by.t && &planned.work == actual.work
            }))
            .map(|actual| json!({
                "at_ms": actual.committed_by.t.get(), "train": actual.work.train.serial().to_string(),
                "custodian": actual.work.custodian.get(), "committed_by": actual.committed_by,
                "terminal_anchor": format!("{:032x}", actual.at.get()),
                "set_out": actual.work.set_out.iter().map(|c| c.serial().to_string()).collect::<Vec<_>>(),
                "pick_up": actual.work.pick_up.iter().map(|c| c.serial().to_string()).collect::<Vec<_>>(),
            })).collect();
        let departures: Vec<_> = movement.departures().filter(|d| self.onward_trains.contains(&d.train))
            .map(|d| json!({ "car": d.car.serial().to_string(), "train": d.train.serial().to_string(), "committed_by": d.committed_by })).collect();
        let departed_trains: BTreeMap<_, _> = movement
            .observations()
            .filter_map(|(event, row)| {
                (row.step == 0 && row.stage == MovementStage::Enter).then_some((row.train, event))
            })
            .collect();
        let operating = self.options.operating_plan.iter()
            .flat_map(|plan| &plan.assignments)
            .filter(|assignment| self.onward_trains.contains(&assignment.train)
                && departed_trains.contains_key(&assignment.train))
            .map(|assignment| {
                use frr_net_schema::rights::OperatingRightKind;
                let right = assignment.leg.permission();
                json!({
                    "train": assignment.train.serial().to_string(),
                    "operating_carrier": assignment.leg.spec().operating_carrier.get(),
                    "commercial_carrier": assignment.commercial_carrier.map(|carrier| carrier.get()),
                    "right_kind": match right.spec().kind {
                        OperatingRightKind::DirectOperation => "owner",
                        OperatingRightKind::Trackage { .. } => "trackage",
                        OperatingRightKind::Haulage => "haulage",
                    },
                    "permission_digest": right.digest(),
                    "departure_event": departed_trains[&assignment.train],
                })
            }).collect::<Vec<_>>();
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
                    "kind": row.kind,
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
        let positioning = positioning::report(self, &movement, until);
        let pending_terminal = match (&self.terminal, &terminal) {
            (Some(input), Some(work)) => input
                .onward_jobs
                .checked_mul(2)
                .and_then(|events| {
                    events.checked_sub(
                        work.starts()
                            .iter()
                            .filter(|row| self.onward_trains.contains(&row.arrival.train))
                            .count(),
                    )
                })
                .and_then(|events| {
                    events.checked_sub(
                        work.completions()
                            .iter()
                            .filter(|row| self.onward_trains.contains(&row.arrival.train))
                            .count(),
                    )
                })
                .ok_or("onward terminal event count is inconsistent")?,
            (None, None) => 0,
            _ => return Err("onward terminal replay is absent".into()),
        };
        let pending = report.pending + recovery.report().pending + pending_terminal;
        let terminal_completions = terminal.as_ref().map(|work| {
            work.completions().iter()
                .filter(|row| self.onward_trains.contains(&row.arrival.train))
                .map(|c| json!({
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
            .filter(|_| self.empty_resource_boundary.is_none_or(|at| at <= until))
            .map(|plan| super::crews::report(&movement, plan, &self.requested_departures, until))
            .transpose()?;
        if let Some(coverage) = crews
            .as_mut()
            .and_then(|report| report["coverage"].as_array_mut())
        {
            for row in coverage {
                if row["first_step"].as_u64().is_some_and(|step| step > 0) {
                    continue;
                }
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
            .filter(|_| self.empty_resource_boundary.is_none_or(|at| at <= until))
            .map(|plan| {
                super::power::report_with_prior(&movement, plan, until, self.power_prior.as_ref())
            })
            .transpose()?;
        let equipment = self
            .guards
            .equipment
            .as_ref()
            .map(|plan| super::equipment::report(&movement, plan, until));
        let fuel = self
            .guards
            .fuel
            .as_ref()
            .filter(|plan| {
                plan.continuation
                    .as_ref()
                    .is_none_or(|prior| prior.through() <= until)
            })
            .map(|plan| {
                super::fuel::observe(
                    &movement,
                    plan,
                    self.guards
                        .power
                        .as_ref()
                        .ok_or("onward fuel has no named power binding")?,
                    until,
                )
            })
            .transpose()?;
        let mut view = View {
            saved,
            crew_duties: movement
                .crew_duty_journals()
                .map_err(|e| format!("freight crew cost journals: {e}"))?,
            crew_coverage: movement.crew_coverage().to_vec(),
            fuel,
            terminal_starts,
            terminal_completions: observed_completions,
            pending,
            made,
            missed,
            final_legs,
            report: json!({ "scope": "finite_physical_onward_carriage_and_terminal_arrival",
            "movement_trace": report.trace, "dispatch_binding": self.dispatch_binding, "recovery_boarding_trace": recovery.report().trace,
            "connections_made": made, "missed": missed, "executions": executions, "destination_arrivals": arrivals, "dispatch": dispatch,
            "locomotive_positioning": positioning,
            "totals": {
                "scope": "combined_incoming_and_onward_movement",
                "train_distance_mm": report.distance_mm.to_string(),
                "gross_mass_distance_kg_mm": report.kg_mm.get().to_string(),
                "car_distance_mm": report.car_mm.get().to_string(),
            },
            "car_departures": departures, "committed_transfers": moves, "car_locations": locations, "operating": operating,
            "interchange": super::interchange::report(&movement),
            "terminal_completions": terminal_completions, "pending_terminal_events": pending_terminal,
            "crews": crews, "power": power, "equipment": equipment }),
        };
        if !self.options.possessions.is_empty() {
            view.report["maintenance"] =
                super::maintenance::report(&self.script.resources, &movement);
        }
        if let Some(fuel) = &view.fuel {
            view.report["fuel"] = fuel.report.clone();
        }
        Ok(view)
    }
}

#[cfg(test)]
mod destination_setout_tests {
    use super::*;

    fn prepared(report_terminal: bool) -> Prepared {
        let mut input: Value = serde_json::from_slice(include_bytes!(
            "../../../fixtures/shortline/physical-journey.json"
        ))
        .unwrap();
        input["physical"]["onward"] = json!([]);
        let timetable: crate::plan_trip::Timetable =
            serde_json::from_value(input["timetable"].clone()).unwrap();
        let (_, dated) = timetable.expand().unwrap();
        let scenario: physical::Scenario =
            serde_json::from_value(input["physical"].clone()).unwrap();
        let digest = Digest::hash(b"onward-destination-setout-test");
        let physical = scenario
            .prepare(timetable.epoch(), &dated, digest, &[])
            .unwrap();
        let calendar = TerminalCalendar::new(
            &physical.full,
            physical.terminals.clone(),
            physical.jobs.clone(),
        )
        .unwrap();
        let terminal = report_terminal.then(|| TerminalWork {
            source: physical.destination_source().unwrap(),
            calendar: calendar.clone(),
            onward_jobs: 0,
        });
        Prepared {
            reports: Vec::new(),
            script: physical.source.script.clone(),
            options: physical.source.options.clone(),
            guards: ReplayGuards::default(),
            power_prior: None,
            empty_resource_boundary: None,
            named_crews: None,
            execute_crew_duties: false,
            crew_reliefs: Vec::new(),
            crew_transports: Vec::new(),
            crew_release_transports: Vec::new(),
            requested_departures: physical.source.requested_departures.clone(),
            recovery_input: BoardingInput {
                input: digest,
                epoch: physical.full.epoch(),
                rows: Vec::new(),
                readiness: Vec::new(),
            },
            recovery_causes: Vec::new(),
            selections: Vec::new(),
            yards: physical.yards.clone(),
            onward_trains: BTreeSet::new(),
            moves: Vec::new(),
            dispatch_binding: digest,
            departure_timings: Vec::new(),
            covered_itineraries: Vec::new(),
            destination_calendar: calendar,
            terminal,
        }
    }

    #[test]
    fn terminal_observer_keeps_incoming_work_without_deferred_terminal_reports() {
        let input: Value = serde_json::from_slice(include_bytes!(
            "../../../fixtures/shortline/physical-journey.json"
        ))
        .unwrap();
        let timetable: crate::plan_trip::Timetable =
            serde_json::from_value(input["timetable"].clone()).unwrap();
        let (_, dated) = timetable.expand().unwrap();
        let mut expected = None;
        for report_terminal in [false, true] {
            let prepared = prepared(report_terminal);
            let source = prepared.destination_source().unwrap();
            let mut work =
                TerminalReplay::with_calendar(&source, prepared.destination_calendar.clone())
                    .unwrap();
            work.run(u64::MAX).unwrap();
            let started = *work.starts().first().unwrap();
            let completed = *work
                .completion(started.arrival.car, started.arrival.train)
                .unwrap();
            let original = BoardingReplay::with_causes(
                prepared.recovery_input.clone(),
                prepared.recovery_causes.clone(),
            )
            .unwrap();
            let promises = BTreeMap::new();
            let before = prepared
                .advance(
                    Tick::new(started.event.t.get() - 1),
                    None,
                    &original,
                    &dated,
                    &promises,
                )
                .unwrap();
            assert!(before.terminal_starts.is_empty());
            assert!(before.terminal_completions.is_empty());
            let active = prepared
                .advance(
                    started.event.t,
                    Some(&before.saved),
                    &original,
                    &dated,
                    &promises,
                )
                .unwrap();
            assert!(active.terminal_starts.contains(&started));
            assert!(!active.terminal_completions.contains(&completed));
            let done = prepared
                .advance(
                    completed.completed.t,
                    Some(&active.saved),
                    &original,
                    &dated,
                    &promises,
                )
                .unwrap();
            assert!(done.terminal_completions.contains(&completed));
            assert_eq!(done.report["terminal_completions"], json!([]));
            assert_eq!(done.saved.terminal.is_some(), report_terminal);
            let observed = (done.terminal_starts, done.terminal_completions);
            if let Some(prior) = &expected {
                assert_eq!(prior, &observed);
            } else {
                expected = Some(observed);
            }
        }
        eprintln!(
            "one canonical incoming work journal survives with or without deferred reports, while legacy JSON and snapshots retain their shape"
        );
    }

    #[test]
    fn destination_setout_keeps_incoming_handling_with_or_without_onward_work_report() {
        for report_terminal in [false, true] {
            let mut prepared = prepared(report_terminal);
            let source = prepared.destination_source().unwrap();
            let car = physical::key(3, 1).unwrap();
            let arrival = source.arrivals().find(|row| row.car == car).unwrap();
            let mut work =
                TerminalReplay::with_calendar(&source, prepared.destination_calendar.clone())
                    .unwrap();
            work.run(u64::MAX).unwrap();
            let handling = *work.completion(car, arrival.train).unwrap();
            let request = physical::DestinationSetout {
                car,
                train: arrival.train,
                at: arrival.at,
                delay: DurationMs::new(23),
                custodian: prepared
                    .script
                    .runs
                    .iter()
                    .find(|run| run.train == arrival.train)
                    .unwrap()
                    .railroad,
            };
            let full = prepared.append_destination_setouts(&[request]).unwrap();
            preserve_movement(&source, &full).unwrap();
            let cut = full
                .committed_switches()
                .find(|cut| cut.work.set_out.contains(&car))
                .unwrap();
            assert_eq!(
                cut.committed_by.t,
                handling.ready_at().checked_add(request.delay).unwrap()
            );
            if let Some(terminal) = &prepared.terminal {
                assert_eq!(terminal.source.script_digest(), full.script_digest());
            }
            let (prefix, _, _, saved) = prepared
                .states(Tick::new(cut.committed_by.t.get() - 1), None)
                .unwrap();
            assert_eq!(
                prefix.roster().location(car),
                Some(CarLocation::Train(arrival.train))
            );
            let (resumed, _, terminal, resumed_saved) =
                prepared.states(cut.committed_by.t, Some(&saved)).unwrap();
            let (direct, _, _, direct_saved) = prepared.states(cut.committed_by.t, None).unwrap();
            assert_eq!(
                resumed.roster().location(car),
                Some(CarLocation::External(request.custodian))
            );
            assert_eq!(resumed.report(), direct.report());
            assert!(resumed_saved == direct_saved);
            match terminal {
                Some(work) => assert_eq!(work.completion(car, arrival.train), Some(&handling)),
                None => assert!(!report_terminal),
            }
        }
        eprintln!(
            "onward destination setout: incoming handling remains binding without deferred reports; updated terminal source and movement resume are prefix-exact"
        );
    }
}
