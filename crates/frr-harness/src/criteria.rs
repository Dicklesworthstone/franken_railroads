//! BD-0047.1: acceptance-criterion inventory (plan §39.9, §43.5, §43.6).
//!
//! Each M0 and M1 acceptance criterion of §43.5 and §43.6 (11 M0 exit gates per
//! §44.4 rule 26, 3 M0 demos, 55 M1 exit gates per §44.4 rule 20, 3 M1 demos,
//! plus the standing `GATE-EPI-7` claim-lint case registered under its `BD-0021`
//! marker per §39.9 line 20332) is loaded from the committed data file
//! `crates/frr-harness/data/criteria.toml` (path, module name `criteria`,
//! criterion keys, marker IDs and TOML schema are HYPOTHESIS proposals resolved
//! at BD-0293's GATE-HARN-1 review; the plan fixes the semantics).
//!
//! DESIGN (§39.9):
//! - A present subject names an executable check (`CaseFnId`) and expects
//!   `Pass` (or a recorded `ExpectedFailureWithFallback`).
//! - An absent subject MUST carry a registered expected-red marker (`MarkerId`)
//!   naming the absent capability, its exact expected failure code and message,
//!   and the bead that retires the marker.
//! - `M1.exit.GATE-NET-PARTY` permanently records its stated expected failure
//!   (95% target against the 89.5% baseline, ID-38, `Conflicted` fallback;
//!   plan line 21483) so a fail with the fallback exercised is the expected
//!   outcome rather than a defect.
//! - Claim types follow MF-1 (§39.2) and §8.3's one declared mapping; at most
//!   one claim type is declared per case and no public-data M0/M1 case carries
//!   `ClaimType::Reconciliation` (ID-40).
//! - This module precedes `frr-core::refusal` (BD-0014; BD-0047 C-12): any
//!   refusal code such as `RC-402` appears only in copied plan text, never by
//!   reading `registries/refusals.toml`.

use core::fmt;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
#[cfg(any(feature = "mut-inv-dedupe-silent", feature = "mut-inv-marker-optional"))]
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

/// Whether the §39.6 `mut-inv-dedupe-silent` feature-gated mutant is compiled in.
pub const MUT_INV_DEDUPE_SILENT_ENABLED: bool = cfg!(feature = "mut-inv-dedupe-silent");

/// Whether the §39.6 `mut-inv-marker-optional` feature-gated mutant is compiled in.
pub const MUT_INV_MARKER_OPTIONAL_ENABLED: bool = cfg!(feature = "mut-inv-marker-optional");

#[cfg(feature = "mut-inv-dedupe-silent")]
static MUT_INV_DEDUPE_SILENT_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);

#[cfg(feature = "mut-inv-marker-optional")]
static MUT_INV_MARKER_OPTIONAL_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);

/// Number of times `mut-inv-dedupe-silent` activated at its planted validation site (§39.6).
pub fn mut_inv_dedupe_silent_activations() -> u64 {
    #[cfg(feature = "mut-inv-dedupe-silent")]
    {
        MUT_INV_DEDUPE_SILENT_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-inv-dedupe-silent"))]
    {
        0
    }
}

/// Number of times `mut-inv-marker-optional` activated at its planted validation site (§39.6).
pub fn mut_inv_marker_optional_activations() -> u64 {
    #[cfg(feature = "mut-inv-marker-optional")]
    {
        MUT_INV_MARKER_OPTIONAL_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-inv-marker-optional"))]
    {
        0
    }
}

/// Repository-relative path of the committed criteria inventory (HYPOTHESIS).
pub const CRITERIA_REL_PATH: &str = "crates/frr-harness/data/criteria.toml";

/// Committed criteria inventory embedded at compile time for offline checks.
pub const CRITERIA_TOML: &str = include_str!("../data/criteria.toml");

/// Schema version supported by this loader (HYPOTHESIS).
pub const SCHEMA_VERSION: u32 = 1;

/// Criterion key for the standing week-one claim-lint case (HYPOTHESIS; plan §39.9 line 20332).
pub const CLAIM_LINT_CRITERION_KEY: &str = "M0.standing.GATE-EPI-7";

/// Marker ID under which the claim-lint case is registered until BD-0021 lands (HYPOTHESIS).
pub const CLAIM_LINT_MARKER_ID: &str = "MKR-BD-0021-CLAIM-LINT";

/// Criterion key for `GATE-NET-PARTY` (HYPOTHESIS; plan §43.6 lines 21478, 21483).
pub const GATE_NET_PARTY_CRITERION_KEY: &str = "M1.exit.GATE-NET-PARTY";

/// Exact 11 M0 exit gates from §43.5 (lines 21437–21443; §44.4 rule 26 count).
///
/// `GATE-SRC-MIRROR` is explicitly tracked / non-blocking at M0 (§43.5 line 21444)
/// and enters the M1 exit gate set via BD-0074/BD-0269 (§43.6 line 21478).
pub const REQUIRED_M0_EXIT_GATES: [&str; 11] = [
    "GATE-HARN-1",
    "GATE-KERN-1",
    "GATE-NET-CARRIER",
    "GATE-NET-LIC",
    "GATE-NET-REPLAY",
    "GATE-NET-RIGHTS",
    "GATE-SRC-EP724-XWALK",
    "GATE-SRC-FREEZE",
    "GATE-SRC-HOLDOUT",
    "GATE-SUITE-1",
    "GATE-YC-EP724-XWALK",
];

/// Exact 55 M1 exit gates from §43.6 (lines 21472–21481; §44.4 rule 20 / BD-0176 closure count,
/// including `GATE-DET-INPUTS` and `GATE-ASSET-1` filed by BD-0176 itself).
pub const REQUIRED_M1_EXIT_GATES: [&str; 55] = [
    "GATE-ARENA-2",
    "GATE-ARENA-4",
    "GATE-ASSET-1",
    "GATE-AUTH-MATRIX",
    "GATE-CAB-1",
    "GATE-CAB-3",
    "GATE-CREW-1",
    "GATE-CREW-2",
    "GATE-DEC-1",
    "GATE-DET-INPUTS",
    "GATE-DET-REPLAY",
    "GATE-ECON-2",
    "GATE-ECON-3",
    "GATE-ECON-4",
    "GATE-ECON-7",
    "GATE-EPI-1",
    "GATE-EPI-3",
    "GATE-EPI-5",
    "GATE-FA-7",
    "GATE-GEN-COVERAGE",
    "GATE-GEN-SEAL",
    "GATE-GEN-SHORTLINE",
    "GATE-GYM-1",
    "GATE-GYM-2",
    "GATE-GYM-3",
    "GATE-GYM-7",
    "GATE-GYM-CENSUS",
    "GATE-GYM-SHORTLINE",
    "GATE-HARN-6",
    "GATE-HARN-7",
    "GATE-INF-RULES",
    "GATE-KERN-1",
    "GATE-KERN-2",
    "GATE-KERN-3",
    "GATE-KERN-4",
    "GATE-KERN-5",
    "GATE-NET-BORDER",
    "GATE-NET-BUILD",
    "GATE-NET-LIN",
    "GATE-NET-PARTY",
    "GATE-NET-PT",
    "GATE-PLAN-1",
    "GATE-PLAN-2",
    "GATE-PLAN-4",
    "GATE-REG-3",
    "GATE-RT-1",
    "GATE-RT-2",
    "GATE-SRC-DRIFT",
    "GATE-SRC-LIC",
    "GATE-SRC-MIRROR",
    "GATE-SUITE-3",
    "GATE-SUITE-4",
    "GATE-SUITE-7",
    "GATE-YARD-1",
    "GATE-YC-PARITY-01",
];

/// Exact M0 demo bullets from §43.5 (lines 21446–21448; keys HYPOTHESIS).
pub const REQUIRED_M0_DEMOS: [&str; 3] = [
    "M0.demo.NS-6",
    "M0.demo.m0-receipt",
    "M0.demo.t-kern-1-rerun",
];

/// Exact M1 demo bullets from §43.6 (lines 21485–21487; keys HYPOTHESIS).
pub const REQUIRED_M1_DEMOS: [&str; 3] = [
    "M1.demo.NS-1",
    "M1.demo.NS-6",
    "M1.demo.shortline-1-d2-replay",
];

/// Stable criterion identifier (HYPOTHESIS naming, e.g. `M0.exit.GATE-NET-RIGHTS`, `M1.demo.NS-6`).
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CriterionKey(String);

impl CriterionKey {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CriterionKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Registered check function identifier for a present subject (HYPOTHESIS).
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CaseFnId(String);

impl CaseFnId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CaseFnId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Stable identifier for an expected-red capability marker (HYPOTHESIS).
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MarkerId(String);

impl MarkerId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for MarkerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Milestone covered by this week-one inventory (§43.5 M0, §43.6 M1).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Milestone {
    M0,
    M1,
}

impl fmt::Display for Milestone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::M0 => f.write_str("M0"),
            Self::M1 => f.write_str("M1"),
        }
    }
}

/// Kind of inventory row (HYPOTHESIS).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CriterionKind {
    /// An exit gate bullet of §43.5 (11 rows) or §43.6 (55 rows).
    ExitGate,
    /// A demo bullet of §43.5 (3 rows) or §43.6 (3 rows).
    Demo,
    /// A standing week-one check mandated by §39.9 (e.g. `GATE-EPI-7` claim lint).
    StandingCheck,
}

/// MF-1 claim type (§39.2 and §8.3 CheckKind mapping; local HYPOTHESIS copy
/// because `frr-harness` has no Cargo edge to `frr-core` in week 1).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimType {
    KnownAnswer,
    Parity,
    ValidatedScopedHoldout,
    ValidatedScopedProspective,
    /// Partner operating records only (M-P lane, OD-11). Forbidden on M0/M1 public data (ID-40).
    Reconciliation,
    Performance,
}

/// Exact missing-capability failure expected from an absent subject (§39.9).
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectedFailure {
    pub code: String,
    pub message: String,
}

/// Stated expected failure with exercised fallback (e.g. `GATE-NET-PARTY`,
/// plan §43.6 line 21483, ID-38).
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatedExpectedFailure {
    pub target: String,
    pub baseline: String,
    pub fallback: String,
    pub plan_line: u32,
}

/// Registered expected-red marker row (§39.9, BD-0047.1).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkerRow {
    pub marker: MarkerId,
    pub capability: String,
    pub expected_failure: ExpectedFailure,
    pub retire_with: String,
    pub plan_line: u32,
}

/// Subject registration for an acceptance criterion (§39.9).
///
/// Validated `Absent` rows always carry a registered `MarkerId`; an absent
/// subject cannot load without one.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Subject {
    Present { check: CaseFnId },
    Absent { marker: MarkerId },
}

/// Expected outcome of a registered criterion case (§39.9).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ExpectedOutcome {
    Pass,
    MissingCapability(ExpectedFailure),
    ExpectedFailureWithFallback(StatedExpectedFailure),
}

/// One row of the acceptance-criterion inventory (BD-0047.1).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CriterionRow {
    pub criterion: CriterionKey,
    pub milestone: Milestone,
    pub kind: CriterionKind,
    pub gate_id: Option<String>,
    pub plan_line: u32,
    pub source: String,
    pub subject: Subject,
    pub expected: ExpectedOutcome,
    pub claim_type: Option<ClaimType>,
    pub stated_expected_failure: Option<StatedExpectedFailure>,
}

/// Summary returned by [`CriterionInventory::verify_coverage`].
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CoverageReport {
    pub total_criteria: usize,
    pub total_markers: usize,
    pub present_count: usize,
    pub absent_count: usize,
    pub m0_exit_gates: usize,
    pub m1_exit_gates: usize,
    pub m0_demos: usize,
    pub m1_demos: usize,
    pub standing_checks: usize,
    pub digest_sha256: String,
}

/// Structural validation errors raised when loading a criteria TOML file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InventoryError {
    Io {
        path: String,
        message: String,
    },
    TomlParse(String),
    UnsupportedSchemaVersion(u32),
    EmptyField {
        context: String,
        field: &'static str,
    },
    InvalidPlanLine {
        context: String,
    },
    InvalidRetireBead {
        marker: String,
        retire_with: String,
    },
    DuplicateMarkerId {
        marker: String,
    },
    DuplicateCriterionKey {
        key: String,
    },
    MissingMarker {
        criterion: String,
    },
    DanglingMarker {
        criterion: String,
        marker: String,
    },
    EmptyExpectedFailure {
        marker: String,
        field: &'static str,
    },
    PresentSubjectExpectsMissingCapability {
        criterion: String,
    },
    AbsentSubjectExpectedMismatch {
        criterion: String,
        marker: String,
    },
    MissingGateId {
        criterion: String,
    },
    UnexpectedGateIdOnDemo {
        criterion: String,
        gate_id: String,
    },
    PublicReconciliationClaim {
        criterion: String,
    },
}

impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, message } => write!(f, "failed to read {path}: {message}"),
            Self::TomlParse(msg) => write!(f, "failed to parse criteria TOML: {msg}"),
            Self::UnsupportedSchemaVersion(v) => {
                write!(
                    f,
                    "unsupported criteria schema_version {v} (expected {SCHEMA_VERSION})"
                )
            }
            Self::EmptyField { context, field } => {
                write!(f, "{context}: required field `{field}` is empty")
            }
            Self::InvalidPlanLine { context } => {
                write!(
                    f,
                    "{context}: `plan_line` must be a positive plan line number"
                )
            }
            Self::InvalidRetireBead {
                marker,
                retire_with,
            } => write!(
                f,
                "marker `{marker}`: `retire_with` ({retire_with:?}) must name BD-NNNN / BDX-NNNN bead(s)"
            ),
            Self::DuplicateMarkerId { marker } => {
                write!(f, "duplicate marker id `{marker}`")
            }
            Self::DuplicateCriterionKey { key } => {
                write!(f, "duplicate criterion key `{key}`")
            }
            Self::MissingMarker { criterion } => write!(
                f,
                "absent criterion `{criterion}` must carry a registered expected-red marker"
            ),
            Self::DanglingMarker { criterion, marker } => write!(
                f,
                "absent criterion `{criterion}` references unregistered marker `{marker}`"
            ),
            Self::EmptyExpectedFailure { marker, field } => write!(
                f,
                "marker `{marker}`: expected_failure.{field} must not be empty"
            ),
            Self::PresentSubjectExpectsMissingCapability { criterion } => write!(
                f,
                "present criterion `{criterion}` cannot expect MissingCapability"
            ),
            Self::AbsentSubjectExpectedMismatch { criterion, marker } => write!(
                f,
                "absent criterion `{criterion}` expected outcome does not match marker `{marker}`"
            ),
            Self::MissingGateId { criterion } => {
                write!(
                    f,
                    "exit gate criterion `{criterion}` must specify `gate_id`"
                )
            }
            Self::UnexpectedGateIdOnDemo { criterion, gate_id } => write!(
                f,
                "demo criterion `{criterion}` must not carry exit gate_id `{gate_id}`"
            ),
            Self::PublicReconciliationClaim { criterion } => write!(
                f,
                "M0/M1 criterion `{criterion}` must not carry ClaimType::Reconciliation (ID-40)"
            ),
        }
    }
}

impl std::error::Error for InventoryError {}

/// Coverage verification errors against §43.5, §43.6 and §39.9.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CoverageError {
    MissingCriteria {
        section: &'static str,
        missing: Vec<String>,
    },
    UnexpectedCriteria {
        section: &'static str,
        unexpected: Vec<String>,
    },
    DuplicateGateCoverage {
        milestone: Milestone,
        gate_id: String,
        keys: Vec<String>,
    },
    MissingClaimLintCase,
    ClaimLintWrongRetireBead {
        retire_with: String,
    },
    MissingGateNetPartyExpectedFailure,
    InvalidGateNetPartyExpectedFailure {
        detail: String,
    },
}

impl fmt::Display for CoverageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingCriteria { section, missing } => {
                write!(
                    f,
                    "{section}: missing required criteria: {}",
                    missing.join(", ")
                )
            }
            Self::UnexpectedCriteria {
                section,
                unexpected,
            } => write!(
                f,
                "{section}: unexpected unlisted criteria: {}",
                unexpected.join(", ")
            ),
            Self::DuplicateGateCoverage {
                milestone,
                gate_id,
                keys,
            } => write!(
                f,
                "{milestone} exit gate `{gate_id}` covered by multiple criteria: {}",
                keys.join(", ")
            ),
            Self::MissingClaimLintCase => write!(
                f,
                "standing claim-lint case `{CLAIM_LINT_CRITERION_KEY}` is missing (§39.9 line 20332)"
            ),
            Self::ClaimLintWrongRetireBead { retire_with } => write!(
                f,
                "claim-lint marker must retire with BD-0021 (found {retire_with:?})"
            ),
            Self::MissingGateNetPartyExpectedFailure => write!(
                f,
                "`{GATE_NET_PARTY_CRITERION_KEY}` must record its ID-38 stated expected failure and Conflicted fallback (§43.6 line 21483)"
            ),
            Self::InvalidGateNetPartyExpectedFailure { detail } => {
                write!(
                    f,
                    "`{GATE_NET_PARTY_CRITERION_KEY}` fallback invalid: {detail}"
                )
            }
        }
    }
}

impl std::error::Error for CoverageError {}

// --- Raw wire types for strict deserialization and explicit validation ---

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawInventory {
    schema_version: u32,
    #[serde(default)]
    marker: Vec<RawMarkerRow>,
    #[serde(default)]
    criterion: Vec<RawCriterionRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMarkerRow {
    marker: String,
    capability: String,
    expected_failure: RawExpectedFailure,
    retire_with: String,
    plan_line: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawExpectedFailure {
    #[serde(default)]
    code: String,
    #[serde(default)]
    message: String,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum RawSubject {
    Present {
        check: String,
    },
    /// `marker` is optional on the wire so omitted/blank markers produce a
    /// structured `InventoryError::MissingMarker` (and kill `mut-inv-marker-optional`).
    Absent {
        #[serde(default)]
        marker: Option<String>,
    },
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum RawExpectedOutcome {
    Pass,
    MissingCapability {
        #[serde(default)]
        code: String,
        #[serde(default)]
        message: String,
    },
    ExpectedFailureWithFallback(StatedExpectedFailure),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCriterionRow {
    criterion: String,
    milestone: Milestone,
    kind: CriterionKind,
    #[serde(default)]
    gate_id: Option<String>,
    plan_line: u32,
    source: String,
    subject: RawSubject,
    expected: RawExpectedOutcome,
    #[serde(default)]
    claim_type: Option<ClaimType>,
    #[serde(default)]
    stated_expected_failure: Option<StatedExpectedFailure>,
}

/// Validated, content-addressed acceptance-criterion inventory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CriterionInventory {
    schema_version: u32,
    digest_sha256: String,
    markers: BTreeMap<MarkerId, MarkerRow>,
    criteria: Vec<CriterionRow>,
    by_key: BTreeMap<CriterionKey, usize>,
}

impl CriterionInventory {
    /// Load and validate the embedded week-one inventory (`crates/frr-harness/data/criteria.toml`).
    pub fn load_builtin() -> Result<Self, InventoryError> {
        Self::load_from_str(CRITERIA_TOML)
    }

    /// Load and validate an inventory from disk.
    pub fn load_from_path(path: &Path) -> Result<Self, InventoryError> {
        let text = fs::read_to_string(path).map_err(|err| InventoryError::Io {
            path: path.display().to_string(),
            message: err.to_string(),
        })?;
        Self::load_from_str(&text)
    }

    /// Parse and structurally validate an inventory from TOML text.
    pub fn load_from_str(toml_text: &str) -> Result<Self, InventoryError> {
        let raw: RawInventory =
            toml::from_str(toml_text).map_err(|err| InventoryError::TomlParse(err.to_string()))?;
        if raw.schema_version != SCHEMA_VERSION {
            return Err(InventoryError::UnsupportedSchemaVersion(raw.schema_version));
        }

        let mut markers = BTreeMap::new();
        for rm in raw.marker {
            let row = validate_marker(rm)?;
            if markers.contains_key(&row.marker) {
                return Err(InventoryError::DuplicateMarkerId {
                    marker: row.marker.0,
                });
            }
            markers.insert(row.marker.clone(), row);
        }

        let mut criteria = Vec::with_capacity(raw.criterion.len());
        let mut by_key = BTreeMap::new();
        for rc in raw.criterion {
            let row = validate_criterion(rc, &markers)?;
            if by_key.contains_key(&row.criterion) {
                #[cfg(feature = "mut-inv-dedupe-silent")]
                {
                    // §39.6 planted potency mutant `mut-inv-dedupe-silent`: silently keep the
                    // first of two duplicate criterion keys instead of failing load.
                    // Killed by `inventory_rejects_duplicate_key`.
                    MUT_INV_DEDUPE_SILENT_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-inv-dedupe-silent site=frr_harness::criteria::CriterionInventory::load_from_str key={}",
                        row.criterion
                    );
                    continue;
                }
                #[cfg(not(feature = "mut-inv-dedupe-silent"))]
                return Err(InventoryError::DuplicateCriterionKey {
                    key: row.criterion.0,
                });
            }
            let idx = criteria.len();
            by_key.insert(row.criterion.clone(), idx);
            criteria.push(row);
        }

        Ok(Self {
            schema_version: raw.schema_version,
            digest_sha256: sha256_hex(toml_text.as_bytes()),
            markers,
            criteria,
            by_key,
        })
    }

    pub fn schema_version(&self) -> u32 {
        self.schema_version
    }

    /// Lowercase hex SHA-256 digest of the inventory TOML bytes.
    pub fn digest_sha256(&self) -> &str {
        &self.digest_sha256
    }

    pub fn criteria(&self) -> &[CriterionRow] {
        &self.criteria
    }

    pub fn markers(&self) -> &BTreeMap<MarkerId, MarkerRow> {
        &self.markers
    }

    pub fn get(&self, key: &str) -> Option<&CriterionRow> {
        let lookup = CriterionKey(key.to_string());
        self.by_key.get(&lookup).map(|&idx| &self.criteria[idx])
    }

    pub fn marker(&self, id: &MarkerId) -> Option<&MarkerRow> {
        self.markers.get(id)
    }

    pub fn by_milestone(&self, milestone: Milestone) -> impl Iterator<Item = &CriterionRow> {
        self.criteria
            .iter()
            .filter(move |row| row.milestone == milestone)
    }

    pub fn exit_gates(&self, milestone: Milestone) -> impl Iterator<Item = &CriterionRow> {
        self.criteria
            .iter()
            .filter(move |row| row.milestone == milestone && row.kind == CriterionKind::ExitGate)
    }

    pub fn demos(&self, milestone: Milestone) -> impl Iterator<Item = &CriterionRow> {
        self.criteria
            .iter()
            .filter(move |row| row.milestone == milestone && row.kind == CriterionKind::Demo)
    }

    /// Registered markers that are not referenced by any `Absent` criterion.
    pub fn unused_markers(&self) -> Vec<&MarkerId> {
        let used: BTreeSet<&MarkerId> = self
            .criteria
            .iter()
            .filter_map(|row| match &row.subject {
                Subject::Absent { marker } => Some(marker),
                Subject::Present { .. } => None,
            })
            .collect();
        self.markers
            .keys()
            .filter(|id| !used.contains(id))
            .collect()
    }

    /// Verify that all 11 M0 exit gates (§43.5 / §44.4 rule 26) each appear exactly once.
    pub fn verify_m0_exit_gates(&self) -> Result<BTreeSet<String>, CoverageError> {
        self.verify_exit_gate_set(
            Milestone::M0,
            "§43.5 M0 exit gates",
            &REQUIRED_M0_EXIT_GATES,
        )
    }

    /// Verify that all 55 M1 exit gates (§43.6 / §44.4 rule 20 / BD-0176) each appear exactly once.
    pub fn verify_m1_exit_gates(&self) -> Result<BTreeSet<String>, CoverageError> {
        self.verify_exit_gate_set(
            Milestone::M1,
            "§43.6 M1 exit gates",
            &REQUIRED_M1_EXIT_GATES,
        )
    }

    /// Verify that every M0 and M1 demo bullet (§43.5 lines 21446–21448, §43.6 lines 21485–21487)
    /// appears exactly once.
    pub fn verify_demos(&self) -> Result<BTreeSet<String>, CoverageError> {
        let mut covered = BTreeSet::new();
        for (milestone, section, required) in [
            (
                Milestone::M0,
                "§43.5 M0 demos",
                REQUIRED_M0_DEMOS.as_slice(),
            ),
            (
                Milestone::M1,
                "§43.6 M1 demos",
                REQUIRED_M1_DEMOS.as_slice(),
            ),
        ] {
            let expected: BTreeSet<String> = required.iter().map(|s| (*s).to_string()).collect();
            let actual: BTreeSet<String> = self
                .demos(milestone)
                .map(|row| row.criterion.as_str().to_string())
                .collect();
            let missing: Vec<String> = expected.difference(&actual).cloned().collect();
            if !missing.is_empty() {
                return Err(CoverageError::MissingCriteria { section, missing });
            }
            let unexpected: Vec<String> = actual.difference(&expected).cloned().collect();
            if !unexpected.is_empty() {
                return Err(CoverageError::UnexpectedCriteria {
                    section,
                    unexpected,
                });
            }
            covered.extend(actual);
        }
        Ok(covered)
    }

    /// Verify that the standing claim-lint case (`GATE-EPI-7`) is present and,
    /// while absent, is registered under a `BD-0021` marker (§39.9 line 20332).
    pub fn verify_claim_lint_registered(&self) -> Result<&CriterionRow, CoverageError> {
        let row = self
            .get(CLAIM_LINT_CRITERION_KEY)
            .ok_or(CoverageError::MissingClaimLintCase)?;
        if let Subject::Absent { marker } = &row.subject
            && let Some(m) = self.marker(marker)
            && !m.retire_with.contains("BD-0021")
        {
            return Err(CoverageError::ClaimLintWrongRetireBead {
                retire_with: m.retire_with.clone(),
            });
        }
        Ok(row)
    }

    /// Verify that `M1.exit.GATE-NET-PARTY` carries its stated expected failure
    /// (95% target vs 89.5% baseline, ID-38) and `Conflicted` fallback (§43.6 line 21483).
    pub fn verify_gate_net_party_fallback(&self) -> Result<&CriterionRow, CoverageError> {
        let row = self
            .get(GATE_NET_PARTY_CRITERION_KEY)
            .ok_or(CoverageError::MissingGateNetPartyExpectedFailure)?;
        let fallback = row
            .stated_expected_failure
            .as_ref()
            .or_else(|| match &row.expected {
                ExpectedOutcome::ExpectedFailureWithFallback(f) => Some(f),
                _ => None,
            })
            .ok_or(CoverageError::MissingGateNetPartyExpectedFailure)?;
        if !fallback.target.contains("95%") {
            return Err(CoverageError::InvalidGateNetPartyExpectedFailure {
                detail: "target must state 95%".to_string(),
            });
        }
        if !fallback.baseline.contains("89.5%") || !fallback.baseline.contains("ID-38") {
            return Err(CoverageError::InvalidGateNetPartyExpectedFailure {
                detail: "baseline must cite 89.5% and ID-38".to_string(),
            });
        }
        if !fallback.fallback.contains("Conflicted") {
            return Err(CoverageError::InvalidGateNetPartyExpectedFailure {
                detail: "fallback must state Conflicted".to_string(),
            });
        }
        Ok(row)
    }

    /// Run all coverage checks (11 M0 exit gates, 55 M1 exit gates, 6 demos,
    /// BD-0021 claim-lint registration, and GATE-NET-PARTY fallback).
    pub fn verify_coverage(&self) -> Result<CoverageReport, CoverageError> {
        let m0_gates = self.verify_m0_exit_gates()?;
        let m1_gates = self.verify_m1_exit_gates()?;
        let _demos = self.verify_demos()?;
        let _claim_lint = self.verify_claim_lint_registered()?;
        let _party = self.verify_gate_net_party_fallback()?;

        let present_count = self
            .criteria
            .iter()
            .filter(|r| matches!(r.subject, Subject::Present { .. }))
            .count();
        let absent_count = self.criteria.len() - present_count;
        let standing_checks = self
            .criteria
            .iter()
            .filter(|r| r.kind == CriterionKind::StandingCheck)
            .count();

        Ok(CoverageReport {
            total_criteria: self.criteria.len(),
            total_markers: self.markers.len(),
            present_count,
            absent_count,
            m0_exit_gates: m0_gates.len(),
            m1_exit_gates: m1_gates.len(),
            m0_demos: self.demos(Milestone::M0).count(),
            m1_demos: self.demos(Milestone::M1).count(),
            standing_checks,
            digest_sha256: self.digest_sha256.clone(),
        })
    }

    fn verify_exit_gate_set(
        &self,
        milestone: Milestone,
        section: &'static str,
        required: &[&str],
    ) -> Result<BTreeSet<String>, CoverageError> {
        let mut by_gate: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for row in self.exit_gates(milestone) {
            if let Some(gate_id) = &row.gate_id {
                by_gate
                    .entry(gate_id.clone())
                    .or_default()
                    .push(row.criterion.as_str().to_string());
            }
        }
        for (gate_id, keys) in &by_gate {
            if keys.len() > 1 {
                return Err(CoverageError::DuplicateGateCoverage {
                    milestone,
                    gate_id: gate_id.clone(),
                    keys: keys.clone(),
                });
            }
        }

        let expected: BTreeSet<String> = required.iter().map(|s| (*s).to_string()).collect();
        let actual: BTreeSet<String> = by_gate.keys().cloned().collect();
        let missing: Vec<String> = expected.difference(&actual).cloned().collect();
        if !missing.is_empty() {
            return Err(CoverageError::MissingCriteria { section, missing });
        }
        let unexpected: Vec<String> = actual.difference(&expected).cloned().collect();
        if !unexpected.is_empty() {
            return Err(CoverageError::UnexpectedCriteria {
                section,
                unexpected,
            });
        }
        Ok(actual)
    }
}

/// Compute lowercase hexadecimal SHA-256 digest of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        use core::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn require_non_empty(val: &str, context: &str, field: &'static str) -> Result<(), InventoryError> {
    if val.trim().is_empty() {
        Err(InventoryError::EmptyField {
            context: context.to_string(),
            field,
        })
    } else {
        Ok(())
    }
}

fn valid_retire_with(retire_with: &str) -> bool {
    let parts: Vec<&str> = retire_with.split(',').map(str::trim).collect();
    !parts.is_empty()
        && parts.iter().all(|part| {
            let digits = part
                .strip_prefix("BD-")
                .or_else(|| part.strip_prefix("BDX-"));
            digits.is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        })
}

fn validate_marker(raw: RawMarkerRow) -> Result<MarkerRow, InventoryError> {
    let ctx = format!("marker `{}`", raw.marker);
    require_non_empty(&raw.marker, "marker row", "marker")?;
    require_non_empty(&raw.capability, &ctx, "capability")?;
    require_non_empty(&raw.retire_with, &ctx, "retire_with")?;
    if raw.plan_line == 0 {
        return Err(InventoryError::InvalidPlanLine { context: ctx });
    }
    if !valid_retire_with(&raw.retire_with) {
        return Err(InventoryError::InvalidRetireBead {
            marker: raw.marker,
            retire_with: raw.retire_with,
        });
    }
    if raw.expected_failure.code.trim().is_empty() {
        return Err(InventoryError::EmptyExpectedFailure {
            marker: raw.marker,
            field: "code",
        });
    }
    if raw.expected_failure.message.trim().is_empty() {
        return Err(InventoryError::EmptyExpectedFailure {
            marker: raw.marker,
            field: "message",
        });
    }

    Ok(MarkerRow {
        marker: MarkerId(raw.marker),
        capability: raw.capability,
        expected_failure: ExpectedFailure {
            code: raw.expected_failure.code,
            message: raw.expected_failure.message,
        },
        retire_with: raw.retire_with,
        plan_line: raw.plan_line,
    })
}

fn validate_stated_expected_failure(
    sef: &StatedExpectedFailure,
    ctx: &str,
) -> Result<(), InventoryError> {
    require_non_empty(&sef.target, ctx, "stated_expected_failure.target")?;
    require_non_empty(&sef.baseline, ctx, "stated_expected_failure.baseline")?;
    require_non_empty(&sef.fallback, ctx, "stated_expected_failure.fallback")?;
    if sef.plan_line == 0 {
        return Err(InventoryError::InvalidPlanLine {
            context: format!("{ctx} stated_expected_failure"),
        });
    }
    Ok(())
}

fn validate_criterion(
    raw: RawCriterionRow,
    markers: &BTreeMap<MarkerId, MarkerRow>,
) -> Result<CriterionRow, InventoryError> {
    require_non_empty(&raw.criterion, "criterion row", "criterion")?;
    let ctx = format!("criterion `{}`", raw.criterion);
    require_non_empty(&raw.source, &ctx, "source")?;
    if raw.plan_line == 0 {
        return Err(InventoryError::InvalidPlanLine { context: ctx });
    }

    if raw.claim_type == Some(ClaimType::Reconciliation) {
        return Err(InventoryError::PublicReconciliationClaim {
            criterion: raw.criterion,
        });
    }

    match raw.kind {
        CriterionKind::ExitGate => match &raw.gate_id {
            Some(g) if !g.trim().is_empty() => {}
            _ => {
                return Err(InventoryError::MissingGateId {
                    criterion: raw.criterion,
                });
            }
        },
        CriterionKind::Demo => {
            if let Some(gate_id) = &raw.gate_id {
                return Err(InventoryError::UnexpectedGateIdOnDemo {
                    criterion: raw.criterion,
                    gate_id: gate_id.clone(),
                });
            }
        }
        CriterionKind::StandingCheck => {
            if let Some(g) = &raw.gate_id {
                require_non_empty(g, &ctx, "gate_id")?;
            }
        }
    }

    if let Some(sef) = &raw.stated_expected_failure {
        validate_stated_expected_failure(sef, &ctx)?;
    }

    let expected = match raw.expected {
        RawExpectedOutcome::Pass => ExpectedOutcome::Pass,
        RawExpectedOutcome::MissingCapability { code, message } => {
            ExpectedOutcome::MissingCapability(ExpectedFailure { code, message })
        }
        RawExpectedOutcome::ExpectedFailureWithFallback(sef) => {
            validate_stated_expected_failure(&sef, &ctx)?;
            ExpectedOutcome::ExpectedFailureWithFallback(sef)
        }
    };

    let subject = match raw.subject {
        RawSubject::Present { check } => {
            require_non_empty(&check, &ctx, "subject.check")?;
            if matches!(expected, ExpectedOutcome::MissingCapability(_)) {
                return Err(InventoryError::PresentSubjectExpectsMissingCapability {
                    criterion: raw.criterion,
                });
            }
            Subject::Present {
                check: CaseFnId(check),
            }
        }
        RawSubject::Absent { marker } => {
            let raw_marker = match marker {
                Some(m) if !m.trim().is_empty() => m,
                _ => {
                    #[cfg(feature = "mut-inv-marker-optional")]
                    {
                        // §39.6 planted potency mutant `mut-inv-marker-optional`: allow an
                        // `Absent` subject to load without a registered marker.
                        // Killed by `inventory_rejects_dangling_marker`.
                        MUT_INV_MARKER_OPTIONAL_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
                        eprintln!(
                            "MUTANT_ACTIVATED: mut-inv-marker-optional site=frr_harness::criteria::validate_criterion criterion={}",
                            raw.criterion
                        );
                        return Ok(CriterionRow {
                            criterion: CriterionKey(raw.criterion),
                            milestone: raw.milestone,
                            kind: raw.kind,
                            gate_id: raw.gate_id,
                            plan_line: raw.plan_line,
                            source: raw.source,
                            subject: Subject::Absent {
                                marker: MarkerId(String::new()),
                            },
                            expected,
                            claim_type: raw.claim_type,
                            stated_expected_failure: raw.stated_expected_failure,
                        });
                    }
                    #[cfg(not(feature = "mut-inv-marker-optional"))]
                    return Err(InventoryError::MissingMarker {
                        criterion: raw.criterion,
                    });
                }
            };
            let marker_id = MarkerId(raw_marker);
            let marker_row =
                markers
                    .get(&marker_id)
                    .ok_or_else(|| InventoryError::DanglingMarker {
                        criterion: raw.criterion.clone(),
                        marker: marker_id.0.clone(),
                    })?;
            match &expected {
                ExpectedOutcome::MissingCapability(ef) if ef == &marker_row.expected_failure => {}
                _ => {
                    return Err(InventoryError::AbsentSubjectExpectedMismatch {
                        criterion: raw.criterion,
                        marker: marker_id.0,
                    });
                }
            }
            Subject::Absent { marker: marker_id }
        }
    };

    Ok(CriterionRow {
        criterion: CriterionKey(raw.criterion),
        milestone: raw.milestone,
        kind: raw.kind,
        gate_id: raw.gate_id,
        plan_line: raw.plan_line,
        source: raw.source,
        subject,
        expected,
        claim_type: raw.claim_type,
        stated_expected_failure: raw.stated_expected_failure,
    })
}
