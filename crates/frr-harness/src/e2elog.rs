//! BD-0048: structured e2e log schema and validator (plan §45.2).
//!
//! Defines the shared serde Rust types for `plan.json` and `log.jsonl`
//! (`cab_step`, `artifact_step`, `runner_fault`, `summary`, and `interruption`),
//! embeds the companion JSON Schemas (`schema/e2e_log.schema.json` and
//! `schema/e2e_plan.schema.json`), and validates runs against rules V1–V12.
//!
//! HYPOTHESIS items tracked explicitly per BD-0048:
//! - Module path (`frr_harness::e2elog`), CLI name (`frr-harness validate-log`),
//!   verdict enum names (`ValidationVerdict::{Valid, Invalid, Incomplete}`),
//!   `Incomplete { last_step: Option<StepId> }` (uses `Option` so an interruption
//!   before step 1 never fabricates a synthetic step ID), and `Plan::self_test`.
//! - Default digest algorithm is `blake3:` (64 lowercase hex); `sha256:` (64
//!   lowercase hex) is also registered for Week-0 archive records (BD-0010,
//!   BDX-0002, PO-SRC-4). Algorithms are never mixed across comparisons (V6).
//! - On `artifact_step`, `alloc` is optional (`null` or omitted allowed).
//! - `claim_type` validates against the closed §39.2 / BD-0019.1 vocabulary
//!   wire strings (`KnownAnswer`, `Parity`, `ValidatedScoped:Holdout`,
//!   `ValidatedScoped:Prospective`, `Reconciliation:<PartnerId>`, `Performance`,
//!   or `null`).

use core::fmt;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
#[cfg(any(
    feature = "mut-val-skip-totals",
    feature = "mut-val-accept-exit1",
    feature = "mut-val-summary-optional"
))]
use std::sync::atomic::{AtomicU64, Ordering};

/// Embedded JSON Schema (Draft 2020-12) for one `log.jsonl` record.
pub const E2E_LOG_SCHEMA_JSON: &str = include_str!("../schema/e2e_log.schema.json");

/// Embedded JSON Schema (Draft 2020-12) for `plan.json`.
pub const E2E_PLAN_SCHEMA_JSON: &str = include_str!("../schema/e2e_plan.schema.json");

/// Path fragment identifying BD-0049 harness self-test fixture stubs (V12).
pub const HARNESS_STUB_PATH_MARKER: &str = "frr-harness/fixtures/e2e/";

/// Only these bead IDs may declare `self_test: true` or harness fixture stubs (V12).
pub const SELF_TEST_ALLOWED_BEADS: [&str; 2] = ["BD-0049", "BD-0050"];

/// CLI exit code for `ValidationVerdict::Valid { met: true, .. }` (CV-4).
pub const EXIT_VALID_MET: i32 = 0;

/// CLI exit code for `ValidationVerdict::Valid { met: false, .. }` (CV-4).
pub const EXIT_VALID_UNMET: i32 = 2;

/// CLI exit code for `Invalid`, `Incomplete`, or unreadable run inputs (CV-4).
pub const EXIT_INVALID_OR_INCOMPLETE: i32 = 3;

/// CLI exit code for command-line usage errors (exit 1 is never emitted).
pub const EXIT_USAGE: i32 = 4;

/// Committed help text for the `frr-harness` validator CLI (BD-0048 close evidence).
pub const CLI_HELP: &str = "\
frr-harness — FrankenRailroads e2e structured log validator (BD-0048, plan §45.2)

USAGE:
  frr-harness validate-log <run_dir>
  frr-harness --help

SUBCOMMANDS:
  validate-log <run_dir>    Validate <run_dir>/plan.json and <run_dir>/log.jsonl
                            against rules V1-V12 and print a JSON verdict to stdout.

RULES ENFORCED:
  V1   Tag-specific required fields, closed vocabularies (phase, claim_type, refusal_code)
  V2   Planned step IDs appear exactly once (no missing, repeated, or unexpected steps)
  V3   Exactly one summary record and it is the last record (interruption may precede it)
  V4   Summary counts, first_failing, bead, and plan metadata match the step records
  V5   Zero-step plan with a summary is rejected as ineligible
  V6   Registered digests only (blake3:<64hex>, sha256:<64hex>); no algorithm mixing
  V7   Skip requires a non-empty reason; required skipped/unexecuted/failed/faulted -> unmet
  V8   Cab step exit_code == 1 is rejected (PO-CAB-4); artifact child_exit is exempt
  V9   Missing terminal summary is Incomplete, never an inferred pass
  V10  Replay references carry projection_kind; sampled_projection vs full_trace is rejected
  V11  No raw secret argument values declared in plan.json may appear in log.jsonl
  V12  Harness stubs under frr-harness/fixtures/e2e/ require BD-0049/BD-0050 + self_test: true

EXIT CODES (exit 1 is never emitted):
  0    Valid and all required steps met (or --help)
  2    Valid log, but one or more required steps are unmet
  3    Invalid log, incomplete run, or unreadable plan.json / log.jsonl
  4    CLI usage error

SCHEMAS:
  crates/frr-harness/schema/e2e_log.schema.json
  crates/frr-harness/schema/e2e_plan.schema.json
";

/// Required JSON keys for `cab_step` (tag + all 18 verbatim §45.2 fields).
pub const CAB_STEP_REQUIRED_FIELDS: [&str; 19] = [
    "tag",
    "ts_utc",
    "run_id",
    "script",
    "step",
    "verb",
    "argv_digest",
    "world_digest",
    "artifact_digest",
    "input_digest",
    "output_digest",
    "exit_code",
    "refusal_code",
    "flags",
    "duration_ms",
    "alloc",
    "claim_type",
    "reality",
    "verdict",
];

/// Optional JSON keys permitted on `cab_step` (skip reason + stateful anchors/receipts).
pub const CAB_STEP_OPTIONAL_FIELDS: [&str; 4] =
    ["reason", "anchor_before", "anchor_after", "receipt_refs"];

/// The eleven Cab-only fields that must be `null` when present on `artifact_step`.
pub const CAB_ONLY_FIELDS: [&str; 11] = [
    "verb",
    "argv_digest",
    "world_digest",
    "artifact_digest",
    "input_digest",
    "output_digest",
    "exit_code",
    "refusal_code",
    "flags",
    "claim_type",
    "reality",
];

/// Required JSON keys for `artifact_step`.
pub const ARTIFACT_STEP_REQUIRED_FIELDS: [&str; 9] = [
    "tag",
    "ts_utc",
    "run_id",
    "script",
    "step",
    "object",
    "digest",
    "verdict",
    "duration_ms",
];

/// Optional JSON keys permitted on `artifact_step` (in addition to `CAB_ONLY_FIELDS` and
/// plan-declared `steps[].record` fields).
pub const ARTIFACT_STEP_OPTIONAL_FIELDS: [&str; 4] = ["alloc", "predicate", "child_exit", "reason"];

/// Required JSON keys for `runner_fault`.
pub const RUNNER_FAULT_REQUIRED_FIELDS: [&str; 7] = [
    "tag", "ts_utc", "run_id", "script", "step", "cause", "phase",
];

/// Required JSON keys for `summary`.
pub const SUMMARY_REQUIRED_FIELDS: [&str; 13] = [
    "tag",
    "ts_utc",
    "run_id",
    "script",
    "denominator",
    "passed",
    "failed",
    "skipped",
    "unexecuted",
    "first_failing",
    "run_manifest",
    "bead",
    "replay_refs",
];

/// Optional JSON keys permitted on `summary`.
pub const SUMMARY_OPTIONAL_FIELDS: [&str; 6] = [
    "faults",
    "runner",
    "plant",
    "reruns",
    "budget",
    "inventory_denominator",
];

/// Required JSON keys for `interruption`.
pub const INTERRUPTION_REQUIRED_FIELDS: [&str; 6] =
    ["tag", "ts_utc", "run_id", "script", "step", "cause"];

/// Optional JSON keys permitted on `interruption`.
pub const INTERRUPTION_OPTIONAL_FIELDS: [&str; 3] = ["last_step", "signal", "budget"];

/// The four PO-CAB-1 envelope flag field names (§31.5).
pub const ENVELOPE_FLAG_FIELDS: [&str; 4] = [
    "movement_authority_issued",
    "track_safety_signoff",
    "regulatory_compliance_claim",
    "real_carrier_forecast",
];

/// Closed fixed-string `claim_type` variants (excluding parameterized `Reconciliation:<PartnerId>`).
pub const FIXED_CLAIM_TYPES: [&str; 5] = [
    "KnownAnswer",
    "Parity",
    "ValidatedScoped:Holdout",
    "ValidatedScoped:Prospective",
    "Performance",
];

/// Whether the §39.6 `mut-val-skip-totals` mutant feature is compiled in.
pub const MUT_VAL_SKIP_TOTALS_ENABLED: bool = cfg!(feature = "mut-val-skip-totals");

/// Whether the §39.6 `mut-val-accept-exit1` mutant feature is compiled in.
pub const MUT_VAL_ACCEPT_EXIT1_ENABLED: bool = cfg!(feature = "mut-val-accept-exit1");

/// Whether the §39.6 `mut-val-summary-optional` mutant feature is compiled in.
pub const MUT_VAL_SUMMARY_OPTIONAL_ENABLED: bool = cfg!(feature = "mut-val-summary-optional");

#[cfg(feature = "mut-val-skip-totals")]
static MUT_VAL_SKIP_TOTALS_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);

#[cfg(feature = "mut-val-accept-exit1")]
static MUT_VAL_ACCEPT_EXIT1_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);

#[cfg(feature = "mut-val-summary-optional")]
static MUT_VAL_SUMMARY_OPTIONAL_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);

/// Activation count for `mut-val-skip-totals` (§39.6).
pub fn mut_val_skip_totals_activations() -> u64 {
    #[cfg(feature = "mut-val-skip-totals")]
    {
        MUT_VAL_SKIP_TOTALS_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-val-skip-totals"))]
    {
        0
    }
}

/// Activation count for `mut-val-accept-exit1` (§39.6).
pub fn mut_val_accept_exit1_activations() -> u64 {
    #[cfg(feature = "mut-val-accept-exit1")]
    {
        MUT_VAL_ACCEPT_EXIT1_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-val-accept-exit1"))]
    {
        0
    }
}

/// Activation count for `mut-val-summary-optional` (§39.6).
pub fn mut_val_summary_optional_activations() -> u64 {
    #[cfg(feature = "mut-val-summary-optional")]
    {
        MUT_VAL_SUMMARY_OPTIONAL_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-val-summary-optional"))]
    {
        0
    }
}

/// Runner-bound step identifier.
pub type StepId = String;

type CheckResult<T = ()> = Result<T, Box<Violation>>;

/// Registered digest algorithm (V6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DigestAlgorithm {
    /// Default workspace algorithm (HYPOTHESIS).
    Blake3,
    /// Week-0 archive and raw capture algorithm (PO-SRC-4, BD-0010, BDX-0002).
    Sha256,
}

impl DigestAlgorithm {
    /// Canonical string prefix before `:` (e.g. `"blake3"` or `"sha256"`).
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Blake3 => "blake3",
            Self::Sha256 => "sha256",
        }
    }
}

impl fmt::Display for DigestAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.prefix())
    }
}

/// Validated algorithm-tagged digest (`blake3:<64hex>` or `sha256:<64hex>`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Digest(String);

impl Digest {
    /// Parse and validate `<algo>:<64-lowercase-hex>`.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let Some((algo, hex)) = raw.split_once(':') else {
            return Err(format!(
                "digest `{raw}` lacks `<algorithm>:<64hex>` prefix (expected `blake3:` or `sha256:`)"
            ));
        };
        match algo {
            "blake3" | "sha256" => {}
            other => {
                return Err(format!(
                    "unregistered digest algorithm `{other}` (expected `blake3` or `sha256`)"
                ));
            }
        }
        if hex.len() != 64
            || !hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(format!(
                "digest `{raw}` must carry exactly 64 lowercase hexadecimal characters"
            ));
        }
        Ok(Self(raw.to_owned()))
    }

    /// Compute a `blake3:<64hex>` digest over bytes.
    pub fn blake3_bytes(bytes: &[u8]) -> Self {
        let hash = blake3::hash(bytes);
        Self(format!("blake3:{}", hash.to_hex()))
    }

    /// Compute a `sha256:<64hex>` digest over bytes.
    pub fn sha256_bytes(bytes: &[u8]) -> Self {
        use core::fmt::Write as _;
        use sha2::{Digest as _, Sha256};
        let digest = Sha256::digest(bytes);
        let mut hex = String::with_capacity(64);
        for byte in digest {
            let _ = write!(&mut hex, "{byte:02x}");
        }
        Self(format!("sha256:{hex}"))
    }

    /// Digest algorithm prefix.
    pub fn algorithm(&self) -> DigestAlgorithm {
        if self.0.starts_with("sha256:") {
            DigestAlgorithm::Sha256
        } else {
            DigestAlgorithm::Blake3
        }
    }

    /// Full string representation (`<algo>:<64hex>`).
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Step verdict vocabulary for `cab_step` and `artifact_step`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepVerdict {
    Pass,
    Fail,
    Skip,
    Unexecuted,
}

/// Runner fault phases (§45.2, aligned with BD-0007.3 and BD-0049).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FaultPhase {
    Setup,
    Launch,
    Output,
}

/// Planned step variant in `plan.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannedStepKind {
    CabStep,
    ArtifactStep,
}

/// The four PO-CAB-1 envelope flags (§31.5), logged as read on `cab_step`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnvelopeFlags {
    pub movement_authority_issued: bool,
    pub track_safety_signoff: bool,
    pub regulatory_compliance_claim: bool,
    pub real_carrier_forecast: bool,
}

/// Recorded host core allocation and load (MF-4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllocInfo {
    pub cores: Option<u32>,
    pub load1: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheduled_cores: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_contended: Option<bool>,
}

/// Replay trace projection kind (§39.11, §45.2, V10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectionKind {
    FullTrace,
    SampledProjection,
}

/// Replay receipt reference recorded on `summary.replay_refs` (§45.2, V10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayRef {
    pub receipt_id: String,
    pub projection_kind: ProjectionKind,
    pub digest: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compared_against_kind: Option<ProjectionKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compared_against_digest: Option<String>,
}

/// Bounded diagnostics byte budget with summary and interruption reservations (MF-5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogBudget {
    pub byte_budget: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_used: Option<u64>,
    pub summary_reserve_bytes: u64,
    pub interruption_reserve_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sampled_bytes_admitted: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
}

/// `cab_step` record (§45.2: 18 required fields + optional skip reason & stateful fields).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CabStep {
    pub ts_utc: String,
    pub run_id: String,
    pub script: String,
    pub step: StepId,
    pub verb: String,
    pub argv_digest: String,
    pub world_digest: Option<String>,
    pub artifact_digest: Option<String>,
    pub input_digest: Option<String>,
    pub output_digest: Option<String>,
    pub exit_code: Option<i32>,
    pub refusal_code: Option<String>,
    pub flags: Option<EnvelopeFlags>,
    pub duration_ms: u64,
    pub alloc: AllocInfo,
    pub claim_type: Option<String>,
    pub reality: String,
    pub verdict: StepVerdict,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor_before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor_after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt_refs: Option<Vec<String>>,
}

/// `artifact_step` record (§45.2): checks an artifact object/digest/predicate with Cab-only
/// fields serialized as `null`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArtifactStep {
    pub ts_utc: String,
    pub run_id: String,
    pub script: String,
    pub step: StepId,
    pub object: String,
    pub digest: Option<String>,
    pub verdict: StepVerdict,
    pub duration_ms: u64,
    #[serde(default)]
    pub alloc: Option<AllocInfo>,
    #[serde(default)]
    pub predicate: Option<String>,
    #[serde(default)]
    pub child_exit: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default)]
    pub verb: Option<()>,
    #[serde(default)]
    pub argv_digest: Option<()>,
    #[serde(default)]
    pub world_digest: Option<()>,
    #[serde(default)]
    pub artifact_digest: Option<()>,
    #[serde(default)]
    pub input_digest: Option<()>,
    #[serde(default)]
    pub output_digest: Option<()>,
    #[serde(default)]
    pub exit_code: Option<()>,
    #[serde(default)]
    pub refusal_code: Option<()>,
    #[serde(default)]
    pub flags: Option<()>,
    #[serde(default)]
    pub claim_type: Option<()>,
    #[serde(default)]
    pub reality: Option<()>,
    /// Extra fields explicitly declared via `plan.steps[].record` (Week-0 `plan_file`).
    #[serde(flatten, default)]
    pub extra_fields: BTreeMap<String, Value>,
}

/// `runner_fault` record (§45.2): setup, launch, or output fault owned by the runner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunnerFault {
    pub ts_utc: String,
    pub run_id: String,
    pub script: String,
    pub step: StepId,
    pub cause: String,
    pub phase: FaultPhase,
}

/// `summary` record (§45.2): runner-computed terminal summary, must appear once at the end.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryRecord {
    pub ts_utc: String,
    pub run_id: String,
    pub script: String,
    pub denominator: u64,
    pub passed: u64,
    pub failed: u64,
    pub skipped: u64,
    pub unexecuted: u64,
    pub first_failing: Option<StepId>,
    pub run_manifest: Option<String>,
    pub bead: String,
    pub replay_refs: Vec<ReplayRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub faults: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plant: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reruns: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget: Option<LogBudget>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inventory_denominator: Option<Value>,
}

/// `interruption` record (§45.2, MF-5, V9): emitted on abrupt termination.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterruptionRecord {
    pub ts_utc: String,
    pub run_id: String,
    pub script: String,
    pub step: Option<StepId>,
    pub cause: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_step: Option<StepId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget: Option<LogBudget>,
}

/// Tagged NDJSON record stored in `log.jsonl` (§45.2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tag", rename_all = "snake_case")]
pub enum LogRecord {
    CabStep(CabStep),
    ArtifactStep(ArtifactStep),
    RunnerFault(RunnerFault),
    Summary(SummaryRecord),
    Interruption(InterruptionRecord),
}

impl LogRecord {
    /// The canonical wire tag string for this record variant.
    pub const fn tag(&self) -> &'static str {
        match self {
            Self::CabStep(_) => "cab_step",
            Self::ArtifactStep(_) => "artifact_step",
            Self::RunnerFault(_) => "runner_fault",
            Self::Summary(_) => "summary",
            Self::Interruption(_) => "interruption",
        }
    }
}

fn default_true() -> bool {
    true
}

/// One runner-bound step entry inside `plan.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlannedStep {
    pub step: StepId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<PlannedStepKind>,
    #[serde(default = "default_true")]
    pub required: bool,
    #[serde(default)]
    pub stateful: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_digest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predicate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_exit: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_refusal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixture_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub record: Vec<String>,
}

/// Runner-bound step plan written to `plan.json` before execution (§45.2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub run_id: String,
    pub script: String,
    pub bead: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runner: Option<String>,
    #[serde(default)]
    pub self_test: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frr_binary: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub secret_values: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget: Option<LogBudget>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plant: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reruns: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breakdown: Option<Value>,
    pub steps: Vec<PlannedStep>,
}

/// Structured violation category returned inside [`ValidationVerdict::Invalid`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViolationKind {
    InvalidPlan,
    Schema,
    MissingField,
    InvalidFieldValue,
    MissingStep,
    RepeatedStep,
    UnexpectedStep,
    SummaryCount,
    SummaryNotLast,
    Totals,
    ZeroSteps,
    Digest,
    SkipWithoutReason,
    CabExitCodeOne,
    ProjectionMismatch,
    SecretLeak,
    StubOutsideSelfTest,
}

/// First validation failure encountered when validating a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Violation {
    pub rule: String,
    pub kind: ViolationKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<StepId>,
    pub detail: String,
}

impl Violation {
    fn boxed(rule: &str, kind: ViolationKind, detail: impl Into<String>) -> Box<Self> {
        Box::new(Self {
            rule: rule.to_owned(),
            kind,
            line: None,
            tag: None,
            field: None,
            step: None,
            detail: detail.into(),
        })
    }

    fn line(mut self: Box<Self>, line: usize) -> Box<Self> {
        self.line = Some(line);
        self
    }

    fn opt_line(mut self: Box<Self>, line: Option<usize>) -> Box<Self> {
        self.line = line;
        self
    }

    fn tag(mut self: Box<Self>, tag: &str) -> Box<Self> {
        self.tag = Some(tag.to_owned());
        self
    }

    fn opt_tag(mut self: Box<Self>, tag: Option<&str>) -> Box<Self> {
        self.tag = tag.map(str::to_owned);
        self
    }

    fn field(mut self: Box<Self>, field: impl Into<String>) -> Box<Self> {
        self.field = Some(field.into());
        self
    }

    fn opt_field(mut self: Box<Self>, field: Option<String>) -> Box<Self> {
        self.field = field;
        self
    }

    fn step(mut self: Box<Self>, step: impl Into<String>) -> Box<Self> {
        self.step = Some(step.into());
        self
    }

    fn opt_step(mut self: Box<Self>, step: Option<String>) -> Box<Self> {
        self.step = step;
        self
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}:{:?}]", self.rule, self.kind)?;
        if let Some(line) = self.line {
            write!(f, " line {line}")?;
        }
        if let Some(tag) = &self.tag {
            write!(f, " ({tag})")?;
        }
        if let Some(field) = &self.field {
            write!(f, " field `{field}`")?;
        }
        if let Some(step) = &self.step {
            write!(f, " step `{step}`")?;
        }
        write!(f, ": {}", self.detail)
    }
}

/// Typed validator verdict (BD-0048 HYPOTHESIS names).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "verdict")]
pub enum ValidationVerdict {
    Valid {
        met: bool,
        unmet_required: Vec<StepId>,
    },
    Invalid {
        first: Violation,
    },
    Incomplete {
        last_step: Option<StepId>,
    },
}

impl ValidationVerdict {
    /// CV-4 CLI exit code for this verdict (0 met, 2 unmet, 3 invalid/incomplete; never 1).
    pub const fn exit_code(&self) -> i32 {
        match self {
            Self::Valid { met: true, .. } => EXIT_VALID_MET,
            Self::Valid { met: false, .. } => EXIT_VALID_UNMET,
            Self::Invalid { .. } | Self::Incomplete { .. } => EXIT_INVALID_OR_INCOMPLETE,
        }
    }
}

/// Full output of validating a run directory or `(plan_json, log_jsonl)` pair.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidationReport {
    pub verdict: ValidationVerdict,
    pub records: Vec<LogRecord>,
    pub plan_bead: Option<String>,
    pub plan_self_test: bool,
    pub plan_plant: Option<String>,
    pub exit_code: i32,
}

impl ValidationReport {
    /// Whether this validated log may count as acceptance evidence for `criterion_bead`
    /// under GATE-HARN-4 and V12 (self-test and planted-negative runs never count).
    pub fn eligible_for_criterion_evidence(&self, criterion_bead: &str) -> bool {
        matches!(self.verdict, ValidationVerdict::Valid { met: true, .. })
            && !self.plan_self_test
            && self.plan_plant.is_none()
            && self.plan_bead.as_deref() == Some(criterion_bead)
    }
}

/// Returns `true` when `raw` matches the closed MF-1 / §39.2 `claim_type` vocabulary.
pub fn is_valid_claim_type(raw: &str) -> bool {
    if FIXED_CLAIM_TYPES.contains(&raw) {
        return true;
    }
    if let Some(partner) = raw.strip_prefix("Reconciliation:") {
        return !partner.is_empty()
            && partner
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
    }
    false
}

/// Returns `true` when `raw` matches the §31.7 refusal code pattern (`RC-<3 digits>`).
pub fn is_valid_refusal_code(raw: &str) -> bool {
    let Some(digits) = raw.strip_prefix("RC-") else {
        return false;
    };
    digits.len() == 3 && digits.bytes().all(|b| b.is_ascii_digit())
}

/// Returns `true` when `path` refers to BD-0049's fixture stub directory under
/// `frr-harness/fixtures/e2e/` (V12).
pub fn is_harness_stub_path(path: &str) -> bool {
    let normalized = path.replace('\\', "/");
    normalized.contains(HARNESS_STUB_PATH_MARKER)
        || normalized.ends_with("frr-harness/fixtures/e2e")
}

/// Validate `<run_dir>/plan.json` and `<run_dir>/log.jsonl` against rules V1–V12.
pub fn validate_run_dir(run_dir: &Path) -> ValidationReport {
    let plan_path = run_dir.join("plan.json");
    let plan_json = match fs::read_to_string(&plan_path) {
        Ok(text) => text,
        Err(err) => {
            return invalid_report(
                *Violation::boxed(
                    "V1",
                    ViolationKind::InvalidPlan,
                    format!("cannot read `{}`: {err}", plan_path.display()),
                ),
                None,
                false,
                None,
            );
        }
    };

    let log_path = run_dir.join("log.jsonl");
    let log_jsonl = match fs::read_to_string(&log_path) {
        Ok(text) => text,
        Err(err) => {
            let plan_meta = serde_json::from_str::<Plan>(&plan_json).ok();
            return invalid_report(
                *Violation::boxed(
                    "V1",
                    ViolationKind::Schema,
                    format!("cannot read `{}`: {err}", log_path.display()),
                ),
                plan_meta.as_ref().map(|p| p.bead.clone()),
                plan_meta.as_ref().is_some_and(|p| p.self_test),
                plan_meta.and_then(|p| p.plant),
            );
        }
    };

    validate_log_str(&plan_json, &log_jsonl)
}

/// Validate raw `plan.json` and `log.jsonl` strings against rules V1–V12.
pub fn validate_log_str(plan_json: &str, log_jsonl: &str) -> ValidationReport {
    let plan: Plan = match serde_json::from_str(plan_json) {
        Ok(plan) => plan,
        Err(err) => {
            return invalid_report(
                *Violation::boxed(
                    "V1",
                    ViolationKind::InvalidPlan,
                    format!("malformed plan.json: {err}"),
                ),
                None,
                false,
                None,
            );
        }
    };

    if let Err(v) = validate_plan(&plan) {
        return invalid_for_plan(&plan, *v);
    }

    let planned_by_id: BTreeMap<&str, &PlannedStep> = plan
        .steps
        .iter()
        .map(|step| (step.step.as_str(), step))
        .collect();

    let mut records = Vec::new();
    let mut seen_steps: BTreeMap<String, usize> = BTreeMap::new();
    let mut summary_indices: Vec<usize> = Vec::new();
    let mut last_step_record_id: Option<StepId> = None;
    let mut last_interruption: Option<InterruptionRecord> = None;

    for (idx, raw_line) in log_jsonl.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let value: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(err) => {
                return invalid_for_plan(
                    &plan,
                    *Violation::boxed(
                        "V1",
                        ViolationKind::Schema,
                        format!("line is not valid JSON: {err}"),
                    )
                    .line(line_no),
                );
            }
        };

        let Some(obj) = value.as_object() else {
            return invalid_for_plan(
                &plan,
                *Violation::boxed("V1", ViolationKind::Schema, "record must be a JSON object")
                    .line(line_no),
            );
        };

        if let Err(v) = check_secrets_v11(&value, &plan.secret_values, line_no) {
            return invalid_for_plan(&plan, *v);
        }

        let tag = match obj.get("tag") {
            None => {
                return invalid_for_plan(
                    &plan,
                    *Violation::boxed(
                        "V1",
                        ViolationKind::MissingField,
                        "record is missing required field `tag`",
                    )
                    .line(line_no)
                    .field("tag"),
                );
            }
            Some(Value::String(t)) => t.clone(),
            Some(_) => {
                return invalid_for_plan(
                    &plan,
                    *Violation::boxed(
                        "V1",
                        ViolationKind::InvalidFieldValue,
                        "field `tag` must be a string",
                    )
                    .line(line_no)
                    .field("tag"),
                );
            }
        };

        if let Err(v) = validate_raw_record(obj, &tag, line_no, &plan, &planned_by_id) {
            return invalid_for_plan(&plan, *v);
        }

        let record: LogRecord = match serde_json::from_value(value) {
            Ok(rec) => rec,
            Err(err) => {
                return invalid_for_plan(
                    &plan,
                    *Violation::boxed(
                        "V1",
                        ViolationKind::Schema,
                        format!("record failed typed deserialization: {err}"),
                    )
                    .line(line_no)
                    .tag(&tag),
                );
            }
        };

        if let Err(v) = validate_typed_record(
            &record,
            line_no,
            &planned_by_id,
            &mut seen_steps,
            records.len(),
        ) {
            return invalid_for_plan(&plan, *v);
        }

        match &record {
            LogRecord::CabStep(c) => last_step_record_id = Some(c.step.clone()),
            LogRecord::ArtifactStep(a) => last_step_record_id = Some(a.step.clone()),
            LogRecord::RunnerFault(f) => last_step_record_id = Some(f.step.clone()),
            LogRecord::Summary(_) => summary_indices.push(records.len()),
            LogRecord::Interruption(intr) => last_interruption = Some(intr.clone()),
        }
        records.push(record);
    }

    // V3: multiple summaries rejected immediately.
    if summary_indices.len() > 1 {
        return invalid_for_plan(
            &plan,
            *Violation::boxed(
                "V3",
                ViolationKind::SummaryCount,
                format!(
                    "expected exactly 1 summary record, found {}",
                    summary_indices.len()
                ),
            )
            .tag("summary"),
        );
    }

    // V9: missing terminal summary is Incomplete, never an inferred pass.
    if summary_indices.is_empty() {
        let last_step = last_step_record_id
            .or_else(|| last_interruption.as_ref().and_then(|i| i.last_step.clone()))
            .or_else(|| last_interruption.as_ref().and_then(|i| i.step.clone()));
        #[cfg(feature = "mut-val-summary-optional")]
        {
            MUT_VAL_SUMMARY_OPTIONAL_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "MUTANT_ACTIVATED: mut-val-summary-optional (treating missing terminal summary after last_step={last_step:?} as pass under V9)"
            );
            return build_report(
                ValidationVerdict::Valid {
                    met: true,
                    unmet_required: Vec::new(),
                },
                records,
                &plan,
            );
        }
        #[cfg(not(feature = "mut-val-summary-optional"))]
        {
            return build_report(ValidationVerdict::Incomplete { last_step }, records, &plan);
        }
    }

    // V3: summary must be the final record.
    let summary_idx = summary_indices[0];
    if summary_idx != records.len() - 1 {
        return invalid_for_plan(
            &plan,
            *Violation::boxed(
                "V3",
                ViolationKind::SummaryNotLast,
                format!(
                    "summary record at index {summary_idx} is not the final record (total {})",
                    records.len()
                ),
            )
            .tag("summary"),
        );
    }

    // V2: every planned step must appear exactly once.
    for planned in &plan.steps {
        if !seen_steps.contains_key(&planned.step) {
            return invalid_for_plan(
                &plan,
                *Violation::boxed(
                    "V2",
                    ViolationKind::MissingStep,
                    format!("planned step `{}` is absent from log.jsonl", planned.step),
                )
                .field("step")
                .step(planned.step.clone()),
            );
        }
    }

    // V5: zero-step plans are mechanically ineligible.
    if plan.steps.is_empty() {
        return invalid_for_plan(
            &plan,
            *Violation::boxed(
                "V5",
                ViolationKind::ZeroSteps,
                "zero-step plan is ineligible; a script must declare at least one step",
            )
            .tag("summary")
            .field("denominator"),
        );
    }

    let summary = match &records[summary_idx] {
        LogRecord::Summary(s) => s,
        _ => unreachable!("summary_idx points to a summary record"),
    };

    // V10: validate replay references and projection kinds.
    if let Err(v) = validate_replay_refs_v10(&summary.replay_refs) {
        return invalid_for_plan(&plan, *v);
    }

    // V4: recompute summary counts and cross-check summary fields.
    if let Err(v) = validate_summary_v4(summary, &plan, &records, &seen_steps) {
        return invalid_for_plan(&plan, *v);
    }

    // V7: determine criterion satisfaction across all required planned steps.
    let mut unmet_required = Vec::new();
    for planned in &plan.steps {
        if !planned.required {
            continue;
        }
        let rec_idx = seen_steps[&planned.step];
        let passed = matches!(
            &records[rec_idx],
            LogRecord::CabStep(CabStep {
                verdict: StepVerdict::Pass,
                ..
            }) | LogRecord::ArtifactStep(ArtifactStep {
                verdict: StepVerdict::Pass,
                ..
            })
        );
        if !passed {
            unmet_required.push(planned.step.clone());
        }
    }

    build_report(
        ValidationVerdict::Valid {
            met: unmet_required.is_empty(),
            unmet_required,
        },
        records,
        &plan,
    )
}

fn build_report(
    verdict: ValidationVerdict,
    records: Vec<LogRecord>,
    plan: &Plan,
) -> ValidationReport {
    let exit_code = verdict.exit_code();
    ValidationReport {
        verdict,
        records,
        plan_bead: Some(plan.bead.clone()),
        plan_self_test: plan.self_test,
        plan_plant: plan.plant.clone(),
        exit_code,
    }
}

fn invalid_for_plan(plan: &Plan, first: Violation) -> ValidationReport {
    invalid_report(
        first,
        Some(plan.bead.clone()),
        plan.self_test,
        plan.plant.clone(),
    )
}

fn invalid_report(
    first: Violation,
    plan_bead: Option<String>,
    plan_self_test: bool,
    plan_plant: Option<String>,
) -> ValidationReport {
    let verdict = ValidationVerdict::Invalid { first };
    let exit_code = verdict.exit_code();
    ValidationReport {
        verdict,
        records: Vec::new(),
        plan_bead,
        plan_self_test,
        plan_plant,
        exit_code,
    }
}

fn validate_plan(plan: &Plan) -> CheckResult {
    for (field, value) in [
        ("run_id", plan.run_id.as_str()),
        ("script", plan.script.as_str()),
        ("bead", plan.bead.as_str()),
    ] {
        if value.trim().is_empty() {
            return Err(Violation::boxed(
                "V1",
                ViolationKind::InvalidPlan,
                format!("plan.json `{field}` must be non-empty"),
            )
            .field(field));
        }
    }
    if let Some(budget) = &plan.budget {
        validate_budget(budget, None, None)?;
    }
    for (idx, secret) in plan.secret_values.iter().enumerate() {
        if secret.is_empty() {
            return Err(Violation::boxed(
                "V11",
                ViolationKind::InvalidPlan,
                format!("plan.json secret_values[{idx}] must not be empty"),
            )
            .field("secret_values"));
        }
    }

    // V12: check stub usage and self_test authorization.
    let mut stub_source: Option<(String, Option<StepId>)> = None;
    if let Some(bin) = &plan.frr_binary
        && is_harness_stub_path(bin)
    {
        stub_source = Some((format!("plan.frr_binary (`{bin}`)"), None));
    }
    for planned in &plan.steps {
        if stub_source.is_none()
            && let Some(bin) = &planned.binary
            && is_harness_stub_path(bin)
        {
            stub_source = Some((
                format!("step `{}` binary (`{bin}`)", planned.step),
                Some(planned.step.clone()),
            ));
        }
        if stub_source.is_none()
            && let Some(cmd) = &planned.command
            && let Some(arg) = cmd.iter().find(|a| is_harness_stub_path(a))
        {
            stub_source = Some((
                format!("step `{}` command (`{arg}`)", planned.step),
                Some(planned.step.clone()),
            ));
        }
    }

    let allowed_self_test_bead = SELF_TEST_ALLOWED_BEADS.contains(&plan.bead.as_str());
    if let Some((source, step)) = stub_source
        && (!plan.self_test || !allowed_self_test_bead)
    {
        return Err(Violation::boxed(
            "V12",
            ViolationKind::StubOutsideSelfTest,
            format!(
                "{source} uses a harness fixture stub under `{HARNESS_STUB_PATH_MARKER}`, permitted only for BD-0049 or BD-0050 with `self_test: true` (got bead `{}`, self_test `{}`)",
                plan.bead, plan.self_test
            ),
        )
        .field("frr_binary")
        .opt_step(step));
    }
    if plan.self_test && !allowed_self_test_bead {
        return Err(Violation::boxed(
            "V12",
            ViolationKind::StubOutsideSelfTest,
            format!(
                "`self_test: true` is permitted only for BD-0049 or BD-0050 (got `{}`)",
                plan.bead
            ),
        )
        .field("self_test"));
    }

    let mut seen_plan_steps = BTreeSet::new();
    for planned in &plan.steps {
        if planned.step.trim().is_empty() {
            return Err(Violation::boxed(
                "V1",
                ViolationKind::InvalidPlan,
                "planned step ID must be non-empty",
            )
            .field("steps[].step"));
        }
        if !seen_plan_steps.insert(planned.step.as_str()) {
            return Err(Violation::boxed(
                "V2",
                ViolationKind::RepeatedStep,
                format!(
                    "step `{}` is declared more than once in plan.json",
                    planned.step
                ),
            )
            .field("steps[].step")
            .step(planned.step.clone()));
        }
        if let Some(expected_digest) = &planned.expected_digest
            && let Err(err) = Digest::parse(expected_digest)
        {
            return Err(Violation::boxed(
                "V6",
                ViolationKind::Digest,
                format!("invalid planned expected_digest: {err}"),
            )
            .field("expected_digest")
            .step(planned.step.clone()));
        }
        if let Some(rc) = &planned.expected_refusal
            && !is_valid_refusal_code(rc)
        {
            return Err(Violation::boxed(
                "V1",
                ViolationKind::InvalidFieldValue,
                format!("invalid planned refusal code `{rc}` (expected `RC-NNN`)"),
            )
            .field("expected_refusal")
            .step(planned.step.clone()));
        }
    }

    Ok(())
}

fn validate_budget(budget: &LogBudget, line: Option<usize>, tag: Option<&str>) -> CheckResult {
    let reserved = budget
        .summary_reserve_bytes
        .saturating_add(budget.interruption_reserve_bytes);
    if reserved > budget.byte_budget {
        return Err(Violation::boxed(
            "V1",
            ViolationKind::InvalidFieldValue,
            format!(
                "summary_reserve_bytes ({}) + interruption_reserve_bytes ({}) exceeds byte_budget ({})",
                budget.summary_reserve_bytes, budget.interruption_reserve_bytes, budget.byte_budget
            ),
        )
        .opt_line(line)
        .opt_tag(tag)
        .field("budget"));
    }
    Ok(())
}

fn check_secrets_v11(value: &Value, secrets: &[String], line_no: usize) -> CheckResult {
    if secrets.is_empty() {
        return Ok(());
    }
    let tag = value
        .as_object()
        .and_then(|o| o.get("tag"))
        .and_then(Value::as_str);
    check_secrets_recursive(value, secrets, line_no, tag, "")
}

fn check_secrets_recursive(
    value: &Value,
    secrets: &[String],
    line_no: usize,
    tag: Option<&str>,
    path: &str,
) -> CheckResult {
    match value {
        Value::String(s) => {
            for (idx, secret) in secrets.iter().enumerate() {
                if s.contains(secret.as_str()) {
                    return Err(Violation::boxed(
                        "V11",
                        ViolationKind::SecretLeak,
                        format!(
                            "raw secret argument value (plan.secret_values[{idx}]) leaked into log record"
                        ),
                    )
                    .line(line_no)
                    .opt_tag(tag)
                    .opt_field((!path.is_empty()).then(|| path.to_owned())));
                }
            }
            Ok(())
        }
        Value::Array(items) => {
            for (idx, item) in items.iter().enumerate() {
                check_secrets_recursive(item, secrets, line_no, tag, &format!("{path}[{idx}]"))?;
            }
            Ok(())
        }
        Value::Object(map) => {
            for (k, v) in map {
                for (idx, secret) in secrets.iter().enumerate() {
                    if k.contains(secret.as_str()) {
                        return Err(Violation::boxed(
                            "V11",
                            ViolationKind::SecretLeak,
                            format!(
                                "raw secret argument value (plan.secret_values[{idx}]) leaked into record key"
                            ),
                        )
                        .line(line_no)
                        .opt_tag(tag)
                        .field(k.clone()));
                    }
                }
                let child = if path.is_empty() {
                    k.clone()
                } else {
                    format!("{path}.{k}")
                };
                check_secrets_recursive(v, secrets, line_no, tag, &child)?;
            }
            Ok(())
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => Ok(()),
    }
}

fn step_of(obj: &Map<String, Value>) -> Option<String> {
    obj.get("step").and_then(Value::as_str).map(str::to_owned)
}

fn check_required_keys(
    obj: &Map<String, Value>,
    required: &[&str],
    tag: &str,
    line_no: usize,
) -> CheckResult {
    for &field in required {
        if !obj.contains_key(field) {
            return Err(Violation::boxed(
                "V1",
                ViolationKind::MissingField,
                format!("{tag} record is missing required field `{field}`"),
            )
            .line(line_no)
            .tag(tag)
            .field(field)
            .opt_step(step_of(obj)));
        }
    }
    Ok(())
}

fn check_allowed_keys(
    obj: &Map<String, Value>,
    required: &[&str],
    optional: &[&str],
    tag: &str,
    line_no: usize,
) -> CheckResult {
    for key in obj.keys() {
        let k = key.as_str();
        if !required.contains(&k) && !optional.contains(&k) {
            return Err(Violation::boxed(
                "V1",
                ViolationKind::Schema,
                format!("undeclared field `{key}` on {tag}"),
            )
            .line(line_no)
            .tag(tag)
            .field(key.clone()));
        }
    }
    Ok(())
}

fn check_alloc_raw(val: &Value, tag: &str, line_no: usize, allow_null: bool) -> CheckResult {
    if val.is_null() {
        if allow_null {
            return Ok(());
        }
        return Err(Violation::boxed(
            "V1",
            ViolationKind::InvalidFieldValue,
            format!("{tag} field `alloc` must be an object, not null"),
        )
        .line(line_no)
        .tag(tag)
        .field("alloc"));
    }
    let Some(map) = val.as_object() else {
        return Err(Violation::boxed(
            "V1",
            ViolationKind::InvalidFieldValue,
            format!("{tag} field `alloc` must be an object"),
        )
        .line(line_no)
        .tag(tag)
        .field("alloc"));
    };
    for required in ["cores", "load1"] {
        if !map.contains_key(required) {
            return Err(Violation::boxed(
                "V1",
                ViolationKind::MissingField,
                format!("`alloc` object is missing required field `{required}`"),
            )
            .line(line_no)
            .tag(tag)
            .field(format!("alloc.{required}")));
        }
    }
    Ok(())
}

fn validate_raw_record(
    obj: &Map<String, Value>,
    tag: &str,
    line_no: usize,
    plan: &Plan,
    planned_by_id: &BTreeMap<&str, &PlannedStep>,
) -> CheckResult {
    match tag {
        "cab_step" => {
            check_required_keys(obj, &CAB_STEP_REQUIRED_FIELDS, tag, line_no)?;
            check_allowed_keys(
                obj,
                &CAB_STEP_REQUIRED_FIELDS,
                &CAB_STEP_OPTIONAL_FIELDS,
                tag,
                line_no,
            )?;
            check_common_envelope_fields(obj, tag, line_no, plan)?;
            check_alloc_raw(&obj["alloc"], tag, line_no, false)?;
            if !obj["flags"].is_null() {
                let Some(flags_obj) = obj["flags"].as_object() else {
                    return Err(Violation::boxed(
                        "V1",
                        ViolationKind::InvalidFieldValue,
                        "cab_step `flags` must be an object or null",
                    )
                    .line(line_no)
                    .tag(tag)
                    .field("flags"));
                };
                for &flag_field in &ENVELOPE_FLAG_FIELDS {
                    if !flags_obj.contains_key(flag_field) {
                        return Err(Violation::boxed(
                            "V1",
                            ViolationKind::MissingField,
                            format!(
                                "cab_step `flags` is missing required PO-CAB-1 field `{flag_field}`"
                            ),
                        )
                        .line(line_no)
                        .tag(tag)
                        .field(format!("flags.{flag_field}")));
                    }
                }
            }
            match &obj["claim_type"] {
                Value::Null => {}
                Value::String(s) if is_valid_claim_type(s) => {}
                other => {
                    return Err(Violation::boxed(
                        "V1",
                        ViolationKind::InvalidFieldValue,
                        format!(
                            "unknown or invalid `claim_type` {other}; expected KnownAnswer, Parity, ValidatedScoped:Holdout, ValidatedScoped:Prospective, Reconciliation:<PartnerId>, Performance, or null"
                        ),
                    )
                    .line(line_no)
                    .tag(tag)
                    .field("claim_type")
                    .opt_step(step_of(obj)));
                }
            }
            check_verdict_raw(&obj["verdict"], tag, line_no)
        }
        "artifact_step" => {
            check_required_keys(obj, &ARTIFACT_STEP_REQUIRED_FIELDS, tag, line_no)?;
            check_common_envelope_fields(obj, tag, line_no, plan)?;
            let declared_extras: BTreeSet<&str> = obj
                .get("step")
                .and_then(Value::as_str)
                .and_then(|id| planned_by_id.get(id))
                .map(|p| p.record.iter().map(String::as_str).collect())
                .unwrap_or_default();
            for (key, val) in obj {
                let k = key.as_str();
                if CAB_ONLY_FIELDS.contains(&k) {
                    if !val.is_null() {
                        return Err(Violation::boxed(
                            "V1",
                            ViolationKind::InvalidFieldValue,
                            format!("Cab-only field `{key}` must be null on artifact_step"),
                        )
                        .line(line_no)
                        .tag(tag)
                        .field(key.clone())
                        .opt_step(step_of(obj)));
                    }
                } else if !ARTIFACT_STEP_REQUIRED_FIELDS.contains(&k)
                    && !ARTIFACT_STEP_OPTIONAL_FIELDS.contains(&k)
                    && !declared_extras.contains(k)
                {
                    return Err(Violation::boxed(
                        "V1",
                        ViolationKind::Schema,
                        format!("undeclared field `{key}` on artifact_step"),
                    )
                    .line(line_no)
                    .tag(tag)
                    .field(key.clone())
                    .opt_step(step_of(obj)));
                }
            }
            if let Some(alloc_val) = obj.get("alloc") {
                check_alloc_raw(alloc_val, tag, line_no, true)?;
            }
            check_verdict_raw(&obj["verdict"], tag, line_no)
        }
        "runner_fault" => {
            check_required_keys(obj, &RUNNER_FAULT_REQUIRED_FIELDS, tag, line_no)?;
            check_allowed_keys(obj, &RUNNER_FAULT_REQUIRED_FIELDS, &[], tag, line_no)?;
            check_common_envelope_fields(obj, tag, line_no, plan)?;
            match obj.get("phase").and_then(Value::as_str) {
                Some("setup" | "launch" | "output") => Ok(()),
                _ => Err(Violation::boxed(
                    "V1",
                    ViolationKind::InvalidFieldValue,
                    format!(
                        "runner_fault `phase` {} must be one of `setup`, `launch`, or `output`",
                        obj["phase"]
                    ),
                )
                .line(line_no)
                .tag(tag)
                .field("phase")
                .opt_step(step_of(obj))),
            }
        }
        "summary" => {
            check_required_keys(obj, &SUMMARY_REQUIRED_FIELDS, tag, line_no)?;
            check_allowed_keys(
                obj,
                &SUMMARY_REQUIRED_FIELDS,
                &SUMMARY_OPTIONAL_FIELDS,
                tag,
                line_no,
            )?;
            check_common_envelope_fields(obj, tag, line_no, plan)?;
            let Some(refs) = obj["replay_refs"].as_array() else {
                return Err(Violation::boxed(
                    "V1",
                    ViolationKind::InvalidFieldValue,
                    "summary `replay_refs` must be an array",
                )
                .line(line_no)
                .tag(tag)
                .field("replay_refs"));
            };
            for (idx, item) in refs.iter().enumerate() {
                let Some(ref_obj) = item.as_object() else {
                    return Err(Violation::boxed(
                        "V1",
                        ViolationKind::InvalidFieldValue,
                        "replay_refs entry must be an object",
                    )
                    .line(line_no)
                    .tag(tag)
                    .field(format!("replay_refs[{idx}]")));
                };
                for req in ["receipt_id", "projection_kind", "digest"] {
                    if !ref_obj.contains_key(req) {
                        return Err(Violation::boxed(
                            "V1",
                            ViolationKind::MissingField,
                            format!("replay_refs[{idx}] is missing required field `{req}`"),
                        )
                        .line(line_no)
                        .tag(tag)
                        .field(format!("replay_refs[{idx}].{req}")));
                    }
                }
                match ref_obj["projection_kind"].as_str() {
                    Some("full_trace" | "sampled_projection") => {}
                    _ => {
                        return Err(Violation::boxed(
                            "V10",
                            ViolationKind::InvalidFieldValue,
                            format!(
                                "invalid projection_kind {}; expected `full_trace` or `sampled_projection`",
                                ref_obj["projection_kind"]
                            ),
                        )
                        .line(line_no)
                        .tag(tag)
                        .field(format!("replay_refs[{idx}].projection_kind")));
                    }
                }
            }
            Ok(())
        }
        "interruption" => {
            check_required_keys(obj, &INTERRUPTION_REQUIRED_FIELDS, tag, line_no)?;
            check_allowed_keys(
                obj,
                &INTERRUPTION_REQUIRED_FIELDS,
                &INTERRUPTION_OPTIONAL_FIELDS,
                tag,
                line_no,
            )?;
            check_common_envelope_fields(obj, tag, line_no, plan)
        }
        other => Err(Violation::boxed(
            "V1",
            ViolationKind::InvalidFieldValue,
            format!("unexpected record tag `{other}`"),
        )
        .line(line_no)
        .tag(other)
        .field("tag")),
    }
}

fn check_common_envelope_fields(
    obj: &Map<String, Value>,
    tag: &str,
    line_no: usize,
    plan: &Plan,
) -> CheckResult {
    let ts_ok = obj
        .get("ts_utc")
        .and_then(Value::as_str)
        .is_some_and(|s| !s.trim().is_empty());
    if !ts_ok {
        return Err(Violation::boxed(
            "V1",
            ViolationKind::InvalidFieldValue,
            format!("{tag} field `ts_utc` must be a non-empty string"),
        )
        .line(line_no)
        .tag(tag)
        .field("ts_utc"));
    }
    let run_id = obj.get("run_id").and_then(Value::as_str);
    if run_id != Some(plan.run_id.as_str()) {
        return Err(Violation::boxed(
            "V1",
            ViolationKind::InvalidFieldValue,
            format!(
                "{tag} `run_id` ({run_id:?}) differs from plan.json `{}`",
                plan.run_id
            ),
        )
        .line(line_no)
        .tag(tag)
        .field("run_id"));
    }
    let script = obj.get("script").and_then(Value::as_str);
    if script != Some(plan.script.as_str()) {
        return Err(Violation::boxed(
            "V1",
            ViolationKind::InvalidFieldValue,
            format!(
                "{tag} `script` ({script:?}) differs from plan.json `{}`",
                plan.script
            ),
        )
        .line(line_no)
        .tag(tag)
        .field("script"));
    }
    Ok(())
}

fn check_verdict_raw(val: &Value, tag: &str, line_no: usize) -> CheckResult {
    match val.as_str() {
        Some("pass" | "fail" | "skip" | "unexecuted") => Ok(()),
        _ => Err(Violation::boxed(
            "V1",
            ViolationKind::InvalidFieldValue,
            format!("{tag} `verdict` {val} must be one of `pass`, `fail`, `skip`, or `unexecuted`"),
        )
        .line(line_no)
        .tag(tag)
        .field("verdict")),
    }
}

fn check_alloc_values(alloc: &AllocInfo, tag: &str, line_no: usize) -> CheckResult {
    if alloc.cores == Some(0) {
        return Err(Violation::boxed(
            "V1",
            ViolationKind::InvalidFieldValue,
            "`alloc.cores` must be >= 1 when present",
        )
        .line(line_no)
        .tag(tag)
        .field("alloc.cores"));
    }
    if alloc.scheduled_cores == Some(0) {
        return Err(Violation::boxed(
            "V1",
            ViolationKind::InvalidFieldValue,
            "`alloc.scheduled_cores` must be >= 1 when present",
        )
        .line(line_no)
        .tag(tag)
        .field("alloc.scheduled_cores"));
    }
    if let Some(load1) = alloc.load1
        && (!load1.is_finite() || load1 < 0.0)
    {
        return Err(Violation::boxed(
            "V1",
            ViolationKind::InvalidFieldValue,
            format!("`alloc.load1` must be finite and >= 0 (got {load1})"),
        )
        .line(line_no)
        .tag(tag)
        .field("alloc.load1"));
    }
    Ok(())
}

fn register_step_v2<'a>(
    step: &str,
    tag: &str,
    line_no: usize,
    planned_by_id: &'a BTreeMap<&'a str, &'a PlannedStep>,
    seen_steps: &mut BTreeMap<String, usize>,
    record_idx: usize,
) -> CheckResult<&'a PlannedStep> {
    let Some(&planned) = planned_by_id.get(step) else {
        return Err(Violation::boxed(
            "V2",
            ViolationKind::UnexpectedStep,
            format!("step `{step}` is not declared in plan.json"),
        )
        .line(line_no)
        .tag(tag)
        .field("step")
        .step(step));
    };
    if seen_steps.insert(step.to_owned(), record_idx).is_some() {
        return Err(Violation::boxed(
            "V2",
            ViolationKind::RepeatedStep,
            format!("step `{step}` appears more than once in log.jsonl"),
        )
        .line(line_no)
        .tag(tag)
        .field("step")
        .step(step));
    }
    Ok(planned)
}

fn validate_typed_record(
    record: &LogRecord,
    line_no: usize,
    planned_by_id: &BTreeMap<&str, &PlannedStep>,
    seen_steps: &mut BTreeMap<String, usize>,
    record_idx: usize,
) -> CheckResult {
    match record {
        LogRecord::CabStep(c) => {
            if c.verb.trim().is_empty() {
                return Err(Violation::boxed(
                    "V1",
                    ViolationKind::InvalidFieldValue,
                    "cab_step `verb` must be non-empty",
                )
                .line(line_no)
                .tag("cab_step")
                .field("verb")
                .step(&c.step));
            }
            if c.reality.trim().is_empty() {
                return Err(Violation::boxed(
                    "V1",
                    ViolationKind::InvalidFieldValue,
                    "cab_step `reality` must be non-empty",
                )
                .line(line_no)
                .tag("cab_step")
                .field("reality")
                .step(&c.step));
            }
            check_alloc_values(&c.alloc, "cab_step", line_no)?;

            let planned = register_step_v2(
                &c.step,
                "cab_step",
                line_no,
                planned_by_id,
                seen_steps,
                record_idx,
            )?;
            if planned.kind == Some(PlannedStepKind::ArtifactStep) {
                return Err(Violation::boxed(
                    "V1",
                    ViolationKind::Schema,
                    format!(
                        "step `{}` is planned as artifact_step, got cab_step",
                        c.step
                    ),
                )
                .line(line_no)
                .tag("cab_step")
                .field("tag")
                .step(&c.step));
            }

            // V6: digest checks on cab_step.
            check_digest_field(&c.argv_digest, "argv_digest", "cab_step", line_no, &c.step)?;
            for (field, val) in [
                ("world_digest", &c.world_digest),
                ("artifact_digest", &c.artifact_digest),
                ("input_digest", &c.input_digest),
                ("output_digest", &c.output_digest),
            ] {
                if let Some(d) = val {
                    check_digest_field(d, field, "cab_step", line_no, &c.step)?;
                }
            }

            if let Some(rc) = &c.refusal_code
                && !is_valid_refusal_code(rc)
            {
                return Err(Violation::boxed(
                    "V1",
                    ViolationKind::InvalidFieldValue,
                    format!("invalid `refusal_code` `{rc}` (expected `RC-NNN`)"),
                )
                .line(line_no)
                .tag("cab_step")
                .field("refusal_code")
                .step(&c.step));
            }

            // V7: skip requires a non-empty reason.
            if c.verdict == StepVerdict::Skip
                && c.reason.as_deref().is_none_or(|r| r.trim().is_empty())
            {
                return Err(Violation::boxed(
                    "V7",
                    ViolationKind::SkipWithoutReason,
                    format!(
                        "skipped cab_step `{}` must carry a non-empty `reason`",
                        c.step
                    ),
                )
                .line(line_no)
                .tag("cab_step")
                .field("reason")
                .step(&c.step));
            }

            // Executed cab steps (pass/fail) require non-null input/output digests, exit_code, flags.
            if matches!(c.verdict, StepVerdict::Pass | StepVerdict::Fail) {
                if c.input_digest.is_none() {
                    return Err(Violation::boxed(
                        "V6",
                        ViolationKind::Digest,
                        "executed cab_step requires a non-null `input_digest`",
                    )
                    .line(line_no)
                    .tag("cab_step")
                    .field("input_digest")
                    .step(&c.step));
                }
                if c.output_digest.is_none() {
                    return Err(Violation::boxed(
                        "V6",
                        ViolationKind::Digest,
                        "executed cab_step requires a non-null `output_digest`",
                    )
                    .line(line_no)
                    .tag("cab_step")
                    .field("output_digest")
                    .step(&c.step));
                }
                if c.exit_code.is_none() {
                    return Err(Violation::boxed(
                        "V1",
                        ViolationKind::InvalidFieldValue,
                        "executed cab_step requires a non-null `exit_code`",
                    )
                    .line(line_no)
                    .tag("cab_step")
                    .field("exit_code")
                    .step(&c.step));
                }
                if c.flags.is_none() {
                    return Err(Violation::boxed(
                        "V1",
                        ViolationKind::InvalidFieldValue,
                        "executed cab_step requires non-null PO-CAB-1 `flags`",
                    )
                    .line(line_no)
                    .tag("cab_step")
                    .field("flags")
                    .step(&c.step));
                }
                if planned.stateful {
                    for (field, missing) in [
                        (
                            "anchor_before",
                            c.anchor_before
                                .as_deref()
                                .is_none_or(|s| s.trim().is_empty()),
                        ),
                        (
                            "anchor_after",
                            c.anchor_after
                                .as_deref()
                                .is_none_or(|s| s.trim().is_empty()),
                        ),
                        ("receipt_refs", c.receipt_refs.is_none()),
                    ] {
                        if missing {
                            return Err(Violation::boxed(
                                "V1",
                                ViolationKind::MissingField,
                                format!("stateful cab_step `{}` requires `{field}`", c.step),
                            )
                            .line(line_no)
                            .tag("cab_step")
                            .field(field)
                            .step(&c.step));
                        }
                    }
                }
            }

            // V8: Cab process exit is never 1 (PO-CAB-4).
            if c.exit_code == Some(1) {
                #[cfg(feature = "mut-val-accept-exit1")]
                {
                    MUT_VAL_ACCEPT_EXIT1_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-val-accept-exit1 (accepting cab_step exit_code=1 at line {}, step {})",
                        line_no, c.step
                    );
                }
                #[cfg(not(feature = "mut-val-accept-exit1"))]
                {
                    return Err(Violation::boxed(
                        "V8",
                        ViolationKind::CabExitCodeOne,
                        format!(
                            "cab_step `{}` recorded exit_code=1, forbidden by PO-CAB-4",
                            c.step
                        ),
                    )
                    .line(line_no)
                    .tag("cab_step")
                    .field("exit_code")
                    .step(&c.step));
                }
            }
            Ok(())
        }
        LogRecord::ArtifactStep(a) => {
            if a.object.trim().is_empty() {
                return Err(Violation::boxed(
                    "V1",
                    ViolationKind::InvalidFieldValue,
                    "artifact_step `object` must be non-empty",
                )
                .line(line_no)
                .tag("artifact_step")
                .field("object")
                .step(&a.step));
            }
            if let Some(alloc) = &a.alloc {
                check_alloc_values(alloc, "artifact_step", line_no)?;
            }

            let planned = register_step_v2(
                &a.step,
                "artifact_step",
                line_no,
                planned_by_id,
                seen_steps,
                record_idx,
            )?;
            if planned.kind == Some(PlannedStepKind::CabStep) {
                return Err(Violation::boxed(
                    "V1",
                    ViolationKind::Schema,
                    format!(
                        "step `{}` is planned as cab_step, got artifact_step",
                        a.step
                    ),
                )
                .line(line_no)
                .tag("artifact_step")
                .field("tag")
                .step(&a.step));
            }

            // V7: skip requires a non-empty reason.
            if a.verdict == StepVerdict::Skip
                && a.reason.as_deref().is_none_or(|r| r.trim().is_empty())
            {
                return Err(Violation::boxed(
                    "V7",
                    ViolationKind::SkipWithoutReason,
                    format!(
                        "skipped artifact_step `{}` must carry a non-empty `reason`",
                        a.step
                    ),
                )
                .line(line_no)
                .tag("artifact_step")
                .field("reason")
                .step(&a.step));
            }

            // V6: digest format, expected_digest equality, and same-algorithm lock.
            if matches!(a.verdict, StepVerdict::Pass | StepVerdict::Fail) && a.digest.is_none() {
                return Err(Violation::boxed(
                    "V6",
                    ViolationKind::Digest,
                    format!(
                        "judged artifact_step `{}` requires a non-null `digest`",
                        a.step
                    ),
                )
                .line(line_no)
                .tag("artifact_step")
                .field("digest")
                .step(&a.step));
            }
            if let Some(raw_digest) = &a.digest {
                let actual =
                    check_digest_field(raw_digest, "digest", "artifact_step", line_no, &a.step)?;
                if let Some(planned_raw) = &planned.expected_digest {
                    let expected = Digest::parse(planned_raw)
                        .expect("planned expected_digest already validated");
                    if actual.algorithm() != expected.algorithm() {
                        return Err(Violation::boxed(
                            "V6",
                            ViolationKind::Digest,
                            format!(
                                "digest algorithm mismatch on step `{}`: record used `{}`, plan declared `{}` (never mix algorithms)",
                                a.step,
                                actual.algorithm(),
                                expected.algorithm()
                            ),
                        )
                        .line(line_no)
                        .tag("artifact_step")
                        .field("digest")
                        .step(&a.step));
                    }
                    if actual != expected {
                        return Err(Violation::boxed(
                            "V6",
                            ViolationKind::Digest,
                            format!(
                                "artifact digest `{actual}` on step `{}` differs from planned expected_digest `{expected}`",
                                a.step
                            ),
                        )
                        .line(line_no)
                        .tag("artifact_step")
                        .field("digest")
                        .step(&a.step));
                    }
                }
            }
            Ok(())
        }
        LogRecord::RunnerFault(f) => {
            if f.cause.trim().is_empty() {
                return Err(Violation::boxed(
                    "V1",
                    ViolationKind::InvalidFieldValue,
                    "runner_fault `cause` must be non-empty",
                )
                .line(line_no)
                .tag("runner_fault")
                .field("cause")
                .step(&f.step));
            }
            let _ = register_step_v2(
                &f.step,
                "runner_fault",
                line_no,
                planned_by_id,
                seen_steps,
                record_idx,
            )?;
            Ok(())
        }
        LogRecord::Summary(s) => {
            if s.bead.trim().is_empty() {
                return Err(Violation::boxed(
                    "V1",
                    ViolationKind::InvalidFieldValue,
                    "summary `bead` must be non-empty",
                )
                .line(line_no)
                .tag("summary")
                .field("bead"));
            }
            if let Some(budget) = &s.budget {
                validate_budget(budget, Some(line_no), Some("summary"))?;
            }
            Ok(())
        }
        LogRecord::Interruption(intr) => {
            if intr.cause.trim().is_empty() {
                return Err(Violation::boxed(
                    "V1",
                    ViolationKind::InvalidFieldValue,
                    "interruption `cause` must be non-empty",
                )
                .line(line_no)
                .tag("interruption")
                .field("cause")
                .opt_step(intr.step.clone()));
            }
            if let Some(budget) = &intr.budget {
                validate_budget(budget, Some(line_no), Some("interruption"))?;
            }
            Ok(())
        }
    }
}

fn check_digest_field(
    raw: &str,
    field: &str,
    tag: &str,
    line_no: usize,
    step: &str,
) -> CheckResult<Digest> {
    Digest::parse(raw).map_err(|err| {
        Violation::boxed(
            "V6",
            ViolationKind::Digest,
            format!("malformed digest in `{field}`: {err}"),
        )
        .line(line_no)
        .tag(tag)
        .field(field)
        .step(step)
    })
}

fn validate_replay_refs_v10(replay_refs: &[ReplayRef]) -> CheckResult {
    let mut by_receipt: BTreeMap<&str, ProjectionKind> = BTreeMap::new();
    let mut by_digest: BTreeMap<&str, ProjectionKind> = BTreeMap::new();

    for (idx, r) in replay_refs.iter().enumerate() {
        let field = format!("replay_refs[{idx}]");
        if r.receipt_id.trim().is_empty() {
            return Err(Violation::boxed(
                "V1",
                ViolationKind::InvalidFieldValue,
                "replay reference `receipt_id` must be non-empty",
            )
            .tag("summary")
            .field(format!("{field}.receipt_id")));
        }

        let actual = Digest::parse(&r.digest).map_err(|err| {
            Violation::boxed(
                "V6",
                ViolationKind::Digest,
                format!("malformed replay digest: {err}"),
            )
            .tag("summary")
            .field(format!("{field}.digest"))
        })?;

        if let Some(cmp_kind) = r.compared_against_kind
            && cmp_kind != r.projection_kind
        {
            return Err(Violation::boxed(
                "V10",
                ViolationKind::ProjectionMismatch,
                format!(
                    "replay reference `{}` compares {:?} against {:?}; sampled-projection and full-trace digests are distinct artifacts",
                    r.receipt_id, r.projection_kind, cmp_kind
                ),
            )
            .tag("summary")
            .field(format!("{field}.projection_kind")));
        }

        if let Some(cmp_digest_raw) = &r.compared_against_digest {
            let cmp_digest = Digest::parse(cmp_digest_raw).map_err(|err| {
                Violation::boxed(
                    "V6",
                    ViolationKind::Digest,
                    format!("malformed compared_against_digest: {err}"),
                )
                .tag("summary")
                .field(format!("{field}.compared_against_digest"))
            })?;
            if cmp_digest.algorithm() != actual.algorithm() {
                return Err(Violation::boxed(
                    "V6",
                    ViolationKind::Digest,
                    format!(
                        "replay reference `{}` mixes digest algorithms `{}` and `{}`",
                        r.receipt_id,
                        actual.algorithm(),
                        cmp_digest.algorithm()
                    ),
                )
                .tag("summary")
                .field(format!("{field}.compared_against_digest")));
            }
            if let Some(&prev_kind) = by_digest.get(cmp_digest.as_str())
                && prev_kind != r.projection_kind
            {
                return Err(Violation::boxed(
                    "V10",
                    ViolationKind::ProjectionMismatch,
                    format!(
                        "replay reference `{}` compares {:?} digest against a digest recorded as {:?}",
                        r.receipt_id, r.projection_kind, prev_kind
                    ),
                )
                .tag("summary")
                .field(format!("{field}.compared_against_digest")));
            }
        }

        if let Some(&prev_kind) = by_receipt.get(r.receipt_id.as_str())
            && prev_kind != r.projection_kind
        {
            return Err(Violation::boxed(
                "V10",
                ViolationKind::ProjectionMismatch,
                format!(
                    "replay receipt `{}` mixes {:?} and {:?}",
                    r.receipt_id, prev_kind, r.projection_kind
                ),
            )
            .tag("summary")
            .field(format!("{field}.projection_kind")));
        }
        by_receipt.insert(r.receipt_id.as_str(), r.projection_kind);

        if let Some(&prev_kind) = by_digest.get(actual.as_str())
            && prev_kind != r.projection_kind
        {
            return Err(Violation::boxed(
                "V10",
                ViolationKind::ProjectionMismatch,
                format!(
                    "digest `{actual}` appears under both {:?} and {:?}",
                    prev_kind, r.projection_kind
                ),
            )
            .tag("summary")
            .field(format!("{field}.digest")));
        }
        by_digest.insert(r.digest.as_str(), r.projection_kind);
    }

    Ok(())
}

#[derive(Debug, Default)]
struct RecomputedCounts {
    denominator: u64,
    passed: u64,
    failed: u64,
    skipped: u64,
    unexecuted: u64,
    faults: u64,
    first_failing: Option<StepId>,
}

fn recompute_counts(
    plan: &Plan,
    records: &[LogRecord],
    seen_steps: &BTreeMap<String, usize>,
) -> RecomputedCounts {
    let mut out = RecomputedCounts {
        denominator: plan.steps.len() as u64,
        ..RecomputedCounts::default()
    };
    for planned in &plan.steps {
        let rec = &records[seen_steps[&planned.step]];
        match rec {
            LogRecord::CabStep(CabStep { verdict, .. })
            | LogRecord::ArtifactStep(ArtifactStep { verdict, .. }) => match verdict {
                StepVerdict::Pass => out.passed += 1,
                StepVerdict::Fail => {
                    out.failed += 1;
                    if out.first_failing.is_none() {
                        out.first_failing = Some(planned.step.clone());
                    }
                }
                StepVerdict::Skip => out.skipped += 1,
                StepVerdict::Unexecuted => out.unexecuted += 1,
            },
            LogRecord::RunnerFault(_) => {
                out.faults += 1;
                out.failed += 1;
                if out.first_failing.is_none() {
                    out.first_failing = Some(planned.step.clone());
                }
            }
            LogRecord::Summary(_) | LogRecord::Interruption(_) => {}
        }
    }
    out
}

fn validate_summary_v4(
    summary: &SummaryRecord,
    plan: &Plan,
    records: &[LogRecord],
    seen_steps: &BTreeMap<String, usize>,
) -> CheckResult {
    let want = recompute_counts(plan, records, seen_steps);

    if summary.bead != plan.bead {
        return Err(Violation::boxed(
            "V4",
            ViolationKind::Totals,
            format!(
                "summary bead `{}` differs from plan.json `{}`",
                summary.bead, plan.bead
            ),
        )
        .tag("summary")
        .field("bead"));
    }
    if summary.plant != plan.plant {
        return Err(Violation::boxed(
            "V4",
            ViolationKind::Totals,
            format!(
                "summary plant `{:?}` differs from plan.json `{:?}`",
                summary.plant, plan.plant
            ),
        )
        .tag("summary")
        .field("plant"));
    }
    if summary.reruns != plan.reruns {
        return Err(Violation::boxed(
            "V4",
            ViolationKind::Totals,
            format!(
                "summary reruns `{:?}` differs from plan.json `{:?}`",
                summary.reruns, plan.reruns
            ),
        )
        .tag("summary")
        .field("reruns"));
    }
    if summary.first_failing != want.first_failing {
        return Err(Violation::boxed(
            "V4",
            ViolationKind::Totals,
            format!(
                "summary first_failing={:?}, records say {:?}",
                summary.first_failing, want.first_failing
            ),
        )
        .tag("summary")
        .field("first_failing"));
    }

    #[cfg(feature = "mut-val-skip-totals")]
    {
        MUT_VAL_SKIP_TOTALS_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
        eprintln!(
            "MUTANT_ACTIVATED: mut-val-skip-totals (skipping V4 summary totals cross-check: summary={}/{}/{}/{}/{} faults={:?} vs want={}/{}/{}/{}/{} faults={})",
            summary.denominator,
            summary.passed,
            summary.failed,
            summary.skipped,
            summary.unexecuted,
            summary.faults,
            want.denominator,
            want.passed,
            want.failed,
            want.skipped,
            want.unexecuted,
            want.faults,
        );
        Ok(())
    }

    #[cfg(not(feature = "mut-val-skip-totals"))]
    {
        let sum = summary
            .passed
            .saturating_add(summary.failed)
            .saturating_add(summary.skipped)
            .saturating_add(summary.unexecuted);
        if sum != summary.denominator {
            return Err(Violation::boxed(
                "V4",
                ViolationKind::Totals,
                format!(
                    "passed ({}) + failed ({}) + skipped ({}) + unexecuted ({}) = {sum} != denominator ({})",
                    summary.passed,
                    summary.failed,
                    summary.skipped,
                    summary.unexecuted,
                    summary.denominator
                ),
            )
            .tag("summary")
            .field("denominator"));
        }
        for (field, got, expected) in [
            ("denominator", summary.denominator, want.denominator),
            ("passed", summary.passed, want.passed),
            ("failed", summary.failed, want.failed),
            ("skipped", summary.skipped, want.skipped),
            ("unexecuted", summary.unexecuted, want.unexecuted),
        ] {
            if got != expected {
                return Err(Violation::boxed(
                    "V4",
                    ViolationKind::Totals,
                    format!("summary `{field}`={got}, recomputed from records={expected}"),
                )
                .tag("summary")
                .field(field));
            }
        }
        if let Some(got_faults) = summary.faults
            && got_faults != want.faults
        {
            return Err(Violation::boxed(
                "V4",
                ViolationKind::Totals,
                format!(
                    "summary `faults`={got_faults}, recomputed from records={}",
                    want.faults
                ),
            )
            .tag("summary")
            .field("faults"));
        }
        Ok(())
    }
}

/// Execute the `frr-harness` CLI arguments (excluding `argv[0]`), returning
/// `(exit_code, stdout, stderr)`. Never returns exit code `1`.
pub fn run_cli_args(args: &[String]) -> (i32, String, String) {
    match args {
        [] => (EXIT_USAGE, String::new(), CLI_HELP.to_owned()),
        [flag] if matches!(flag.as_str(), "-h" | "--help" | "help") => {
            (EXIT_VALID_MET, CLI_HELP.to_owned(), String::new())
        }
        [cmd, flag] if cmd == "validate-log" && matches!(flag.as_str(), "-h" | "--help") => {
            (EXIT_VALID_MET, CLI_HELP.to_owned(), String::new())
        }
        [cmd, run_dir] if cmd == "validate-log" => {
            let report = validate_run_dir(Path::new(run_dir));
            let mut stdout =
                serde_json::to_string_pretty(&report).expect("ValidationReport serializes to JSON");
            stdout.push('\n');
            let stderr = match &report.verdict {
                ValidationVerdict::Valid { met: true, .. } => {
                    format!(
                        "[frr-harness] validate-log `{run_dir}`: Valid (met=true, records={})\n",
                        report.records.len()
                    )
                }
                ValidationVerdict::Valid {
                    met: false,
                    unmet_required,
                } => {
                    format!(
                        "[frr-harness] validate-log `{run_dir}`: Valid (met=false, unmet_required={unmet_required:?})\n"
                    )
                }
                ValidationVerdict::Invalid { first } => {
                    format!("[frr-harness] validate-log `{run_dir}`: Invalid {first}\n")
                }
                ValidationVerdict::Incomplete { last_step } => {
                    format!(
                        "[frr-harness] validate-log `{run_dir}`: Incomplete (last_step={last_step:?})\n"
                    )
                }
            };
            (report.exit_code, stdout, stderr)
        }
        _ => (
            EXIT_USAGE,
            String::new(),
            format!("[frr-harness] invalid arguments: {args:?}\n\n{CLI_HELP}"),
        ),
    }
}
