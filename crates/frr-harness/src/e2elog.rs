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
use std::sync::atomic::Ordering;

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

crate::define_mutant!(
    "mut-val-skip-totals",
    MUT_VAL_SKIP_TOTALS_ENABLED,
    MUT_VAL_SKIP_TOTALS_ACTIVATIONS,
    mut_val_skip_totals_activations
);
crate::define_mutant!(
    "mut-val-accept-exit1",
    MUT_VAL_ACCEPT_EXIT1_ENABLED,
    MUT_VAL_ACCEPT_EXIT1_ACTIVATIONS,
    mut_val_accept_exit1_activations
);
crate::define_mutant!(
    "mut-val-summary-optional",
    MUT_VAL_SUMMARY_OPTIONAL_ENABLED,
    MUT_VAL_SUMMARY_OPTIONAL_ACTIVATIONS,
    mut_val_summary_optional_activations
);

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
        Self(format!("sha256:{}", crate::criteria::sha256_hex(bytes)))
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
    fn tag(mut self: Box<Self>, tag: &str) -> Box<Self> {
        self.tag = Some(tag.to_owned());
        self
    }
    fn field(mut self: Box<Self>, field: impl Into<String>) -> Box<Self> {
        self.field = Some(field.into());
        self
    }
    fn step(mut self: Box<Self>, step: impl Into<String>) -> Box<Self> {
        self.step = Some(step.into());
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
            let msg = format!("cannot read `{}`: {err}", plan_path.display());
            let v = *Violation::boxed("V1", ViolationKind::InvalidPlan, msg);
            return invalid_report(v, None, false, None);
        }
    };
    let log_path = run_dir.join("log.jsonl");
    let log_jsonl = match fs::read_to_string(&log_path) {
        Ok(text) => text,
        Err(err) => {
            let pm = serde_json::from_str::<Plan>(&plan_json).ok();
            let msg = format!("cannot read `{}`: {err}", log_path.display());
            let v = *Violation::boxed("V1", ViolationKind::Schema, msg);
            return invalid_report(
                v,
                pm.as_ref().map(|p| p.bead.clone()),
                pm.as_ref().is_some_and(|p| p.self_test),
                pm.and_then(|p| p.plant),
            );
        }
    };
    validate_log_str(&plan_json, &log_jsonl)
}

/// Validate raw `plan.json` and `log.jsonl` strings against rules V1–V12.
pub fn validate_log_str(plan_json: &str, log_jsonl: &str) -> ValidationReport {
    use ViolationKind as VK;
    let plan: Plan = match serde_json::from_str(plan_json) {
        Ok(plan) => plan,
        Err(err) => {
            let v = *Violation::boxed("V1", VK::InvalidPlan, format!("malformed plan.json: {err}"));
            return invalid_report(v, None, false, None);
        }
    };
    let fail = |v: Box<Violation>| invalid_for_plan(&plan, *v);
    if let Err(v) = validate_plan(&plan) {
        return fail(v);
    }

    let planned_by_id: BTreeMap<&str, &PlannedStep> =
        plan.steps.iter().map(|s| (s.step.as_str(), s)).collect();
    let (mut records, mut seen_steps, mut summary_indices) =
        (Vec::new(), BTreeMap::new(), Vec::new());
    let (mut last_step_id, mut last_intr): (Option<StepId>, Option<InterruptionRecord>) =
        (None, None);

    for (idx, raw_line) in log_jsonl.lines().enumerate() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let rec = match parse_and_validate_line(
            trimmed,
            idx + 1,
            &plan,
            &planned_by_id,
            &mut seen_steps,
            records.len(),
        ) {
            Ok(r) => r,
            Err(v) => return fail(v),
        };
        match &rec {
            LogRecord::CabStep(c) => last_step_id = Some(c.step.clone()),
            LogRecord::ArtifactStep(a) => last_step_id = Some(a.step.clone()),
            LogRecord::RunnerFault(f) => last_step_id = Some(f.step.clone()),
            LogRecord::Summary(_) => summary_indices.push(records.len()),
            LogRecord::Interruption(intr) => last_intr = Some(intr.clone()),
        }
        records.push(rec);
    }

    if summary_indices.len() > 1 {
        let n = summary_indices.len();
        let m = format!("expected exactly 1 summary record, found {n}");
        return fail(Violation::boxed("V3", VK::SummaryCount, m).tag("summary"));
    }
    if summary_indices.is_empty() {
        let last_step = last_step_id
            .or_else(|| last_intr.as_ref().and_then(|i| i.last_step.clone()))
            .or_else(|| last_intr.as_ref().and_then(|i| i.step.clone()));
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

    let summary_idx = summary_indices[0];
    if summary_idx != records.len() - 1 {
        let tot = records.len();
        let m =
            format!("summary record at index {summary_idx} is not the final record (total {tot})");
        return fail(Violation::boxed("V3", VK::SummaryNotLast, m).tag("summary"));
    }
    for planned in &plan.steps {
        if !seen_steps.contains_key(&planned.step) {
            let s = &planned.step;
            let m = format!("planned step `{s}` is absent from log.jsonl");
            return fail(
                Violation::boxed("V2", VK::MissingStep, m)
                    .field("step")
                    .step(s),
            );
        }
    }
    if plan.steps.is_empty() {
        let m = "zero-step plan is ineligible; a script must declare at least one step";
        return fail(
            Violation::boxed("V5", VK::ZeroSteps, m)
                .tag("summary")
                .field("denominator"),
        );
    }

    let LogRecord::Summary(summary) = &records[summary_idx] else {
        unreachable!("summary_idx points to a summary record");
    };
    if let Err(v) = validate_replay_refs_v10(&summary.replay_refs) {
        return fail(v);
    }
    if let Err(v) = validate_summary_v4(summary, &plan, &records, &seen_steps) {
        return fail(v);
    }

    let unmet_required: Vec<StepId> = plan
        .steps
        .iter()
        .filter(|p| p.required)
        .filter(|p| {
            !matches!(
                &records[seen_steps[&p.step]],
                LogRecord::CabStep(CabStep {
                    verdict: StepVerdict::Pass,
                    ..
                }) | LogRecord::ArtifactStep(ArtifactStep {
                    verdict: StepVerdict::Pass,
                    ..
                })
            )
        })
        .map(|p| p.step.clone())
        .collect();
    let v = ValidationVerdict::Valid {
        met: unmet_required.is_empty(),
        unmet_required,
    };
    build_report(v, records, &plan)
}

fn parse_and_validate_line(
    trimmed: &str,
    line_no: usize,
    plan: &Plan,
    planned_by_id: &BTreeMap<&str, &PlannedStep>,
    seen_steps: &mut BTreeMap<String, usize>,
    record_idx: usize,
) -> CheckResult<LogRecord> {
    use ViolationKind as VK;
    let value: Value = serde_json::from_str(trimmed).map_err(|err| {
        Violation::boxed("V1", VK::Schema, format!("line is not valid JSON: {err}")).line(line_no)
    })?;
    let Some(obj) = value.as_object() else {
        return Err(
            Violation::boxed("V1", VK::Schema, "record must be a JSON object").line(line_no),
        );
    };
    check_secrets_v11(&value, &plan.secret_values, line_no)?;
    let tag = match obj.get("tag") {
        None => {
            return Err(Violation::boxed(
                "V1",
                VK::MissingField,
                "record is missing required field `tag`",
            )
            .line(line_no)
            .field("tag"));
        }
        Some(Value::String(t)) => t.clone(),
        Some(_) => {
            return Err(Violation::boxed(
                "V1",
                VK::InvalidFieldValue,
                "field `tag` must be a string",
            )
            .line(line_no)
            .field("tag"));
        }
    };
    validate_raw_record(obj, &tag, line_no, plan, planned_by_id)?;
    let record: LogRecord = serde_json::from_value(value).map_err(|err| {
        Violation::boxed(
            "V1",
            VK::Schema,
            format!("record failed typed deserialization: {err}"),
        )
        .line(line_no)
        .tag(&tag)
    })?;
    validate_typed_record(&record, line_no, planned_by_id, seen_steps, record_idx)?;
    Ok(record)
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
    use ViolationKind as VK;
    let perr = |rule, kind, field: &str, step: Option<&str>, detail: String| -> CheckResult {
        let mut v = Violation::boxed(rule, kind, detail).field(field);
        v.step = step.map(str::to_owned);
        Err(v)
    };
    for (f, val) in [
        ("run_id", &plan.run_id),
        ("script", &plan.script),
        ("bead", &plan.bead),
    ] {
        if val.trim().is_empty() {
            let m = format!("plan.json `{f}` must be non-empty");
            return perr("V1", VK::InvalidPlan, f, None, m);
        }
    }
    if let Some(budget) = &plan.budget {
        validate_budget(budget, None, None)?;
    }
    for (idx, secret) in plan.secret_values.iter().enumerate() {
        if secret.is_empty() {
            let m = format!("plan.json secret_values[{idx}] must not be empty");
            return perr("V11", VK::InvalidPlan, "secret_values", None, m);
        }
    }

    let mut stub: Option<(String, Option<&str>)> = plan
        .frr_binary
        .as_deref()
        .filter(|b| is_harness_stub_path(b))
        .map(|b| (format!("plan.frr_binary (`{b}`)"), None));
    for p in &plan.steps {
        if stub.is_none()
            && let Some(b) = p.binary.as_deref().filter(|b| is_harness_stub_path(b))
        {
            stub = Some((format!("step `{}` binary (`{b}`)", p.step), Some(&p.step)));
        }
        if stub.is_none()
            && let Some(a) = p.command.iter().flatten().find(|a| is_harness_stub_path(a))
        {
            stub = Some((format!("step `{}` command (`{a}`)", p.step), Some(&p.step)));
        }
    }

    let allowed = SELF_TEST_ALLOWED_BEADS.contains(&plan.bead.as_str());
    if let Some((src, step)) = stub
        && (!plan.self_test || !allowed)
    {
        let (bd, st) = (&plan.bead, plan.self_test);
        let m = format!(
            "{src} uses a harness fixture stub under `{HARNESS_STUB_PATH_MARKER}`, permitted only for BD-0049 or BD-0050 with `self_test: true` (got bead `{bd}`, self_test `{st}`)"
        );
        return perr("V12", VK::StubOutsideSelfTest, "frr_binary", step, m);
    }
    if plan.self_test && !allowed {
        let bd = &plan.bead;
        let m = format!("`self_test: true` is permitted only for BD-0049 or BD-0050 (got `{bd}`)");
        return perr("V12", VK::StubOutsideSelfTest, "self_test", None, m);
    }

    let mut seen = BTreeSet::new();
    for p in &plan.steps {
        let sid = p.step.as_str();
        if sid.trim().is_empty() {
            let m = "planned step ID must be non-empty".into();
            return perr("V1", VK::InvalidPlan, "steps[].step", None, m);
        }
        if !seen.insert(sid) {
            let m = format!("step `{sid}` is declared more than once in plan.json");
            return perr("V2", VK::RepeatedStep, "steps[].step", Some(sid), m);
        }
        if let Some(d) = &p.expected_digest
            && let Err(e) = Digest::parse(d)
        {
            let m = format!("invalid planned expected_digest: {e}");
            return perr("V6", VK::Digest, "expected_digest", Some(sid), m);
        }
        if let Some(rc) = &p.expected_refusal
            && !is_valid_refusal_code(rc)
        {
            let m = format!("invalid planned refusal code `{rc}` (expected `RC-NNN`)");
            return perr(
                "V1",
                VK::InvalidFieldValue,
                "expected_refusal",
                Some(sid),
                m,
            );
        }
    }
    Ok(())
}

fn validate_budget(budget: &LogBudget, line: Option<usize>, tag: Option<&str>) -> CheckResult {
    let (sr, ir, bb) = (
        budget.summary_reserve_bytes,
        budget.interruption_reserve_bytes,
        budget.byte_budget,
    );
    if sr.saturating_add(ir) > bb {
        let msg = format!(
            "summary_reserve_bytes ({sr}) + interruption_reserve_bytes ({ir}) exceeds byte_budget ({bb})"
        );
        let mut v = Violation::boxed("V1", ViolationKind::InvalidFieldValue, msg).field("budget");
        v.line = line;
        v.tag = tag.map(str::to_owned);
        return Err(v);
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
    let leak = |idx: usize, where_: &str, field: Option<String>| -> CheckResult {
        let msg =
            format!("raw secret argument value (plan.secret_values[{idx}]) leaked into {where_}");
        let mut v = Violation::boxed("V11", ViolationKind::SecretLeak, msg).line(line_no);
        v.tag = tag.map(str::to_owned);
        v.field = field;
        Err(v)
    };
    match value {
        Value::String(s) => {
            for (idx, sec) in secrets.iter().enumerate() {
                if s.contains(sec.as_str()) {
                    return leak(
                        idx,
                        "log record",
                        (!path.is_empty()).then(|| path.to_owned()),
                    );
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
                for (idx, sec) in secrets.iter().enumerate() {
                    if k.contains(sec.as_str()) {
                        return leak(idx, "record key", Some(k.clone()));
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

#[derive(Clone, Copy)]
struct RecordCtx<'a> {
    line: Option<usize>,
    tag: Option<&'a str>,
    step: Option<&'a str>,
}

impl<'a> RecordCtx<'a> {
    const fn line(line: usize, tag: &'a str) -> Self {
        Self {
            line: Some(line),
            tag: Some(tag),
            step: None,
        }
    }
    const fn with_step(self, step: Option<&'a str>) -> Self {
        Self { step, ..self }
    }
    const fn summary() -> Self {
        Self {
            line: None,
            tag: Some("summary"),
            step: None,
        }
    }
    fn err(
        self,
        rule: &'static str,
        kind: ViolationKind,
        field: impl Into<String>,
        detail: impl Into<String>,
    ) -> CheckResult {
        Err(Box::new(Violation {
            rule: rule.to_owned(),
            kind,
            line: self.line,
            tag: self.tag.map(str::to_owned),
            field: Some(field.into()),
            step: self.step.map(str::to_owned),
            detail: detail.into(),
        }))
    }
    fn v1(self, field: impl Into<String>, detail: impl Into<String>) -> CheckResult {
        self.err("V1", ViolationKind::InvalidFieldValue, field, detail)
    }
    fn missing(self, field: impl Into<String>, detail: impl Into<String>) -> CheckResult {
        self.err("V1", ViolationKind::MissingField, field, detail)
    }
    fn schema(self, field: impl Into<String>, detail: impl Into<String>) -> CheckResult {
        self.err("V1", ViolationKind::Schema, field, detail)
    }
    fn v6(self, field: impl Into<String>, detail: impl Into<String>) -> CheckResult {
        self.err("V6", ViolationKind::Digest, field, detail)
    }
    fn v7(self, field: impl Into<String>, detail: impl Into<String>) -> CheckResult {
        self.err("V7", ViolationKind::SkipWithoutReason, field, detail)
    }
}

fn step_str(obj: &Map<String, Value>) -> Option<&str> {
    obj.get("step").and_then(Value::as_str)
}

fn check_required_keys(
    obj: &Map<String, Value>,
    required: &[&str],
    ctx: RecordCtx<'_>,
) -> CheckResult {
    let (sctx, tag) = (ctx.with_step(step_str(obj)), ctx.tag.unwrap_or(""));
    for &field in required {
        if !obj.contains_key(field) {
            return sctx.missing(
                field,
                format!("{tag} record is missing required field `{field}`"),
            );
        }
    }
    Ok(())
}

fn check_allowed_keys(
    obj: &Map<String, Value>,
    required: &[&str],
    optional: &[&str],
    ctx: RecordCtx<'_>,
) -> CheckResult {
    let tag = ctx.tag.unwrap_or("");
    for key in obj.keys() {
        let k = key.as_str();
        if !required.contains(&k) && !optional.contains(&k) {
            return ctx.schema(key.clone(), format!("undeclared field `{key}` on {tag}"));
        }
    }
    Ok(())
}

fn check_alloc_raw(val: &Value, ctx: RecordCtx<'_>, allow_null: bool) -> CheckResult {
    let tag = ctx.tag.unwrap_or("");
    if val.is_null() {
        return if allow_null {
            Ok(())
        } else {
            ctx.v1(
                "alloc",
                format!("{tag} field `alloc` must be an object, not null"),
            )
        };
    }
    let Some(map) = val.as_object() else {
        return ctx.v1("alloc", format!("{tag} field `alloc` must be an object"));
    };
    for req in ["cores", "load1"] {
        if !map.contains_key(req) {
            return ctx.missing(
                format!("alloc.{req}"),
                format!("`alloc` object is missing required field `{req}`"),
            );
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
    let ctx = RecordCtx::line(line_no, tag);
    let sctx = ctx.with_step(step_str(obj));
    let (req, opt): (&[&str], Option<&[&str]>) = match tag {
        "cab_step" => (&CAB_STEP_REQUIRED_FIELDS, Some(&CAB_STEP_OPTIONAL_FIELDS)),
        "artifact_step" => (&ARTIFACT_STEP_REQUIRED_FIELDS, None),
        "runner_fault" => (&RUNNER_FAULT_REQUIRED_FIELDS, Some(&[])),
        "summary" => (&SUMMARY_REQUIRED_FIELDS, Some(&SUMMARY_OPTIONAL_FIELDS)),
        "interruption" => (
            &INTERRUPTION_REQUIRED_FIELDS,
            Some(&INTERRUPTION_OPTIONAL_FIELDS),
        ),
        other => return ctx.v1("tag", format!("unexpected record tag `{other}`")),
    };
    check_required_keys(obj, req, ctx)?;
    if let Some(opt) = opt {
        check_allowed_keys(obj, req, opt, ctx)?;
    }
    check_common_envelope_fields(obj, ctx, plan)?;

    match tag {
        "cab_step" => {
            check_alloc_raw(&obj["alloc"], ctx, false)?;
            if !obj["flags"].is_null() {
                let Some(fl) = obj["flags"].as_object() else {
                    return ctx.v1("flags", "cab_step `flags` must be an object or null");
                };
                for &f in &ENVELOPE_FLAG_FIELDS {
                    if !fl.contains_key(f) {
                        let m =
                            format!("cab_step `flags` is missing required PO-CAB-1 field `{f}`");
                        return ctx.missing(format!("flags.{f}"), m);
                    }
                }
            }
            match &obj["claim_type"] {
                Value::Null => {}
                Value::String(s) if is_valid_claim_type(s) => {}
                other => {
                    let m = format!(
                        "unknown or invalid `claim_type` {other}; expected KnownAnswer, Parity, ValidatedScoped:Holdout, ValidatedScoped:Prospective, Reconciliation:<PartnerId>, Performance, or null"
                    );
                    return sctx.v1("claim_type", m);
                }
            }
            check_verdict_raw(&obj["verdict"], ctx)
        }
        "artifact_step" => {
            let extras: BTreeSet<&str> = step_str(obj)
                .and_then(|id| planned_by_id.get(id))
                .map(|p| p.record.iter().map(String::as_str).collect())
                .unwrap_or_default();
            for (key, val) in obj {
                let k = key.as_str();
                if CAB_ONLY_FIELDS.contains(&k) {
                    if !val.is_null() {
                        let m = format!("Cab-only field `{key}` must be null on artifact_step");
                        return sctx.v1(key.clone(), m);
                    }
                } else if !req.contains(&k)
                    && !ARTIFACT_STEP_OPTIONAL_FIELDS.contains(&k)
                    && !extras.contains(k)
                {
                    return sctx.schema(
                        key.clone(),
                        format!("undeclared field `{key}` on artifact_step"),
                    );
                }
            }
            if let Some(av) = obj.get("alloc") {
                check_alloc_raw(av, ctx, true)?;
            }
            check_verdict_raw(&obj["verdict"], ctx)
        }
        "runner_fault" => {
            match obj.get("phase").and_then(Value::as_str) {
                Some("setup" | "launch" | "output") => Ok(()),
                _ => {
                    let ph = &obj["phase"];
                    sctx.v1("phase", format!("runner_fault `phase` {ph} must be one of `setup`, `launch`, or `output`"))
                }
            }
        }
        "summary" => {
            let Some(refs) = obj["replay_refs"].as_array() else {
                return ctx.v1("replay_refs", "summary `replay_refs` must be an array");
            };
            for (i, item) in refs.iter().enumerate() {
                let Some(ro) = item.as_object() else {
                    return ctx.v1(
                        format!("replay_refs[{i}]"),
                        "replay_refs entry must be an object",
                    );
                };
                for r in ["receipt_id", "projection_kind", "digest"] {
                    if !ro.contains_key(r) {
                        let m = format!("replay_refs[{i}] is missing required field `{r}`");
                        return ctx.missing(format!("replay_refs[{i}].{r}"), m);
                    }
                }
                if !matches!(
                    ro["projection_kind"].as_str(),
                    Some("full_trace" | "sampled_projection")
                ) {
                    let pk = &ro["projection_kind"];
                    let m = format!(
                        "invalid projection_kind {pk}; expected `full_trace` or `sampled_projection`"
                    );
                    return ctx.err(
                        "V10",
                        ViolationKind::InvalidFieldValue,
                        format!("replay_refs[{i}].projection_kind"),
                        m,
                    );
                }
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn check_common_envelope_fields(
    obj: &Map<String, Value>,
    ctx: RecordCtx<'_>,
    plan: &Plan,
) -> CheckResult {
    let tag = ctx.tag.unwrap_or("");
    if !obj
        .get("ts_utc")
        .and_then(Value::as_str)
        .is_some_and(|s| !s.trim().is_empty())
    {
        return ctx.v1(
            "ts_utc",
            format!("{tag} field `ts_utc` must be a non-empty string"),
        );
    }
    for (field, expected) in [
        ("run_id", plan.run_id.as_str()),
        ("script", plan.script.as_str()),
    ] {
        let actual = obj.get(field).and_then(Value::as_str);
        if actual != Some(expected) {
            return ctx.v1(
                field,
                format!("{tag} `{field}` ({actual:?}) differs from plan.json `{expected}`"),
            );
        }
    }
    Ok(())
}

fn check_verdict_raw(val: &Value, ctx: RecordCtx<'_>) -> CheckResult {
    let tag = ctx.tag.unwrap_or("");
    match val.as_str() {
        Some("pass" | "fail" | "skip" | "unexecuted") => Ok(()),
        _ => ctx.v1(
            "verdict",
            format!("{tag} `verdict` {val} must be one of `pass`, `fail`, `skip`, or `unexecuted`"),
        ),
    }
}

fn check_alloc_values(alloc: &AllocInfo, ctx: RecordCtx<'_>) -> CheckResult {
    for (field, is_zero) in [
        ("alloc.cores", alloc.cores == Some(0)),
        ("alloc.scheduled_cores", alloc.scheduled_cores == Some(0)),
    ] {
        if is_zero {
            return ctx.v1(field, format!("`{field}` must be >= 1 when present"));
        }
    }
    if let Some(load1) = alloc.load1
        && (!load1.is_finite() || load1 < 0.0)
    {
        return ctx.v1(
            "alloc.load1",
            format!("`alloc.load1` must be finite and >= 0 (got {load1})"),
        );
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
    let ctx = RecordCtx::line(line_no, tag).with_step(Some(step));
    let Some(&planned) = planned_by_id.get(step) else {
        return Err(ctx
            .err(
                "V2",
                ViolationKind::UnexpectedStep,
                "step",
                format!("step `{step}` is not declared in plan.json"),
            )
            .unwrap_err());
    };
    if seen_steps.insert(step.to_owned(), record_idx).is_some() {
        return Err(ctx
            .err(
                "V2",
                ViolationKind::RepeatedStep,
                "step",
                format!("step `{step}` appears more than once in log.jsonl"),
            )
            .unwrap_err());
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
    use ViolationKind as VK;
    let tag = record.tag();
    let lctx = RecordCtx::line(line_no, tag);
    let mut reg_step =
        |step: &str| register_step_v2(step, tag, line_no, planned_by_id, seen_steps, record_idx);
    let check_skip = |v: StepVerdict, reason: Option<&str>, step: &str, ctx: RecordCtx<'_>| {
        if v == StepVerdict::Skip && reason.is_none_or(|r| r.trim().is_empty()) {
            let m = format!("skipped {tag} `{step}` must carry a non-empty `reason`");
            return ctx.v7("reason", m);
        }
        Ok(())
    };
    match record {
        LogRecord::CabStep(c) => {
            let s = c.step.as_str();
            let ctx = lctx.with_step(Some(s));
            for (f, val) in [("verb", c.verb.as_str()), ("reality", c.reality.as_str())] {
                if val.trim().is_empty() {
                    return ctx.v1(f, format!("cab_step `{f}` must be non-empty"));
                }
            }
            check_alloc_values(&c.alloc, lctx)?;
            let planned = reg_step(s)?;
            if planned.kind == Some(PlannedStepKind::ArtifactStep) {
                let m = format!("step `{s}` is planned as artifact_step, got cab_step");
                return ctx.schema("tag", m);
            }
            check_digest_field(&c.argv_digest, "argv_digest", ctx)?;
            for (f, val) in [
                ("world_digest", &c.world_digest),
                ("artifact_digest", &c.artifact_digest),
                ("input_digest", &c.input_digest),
                ("output_digest", &c.output_digest),
            ] {
                if let Some(d) = val {
                    check_digest_field(d, f, ctx)?;
                }
            }
            if let Some(rc) = &c.refusal_code
                && !is_valid_refusal_code(rc)
            {
                let m = format!("invalid `refusal_code` `{rc}` (expected `RC-NNN`)");
                return ctx.v1("refusal_code", m);
            }
            check_skip(c.verdict, c.reason.as_deref(), s, ctx)?;
            if matches!(c.verdict, StepVerdict::Pass | StepVerdict::Fail) {
                if c.input_digest.is_none() {
                    return ctx.v6(
                        "input_digest",
                        "executed cab_step requires a non-null `input_digest`",
                    );
                }
                if c.output_digest.is_none() {
                    return ctx.v6(
                        "output_digest",
                        "executed cab_step requires a non-null `output_digest`",
                    );
                }
                if c.exit_code.is_none() {
                    return ctx.v1(
                        "exit_code",
                        "executed cab_step requires a non-null `exit_code`",
                    );
                }
                if c.flags.is_none() {
                    return ctx.v1(
                        "flags",
                        "executed cab_step requires non-null PO-CAB-1 `flags`",
                    );
                }
                if planned.stateful {
                    let blank =
                        |o: &Option<String>| o.as_deref().is_none_or(|x| x.trim().is_empty());
                    for (f, miss) in [
                        ("anchor_before", blank(&c.anchor_before)),
                        ("anchor_after", blank(&c.anchor_after)),
                        ("receipt_refs", c.receipt_refs.is_none()),
                    ] {
                        if miss {
                            return ctx
                                .missing(f, format!("stateful cab_step `{s}` requires `{f}`"));
                        }
                    }
                }
            }
            if c.exit_code == Some(1) {
                #[cfg(feature = "mut-val-accept-exit1")]
                {
                    MUT_VAL_ACCEPT_EXIT1_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-val-accept-exit1 (accepting cab_step exit_code=1 at line {line_no}, step {s})"
                    );
                }
                #[cfg(not(feature = "mut-val-accept-exit1"))]
                {
                    let m = format!("cab_step `{s}` recorded exit_code=1, forbidden by PO-CAB-4");
                    return ctx.err("V8", VK::CabExitCodeOne, "exit_code", m);
                }
            }
            Ok(())
        }
        LogRecord::ArtifactStep(a) => {
            let s = a.step.as_str();
            let ctx = lctx.with_step(Some(s));
            if a.object.trim().is_empty() {
                return ctx.v1("object", "artifact_step `object` must be non-empty");
            }
            if let Some(alloc) = &a.alloc {
                check_alloc_values(alloc, lctx)?;
            }
            let planned = reg_step(s)?;
            if planned.kind == Some(PlannedStepKind::CabStep) {
                let m = format!("step `{s}` is planned as cab_step, got artifact_step");
                return ctx.schema("tag", m);
            }
            check_skip(a.verdict, a.reason.as_deref(), s, ctx)?;
            if matches!(a.verdict, StepVerdict::Pass | StepVerdict::Fail) && a.digest.is_none() {
                let m = format!("judged artifact_step `{s}` requires a non-null `digest`");
                return ctx.v6("digest", m);
            }
            if let Some(raw_digest) = &a.digest {
                let actual = check_digest_field(raw_digest, "digest", ctx)?;
                if let Some(planned_raw) = &planned.expected_digest {
                    let exp = Digest::parse(planned_raw)
                        .expect("planned expected_digest already validated");
                    if actual.algorithm() != exp.algorithm() {
                        let (aa, ea) = (actual.algorithm(), exp.algorithm());
                        let m = format!(
                            "digest algorithm mismatch on step `{s}`: record used `{aa}`, plan declared `{ea}` (never mix algorithms)"
                        );
                        return ctx.v6("digest", m);
                    }
                    if actual != exp {
                        let m = format!(
                            "artifact digest `{actual}` on step `{s}` differs from planned expected_digest `{exp}`"
                        );
                        return ctx.v6("digest", m);
                    }
                }
            }
            Ok(())
        }
        LogRecord::RunnerFault(f) => {
            if f.cause.trim().is_empty() {
                return lctx
                    .with_step(Some(&f.step))
                    .v1("cause", "runner_fault `cause` must be non-empty");
            }
            reg_step(&f.step)?;
            Ok(())
        }
        LogRecord::Summary(s) => {
            if s.bead.trim().is_empty() {
                return lctx.v1("bead", "summary `bead` must be non-empty");
            }
            if let Some(b) = &s.budget {
                validate_budget(b, Some(line_no), Some("summary"))?;
            }
            Ok(())
        }
        LogRecord::Interruption(intr) => {
            if intr.cause.trim().is_empty() {
                return lctx
                    .with_step(intr.step.as_deref())
                    .v1("cause", "interruption `cause` must be non-empty");
            }
            if let Some(b) = &intr.budget {
                validate_budget(b, Some(line_no), Some("interruption"))?;
            }
            Ok(())
        }
    }
}

fn check_digest_field(raw: &str, field: &str, ctx: RecordCtx<'_>) -> CheckResult<Digest> {
    Digest::parse(raw).map_err(|err| {
        ctx.v6(field, format!("malformed digest in `{field}`: {err}"))
            .unwrap_err()
    })
}

fn err_v4(field: impl Into<String>, detail: impl Into<String>) -> CheckResult {
    RecordCtx::summary().err("V4", ViolationKind::Totals, field, detail)
}

fn validate_replay_refs_v10(replay_refs: &[ReplayRef]) -> CheckResult {
    let sctx = RecordCtx::summary();
    let v10 =
        |field: String, m: String| sctx.err("V10", ViolationKind::ProjectionMismatch, field, m);
    let (mut by_rec, mut by_dig): (
        BTreeMap<&str, ProjectionKind>,
        BTreeMap<&str, ProjectionKind>,
    ) = (BTreeMap::new(), BTreeMap::new());
    for (idx, r) in replay_refs.iter().enumerate() {
        let (f, rid, pk_cur) = (
            format!("replay_refs[{idx}]"),
            r.receipt_id.as_str(),
            r.projection_kind,
        );
        if rid.trim().is_empty() {
            let m = "replay reference `receipt_id` must be non-empty";
            return sctx.v1(format!("{f}.receipt_id"), m);
        }
        let actual = check_digest_field(&r.digest, &format!("{f}.digest"), sctx)?;
        if let Some(ck) = r.compared_against_kind
            && ck != pk_cur
        {
            let m = format!(
                "replay reference `{rid}` compares {pk_cur:?} against {ck:?}; sampled-projection and full-trace digests are distinct artifacts"
            );
            return v10(format!("{f}.projection_kind"), m);
        }
        if let Some(cmp_raw) = &r.compared_against_digest {
            let cf = format!("{f}.compared_against_digest");
            let cmp = check_digest_field(cmp_raw, &cf, sctx)?;
            if cmp.algorithm() != actual.algorithm() {
                let (aa, ca) = (actual.algorithm(), cmp.algorithm());
                let m =
                    format!("replay reference `{rid}` mixes digest algorithms `{aa}` and `{ca}`");
                return sctx.v6(&cf, m);
            }
            if let Some(&pk) = by_dig.get(cmp.as_str())
                && pk != pk_cur
            {
                let m = format!(
                    "replay reference `{rid}` compares {pk_cur:?} digest against a digest recorded as {pk:?}"
                );
                return v10(cf, m);
            }
        }
        if let Some(pk) = by_rec.insert(rid, pk_cur)
            && pk != pk_cur
        {
            let m = format!("replay receipt `{rid}` mixes {pk:?} and {pk_cur:?}");
            return v10(format!("{f}.projection_kind"), m);
        }
        if let Some(pk) = by_dig.insert(r.digest.as_str(), pk_cur)
            && pk != pk_cur
        {
            let m = format!("digest `{actual}` appears under both {pk:?} and {pk_cur:?}");
            return v10(format!("{f}.digest"), m);
        }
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
        match &records[seen_steps[&planned.step]] {
            LogRecord::CabStep(CabStep { verdict, .. })
            | LogRecord::ArtifactStep(ArtifactStep { verdict, .. }) => match verdict {
                StepVerdict::Pass => out.passed += 1,
                StepVerdict::Fail => {
                    out.failed += 1;
                    out.first_failing
                        .get_or_insert_with(|| planned.step.clone());
                }
                StepVerdict::Skip => out.skipped += 1,
                StepVerdict::Unexecuted => out.unexecuted += 1,
            },
            LogRecord::RunnerFault(_) => {
                out.faults += 1;
                out.failed += 1;
                out.first_failing
                    .get_or_insert_with(|| planned.step.clone());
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
        let (sb, pb) = (&summary.bead, &plan.bead);
        return err_v4(
            "bead",
            format!("summary bead `{sb}` differs from plan.json `{pb}`"),
        );
    }
    if summary.plant != plan.plant {
        let (sp, pp) = (&summary.plant, &plan.plant);
        return err_v4(
            "plant",
            format!("summary plant `{sp:?}` differs from plan.json `{pp:?}`"),
        );
    }
    if summary.reruns != plan.reruns {
        let (sr, pr) = (&summary.reruns, &plan.reruns);
        return err_v4(
            "reruns",
            format!("summary reruns `{sr:?}` differs from plan.json `{pr:?}`"),
        );
    }
    if summary.first_failing != want.first_failing {
        let (sf, wf) = (&summary.first_failing, &want.first_failing);
        return err_v4(
            "first_failing",
            format!("summary first_failing={sf:?}, records say {wf:?}"),
        );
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
        let (p, f, sk, u, d) = (
            summary.passed,
            summary.failed,
            summary.skipped,
            summary.unexecuted,
            summary.denominator,
        );
        let sum = p.saturating_add(f).saturating_add(sk).saturating_add(u);
        if sum != d {
            let m = format!(
                "passed ({p}) + failed ({f}) + skipped ({sk}) + unexecuted ({u}) = {sum} != denominator ({d})"
            );
            return err_v4("denominator", m);
        }
        for (field, got, expected) in [
            ("denominator", d, want.denominator),
            ("passed", p, want.passed),
            ("failed", f, want.failed),
            ("skipped", sk, want.skipped),
            ("unexecuted", u, want.unexecuted),
        ] {
            if got != expected {
                let m = format!("summary `{field}`={got}, recomputed from records={expected}");
                return err_v4(field, m);
            }
        }
        if let Some(gf) = summary.faults
            && gf != want.faults
        {
            let wf = want.faults;
            return err_v4(
                "faults",
                format!("summary `faults`={gf}, recomputed from records={wf}"),
            );
        }
        Ok(())
    }
}

/// Execute the `frr-harness` CLI arguments (excluding `argv[0]`), returning
/// `(exit_code, stdout, stderr)`. Never returns exit code `1`.
pub fn run_cli_args(args: &[String]) -> (i32, String, String) {
    match args {
        [] => (EXIT_USAGE, String::new(), CLI_HELP.to_owned()),
        [f] if matches!(f.as_str(), "-h" | "--help" | "help") => {
            (EXIT_VALID_MET, CLI_HELP.to_owned(), String::new())
        }
        [c, f] if c == "validate-log" && matches!(f.as_str(), "-h" | "--help") => {
            (EXIT_VALID_MET, CLI_HELP.to_owned(), String::new())
        }
        [c, run_dir] if c == "validate-log" => {
            let report = validate_run_dir(Path::new(run_dir));
            let stdout = format!(
                "{}\n",
                serde_json::to_string_pretty(&report).expect("ValidationReport serializes to JSON")
            );
            let pfx = format!("[frr-harness] validate-log `{run_dir}`");
            let stderr = match &report.verdict {
                ValidationVerdict::Valid { met: true, .. } => format!(
                    "{pfx}: Valid (met=true, records={})\n",
                    report.records.len()
                ),
                ValidationVerdict::Valid {
                    met: false,
                    unmet_required: u,
                } => format!("{pfx}: Valid (met=false, unmet_required={u:?})\n"),
                ValidationVerdict::Invalid { first } => format!("{pfx}: Invalid {first}\n"),
                ValidationVerdict::Incomplete { last_step: ls } => {
                    format!("{pfx}: Incomplete (last_step={ls:?})\n")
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
