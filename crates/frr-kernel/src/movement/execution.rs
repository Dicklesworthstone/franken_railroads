//! Credit a freight connection only after the eligible car actually departs.
//!
//! The caller supplies the currently active checked trip and its actual issue
//! tick. This bounded adapter supports complete, same-plan carrying legs; it
//! does not enact plan adoption or migrate in-flight leases. Both physical
//! membership and cutoff eligibility are read from validated replay objects.

use super::{
    CarArrival, CarDeparture, MovementReplay, MovementStage,
    connection::{
        ConnectionError, TrainServiceBinding, YardAnchorBinding, check_leg, movement_bytes,
    },
};
use crate::{
    EventKey,
    boarding::{BoardingDisposition, BoardingOutcome, BoardingReplay},
};
use frr_core::{
    ContentHash,
    ids::ScenarioEpochId,
    key::{EntityKey, YardId},
    time::Tick,
};
use frr_net_schema::AnchorId;
use frr_plan::{
    check::{
        connections::Boarding,
        itinerary::{CarryingLeg, LegWitness},
    },
    schema::TripPlan,
};
use std::collections::{BTreeMap, BTreeSet};

/// Evidence for one leg of an active, independently checked itinerary.
///
/// `activated_at` is the actual initial issue or replacement adoption tick,
/// not a planned departure. The integrating session authenticates that tick
/// and the active revision. A tick floor cannot prove within-tick issue order;
/// readiness and closure, which have actual keys, use strict EventKey order.
#[derive(Clone, Copy)]
pub struct ExecutionInput<'a> {
    pub epoch: ScenarioEpochId,
    pub service: TrainServiceBinding,
    pub yards: &'a [YardAnchorBinding],
    pub trip: &'a TripPlan,
    pub witnesses: &'a [LegWitness],
    pub movements: &'a [CarryingLeg],
    pub leg: usize,
    pub activated_at: Tick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionStatus {
    AwaitingBoarding,
    Missed,
    Superseded,
    EligibleAwaitingDeparture,
    /// The booked physical train departed without this car.
    NotCarried,
    Departed,
    /// The car reached the carrying leg's terminal, not a customer delivery.
    Arrived,
}

/// A made connection, constructed only from authentic committed facts.
/// The identity does not change when a later arrival or switch commits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConnectionMade {
    boarding: Boarding,
    departure: CarDeparture,
    ready_by: EventKey,
    closed_by: EventKey,
    trip: ContentHash,
    leg: usize,
    binding: ContentHash,
}

impl ConnectionMade {
    pub fn boarding(&self) -> Boarding {
        self.boarding
    }
    pub fn departure(&self) -> CarDeparture {
        self.departure
    }
    pub fn ready_by(&self) -> EventKey {
        self.ready_by
    }
    pub fn closed_by(&self) -> EventKey {
        self.closed_by
    }
    pub fn trip_digest(&self) -> ContentHash {
        self.trip
    }
    pub fn leg(&self) -> usize {
        self.leg
    }
    pub fn binding_digest(&self) -> ContentHash {
        self.binding
    }
}

/// Observation of one booked leg at the two supplied replay prefixes.
/// Actual carriage remains visible even when the attempt missed its close,
/// but only `connection` credits a made connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LegExecution {
    pub status: ExecutionStatus,
    pub car: EntityKey,
    pub train: EntityKey,
    pub boarding: Boarding,
    pub outcome: Option<BoardingOutcome>,
    pub departure: Option<CarDeparture>,
    pub arrival: Option<CarArrival>,
    pub connection: Option<ConnectionMade>,
    /// Stable input binding, independent of how far either source has run.
    pub binding: ContentHash,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionError {
    Connection(ConnectionError),
    MissingLeg(usize),
    BoardingEpoch {
        expected: ScenarioEpochId,
        actual: ScenarioEpochId,
    },
    MissingBoarding(Boarding),
    WrongBoardingStop(Boarding),
    CarNotBooked {
        boarding: Boarding,
        car: EntityKey,
    },
    ActivationBeforeIssue {
        issued: Tick,
        activated: Tick,
    },
    ActivationAfterClose {
        activated: Tick,
        cutoff: Tick,
    },
    DepartureBeforeBoarding {
        departure: EventKey,
        ready: EventKey,
        close: EventKey,
    },
    InvalidBoarding,
    InconsistentCarriage,
}
impl From<ConnectionError> for ExecutionError {
    fn from(value: ConnectionError) -> Self {
        Self::Connection(value)
    }
}
impl std::fmt::Display for ExecutionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "physical freight execution: {self:?}")
    }
}
impl std::error::Error for ExecutionError {}

fn selected<'a>(input: &ExecutionInput<'a>) -> Result<&'a CarryingLeg, ExecutionError> {
    let leg = input
        .trip
        .legs
        .get(input.leg)
        .ok_or(ExecutionError::MissingLeg(input.leg))?;
    if input.witnesses.len() != input.trip.legs.len() {
        return Err(ConnectionError::WitnessCount.into());
    }
    let witness = input.witnesses[input.leg];
    let movement = input
        .movements
        .get(witness.movement)
        .ok_or(ConnectionError::MissingMovement(witness.movement))?;
    check_leg(input.leg, leg, movement, input.trip.plan)?;
    if input.activated_at < input.trip.built_at {
        return Err(ExecutionError::ActivationBeforeIssue {
            issued: input.trip.built_at,
            activated: input.activated_at,
        });
    }
    if input.activated_at > leg.cutoff {
        return Err(ExecutionError::ActivationAfterClose {
            activated: input.activated_at,
            cutoff: leg.cutoff,
        });
    }
    Ok(movement)
}

fn bind(
    replay: &MovementReplay,
    boarding: &BoardingReplay,
    input: &ExecutionInput<'_>,
    movement: &CarryingLeg,
) -> Result<BTreeMap<YardId, AnchorId>, ExecutionError> {
    if input.epoch != replay.epoch().id() {
        return Err(ConnectionError::EpochMismatch {
            expected: input.epoch,
            actual: replay.epoch().id(),
        }
        .into());
    }
    if input.epoch != boarding.epoch().id() {
        return Err(ExecutionError::BoardingEpoch {
            expected: input.epoch,
            actual: boarding.epoch().id(),
        });
    }
    let identity = Boarding {
        run: movement.board.run(),
        stop: movement.board.stop(),
        block: movement.block,
    };
    let row = boarding
        .row(identity)
        .ok_or(ExecutionError::MissingBoarding(identity))?;
    if row.stop != movement.board {
        return Err(ExecutionError::WrongBoardingStop(identity));
    }
    if !row.cars.contains(&input.trip.car) {
        return Err(ExecutionError::CarNotBooked {
            boarding: identity,
            car: input.trip.car,
        });
    }

    let mut yards = BTreeMap::new();
    let mut anchors = BTreeSet::new();
    for mapping in input.yards {
        if yards.insert(mapping.yard, mapping.anchor).is_some() {
            return Err(ConnectionError::DuplicateYard(mapping.yard).into());
        }
        if !anchors.insert(mapping.anchor) {
            return Err(ConnectionError::DuplicateAnchor(mapping.anchor).into());
        }
    }
    let origin = *yards
        .get(&movement.from)
        .ok_or(ConnectionError::MissingYard(movement.from))?;
    let terminal = *yards
        .get(&movement.to)
        .ok_or(ConnectionError::MissingYard(movement.to))?;
    if input.service.run != movement.board.run()
        || input.service.board_at_stop != movement.board.stop()
        || input.service.set_out_at_stop != movement.set_out.stop()
    {
        return Err(ConnectionError::WrongService.into());
    }
    if replay.roster().car(input.trip.car).is_none() {
        return Err(ConnectionError::UnknownCar(input.trip.car).into());
    }
    let run = replay
        .script
        .runs
        .iter()
        .find(|run| run.train == input.service.train);
    let Some(run) = run else {
        // A declared freight formation may remain at the terminal when every
        // offered car misses its cutoff. The boarding is still observable,
        // while absence of a run supplies no departure or arrival evidence.
        let carrier = replay
            .roster()
            .formation_custodian(input.service.train)
            .ok_or(ConnectionError::UnknownTrain(input.service.train))?;
        if carrier != movement.carrier {
            return Err(ConnectionError::WrongCarrier {
                expected: movement.carrier,
                actual: carrier,
            }
            .into());
        }
        return Ok(yards);
    };
    let first = run.steps.first().expect("admitted nonempty physical run");
    let last = run.steps.last().expect("admitted nonempty physical run");
    if first.from != origin {
        return Err(ConnectionError::WrongOrigin {
            expected: origin,
            actual: first.from,
        }
        .into());
    }
    if last.to != terminal {
        return Err(ConnectionError::WrongTerminal {
            expected: terminal,
            actual: last.to,
        }
        .into());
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
    if carrier != movement.carrier {
        return Err(ConnectionError::WrongCarrier {
            expected: movement.carrier,
            actual: carrier,
        }
        .into());
    }
    let earliest = movement
        .board
        .departure()
        .max(input.trip.built_at)
        .max(input.activated_at);
    if first.enter < earliest {
        return Err(ConnectionError::EarlyDeparture {
            earliest,
            actual: first.enter,
        }
        .into());
    }
    Ok(yards)
}

/// Join committed eligibility and actual carriage on the exact booked leg.
/// No supplied CarDeparture or BoardingOutcome is trusted. A held train earns
/// no connection; a departed train without the car yields NotCarried; a miss
/// remains a miss even if this or another train later carries the car.
pub fn observe_execution(
    replay: &MovementReplay,
    boarding_replay: &BoardingReplay,
    input: ExecutionInput<'_>,
) -> Result<LegExecution, ExecutionError> {
    let movement = selected(&input)?;
    let yards = bind(replay, boarding_replay, &input, movement)?;
    let boarding = Boarding {
        run: movement.board.run(),
        stop: movement.board.stop(),
        block: movement.block,
    };
    let binding = binding_digest(replay, boarding_replay, &input, movement, &yards);
    let outcome = boarding_replay
        .outcomes()
        .iter()
        .find(|row| row.boarding == boarding && row.car == input.trip.car)
        .copied();
    let departure = replay
        .departures()
        .find(|fact| fact.train == input.service.train && fact.car == input.trip.car);
    let arrival = replay
        .arrivals()
        .find(|fact| fact.train == input.service.train && fact.car == input.trip.car);
    if arrival.is_some() && departure.is_none() {
        return Err(ExecutionError::InconsistentCarriage);
    }
    let mut observed = LegExecution {
        status: ExecutionStatus::AwaitingBoarding,
        car: input.trip.car,
        train: input.service.train,
        boarding,
        outcome,
        departure,
        arrival,
        connection: None,
        binding,
    };
    let Some(outcome) = outcome else {
        return Ok(observed);
    };
    observed.status = match outcome.disposition {
        BoardingDisposition::Missed => ExecutionStatus::Missed,
        BoardingDisposition::Superseded => ExecutionStatus::Superseded,
        BoardingDisposition::Boarded => {
            let Some(departure) = departure else {
                observed.status = if replay.observations().any(|(_, event)| {
                    event.train == input.service.train
                        && event.stage == MovementStage::Enter
                        && event.step == 0
                }) {
                    ExecutionStatus::NotCarried
                } else {
                    ExecutionStatus::EligibleAwaitingDeparture
                };
                return Ok(observed);
            };
            let ready = outcome.ready_event.ok_or(ExecutionError::InvalidBoarding)?;
            if ready >= outcome.close_event
                || boarding_replay.ready_event(boarding, input.trip.car) != Some(ready)
            {
                return Err(ExecutionError::InvalidBoarding);
            }
            if departure.committed_by <= outcome.close_event || departure.committed_by <= ready {
                return Err(ExecutionError::DepartureBeforeBoarding {
                    departure: departure.committed_by,
                    ready,
                    close: outcome.close_event,
                });
            }
            if arrival.is_some_and(|arrival| arrival.committed_by <= departure.committed_by) {
                return Err(ExecutionError::InconsistentCarriage);
            }
            let mut bytes = b"frr-kernel/made-connection/v1\0".to_vec();
            bytes.extend_from_slice(binding.as_bytes());
            bytes.extend_from_slice(&departure.committed_by.to_bytes());
            bytes.extend_from_slice(&ready.to_bytes());
            bytes.extend_from_slice(&outcome.close_event.to_bytes());
            observed.connection = Some(ConnectionMade {
                boarding,
                departure,
                ready_by: ready,
                closed_by: outcome.close_event,
                trip: input.trip.digest(),
                leg: input.leg,
                binding: ContentHash::hash(&bytes),
            });
            if arrival.is_some() {
                ExecutionStatus::Arrived
            } else {
                ExecutionStatus::Departed
            }
        }
    };
    Ok(observed)
}

fn binding_digest(
    replay: &MovementReplay,
    boarding: &BoardingReplay,
    input: &ExecutionInput<'_>,
    movement: &CarryingLeg,
    yards: &BTreeMap<YardId, AnchorId>,
) -> ContentHash {
    let mut bytes = b"frr-kernel/physical-leg-execution/v1\0".to_vec();
    bytes.extend_from_slice(replay.script_digest().as_bytes());
    bytes.extend_from_slice(boarding.input_digest().as_bytes());
    bytes.extend_from_slice(&input.epoch.to_bytes());
    bytes.extend_from_slice(input.trip.digest().as_bytes());
    super::wire::write_len(&mut bytes, input.leg);
    bytes.extend_from_slice(&input.activated_at.to_bytes());
    bytes.extend_from_slice(&input.service.train.to_bytes());
    bytes.extend_from_slice(&input.service.run.to_bytes());
    bytes.extend_from_slice(&input.service.board_at_stop.to_be_bytes());
    bytes.extend_from_slice(&input.service.set_out_at_stop.to_be_bytes());
    super::wire::write_len(&mut bytes, yards.len());
    for (yard, anchor) in yards {
        bytes.extend_from_slice(&yard.to_bytes());
        bytes.extend_from_slice(&anchor.to_bytes());
    }
    movement_bytes(&mut bytes, movement);
    ContentHash::hash(&bytes)
}
