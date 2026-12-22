//! Compile actual terminal handling and cutoff eligibility into roster work.
//!
//! This bounded bridge uses off-corridor custody at explicitly declared yards.
//! It does not model receiving tracks, classification maneuvers or brake work.
//! Carrier-changing pickup requires the separate committed handoff protocol.
//! The result is a proposed switch schedule and departure manifests: physical
//! carriage is credited only after a MovementReplay executes those switches.

use super::{
    CarArrival, MovementReplay, ScheduledSwitch,
    connection::{TrainServiceBinding, YardAnchorBinding, movement_bytes},
};
use crate::{
    EventKey, Tick,
    boarding::{BoardingDisposition, BoardingReplay},
    entity::{CarLocation, EntityError, EntityRoster, SwitchWork},
    scheduler::Payload,
    terminal::TerminalReplay,
};
use frr_core::{
    ContentHash,
    key::{EntityKey, RailroadId, YardId},
    quantity::{DurationMs, Kg, Mm},
};
use frr_net_schema::AnchorId;
use frr_plan::check::{
    connections::Boarding,
    itinerary::{CarryingLeg, Handoff},
};
use std::collections::{BTreeMap, BTreeSet};

/// Explicit initial location and operator of a genuine parked freight train.
/// Its consist or empty formation must already exist in the source roster,
/// with no physical run or switch in that source. New routes are admitted
/// separately, after real freight cars have joined the formation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParkedTrain {
    pub train: EntityKey,
    pub yard: YardId,
    pub custodian: RailroadId,
}

/// A car's active outbound occurrence. Replacements can supply a different
/// boarding replay without changing the original attempt's immutable history.
/// The integrating planning session authenticates activated_at and the active
/// request; it is the actual issue/adoption tick, never a switch timestamp.
#[derive(Clone, Debug)]
pub struct DispatchRequest<'a> {
    pub car: EntityKey,
    pub inbound: EntityKey,
    pub target: TrainServiceBinding,
    pub movement: CarryingLeg,
    pub activated_at: Tick,
    pub boarding: &'a BoardingReplay,
}

/// The exact checked itinerary transfer, supplied separately from any physical
/// custody evidence. A planned handoff does not itself authorize a pickup.
#[derive(Clone, Copy, Debug)]
pub struct DispatchHandoff {
    pub car: EntityKey,
    pub inbound: EntityKey,
    pub handoff: Handoff,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispatchStatus {
    AwaitingWork,
    AwaitingBoarding,
    AwaitingCustody,
    Missed,
    Superseded,
    /// Pickup is compiled, not yet physically executed.
    Scheduled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DispatchDisposition {
    pub car: EntityKey,
    pub inbound: EntityKey,
    pub target: EntityKey,
    pub boarding: Boarding,
    pub status: DispatchStatus,
    /// Existing committed terminal setout, when custody is reused. Otherwise
    /// set_out_at names newly proposed work rather than an actual event.
    pub set_out_by: Option<EventKey>,
    pub set_out_at: Option<Tick>,
    pub pick_up_at: Option<Tick>,
}

/// Ordered post-pickup freight formation. Locomotives, route, operating rights
/// and force-checked timing remain inputs to the physical departure compiler.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchDeparture {
    pub service: TrainServiceBinding,
    pub from: YardId,
    pub to: YardId,
    pub carrier: RailroadId,
    pub cars: Vec<EntityKey>,
    pub car_mass: Kg,
    pub car_length: Mm,
    /// A Movement-phase first entry must be later than a same-tick Yard pickup.
    pub earliest_departure: Tick,
}

#[derive(Clone, Debug)]
pub struct DispatchPlan {
    switches: Vec<ScheduledSwitch>,
    roster: EntityRoster,
    departures: Vec<DispatchDeparture>,
    dispositions: Vec<DispatchDisposition>,
    binding: ContentHash,
}

impl DispatchPlan {
    pub fn switches(&self) -> &[ScheduledSwitch] {
        &self.switches
    }
    /// The projected conserved roster after executing the compiled work.
    pub fn roster(&self) -> &EntityRoster {
        &self.roster
    }
    pub fn departures(&self) -> &[DispatchDeparture] {
        &self.departures
    }
    pub fn dispositions(&self) -> &[DispatchDisposition] {
        &self.dispositions
    }
    pub fn binding_digest(&self) -> ContentHash {
        self.binding
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DispatchError {
    EpochMismatch,
    DuplicateYard(YardId),
    DuplicateAnchor(AnchorId),
    MissingYard(YardId),
    DuplicateParkedTrain(EntityKey),
    TargetNotParked(EntityKey),
    MissingParkedTrain(EntityKey),
    WrongParkedYard(EntityKey),
    WrongCustodian(EntityKey),
    UnsupportedHandoff {
        inbound: RailroadId,
        outbound: RailroadId,
    },
    ConflictingTarget(EntityKey),
    DuplicateCar(EntityKey),
    UnknownCar(EntityKey),
    UnknownInbound(EntityKey),
    MissingArrival {
        car: EntityKey,
        train: EntityKey,
    },
    AmbiguousArrival {
        car: EntityKey,
        train: EntityKey,
    },
    SourceChangedAfterArrival(EntityKey),
    UnprovenTerminalCustody(EntityKey),
    PendingCarWork(EntityKey),
    SetoutBeforeWork(EntityKey),
    CarAlreadyMoved(EntityKey),
    WrongOrigin(EntityKey),
    WrongService(EntityKey),
    MissingBoarding(Boarding),
    WrongBoarding(Boarding),
    CarNotBooked(EntityKey),
    ActivationAfterClose(EntityKey),
    WorkFromAnotherArrival(EntityKey),
    ReadinessBeforeWork(EntityKey),
    InvalidBoarding(EntityKey),
    Overflow,
    Entity(EntityError),
    Handoff(super::interchange::HandoffError),
}

impl From<EntityError> for DispatchError {
    fn from(error: EntityError) -> Self {
        Self::Entity(error)
    }
}
impl std::fmt::Display for DispatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "terminal dispatch: {self:?}")
    }
}
impl std::error::Error for DispatchError {}

struct Prepared {
    row: DispatchDisposition,
    movement: CarryingLeg,
    target: TrainServiceBinding,
    activated_at: Tick,
    /// A held-car pickup cannot be inserted into its observed source prefix.
    pickup_after: Option<Tick>,
    ready: Option<EventKey>,
    close: Option<EventKey>,
    custody: Option<EventKey>,
    awaiting_custody: bool,
}

fn next_tick(at: Tick) -> Result<Tick, DispatchError> {
    at.checked_add(DurationMs::new(1))
        .map_err(|_| DispatchError::Overflow)
}

/// Authenticate one uninterrupted terminal holding interval from actual
/// committed roster work. External(carrier) alone has no physical yard.
fn terminal_setout(
    source: &MovementReplay,
    arrival: CarArrival,
    carrier: RailroadId,
) -> Result<EventKey, DispatchError> {
    let touches = |work: &SwitchWork| {
        work.set_out.contains(&arrival.car) || work.pick_up.contains(&arrival.car)
    };
    let frontier = source
        .scheduler
        .frontier()
        .last()
        .ok_or(DispatchError::UnprovenTerminalCustody(arrival.car))?;
    if source
        .switch_plan
        .iter()
        .zip(&source.switch_keys)
        .any(|(visit, &key)| key > frontier && touches(&visit.work))
    {
        return Err(DispatchError::PendingCarWork(arrival.car));
    }
    let mut after_arrival = source
        .committed_switches()
        .filter(|event| event.committed_by > arrival.committed_by && touches(event.work));
    let event = after_arrival
        .next()
        .ok_or(DispatchError::UnprovenTerminalCustody(arrival.car))?;
    // A pickup followed by another setout cannot launder the old arrival or
    // handling job into a new claim about where this car is standing.
    if after_arrival.next().is_some()
        || event.work.train != arrival.train
        || !event.work.set_out.contains(&arrival.car)
        || event.work.pick_up.contains(&arrival.car)
        || event.work.custodian != carrier
        || event.at != arrival.at
    {
        return Err(DispatchError::UnprovenTerminalCustody(arrival.car));
    }
    Ok(event.committed_by)
}

fn check_movement(request: &DispatchRequest<'_>) -> Result<Boarding, DispatchError> {
    let movement = &request.movement;
    let service = request.target;
    if movement.board.run() != service.run
        || movement.set_out.run() != service.run
        || movement.plan.plan != service.run.plan
        || movement.plan.version != service.run.version
        || movement.board.stop() != service.board_at_stop
        || movement.set_out.stop() != service.set_out_at_stop
        || service.board_at_stop >= service.set_out_at_stop
        || movement.arrival < movement.board.departure()
        || movement.arrival > movement.set_out.departure()
    {
        return Err(DispatchError::WrongService(service.train));
    }
    let boarding = Boarding {
        run: service.run,
        stop: service.board_at_stop,
        block: movement.block,
    };
    let cutoff = movement
        .board
        .cutoff(movement.block)
        .ok_or(DispatchError::WrongBoarding(boarding))?;
    if cutoff > movement.board.departure() {
        return Err(DispatchError::WrongBoarding(boarding));
    }
    if request.activated_at > cutoff {
        return Err(DispatchError::ActivationAfterClose(request.car));
    }
    let row = request
        .boarding
        .row(boarding)
        .ok_or(DispatchError::MissingBoarding(boarding))?;
    if row.stop != movement.board {
        return Err(DispatchError::WrongBoarding(boarding));
    }
    if !row.cars.contains(&request.car) {
        return Err(DispatchError::CarNotBooked(request.car));
    }
    Ok(boarding)
}

/// What stands where when a departure is prepared.
struct Ground {
    yards: BTreeMap<YardId, AnchorId>,
    parked: BTreeMap<EntityKey, ParkedTrain>,
    arrivals: BTreeMap<(EntityKey, EntityKey), CarArrival>,
}

fn prepare(
    source: &MovementReplay,
    work: &TerminalReplay,
    ground: &Ground,
    request: &DispatchRequest<'_>,
    handoff: Option<&DispatchHandoff>,
    handoff_aware: bool,
) -> Result<Prepared, DispatchError> {
    if source.epoch() != request.boarding.epoch() {
        return Err(DispatchError::EpochMismatch);
    }
    let boarding = check_movement(request)?;
    let target = ground
        .parked
        .get(&request.target.train)
        .ok_or(DispatchError::MissingParkedTrain(request.target.train))?;
    if target.yard != request.movement.from {
        return Err(DispatchError::WrongParkedYard(target.train));
    }
    if target.custodian != request.movement.carrier {
        return Err(DispatchError::WrongCustodian(target.train));
    }
    for yard in [request.movement.from, request.movement.to] {
        if !ground.yards.contains_key(&yard) {
            return Err(DispatchError::MissingYard(yard));
        }
    }
    if source.roster().car(request.car).is_none() {
        return Err(DispatchError::UnknownCar(request.car));
    }
    let run = source
        .script
        .runs
        .iter()
        .find(|run| run.train == request.inbound)
        .ok_or(DispatchError::UnknownInbound(request.inbound))?;
    let carrier = source
        .operating_plan()
        .and_then(|plan| {
            plan.assignments
                .iter()
                .find(|row| row.train == run.train)
                .and_then(|row| row.commercial_carrier)
        })
        .unwrap_or(run.railroad);
    let carrier_change = carrier != request.movement.carrier;
    if carrier_change && !handoff_aware {
        return Err(DispatchError::UnsupportedHandoff {
            inbound: carrier,
            outbound: request.movement.carrier,
        });
    }
    let arrival = ground.arrivals.get(&(request.car, request.inbound)).ok_or(
        DispatchError::MissingArrival {
            car: request.car,
            train: request.inbound,
        },
    )?;
    let transfer = if carrier_change {
        let supplied = handoff.ok_or(DispatchError::Handoff(
            super::interchange::HandoffError::MissingDeclaration(request.car),
        ))?;
        if supplied.inbound != request.inbound
            || supplied.handoff.from != carrier
            || supplied.handoff.to != request.movement.carrier
        {
            return Err(DispatchError::WrongCustodian(request.car));
        }
        source
            .handoff_transfer(request.car, request.inbound, supplied.handoff)
            .map_err(DispatchError::Handoff)?
    } else {
        None
    };
    let mut awaiting_custody = carrier_change && transfer.is_none();
    let set_out_by = if let Some(transfer) = &transfer {
        if transfer.arrival != *arrival || transfer.yard != request.movement.from {
            return Err(DispatchError::WorkFromAnotherArrival(request.car));
        }
        source
            .handoff_holding(transfer)
            .map_err(DispatchError::Handoff)?;
        Some(transfer.set_out_by)
    } else {
        match source.roster().location(request.car) {
            Some(CarLocation::Train(train)) if train == request.inbound => {
                let changed = if handoff_aware {
                    let frontier = source.scheduler.frontier().last();
                    source
                        .switch_plan
                        .iter()
                        .zip(&source.switch_keys)
                        .any(|(visit, &key)| {
                            visit.work.train == request.inbound
                                && visit.at >= arrival.committed_by.t
                                && (frontier.is_none_or(|last| key > last)
                                    || visit.work.set_out.contains(&request.car)
                                    || visit.work.pick_up.contains(&request.car))
                        })
                } else {
                    source.switch_plan.iter().any(|visit| {
                        visit.work.train == request.inbound && visit.at >= arrival.committed_by.t
                    })
                };
                if changed {
                    return Err(DispatchError::SourceChangedAfterArrival(request.inbound));
                }
                if carrier_change {
                    return Err(DispatchError::UnprovenTerminalCustody(request.car));
                }
                None
            }
            Some(CarLocation::External(owner)) if owner == carrier => {
                Some(terminal_setout(source, *arrival, carrier)?)
            }
            Some(CarLocation::External(owner)) if handoff_aware && !carrier_change => {
                let actual = source
                    .custody_transfers()
                    .filter(|row| {
                        row.car == request.car && row.arrival == *arrival && row.to == owner
                    })
                    .last()
                    .ok_or(DispatchError::CarAlreadyMoved(request.car))?;
                source
                    .handoff_holding(actual)
                    .map_err(DispatchError::Handoff)?;
                awaiting_custody = true;
                Some(actual.set_out_by)
            }
            _ => return Err(DispatchError::CarAlreadyMoved(request.car)),
        }
    };
    if arrival.at != ground.yards[&request.movement.from] {
        return Err(DispatchError::WrongOrigin(request.car));
    }
    let mut prepared = Prepared {
        row: DispatchDisposition {
            car: request.car,
            inbound: request.inbound,
            target: request.target.train,
            boarding,
            status: DispatchStatus::AwaitingWork,
            set_out_by,
            set_out_at: set_out_by.map(|event| event.t),
            pick_up_at: None,
        },
        movement: request.movement.clone(),
        target: request.target,
        activated_at: request.activated_at,
        pickup_after: transfer.as_ref().map(|row| row.committed_by.t).or_else(|| {
            set_out_by.and_then(|_| source.scheduler.frontier().last().map(|key| key.t))
        }),
        ready: None,
        close: None,
        custody: transfer.as_ref().map(|row| row.committed_by),
        awaiting_custody,
    };
    let Some(completion) = work.completion(request.car, request.inbound) else {
        return Ok(prepared);
    };
    if completion.arrival != *arrival || completion.yard != request.movement.from {
        return Err(DispatchError::WorkFromAnotherArrival(request.car));
    }
    if let Some(set_out) = set_out_by {
        // ScheduledSwitch commits at round zero. Independent terminal-work
        // keys at the same tick cannot prove that this physical cut followed
        // completion; preserve the original compiler's strict next-tick floor.
        if set_out.t <= completion.completed.t.max(arrival.committed_by.t) {
            return Err(DispatchError::SetoutBeforeWork(request.car));
        }
    } else {
        let existing = handoff_aware
            .then(|| {
                source
                    .switch_plan
                    .iter()
                    .filter(|visit| visit.work.train == request.inbound)
                    .map(|visit| visit.at)
                    .max()
            })
            .flatten();
        let at = completion.completed.t.max(arrival.committed_by.t);
        prepared.row.set_out_at = Some(next_tick(existing.map_or(at, |last| at.max(last)))?);
    }
    let Some(outcome) = request
        .boarding
        .outcomes()
        .iter()
        .find(|row| row.car == request.car && row.boarding == boarding)
    else {
        prepared.row.status = if prepared.awaiting_custody {
            DispatchStatus::AwaitingCustody
        } else {
            DispatchStatus::AwaitingBoarding
        };
        return Ok(prepared);
    };
    prepared.close = Some(outcome.close_event);
    prepared.row.status = match outcome.disposition {
        BoardingDisposition::Missed => DispatchStatus::Missed,
        BoardingDisposition::Superseded => DispatchStatus::Superseded,
        BoardingDisposition::Boarded => {
            if prepared.awaiting_custody {
                prepared.row.status = DispatchStatus::AwaitingCustody;
                return Ok(prepared);
            }
            let ready = outcome
                .ready_event
                .ok_or(DispatchError::InvalidBoarding(request.car))?;
            if request.boarding.ready_event(boarding, request.car) != Some(ready)
                || ready >= outcome.close_event
            {
                return Err(DispatchError::InvalidBoarding(request.car));
            }
            if ready <= completion.completed {
                return Err(DispatchError::ReadinessBeforeWork(request.car));
            }
            if prepared.custody.is_some_and(|cause| ready <= cause) {
                return Err(DispatchError::ReadinessBeforeWork(request.car));
            }
            prepared.ready = Some(ready);
            DispatchStatus::Scheduled
        }
    };
    Ok(prepared)
}

/// Resolve a finite transfer batch from authentic committed source facts.
/// Setouts occur after work; pickups follow setout, readiness, closure and the
/// active plan's issue tick. One-millisecond successors are the earliest safe
/// external Yard ticks supported by ScheduledSwitch's round-zero contract.
/// Cars awaiting work keep their existing custody. Completed on-train cars
/// are set out; authenticated held cars reuse their original committed cut.
pub fn compile_dispatch(
    source: &MovementReplay,
    work: &TerminalReplay,
    yards: &[YardAnchorBinding],
    parked: &[ParkedTrain],
    requests: &[DispatchRequest<'_>],
) -> Result<DispatchPlan, DispatchError> {
    compile(source, work, yards, parked, requests, &[], false)
}

/// Receiving pickups consume actual qualified custody, never the planning
/// eligibility timestamp. Pending documentation or receipt preserves held cars.
pub fn compile_dispatch_with_handoffs(
    source: &MovementReplay,
    work: &TerminalReplay,
    yards: &[YardAnchorBinding],
    parked: &[ParkedTrain],
    requests: &[DispatchRequest<'_>],
    handoffs: &[DispatchHandoff],
) -> Result<DispatchPlan, DispatchError> {
    compile(source, work, yards, parked, requests, handoffs, true)
}

fn compile(
    source: &MovementReplay,
    work: &TerminalReplay,
    yards: &[YardAnchorBinding],
    parked: &[ParkedTrain],
    requests: &[DispatchRequest<'_>],
    handoffs: &[DispatchHandoff],
    handoff_aware: bool,
) -> Result<DispatchPlan, DispatchError> {
    if source.epoch() != work.epoch() {
        return Err(DispatchError::EpochMismatch);
    }
    let mut by_yard = BTreeMap::new();
    let mut anchors = BTreeSet::new();
    for row in yards {
        if by_yard.insert(row.yard, row.anchor).is_some() {
            return Err(DispatchError::DuplicateYard(row.yard));
        }
        if !anchors.insert(row.anchor) {
            return Err(DispatchError::DuplicateAnchor(row.anchor));
        }
    }
    let mut by_train = BTreeMap::new();
    for row in parked {
        if by_train.insert(row.train, *row).is_some() {
            return Err(DispatchError::DuplicateParkedTrain(row.train));
        }
        if !by_yard.contains_key(&row.yard) {
            return Err(DispatchError::MissingYard(row.yard));
        }
        if source.roster().consist(row.train).is_none()
            || source.roster().is_locomotive_only(row.train)
            || source.script.runs.iter().any(|run| run.train == row.train)
            || source
                .switch_plan
                .iter()
                .any(|visit| visit.work.train == row.train)
        {
            return Err(DispatchError::TargetNotParked(row.train));
        }
        if source
            .roster()
            .formation_custodian(row.train)
            .is_some_and(|custodian| custodian != row.custodian)
        {
            return Err(DispatchError::WrongCustodian(row.train));
        }
    }
    let mut arrivals = BTreeMap::new();
    for arrival in source.arrivals() {
        if arrivals
            .insert((arrival.car, arrival.train), arrival)
            .is_some()
        {
            return Err(DispatchError::AmbiguousArrival {
                car: arrival.car,
                train: arrival.train,
            });
        }
    }
    // Completed work cannot import even another job's physical arrival from a
    // source that the supplied physical prefix has not actually committed.
    for start in work.starts() {
        if arrivals.get(&(start.arrival.car, start.arrival.train)) != Some(&start.arrival) {
            return Err(DispatchError::WorkFromAnotherArrival(start.arrival.car));
        }
    }
    let mut ordered: Vec<_> = requests.iter().collect();
    ordered.sort_unstable_by_key(|row| row.car);
    if let Some(pair) = ordered.windows(2).find(|pair| pair[0].car == pair[1].car) {
        return Err(DispatchError::DuplicateCar(pair[0].car));
    }
    let mut by_handoff = BTreeMap::new();
    for row in handoffs {
        if by_handoff.insert((row.car, row.inbound), row).is_some()
            || !ordered
                .iter()
                .any(|request| request.car == row.car && request.inbound == row.inbound)
        {
            return Err(DispatchError::DuplicateCar(row.car));
        }
    }
    let ground = Ground {
        yards: by_yard,
        parked: by_train,
        arrivals,
    };
    let mut prepared = ordered
        .iter()
        .map(|row| {
            prepare(
                source,
                work,
                &ground,
                row,
                by_handoff.get(&(row.car, row.inbound)).copied(),
                handoff_aware,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;

    let mut targets: BTreeMap<EntityKey, usize> = BTreeMap::new();
    for (index, row) in prepared.iter().enumerate() {
        if let Some(&other) = targets.get(&row.target.train) {
            let other = &prepared[other];
            if row.target != other.target
                || row.movement.from != other.movement.from
                || row.movement.to != other.movement.to
                || row.movement.carrier != other.movement.carrier
                || row.movement.plan != other.movement.plan
                || row.movement.board != other.movement.board
                || row.movement.set_out != other.movement.set_out
                || row.movement.arrival != other.movement.arrival
            {
                return Err(DispatchError::ConflictingTarget(row.target.train));
            }
        } else {
            targets.insert(row.target.train, index);
        }
    }

    // Serialize simultaneous cuts on the same train, deriving each exact
    // predecessor from the roster after earlier chronological setouts.
    let mut setouts: Vec<_> = prepared
        .iter()
        .enumerate()
        .filter(|(_, row)| row.row.set_out_by.is_none())
        .filter_map(|(index, row)| {
            row.row
                .set_out_at
                .map(|at| (at, row.row.inbound, row.row.car, index))
        })
        .collect();
    setouts.sort_unstable();
    let mut occupied = BTreeSet::new();
    let mut actions = Vec::new();
    for (mut at, train, _, index) in setouts {
        while !occupied.insert((at, train)) {
            at = next_tick(at)?;
        }
        prepared[index].row.set_out_at = Some(at);
        actions.push((at, train, vec![index], false));
    }
    for &train in targets.keys() {
        let members: Vec<_> = prepared
            .iter()
            .enumerate()
            .filter_map(|(index, row)| {
                (row.target.train == train && row.row.status == DispatchStatus::Scheduled)
                    .then_some(index)
            })
            .collect();
        let Some(at) = members
            .iter()
            .map(|&index| {
                let row = &prepared[index];
                let at = row
                    .ready
                    .unwrap()
                    .t
                    .max(row.close.unwrap().t)
                    .max(row.activated_at)
                    .max(row.row.set_out_at.unwrap());
                row.pickup_after.map_or(at, |frontier| at.max(frontier))
            })
            .max()
        else {
            continue;
        };
        let at = next_tick(at)?;
        for &index in &members {
            prepared[index].row.pick_up_at = Some(at);
        }
        actions.push((at, train, members, true));
    }
    actions.sort_unstable_by_key(|(at, train, _, _)| (*at, *train));
    let mut roster = source.roster().clone();
    let mut switches = Vec::new();
    for (at, train, members, pickup) in actions {
        let row = &prepared[members[0]];
        let consist = roster
            .consist(train)
            .ok_or(DispatchError::CarAlreadyMoved(row.row.car))?;
        let action = if pickup {
            SwitchWork {
                train,
                after: consist.cars.last().copied(),
                set_out: vec![],
                pick_up: members
                    .iter()
                    .map(|&index| prepared[index].row.car)
                    .collect(),
                custodian: row.movement.carrier,
            }
        } else {
            let car = row.row.car;
            let offset = consist
                .cars
                .iter()
                .position(|&key| key == car)
                .ok_or(DispatchError::CarAlreadyMoved(car))?;
            SwitchWork {
                train,
                after: offset.checked_sub(1).map(|index| consist.cars[index]),
                set_out: vec![car],
                pick_up: vec![],
                custodian: row.movement.carrier,
            }
        };
        roster.switch(&action)?;
        switches.push(ScheduledSwitch { at, work: action });
    }
    roster.verify()?;
    let mut departures = Vec::new();
    for (&train, &index) in &targets {
        if roster.is_forming(train) {
            // A missed connection leaves this declared formation waiting.
            // It has no freight cars and contributes no physical departure.
            continue;
        }
        let row = &prepared[index];
        let mut earliest = row.movement.board.departure();
        for candidate in prepared.iter().filter(|row| row.target.train == train) {
            if let Some(pickup) = candidate.row.pick_up_at {
                earliest = earliest.max(next_tick(pickup)?);
            }
        }
        departures.push(DispatchDeparture {
            service: row.target,
            from: row.movement.from,
            to: row.movement.to,
            carrier: row.movement.carrier,
            cars: roster
                .consist(train)
                .expect("validated parked target")
                .cars
                .clone(),
            car_mass: roster.train_mass(train)?,
            car_length: roster.train_length(train)?,
            earliest_departure: earliest,
        });
    }
    let mut binding = bind(
        source,
        work,
        &ground.yards,
        &ground.parked,
        &ordered,
        &switches,
    );
    if !by_handoff.is_empty() {
        let mut bytes = b"frr-kernel/terminal-dispatch-handoffs/v1\0".to_vec();
        bytes.extend(binding.to_bytes());
        for row in by_handoff.values() {
            bytes.extend(row.car.to_bytes());
            bytes.extend(row.inbound.to_bytes());
            bytes.extend(row.handoff.interchange.to_bytes());
            bytes.extend(row.handoff.from.to_bytes());
            bytes.extend(row.handoff.to.to_bytes());
            bytes.extend(row.handoff.eligible_at.to_bytes());
        }
        binding = ContentHash::hash(&bytes);
    }
    Ok(DispatchPlan {
        switches,
        roster,
        departures,
        dispositions: prepared.into_iter().map(|row| row.row).collect(),
        binding,
    })
}

fn bind(
    source: &MovementReplay,
    work: &TerminalReplay,
    yards: &BTreeMap<YardId, AnchorId>,
    parked: &BTreeMap<EntityKey, ParkedTrain>,
    requests: &[&DispatchRequest<'_>],
    switches: &[ScheduledSwitch],
) -> ContentHash {
    let mut bytes = b"frr-kernel/terminal-dispatch/v1\0".to_vec();
    bytes.extend_from_slice(&source.epoch().to_bytes());
    bytes.extend_from_slice(source.script_digest().as_bytes());
    bytes.extend_from_slice(source.checkpoint().digest().as_bytes());
    bytes.extend_from_slice(work.input_digest().as_bytes());
    bytes.extend_from_slice(work.checkpoint().digest().as_bytes());
    super::wire::write_len(&mut bytes, yards.len());
    for (yard, anchor) in yards {
        bytes.extend_from_slice(&yard.to_bytes());
        bytes.extend_from_slice(&anchor.to_bytes());
    }
    super::wire::write_len(&mut bytes, parked.len());
    for row in parked.values() {
        bytes.extend_from_slice(&row.train.to_bytes());
        bytes.extend_from_slice(&row.yard.to_bytes());
        bytes.extend_from_slice(&row.custodian.to_bytes());
    }
    super::wire::write_len(&mut bytes, requests.len());
    for row in requests {
        bytes.extend_from_slice(&row.car.to_bytes());
        bytes.extend_from_slice(&row.inbound.to_bytes());
        bytes.extend_from_slice(&row.target.train.to_bytes());
        bytes.extend_from_slice(&row.target.run.to_bytes());
        bytes.extend_from_slice(&row.target.board_at_stop.to_be_bytes());
        bytes.extend_from_slice(&row.target.set_out_at_stop.to_be_bytes());
        movement_bytes(&mut bytes, &row.movement);
        bytes.extend_from_slice(&row.activated_at.to_bytes());
        bytes.extend_from_slice(row.boarding.input_digest().as_bytes());
        bytes.extend_from_slice(row.boarding.checkpoint().digest().as_bytes());
    }
    super::wire::write_len(&mut bytes, switches.len());
    for row in switches {
        bytes.extend_from_slice(&row.at.to_bytes());
        super::wire::write_blob(&mut bytes, &row.work.encode());
    }
    ContentHash::hash(&bytes)
}
