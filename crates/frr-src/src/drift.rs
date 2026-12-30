//! The seven deterministic drift detectors (BD-0072.1; plan §11.4 drift table and unit thresholds).
//!
//! Each detector compares a candidate interpretation with its `SchemaContract` and the last admitted
//! cut, and returns one typed `DriftCheck`. `DetectorSet` assembles the seven, plus the `Semantic`
//! check from the semantic monitor (BD-0072.2), into a `DriftVerdict` with all eight keys. The verdict
//! is stamped with a `DetectorSetVersion`, a digest over every detector's code version and every
//! frozen threshold. Every comparison is exact: integers, and fractions compared by continued-fraction
//! steps that cannot overflow. No float is involved.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;

use frr_core::digest::ContentHash;
use serde::{Deserialize, Serialize};

use crate::check::{
    DetectorSetVersion, DriftCheck, DriftKind, DriftStat, DriftValue, DriftVerdict,
    SemanticMonitorMode,
};
use crate::custody::Enc;
use crate::types::AccessMode;

/// One parsed row: column name to raw cell text.
pub type Row = BTreeMap<String, String>;

/// A view of the last admitted cut, with the admission digest a statistic is computed against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Admitted<T> {
    pub admission: ContentHash,
    pub view: T,
}

const fn nz(n: u64) -> NonZeroU64 {
    match NonZeroU64::new(n) {
        Some(n) => n,
        None => NonZeroU64::MIN,
    }
}

/// A conversion factor as an exact fraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Factor {
    pub numerator: u64,
    pub denominator: NonZeroU64,
}

impl Factor {
    fn inverse(self) -> Option<Self> {
        NonZeroU64::new(self.numerator).map(|d| Self {
            numerator: self.denominator.get(),
            denominator: d,
        })
    }
}

/// The frozen thresholds (plan §11.4 unit thresholds; BD-0030 row-delta flag). Any change is a new
/// `DetectorSetVersion`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Thresholds {
    /// Same-population identity: the widest relative error a contract's `RelTolerance::Ppm` may set
    /// (0.1% = 1,000 ppm). A wider contract tolerance is narrowed to this.
    pub identity_max_ppm: u32,
    /// No-identity factor test: a ratio is near a factor within ± this percentage.
    pub factor_band_pct: u64,
    /// The factor test fires only when at least this percentage of matched keys moved by the factor.
    pub factor_min_share_pct: u64,
    /// Candidate factors, each also tried inverted.
    pub factors: Vec<Factor>,
    /// BD-0030's row-delta flag: more than this percentage of rows unexplained.
    pub row_delta_pct: u64,
}

impl Thresholds {
    pub fn frozen() -> Self {
        let f = |numerator, denominator| Factor {
            numerator,
            denominator: nz(denominator),
        };
        Self {
            identity_max_ppm: 1_000,
            factor_band_pct: 2,
            factor_min_share_pct: 10,
            factors: vec![
                f(1_000, 1),
                f(100, 1),
                f(5_280, 1),
                f(1_609_344, 1_000_000),
                f(90_718_474, 100_000_000),
                f(220_462, 100_000),
            ],
            row_delta_pct: 5,
        }
    }
}

/// Each detector's code version. Bump a detector's entry whenever its rule changes.
pub const DETECTOR_CODE: [(DriftKind, &str); 7] = [
    (DriftKind::Schema, "schema/1"),
    (DriftKind::Identity, "identity/1"),
    (DriftKind::Granularity, "granularity/1"),
    (DriftKind::Unit, "unit/1"),
    (DriftKind::Vintage, "vintage/1"),
    (DriftKind::Location, "location/1"),
    (DriftKind::Restamp, "restamp/1"),
];

impl DetectorSetVersion {
    /// The content address of the detector codes and thresholds.
    pub fn of(thresholds: &Thresholds) -> Self {
        let mut e = Enc(Vec::new());
        e.str("frr.src.detector_set.v1");
        e.seq(DETECTOR_CODE.iter(), |e, (kind, code)| {
            e.tag(*kind as u8);
            e.str(code);
        });
        e.u64(u64::from(thresholds.identity_max_ppm));
        e.u64(thresholds.factor_band_pct);
        e.u64(thresholds.factor_min_share_pct);
        e.seq(thresholds.factors.iter(), |e, f| {
            e.u64(f.numerator);
            e.u64(f.denominator.get());
        });
        e.u64(thresholds.row_delta_pct);
        Self(ContentHash::hash(&e.0))
    }
}

// ---------- exact arithmetic ----------

/// A non-negative fraction `n / d` with `d > 0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Frac {
    n: u128,
    d: u128,
}

impl Frac {
    /// Exact comparison by continued-fraction steps: no product is ever formed, so nothing overflows.
    fn cmp(self, other: Self) -> Ordering {
        let (mut a, mut b, mut c, mut d) = (self.n, self.d, other.n, other.d);
        loop {
            let (qa, qc) = (a / b, c / d);
            if qa != qc {
                return qa.cmp(&qc);
            }
            let (ra, rc) = (a % b, c % d);
            match (ra == 0, rc == 0) {
                (true, true) => return Ordering::Equal,
                (true, false) => return Ordering::Less,
                (false, true) => return Ordering::Greater,
                // ra/b against rc/d is d/rc against b/ra.
                (false, false) => (a, b, c, d) = (d, rc, b, ra),
            }
        }
    }

    fn of(f: Factor) -> Self {
        Self {
            n: u128::from(f.numerator),
            d: u128::from(f.denominator.get()),
        }
    }

    /// `self · pct / 100`.
    fn pct(self, pct: u64) -> Self {
        Self {
            n: self.n.saturating_mul(u128::from(pct)),
            d: self.d.saturating_mul(100),
        }
    }

    /// `ceil(self · k)`, saturating at `u64::MAX`; exact, since `ceil(x) > t ⇔ x > t` for integer `t`.
    fn ceil_times(self, k: u64) -> u64 {
        let (q, r) = (self.n / self.d, self.n % self.d);
        let whole = q.saturating_mul(u128::from(k));
        // The smallest m in 0..=k with m/k ≥ r/d.
        let (mut lo, mut hi) = (0u64, k);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let at = Frac {
                n: u128::from(mid),
                d: u128::from(k.max(1)),
            };
            if at.cmp(Frac { n: r, d: self.d }) == Ordering::Less {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        u64::try_from(whole.saturating_add(u128::from(lo))).unwrap_or(u64::MAX)
    }
}

/// An exact decimal cell value: `num / 10^scale`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exact {
    pub num: i64,
    pub scale: u8,
}

impl Exact {
    pub const MAX_SCALE: u8 = 18;

    /// A plain decimal: optional sign, digits, optional point and digits. No separators, no exponent.
    pub fn parse(s: &str) -> Result<Self, String> {
        let t = s.trim();
        let (neg, body) = match t.strip_prefix('-') {
            Some(b) => (true, b),
            None => (false, t.strip_prefix('+').unwrap_or(t)),
        };
        let (int, frac) = body.split_once('.').unwrap_or((body, ""));
        if (int.is_empty() && frac.is_empty())
            || !int.bytes().chain(frac.bytes()).all(|b| b.is_ascii_digit())
        {
            return Err(format!("`{s}` is not a plain decimal"));
        }
        let scale = u8::try_from(frac.len())
            .ok()
            .filter(|n| *n <= Self::MAX_SCALE)
            .ok_or_else(|| format!("`{s}` has more than {} decimal places", Self::MAX_SCALE))?;
        let mut num: i64 = 0;
        for b in int.bytes().chain(frac.bytes()) {
            num = num
                .checked_mul(10)
                .and_then(|n| n.checked_add(i64::from(b - b'0')))
                .ok_or_else(|| format!("`{s}` overflows i64"))?;
        }
        Ok(Self {
            num: if neg { -num } else { num },
            scale,
        })
    }

    /// The value times 10^18 (cannot overflow: |num| < 2^63 and 10^18 < 2^60).
    fn at18(self) -> i128 {
        i128::from(self.num) * 10i128.pow(u32::from(Self::MAX_SCALE - self.scale))
    }

    fn magnitude(self) -> Frac {
        Frac {
            n: u128::from(self.num.unsigned_abs()),
            d: 10u128.pow(u32::from(self.scale)),
        }
    }

    /// `|new| / |old|` when both are nonzero with the same sign.
    fn ratio(new: Self, old: Self) -> Option<Frac> {
        if new.num == 0 || old.num == 0 || (new.num < 0) != (old.num < 0) {
            return None;
        }
        let (a, b) = (new.magnitude(), old.magnitude());
        // (a.n/a.d)/(b.n/b.d) = a.n·b.d / (a.d·b.n); each factor < 2^64 · 10^18 < 2^124.
        Some(Frac {
            n: a.n * b.d,
            d: a.d * b.n,
        })
    }
}

fn stat(value: DriftValue, threshold: DriftValue, reference: Option<ContentHash>) -> DriftStat {
    DriftStat {
        value,
        threshold,
        reference,
    }
}

fn count(n: usize) -> DriftValue {
    DriftValue::Count(u64::try_from(n).unwrap_or(u64::MAX))
}

fn uses(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|s| (*s).to_owned()).collect()
}

fn no_reference() -> DriftCheck {
    DriftCheck::NotApplicable {
        reason: "no admitted cut to compare against".into(),
    }
}

/// Parse a `YYYY-MM-DD` date from the first ten characters of a cell (a timestamp's time is ignored).
pub fn civil_date(cell: &str) -> Result<frr_core::time::CivilDate, String> {
    let t = cell.trim();
    let d = t
        .get(..10)
        .filter(|d| d.is_ascii() && d.as_bytes()[4] == b'-' && d.as_bytes()[7] == b'-')
        .ok_or_else(|| format!("`{cell}` is not YYYY-MM-DD"))?;
    let num = |s: &str| {
        s.parse::<u32>()
            .map_err(|_| format!("`{cell}` is not YYYY-MM-DD"))
    };
    let (y, m, day) = (num(&d[..4])?, num(&d[5..7])?, num(&d[8..10])?);
    frr_core::time::CivilDate::new(
        i32::try_from(y).map_err(|_| format!("`{cell}`: year out of range"))?,
        u8::try_from(m).map_err(|_| format!("`{cell}`: month out of range"))?,
        u8::try_from(day).map_err(|_| format!("`{cell}`: day out of range"))?,
    )
    .map_err(|e| format!("`{cell}`: {e:?}"))
}

/// `Schema` → `Quarantine` on any missing or unexpected column (a rename is both).
pub mod schema;

/// `Identity` → `Notice` when reporter codes vanish or appear (a merger or a recode): series
/// continuity is blocked until a crosswalk is registered.
pub mod identity;

/// `Granularity` → `Notice` (spatial uses blocked) when a reporter whose network spans several units
/// reports everything in one unit (Form 55's one-HQ-county collapse, E085).
pub mod granularity;

/// `Unit`: a failed same-population identity, or a factor jump between matched keys, quarantines; a
/// population mismatch or unproved common support is a scope discrepancy (a notice), not a quarantine.
pub mod unit;

/// `Vintage` → `Frozen { since }` when the metadata date advances but the last reference period
/// does not (a stale series that looks fresh).
pub mod vintage;

/// What the registry does after a `Location` relocation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Relocation {
    /// Run the migration workflow; `to` is the announced or redirected location, if any.
    Migrate { to: Option<String> },
    /// Automated access stops; a human acquires the data.
    Manual(AccessMode),
}

/// `Location` → `Relocate { notice }` when the endpoint moved (a permanent redirect, a cross-host
/// redirect, a migration notice, a 404 or 410) or refuses automated access (401, 403, 451).
pub mod location;

/// `Restamp` → `StaleUnchanged` when the revision stamp advances and nothing else changed
/// (Form 71's date-only revisions): freshness is not advanced.
pub mod restamp;

/// BD-0030's row-delta input: the share of rows the acquisition diff could not explain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowDelta {
    pub unexplained: DriftValue,
    pub threshold: DriftValue,
    /// More than `row_delta_pct` percent of rows unexplained.
    pub flagged: bool,
}

impl RowDelta {
    pub fn new(unexplained: u64, rows: NonZeroU64, th: &Thresholds) -> Self {
        let unexplained = DriftValue::Ratio {
            numerator: unexplained,
            denominator: rows,
        };
        let threshold = DriftValue::Ratio {
            numerator: th.row_delta_pct,
            denominator: nz(100),
        };
        Self {
            unexplained,
            threshold,
            flagged: unexplained.exceeds(threshold),
        }
    }
}

/// The seven deterministic checks, one per detector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SevenChecks {
    pub schema: DriftCheck,
    pub identity: DriftCheck,
    pub granularity: DriftCheck,
    pub unit: DriftCheck,
    pub vintage: DriftCheck,
    pub location: DriftCheck,
    pub restamp: DriftCheck,
}

/// The verdict and the inputs that ride beside it. `DriftVerdict`'s fields are frozen (ADR
/// provenance-licence freeze), so the relocation action and BD-0030's row delta are recorded here
/// (HYPOTHESIS placement).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectorReport {
    pub verdict: DriftVerdict,
    pub relocation: Option<Relocation>,
    pub row_delta: Option<RowDelta>,
}

/// The frozen detector set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectorSet {
    pub thresholds: Thresholds,
}

impl DetectorSet {
    pub fn frozen() -> Self {
        Self {
            thresholds: Thresholds::frozen(),
        }
    }

    pub fn version(&self) -> DetectorSetVersion {
        DetectorSetVersion::of(&self.thresholds)
    }

    /// All eight keys, every time.
    pub fn assemble(
        &self,
        seven: SevenChecks,
        semantic: DriftCheck,
        semantic_mode: SemanticMonitorMode,
        relocation: Option<Relocation>,
        row_delta: Option<RowDelta>,
    ) -> DetectorReport {
        let checks = BTreeMap::from([
            (DriftKind::Schema, seven.schema),
            (DriftKind::Identity, seven.identity),
            (DriftKind::Granularity, seven.granularity),
            (DriftKind::Semantic, semantic),
            (DriftKind::Unit, seven.unit),
            (DriftKind::Vintage, seven.vintage),
            (DriftKind::Location, seven.location),
            (DriftKind::Restamp, seven.restamp),
        ]);
        DetectorReport {
            verdict: DriftVerdict {
                checks,
                detectors: self.version(),
                semantic_mode,
            },
            relocation,
            row_delta,
        }
    }
}
