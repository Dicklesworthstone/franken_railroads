//! Canonical boarding inputs, state and committed-output encodings.
use super::{BoardingDisposition, BoardingInput, BoardingOutcome, ReadinessCause, ReadinessOrder};
use crate::{EntityKey, EventKey, KernelFault, scheduler::Payload};
use frr_core::{ContentHash, key::EntityKindRegistry};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Event {
    Ready(u32, EntityKey),
    Close(u32),
    Supersede(u32),
    ImportReadiness(u32, EntityKey, EventKey),
}

impl Event {
    pub(super) fn row(self) -> u32 {
        match self {
            Self::Ready(row, _)
            | Self::Close(row)
            | Self::Supersede(row)
            | Self::ImportReadiness(row, ..) => row,
        }
    }
}

impl Payload for Event {
    // The only local same-tick activation is Yard -> Yard.
    const SAME_TICK: &'static [u8] = &[4];

    fn kind(&self) -> u8 {
        4
    }
    fn encode(&self) -> Vec<u8> {
        let tag = match self {
            Self::Ready(..) => 0,
            Self::Close(_) => 1,
            Self::Supersede(_) => 2,
            Self::ImportReadiness(..) => 3,
        };
        let mut bytes = vec![4, tag];
        bytes.extend_from_slice(&self.row().to_be_bytes());
        if let Self::Ready(_, car) | Self::ImportReadiness(_, car, _) = self {
            bytes.extend_from_slice(&car.to_bytes());
        }
        if let Self::ImportReadiness(_, _, cause) = self {
            bytes.extend_from_slice(&cause.to_bytes());
        }
        bytes
    }
    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        if bytes.len() < 6 || bytes[0] != 4 {
            return Err(KernelFault::InvalidSnapshot("boarding payload"));
        }
        let row = u32::from_be_bytes(bytes[2..6].try_into().expect("checked length"));
        match (bytes[1], bytes.len()) {
            (0, 14) | (3, 49) => {
                let registry = EntityKindRegistry::built_in()
                    .map_err(|_| KernelFault::InvalidSnapshot("entity registry"))?;
                let car = EntityKey::from_bytes(&bytes[6..14], registry)
                    .map_err(|_| KernelFault::InvalidSnapshot("boarding car"))?;
                if car.kind().code() != 3 {
                    return Err(KernelFault::InvalidSnapshot("boarding car kind"));
                }
                if bytes[1] == 0 {
                    Ok(Self::Ready(row, car))
                } else {
                    let cause = EventKey::from_bytes(&bytes[14..], registry)
                        .map_err(|_| KernelFault::InvalidSnapshot("boarding readiness cause"))?;
                    Ok(Self::ImportReadiness(row, car, cause))
                }
            }
            (1, 6) => Ok(Self::Close(row)),
            (2, 6) => Ok(Self::Supersede(row)),
            _ => Err(KernelFault::InvalidSnapshot("boarding payload")),
        }
    }
}

fn count(bytes: &mut Vec<u8>, count: usize) {
    bytes.extend_from_slice(&(count as u64).to_be_bytes());
}
fn option_key(bytes: &mut Vec<u8>, key: Option<EventKey>) {
    bytes.push(u8::from(key.is_some()));
    if let Some(key) = key {
        bytes.extend_from_slice(&key.to_bytes());
    }
}

pub(super) fn input_digest(input: &BoardingInput) -> ContentHash {
    let mut bytes = b"frr-kernel/boarding-input/v1\0".to_vec();
    bytes.extend_from_slice(input.input.as_bytes());
    bytes.extend_from_slice(&input.epoch.to_bytes());
    count(&mut bytes, input.rows.len());
    for row in &input.rows {
        bytes.extend_from_slice(&row.stop.run().to_bytes());
        bytes.extend_from_slice(&row.stop.stop().to_be_bytes());
        bytes.extend_from_slice(&row.block.to_bytes());
        bytes.extend_from_slice(&row.stop.departure().to_bytes());
        count(&mut bytes, row.stop.cutoffs().len());
        for (block, cutoff) in row.stop.cutoffs() {
            bytes.extend_from_slice(&block.to_bytes());
            bytes.extend_from_slice(&cutoff.to_bytes());
        }
        bytes.push(u8::from(row.superseded_at.is_some()));
        if let Some(at) = row.superseded_at {
            bytes.extend_from_slice(&at.to_bytes());
        }
        count(&mut bytes, row.cars.len());
        for car in &row.cars {
            bytes.extend_from_slice(&car.to_bytes());
        }
    }
    count(&mut bytes, input.readiness.len());
    for ready in &input.readiness {
        bytes.extend_from_slice(&ready.boarding.run.to_bytes());
        bytes.extend_from_slice(&ready.boarding.stop.to_be_bytes());
        bytes.extend_from_slice(&ready.boarding.block.to_bytes());
        bytes.extend_from_slice(&ready.car.to_bytes());
        bytes.extend_from_slice(&ready.at.to_bytes());
        bytes.push(match ready.order {
            ReadinessOrder::BeforeClose => 0,
            ReadinessOrder::AfterClose => 1,
        });
    }
    ContentHash::hash(&bytes)
}

pub(super) fn bind_causes(input: ContentHash, causes: &[ReadinessCause]) -> ContentHash {
    if causes.is_empty() {
        return input;
    }
    let mut bytes = b"frr-kernel/boarding-with-causes/v2\0".to_vec();
    bytes.extend_from_slice(input.as_bytes());
    count(&mut bytes, causes.len());
    for cause in causes {
        bytes.extend_from_slice(&cause.boarding.run.to_bytes());
        bytes.extend_from_slice(&cause.boarding.stop.to_be_bytes());
        bytes.extend_from_slice(&cause.boarding.block.to_bytes());
        bytes.extend_from_slice(&cause.car.to_bytes());
        bytes.extend_from_slice(&cause.committed_by.to_bytes());
    }
    ContentHash::hash(&bytes)
}

pub(super) fn state(closed: Option<EventKey>, superseded: Option<EventKey>) -> Vec<u8> {
    let mut bytes = b"frr-kernel/boarding-state/v1\0".to_vec();
    option_key(&mut bytes, closed);
    option_key(&mut bytes, superseded);
    bytes
}

pub(super) fn observation(event: Event, at: EventKey, outcomes: &[BoardingOutcome]) -> Vec<u8> {
    let mut bytes = b"frr-kernel/boarding-observation/v1\0".to_vec();
    bytes.extend_from_slice(&event.encode());
    bytes.extend_from_slice(&at.to_bytes());
    count(&mut bytes, outcomes.len());
    for outcome in outcomes {
        bytes.extend_from_slice(&outcome.car.to_bytes());
        option_key(&mut bytes, outcome.ready_event);
        bytes.push(match outcome.disposition {
            BoardingDisposition::Boarded => 0,
            BoardingDisposition::Missed => 1,
            BoardingDisposition::Superseded => 2,
        });
    }
    bytes
}
