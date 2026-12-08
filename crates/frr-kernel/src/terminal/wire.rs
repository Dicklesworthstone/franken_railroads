//! Canonical terminal job inputs, occupied servers and committed work.

use super::{TerminalSpec, Work};
use crate::{
    EventKey, KernelFault,
    movement::{CarArrival, MovementReplay},
    scheduler::Payload,
};
use frr_core::ContentHash;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Event {
    Start(u32),
    Finish(u32),
}

impl Event {
    pub(super) fn index(self) -> u32 {
        match self {
            Self::Start(index) | Self::Finish(index) => index,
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
            match self {
                Self::Start(_) => 0,
                Self::Finish(_) => 1,
            },
        ];
        bytes.extend_from_slice(&self.index().to_be_bytes());
        bytes
    }
    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        if bytes.len() != 6 || bytes[0] != 4 {
            return Err(KernelFault::InvalidSnapshot("terminal work payload"));
        }
        let index = u32::from_be_bytes(bytes[2..].try_into().expect("checked index length"));
        match bytes[1] {
            0 => Ok(Self::Start(index)),
            1 => Ok(Self::Finish(index)),
            _ => Err(KernelFault::InvalidSnapshot("terminal work kind")),
        }
    }
}

fn count(bytes: &mut Vec<u8>, value: usize) {
    bytes.extend_from_slice(&(value as u64).to_be_bytes());
}

fn arrival(bytes: &mut Vec<u8>, value: CarArrival) {
    bytes.extend_from_slice(&value.car.to_bytes());
    bytes.extend_from_slice(&value.train.to_bytes());
    bytes.extend_from_slice(&value.at.to_bytes());
    bytes.extend_from_slice(&value.committed_by.to_bytes());
}

pub(super) fn input(
    source: &MovementReplay,
    terminals: &[TerminalSpec],
    work: &[Work],
) -> ContentHash {
    let mut bytes = b"frr-kernel/terminal-input/v2\0".to_vec();
    bytes.extend_from_slice(&source.epoch().to_bytes());
    bytes.extend_from_slice(source.script_digest().as_bytes());
    bytes.extend_from_slice(source.report().trace.as_bytes());
    bytes.extend_from_slice(source.checkpoint().digest().as_bytes());
    count(&mut bytes, terminals.len());
    for terminal in terminals {
        bytes.extend_from_slice(&terminal.yard.to_bytes());
        bytes.extend_from_slice(&terminal.anchor.to_bytes());
        bytes.extend_from_slice(&terminal.servers.to_be_bytes());
    }
    count(&mut bytes, work.len());
    for row in work {
        arrival(&mut bytes, row.arrival);
        bytes.extend_from_slice(&row.job.yard.to_bytes());
        bytes.extend_from_slice(&row.job.duration.get().to_be_bytes());
        count(&mut bytes, row.pool);
        bytes.extend_from_slice(&row.server.to_be_bytes());
        bytes.extend_from_slice(&row.start.get().to_be_bytes());
        bytes.extend_from_slice(&row.finish.get().to_be_bytes());
    }
    ContentHash::hash(&bytes)
}

pub(super) fn pool(busy: &[Option<u32>]) -> Vec<u8> {
    let mut bytes = b"frr-kernel/terminal-pool/v1\0".to_vec();
    count(&mut bytes, busy.len());
    for occupant in busy {
        bytes.push(u8::from(occupant.is_some()));
        if let Some(index) = occupant {
            bytes.extend_from_slice(&index.to_be_bytes());
        }
    }
    bytes
}

pub(super) fn observation(
    event: Event,
    row: &Work,
    key: EventKey,
    started: Option<EventKey>,
) -> Vec<u8> {
    let mut bytes = b"frr-kernel/terminal-work/v1\0".to_vec();
    bytes.extend_from_slice(&event.encode());
    arrival(&mut bytes, row.arrival);
    bytes.extend_from_slice(&row.job.yard.to_bytes());
    bytes.extend_from_slice(&row.server.to_be_bytes());
    bytes.extend_from_slice(&row.job.duration.get().to_be_bytes());
    bytes.extend_from_slice(&key.to_bytes());
    bytes.push(u8::from(started.is_some()));
    if let Some(started) = started {
        bytes.extend_from_slice(&started.to_bytes());
    }
    bytes
}
