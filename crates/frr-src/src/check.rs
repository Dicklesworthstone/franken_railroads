//! Admission-check types (BD-0025.2; plan §11.4 step 5): drift verdicts over all eight drift kinds with
//! exact values, completeness, the semantic monitor, frozen-reader runs, and the parts of the schema
//! contract the checks read (granularity, unit invariants, row kinds, the expected extent).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;

use frr_core::digest::ContentHash;
use frr_core::key::SnapshotId;
use frr_core::time::CivilDate;
use serde::{Deserialize, Serialize};

use crate::holdout::SliceSelector;
use crate::types::Cadence;

/// One §11.4 drift row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum DriftKind {
    Schema,
    Identity,
    Granularity,
    Semantic,
    Unit,
    Vintage,
    Location,
    Restamp,
}

impl DriftKind {
    pub const ALL: [Self; 8] = [
        Self::Schema,
        Self::Identity,
        Self::Granularity,
        Self::Semantic,
        Self::Unit,
        Self::Vintage,
        Self::Location,
        Self::Restamp,
    ];
}

/// An exact drift value: counts, ratios and e-values as integers, so a threshold comparison is a
/// checked cross-product, never a float.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DriftValue {
    Count(u64),
    Ratio {
        numerator: u64,
        denominator: NonZeroU64,
    },
    EValue {
        numerator: u64,
        denominator: NonZeroU64,
    },
}

impl DriftValue {
    fn frac(self) -> (u128, u128) {
        match self {
            Self::Count(n) => (u128::from(n), 1),
            Self::Ratio {
                numerator,
                denominator,
            }
            | Self::EValue {
                numerator,
                denominator,
            } => (u128::from(numerator), u128::from(denominator.get())),
        }
    }

    /// Compare two values exactly (`a/b` vs `c/d` as `a·d` vs `c·b` in `u128`, which cannot overflow
    /// for `u64` operands).
    pub fn cmp_exact(self, other: Self) -> Ordering {
        let ((a, b), (c, d)) = (self.frac(), other.frac());
        if cfg!(feature = "mut-drift-float") {
            // The planted defect is an f64 comparison. A strict crate carries no float type, so the
            // mutant emulates one in integers: each quotient rounded to 53 significant bits.
            eprintln!("MUTANT_ACTIVATED: mut-drift-float (drift values compared at f64 precision)");
            let lossy = |n: u128, den: u128| {
                let scaled = (n << 64) / den;
                let bits = 128 - scaled.leading_zeros();
                if bits > 53 {
                    (scaled >> (bits - 53)) << (bits - 53)
                } else {
                    scaled
                }
            };
            return lossy(a, b).cmp(&lossy(c, d));
        }
        (a * d).cmp(&(c * b))
    }

    /// The value exceeds the threshold.
    pub fn exceeds(self, threshold: Self) -> bool {
        self.cmp_exact(threshold) == Ordering::Greater
    }
}

/// A detector's statistic against its threshold and reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriftStat {
    pub value: DriftValue,
    pub threshold: DriftValue,
    /// The admission the statistic was computed against (an admission digest).
    pub reference: Option<ContentHash>,
}

/// A typed check outcome; `blocked_uses` names the use scopes a notice blocks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DriftCheck {
    Clear {
        stat: DriftStat,
    },
    Notice {
        stat: DriftStat,
        blocked_uses: BTreeSet<String>,
    },
    Quarantine {
        stat: DriftStat,
        reason: String,
    },
    Frozen {
        since: CivilDate,
    },
    Relocate {
        notice: SnapshotId,
    },
    StaleUnchanged,
    NotApplicable {
        reason: String,
    },
}

/// The detector set version (content hash).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectorSetVersion(pub ContentHash);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlarmScope {
    PerReference,
    SourceLifetime {
        alpha_micro: u32,
    },
    SourceFamily {
        family: ContentHash,
        alpha_micro: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticNull {
    pub strata: ContentHash,
    pub reference: ContentHash,
    pub delta0: DriftValue,
    pub allowance_micro: u32,
    pub epoch: u32,
    pub scope: AlarmScope,
}

/// Frozen per source with the detector set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SemanticMonitorMode {
    Heuristic { sensitivity_label: String },
    Calibrated(SemanticNull),
}

/// The typed review disposition of a semantic alarm (KILL-SRC-2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SemanticReview {
    FalseAlarm,
    PermissibleChange,
    ConsequentialChange,
}

/// All eight drift kinds, or validation fails.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriftVerdict {
    pub checks: BTreeMap<DriftKind, DriftCheck>,
    pub detectors: DetectorSetVersion,
    pub semantic_mode: SemanticMonitorMode,
}

impl DriftVerdict {
    /// The drift kinds the verdict is missing (empty when valid).
    pub fn missing_kinds(&self) -> Vec<DriftKind> {
        DriftKind::ALL
            .into_iter()
            .filter(|k| !self.checks.contains_key(k))
            .collect()
    }

    pub fn validate(&self) -> Result<(), Vec<DriftKind>> {
        let m = self.missing_kinds();
        if m.is_empty() { Ok(()) } else { Err(m) }
    }
}

/// An extent digest (what was expected or observed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtentDigest(pub ContentHash);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExtentGap {
    Rows { expected: u64, observed: u64 },
    Ids(Vec<String>),
    Pages(Vec<u32>),
    Periods(Vec<(CivilDate, CivilDate)>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Completeness {
    Complete,
    Partial { missing: Vec<ExtentGap> },
    Unverifiable { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletenessVerdict {
    pub expected: ExtentDigest,
    pub observed: ExtentDigest,
    pub disposition: Completeness,
}

// ---------- the schema-contract parts the checks read ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GranularityContract {
    pub field: String,
    /// The support the field is admitted at (e.g. "system x month").
    pub support: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowKindSpec {
    pub kind: String,
    pub discriminator: String,
}

/// How `CompletenessVerdict.expected` is computed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExpectedExtentRule {
    #[default]
    MetadataRowCount,
    IdList(ContentHash),
    Pages {
        per_page: u32,
    },
    Periods(Cadence),
}

/// A magnitude identity over one pinned common reporting population.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InvariantExpr {
    pub lhs: String,
    pub rhs: String,
    pub population: String,
}

/// 0.1% = 1,000 ppm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelTolerance {
    Ppm(u32),
    PublishedRounding,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitInvariant {
    pub id: String,
    pub identity: InvariantExpr,
    pub support: SliceSelector,
    pub tolerance: RelTolerance,
}

// ---------- frozen readers ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CodeVersion(pub ContentHash);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReaderScope {
    pub sources: Vec<String>,
    pub release_sets: Vec<ContentHash>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReaderOutcome {
    Pass,
    Fail { diff: ContentHash },
    NotApplicable { reason: String },
}

/// What a frozen reader ran against: one interpretation or one release set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CandidateRef {
    Interpretation(ContentHash),
    ReleaseSet(ContentHash),
}

/// One frozen-reader receipt; content-addressed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReaderRunRef {
    pub reader: ContentHash,
    pub version: CodeVersion,
    pub applicability: ReaderScope,
    pub fixture: ContentHash,
    pub candidate: CandidateRef,
    pub outcome: ReaderOutcome,
    pub receipt: ContentHash,
}
