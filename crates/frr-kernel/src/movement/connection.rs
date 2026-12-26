//! Bind committed physical carriage to one checked, dated freight connection.
//!
//! Train/service and anchor/yard correspondences are explicit scenario inputs.
//! The adapter rechecks the selected pair of itinerary witnesses against them
//! and reads arrival only from a live, validated physical replay. Transfer
//! standards are minimum readiness constraints, not proof of completed yard work.

use super::{CarArrival, MovementReplay, MovementStage};
use crate::boarding::{ReadinessOrder, ScheduledReadiness};
use frr_core::{
    ContentHash,
    ids::ScenarioEpochId,
    key::{EntityKey, RailroadId, YardId},
    service::ServiceRun,
    time::Tick,
};
use frr_net_schema::AnchorId;
use frr_plan::{
    check::{
        connections::{Boarding, DatedStop},
        itinerary::{CarryingLeg, LegWitness, Transfer},
    },
    schema::{PlanVersionRef, TripLeg, TripPlan},
};
use std::collections::{BTreeMap, BTreeSet};

/// The declared service occurrence and complete carrying segment of a physical
/// train. The scenario must assign each physical train only once. Multiple
/// blocks may share this segment; block identity comes from the checked trip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrainServiceBinding {
    pub train: EntityKey,
    pub run: ServiceRun,
    pub board_at_stop: u16,
    pub set_out_at_stop: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct YardAnchorBinding {
    pub yard: YardId,
    pub anchor: AnchorId,
}

/// One connection in an already checked itinerary. `leg` names the outbound
/// leg and must have an inbound predecessor. The resolved movement/transfer
/// rows must be the same frozen rows that the independent trip checker used.
/// This bounded adapter requires both legs under the trip's issuing version;
/// migration of carried occurrences remains a separate actuation operation.
pub struct ConnectionInput<'a> {
    pub epoch: ScenarioEpochId,
    pub service: TrainServiceBinding,
    pub yards: &'a [YardAnchorBinding],
    pub trip: &'a TripPlan,
    pub witnesses: &'a [LegWitness],
    pub movements: &'a [CarryingLeg],
    pub transfers: &'a [Transfer],
    pub leg: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectionError {
    EpochMismatch {
        expected: ScenarioEpochId,
        actual: ScenarioEpochId,
    },
    MissingInboundLeg(usize),
    WitnessCount,
    MissingMovement(usize),
    MissingTransfer,
    InvalidTrip {
        leg: usize,
        field: &'static str,
    },
    WrongTransfer,
    DisconnectedTransfer,
    WrongHandoff,
    DuplicateYard(YardId),
    DuplicateAnchor(AnchorId),
    MissingYard(YardId),
    UnknownTrain(EntityKey),
    WrongService,
    WrongOrigin {
        expected: AnchorId,
        actual: AnchorId,
    },
    WrongTerminal {
        expected: AnchorId,
        actual: AnchorId,
    },
    WrongCarrier {
        expected: RailroadId,
        actual: RailroadId,
    },
    EarlyDeparture {
        earliest: Tick,
        actual: Tick,
    },
    UnknownCar(EntityKey),
    NotCarried {
        train: EntityKey,
        car: EntityKey,
    },
    WorkBeforeArrival {
        arrived: Tick,
        completed: Tick,
    },
    TimeOverflow,
}

impl std::fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "physical freight connection: {self:?}")
    }
}
impl std::error::Error for ConnectionError {}

/// An actual arrival with its checked planning identity and readiness floor.
/// Private fields prevent constructing a binding from an arbitrary CarArrival.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundConnection {
    arrival: CarArrival,
    yard: YardId,
    boarding: Boarding,
    minimum_ready: Tick,
    binding: ContentHash,
}

impl BoundConnection {
    pub fn arrival(&self) -> CarArrival {
        self.arrival
    }
    pub fn yard(&self) -> YardId {
        self.yard
    }
    pub fn boarding(&self) -> Boarding {
        self.boarding
    }
    pub fn minimum_ready_at(&self) -> Tick {
        self.minimum_ready
    }
    pub fn binding_digest(&self) -> ContentHash {
        self.binding
    }

    /// Combine a caller's terminal-work completion with the pinned transfer
    /// standard and handoff. The returned event still has to commit in the
    /// boarding replay; a timestamp alone is never a completed connection.
    pub fn readiness(
        &self,
        work_completed: Tick,
        order: ReadinessOrder,
    ) -> Result<ScheduledReadiness, ConnectionError> {
        if work_completed < self.arrival.committed_by.t {
            return Err(ConnectionError::WorkBeforeArrival {
                arrived: self.arrival.committed_by.t,
                completed: work_completed,
            });
        }
        Ok(ScheduledReadiness {
            boarding: self.boarding,
            car: self.arrival.car,
            at: self.minimum_ready.max(work_completed),
            order,
        })
    }
}

struct Selected<'a> {
    inbound: &'a CarryingLeg,
    outbound: &'a CarryingLeg,
    transfer: &'a Transfer,
    handoff_ready: Option<Tick>,
}

fn selected<'a>(input: &ConnectionInput<'a>) -> Result<Selected<'a>, ConnectionError> {
    if input.leg == 0 || input.leg >= input.trip.legs.len() {
        return Err(ConnectionError::MissingInboundLeg(input.leg));
    }
    if input.trip.legs.len() != input.witnesses.len() {
        return Err(ConnectionError::WitnessCount);
    }
    let before = input.witnesses[input.leg - 1];
    let after = input.witnesses[input.leg];
    let inbound = input
        .movements
        .get(before.movement)
        .ok_or(ConnectionError::MissingMovement(before.movement))?;
    let outbound = input
        .movements
        .get(after.movement)
        .ok_or(ConnectionError::MissingMovement(after.movement))?;
    check_leg(
        input.leg - 1,
        &input.trip.legs[input.leg - 1],
        inbound,
        input.trip.plan,
    )?;
    check_leg(
        input.leg,
        &input.trip.legs[input.leg],
        outbound,
        input.trip.plan,
    )?;
    let transfer = after
        .transfer
        .and_then(|index| input.transfers.get(index))
        .ok_or(ConnectionError::MissingTransfer)?;
    if transfer.inbound != before.movement || transfer.outbound != after.movement {
        return Err(ConnectionError::WrongTransfer);
    }
    if inbound.to != outbound.from {
        return Err(ConnectionError::DisconnectedTransfer);
    }
    let handoff_ready = match (transfer.handoff, input.trip.legs[input.leg - 1].handoff) {
        (None, None) if inbound.carrier == outbound.carrier => None,
        (Some(handoff), Some(id))
            if inbound.carrier != outbound.carrier
                && handoff.interchange == id
                && handoff.from == inbound.carrier
                && handoff.to == outbound.carrier =>
        {
            Some(handoff.eligible_at)
        }
        _ => return Err(ConnectionError::WrongHandoff),
    };
    Ok(Selected {
        inbound,
        outbound,
        transfer,
        handoff_ready,
    })
}

pub(super) fn check_leg(
    index: usize,
    leg: &TripLeg,
    movement: &CarryingLeg,
    plan: PlanVersionRef,
) -> Result<(), ConnectionError> {
    let invalid = |field| ConnectionError::InvalidTrip { leg: index, field };
    if movement.plan != plan || leg.run.plan != plan.plan || leg.run.version != plan.version {
        return Err(invalid("issuing plan"));
    }
    if leg.run != movement.board.run()
        || leg.run != movement.set_out.run()
        || leg.service != leg.run.service
        || leg.run_day != movement.board.run_day()
        || leg.run_day != movement.set_out.run_day()
    {
        return Err(invalid("service occurrence"));
    }
    if leg.board_at_stop != movement.board.stop() || leg.board_at_stop >= movement.set_out.stop() {
        return Err(invalid("stop"));
    }
    if leg.block != movement.block {
        return Err(invalid("block"));
    }
    if leg.yard != movement.from {
        return Err(invalid("yard"));
    }
    if movement.board.cutoff(leg.block) != Some(leg.cutoff) {
        return Err(invalid("cutoff"));
    }
    if leg.planned_depart != movement.board.departure()
        || leg.planned_arrive != movement.arrival
        || movement.arrival < leg.planned_depart
        || movement.arrival > movement.set_out.departure()
    {
        return Err(invalid("planned times"));
    }
    Ok(())
}

/// Resolve a selected connection only from committed terminal arrival facts.
/// Invalid identity mappings are refused even before arrival. `None` means the
/// physical train has not yet committed its terminal clearance; after it does,
/// a car absent from its captured consist is explicitly `NotCarried`.
pub fn bind_connection(
    replay: &MovementReplay,
    input: ConnectionInput<'_>,
) -> Result<Option<BoundConnection>, ConnectionError> {
    if input.epoch != replay.epoch().id() {
        return Err(ConnectionError::EpochMismatch {
            expected: input.epoch,
            actual: replay.epoch().id(),
        });
    }
    let selected = selected(&input)?;
    let mut yards = BTreeMap::new();
    let mut anchors = BTreeSet::new();
    for binding in input.yards {
        if yards.insert(binding.yard, binding.anchor).is_some() {
            return Err(ConnectionError::DuplicateYard(binding.yard));
        }
        if !anchors.insert(binding.anchor) {
            return Err(ConnectionError::DuplicateAnchor(binding.anchor));
        }
    }
    let origin = *yards
        .get(&selected.inbound.from)
        .ok_or(ConnectionError::MissingYard(selected.inbound.from))?;
    let terminal = *yards
        .get(&selected.inbound.to)
        .ok_or(ConnectionError::MissingYard(selected.inbound.to))?;
    let run = replay
        .script
        .runs
        .iter()
        .find(|run| run.train == input.service.train)
        .ok_or(ConnectionError::UnknownTrain(input.service.train))?;
    if input.service.run != selected.inbound.board.run()
        || input.service.board_at_stop != selected.inbound.board.stop()
        || input.service.set_out_at_stop != selected.inbound.set_out.stop()
    {
        return Err(ConnectionError::WrongService);
    }
    let first = run.steps.first().expect("admitted run is nonempty");
    let last = run.steps.last().expect("admitted run is nonempty");
    if first.from != origin {
        return Err(ConnectionError::WrongOrigin {
            expected: origin,
            actual: first.from,
        });
    }
    if last.to != terminal {
        return Err(ConnectionError::WrongTerminal {
            expected: terminal,
            actual: last.to,
        });
    }
    let carrier = replay
        .operating_plan()
        .and_then(|plan| {
            plan.assignments
                .iter()
                .find(|assignment| assignment.train == run.train)
                .and_then(|assignment| assignment.commercial_carrier)
        })
        .unwrap_or(run.railroad);
    if carrier != selected.inbound.carrier {
        return Err(ConnectionError::WrongCarrier {
            expected: selected.inbound.carrier,
            actual: carrier,
        });
    }
    let earliest = selected.inbound.board.departure().max(input.trip.built_at);
    if first.enter < earliest {
        return Err(ConnectionError::EarlyDeparture {
            earliest,
            actual: first.enter,
        });
    }
    if replay.roster().car(input.trip.car).is_none() {
        return Err(ConnectionError::UnknownCar(input.trip.car));
    }
    let arrived_train = replay.observations().any(|(_, event)| {
        event.train == run.train
            && event.stage == MovementStage::RearClear
            && event.step as usize + 1 == run.steps.len()
    });
    let mut arrival = None;
    for fact in replay.arrivals().filter(|fact| fact.train == run.train) {
        if fact.car == input.trip.car {
            arrival = Some(fact);
        }
    }
    let Some(arrival) = arrival else {
        return if arrived_train {
            Err(ConnectionError::NotCarried {
                train: run.train,
                car: input.trip.car,
            })
        } else {
            Ok(None)
        };
    };
    if arrival.at != terminal {
        return Err(ConnectionError::WrongTerminal {
            expected: terminal,
            actual: arrival.at,
        });
    }
    let mut minimum_ready = arrival
        .committed_by
        .t
        .checked_add(selected.transfer.standard)
        .map_err(|_| ConnectionError::TimeOverflow)?;
    if let Some(handoff) = selected.handoff_ready {
        minimum_ready = minimum_ready.max(handoff);
    }
    let boarding = Boarding {
        run: selected.outbound.board.run(),
        stop: selected.outbound.board.stop(),
        block: selected.outbound.block,
    };
    Ok(Some(BoundConnection {
        arrival,
        yard: selected.inbound.to,
        boarding,
        minimum_ready,
        binding: binding_digest(replay, &input, &selected, &yards, arrival),
    }))
}

fn binding_digest(
    replay: &MovementReplay,
    input: &ConnectionInput<'_>,
    selected: &Selected<'_>,
    yards: &BTreeMap<YardId, AnchorId>,
    arrival: CarArrival,
) -> ContentHash {
    let mut bytes = b"frr-kernel/physical-connection/v1\0".to_vec();
    bytes.extend_from_slice(replay.script_digest().as_bytes());
    bytes.extend_from_slice(&input.epoch.to_bytes());
    bytes.extend_from_slice(input.trip.digest().as_bytes());
    super::wire::write_len(&mut bytes, input.leg);
    bytes.extend_from_slice(&input.service.train.to_bytes());
    bytes.extend_from_slice(&input.service.run.to_bytes());
    bytes.extend_from_slice(&input.service.board_at_stop.to_be_bytes());
    bytes.extend_from_slice(&input.service.set_out_at_stop.to_be_bytes());
    super::wire::write_len(&mut bytes, yards.len());
    for (yard, anchor) in yards {
        bytes.extend_from_slice(&yard.to_bytes());
        bytes.extend_from_slice(&anchor.to_bytes());
    }
    // Bind resolved rows, not their incidental positions in evidence tables.
    movement_bytes(&mut bytes, selected.inbound);
    movement_bytes(&mut bytes, selected.outbound);
    bytes.extend_from_slice(&selected.transfer.standard.get().to_be_bytes());
    match selected.transfer.handoff {
        None => bytes.push(0),
        Some(handoff) => {
            bytes.push(1);
            bytes.extend_from_slice(&handoff.interchange.to_bytes());
            bytes.extend_from_slice(&handoff.from.to_bytes());
            bytes.extend_from_slice(&handoff.to.to_bytes());
            bytes.extend_from_slice(&handoff.eligible_at.to_bytes());
        }
    }
    bytes.extend_from_slice(&arrival.car.to_bytes());
    bytes.extend_from_slice(&arrival.train.to_bytes());
    bytes.extend_from_slice(&arrival.at.to_bytes());
    bytes.extend_from_slice(&arrival.committed_by.to_bytes());
    ContentHash::hash(&bytes)
}

pub(super) fn movement_bytes(bytes: &mut Vec<u8>, movement: &CarryingLeg) {
    bytes.extend_from_slice(&movement.plan.plan.to_bytes());
    bytes.extend_from_slice(&movement.plan.version.to_be_bytes());
    bytes.extend_from_slice(movement.plan.digest.as_bytes());
    stop_bytes(bytes, &movement.board);
    stop_bytes(bytes, &movement.set_out);
    bytes.extend_from_slice(&movement.from.to_bytes());
    bytes.extend_from_slice(&movement.to.to_bytes());
    bytes.extend_from_slice(&movement.carrier.to_bytes());
    bytes.extend_from_slice(&movement.block.to_bytes());
    bytes.extend_from_slice(&movement.arrival.to_bytes());
}

fn stop_bytes(bytes: &mut Vec<u8>, stop: &DatedStop) {
    bytes.extend_from_slice(&stop.run().to_bytes());
    bytes.extend_from_slice(&stop.stop().to_be_bytes());
    bytes.extend_from_slice(&stop.departure().to_bytes());
    super::wire::write_len(bytes, stop.cutoffs().len());
    for (block, cutoff) in stop.cutoffs() {
        bytes.extend_from_slice(&block.to_bytes());
        bytes.extend_from_slice(&cutoff.to_bytes());
    }
}
