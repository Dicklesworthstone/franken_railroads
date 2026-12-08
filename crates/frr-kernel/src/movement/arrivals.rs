//! Car membership captured at committed origin and terminal boundaries.

use super::{MovementError, MovementEvent, MovementReplay, MovementScript, MovementStage};
use crate::{EventKey, KernelFault, scheduler::Payload};
use frr_core::key::{EntityKey, EntityKindRegistry};
use frr_net_schema::AnchorId;

const MOVEMENT_BYTES: usize = 10;
const ARRIVAL_TAG: &[u8] = b"frr-kernel/terminal-arrival/v1\0";
const DEPARTURE_TAG: &[u8] = b"frr-kernel/origin-departure/v1\0";

/// A car that was aboard when its train fully cleared its terminal boundary.
///
/// This is a committed movement fact, not a setout, a yard-work completion or
/// a delivery. The car may still be on the train. `at` is the terminal network
/// anchor; any mapping to a yard or service occurrence belongs to the caller.
/// The exact membership survives subsequent switches and checkpoint restore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarArrival {
    pub car: EntityKey,
    pub train: EntityKey,
    pub at: AnchorId,
    pub committed_by: EventKey,
}

/// A car that actually left its origin on the train's first committed entry.
///
/// Membership is captured after committed predeparture switching and after
/// movement admission succeeds. This is neither a forecast nor a boarding
/// eligibility decision. Later setouts and pickups cannot rewrite the fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarDeparture {
    pub car: EntityKey,
    pub train: EntityKey,
    pub at: AnchorId,
    pub committed_by: EventKey,
}

/// Keep one observation per movement event. Capture the actual ordered consist
/// only at first entry or final rear clearance, in that event's transaction.
pub(super) fn encode(
    script: &MovementScript,
    event: MovementEvent,
) -> Result<Vec<u8>, MovementError> {
    let mut bytes = event.encode();
    let run = script
        .runs
        .get(event.run as usize)
        .ok_or(MovementError::Snapshot)?;
    // A positioning train still commits every physical movement observation,
    // but there are no freight-car departure or arrival facts to manufacture.
    // Its named locomotive custody commits through the power adapter.
    if script.roster.is_locomotive_only(run.train) {
        return Ok(bytes);
    }
    let (tag, at) = match event.stage {
        MovementStage::Enter if event.step == 0 => (
            DEPARTURE_TAG,
            run.steps.first().ok_or(MovementError::Snapshot)?.from,
        ),
        MovementStage::RearClear if event.step as usize + 1 == run.steps.len() => (
            ARRIVAL_TAG,
            run.steps.last().ok_or(MovementError::Snapshot)?.to,
        ),
        _ => return Ok(bytes),
    };
    let consist = script
        .roster
        .consist(run.train)
        .ok_or(MovementError::Snapshot)?;
    bytes.extend_from_slice(tag);
    bytes.extend_from_slice(&at.to_bytes());
    super::wire::write_len(&mut bytes, consist.cars.len());
    for car in &consist.cars {
        bytes.extend_from_slice(&car.to_bytes());
    }
    Ok(bytes)
}

struct BoundaryPayload<'a> {
    at: AnchorId,
    cars: &'a [u8],
}

/// A borrowed view of the movement and its optional boundary-car payload.
pub(super) struct DecodedObservation<'a> {
    pub(super) event: MovementEvent,
    boundary: Option<BoundaryPayload<'a>>,
}

pub(super) fn decode(bytes: &[u8]) -> Result<DecodedObservation<'_>, KernelFault> {
    let invalid = || KernelFault::InvalidSnapshot("car boundary observation");
    let (movement, suffix) = bytes.split_at_checked(MOVEMENT_BYTES).ok_or_else(invalid)?;
    let event = MovementEvent::decode(movement)?;
    if suffix.is_empty() {
        return Ok(DecodedObservation {
            event,
            boundary: None,
        });
    }
    let tag = match event.stage {
        MovementStage::Enter if event.step == 0 => DEPARTURE_TAG,
        MovementStage::RearClear => ARRIVAL_TAG,
        _ => return Err(invalid()),
    };
    let payload = suffix.strip_prefix(tag).ok_or_else(invalid)?;
    let (header, cars) = payload.split_at_checked(24).ok_or_else(invalid)?;
    let anchor = AnchorId::new(u128::from_be_bytes(
        header[..16].try_into().expect("fixed anchor field"),
    ));
    let count = u64::from_be_bytes(header[16..].try_into().expect("fixed count field"));
    let count = usize::try_from(count).map_err(|_| invalid())?;
    if count == 0 || count.checked_mul(8) != Some(cars.len()) {
        return Err(invalid());
    }
    Ok(DecodedObservation {
        event,
        boundary: Some(BoundaryPayload { at: anchor, cars }),
    })
}

struct CarBoundary {
    car: EntityKey,
    train: EntityKey,
    at: AnchorId,
    committed_by: EventKey,
}

impl MovementReplay {
    fn boundary_cars(&self, stage: MovementStage) -> impl Iterator<Item = CarBoundary> + '_ {
        let registry = EntityKindRegistry::built_in().expect("validated entity registry");
        self.movement_observations.iter().flat_map(move |&index| {
            let row = &self.scheduler.observations()[index];
            let observation = decode(&row.body).expect("validated movement observation");
            let boundary = if observation.event.stage == stage {
                observation.boundary
            } else {
                None
            };
            boundary.into_iter().flat_map(move |boundary| {
                boundary
                    .cars
                    .as_chunks::<8>()
                    .0
                    .iter()
                    .map(move |car| CarBoundary {
                        car: EntityKey::from_bytes(car, registry).expect("validated boundary car"),
                        train: row.source.target,
                        at: boundary.at,
                        committed_by: row.source,
                    })
            })
        })
    }

    /// Committed terminal arrivals in event order, then front-to-rear consist
    /// order. No arrival is exposed at head exit or at an intermediate clearance.
    /// Read the captured membership, never the possibly changed current roster.
    pub fn arrivals(&self) -> impl Iterator<Item = CarArrival> + '_ {
        self.boundary_cars(MovementStage::RearClear)
            .map(|fact| CarArrival {
                car: fact.car,
                train: fact.train,
                at: fact.at,
                committed_by: fact.committed_by,
            })
    }

    /// Actual departing cars in event order, then front-to-rear consist order.
    /// Exactly the first committed entry records membership; later route
    /// entries and postarrival changes do not create additional departures.
    pub fn departures(&self) -> impl Iterator<Item = CarDeparture> + '_ {
        self.boundary_cars(MovementStage::Enter)
            .map(|fact| CarDeparture {
                car: fact.car,
                train: fact.train,
                at: fact.at,
                committed_by: fact.committed_by,
            })
    }
}
