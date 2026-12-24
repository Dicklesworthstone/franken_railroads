//! Half-open validity membership (`ValidAt`) and traversal-leg coverage
//! (`covers`) over interval-censored [`ValidWindow`]s (BD-0019.3; plan §6.3,
//! §8.6).
//!
//! A state or right holds on the half-open window `start <= t < end`. A
//! compatible window is an endpoint pair `(s, e)` satisfying both [`TimeBound`]s
//! at the pinned knowledge anchor with `s <= e`.
//!
//! - [`Membership::Holds`]: at least one compatible window exists and **every**
//!   compatible window contains `t` (or covers the whole leg `[a, b)`).
//! - [`Membership::Inactive`]: compatible windows exist and **every**
//!   compatible window excludes `t` (or fails to cover `[a, b)`), or `windows`
//!   is empty.
//! - [`Membership::Unresolved`]: some compatible window covers the query and
//!   some does not (e.g., interval-censored expiry or unknown `Open` endpoint).
//! - [`Membership::Conflicted`]: an empty compatible set caused by inconsistent
//!   bounds (e.g., `NotBefore(12:00)` with `NotAfter(11:00)`, or inverted
//!   `Between`).
//!
//! `TimeBound::Open` supplies no perpetual authority. `TimeBound::Unbounded`
//! applies **only** when its `witness` is attested at the pinned `anchor`.

use frr_core::ids::AnchorRef;
use frr_core::time::UtcMillis;
use serde::{Deserialize, Serialize};

use crate::clock::{ClockError, TimeBound, ValidWindow};
use crate::provenance::EvidenceRead;

/// Four-valued validity membership outcome (§6.3, BD-0019.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Membership {
    /// Every compatible window at the pinned anchor contains `t` (or covers `[a, b)`).
    Holds,
    /// Every compatible window excludes `t` (or fails to cover `[a, b)`).
    Inactive,
    /// Mixed membership across compatible windows (censored or open endpoint).
    Unresolved,
    /// Inconsistent bounds yielded an empty compatible window set.
    Conflicted,
}

/// Non-empty half-open civil traversal leg `[start, end)` (`start < end`) for
/// [`covers`] (§6.3, §12.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HalfOpenCivil {
    start: UtcMillis,
    end: UtcMillis,
}

impl HalfOpenCivil {
    /// Construct a half-open traversal leg `[start, end)`, rejecting `start >= end`.
    pub fn new(start: UtcMillis, end: UtcMillis) -> Result<Self, ClockError> {
        if start >= end {
            return Err(ClockError::InvalidLeg { start, end });
        }
        Ok(Self { start, end })
    }

    pub const fn start(&self) -> UtcMillis {
        self.start
    }

    pub const fn end(&self) -> UtcMillis {
        self.end
    }
}

/// 5-point extended civil timeline distinguishing finite-unbounded uncertainty
/// (`FiniteNegInf`/`FinitePosInf`) from witnessed unbounded validity
/// (`TrueNegInf`/`TruePosInf`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ExtPoint {
    /// Witnessed unbounded past (`start = Unbounded { witness }` valid at anchor).
    TrueNegInf,
    /// Arbitrarily early finite instant (lower range of `Open` or `NotAfter`).
    FiniteNegInf,
    /// Concrete civil UTC millisecond.
    Finite(UtcMillis),
    /// Arbitrarily late finite instant (upper range of `Open` or `NotBefore`).
    FinitePosInf,
    /// Witnessed unbounded future (`end = Unbounded { witness }` valid at anchor).
    TruePosInf,
}

/// Closed range `[lo, hi]` of admissible instants for one endpoint bound, or
/// `None` when the bound itself is contradictory (inverted `Between`).
#[derive(Debug, Clone, Copy)]
struct BoundRange {
    lo: ExtPoint,
    hi: ExtPoint,
}

fn bound_range(
    bound: TimeBound,
    is_end: bool,
    anchor: AnchorRef,
    evidence: &dyn EvidenceRead,
) -> Option<BoundRange> {
    match bound {
        TimeBound::Exact(t) => Some(BoundRange {
            lo: ExtPoint::Finite(t),
            hi: ExtPoint::Finite(t),
        }),
        TimeBound::Between {
            not_before,
            not_after,
        } => {
            if not_before > not_after {
                None
            } else {
                Some(BoundRange {
                    lo: ExtPoint::Finite(not_before),
                    hi: ExtPoint::Finite(not_after),
                })
            }
        }
        TimeBound::NotBefore(lo) => Some(BoundRange {
            lo: ExtPoint::Finite(lo),
            hi: ExtPoint::FinitePosInf,
        }),
        TimeBound::NotAfter(hi) => Some(BoundRange {
            lo: ExtPoint::FiniteNegInf,
            hi: ExtPoint::Finite(hi),
        }),
        TimeBound::Open => {
            #[cfg(feature = "mut-open-end-perpetual")]
            if is_end {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-open-end-perpetual (treating TimeBound::Open end as perpetual TruePosInf)"
                );
                return Some(BoundRange {
                    lo: ExtPoint::TruePosInf,
                    hi: ExtPoint::TruePosInf,
                });
            }
            Some(BoundRange {
                lo: ExtPoint::FiniteNegInf,
                hi: ExtPoint::FinitePosInf,
            })
        }
        TimeBound::Unbounded { witness } => {
            if evidence.unbounded_witness_anchor(witness) == Some(anchor) {
                let pt = if is_end {
                    ExtPoint::TruePosInf
                } else {
                    ExtPoint::TrueNegInf
                };
                Some(BoundRange { lo: pt, hi: pt })
            } else {
                // Unbounded applies ONLY at its witnessed anchor; at any other
                // anchor it carries no perpetual authority and degrades to Open.
                Some(BoundRange {
                    lo: ExtPoint::FiniteNegInf,
                    hi: ExtPoint::FinitePosInf,
                })
            }
        }
    }
}

/// Decompose a [`ValidWindow`] at `anchor` into its guaranteed-holding core
/// `[s_hi, e_lo)` and possible-holding hull `[s_lo, e_hi)`. Returns `None` iff
/// the compatible window set `{ (s, e) : s in S, e in E, s <= e }` is empty.
fn decompose_window(
    window: &ValidWindow,
    anchor: AnchorRef,
    evidence: &dyn EvidenceRead,
) -> Option<((ExtPoint, ExtPoint), (ExtPoint, ExtPoint))> {
    let s = bound_range(window.start(), false, anchor, evidence)?;
    let e = bound_range(window.end(), true, anchor, evidence)?;
    if s.lo > e.hi {
        return None;
    }
    Some(((s.hi, e.lo), (s.lo, e.hi)))
}

fn merge_half_open(mut intervals: Vec<(ExtPoint, ExtPoint)>) -> Vec<(ExtPoint, ExtPoint)> {
    intervals.retain(|(lo, hi)| lo < hi);
    intervals.sort_unstable();
    let mut merged: Vec<(ExtPoint, ExtPoint)> = Vec::with_capacity(intervals.len());
    for (lo, hi) in intervals {
        if let Some(last) = merged.last_mut()
            && lo <= last.1
        {
            if hi > last.1 {
                last.1 = hi;
            }
        } else {
            merged.push((lo, hi));
        }
    }
    merged
}

/// Evaluate the `ValidAt` query meaning at civil instant `t` under pinned
/// knowledge anchor `anchor` (§6.3, BD-0019.3).
///
/// Half-open semantics: a right holds on `start <= t < end`.
pub fn valid_at(
    windows: &[ValidWindow],
    t: UtcMillis,
    anchor: AnchorRef,
    evidence: &dyn EvidenceRead,
) -> Membership {
    if windows.is_empty() {
        return Membership::Inactive;
    }

    let mut cores = Vec::with_capacity(windows.len());
    let mut hulls = Vec::with_capacity(windows.len());
    for window in windows {
        let Some((core, hull)) = decompose_window(window, anchor, evidence) else {
            return Membership::Conflicted;
        };
        cores.push(core);
        hulls.push(hull);
    }

    let pt = ExtPoint::Finite(t);
    let guaranteed = merge_half_open(cores)
        .into_iter()
        .any(|(lo, hi)| lo <= pt && pt < hi);
    let possible = merge_half_open(hulls)
        .into_iter()
        .any(|(lo, hi)| lo <= pt && pt < hi);

    #[cfg(feature = "mut-epi-validat-any-window")]
    if possible && !guaranteed {
        eprintln!("MUTANT_ACTIVATED: mut-epi-validat-any-window (possible treated as certain)");
        return Membership::Holds;
    }
    #[cfg(feature = "mut-validat-any-window")]
    if !guaranteed && possible {
        eprintln!(
            "MUTANT_ACTIVATED: mut-validat-any-window (valid_at promoting Unresolved at {} to Holds)",
            t.get()
        );
        return Membership::Holds;
    }

    if guaranteed {
        Membership::Holds
    } else if !possible {
        Membership::Inactive
    } else {
        Membership::Unresolved
    }
}

/// Evaluate traversal-leg coverage of the half-open interval `leg = [a, b)`
/// under pinned knowledge anchor `anchor` (§6.3, §12.7, BD-0019.3).
///
/// Returns [`Membership::Holds`] only when every compatible window covers the
/// entire leg, [`Membership::Inactive`] when no compatible window does,
/// [`Membership::Conflicted`] when any window has inconsistent bounds, and
/// [`Membership::Unresolved`] otherwise.
pub fn covers(
    windows: &[ValidWindow],
    leg: HalfOpenCivil,
    anchor: AnchorRef,
    evidence: &dyn EvidenceRead,
) -> Membership {
    if windows.is_empty() {
        return Membership::Inactive;
    }

    let mut cores = Vec::with_capacity(windows.len());
    let mut hulls = Vec::with_capacity(windows.len());
    for window in windows {
        let Some((core, hull)) = decompose_window(window, anchor, evidence) else {
            return Membership::Conflicted;
        };
        cores.push(core);
        hulls.push(hull);
    }

    let a = ExtPoint::Finite(leg.start());
    let b = ExtPoint::Finite(leg.end());
    let guaranteed = merge_half_open(cores)
        .into_iter()
        .any(|(lo, hi)| lo <= a && b <= hi);
    let possible = merge_half_open(hulls)
        .into_iter()
        .any(|(lo, hi)| lo <= a && b <= hi);

    #[cfg(feature = "mut-validat-any-window")]
    if !guaranteed && possible {
        eprintln!(
            "MUTANT_ACTIVATED: mut-validat-any-window (covers promoting Unresolved [{}, {}) to Holds)",
            leg.start().get(),
            leg.end().get()
        );
        return Membership::Holds;
    }

    if guaranteed {
        Membership::Holds
    } else if !possible {
        Membership::Inactive
    } else {
        Membership::Unresolved
    }
}
