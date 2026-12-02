//! Integrity failures from the deterministic scheduling foundation.

use core::fmt;
use frr_core::key::{EntityKey, EventKey};
use frr_core::time::Tick;

/// A scheduling integrity failure, never a railroad or gym outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KernelFault {
    /// A scheduler adapter supplied an invalid structural input.
    InvalidInput(&'static str),
    /// A requested event precedes the event or boundary which caused it.
    BackwardInsertion { at: EventKey },
    /// Dispatch or an external request used a boundary which is no longer valid.
    StaleBoundary,
    /// A round or same-tick event bound would be exceeded.
    ZeroTimeCycle { tick: Tick },
    /// A sequence counter or other checked quantity cannot advance.
    Overflow { at: EventKey },
    /// A touched-state invariant failed before commit.
    InvariantBreach { po: u16, at: EventKey },
    /// Two pending events claim the same origin sequence, even if their keys differ.
    DuplicateEvent { origin: EntityKey, oseq: u64 },
    /// The pending-event allocation could not be reserved.
    CapacityExceeded,
    /// Stored fields do not describe a possible scheduler state.
    InvalidSnapshot(&'static str),
}

impl KernelFault {
    /// The plan-assigned integrity code, where one is registered. Additional
    /// structural faults stay unnumbered until the shared refusal owner assigns
    /// them; they must not be silently recast as an actor or gym outcome.
    pub const fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::BackwardInsertion { .. } | Self::StaleBoundary => Some(522),
            Self::ZeroTimeCycle { .. } => Some(523),
            _ => None,
        }
    }
}

impl fmt::Display for KernelFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(field) => write!(f, "invalid scheduler input: {field}"),
            Self::BackwardInsertion { at } => write!(f, "backward event insertion: {at:?}"),
            Self::StaleBoundary => f.write_str("event does not advance the committed frontier"),
            Self::ZeroTimeCycle { tick } => {
                write!(
                    f,
                    "same-tick round or event limit exceeded at {}",
                    tick.get()
                )
            }
            Self::Overflow { at } => write!(f, "event arithmetic overflow: {at:?}"),
            Self::InvariantBreach { po, at } => {
                write!(f, "kernel invariant PO-{po} failed at {at:?}")
            }
            Self::DuplicateEvent { origin, oseq } => {
                write!(f, "duplicate event origin sequence: {origin:?}, {oseq}")
            }
            Self::CapacityExceeded => f.write_str("pending-event capacity exceeded"),
            Self::InvalidSnapshot(field) => write!(f, "invalid scheduler snapshot: {field}"),
        }
    }
}

impl std::error::Error for KernelFault {}
