//! Canonical source binding, scheduler records and unloading observations.

use super::{Progress, UnloadingSite, Work};
use crate::{EventKey, KernelFault, entity::Car, movement::MovementReplay, scheduler::Payload};
use frr_core::{ContentHash, key::RailroadId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Event {
    Start(u32),
    Place(u32),
    Finish(u32),
    Report(u32),
    ReloadPlace(u32, ContentHash),
    ReloadFinish(u32, ContentHash),
}

impl Event {
    pub(super) fn index(self) -> u32 {
        match self {
            Self::Start(i) | Self::Place(i) | Self::Finish(i) | Self::Report(i) => i,
            Self::ReloadPlace(i, _) | Self::ReloadFinish(i, _) => i,
        }
    }
}

impl Payload for Event {
    fn kind(&self) -> u8 {
        4
    }
    fn encode(&self) -> Vec<u8> {
        let mut bytes = vec![
            4,
            b'U',
            match self {
                Self::Start(_) => 0,
                Self::Place(_) => 1,
                Self::Finish(_) => 2,
                Self::Report(_) => 3,
                Self::ReloadPlace(..) => 4,
                Self::ReloadFinish(..) => 5,
            },
        ];
        bytes.extend_from_slice(&self.index().to_be_bytes());
        if let Self::ReloadPlace(_, binding) | Self::ReloadFinish(_, binding) = self {
            bytes.extend_from_slice(binding.as_bytes());
        }
        bytes
    }
    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        let invalid = || KernelFault::InvalidSnapshot("unloading event");
        if bytes.len() < 7 || bytes[..2] != [4, b'U'] {
            return Err(invalid());
        }
        let index = u32::from_be_bytes(bytes[3..7].try_into().expect("checked index bytes"));
        if bytes[2] <= 3 && bytes.len() != 7 {
            return Err(invalid());
        }
        match bytes[2] {
            0 => Ok(Self::Start(index)),
            1 => Ok(Self::Place(index)),
            2 => Ok(Self::Finish(index)),
            3 => Ok(Self::Report(index)),
            4 | 5 => {
                let binding = ContentHash::from_slice(&bytes[7..]).map_err(|_| invalid())?;
                Ok(if bytes[2] == 4 {
                    Self::ReloadPlace(index, binding)
                } else {
                    Self::ReloadFinish(index, binding)
                })
            }
            _ => Err(invalid()),
        }
    }
}

fn count(bytes: &mut Vec<u8>, count: usize) {
    bytes.extend_from_slice(&(count as u64).to_be_bytes());
}

fn optional_key(bytes: &mut Vec<u8>, key: Option<EventKey>) {
    bytes.push(u8::from(key.is_some()));
    if let Some(key) = key {
        bytes.extend_from_slice(&key.to_bytes());
    }
}

pub(super) fn car(car: &Car, custodian: RailroadId, progress: Progress) -> Vec<u8> {
    let mut bytes = b"frr-kernel/unloading-car/v1\0".to_vec();
    bytes.extend_from_slice(&car.key.to_bytes());
    bytes.extend_from_slice(&car.tare.get().to_be_bytes());
    bytes.extend_from_slice(&car.load.get().to_be_bytes());
    bytes.extend_from_slice(&car.length.get().to_be_bytes());
    bytes.extend_from_slice(&custodian.to_bytes());
    for event in [
        progress.started,
        progress.placed,
        progress.completed,
        progress.reported,
    ] {
        optional_key(&mut bytes, event);
    }
    bytes
}

pub(super) fn pool(busy: &[Option<u32>]) -> Vec<u8> {
    let mut bytes = b"frr-kernel/unloading-spots/v1\0".to_vec();
    count(&mut bytes, busy.len());
    for occupant in busy {
        bytes.push(u8::from(occupant.is_some()));
        if let Some(index) = occupant {
            bytes.extend_from_slice(&index.to_be_bytes());
        }
    }
    bytes
}

fn work(bytes: &mut Vec<u8>, row: &Work) {
    bytes.extend_from_slice(&row.job.car.to_bytes());
    bytes.extend_from_slice(&row.job.train.to_bytes());
    bytes.extend_from_slice(&row.job.site.to_bytes());
    bytes.extend_from_slice(&row.job.spot_duration.get().to_be_bytes());
    bytes.extend_from_slice(&row.job.unload_duration.get().to_be_bytes());
    bytes.extend_from_slice(&row.job.report_delay.get().to_be_bytes());
    bytes.extend_from_slice(&row.arrival.at.to_bytes());
    bytes.extend_from_slice(&row.arrival.committed_by.to_bytes());
    bytes.extend_from_slice(&row.set_out.to_bytes());
    bytes.extend_from_slice(&row.custodian.to_bytes());
    bytes.extend_from_slice(&row.car.tare.get().to_be_bytes());
    bytes.extend_from_slice(&row.car.load.get().to_be_bytes());
    bytes.extend_from_slice(&row.car.length.get().to_be_bytes());
    count(bytes, row.pool);
    bytes.extend_from_slice(&row.spot.to_be_bytes());
    for time in [row.start, row.place, row.finish, row.report] {
        bytes.extend_from_slice(&time.to_bytes());
    }
}

pub(super) fn input(
    source: &MovementReplay,
    sites: &[UnloadingSite],
    rows: &[Work],
) -> ContentHash {
    let mut bytes = b"frr-kernel/unloading-input/v1\0".to_vec();
    bytes.extend_from_slice(&source.epoch().to_bytes());
    bytes.extend_from_slice(source.script_digest().as_bytes());
    bytes.extend_from_slice(source.report().trace.as_bytes());
    bytes.extend_from_slice(source.checkpoint().digest().as_bytes());
    count(&mut bytes, sites.len());
    for site in sites {
        bytes.extend_from_slice(&site.site.to_bytes());
        bytes.extend_from_slice(&site.anchor.to_bytes());
        bytes.extend_from_slice(&site.spots.to_be_bytes());
    }
    count(&mut bytes, rows.len());
    for row in rows {
        work(&mut bytes, row);
    }
    ContentHash::hash(&bytes)
}

pub(super) fn observation(event: Event, row: &Work, key: EventKey) -> Vec<u8> {
    let mut bytes = b"frr-kernel/unloading-event/v1\0".to_vec();
    bytes.extend_from_slice(&event.encode());
    bytes.extend_from_slice(&row.job.car.to_bytes());
    bytes.extend_from_slice(&row.job.train.to_bytes());
    bytes.extend_from_slice(&row.job.site.to_bytes());
    bytes.extend_from_slice(&row.arrival.committed_by.to_bytes());
    bytes.extend_from_slice(&row.set_out.to_bytes());
    bytes.extend_from_slice(&row.custodian.to_bytes());
    bytes.extend_from_slice(&row.spot.to_be_bytes());
    bytes.extend_from_slice(&key.to_bytes());
    if matches!(event, Event::Finish(_)) {
        bytes.extend_from_slice(&row.car.load.get().to_be_bytes());
    }
    bytes
}
