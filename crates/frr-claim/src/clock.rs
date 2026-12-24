//! Validity windows, tick windows, and four-axis `ClockStamp`
//! (BD-0019.2; plan §6.3, §8.2).
//!
//! `RecordStamp` is declared once by BD-0013.3 in `frr-core::time::witness`
//! and imported here without redeclaration (CV-14, OR3-01). No API in this
//! module reads ambient host time.

use core::fmt;

use frr_core::ids::{ClaimId, ScenarioEpochId, WorldId};
use frr_core::time::witness::RecordStamp;
use frr_core::time::{Bounds, ReleaseStamp, SimCursor, Tick, UtcMillis};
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
    /// Half-open civil traversal leg `[start, end)` has `start >= end`.
    InvalidLeg { start: UtcMillis, end: UtcMillis },
    /// C-B1-01 maximum lag `L` must be non-negative.
    NegativeLag { max_lag_ms: i64 },
    /// C-B1-01 timestamp arithmetic overflowed `UtcMillis`.
    TimestampOverflow,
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
            Self::InvalidLeg { start, end } => write!(
                f,
                "invalid half-open traversal leg: start ({}) >= end ({})",
                start.get(),
                end.get()
            ),
            Self::NegativeLag { max_lag_ms } => {
                write!(f, "negative C-B1-01 max_lag_ms ({max_lag_ms})")
            }
            Self::TimestampOverflow => f.write_str("UTC millisecond arithmetic overflow"),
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

    /// Construct a [`ValidWindow`] without rejecting inconsistent endpoints,
    /// so [`crate::validity::valid_at`] and [`crate::validity::covers`] can
    /// explicitly detect and classify empty compatible sets as
    /// [`crate::validity::Membership::Conflicted`] (§6.3, BD-0019.3 test 5).
    pub const fn from_raw_bounds(start: TimeBound, end: TimeBound) -> Self {
        Self { start, end }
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

/// Operative legal or contractual instrument witness for C-B1-01 (§6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectiveInstrumentWitness {
    pub instrument: ClaimId,
    pub window: ValidWindow,
}

/// Empirically supported maximum reporting lag `L` for a single persistent
/// transition under C-B1-01 (§6.3, BD-0019.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransitionLagWitness {
    pub lag_witness: ClaimId,
    pub max_lag_ms: i64,
    pub single_persistent_transition: bool,
}

/// Dated state-observation inputs for C-B1-01 (§6.3, BD-0019.3).
///
/// With an old-state window beginning at `old_state_start` (`a`), certified
/// maximum lag `L`, and a new-state window ending at `new_state_end` (`b`), a
/// single persistent transition bounds onset by `[a - L, b]`. Without an
/// empirically supported lag witness (or for reversible/repeated transitions),
/// the valid onset stays [`TimeBound::Open`] (or [`Validity::Unknown`] when no
/// observation witness is supplied). `publication_window` is explicit metadata
/// only and NL-10 forbids substituting it for valid time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateObservationWitness {
    pub old_state_start: UtcMillis,
    pub new_state_end: UtcMillis,
    pub end_bound: TimeBound,
    pub lag: Option<TransitionLagWitness>,
    pub observation_claim: Option<ClaimId>,
    pub publication_window: Option<Bounds<UtcMillis>>,
}

impl Validity {
    /// C-B1-01 constructor for both ends of validity (§6.3, BD-0019.3).
    ///
    /// 1. If an operative [`EffectiveInstrumentWitness`] is supplied, returns
    ///    [`Validity::Effective`] using its window.
    /// 2. Else if [`StateObservationWitness`] is supplied:
    ///    - When a [`TransitionLagWitness`] with `single_persistent_transition == true`
    ///      and `max_lag_ms >= 0` is present, computes `start = Between { a - L, b }`.
    ///    - Otherwise keeps `start = TimeBound::Open` (or `Validity::Unknown`
    ///      if neither `lag` nor `observation_claim` provides a witness ClaimId).
    ///    - Never substitutes `publication_window` for valid time (NL-10).
    /// 3. Else returns [`Validity::Unknown`].
    pub fn from_witnesses(
        instrument: Option<EffectiveInstrumentWitness>,
        observation: Option<StateObservationWitness>,
    ) -> Result<Self, ClockError> {
        if let Some(eff) = instrument {
            return Ok(Self::Effective {
                window: eff.window,
                instrument: eff.instrument,
            });
        }
        let Some(obs) = observation else {
            return Ok(Self::Unknown);
        };

        #[cfg(any(feature = "mut-pub-window-as-valid", feature = "mut-epi-pub-as-valid"))]
        if let Some(pub_window) = obs.publication_window {
            let lo = match pub_window.lower() {
                frr_core::time::Bound::Closed(t) | frr_core::time::Bound::Open(t) => Some(*t),
                frr_core::time::Bound::Unbounded => None,
            };
            let hi = match pub_window.upper() {
                frr_core::time::Bound::Closed(t) | frr_core::time::Bound::Open(t) => Some(*t),
                frr_core::time::Bound::Unbounded => None,
            };
            if let (Some(not_before), Some(not_after)) = (lo, hi) {
                #[cfg(feature = "mut-epi-pub-as-valid")]
                {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-epi-pub-as-valid (publishing a validity endpoint)"
                    );
                    let publication = TimeBound::between(not_before, not_after)?;
                    let mut input = obs;
                    input.publication_window = None;
                    if let Self::Observed {
                        window,
                        lag_witness,
                    } = Self::from_witnesses(None, Some(input))?
                    {
                        let window = if obs.lag.is_some() {
                            ValidWindow::new(window.start(), publication)?
                        } else {
                            ValidWindow::new(publication, window.end())?
                        };
                        return Ok(Self::Observed {
                            window,
                            lag_witness,
                        });
                    }
                }
                #[cfg(feature = "mut-pub-window-as-valid")]
                {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-pub-window-as-valid (substituting publication window [{}, {}] for valid-time start)",
                        not_before.get(),
                        not_after.get()
                    );
                    let start = TimeBound::between(not_before, not_after)?;
                    let witness = obs
                        .lag
                        .map(|l| l.lag_witness)
                        .or(obs.observation_claim)
                        .ok_or(ClockError::InvertedValidWindow)?;
                    let window = ValidWindow::new(start, obs.end_bound)?;
                    return Ok(Self::Observed {
                        window,
                        lag_witness: witness,
                    });
                }
            }
        }

        // Explicitly read publication_window as non-valid-time metadata so the
        // field stays intentionally bound without ever driving valid bounds (NL-10).
        let _publication_metadata: Option<Bounds<UtcMillis>> = obs.publication_window;

        match obs.lag {
            Some(lag) if lag.max_lag_ms < 0 => Err(ClockError::NegativeLag {
                max_lag_ms: lag.max_lag_ms,
            }),
            Some(lag) if lag.single_persistent_transition => {
                let not_before_raw = obs
                    .old_state_start
                    .get()
                    .checked_sub(lag.max_lag_ms)
                    .ok_or(ClockError::TimestampOverflow)?;
                let not_before = UtcMillis::new(not_before_raw);
                let not_after = obs.new_state_end;
                let start = TimeBound::between(not_before, not_after)?;
                let window = ValidWindow::new(start, obs.end_bound)?;
                Ok(Self::Observed {
                    window,
                    lag_witness: lag.lag_witness,
                })
            }
            Some(lag) => {
                // Reversible or repeated transition without disambiguating
                // evidence keeps valid onset Open (C-B1-01).
                let window = ValidWindow::new(TimeBound::Open, obs.end_bound)?;
                Ok(Self::Observed {
                    window,
                    lag_witness: lag.lag_witness,
                })
            }
            None => match obs.observation_claim {
                Some(claim_id) => {
                    let window = ValidWindow::new(TimeBound::Open, obs.end_bound)?;
                    Ok(Self::Observed {
                        window,
                        lag_witness: claim_id,
                    })
                }
                None => Ok(Self::Unknown),
            },
        }
    }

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
