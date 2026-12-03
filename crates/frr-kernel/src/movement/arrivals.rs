//! Terminal arrival facts captured with the committing rear-clearance event.

use super::{MovementError, MovementEvent, MovementReplay, MovementScript, MovementStage};
use crate::{EventKey, KernelFault, scheduler::Payload};
use frr_core::key::{EntityKey, EntityKindRegistry};
use frr_net_schema::AnchorId;

const MOVEMENT_BYTES: usize = 10;
const ARRIVAL_TAG: &[u8] = b"frr-kernel/terminal-arrival/v1\0";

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

/// Keep one observation per movement event. Only the final rear-clearance
/// observation carries a terminal anchor and its actual ordered consist.
/// The caller stages these bytes in the same transaction as tail clearance.
pub(super) fn encode(
    script: &MovementScript,
    event: MovementEvent,
) -> Result<Vec<u8>, MovementError> {
    let mut bytes = event.encode();
    let run = script
        .runs
        .get(event.run as usize)
        .ok_or(MovementError::Snapshot)?;
    if event.stage != MovementStage::RearClear || event.step as usize + 1 != run.steps.len() {
        return Ok(bytes);
    }
    let terminal = run.steps.last().ok_or(MovementError::Snapshot)?.to;
    let consist = script
        .roster
        .consist(run.train)
        .ok_or(MovementError::Snapshot)?;
    bytes.extend_from_slice(ARRIVAL_TAG);
    bytes.extend_from_slice(&terminal.to_bytes());
    super::wire::write_len(&mut bytes, consist.cars.len());
    for car in &consist.cars {
        bytes.extend_from_slice(&car.to_bytes());
    }
    Ok(bytes)
}

struct TerminalPayload<'a> {
    at: AnchorId,
    cars: &'a [u8],
}

/// A borrowed view of the movement and its optional terminal-car payload.
pub(super) struct DecodedObservation<'a> {
    pub(super) event: MovementEvent,
    terminal: Option<TerminalPayload<'a>>,
}

pub(super) fn decode(bytes: &[u8]) -> Result<DecodedObservation<'_>, KernelFault> {
    let invalid = || KernelFault::InvalidSnapshot("terminal arrival observation");
    let (movement, suffix) = bytes.split_at_checked(MOVEMENT_BYTES).ok_or_else(invalid)?;
    let event = MovementEvent::decode(movement)?;
    if suffix.is_empty() {
        return Ok(DecodedObservation {
            event,
            terminal: None,
        });
    }
    if event.stage != MovementStage::RearClear {
        return Err(invalid());
    }
    let payload = suffix.strip_prefix(ARRIVAL_TAG).ok_or_else(invalid)?;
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
        terminal: Some(TerminalPayload { at: anchor, cars }),
    })
}

impl MovementReplay {
    /// Committed terminal arrivals in event order, then front-to-rear consist
    /// order. No arrival is exposed at head exit or at an intermediate clearance.
    /// Read the captured membership, never the possibly changed current roster.
    pub fn arrivals(&self) -> impl Iterator<Item = CarArrival> + '_ {
        let registry = EntityKindRegistry::built_in().expect("validated entity registry");
        self.scheduler.observations().iter().flat_map(move |row| {
            let observation = decode(&row.body).expect("validated movement observation");
            observation.terminal.into_iter().flat_map(move |terminal| {
                terminal
                    .cars
                    .as_chunks::<8>()
                    .0
                    .iter()
                    .map(move |car| CarArrival {
                        car: EntityKey::from_bytes(car, registry).expect("validated arrival car"),
                        train: row.source.target,
                        at: terminal.at,
                        committed_by: row.source,
                    })
            })
        })
    }
}
