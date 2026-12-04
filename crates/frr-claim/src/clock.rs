//! Validity windows, tick windows, and four-axis `ClockStamp`
//! (BD-0019.2; plan §6.3, §8.2).
//!
//! `RecordStamp` is declared once by BD-0013.3 in `frr-core::time::witness`
//! and imported here without redeclaration (CV-14, OR3-01). No API in this
//! module reads ambient host time.

use core::fmt;

use frr_core::ids::{ClaimId, ScenarioEpochId, WorldId};
use frr_core::time::witness::RecordStamp;
use frr_core::time::{ReleaseStamp, SimCursor, Tick, UtcMillis};
use serde::{Deserialize, Serialize};

use crate::encode::{
    put_claim_id, put_option, put_record_stamp, put_release_stamp, put_sim_cursor, put_tick,
    put_u8, put_utc_millis,
};

/// Validation error on a temporal bound or window in `frr-claim::clock`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClockError {
    /// `not_before > not_after` in `TimeBound::Between`.
    InvertedBetween {
        not_before: UtcMillis,
        not_after: UtcMillis,
    },
    /// `ValidWindow` start bound strictly exceeds end bound.
    InvertedValidWindow,
    /// Half-open `TickWindow` has `start_ms > end_ms`.
    InvertedTickWindow { start_ms: Tick, end_ms: Tick },
}

impl fmt::Display for ClockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvertedBetween {
                not_before,
                not_after,
            } => write!(
                f,
                "inverted Between bound: not_before ({}) > not_after ({})",
                not_before.get(),
                not_after.get()
            ),
            Self::InvertedValidWindow => {
                f.write_str("inverted ValidWindow: start exceeds end bound")
            }
            Self::InvertedTickWindow { start_ms, end_ms } => write!(
                f,
                "inverted TickWindow: start_ms ({}) > end_ms ({})",
                start_ms.get(),
                end_ms.get()
            ),
        }
    }
}

impl std::error::Error for ClockError {}

/// Single endpoint of a [`ValidWindow`] (§6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(
    tag = "bound_kind",
    content = "payload",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum TimeBound {
    Exact(UtcMillis),
    Between {
        not_before: UtcMillis,
        not_after: UtcMillis,
    },
    NotBefore(UtcMillis),
    NotAfter(UtcMillis),
    Open,
    Unbounded {
        witness: ClaimId,
    },
}

impl TimeBound {
    /// Construct a validated `TimeBound::Between`, rejecting `not_before > not_after`.
    pub fn between(not_before: UtcMillis, not_after: UtcMillis) -> Result<Self, ClockError> {
        if not_before > not_after {
            return Err(ClockError::InvertedBetween {
                not_before,
                not_after,
            });
        }
        Ok(Self::Between {
            not_before,
            not_after,
        })
    }

    /// Lowermost guaranteed timestamp of this bound, if any.
    const fn min_instant(self) -> Option<UtcMillis> {
        match self {
            Self::Exact(t) | Self::NotBefore(t) | Self::Between { not_before: t, .. } => Some(t),
            Self::NotAfter(_) | Self::Open | Self::Unbounded { .. } => None,
        }
    }

    /// Uppermost guaranteed timestamp of this bound, if any.
    const fn max_instant(self) -> Option<UtcMillis> {
        match self {
            Self::Exact(t) | Self::NotAfter(t) | Self::Between { not_after: t, .. } => Some(t),
            Self::NotBefore(_) | Self::Open | Self::Unbounded { .. } => None,
        }
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Exact(t) => {
                put_u8(out, 0);
                put_utc_millis(out, *t);
            }
            Self::Between {
                not_before,
                not_after,
            } => {
                put_u8(out, 1);
                put_utc_millis(out, *not_before);
                put_utc_millis(out, *not_after);
            }
            Self::NotBefore(t) => {
                put_u8(out, 2);
                put_utc_millis(out, *t);
            }
            Self::NotAfter(t) => {
                put_u8(out, 3);
                put_utc_millis(out, *t);
            }
            Self::Open => put_u8(out, 4),
            Self::Unbounded { witness } => {
                put_u8(out, 5);
                put_claim_id(out, *witness);
            }
        }
    }
}

/// Half-open validity interval over uncertain civil endpoints (§6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidWindow {
    start: TimeBound,
    end: TimeBound,
}

impl ValidWindow {
    pub fn new(start: TimeBound, end: TimeBound) -> Result<Self, ClockError> {
        if let TimeBound::Between {
            not_before,
            not_after,
        } = start
            && not_before > not_after
        {
            return Err(ClockError::InvertedBetween {
                not_before,
                not_after,
            });
        }
        if let TimeBound::Between {
            not_before,
            not_after,
        } = end
            && not_before > not_after
        {
            return Err(ClockError::InvertedBetween {
                not_before,
                not_after,
            });
        }
        if let (Some(lo), Some(hi)) = (start.min_instant(), end.max_instant())
            && lo > hi
        {
            return Err(ClockError::InvertedValidWindow);
        }
        Ok(Self { start, end })
    }

    pub const fn start(&self) -> TimeBound {
        self.start
    }

    pub const fn end(&self) -> TimeBound {
        self.end
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        self.start.encode_canonical(out);
        self.end.encode_canonical(out);
    }
}

/// Half-open simulated validity window `[start_ms, end_ms)` (§6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TickWindow {
    world: WorldId,
    epoch: ScenarioEpochId,
    start_ms: Tick,
    end_ms: Tick,
}

impl TickWindow {
    pub fn new(
        world: WorldId,
        epoch: ScenarioEpochId,
        start_ms: Tick,
        end_ms: Tick,
    ) -> Result<Self, ClockError> {
        if start_ms > end_ms {
            return Err(ClockError::InvertedTickWindow { start_ms, end_ms });
        }
        Ok(Self {
            world,
            epoch,
            start_ms,
            end_ms,
        })
    }

    pub const fn world(&self) -> WorldId {
        self.world
    }

    pub const fn epoch(&self) -> ScenarioEpochId {
        self.epoch
    }

    pub const fn start_ms(&self) -> Tick {
        self.start_ms
    }

    pub const fn end_ms(&self) -> Tick {
        self.end_ms
    }

    /// Half-open membership `[start_ms, end_ms)`.
    pub fn contains(&self, tick: Tick) -> bool {
        tick >= self.start_ms && tick < self.end_ms
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.world.to_bytes());
        out.extend_from_slice(&self.epoch.to_bytes());
        put_tick(out, self.start_ms);
        put_tick(out, self.end_ms);
    }
}

/// Validity-time axis of a [`ClockStamp`] (§6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Validity {
    Effective {
        window: ValidWindow,
        instrument: ClaimId,
    },
    Observed {
        window: ValidWindow,
        lag_witness: ClaimId,
    },
    Simulated {
        window: TickWindow,
    },
    Unknown,
}

impl Validity {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Effective { window, instrument } => {
                put_u8(out, 0);
                window.encode_canonical(out);
                put_claim_id(out, *instrument);
            }
            Self::Observed {
                window,
                lag_witness,
            } => {
                put_u8(out, 1);
                window.encode_canonical(out);
                put_claim_id(out, *lag_witness);
            }
            Self::Simulated { window } => {
                put_u8(out, 2);
                window.encode_canonical(out);
            }
            Self::Unknown => put_u8(out, 3),
        }
    }
}

/// Four-axis temporal stamp carried by every [`crate::claim::Claim`] (§6.3).
///
/// Separates validity time, durable record admission (`RecordStamp` from
/// `frr-core`), publication availability (`ReleaseStamp`), and simulation
/// cursor (`SimCursor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClockStamp {
    valid: Validity,
    record: RecordStamp,
    publication: Option<ReleaseStamp>,
    simulation: Option<SimCursor>,
}

impl ClockStamp {
    pub const fn new(
        valid: Validity,
        record: RecordStamp,
        publication: Option<ReleaseStamp>,
        simulation: Option<SimCursor>,
    ) -> Self {
        Self {
            valid,
            record,
            publication,
            simulation,
        }
    }

    pub const fn valid(&self) -> &Validity {
        &self.valid
    }

    pub const fn record(&self) -> RecordStamp {
        self.record
    }

    pub const fn publication(&self) -> Option<ReleaseStamp> {
        self.publication
    }

    pub const fn simulation(&self) -> Option<SimCursor> {
        self.simulation
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        self.valid.encode_canonical(out);
        put_record_stamp(out, self.record);
        put_option(out, self.publication.as_ref(), |o, p| {
            put_release_stamp(o, *p);
        });
        put_option(out, self.simulation.as_ref(), |o, s| {
            put_sim_cursor(o, *s);
        });
    }
}
