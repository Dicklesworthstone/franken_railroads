//! BD-0047.4: minimal week-one checker and green integrity lane (plan §39.9).
//!
//! Evaluates every criterion case in [`crate::criteria::CriterionInventory`]
//! independently of Cab (`frr-verbs`, `frr-cli`, `frr-daemon`) and of the
//! later §45.2 structured log/runner stack (BD-0048/BD-0049).
//!
//! DESIGN (§39.9 decision table):
//! - Present subject, >= 1 assertion executed, all true -> [`CaseOutcome::GenuinePass`]
//! - Present subject, 0 assertions executed, success -> [`CaseOutcome::Defect`] (`VacuousPass`)
//! - Present subject, >= 1 assertion skipped -> [`CaseOutcome::Defect`] (`SkippedAssertion`)
//! - Present subject, >= 1 assertion false -> [`CaseOutcome::Defect`] (`UnexpectedFailure`)
//! - Absent subject, observed failure == marker's exact expected failure -> [`CaseOutcome::ExpectedRed`]
//! - Absent subject, observed failure != marker's expected failure -> [`CaseOutcome::Defect`] (`WrongFailureUnderMarker`)
//! - Absent subject, reports success -> [`CaseOutcome::Defect`] (`VacuousPass`)
//! - No subject, reports success -> [`CaseOutcome::Defect`] (`VacuousPass`)
//!
//! HYPOTHESIS: Rust enum/struct names (`CaseOutcome`, `DefectKind`, `Week1Report`),
//! the `harness_week1_integrity` check ID, and the default report output path
//! `target/harness/week1_report.json` are proposals resolved at BD-0293's
//! GATE-HARN-1 review.

use core::fmt;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
#[cfg(any(
    feature = "mut-week1-zero-assert-pass",
    feature = "mut-week1-marker-any",
    feature = "mut-harness-skip-as-executed"
))]
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::criteria::{
    CLAIM_LINT_CRITERION_KEY, CLAIM_LINT_MARKER_ID, CRITERIA_REL_PATH, CriterionInventory,
    CriterionKind, ExpectedFailure, MarkerId, MarkerRow, Milestone, Subject, sha256_hex,
};
use crate::fixtures::verify_permanent_fixtures;
use crate::obligations::{ObligationRegistry, extract_plan_obligations};

/// Report schema version (HYPOTHESIS).
pub const REPORT_SCHEMA_VERSION: u32 = 1;

/// Default relative path under the target directory for the JSON run report (HYPOTHESIS).
pub const DEFAULT_REPORT_SUBPATH: &str = "harness/week1_report.json";

/// Present-subject check ID wired for `M0.exit.GATE-HARN-1` in `criteria.toml` (HYPOTHESIS).
pub const WEEK1_INTEGRITY_CHECK_ID: &str = "harness_week1_integrity";

/// Relative path to `tools/plan-check/plan_check.py` (BD-0003).
pub const PLAN_CHECK_TOOL_REL: &str = "tools/plan-check/plan_check.py";

/// Relative path to the committed plan document.
pub const PLAN_DOC_REL: &str = "COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md";

/// Relative path to `registries/obligations.toml` (BD-0047.2).
pub const OBLIGATIONS_REL_PATH: &str = "registries/obligations.toml";

/// Relative path to `fixtures/permanent` (BD-0047.3).
pub const PERMANENT_FIXTURES_REL_PATH: &str = "fixtures/permanent";

/// Crates that MUST NOT appear in `frr-harness`'s dependency closure in week 1
/// (Cab and async shell / runtime crates).
pub const FORBIDDEN_CLOSURE_CRATES: [&str; 6] = [
    "frr-verbs",
    "frr-cli",
    "frr-daemon",
    "frr-mcp",
    "frr-tui",
    "asupersync",
];

/// Whether the §39.6 `mut-week1-zero-assert-pass` mutant is compiled in.
pub const MUT_WEEK1_ZERO_ASSERT_PASS_ENABLED: bool = cfg!(feature = "mut-week1-zero-assert-pass");

/// Whether the §39.6 `mut-week1-marker-any` mutant is compiled in.
pub const MUT_WEEK1_MARKER_ANY_ENABLED: bool = cfg!(feature = "mut-week1-marker-any");

/// Whether the §39.6 `mut-harness-skip-as-executed` mutant is compiled in.
pub const MUT_HARNESS_SKIP_AS_EXECUTED_ENABLED: bool =
    cfg!(feature = "mut-harness-skip-as-executed");

#[cfg(feature = "mut-week1-zero-assert-pass")]
static MUT_WEEK1_ZERO_ASSERT_PASS_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);

#[cfg(feature = "mut-week1-marker-any")]
static MUT_WEEK1_MARKER_ANY_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);

#[cfg(feature = "mut-harness-skip-as-executed")]
static MUT_HARNESS_SKIP_AS_EXECUTED_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);

/// Number of times `mut-week1-zero-assert-pass` activated at its planted site (§39.6).
pub fn mut_week1_zero_assert_pass_activations() -> u64 {
    #[cfg(feature = "mut-week1-zero-assert-pass")]
    {
        MUT_WEEK1_ZERO_ASSERT_PASS_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-week1-zero-assert-pass"))]
    {
        0
    }
}

/// Number of times `mut-week1-marker-any` activated at its planted site (§39.6).
pub fn mut_week1_marker_any_activations() -> u64 {
    #[cfg(feature = "mut-week1-marker-any")]
    {
        MUT_WEEK1_MARKER_ANY_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-week1-marker-any"))]
    {
        0
    }
}

/// Number of times `mut-harness-skip-as-executed` activated at its planted site (§39.6).
pub fn mut_harness_skip_as_executed_activations() -> u64 {
    #[cfg(feature = "mut-harness-skip-as-executed")]
    {
        MUT_HARNESS_SKIP_AS_EXECUTED_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-harness-skip-as-executed"))]
    {
        0
    }
}

/// Failure observed when running a criterion case check.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ObservedFailure {
    pub code: String,
    pub message: String,
}

impl ObservedFailure {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

/// Assertion accounting returned by executing a case check (§39.9).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CheckExecution {
    pub assertions_executed: usize,
    pub assertions_skipped: usize,
    pub failure: Option<ObservedFailure>,
    pub notes: Vec<String>,
}

impl CheckExecution {
    /// A present-subject pass with `assertions_executed` true assertions.
    pub fn pass(assertions_executed: usize, notes: Vec<String>) -> Self {
        Self {
            assertions_executed,
            assertions_skipped: 0,
            failure: None,
            notes,
        }
    }

    /// A failed check after `assertions_executed` assertions.
    pub fn fail(
        assertions_executed: usize,
        code: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            assertions_executed,
            assertions_skipped: 0,
            failure: Some(ObservedFailure::new(code, message)),
            notes: Vec::new(),
        }
    }

    /// Named missing-capability result produced for an absent subject (§39.9).
    pub fn missing_capability(expected: &ExpectedFailure) -> Self {
        Self {
            assertions_executed: 0,
            assertions_skipped: 0,
            failure: Some(ObservedFailure::new(&expected.code, &expected.message)),
            notes: Vec::new(),
        }
    }
}

/// Helper that tracks executed and skipped assertions for a present-subject check.
#[derive(Clone, Debug, Default)]
pub struct AssertionRecorder {
    executed: usize,
    skipped: usize,
    failure: Option<ObservedFailure>,
    notes: Vec<String>,
}

impl AssertionRecorder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_assert(
        &mut self,
        condition: bool,
        code: impl Into<String>,
        message: impl Into<String>,
    ) {
        self.executed += 1;
        if !condition && self.failure.is_none() {
            self.failure = Some(ObservedFailure::new(code, message));
        }
    }

    pub fn record_pass(&mut self, note: impl Into<String>) {
        self.executed += 1;
        self.notes.push(note.into());
    }

    pub fn record_failure(&mut self, code: impl Into<String>, message: impl Into<String>) {
        self.executed += 1;
        if self.failure.is_none() {
            self.failure = Some(ObservedFailure::new(code, message));
        }
    }

    pub fn record_skip(&mut self, reason: impl Into<String>) {
        let reason = reason.into();
        #[cfg(feature = "mut-harness-skip-as-executed")]
        {
            // §39.6 planted potency mutant `mut-harness-skip-as-executed`:
            // count a skipped assertion as executed so `skipped` stays 0.
            // Killed by `week1_skipped_assertion_rejected`.
            MUT_HARNESS_SKIP_AS_EXECUTED_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "MUTANT_ACTIVATED: mut-harness-skip-as-executed (counting skipped assertion as executed: {reason})"
            );
            self.executed += 1;
        }
        #[cfg(not(feature = "mut-harness-skip-as-executed"))]
        {
            self.skipped += 1;
        }
        self.notes.push(format!("SKIPPED: {reason}"));
    }

    pub fn executed(&self) -> usize {
        self.executed
    }

    pub fn skipped(&self) -> usize {
        self.skipped
    }

    pub fn finish(self) -> CheckExecution {
        CheckExecution {
            assertions_executed: self.executed,
            assertions_skipped: self.skipped,
            failure: self.failure,
            notes: self.notes,
        }
    }
}

/// Defect classes that turn the week-one integrity lane red (§39.9; names HYPOTHESIS).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DefectKind {
    VacuousPass {
        reason: String,
    },
    SkippedAssertion {
        skipped: usize,
        detail: String,
    },
    UnexpectedFailure {
        detail: String,
    },
    WrongFailureUnderMarker {
        marker: String,
        expected: ExpectedFailure,
        observed: ObservedFailure,
    },
}

/// Evaluation outcome for one acceptance-criterion case (§39.9; names HYPOTHESIS).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum CaseOutcome {
    GenuinePass {
        assertions_executed: usize,
    },
    ExpectedRed {
        marker: MarkerId,
        capability: String,
        expected_failure: ExpectedFailure,
    },
    Defect(DefectKind),
}

impl CaseOutcome {
    pub fn is_defect(&self) -> bool {
        matches!(self, Self::Defect(_))
    }
}

/// Subject passed to [`evaluate_case`], including `NoSubject` for self-check
/// plants that bypass [`CriterionInventory`]'s validated loader.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EvalSubject<'a> {
    Present { check: &'a str },
    Absent { marker: &'a MarkerRow },
    AbsentUnregistered { marker_id: &'a str },
    NoSubject,
}

/// Judge one case execution against the §39.9 decision table.
pub fn evaluate_case(subject: EvalSubject<'_>, exec: &CheckExecution) -> CaseOutcome {
    match subject {
        EvalSubject::NoSubject => {
            if exec.assertions_skipped > 0 {
                CaseOutcome::Defect(DefectKind::SkippedAssertion {
                    skipped: exec.assertions_skipped,
                    detail: "case without subject skipped assertion(s)".to_string(),
                })
            } else if let Some(fail) = &exec.failure {
                CaseOutcome::Defect(DefectKind::UnexpectedFailure {
                    detail: format!(
                        "case without subject failed unexpectedly: {}: {}",
                        fail.code, fail.message
                    ),
                })
            } else {
                CaseOutcome::Defect(DefectKind::VacuousPass {
                    reason: "case has no registered subject".to_string(),
                })
            }
        }
        EvalSubject::AbsentUnregistered { marker_id } => match &exec.failure {
            None => CaseOutcome::Defect(DefectKind::VacuousPass {
                reason: format!(
                    "absent subject with unregistered marker `{marker_id}` reported success"
                ),
            }),
            Some(fail) => CaseOutcome::Defect(DefectKind::UnexpectedFailure {
                detail: format!(
                    "absent subject with unregistered marker `{marker_id}` failed: {}: {}",
                    fail.code, fail.message
                ),
            }),
        },
        EvalSubject::Present { check } => {
            if exec.assertions_skipped > 0 {
                return CaseOutcome::Defect(DefectKind::SkippedAssertion {
                    skipped: exec.assertions_skipped,
                    detail: format!(
                        "present subject `{check}` skipped {} assertion(s)",
                        exec.assertions_skipped
                    ),
                });
            }
            if let Some(fail) = &exec.failure {
                return CaseOutcome::Defect(DefectKind::UnexpectedFailure {
                    detail: format!("{check}: {}: {}", fail.code, fail.message),
                });
            }
            if exec.assertions_executed == 0 {
                #[cfg(feature = "mut-week1-zero-assert-pass")]
                {
                    // §39.6 planted potency mutant `mut-week1-zero-assert-pass`:
                    // classify a zero-assertion present-subject pass as GenuinePass.
                    // Killed by `week1_vacuous_pass_rejected`.
                    MUT_WEEK1_ZERO_ASSERT_PASS_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-week1-zero-assert-pass site=frr_harness::week1::evaluate_case check={check} assertions_executed=0"
                    );
                    return CaseOutcome::GenuinePass {
                        assertions_executed: 0,
                    };
                }
                #[cfg(not(feature = "mut-week1-zero-assert-pass"))]
                return CaseOutcome::Defect(DefectKind::VacuousPass {
                    reason: format!(
                        "present subject `{check}` returned success with 0 assertions executed"
                    ),
                });
            }
            CaseOutcome::GenuinePass {
                assertions_executed: exec.assertions_executed,
            }
        }
        EvalSubject::Absent { marker } => {
            let Some(observed) = &exec.failure else {
                return CaseOutcome::Defect(DefectKind::VacuousPass {
                    reason: format!(
                        "absent subject under marker `{}` reported success",
                        marker.marker
                    ),
                });
            };
            if observed.code == marker.expected_failure.code
                && observed.message == marker.expected_failure.message
            {
                CaseOutcome::ExpectedRed {
                    marker: marker.marker.clone(),
                    capability: marker.capability.clone(),
                    expected_failure: marker.expected_failure.clone(),
                }
            } else {
                #[cfg(feature = "mut-week1-marker-any")]
                {
                    // §39.6 planted potency mutant `mut-week1-marker-any`: accept
                    // any failure under an absent-subject marker as ExpectedRed.
                    // Killed by `week1_wrong_failure_under_marker_rejected`.
                    MUT_WEEK1_MARKER_ANY_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-week1-marker-any site=frr_harness::week1::evaluate_case marker={} expected_code={} observed_code={}",
                        marker.marker, marker.expected_failure.code, observed.code
                    );
                    CaseOutcome::ExpectedRed {
                        marker: marker.marker.clone(),
                        capability: marker.capability.clone(),
                        expected_failure: marker.expected_failure.clone(),
                    }
                }
                #[cfg(not(feature = "mut-week1-marker-any"))]
                CaseOutcome::Defect(DefectKind::WrongFailureUnderMarker {
                    marker: marker.marker.as_str().to_string(),
                    expected: marker.expected_failure.clone(),
                    observed: observed.clone(),
                })
            }
        }
    }
}

/// Cross-ISA availability status (plan §39.6, OPEN-KERN-6).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CrossIsaStatus {
    /// Single-ISA execution: the peer reference lane has not been merged here;
    /// unavailable rather than failed (§39.6, OPEN-KERN-6).
    Unavailable,
    /// Both reference ISA lanes (`x86_64-linux` and `aarch64-macos`) verified.
    Verified,
}

/// Host lane identity recorded in [`Week1Report`].
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct HostLaneInfo {
    pub target_arch: String,
    pub target_os: String,
    pub lane_id: String,
    pub peer_isa_lane: String,
    pub cross_isa_status: CrossIsaStatus,
    pub cross_isa_note: String,
}

impl HostLaneInfo {
    pub fn detect() -> Self {
        let arch = std::env::consts::ARCH.to_string();
        let os = std::env::consts::OS.to_string();
        let lane_id = format!("{arch}-{os}");
        let peer_isa_lane = if arch == "x86_64" {
            "aarch64-macos".to_string()
        } else {
            "x86_64-linux".to_string()
        };
        Self {
            target_arch: arch,
            target_os: os,
            lane_id,
            peer_isa_lane,
            cross_isa_status: CrossIsaStatus::Unavailable,
            cross_isa_note: "single-host run; peer reference ISA lane evidence is unavailable, not failed (§39.6, OPEN-KERN-6)".to_string(),
        }
    }
}

/// Configuration for invoking `tools/plan-check/plan_check.py` (BD-0003).
#[derive(Clone, Debug)]
pub struct PlanCheckConfig {
    pub python: OsString,
    pub tool_path: PathBuf,
    pub plan_path: PathBuf,
    pub working_dir: PathBuf,
}

impl PlanCheckConfig {
    pub fn for_repo(repo_root: &Path) -> Self {
        let python = std::env::var_os("PYTHON").unwrap_or_else(|| OsString::from("python3"));
        Self {
            python,
            tool_path: repo_root.join(PLAN_CHECK_TOOL_REL),
            plan_path: repo_root.join(PLAN_DOC_REL),
            working_dir: repo_root.to_path_buf(),
        }
    }
}

/// Result of running the implemented checker (`tools/plan-check`, BD-0003).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PlanCheckResult {
    pub passed: bool,
    pub exit_code: Option<i32>,
    pub failure: Option<ObservedFailure>,
    pub violations: Option<u64>,
    pub detail: String,
}

/// Run `tools/plan-check/plan_check.py` under `python3 -I` just as `xtask plan-check` does.
///
/// Missing tool, missing plan, missing Python interpreter, nonzero exit status,
/// or missing `{"check":"plan-check","exit":0,"violations":0}` summary line each
/// produce a named failure — never a pass.
pub fn run_plan_check(cfg: &PlanCheckConfig) -> PlanCheckResult {
    if !cfg.tool_path.is_file() {
        let msg = format!("implemented checker missing at {}", cfg.tool_path.display());
        return PlanCheckResult {
            passed: false,
            exit_code: None,
            failure: Some(ObservedFailure::new("PLAN-CHECK-MISSING", msg.clone())),
            violations: None,
            detail: msg,
        };
    }
    if !cfg.plan_path.is_file() {
        let msg = format!("plan document missing at {}", cfg.plan_path.display());
        return PlanCheckResult {
            passed: false,
            exit_code: None,
            failure: Some(ObservedFailure::new("PLAN-DOC-MISSING", msg.clone())),
            violations: None,
            detail: msg,
        };
    }

    let output = match Command::new(&cfg.python)
        .arg("-I")
        .arg(&cfg.tool_path)
        .arg("--plan")
        .arg(&cfg.plan_path)
        .current_dir(&cfg.working_dir)
        .output()
    {
        Ok(out) => out,
        Err(err) => {
            let msg = format!(
                "cannot invoke Python interpreter `{}`: {err}",
                cfg.python.to_string_lossy()
            );
            return PlanCheckResult {
                passed: false,
                exit_code: None,
                failure: Some(ObservedFailure::new(
                    "PLAN-CHECK-INTERPRETER-MISSING",
                    msg.clone(),
                )),
                violations: None,
                detail: msg,
            };
        }
    };

    let code = output.status.code();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    if !output.status.success() {
        let excerpt = first_non_empty_line(&stderr)
            .or_else(|| first_non_empty_line(&stdout))
            .unwrap_or("no diagnostic output");
        let msg = format!("tools/plan-check exited with {code:?}: {excerpt}");
        return PlanCheckResult {
            passed: false,
            exit_code: code,
            failure: Some(ObservedFailure::new("PLAN-CHECK-NONZERO", msg.clone())),
            violations: None,
            detail: msg,
        };
    }

    // Verify the final JSON summary line from tools/plan-check reports zero violations.
    let summary_line = stdout.lines().rev().find(|l| !l.trim().is_empty());
    let Some(line) = summary_line else {
        let msg = "tools/plan-check exited 0 without emitting its summary JSON line".to_string();
        return PlanCheckResult {
            passed: false,
            exit_code: code,
            failure: Some(ObservedFailure::new("PLAN-CHECK-NO-SUMMARY", msg.clone())),
            violations: None,
            detail: msg,
        };
    };

    let parsed: Json = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(err) => {
            let msg = format!("tools/plan-check summary line is not valid JSON: {err}");
            return PlanCheckResult {
                passed: false,
                exit_code: code,
                failure: Some(ObservedFailure::new("PLAN-CHECK-BAD-SUMMARY", msg.clone())),
                violations: None,
                detail: msg,
            };
        }
    };

    let check_name = parsed.get("check").and_then(Json::as_str);
    let reported_exit = parsed.get("exit").and_then(Json::as_u64);
    let violations = parsed.get("violations").and_then(Json::as_u64);

    if check_name != Some("plan-check") || reported_exit != Some(0) || violations != Some(0) {
        let msg = format!(
            "tools/plan-check summary invalid: check={check_name:?} exit={reported_exit:?} violations={violations:?}"
        );
        return PlanCheckResult {
            passed: false,
            exit_code: code,
            failure: Some(ObservedFailure::new("PLAN-CHECK-VIOLATIONS", msg.clone())),
            violations,
            detail: msg,
        };
    }

    PlanCheckResult {
        passed: true,
        exit_code: code,
        failure: None,
        violations: Some(0),
        detail: "tools/plan-check passed with 0 violations".to_string(),
    }
}

fn first_non_empty_line(text: &str) -> Option<&str> {
    text.lines().map(str::trim).find(|l| !l.is_empty())
}

/// Summary of the integrity-lane checks executed by the week-one checker.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct IntegrityChecksSummary {
    pub criteria_coverage_ok: bool,
    pub criteria_digest_sha256: String,
    pub obligations_ok: bool,
    pub obligations_count: usize,
    pub obligations_all_pending: bool,
    pub fixtures_ok: bool,
    pub fixtures_count: usize,
    pub fixtures_manifest_digest: String,
    pub plan_check_ok: bool,
    pub plan_check_exit_code: Option<i32>,
    pub plan_check_detail: String,
    pub claim_lint_registered_under_bd_0021: bool,
    pub assertions_executed: usize,
}

/// One evaluated case in [`Week1Report`].
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CaseResult {
    pub criterion: String,
    pub milestone: Milestone,
    pub kind: CriterionKind,
    pub subject_kind: String,
    pub outcome: CaseOutcome,
}

/// Machine-readable JSON report emitted by the week-one checker (cited by BD-0293).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Week1Report {
    pub schema_version: u32,
    pub bead: String,
    /// Always `None` (`null` in JSON) because BD-0047.4 precedes the §45.2 runner.
    pub runner: Option<String>,
    pub host_lane: HostLaneInfo,
    pub integrity_lane_green: bool,
    pub criterion_lane_red_for_expected_only: bool,
    pub denominator: usize,
    pub genuine_pass_count: usize,
    pub expected_red_count: usize,
    pub defect_count: usize,
    pub integrity: IntegrityChecksSummary,
    pub cases: Vec<CaseResult>,
}

/// Configuration for running the week-one checker over a repository.
#[derive(Clone, Debug)]
pub struct Week1Config {
    pub repo_root: PathBuf,
    pub plan_check: PlanCheckConfig,
}

impl Week1Config {
    pub fn for_repo(repo_root: impl Into<PathBuf>) -> Self {
        let root = repo_root.into();
        let plan_check = PlanCheckConfig::for_repo(&root);
        Self {
            repo_root: root,
            plan_check,
        }
    }
}

/// Errors encountered while loading checker inputs or writing the JSON report.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Week1Error {
    Io { path: String, detail: String },
    CriteriaLoad(String),
    JsonSerialize(String),
    CargoMetadata(String),
}

impl fmt::Display for Week1Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, detail } => write!(f, "I/O error at {path}: {detail}"),
            Self::CriteriaLoad(msg) => write!(f, "criteria inventory load failed: {msg}"),
            Self::JsonSerialize(msg) => write!(f, "JSON serialization failed: {msg}"),
            Self::CargoMetadata(msg) => write!(f, "cargo metadata failed: {msg}"),
        }
    }
}

impl std::error::Error for Week1Error {}

/// Execute the week-one integrity checks (criterion coverage, obligations load +
/// plan validation + all_pending, permanent fixtures verification, `tools/plan-check`,
/// and claim-lint BD-0021 marker registration) and return both the summary and the
/// assertion-accounted [`CheckExecution`] for `M0.exit.GATE-HARN-1`.
pub fn run_integrity_checks(
    cfg: &Week1Config,
    inventory: &CriterionInventory,
) -> (IntegrityChecksSummary, CheckExecution) {
    let mut rec = AssertionRecorder::new();

    // 1. Criterion coverage (BD-0047.1) + zero unused markers.
    let (criteria_coverage_ok, claim_lint_registered_under_bd_0021) = match inventory
        .verify_coverage()
    {
        Ok(cov) => {
            rec.record_pass(format!(
                "criterion coverage verified: {} M0 gates, {} M1 gates, {} M0 demos, {} M1 demos",
                cov.m0_exit_gates, cov.m1_exit_gates, cov.m0_demos, cov.m1_demos
            ));
            let unused = inventory.unused_markers();
            rec.record_assert(
                unused.is_empty(),
                "CRITERIA-UNUSED-MARKERS",
                format!("criteria inventory contains unused markers: {unused:?}"),
            );
            let claim_lint_ok = check_claim_lint_bd_0021_registration(inventory);
            rec.record_assert(
                    claim_lint_ok,
                    "CLAIM-LINT-MARKER-MISSING",
                    format!(
                        "`{CLAIM_LINT_CRITERION_KEY}` must be registered under BD-0021 marker `{CLAIM_LINT_MARKER_ID}` (or present)"
                    ),
                );
            (unused.is_empty(), claim_lint_ok)
        }
        Err(err) => {
            rec.record_failure("CRITERIA-COVERAGE-FAILED", err.to_string());
            (false, false)
        }
    };

    // 2. Obligation registry load + plan validation + all pending (BD-0047.2).
    let obligations_path = cfg.repo_root.join(OBLIGATIONS_REL_PATH);
    let (obligations_ok, obligations_count, obligations_all_pending) =
        match ObligationRegistry::load_from_path(&obligations_path) {
            Ok(reg) => {
                let count = reg.entries().len();
                let all_pending = reg.all_pending();
                rec.record_assert(
                    count > 0,
                    "OBLIGATIONS-EMPTY",
                    "registries/obligations.toml contains 0 obligations",
                );
                rec.record_assert(
                    all_pending,
                    "OBLIGATIONS-NOT-PENDING",
                    "week-one registries/obligations.toml must keep all POs at pending",
                );
                let plan_ok = match fs::read_to_string(&cfg.plan_check.plan_path) {
                    Ok(plan_md) => {
                        let plan_idx = extract_plan_obligations(&plan_md);
                        match reg.validate_against_plan(&plan_idx) {
                            Ok(()) => {
                                rec.record_pass(format!(
                                    "obligation registry validated against plan ({count} live POs)"
                                ));
                                true
                            }
                            Err(err) => {
                                rec.record_failure("OBLIGATIONS-PLAN-DRIFT", err.to_string());
                                false
                            }
                        }
                    }
                    Err(err) => {
                        rec.record_failure(
                            "OBLIGATIONS-PLAN-READ",
                            format!("failed to read plan for obligation check: {err}"),
                        );
                        false
                    }
                };
                (count > 0 && all_pending && plan_ok, count, all_pending)
            }
            Err(err) => {
                rec.record_failure("OBLIGATIONS-LOAD-FAILED", err.to_string());
                (false, 0, false)
            }
        };

    // 3. Permanent fixtures data & digest integrity (BD-0047.3).
    let fixtures_root = cfg.repo_root.join(PERMANENT_FIXTURES_REL_PATH);
    let (fixtures_ok, fixtures_count, fixtures_manifest_digest) =
        match verify_permanent_fixtures(&fixtures_root) {
            Ok(report) => {
                rec.record_assert(
                    report.assertions_executed > 0 && report.fixture_count > 0,
                    "FIXTURES-EMPTY",
                    "permanent fixtures verifier executed 0 assertions or found 0 fixtures",
                );
                rec.record_pass(format!(
                    "permanent fixtures verified: {} fixtures, {} assertions",
                    report.fixture_count, report.assertions_executed
                ));
                (
                    report.assertions_executed > 0 && report.fixture_count > 0,
                    report.fixture_count,
                    report.manifest_digest,
                )
            }
            Err(err) => {
                rec.record_failure("FIXTURES-VERIFY-FAILED", err.to_string());
                (false, 0, String::new())
            }
        };

    // 4. Implemented checker (`tools/plan-check`, BD-0003).
    let plan_res = run_plan_check(&cfg.plan_check);
    if plan_res.passed {
        rec.record_pass(plan_res.detail.clone());
    } else if let Some(fail) = &plan_res.failure {
        rec.record_failure(&fail.code, &fail.message);
    } else {
        rec.record_failure("PLAN-CHECK-FAILED", plan_res.detail.clone());
    }

    let assertions_executed = rec.executed();
    let exec = rec.finish();
    let summary = IntegrityChecksSummary {
        criteria_coverage_ok,
        criteria_digest_sha256: inventory.digest_sha256().to_string(),
        obligations_ok,
        obligations_count,
        obligations_all_pending,
        fixtures_ok,
        fixtures_count,
        fixtures_manifest_digest,
        plan_check_ok: plan_res.passed,
        plan_check_exit_code: plan_res.exit_code,
        plan_check_detail: plan_res.detail,
        claim_lint_registered_under_bd_0021,
        assertions_executed,
    };
    (summary, exec)
}

fn check_claim_lint_bd_0021_registration(inventory: &CriterionInventory) -> bool {
    let Some(row) = inventory.get(CLAIM_LINT_CRITERION_KEY) else {
        return false;
    };
    match &row.subject {
        Subject::Present { .. } => true,
        Subject::Absent { marker } => {
            marker.as_str() == CLAIM_LINT_MARKER_ID
                && inventory
                    .marker(marker)
                    .is_some_and(|m| m.retire_with.contains("BD-0021"))
        }
    }
}

/// Evaluate the full week-one acceptance inventory for `cfg.repo_root`.
pub fn run_week1_checker(cfg: &Week1Config) -> Result<Week1Report, Week1Error> {
    let overrides: BTreeMap<String, CheckExecution> = BTreeMap::new();
    run_week1_checker_with_overrides(cfg, &overrides)
}

/// Evaluate the week-one inventory with optional per-criterion [`CheckExecution`]
/// overrides (used by integrity-lane self-tests to plant vacuous passes, skips,
/// unexpected failures, or wrong failures under markers).
pub fn run_week1_checker_with_overrides(
    cfg: &Week1Config,
    overrides: &BTreeMap<String, CheckExecution>,
) -> Result<Week1Report, Week1Error> {
    let criteria_path = cfg.repo_root.join(CRITERIA_REL_PATH);
    let inventory = CriterionInventory::load_from_path(&criteria_path)
        .map_err(|err| Week1Error::CriteriaLoad(err.to_string()))?;

    let (integrity, integrity_exec) = run_integrity_checks(cfg, &inventory);

    let mut cases = Vec::with_capacity(inventory.criteria().len());
    let mut genuine_pass_count = 0usize;
    let mut expected_red_count = 0usize;
    let mut defect_count = 0usize;

    for row in inventory.criteria() {
        let key = row.criterion.as_str();
        let (subject_kind, outcome) = match &row.subject {
            Subject::Present { check } => {
                let exec = if let Some(ov) = overrides.get(key) {
                    ov.clone()
                } else if check.as_str() == WEEK1_INTEGRITY_CHECK_ID {
                    integrity_exec.clone()
                } else {
                    CheckExecution::fail(
                        1,
                        "CHECK-UNREGISTERED",
                        format!("present subject check `{check}` has no week-1 dispatcher"),
                    )
                };
                (
                    "present".to_string(),
                    evaluate_case(
                        EvalSubject::Present {
                            check: check.as_str(),
                        },
                        &exec,
                    ),
                )
            }
            Subject::Absent { marker } => {
                let outcome = if let Some(marker_row) = inventory.marker(marker) {
                    let exec = overrides.get(key).cloned().unwrap_or_else(|| {
                        CheckExecution::missing_capability(&marker_row.expected_failure)
                    });
                    evaluate_case(EvalSubject::Absent { marker: marker_row }, &exec)
                } else {
                    let exec = overrides.get(key).cloned().unwrap_or_else(|| {
                        CheckExecution::fail(
                            0,
                            "UNREGISTERED-MARKER",
                            format!("marker `{marker}` not found"),
                        )
                    });
                    evaluate_case(
                        EvalSubject::AbsentUnregistered {
                            marker_id: marker.as_str(),
                        },
                        &exec,
                    )
                };
                ("absent".to_string(), outcome)
            }
        };

        match &outcome {
            CaseOutcome::GenuinePass { .. } => genuine_pass_count += 1,
            CaseOutcome::ExpectedRed { .. } => expected_red_count += 1,
            CaseOutcome::Defect(_) => defect_count += 1,
        }

        cases.push(CaseResult {
            criterion: key.to_string(),
            milestone: row.milestone,
            kind: row.kind,
            subject_kind,
            outcome,
        });
    }

    let integrity_checks_all_ok = integrity.criteria_coverage_ok
        && integrity.obligations_ok
        && integrity.fixtures_ok
        && integrity.plan_check_ok
        && integrity.claim_lint_registered_under_bd_0021;

    let integrity_lane_green = defect_count == 0 && integrity_checks_all_ok;
    let criterion_lane_red_for_expected_only = defect_count == 0 && expected_red_count > 0;

    Ok(Week1Report {
        schema_version: REPORT_SCHEMA_VERSION,
        bead: "BD-0047.4".to_string(),
        runner: None,
        host_lane: HostLaneInfo::detect(),
        integrity_lane_green,
        criterion_lane_red_for_expected_only,
        denominator: cases.len(),
        genuine_pass_count,
        expected_red_count,
        defect_count,
        integrity,
        cases,
    })
}

/// Resolve the default JSON run-report path (`<CARGO_TARGET_DIR or target>/harness/week1_report.json`).
pub fn default_report_path(repo_root: &Path) -> PathBuf {
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .map(|p| {
            if p.is_absolute() {
                p
            } else {
                repo_root.join(p)
            }
        })
        .unwrap_or_else(|| repo_root.join("target"));
    target_dir.join(DEFAULT_REPORT_SUBPATH)
}

/// Serialize `report` to canonical pretty JSON, write it to `path`, and return
/// the lowercase hex SHA-256 digest of the written bytes.
pub fn write_report_json(report: &Week1Report, path: &Path) -> Result<String, Week1Error> {
    let mut json = serde_json::to_string_pretty(report)
        .map_err(|err| Week1Error::JsonSerialize(err.to_string()))?;
    json.push('\n');
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| Week1Error::Io {
            path: parent.display().to_string(),
            detail: err.to_string(),
        })?;
    }
    fs::write(path, json.as_bytes()).map_err(|err| Week1Error::Io {
        path: path.display().to_string(),
        detail: err.to_string(),
    })?;
    Ok(sha256_hex(json.as_bytes()))
}

// --- Real present-subject Week-0 archive capture check (for week1_genuine_pass_accepted) ---

#[derive(Deserialize)]
struct CaptureInventoryFile {
    inventory: CaptureInventoryHeader,
    #[serde(default)]
    target: Vec<CaptureTargetRow>,
}

#[derive(Deserialize)]
struct CaptureInventoryHeader {
    schema: String,
    digest: String,
}

#[derive(Deserialize)]
struct CaptureTargetRow {
    target_id: String,
}

#[derive(Deserialize)]
struct CaptureManifestRow {
    target_id: String,
    rel_path: String,
    sha256: String,
    bytes: u64,
}

/// Real present-subject check over a Week-0 archive fixture capture directory:
/// parses `inventory.toml` and `manifest.jsonl`, verifies every listed target has
/// a manifest row, re-hashes every captured blob with SHA-256, and checks exact
/// byte length. Executes real assertions (never a vacuous stub).
pub fn check_week0_archive_capture(capture_dir: &Path) -> CheckExecution {
    let mut rec = AssertionRecorder::new();

    let inv_path = capture_dir.join("inventory.toml");
    let inv_text = match fs::read_to_string(&inv_path) {
        Ok(text) => text,
        Err(err) => {
            rec.record_failure(
                "ARCHIVE-INVENTORY-READ",
                format!("{}: {err}", inv_path.display()),
            );
            return rec.finish();
        }
    };
    let inv: CaptureInventoryFile = match toml::from_str(&inv_text) {
        Ok(parsed) => parsed,
        Err(err) => {
            rec.record_failure("ARCHIVE-INVENTORY-PARSE", err.to_string());
            return rec.finish();
        }
    };

    rec.record_assert(
        !inv.inventory.schema.trim().is_empty(),
        "ARCHIVE-EMPTY-SCHEMA",
        "inventory.schema must be non-empty",
    );
    rec.record_assert(
        !inv.inventory.digest.trim().is_empty(),
        "ARCHIVE-EMPTY-DIGEST",
        "inventory.digest must be non-empty",
    );
    rec.record_assert(
        !inv.target.is_empty(),
        "ARCHIVE-EMPTY-TARGETS",
        "inventory must list at least one target",
    );

    let manifest_path = capture_dir.join("manifest.jsonl");
    let manifest_text = match fs::read_to_string(&manifest_path) {
        Ok(text) => text,
        Err(err) => {
            rec.record_failure(
                "ARCHIVE-MANIFEST-READ",
                format!("{}: {err}", manifest_path.display()),
            );
            return rec.finish();
        }
    };

    let mut manifest_rows = BTreeMap::new();
    for (idx, line) in manifest_text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let row: CaptureManifestRow = match serde_json::from_str(line) {
            Ok(r) => r,
            Err(err) => {
                rec.record_failure("ARCHIVE-MANIFEST-PARSE", format!("line {}: {err}", idx + 1));
                return rec.finish();
            }
        };
        let blob_path = capture_dir.join(&row.rel_path);
        let blob = match fs::read(&blob_path) {
            Ok(b) => b,
            Err(err) => {
                rec.record_failure(
                    "ARCHIVE-BLOB-READ",
                    format!("{}: {err}", blob_path.display()),
                );
                return rec.finish();
            }
        };
        rec.record_assert(
            blob.len() as u64 == row.bytes,
            "ARCHIVE-BLOB-LEN",
            format!(
                "target `{}` byte length mismatch: expected {}, got {}",
                row.target_id,
                row.bytes,
                blob.len()
            ),
        );
        let actual_sha = sha256_hex(&blob);
        rec.record_assert(
            actual_sha == row.sha256,
            "ARCHIVE-BLOB-SHA256",
            format!(
                "target `{}` sha256 mismatch: expected {}, got {actual_sha}",
                row.target_id, row.sha256
            ),
        );
        manifest_rows.insert(row.target_id.clone(), row);
    }

    for target in &inv.target {
        rec.record_assert(
            manifest_rows.contains_key(&target.target_id),
            "ARCHIVE-MISSING-MANIFEST-ROW",
            format!(
                "inventory target `{}` absent from manifest.jsonl",
                target.target_id
            ),
        );
    }

    rec.finish()
}

// --- Build-closure & module-isolation audit (for week1_no_cab_in_closure) ---

/// Result of auditing `frr-harness`'s Cargo metadata closure and `week1` module imports.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClosureAudit {
    pub closure_packages: BTreeSet<String>,
    pub forbidden_packages_found: Vec<String>,
    pub forbidden_module_refs_found: Vec<String>,
}

impl ClosureAudit {
    pub fn is_clean(&self) -> bool {
        self.forbidden_packages_found.is_empty() && self.forbidden_module_refs_found.is_empty()
    }
}

/// Inspect `cargo metadata --format-version 1 --offline` for `frr-harness`'s
/// transitive dependency closure and scan `week1` sources for any imports of
/// BD-0048 (`e2elog`) or BD-0049 (`runner`) modules.
pub fn audit_week1_closure(repo_root: &Path) -> Result<ClosureAudit, Week1Error> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let output = Command::new(&cargo)
        .current_dir(repo_root)
        .args(["metadata", "--format-version", "1", "--offline"])
        .output()
        .map_err(|err| Week1Error::CargoMetadata(format!("cannot run cargo metadata: {err}")))?;
    if !output.status.success() {
        return Err(Week1Error::CargoMetadata(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ));
    }

    let meta: Json = serde_json::from_slice(&output.stdout)
        .map_err(|err| Week1Error::CargoMetadata(format!("invalid metadata JSON: {err}")))?;

    let mut id_to_name: BTreeMap<String, String> = BTreeMap::new();
    let mut harness_id: Option<String> = None;
    for pkg in meta["packages"].as_array().into_iter().flatten() {
        let Some(id) = pkg["id"].as_str() else {
            continue;
        };
        let Some(name) = pkg["name"].as_str() else {
            continue;
        };
        id_to_name.insert(id.to_string(), name.to_string());
        if name == "frr-harness" {
            harness_id = Some(id.to_string());
        }
    }
    let root_id = harness_id.ok_or_else(|| {
        Week1Error::CargoMetadata("`frr-harness` not found in cargo metadata".to_string())
    })?;

    let mut adj: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for node in meta["resolve"]["nodes"].as_array().into_iter().flatten() {
        let Some(id) = node["id"].as_str() else {
            continue;
        };
        let deps: Vec<String> = node["deps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|d| d["pkg"].as_str().map(str::to_string))
            .collect();
        adj.insert(id.to_string(), deps);
    }

    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    visited.insert(root_id.clone());
    queue.push_back(root_id);

    let mut closure_packages = BTreeSet::new();
    while let Some(curr) = queue.pop_front() {
        if let Some(name) = id_to_name.get(&curr) {
            closure_packages.insert(name.clone());
        }
        for dep in adj.get(&curr).into_iter().flatten() {
            if visited.insert(dep.clone()) {
                queue.push_back(dep.clone());
            }
        }
    }

    let forbidden_packages_found: Vec<String> = FORBIDDEN_CLOSURE_CRATES
        .iter()
        .filter(|name| closure_packages.contains(**name))
        .map(|s| (*s).to_string())
        .collect();

    let mut forbidden_module_refs_found = Vec::new();
    for rel in [
        "crates/frr-harness/src/week1.rs",
        "crates/frr-harness/tests/week1.rs",
    ] {
        let path = repo_root.join(rel);
        let source = fs::read_to_string(&path).map_err(|err| Week1Error::Io {
            path: path.display().to_string(),
            detail: err.to_string(),
        })?;
        for hit in scan_forbidden_runner_imports(&source) {
            forbidden_module_refs_found.push(format!("{rel}:{hit}"));
        }
    }

    Ok(ClosureAudit {
        closure_packages,
        forbidden_packages_found,
        forbidden_module_refs_found,
    })
}

/// Scan non-comment, non-string-literal Rust code for module imports or path
/// references to BD-0048 (`e2elog`) or BD-0049 (`runner`) modules.
pub fn scan_forbidden_runner_imports(source: &str) -> Vec<String> {
    let mut hits = Vec::new();
    let forbidden_paths = [
        concat!("crate::", "e2elog"),
        concat!("frr_harness::", "e2elog"),
        concat!("super::", "e2elog"),
        concat!("crate::", "runner"),
        concat!("frr_harness::", "runner"),
        concat!("super::", "runner"),
    ];
    for (idx, raw_line) in source.lines().enumerate() {
        let stripped = strip_line_comment_and_strings(raw_line);
        for pat in forbidden_paths {
            if stripped.contains(pat) {
                hits.push(format!("line {} references `{pat}`", idx + 1));
            }
        }
    }
    hits
}

fn strip_line_comment_and_strings(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    let mut in_string = false;
    while i < chars.len() {
        if !in_string && chars[i] == '/' && chars.get(i + 1) == Some(&'/') {
            break;
        }
        if chars[i] == '"' {
            in_string = !in_string;
            out.push(' ');
            i += 1;
            continue;
        }
        if in_string {
            if chars[i] == '\\' && i + 1 < chars.len() {
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}
