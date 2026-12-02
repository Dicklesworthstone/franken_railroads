//! BD-0049: the §45.2 e2e runner contract that writes `plan.json` and `log.jsonl` for `e2e/*.sh`.
//!
//! Shares all record and plan schemas directly with [`crate::e2elog`] (BD-0048)
//! so the runner and validator obey a single definition. Every `e2e/*.sh`
//! script sources `e2e/lib/runner.sh` and invokes `frr-harness e2e <subcmd>`:
//! - `plan` binds the required steps, expected outcomes, fixture/secret metadata
//!   and byte budget in `plan.json` before any step executes;
//! - `cab-step` runs a Cab command as a child, captures exit code, PO-CAB-1
//!   envelope flags, refusal code, digests, wall duration and host allocation,
//!   enforces PO-CAB-4 (no exit 1) and declared assertions, and appends one
//!   `cab_step` (or `runner_fault` / `interruption`) record;
//! - `artifact-step` optionally runs a producer child (recording `child_exit`
//!   without filling Cab's `exit_code`), digests the declared object, checks its
//!   expected digest or predicate, and appends one `artifact_step` (or
//!   `runner_fault` / `interruption`) record;
//! - `skip` appends an explicit `skip` step record with a mandatory reason;
//! - `interrupt` records an `interruption` on abrupt termination without
//!   forging a terminal `summary`;
//! - `finish` marks remaining planned steps `unexecuted`, computes and appends
//!   the single `summary` record from the step records, writes the crash pack on
//!   failure, and validates the run through [`crate::e2elog::validate_run_dir`].
//!
//! Exit codes follow CV-4 (never `1`):
//! - `0`: validated summary met (`failed == 0`, `unexecuted == 0`, all required passed);
//! - `2`: valid log with any required step failed, skipped, or unexecuted;
//! - `3`: runner fault (`setup` / `launch` / `output`), interruption, or invalid log;
//! - `4`: CLI usage error.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
#[cfg(any(
    feature = "mut-run-continue-after-fail",
    feature = "mut-run-script-summary",
    feature = "mut-run-exit1-ok"
))]
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::e2elog::{
    AllocInfo, ArtifactStep, CabStep, Digest, DigestAlgorithm, EXIT_INVALID_OR_INCOMPLETE,
    EXIT_USAGE, EXIT_VALID_MET, EXIT_VALID_UNMET, EnvelopeFlags, FaultPhase, InterruptionRecord,
    LogBudget, LogRecord, Plan, PlannedStep, PlannedStepKind, ReplayRef, RunnerFault, StepVerdict,
    SummaryRecord, ValidationVerdict, is_valid_claim_type, is_valid_refusal_code, validate_run_dir,
};

/// Canonical runner identifier stamped into `plan.json` and `summary` (HYPOTHESIS).
pub const RUNNER_ID: &str = "frr-harness-e2e/1";

/// CV-4 exit code when all required steps pass and the log is valid.
pub const EXIT_OK: i32 = EXIT_VALID_MET;
/// CV-4 exit code when the log is valid but a required step failed, skipped, or was unexecuted.
pub const EXIT_UNMET: i32 = EXIT_VALID_UNMET;
/// CV-4 exit code for any runner fault, interruption, or invalid/incomplete log.
pub const EXIT_FAULT: i32 = EXIT_INVALID_OR_INCOMPLETE;
/// CLI usage error exit code (exit 1 is never emitted).
pub const EXIT_CLI_USAGE: i32 = EXIT_USAGE;

/// Default total per-run byte budget (1 MiB, MF-5).
pub const DEFAULT_BYTE_BUDGET: u64 = 1 << 20;
/// Default bytes reserved exclusively for the terminal `summary` record.
pub const DEFAULT_SUMMARY_RESERVE_BYTES: u64 = 4096;
/// Default bytes reserved exclusively for an `interruption` record.
pub const DEFAULT_INTERRUPTION_RESERVE_BYTES: u64 = 4096;
/// Truncation marker written when sampled diagnostic output reaches the byte cap.
pub const TRUNCATION_MARKER: &str = "\n[frr-harness] DIAGNOSTICS TRUNCATED: byte budget reached; summary and interruption reserves preserved\n";
/// Hard upper bound on a single Cab stdout envelope capture (4 MiB).
const MAX_ENVELOPE_BYTES: usize = 4 << 20;

/// Whether the §39.6 `mut-run-continue-after-fail` mutant is compiled in.
pub const MUT_RUN_CONTINUE_AFTER_FAIL_ENABLED: bool = cfg!(feature = "mut-run-continue-after-fail");
/// Whether the §39.6 `mut-run-script-summary` mutant is compiled in.
pub const MUT_RUN_SCRIPT_SUMMARY_ENABLED: bool = cfg!(feature = "mut-run-script-summary");
/// Whether the §39.6 `mut-run-exit1-ok` mutant is compiled in.
pub const MUT_RUN_EXIT1_OK_ENABLED: bool = cfg!(feature = "mut-run-exit1-ok");

#[cfg(feature = "mut-run-continue-after-fail")]
static MUT_RUN_CONTINUE_AFTER_FAIL_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "mut-run-script-summary")]
static MUT_RUN_SCRIPT_SUMMARY_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "mut-run-exit1-ok")]
static MUT_RUN_EXIT1_OK_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);

/// Activation count for `mut-run-continue-after-fail` (§39.6).
pub fn mut_run_continue_after_fail_activations() -> u64 {
    #[cfg(feature = "mut-run-continue-after-fail")]
    {
        MUT_RUN_CONTINUE_AFTER_FAIL_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-run-continue-after-fail"))]
    {
        0
    }
}

/// Activation count for `mut-run-script-summary` (§39.6).
pub fn mut_run_script_summary_activations() -> u64 {
    #[cfg(feature = "mut-run-script-summary")]
    {
        MUT_RUN_SCRIPT_SUMMARY_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-run-script-summary"))]
    {
        0
    }
}

/// Activation count for `mut-run-exit1-ok` (§39.6).
pub fn mut_run_exit1_ok_activations() -> u64 {
    #[cfg(feature = "mut-run-exit1-ok")]
    {
        MUT_RUN_EXIT1_OK_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-run-exit1-ok"))]
    {
        0
    }
}

/// Help text for `frr-harness e2e`.
pub const E2E_CLI_HELP: &str = "\
frr-harness e2e — FrankenRailroads §45.2 e2e runner (BD-0049)

USAGE:
  frr-harness e2e plan <run_dir> --spec <spec.json | -> [--script <name>] [--run-id <id>]
  frr-harness e2e cab-step <run_dir> <step> -- <cmd> [args...]
  frr-harness e2e artifact-step <run_dir> <step> <object> <expected-digest|predicate> [-- <producer> [args...]]
  frr-harness e2e skip <run_dir> <step> <reason>
  frr-harness e2e interrupt <run_dir> <cause> [--step <step>] [--signal <sig>]
  frr-harness e2e finish <run_dir>
  frr-harness e2e check-manifest <manifest.json> <out_report.json>

EXIT CODES (CV-4; exit 1 is never emitted):
  0  All required steps passed and validated log is met
  2  Valid log, but a required step failed, skipped, or was unexecuted
  3  Runner fault (setup/launch/output), interruption, or invalid/incomplete log
  4  CLI usage error
";

/// Input plan specification accepted by `frr-harness e2e plan --spec` (HYPOTHESIS).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanSpec {
    #[serde(default)]
    pub run_id: Option<String>,
    #[serde(default)]
    pub script: Option<String>,
    pub bead: String,
    #[serde(default)]
    pub self_test: bool,
    #[serde(default)]
    pub frr_binary: Option<String>,
    #[serde(default)]
    pub secret_values: Vec<String>,
    #[serde(default)]
    pub byte_budget: Option<u64>,
    #[serde(default)]
    pub summary_reserve_bytes: Option<u64>,
    #[serde(default)]
    pub interruption_reserve_bytes: Option<u64>,
    #[serde(default)]
    pub plant: Option<String>,
    #[serde(default)]
    pub reruns: Option<String>,
    #[serde(default)]
    pub breakdown: Option<Value>,
    pub steps: Vec<PlannedStep>,
}

/// Internal runner bookkeeping persisted under `<run_dir>/runner_state.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct RunnerState {
    stopped: bool,
    interrupted: bool,
    finished: bool,
    has_runner_fault: bool,
    first_failing: Option<String>,
    last_completed_step: Option<String>,
    sampled_bytes_admitted: u64,
    truncated: bool,
    replay_refs: Vec<ReplayRef>,
}

/// Committed fixture-manifest format checked by `check-manifest` (used by `e2e/runner_contract.sh`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureDigestManifest {
    pub schema_version: u32,
    pub entries: Vec<FixtureDigestEntry>,
}

/// One file entry inside [`FixtureDigestManifest`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureDigestEntry {
    pub path: String,
    pub digest: String,
}

/// Outcome of a single runner operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepResult {
    pub exit_code: i32,
    pub stderr: String,
}

impl StepResult {
    fn ok(stderr: impl Into<String>) -> Self {
        Self {
            exit_code: EXIT_OK,
            stderr: stderr.into(),
        }
    }
    fn unmet(stderr: impl Into<String>) -> Self {
        Self {
            exit_code: EXIT_UNMET,
            stderr: stderr.into(),
        }
    }
    fn fault(stderr: impl Into<String>) -> Self {
        Self {
            exit_code: EXIT_FAULT,
            stderr: stderr.into(),
        }
    }
}

/// UTC timestamp `YYYY-MM-DDTHH:MM:SS.mmmZ` derived without external crates.
pub fn utc_now_iso() -> String {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let total_secs = dur.as_secs();
    let millis = dur.subsec_millis();
    let days = (total_secs / 86_400) as i64;
    let secs_of_day = total_secs % 86_400;
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;
    let second = secs_of_day % 60;

    // Howard Hinnant's civil_from_days algorithm (exact proleptic Gregorian calendar).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };

    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

/// Capture host CPU core count and 1-minute load average without `unsafe` (MF-4).
pub fn current_alloc() -> AllocInfo {
    let cores = std::thread::available_parallelism()
        .map(|n| u32::try_from(n.get()).unwrap_or(u32::MAX))
        .ok()
        .filter(|&c| c >= 1)
        .or(Some(1));
    let load1 = read_load1();
    AllocInfo {
        cores,
        load1,
        scheduled_cores: None,
        host_contended: None,
    }
}

fn read_load1() -> Option<f64> {
    if let Ok(proc_load) = fs::read_to_string("/proc/loadavg")
        && let Some(first) = proc_load.split_whitespace().next()
        && let Ok(val) = first.parse::<f64>()
        && val.is_finite()
        && val >= 0.0
    {
        return Some((val * 100.0).round() / 100.0);
    }
    if cfg!(target_os = "macos")
        && let Ok(out) = Command::new("/usr/sbin/sysctl")
            .args(["-n", "vm.loadavg"])
            .output()
        && out.status.success()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        for tok in text.split_whitespace() {
            if let Ok(val) = tok.parse::<f64>()
                && val.is_finite()
                && val >= 0.0
            {
                return Some((val * 100.0).round() / 100.0);
            }
        }
    }
    None
}

fn plan_path(run_dir: &Path) -> PathBuf {
    run_dir.join("plan.json")
}

fn log_path(run_dir: &Path) -> PathBuf {
    run_dir.join("log.jsonl")
}

fn state_path(run_dir: &Path) -> PathBuf {
    run_dir.join("runner_state.json")
}

fn load_plan(run_dir: &Path) -> Result<Plan, String> {
    let path = plan_path(run_dir);
    let raw =
        fs::read_to_string(&path).map_err(|e| format!("cannot read `{}`: {e}", path.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("malformed `{}`: {e}", path.display()))
}

fn load_state(run_dir: &Path) -> RunnerState {
    fs::read_to_string(state_path(run_dir))
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_state(run_dir: &Path, state: &RunnerState) -> Result<(), String> {
    let path = state_path(run_dir);
    let body =
        serde_json::to_string_pretty(state).map_err(|e| format!("serialize runner state: {e}"))?;
    fs::write(&path, format!("{body}\n")).map_err(|e| format!("write `{}`: {e}", path.display()))
}

fn build_budget(spec: &PlanSpec) -> Result<LogBudget, String> {
    let env_budget = env::var("E2E_BYTE_BUDGET")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(|s| {
            s.trim()
                .parse::<u64>()
                .map_err(|e| format!("invalid E2E_BYTE_BUDGET `{s}`: {e}"))
        })
        .transpose()?;
    let byte_budget = spec
        .byte_budget
        .or(env_budget)
        .unwrap_or(DEFAULT_BYTE_BUDGET);
    let summary_reserve = spec
        .summary_reserve_bytes
        .unwrap_or_else(|| DEFAULT_SUMMARY_RESERVE_BYTES.min(byte_budget / 3).max(512));
    let interruption_reserve = spec.interruption_reserve_bytes.unwrap_or_else(|| {
        DEFAULT_INTERRUPTION_RESERVE_BYTES
            .min(byte_budget / 3)
            .max(512)
    });
    if summary_reserve.saturating_add(interruption_reserve) > byte_budget {
        return Err(format!(
            "byte_budget ({byte_budget}) is smaller than summary_reserve ({summary_reserve}) + interruption_reserve ({interruption_reserve})"
        ));
    }
    Ok(LogBudget {
        byte_budget,
        bytes_used: Some(0),
        summary_reserve_bytes: summary_reserve,
        interruption_reserve_bytes: interruption_reserve,
        sampled_bytes_admitted: Some(0),
        truncated: Some(false),
    })
}

fn log_file_bytes(run_dir: &Path) -> u64 {
    fs::metadata(log_path(run_dir))
        .map(|m| m.len())
        .unwrap_or(0)
}

fn remaining_diag_budget(plan: &Plan, run_dir: &Path, state: &RunnerState) -> u64 {
    let Some(budget) = &plan.budget else {
        return u64::MAX;
    };
    let reserved = budget
        .summary_reserve_bytes
        .saturating_add(budget.interruption_reserve_bytes);
    let log_used = log_file_bytes(run_dir);
    let used_total = log_used.saturating_add(state.sampled_bytes_admitted);
    budget
        .byte_budget
        .saturating_sub(reserved)
        .saturating_sub(used_total)
}

fn append_record(run_dir: &Path, record: &LogRecord) -> Result<(), String> {
    let line = serde_json::to_string(record).map_err(|e| format!("serialize record: {e}"))?;
    let path = log_path(run_dir);
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("open `{}`: {e}", path.display()))?;
    file.write_all(line.as_bytes())
        .and_then(|()| file.write_all(b"\n"))
        .map_err(|e| format!("append `{}`: {e}", path.display()))
}

fn redact_secrets(mut text: String, secrets: &[String]) -> String {
    for secret in secrets {
        if !secret.is_empty() && text.contains(secret.as_str()) {
            text = text.replace(secret.as_str(), "[REDACTED]");
        }
    }
    text
}

/// Bind `plan.json` before executing any step (`e2e_plan`).
pub fn init_plan(
    run_dir: &Path,
    spec: PlanSpec,
    script_override: Option<&str>,
    run_id_override: Option<&str>,
) -> StepResult {
    if let Err(err) = fs::create_dir_all(run_dir) {
        return StepResult::fault(format!(
            "[e2e] setup fault: cannot create run dir `{}`: {err}\n",
            run_dir.display()
        ));
    }
    let path = plan_path(run_dir);
    if path.exists() {
        return StepResult::fault(format!(
            "[e2e] setup fault: `{}` already exists (a run may only be planned once)\n",
            path.display()
        ));
    }

    let run_id = run_id_override
        .map(str::to_owned)
        .or(spec.run_id.clone())
        .or_else(|| {
            run_dir
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
        })
        .unwrap_or_default();
    let script = script_override
        .map(str::to_owned)
        .or(spec.script.clone())
        .unwrap_or_default();
    if run_id.trim().is_empty() || script.trim().is_empty() || spec.bead.trim().is_empty() {
        return StepResult::fault(
            "[e2e] setup fault: plan requires non-empty `run_id`, `script`, and `bead`\n",
        );
    }
    if spec.steps.is_empty() {
        return StepResult::fault("[e2e] setup fault: plan must declare at least one step (V5)\n");
    }

    let budget = match build_budget(&spec) {
        Ok(b) => b,
        Err(err) => return StepResult::fault(format!("[e2e] setup fault: {err}\n")),
    };

    let mut seen_steps = BTreeSet::new();
    for step in &spec.steps {
        if step.step.trim().is_empty() {
            return StepResult::fault("[e2e] setup fault: planned step ID must be non-empty\n");
        }
        if !seen_steps.insert(step.step.as_str()) {
            return StepResult::fault(format!(
                "[e2e] setup fault: duplicate planned step ID `{}`\n",
                step.step
            ));
        }
        if let Some(pred) = &step.predicate
            && let Err(err) = parse_predicate(pred)
        {
            return StepResult::fault(format!(
                "[e2e] setup fault: step `{}` has invalid predicate `{pred}`: {err}\n",
                step.step
            ));
        }
        if let Some(expected_digest) = &step.expected_digest
            && let Err(err) = Digest::parse(expected_digest)
        {
            return StepResult::fault(format!(
                "[e2e] setup fault: step `{}` has invalid expected_digest `{expected_digest}`: {err}\n",
                step.step
            ));
        }
        if let Some(rc) = &step.expected_refusal
            && !is_valid_refusal_code(rc)
        {
            return StepResult::fault(format!(
                "[e2e] setup fault: step `{}` has invalid expected_refusal `{rc}`\n",
                step.step
            ));
        }
    }

    let env_plant = env::var("E2E_PLANT")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let plant = spec.plant.or(env_plant);

    let plan = Plan {
        run_id,
        script,
        bead: spec.bead,
        runner: Some(RUNNER_ID.to_owned()),
        self_test: spec.self_test,
        frr_binary: spec.frr_binary,
        secret_values: spec.secret_values,
        budget: Some(budget),
        plant,
        reruns: spec.reruns,
        breakdown: spec.breakdown,
        steps: spec.steps,
    };

    let json_text = match serde_json::to_string_pretty(&plan) {
        Ok(s) => format!("{s}\n"),
        Err(err) => {
            return StepResult::fault(format!("[e2e] setup fault: serialize plan.json: {err}\n"));
        }
    };
    if let Err(err) = fs::write(&path, json_text) {
        return StepResult::fault(format!(
            "[e2e] setup fault: write `{}`: {err}\n",
            path.display()
        ));
    }
    if let Err(err) = save_state(run_dir, &RunnerState::default()) {
        return StepResult::fault(format!("[e2e] setup fault: {err}\n"));
    }
    StepResult::ok(format!(
        "[e2e] planned `{}` run `{}` ({} steps) in {}\n",
        plan.script,
        plan.run_id,
        plan.steps.len(),
        run_dir.display()
    ))
}

fn record_fault(
    run_dir: &Path,
    plan: &Plan,
    state: &mut RunnerState,
    step: &str,
    phase: FaultPhase,
    cause: &str,
) -> StepResult {
    let clean_cause = redact_secrets(cause.to_owned(), &plan.secret_values);
    let rec = LogRecord::RunnerFault(RunnerFault {
        ts_utc: utc_now_iso(),
        run_id: plan.run_id.clone(),
        script: plan.script.clone(),
        step: step.to_owned(),
        cause: clean_cause.clone(),
        phase,
    });
    if let Err(err) = append_record(run_dir, &rec) {
        return StepResult::fault(format!("[e2e] failed to append runner_fault: {err}\n"));
    }
    state.has_runner_fault = true;
    state.last_completed_step = Some(step.to_owned());
    if state.first_failing.is_none() {
        state.first_failing = Some(step.to_owned());
    }
    let _ = write_crash_pack(run_dir, plan, step, &rec);
    state.stopped = true;
    let _ = save_state(run_dir, state);
    StepResult::fault(format!(
        "[e2e] step `{step}` runner_fault ({phase:?}): {clean_cause}\n"
    ))
}

fn record_interruption_internal(
    run_dir: &Path,
    plan: &Plan,
    state: &mut RunnerState,
    step: Option<&str>,
    signal: Option<String>,
    cause: &str,
) -> StepResult {
    let clean_cause = redact_secrets(cause.to_owned(), &plan.secret_values);
    let budget = plan.budget.as_ref().map(|b| LogBudget {
        byte_budget: b.byte_budget,
        bytes_used: Some(log_file_bytes(run_dir).saturating_add(state.sampled_bytes_admitted)),
        summary_reserve_bytes: b.summary_reserve_bytes,
        interruption_reserve_bytes: b.interruption_reserve_bytes,
        sampled_bytes_admitted: Some(state.sampled_bytes_admitted),
        truncated: Some(state.truncated),
    });
    let rec = LogRecord::Interruption(InterruptionRecord {
        ts_utc: utc_now_iso(),
        run_id: plan.run_id.clone(),
        script: plan.script.clone(),
        step: step.map(str::to_owned),
        cause: clean_cause.clone(),
        last_step: state.last_completed_step.clone(),
        signal,
        budget,
    });
    if let Err(err) = append_record(run_dir, &rec) {
        return StepResult::fault(format!("[e2e] failed to append interruption: {err}\n"));
    }
    state.interrupted = true;
    state.stopped = true;
    let _ = save_state(run_dir, state);
    StepResult::fault(format!("[e2e] interrupted: {clean_cause}\n"))
}

/// Record an explicit interruption (for EXIT/signal traps or abrupt child loss).
pub fn record_interruption(
    run_dir: &Path,
    cause: &str,
    step: Option<&str>,
    signal: Option<&str>,
) -> StepResult {
    let plan = match load_plan(run_dir) {
        Ok(p) => p,
        Err(err) => return StepResult::fault(format!("[e2e] interrupt setup fault: {err}\n")),
    };
    let mut state = load_state(run_dir);
    if state.finished || state.interrupted {
        return StepResult::fault("[e2e] run already terminated\n");
    }
    record_interruption_internal(
        run_dir,
        &plan,
        &mut state,
        step,
        signal.map(str::to_owned),
        cause,
    )
}

fn find_planned_step<'a>(plan: &'a Plan, step_id: &str) -> Option<&'a PlannedStep> {
    plan.steps.iter().find(|s| s.step == step_id)
}

fn extract_cab_verb(argv: &[String]) -> String {
    if argv.len() <= 1 {
        return "bare".to_owned();
    }
    for arg in &argv[1..] {
        if !arg.starts_with('-') && !arg.is_empty() {
            return arg.clone();
        }
    }
    "bare".to_owned()
}

fn argv_digest(argv: &[String]) -> String {
    let canonical = serde_json::to_vec(argv).unwrap_or_default();
    Digest::blake3_bytes(&canonical).as_str().to_owned()
}

struct ChildCapture {
    status: std::process::ExitStatus,
    stdout: Vec<u8>,
    diag_admitted: u64,
    diag_truncated: bool,
}

fn run_child_bounded(
    program: &str,
    args: &[String],
    cwd: &Path,
    diag_path: &Path,
    diag_budget: u64,
    capture_stdout_for_envelope: bool,
) -> Result<ChildCapture, io::Error> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn()?;

    let mut stdout_pipe = child.stdout.take();
    let mut stderr_pipe = child.stderr.take();

    let diag_dir = diag_path.parent();
    if let Some(parent) = diag_dir {
        let _ = fs::create_dir_all(parent);
    }

    // Drain stdout and stderr concurrently on scoped threads so neither pipe
    // can deadlock a noisy child.
    let mut captured_stdout = Vec::new();
    let mut diag_admitted = 0u64;
    let mut diag_truncated = false;

    std::thread::scope(|scope| {
        let stdout_handle = scope.spawn(|| -> (Vec<u8>, u64, bool) {
            let Some(mut reader) = stdout_pipe.take() else {
                return (Vec::new(), 0, false);
            };
            if capture_stdout_for_envelope {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 8192];
                let mut overflowed = false;
                while let Ok(n) = reader.read(&mut chunk) {
                    if n == 0 {
                        break;
                    }
                    let room = MAX_ENVELOPE_BYTES.saturating_sub(buf.len());
                    if room > 0 {
                        let take = room.min(n);
                        buf.extend_from_slice(&chunk[..take]);
                    }
                    if n > room {
                        overflowed = true;
                    }
                }
                (buf, 0, overflowed)
            } else {
                let mut admitted = 0u64;
                let mut truncated = false;
                let mut buf = Vec::new();
                let mut chunk = [0u8; 8192];
                let cap = diag_budget.min(usize::MAX as u64) as usize;
                while let Ok(n) = reader.read(&mut chunk) {
                    if n == 0 {
                        break;
                    }
                    let room = cap.saturating_sub(buf.len());
                    if room > 0 {
                        let take = room.min(n);
                        buf.extend_from_slice(&chunk[..take]);
                        admitted = admitted.saturating_add(take as u64);
                    }
                    if n > room {
                        truncated = true;
                    }
                }
                (buf, admitted, truncated)
            }
        });

        let stderr_handle = scope.spawn(|| -> (Vec<u8>, u64, bool) {
            let Some(mut reader) = stderr_pipe.take() else {
                return (Vec::new(), 0, false);
            };
            let mut admitted = 0u64;
            let mut truncated = false;
            let mut buf = Vec::new();
            let mut chunk = [0u8; 8192];
            let cap = diag_budget.min(usize::MAX as u64) as usize;
            while let Ok(n) = reader.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                let room = cap.saturating_sub(buf.len());
                if room > 0 {
                    let take = room.min(n);
                    buf.extend_from_slice(&chunk[..take]);
                    admitted = admitted.saturating_add(take as u64);
                }
                if n > room {
                    truncated = true;
                }
            }
            (buf, admitted, truncated)
        });

        let (out_buf, out_diag, out_trunc) = stdout_handle.join().unwrap_or_default();
        let (err_buf, err_diag, err_trunc) = stderr_handle.join().unwrap_or_default();

        let marker = TRUNCATION_MARKER.as_bytes();
        let cap = diag_budget.min(usize::MAX as u64) as usize;
        if capture_stdout_for_envelope {
            captured_stdout = out_buf;
            diag_truncated = err_trunc || out_trunc;
            let body = if err_trunc && cap >= marker.len() {
                &err_buf[..err_buf.len().min(cap - marker.len())]
            } else {
                &err_buf[..err_buf.len().min(cap)]
            };
            diag_admitted = (body.len() + if err_trunc { marker.len() } else { 0 }) as u64;
            let _ = err_diag;
            if let Ok(mut f) = File::create(diag_path) {
                let _ = f.write_all(body);
                if err_trunc {
                    let _ = f.write_all(marker);
                }
            }
        } else {
            // Combine bounded stdout+stderr diagnostics within diag_budget.
            let mut combined = Vec::new();
            let take_out = cap.min(out_buf.len());
            combined.extend_from_slice(&out_buf[..take_out]);
            let rem = cap.saturating_sub(combined.len());
            let take_err = rem.min(err_buf.len());
            combined.extend_from_slice(&err_buf[..take_err]);
            let trunc =
                out_trunc || err_trunc || take_out < out_buf.len() || take_err < err_buf.len();
            if trunc && cap >= marker.len() {
                combined.truncate(cap - marker.len());
            }
            diag_admitted = (combined.len() + if trunc { marker.len() } else { 0 }) as u64;
            diag_truncated = trunc;
            let _ = out_diag;
            let _ = err_diag;
            if let Ok(mut f) = File::create(diag_path) {
                let _ = f.write_all(&combined);
                if trunc {
                    let _ = f.write_all(marker);
                }
            }
        }
    });

    let status = child.wait()?;
    Ok(ChildCapture {
        status,
        stdout: captured_stdout,
        diag_admitted,
        diag_truncated,
    })
}

fn termination_signal(status: std::process::ExitStatus) -> Option<i32> {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status.signal()
    }
    #[cfg(not(unix))]
    {
        let _ = status;
        None
    }
}

/// Execute one Cab step (`e2e_cab_step <step> -- <cmd> [args...]`).
pub fn run_cab_step(run_dir: &Path, step_id: &str, argv: &[String]) -> StepResult {
    let plan = match load_plan(run_dir) {
        Ok(p) => p,
        Err(err) => return StepResult::fault(format!("[e2e] setup fault: {err}\n")),
    };
    let mut state = load_state(run_dir);
    if state.stopped || state.interrupted || state.finished {
        return StepResult::unmet(format!(
            "[e2e] step `{step_id}` skipped because run already stopped\n"
        ));
    }
    let Some(planned) = find_planned_step(&plan, step_id).cloned() else {
        return record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Setup,
            &format!("step `{step_id}` is not declared in plan.json"),
        );
    };
    if planned.kind == Some(PlannedStepKind::ArtifactStep) {
        return record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Setup,
            &format!("step `{step_id}` is planned as artifact_step, not cab_step"),
        );
    }
    if argv.is_empty() {
        return record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Setup,
            "e2e_cab_step requires a command after `--`",
        );
    }

    let step_dir = run_dir.join("steps").join(step_id);
    let _ = fs::create_dir_all(&step_dir);
    let diag_path = step_dir.join("stderr.diag");
    let diag_budget = remaining_diag_budget(&plan, run_dir, &state);

    let verb = extract_cab_verb(argv);
    let arg_dig = argv_digest(argv);
    let req_payload = json!({ "step": step_id, "verb": verb, "argv_digest": arg_dig });
    let input_dig = Digest::blake3_bytes(req_payload.to_string().as_bytes())
        .as_str()
        .to_owned();

    let started = Instant::now();
    let capture =
        match run_child_bounded(&argv[0], &argv[1..], run_dir, &diag_path, diag_budget, true) {
            Ok(c) => c,
            Err(err) => {
                return record_fault(
                    run_dir,
                    &plan,
                    &mut state,
                    step_id,
                    FaultPhase::Launch,
                    &format!("failed to launch `{}`: {err}", argv[0]),
                );
            }
        };
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);

    state.sampled_bytes_admitted = state
        .sampled_bytes_admitted
        .saturating_add(capture.diag_admitted);
    if capture.diag_truncated {
        state.truncated = true;
    }

    let Some(raw_exit_code) = capture.status.code() else {
        let sig = termination_signal(capture.status)
            .map(|s| format!("SIG{s}"))
            .unwrap_or_else(|| "SIGNAL".to_owned());
        return record_interruption_internal(
            run_dir,
            &plan,
            &mut state,
            Some(step_id),
            Some(sig.clone()),
            &format!(
                "child `{}` terminated by {sig} during step `{step_id}`",
                argv[0]
            ),
        );
    };

    let _ = fs::write(step_dir.join("envelope.json"), &capture.stdout);
    let output_dig = Digest::blake3_bytes(&capture.stdout).as_str().to_owned();

    let env_value: Value = match serde_json::from_slice(&capture.stdout) {
        Ok(v) => v,
        Err(err) => {
            return record_fault(
                run_dir,
                &plan,
                &mut state,
                step_id,
                FaultPhase::Output,
                &format!("Cab stdout is not valid JSON envelope: {err}"),
            );
        }
    };
    let Some(env_obj) = env_value.as_object() else {
        return record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Output,
            "Cab envelope must be a JSON object",
        );
    };

    let Some(flags_val) = env_obj.get("flags") else {
        return record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Output,
            "Cab envelope is missing required PO-CAB-1 `flags` object",
        );
    };
    let flags: EnvelopeFlags = match serde_json::from_value(flags_val.clone()) {
        Ok(f) => f,
        Err(err) => {
            return record_fault(
                run_dir,
                &plan,
                &mut state,
                step_id,
                FaultPhase::Output,
                &format!("malformed PO-CAB-1 `flags` object: {err}"),
            );
        }
    };

    let observed_refusal = match extract_envelope_refusal(env_obj) {
        Ok(r) => r,
        Err(err) => {
            return record_fault(
                run_dir,
                &plan,
                &mut state,
                step_id,
                FaultPhase::Output,
                &err,
            );
        }
    };
    let world_digest = match extract_optional_digest(env_obj, "world_digest") {
        Ok(d) => d,
        Err(err) => {
            return record_fault(
                run_dir,
                &plan,
                &mut state,
                step_id,
                FaultPhase::Output,
                &err,
            );
        }
    };
    let artifact_digest = match extract_optional_digest(env_obj, "artifact_digest") {
        Ok(d) => d,
        Err(err) => {
            return record_fault(
                run_dir,
                &plan,
                &mut state,
                step_id,
                FaultPhase::Output,
                &err,
            );
        }
    };
    let claim_type = match env_obj.get("claim_type") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if is_valid_claim_type(s) => Some(s.clone()),
        Some(other) => {
            return record_fault(
                run_dir,
                &plan,
                &mut state,
                step_id,
                FaultPhase::Output,
                &format!("invalid envelope `claim_type`: {other}"),
            );
        }
    };
    let reality = match env_obj.get("reality") {
        None | Some(Value::Null) => "no-claim".to_owned(),
        Some(Value::String(s)) if !s.trim().is_empty() => s.clone(),
        Some(other) => {
            return record_fault(
                run_dir,
                &plan,
                &mut state,
                step_id,
                FaultPhase::Output,
                &format!("invalid envelope `reality`: {other}"),
            );
        }
    };

    let anchor_before = env_obj
        .get("anchor_before")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let anchor_after = env_obj
        .get("anchor_after")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let receipt_refs = env_obj.get("receipt_refs").and_then(|v| {
        v.as_array().map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect::<Vec<_>>()
        })
    });
    if planned.stateful
        && (anchor_before.as_deref().is_none_or(|s| s.trim().is_empty())
            || anchor_after.as_deref().is_none_or(|s| s.trim().is_empty())
            || receipt_refs.is_none())
    {
        return record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Output,
            "stateful Cab step envelope missing anchor_before, anchor_after, or receipt_refs",
        );
    }

    if let Some(refs_val) = env_obj.get("replay_refs")
        && let Ok(parsed_refs) = serde_json::from_value::<Vec<ReplayRef>>(refs_val.clone())
    {
        state.replay_refs.extend(parsed_refs);
    }

    let expected_exit = planned.expected_exit.unwrap_or(0);
    let mut fail_reasons = Vec::new();
    let logged_exit_code = if raw_exit_code == 1 {
        #[cfg(feature = "mut-run-exit1-ok")]
        {
            MUT_RUN_EXIT1_OK_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "MUTANT_ACTIVATED: mut-run-exit1-ok (accepting Cab exit_code=1 as pass on step `{step_id}`)"
            );
            if expected_exit == 1 { 0 } else { expected_exit }
        }
        #[cfg(not(feature = "mut-run-exit1-ok"))]
        {
            fail_reasons.push("Cab exited with code 1 (forbidden by PO-CAB-4)".to_owned());
            raw_exit_code
        }
    } else {
        raw_exit_code
    };

    if logged_exit_code != expected_exit {
        fail_reasons.push(format!(
            "exit_code {logged_exit_code} != expected {expected_exit}"
        ));
    }
    if observed_refusal.as_deref() != planned.expected_refusal.as_deref() {
        fail_reasons.push(format!(
            "refusal_code {:?} != expected {:?}",
            observed_refusal, planned.expected_refusal
        ));
    }
    if let Some(pred) = &planned.predicate {
        match evaluate_predicate(&env_value, pred) {
            Ok(true) => {}
            Ok(false) => fail_reasons.push(format!("assertion `{pred}` evaluated to false")),
            Err(err) => fail_reasons.push(format!("assertion `{pred}` failed: {err}")),
        }
    }

    let verdict = if fail_reasons.is_empty() {
        StepVerdict::Pass
    } else {
        StepVerdict::Fail
    };

    let rec = LogRecord::CabStep(CabStep {
        ts_utc: utc_now_iso(),
        run_id: plan.run_id.clone(),
        script: plan.script.clone(),
        step: step_id.to_owned(),
        verb,
        argv_digest: arg_dig,
        world_digest,
        artifact_digest,
        input_digest: Some(input_dig),
        output_digest: Some(output_dig),
        exit_code: Some(logged_exit_code),
        refusal_code: observed_refusal,
        flags: Some(flags),
        duration_ms,
        alloc: current_alloc(),
        claim_type,
        reality,
        verdict,
        reason: None,
        anchor_before,
        anchor_after,
        receipt_refs,
    });

    if let Err(err) = append_record(run_dir, &rec) {
        return StepResult::fault(format!("[e2e] failed to append cab_step: {err}\n"));
    }
    state.last_completed_step = Some(step_id.to_owned());

    if verdict == StepVerdict::Fail {
        if state.first_failing.is_none() {
            state.first_failing = Some(step_id.to_owned());
        }
        let _ = write_crash_pack(run_dir, &plan, step_id, &rec);
        let msg = redact_secrets(fail_reasons.join("; "), &plan.secret_values);

        #[cfg(feature = "mut-run-continue-after-fail")]
        {
            MUT_RUN_CONTINUE_AFTER_FAIL_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "MUTANT_ACTIVATED: mut-run-continue-after-fail (continuing past failed cab_step `{step_id}`: {msg})"
            );
            let _ = save_state(run_dir, &state);
            return StepResult::ok(format!(
                "[e2e] step `{step_id}` FAILED ({msg}) [mut-run-continue-after-fail]\n"
            ));
        }

        #[cfg(not(feature = "mut-run-continue-after-fail"))]
        {
            state.stopped = true;
            let _ = save_state(run_dir, &state);
            let exit = if logged_exit_code == 1 {
                EXIT_FAULT
            } else {
                EXIT_UNMET
            };
            return StepResult {
                exit_code: exit,
                stderr: format!("[e2e] step `{step_id}` FAILED: {msg}\n"),
            };
        }
    }

    let _ = save_state(run_dir, &state);
    StepResult::ok(format!("[e2e] step `{step_id}` PASS\n"))
}

fn extract_envelope_refusal(obj: &Map<String, Value>) -> Result<Option<String>, String> {
    let raw = match obj.get("refusal_code") {
        Some(Value::String(s)) => Some(s.as_str()),
        Some(Value::Null) | None => obj
            .get("refusal")
            .and_then(Value::as_object)
            .and_then(|r| r.get("code"))
            .and_then(Value::as_str),
        Some(other) => {
            return Err(format!("invalid envelope `refusal_code`: {other}"));
        }
    };
    if let Some(code) = raw {
        if !is_valid_refusal_code(code) {
            return Err(format!(
                "malformed envelope refusal_code `{code}` (expected RC-NNN)"
            ));
        }
        Ok(Some(code.to_owned()))
    } else {
        Ok(None)
    }
}

fn extract_optional_digest(
    obj: &Map<String, Value>,
    field: &str,
) -> Result<Option<String>, String> {
    match obj.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => {
            Digest::parse(s).map_err(|e| format!("invalid envelope `{field}`: {e}"))?;
            Ok(Some(s.clone()))
        }
        Some(other) => Err(format!("invalid envelope `{field}`: {other}")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FileFingerprint {
    size: u64,
    #[cfg(unix)]
    ino: u64,
    #[cfg(unix)]
    mtime: i64,
    #[cfg(unix)]
    mtime_nsec: i64,
    #[cfg(unix)]
    ctime: i64,
    #[cfg(unix)]
    ctime_nsec: i64,
    #[cfg(not(unix))]
    modified: Option<SystemTime>,
}

fn file_fingerprint(path: &Path) -> Option<FileFingerprint> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some(FileFingerprint {
            size: meta.size(),
            ino: meta.ino(),
            mtime: meta.mtime(),
            mtime_nsec: meta.mtime_nsec(),
            ctime: meta.ctime(),
            ctime_nsec: meta.ctime_nsec(),
        })
    }
    #[cfg(not(unix))]
    {
        Some(FileFingerprint {
            size: meta.len(),
            modified: meta.modified().ok(),
        })
    }
}

/// Execute one artifact step (`e2e_artifact_step <step> <object> <expected-digest|predicate> [-- <producer>...]`).
pub fn run_artifact_step(
    run_dir: &Path,
    step_id: &str,
    object_arg: &str,
    expectation_arg: &str,
    producer: &[String],
) -> StepResult {
    let plan = match load_plan(run_dir) {
        Ok(p) => p,
        Err(err) => return StepResult::fault(format!("[e2e] setup fault: {err}\n")),
    };
    let mut state = load_state(run_dir);
    if state.stopped || state.interrupted || state.finished {
        return StepResult::unmet(format!(
            "[e2e] step `{step_id}` skipped because run already stopped\n"
        ));
    }
    let Some(planned) = find_planned_step(&plan, step_id).cloned() else {
        return record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Setup,
            &format!("step `{step_id}` is not declared in plan.json"),
        );
    };
    if planned.kind == Some(PlannedStepKind::CabStep) {
        return record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Setup,
            &format!("step `{step_id}` is planned as cab_step, not artifact_step"),
        );
    }

    let step_dir = run_dir.join("steps").join(step_id);
    let _ = fs::create_dir_all(&step_dir);
    let diag_path = step_dir.join("producer.diag");
    let diag_budget = remaining_diag_budget(&plan, run_dir, &state);

    let obj_path = if Path::new(object_arg).is_absolute() {
        PathBuf::from(object_arg)
    } else {
        run_dir.join(object_arg)
    };

    let pre_fp = if !producer.is_empty() {
        file_fingerprint(&obj_path)
    } else {
        None
    };

    let started = Instant::now();
    let mut child_exit: Option<i32> = None;

    if !producer.is_empty() {
        let capture = match run_child_bounded(
            &producer[0],
            &producer[1..],
            run_dir,
            &diag_path,
            diag_budget,
            false,
        ) {
            Ok(c) => c,
            Err(err) => {
                return record_fault(
                    run_dir,
                    &plan,
                    &mut state,
                    step_id,
                    FaultPhase::Launch,
                    &format!("failed to launch producer `{}`: {err}", producer[0]),
                );
            }
        };
        state.sampled_bytes_admitted = state
            .sampled_bytes_admitted
            .saturating_add(capture.diag_admitted);
        if capture.diag_truncated {
            state.truncated = true;
        }
        let Some(code) = capture.status.code() else {
            let sig = termination_signal(capture.status)
                .map(|s| format!("SIG{s}"))
                .unwrap_or_else(|| "SIGNAL".to_owned());
            return record_interruption_internal(
                run_dir,
                &plan,
                &mut state,
                Some(step_id),
                Some(sig.clone()),
                &format!(
                    "producer `{}` terminated by {sig} during step `{step_id}`",
                    producer[0]
                ),
            );
        };
        child_exit = Some(code);
    }

    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);

    let post_fp = file_fingerprint(&obj_path);
    if post_fp.is_none() {
        return record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Output,
            &format!(
                "declared object `{}` was not produced (child_exit={child_exit:?})",
                obj_path.display()
            ),
        );
    }
    if !producer.is_empty() && pre_fp.is_some() && post_fp == pre_fp {
        return record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Output,
            &format!(
                "producer exited without writing declared object `{}` (stale pre-existing file unchanged, child_exit={child_exit:?})",
                obj_path.display()
            ),
        );
    }
    let raw_bytes = match fs::read(&obj_path) {
        Ok(b) => b,
        Err(err) => {
            return record_fault(
                run_dir,
                &plan,
                &mut state,
                step_id,
                FaultPhase::Output,
                &format!(
                    "cannot read declared object `{}`: {err}",
                    obj_path.display()
                ),
            );
        }
    };

    let expected_digest = planned.expected_digest.clone().or_else(|| {
        Digest::parse(expectation_arg)
            .ok()
            .map(|d| d.as_str().to_owned())
    });
    let predicate = planned.predicate.clone().or_else(|| {
        if expected_digest.is_some() {
            None
        } else {
            Some(expectation_arg.to_owned())
        }
    });

    let algo = expected_digest
        .as_deref()
        .and_then(|raw| Digest::parse(raw).ok())
        .map(|d| d.algorithm())
        .unwrap_or(DigestAlgorithm::Blake3);
    let actual_digest = match algo {
        DigestAlgorithm::Blake3 => Digest::blake3_bytes(&raw_bytes),
        DigestAlgorithm::Sha256 => Digest::sha256_bytes(&raw_bytes),
    };

    let mut extra_fields = BTreeMap::new();
    let mut fail_reasons = Vec::new();

    if let Some(exp) = &expected_digest
        && actual_digest.as_str() != exp.as_str()
    {
        fail_reasons.push(format!(
            "digest `{}` != expected `{exp}`",
            actual_digest.as_str()
        ));
    }

    if let Some(pred) = &predicate {
        let ctx =
            match build_artifact_context(&obj_path, &raw_bytes, child_exit, actual_digest.as_str())
            {
                Ok(c) => c,
                Err(err) => {
                    return record_fault(
                        run_dir,
                        &plan,
                        &mut state,
                        step_id,
                        FaultPhase::Output,
                        &err,
                    );
                }
            };
        if let Some(map) = ctx.as_object() {
            for field in &planned.record {
                if let Some(val) = map.get(field) {
                    extra_fields.insert(field.clone(), val.clone());
                }
            }
        }
        match evaluate_predicate(&ctx, pred) {
            Ok(true) => {}
            Ok(false) => fail_reasons.push(format!("predicate `{pred}` evaluated to false")),
            Err(err) => fail_reasons.push(format!("predicate `{pred}` failed: {err}")),
        }
    }

    let verdict = if fail_reasons.is_empty() {
        StepVerdict::Pass
    } else {
        StepVerdict::Fail
    };

    let rec = LogRecord::ArtifactStep(ArtifactStep {
        ts_utc: utc_now_iso(),
        run_id: plan.run_id.clone(),
        script: plan.script.clone(),
        step: step_id.to_owned(),
        object: object_arg.to_owned(),
        digest: Some(actual_digest.as_str().to_owned()),
        verdict,
        duration_ms,
        alloc: Some(current_alloc()),
        predicate,
        child_exit,
        reason: None,
        verb: None,
        argv_digest: None,
        world_digest: None,
        artifact_digest: None,
        input_digest: None,
        output_digest: None,
        exit_code: None,
        refusal_code: None,
        flags: None,
        claim_type: None,
        reality: None,
        extra_fields,
    });

    if let Err(err) = append_record(run_dir, &rec) {
        return StepResult::fault(format!("[e2e] failed to append artifact_step: {err}\n"));
    }
    state.last_completed_step = Some(step_id.to_owned());

    if verdict == StepVerdict::Fail {
        if state.first_failing.is_none() {
            state.first_failing = Some(step_id.to_owned());
        }
        let _ = write_crash_pack(run_dir, &plan, step_id, &rec);
        let msg = redact_secrets(fail_reasons.join("; "), &plan.secret_values);

        #[cfg(feature = "mut-run-continue-after-fail")]
        {
            MUT_RUN_CONTINUE_AFTER_FAIL_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "MUTANT_ACTIVATED: mut-run-continue-after-fail (continuing past failed artifact_step `{step_id}`: {msg})"
            );
            let _ = save_state(run_dir, &state);
            return StepResult::ok(format!(
                "[e2e] step `{step_id}` FAILED ({msg}) [mut-run-continue-after-fail]\n"
            ));
        }

        #[cfg(not(feature = "mut-run-continue-after-fail"))]
        {
            state.stopped = true;
            let _ = save_state(run_dir, &state);
            return StepResult::unmet(format!("[e2e] step `{step_id}` FAILED: {msg}\n"));
        }
    }

    let _ = save_state(run_dir, &state);
    StepResult::ok(format!("[e2e] step `{step_id}` PASS\n"))
}

fn build_artifact_context(
    obj_path: &Path,
    raw_bytes: &[u8],
    child_exit: Option<i32>,
    digest: &str,
) -> Result<Value, String> {
    let text = std::str::from_utf8(raw_bytes)
        .map_err(|e| format!("artifact `{}` is not valid UTF-8: {e}", obj_path.display()))?;
    let mut map: Map<String, Value> = match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(obj)) => obj,
        Ok(other) => {
            let mut m = Map::new();
            m.insert("value".to_owned(), other);
            m
        }
        Err(_) => {
            let mut recs = Vec::new();
            for (idx, line) in text.lines().enumerate() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let parsed: Value = serde_json::from_str(trimmed).map_err(|e| {
                    format!(
                        "artifact `{}` line {} is neither JSON nor JSON Lines: {e}",
                        obj_path.display(),
                        idx + 1
                    )
                })?;
                recs.push(parsed);
            }
            if !recs.is_empty()
                && recs
                    .iter()
                    .all(|r| r.as_object().is_some_and(|o| o.contains_key("tag")))
            {
                let sub_dir = obj_path.parent().unwrap_or_else(|| Path::new("."));
                let report = validate_run_dir(sub_dir);
                let sub_plan: Value = fs::read_to_string(sub_dir.join("plan.json"))
                    .ok()
                    .and_then(|s| serde_json::from_str(&s).ok())
                    .unwrap_or(Value::Null);
                let mut summary = Value::Null;
                let mut steps_map = Map::new();
                let mut faults = 0u64;
                for rec in &recs {
                    if let Some(obj) = rec.as_object() {
                        match obj.get("tag").and_then(Value::as_str) {
                            Some("summary") => summary = rec.clone(),
                            Some("runner_fault") => {
                                faults += 1;
                                if let Some(s) = obj.get("step").and_then(Value::as_str) {
                                    steps_map.insert(s.to_owned(), rec.clone());
                                }
                            }
                            Some("cab_step" | "artifact_step") => {
                                if let Some(s) = obj.get("step").and_then(Value::as_str) {
                                    steps_map.insert(s.to_owned(), rec.clone());
                                }
                            }
                            _ => {}
                        }
                    }
                }
                let validator_val = serde_json::to_value(&report.verdict).unwrap_or(Value::Null);
                let mut m = Map::new();
                m.insert("records".to_owned(), json!(recs.len()));
                m.insert("summary".to_owned(), summary);
                m.insert("plan".to_owned(), sub_plan);
                m.insert("faults".to_owned(), json!(faults));
                m.insert("steps".to_owned(), Value::Object(steps_map));
                m.insert("validator".to_owned(), validator_val);
                m
            } else {
                let mut m = Map::new();
                m.insert("lines".to_owned(), Value::Array(recs));
                m
            }
        }
    };
    map.insert("child_exit".to_owned(), json!(child_exit));
    map.insert("digest".to_owned(), json!(digest));
    Ok(Value::Object(map))
}

/// Record an explicit skip (`e2e_skip <step> <reason>`). Never counted as a pass.
pub fn run_skip_step(run_dir: &Path, step_id: &str, reason: &str) -> StepResult {
    let plan = match load_plan(run_dir) {
        Ok(p) => p,
        Err(err) => return StepResult::fault(format!("[e2e] setup fault: {err}\n")),
    };
    let mut state = load_state(run_dir);
    if state.stopped || state.interrupted || state.finished {
        return StepResult::unmet(format!(
            "[e2e] step `{step_id}` not skipped because run already stopped\n"
        ));
    }
    let Some(planned) = find_planned_step(&plan, step_id).cloned() else {
        return record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Setup,
            &format!("step `{step_id}` is not declared in plan.json"),
        );
    };
    if reason.trim().is_empty() {
        return record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Setup,
            "skip requires a non-empty reason (V7)",
        );
    }

    let rec = if planned.kind == Some(PlannedStepKind::CabStep) {
        LogRecord::CabStep(CabStep {
            ts_utc: utc_now_iso(),
            run_id: plan.run_id.clone(),
            script: plan.script.clone(),
            step: step_id.to_owned(),
            verb: "skipped".to_owned(),
            argv_digest: Digest::blake3_bytes(step_id.as_bytes()).as_str().to_owned(),
            world_digest: None,
            artifact_digest: None,
            input_digest: None,
            output_digest: None,
            exit_code: None,
            refusal_code: None,
            flags: None,
            duration_ms: 0,
            alloc: current_alloc(),
            claim_type: None,
            reality: "no-claim".to_owned(),
            verdict: StepVerdict::Skip,
            reason: Some(reason.to_owned()),
            anchor_before: None,
            anchor_after: None,
            receipt_refs: None,
        })
    } else {
        LogRecord::ArtifactStep(ArtifactStep {
            ts_utc: utc_now_iso(),
            run_id: plan.run_id.clone(),
            script: plan.script.clone(),
            step: step_id.to_owned(),
            object: planned.object.unwrap_or_else(|| step_id.to_owned()),
            digest: None,
            verdict: StepVerdict::Skip,
            duration_ms: 0,
            alloc: Some(current_alloc()),
            predicate: planned.predicate,
            child_exit: None,
            reason: Some(reason.to_owned()),
            verb: None,
            argv_digest: None,
            world_digest: None,
            artifact_digest: None,
            input_digest: None,
            output_digest: None,
            exit_code: None,
            refusal_code: None,
            flags: None,
            claim_type: None,
            reality: None,
            extra_fields: BTreeMap::new(),
        })
    };
    if let Err(err) = append_record(run_dir, &rec) {
        return StepResult::fault(format!("[e2e] failed to append skip record: {err}\n"));
    }
    state.last_completed_step = Some(step_id.to_owned());
    let _ = save_state(run_dir, &state);
    StepResult::ok(format!("[e2e] step `{step_id}` SKIP ({reason})\n"))
}

/// Finish the run: record remaining planned steps `unexecuted`, compute and
/// append the single `summary` record, validate via `e2elog::validate_run_dir`,
/// and return the CV-4 exit code (0, 2, or 3).
pub fn finish_run(run_dir: &Path) -> StepResult {
    let plan = match load_plan(run_dir) {
        Ok(p) => p,
        Err(err) => return StepResult::fault(format!("[e2e] finish setup fault: {err}\n")),
    };
    let mut state = load_state(run_dir);
    if state.interrupted {
        let report = validate_run_dir(run_dir);
        return StepResult {
            exit_code: EXIT_FAULT,
            stderr: format!("[e2e] finish: run was interrupted ({:?})\n", report.verdict),
        };
    }

    // Parse existing lines in log.jsonl to discover recorded steps & detect forged summaries.
    let existing_raw = fs::read_to_string(log_path(run_dir)).unwrap_or_default();
    let mut recorded_steps: BTreeMap<String, Value> = BTreeMap::new();
    let mut pre_existing_summary_count = 0usize;
    let mut has_interruption = false;

    for line in existing_raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(val) = serde_json::from_str::<Value>(trimmed)
            && let Some(obj) = val.as_object()
        {
            match obj.get("tag").and_then(Value::as_str) {
                Some("summary") => pre_existing_summary_count += 1,
                Some("interruption") => has_interruption = true,
                Some("cab_step" | "artifact_step" | "runner_fault") => {
                    if let Some(step) = obj.get("step").and_then(Value::as_str) {
                        recorded_steps.entry(step.to_owned()).or_insert(val);
                    }
                }
                _ => {}
            }
        }
    }

    if has_interruption {
        return StepResult::fault(
            "[e2e] finish: interruption record present; summary not inferred\n",
        );
    }

    if !state.finished {
        // Append unexecuted records for every planned step not yet logged.
        for planned in &plan.steps {
            if recorded_steps.contains_key(&planned.step) {
                continue;
            }
            let rec = build_unexecuted_record(&plan, planned);
            if let Err(err) = append_record(run_dir, &rec) {
                return StepResult::fault(format!(
                    "[e2e] finish: failed to append unexecuted step `{}`: {err}\n",
                    planned.step
                ));
            }
            if let Ok(val) = serde_json::to_value(&rec) {
                recorded_steps.insert(planned.step.clone(), val);
            }
        }

        // Write run_manifest.json referencing the bound plan and inputs.
        let manifest_name = "run_manifest.json";
        let manifest_body = json!({
            "run_id": plan.run_id,
            "script": plan.script,
            "bead": plan.bead,
            "runner": plan.runner,
            "plan": "plan.json",
            "plant": plan.plant,
            "self_test": plan.self_test,
        });
        let _ = fs::write(
            run_dir.join(manifest_name),
            format!(
                "{}\n",
                serde_json::to_string_pretty(&manifest_body).unwrap_or_default()
            ),
        );

        let skip_runner_summary = should_skip_runner_summary(pre_existing_summary_count);

        if !skip_runner_summary {
            let mut passed = 0u64;
            let mut failed = 0u64;
            let mut skipped = 0u64;
            let mut unexecuted = 0u64;
            let mut faults = 0u64;
            let mut first_failing: Option<String> = None;

            for planned in &plan.steps {
                if let Some(val) = recorded_steps.get(&planned.step) {
                    let tag = val.get("tag").and_then(Value::as_str);
                    if tag == Some("runner_fault") {
                        faults += 1;
                        failed += 1;
                        if first_failing.is_none() {
                            first_failing = Some(planned.step.clone());
                        }
                    } else {
                        match val.get("verdict").and_then(Value::as_str) {
                            Some("pass") => passed += 1,
                            Some("fail") => {
                                failed += 1;
                                if first_failing.is_none() {
                                    first_failing = Some(planned.step.clone());
                                }
                            }
                            Some("skip") => skipped += 1,
                            _ => unexecuted += 1,
                        }
                    }
                } else {
                    unexecuted += 1;
                }
            }

            let budget = plan.budget.as_ref().map(|b| LogBudget {
                byte_budget: b.byte_budget,
                bytes_used: Some(
                    log_file_bytes(run_dir).saturating_add(state.sampled_bytes_admitted),
                ),
                summary_reserve_bytes: b.summary_reserve_bytes,
                interruption_reserve_bytes: b.interruption_reserve_bytes,
                sampled_bytes_admitted: Some(state.sampled_bytes_admitted),
                truncated: Some(state.truncated),
            });

            let summary = LogRecord::Summary(SummaryRecord {
                ts_utc: utc_now_iso(),
                run_id: plan.run_id.clone(),
                script: plan.script.clone(),
                denominator: plan.steps.len() as u64,
                passed,
                failed,
                skipped,
                unexecuted,
                first_failing,
                run_manifest: Some(manifest_name.to_owned()),
                bead: plan.bead.clone(),
                replay_refs: state.replay_refs.clone(),
                faults: Some(faults),
                runner: plan.runner.clone(),
                plant: plan.plant.clone(),
                reruns: plan.reruns.clone(),
                budget,
                inventory_denominator: None,
            });
            if let Err(err) = append_record(run_dir, &summary) {
                return StepResult::fault(format!("[e2e] finish: append summary failed: {err}\n"));
            }
        }

        state.finished = true;
        let _ = save_state(run_dir, &state);
    }

    let report = validate_run_dir(run_dir);
    let any_runner_fault = state.has_runner_fault
        || report
            .records
            .iter()
            .any(|r| matches!(r, LogRecord::RunnerFault(_)));

    let exit_code = match &report.verdict {
        ValidationVerdict::Invalid { .. } | ValidationVerdict::Incomplete { .. } => EXIT_FAULT,
        ValidationVerdict::Valid { .. } if any_runner_fault => EXIT_FAULT,
        ValidationVerdict::Valid { met: true, .. } => EXIT_OK,
        ValidationVerdict::Valid { met: false, .. } => EXIT_UNMET,
    };

    let msg = match &report.verdict {
        ValidationVerdict::Valid { met, .. } => format!(
            "[e2e] finish `{}`: Valid (met={met}, faults={}, exit={exit_code})\n",
            plan.script, any_runner_fault
        ),
        ValidationVerdict::Invalid { first } => {
            format!("[e2e] finish `{}`: Invalid {first}\n", plan.script)
        }
        ValidationVerdict::Incomplete { last_step } => format!(
            "[e2e] finish `{}`: Incomplete (last_step={last_step:?})\n",
            plan.script
        ),
    };
    StepResult {
        exit_code,
        stderr: msg,
    }
}

fn should_skip_runner_summary(pre_existing_summary_count: usize) -> bool {
    #[cfg(feature = "mut-run-script-summary")]
    {
        if pre_existing_summary_count > 0 {
            MUT_RUN_SCRIPT_SUMMARY_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "MUTANT_ACTIVATED: mut-run-script-summary (accepting {pre_existing_summary_count} pre-existing script-written summary line(s) in log.jsonl)"
            );
            return true;
        }
        false
    }
    #[cfg(not(feature = "mut-run-script-summary"))]
    {
        let _ = pre_existing_summary_count;
        false
    }
}

fn build_unexecuted_record(plan: &Plan, planned: &PlannedStep) -> LogRecord {
    if planned.kind == Some(PlannedStepKind::CabStep) {
        let verb = planned
            .command
            .as_deref()
            .map(extract_cab_verb)
            .unwrap_or_else(|| planned.step.clone());
        let dig = planned
            .command
            .as_deref()
            .map(argv_digest)
            .unwrap_or_else(|| {
                Digest::blake3_bytes(planned.step.as_bytes())
                    .as_str()
                    .to_owned()
            });
        LogRecord::CabStep(CabStep {
            ts_utc: utc_now_iso(),
            run_id: plan.run_id.clone(),
            script: plan.script.clone(),
            step: planned.step.clone(),
            verb,
            argv_digest: dig,
            world_digest: None,
            artifact_digest: None,
            input_digest: None,
            output_digest: None,
            exit_code: None,
            refusal_code: None,
            flags: None,
            duration_ms: 0,
            alloc: current_alloc(),
            claim_type: None,
            reality: "no-claim".to_owned(),
            verdict: StepVerdict::Unexecuted,
            reason: None,
            anchor_before: None,
            anchor_after: None,
            receipt_refs: None,
        })
    } else {
        LogRecord::ArtifactStep(ArtifactStep {
            ts_utc: utc_now_iso(),
            run_id: plan.run_id.clone(),
            script: plan.script.clone(),
            step: planned.step.clone(),
            object: planned
                .object
                .clone()
                .unwrap_or_else(|| planned.step.clone()),
            digest: None,
            verdict: StepVerdict::Unexecuted,
            duration_ms: 0,
            alloc: Some(current_alloc()),
            predicate: planned.predicate.clone(),
            child_exit: None,
            reason: None,
            verb: None,
            argv_digest: None,
            world_digest: None,
            artifact_digest: None,
            input_digest: None,
            output_digest: None,
            exit_code: None,
            refusal_code: None,
            flags: None,
            claim_type: None,
            reality: None,
            extra_fields: BTreeMap::new(),
        })
    }
}

/// Retain a replayable crash pack under `<run_dir>/crash_pack/` on any failing step (GATE-HARN-4).
fn write_crash_pack(
    run_dir: &Path,
    plan: &Plan,
    failing_step: &str,
    failing_record: &LogRecord,
) -> Result<(), String> {
    let pack_dir = run_dir.join("crash_pack");
    fs::create_dir_all(&pack_dir).map_err(|e| format!("create crash_pack: {e}"))?;
    let _ = fs::copy(plan_path(run_dir), pack_dir.join("plan.json"));
    let rec_json = serde_json::to_string_pretty(failing_record)
        .map_err(|e| format!("serialize failing record: {e}"))?;
    fs::write(
        pack_dir.join("failing_record.json"),
        format!("{rec_json}\n"),
    )
    .map_err(|e| format!("write failing_record.json: {e}"))?;

    let plan_bytes = fs::read(plan_path(run_dir)).unwrap_or_default();
    let plan_digest = Digest::blake3_bytes(&plan_bytes).as_str().to_owned();
    let bundle = json!({
        "schema_version": 1,
        "run_id": plan.run_id,
        "script": plan.script,
        "bead": plan.bead,
        "failing_step": failing_step,
        "plan_digest": plan_digest,
        "plant": plan.plant,
        "step_artifacts_dir": format!("steps/{failing_step}"),
    });
    fs::write(
        pack_dir.join("bundle.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&bundle).unwrap_or_default()
        ),
    )
    .map_err(|e| format!("write bundle.json: {e}"))
}

/// Verify every file listed in a [`FixtureDigestManifest`] against its committed
/// BLAKE3/SHA256 digest and write a JSON report (used by `e2e/runner_contract.sh` step 1).
pub fn check_fixture_manifest(manifest_path: &Path, out_path: &Path) -> StepResult {
    let raw = match fs::read_to_string(manifest_path) {
        Ok(s) => s,
        Err(err) => {
            return StepResult::fault(format!(
                "[e2e] check-manifest: cannot read `{}`: {err}\n",
                manifest_path.display()
            ));
        }
    };
    let manifest: FixtureDigestManifest = match serde_json::from_str(&raw) {
        Ok(m) => m,
        Err(err) => {
            return StepResult::fault(format!(
                "[e2e] check-manifest: malformed `{}`: {err}\n",
                manifest_path.display()
            ));
        }
    };
    let base_dir = manifest_path.parent().unwrap_or_else(|| Path::new("."));
    let mut checked = Vec::new();
    let mut mismatches = 0usize;

    for entry in &manifest.entries {
        let target = base_dir.join(&entry.path);
        let expected = match Digest::parse(&entry.digest) {
            Ok(d) => d,
            Err(err) => {
                mismatches += 1;
                checked.push(json!({
                    "path": entry.path,
                    "expected": entry.digest,
                    "actual": Value::Null,
                    "matched": false,
                    "error": err,
                }));
                continue;
            }
        };
        match fs::read(&target) {
            Ok(bytes) => {
                let actual = match expected.algorithm() {
                    DigestAlgorithm::Blake3 => Digest::blake3_bytes(&bytes),
                    DigestAlgorithm::Sha256 => Digest::sha256_bytes(&bytes),
                };
                let matched = actual == expected;
                if !matched {
                    mismatches += 1;
                }
                checked.push(json!({
                    "path": entry.path,
                    "expected": expected.as_str(),
                    "actual": actual.as_str(),
                    "matched": matched,
                }));
            }
            Err(err) => {
                mismatches += 1;
                checked.push(json!({
                    "path": entry.path,
                    "expected": expected.as_str(),
                    "actual": Value::Null,
                    "matched": false,
                    "error": err.to_string(),
                }));
            }
        }
    }

    let report = json!({
        "schema_version": manifest.schema_version,
        "manifest": manifest_path.display().to_string(),
        "checked_count": checked.len(),
        "mismatches": mismatches,
        "all_matched": mismatches == 0 && !checked.is_empty(),
        "entries": checked,
    });
    if let Some(parent) = out_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Err(err) = fs::write(
        out_path,
        format!(
            "{}\n",
            serde_json::to_string_pretty(&report).unwrap_or_default()
        ),
    ) {
        return StepResult::fault(format!(
            "[e2e] check-manifest: cannot write `{}`: {err}\n",
            out_path.display()
        ));
    }
    if mismatches == 0 && !manifest.entries.is_empty() {
        StepResult::ok(format!(
            "[e2e] check-manifest: {} files matched\n",
            manifest.entries.len()
        ))
    } else {
        StepResult::unmet(format!(
            "[e2e] check-manifest: {mismatches} digest mismatch(es)\n"
        ))
    }
}

// ---------------------------------------------------------------- predicate evaluator

#[derive(Debug, Clone, PartialEq)]
enum PredToken {
    And,
    Op(String),
    Str(String),
    Int(i64),
    Float(f64),
    Len(String),
    Path(String),
}

#[derive(Debug, Clone, PartialEq)]
struct PredClause {
    lhs: PredToken,
    op: String,
    rhs: PredToken,
}

fn tokenize_predicate(input: &str) -> Result<Vec<PredToken>, String> {
    let bytes = input.as_bytes();
    let mut pos = 0usize;
    let mut out = Vec::new();
    while pos < bytes.len() {
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }
        if input[pos..].starts_with("&&") {
            out.push(PredToken::And);
            pos += 2;
            continue;
        }
        if let Some(op) = ["==", "!=", ">=", "<="]
            .into_iter()
            .find(|o| input[pos..].starts_with(o))
        {
            out.push(PredToken::Op(op.to_owned()));
            pos += op.len();
            continue;
        }
        if matches!(bytes[pos], b'>' | b'<') {
            out.push(PredToken::Op((bytes[pos] as char).to_string()));
            pos += 1;
            continue;
        }
        if bytes[pos] == b'"' {
            let start = pos;
            pos += 1;
            let mut escaped = false;
            while pos < bytes.len() {
                let b = bytes[pos];
                pos += 1;
                if escaped {
                    escaped = false;
                } else if b == b'\\' {
                    escaped = true;
                } else if b == b'"' {
                    break;
                }
            }
            let raw = &input[start..pos];
            let s: String =
                serde_json::from_str(raw).map_err(|e| format!("bad string literal {raw}: {e}"))?;
            out.push(PredToken::Str(s));
            continue;
        }
        if bytes[pos].is_ascii_digit()
            || (bytes[pos] == b'-' && pos + 1 < bytes.len() && bytes[pos + 1].is_ascii_digit())
        {
            let start = pos;
            pos += 1;
            let mut is_float = false;
            while pos < bytes.len() && (bytes[pos].is_ascii_digit() || bytes[pos] == b'.') {
                if bytes[pos] == b'.' {
                    is_float = true;
                }
                pos += 1;
            }
            let num_str = &input[start..pos];
            if is_float {
                let v = num_str
                    .parse::<f64>()
                    .map_err(|e| format!("bad float `{num_str}`: {e}"))?;
                out.push(PredToken::Float(v));
            } else {
                let v = num_str
                    .parse::<i64>()
                    .map_err(|e| format!("bad integer `{num_str}`: {e}"))?;
                out.push(PredToken::Int(v));
            }
            continue;
        }
        if input[pos..].starts_with("len(") {
            let start = pos + 4;
            let Some(close_rel) = input[start..].find(')') else {
                return Err("unclosed `len(` expression".to_owned());
            };
            let inner = input[start..start + close_rel].trim().to_owned();
            if inner.is_empty() {
                return Err("empty `len()` argument".to_owned());
            }
            out.push(PredToken::Len(inner));
            pos = start + close_rel + 1;
            continue;
        }
        if bytes[pos].is_ascii_alphabetic() || bytes[pos] == b'_' {
            let start = pos;
            while pos < bytes.len()
                && (bytes[pos].is_ascii_alphanumeric()
                    || matches!(bytes[pos], b'_' | b'.' | b'[' | b']' | b'-'))
            {
                pos += 1;
            }
            out.push(PredToken::Path(input[start..pos].to_owned()));
            continue;
        }
        return Err(format!("unexpected token at `{}`", &input[pos..]));
    }
    Ok(out)
}

fn parse_predicate(input: &str) -> Result<Vec<PredClause>, String> {
    let tokens = tokenize_predicate(input)?;
    if tokens.is_empty() {
        return Err("empty predicate".to_owned());
    }
    let mut clauses = Vec::new();
    let mut cur = Vec::new();
    for tok in tokens {
        if tok == PredToken::And {
            clauses.push(build_clause(cur)?);
            cur = Vec::new();
        } else {
            cur.push(tok);
        }
    }
    clauses.push(build_clause(cur)?);
    Ok(clauses)
}

fn build_clause(parts: Vec<PredToken>) -> Result<PredClause, String> {
    if parts.len() != 3 {
        return Err(format!(
            "clause must have 3 tokens (<lhs> <op> <rhs>), got {}",
            parts.len()
        ));
    }
    let mut it = parts.into_iter();
    let lhs = it.next().expect("len 3");
    let op_tok = it.next().expect("len 3");
    let rhs = it.next().expect("len 3");
    let PredToken::Op(op) = op_tok else {
        return Err(format!("expected comparison operator, got {op_tok:?}"));
    };
    Ok(PredClause { lhs, op, rhs })
}

fn resolve_path<'a>(ctx: &'a Value, path: &str) -> Option<&'a Value> {
    let mut cur = ctx;
    for segment in path.split('.') {
        if segment.is_empty() {
            return None;
        }
        if let Some((key, rest)) = segment.split_once('[') {
            if !key.is_empty() {
                cur = cur.as_object()?.get(key)?;
            }
            let idx_str = rest.strip_suffix(']')?;
            let idx: usize = idx_str.parse().ok()?;
            cur = cur.as_array()?.get(idx)?;
        } else {
            cur = cur.as_object()?.get(segment)?;
        }
    }
    Some(cur)
}

fn eval_operand(ctx: &Value, tok: &PredToken) -> Result<Value, String> {
    match tok {
        PredToken::Str(s) => Ok(Value::String(s.clone())),
        PredToken::Int(n) => Ok(json!(n)),
        PredToken::Float(f) => Ok(json!(f)),
        PredToken::Len(path) => {
            let val = resolve_path(ctx, path)
                .ok_or_else(|| format!("missing path `{path}` for len()"))?;
            let len = match val {
                Value::Array(a) => a.len(),
                Value::Object(o) => o.len(),
                Value::String(s) => s.len(),
                _ => return Err(format!("path `{path}` has no length")),
            };
            Ok(json!(len))
        }
        PredToken::Path(p) => match p.as_str() {
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            "null" => Ok(Value::Null),
            _ => resolve_path(ctx, p)
                .cloned()
                .ok_or_else(|| format!("missing path `{p}`")),
        },
        PredToken::And | PredToken::Op(_) => Err(format!("unexpected operator token {tok:?}")),
    }
}

fn json_values_equal(a: &Value, b: &Value) -> bool {
    if a == b {
        return true;
    }
    if let (Some(an), Some(bn)) = (a.as_f64(), b.as_f64())
        && a.is_number()
        && b.is_number()
    {
        return an == bn;
    }
    false
}

/// Evaluate a `<lhs> <op> <rhs>` conjunction predicate against a JSON context.
pub fn evaluate_predicate(ctx: &Value, predicate: &str) -> Result<bool, String> {
    let clauses = parse_predicate(predicate)?;
    for clause in clauses {
        let a = match eval_operand(ctx, &clause.lhs) {
            Ok(v) => v,
            Err(_) => return Ok(false),
        };
        let b = match eval_operand(ctx, &clause.rhs) {
            Ok(v) => v,
            Err(_) => return Ok(false),
        };
        let ok = match clause.op.as_str() {
            "==" => json_values_equal(&a, &b),
            "!=" => !json_values_equal(&a, &b),
            ">=" | "<=" | ">" | "<" => {
                let (Some(an), Some(bn)) = (a.as_f64(), b.as_f64()) else {
                    return Ok(false);
                };
                match clause.op.as_str() {
                    ">=" => an >= bn,
                    "<=" => an <= bn,
                    ">" => an > bn,
                    "<" => an < bn,
                    _ => false,
                }
            }
            other => return Err(format!("unknown operator `{other}`")),
        };
        if !ok {
            return Ok(false);
        }
    }
    Ok(true)
}

// ---------------------------------------------------------------- CLI dispatcher

/// Dispatch `frr-harness e2e <subcommand> ...` arguments. Returns `(exit_code, stdout, stderr)`.
/// Never emits exit code `1`.
pub fn run_cli_args(args: &[String]) -> (i32, String, String) {
    let Some(subcmd) = args.first().map(String::as_str) else {
        return (EXIT_CLI_USAGE, String::new(), E2E_CLI_HELP.to_owned());
    };
    if matches!(subcmd, "-h" | "--help" | "help") {
        return (EXIT_OK, E2E_CLI_HELP.to_owned(), String::new());
    }

    match subcmd {
        "plan" => cli_plan(&args[1..]),
        "cab-step" => cli_cab_step(&args[1..]),
        "artifact-step" => cli_artifact_step(&args[1..]),
        "skip" => cli_skip(&args[1..]),
        "interrupt" => cli_interrupt(&args[1..]),
        "finish" => cli_finish(&args[1..]),
        "check-manifest" => cli_check_manifest(&args[1..]),
        other => (
            EXIT_CLI_USAGE,
            String::new(),
            format!("[e2e] unknown subcommand `{other}`\n\n{E2E_CLI_HELP}"),
        ),
    }
}

fn cli_plan(args: &[String]) -> (i32, String, String) {
    let Some(run_dir) = args.first() else {
        return (
            EXIT_CLI_USAGE,
            String::new(),
            "[e2e] usage: frr-harness e2e plan <run_dir> --spec <file|-> [--script <name>] [--run-id <id>]\n"
                .to_owned(),
        );
    };
    let mut spec_source: Option<&str> = None;
    let mut script_override: Option<&str> = None;
    let mut run_id_override: Option<&str> = None;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--spec" => {
                let Some(val) = args.get(i + 1) else {
                    return (
                        EXIT_CLI_USAGE,
                        String::new(),
                        "[e2e] --spec requires a file path or `-`\n".to_owned(),
                    );
                };
                spec_source = Some(val.as_str());
                i += 2;
            }
            "--script" => {
                let Some(val) = args.get(i + 1) else {
                    return (
                        EXIT_CLI_USAGE,
                        String::new(),
                        "[e2e] --script requires a value\n".to_owned(),
                    );
                };
                script_override = Some(val.as_str());
                i += 2;
            }
            "--run-id" => {
                let Some(val) = args.get(i + 1) else {
                    return (
                        EXIT_CLI_USAGE,
                        String::new(),
                        "[e2e] --run-id requires a value\n".to_owned(),
                    );
                };
                run_id_override = Some(val.as_str());
                i += 2;
            }
            other => {
                return (
                    EXIT_CLI_USAGE,
                    String::new(),
                    format!("[e2e] unexpected argument to `plan`: `{other}`\n"),
                );
            }
        }
    }

    let raw_spec = match spec_source {
        Some("-") | None => {
            let mut buf = String::new();
            if let Err(err) = io::stdin().read_to_string(&mut buf) {
                return (
                    EXIT_FAULT,
                    String::new(),
                    format!("[e2e] setup fault: failed reading plan spec from stdin: {err}\n"),
                );
            }
            buf
        }
        Some(path) => match fs::read_to_string(path) {
            Ok(s) => s,
            Err(err) => {
                return (
                    EXIT_FAULT,
                    String::new(),
                    format!("[e2e] setup fault: cannot read plan spec `{path}`: {err}\n"),
                );
            }
        },
    };

    let spec: PlanSpec = match serde_json::from_str(&raw_spec) {
        Ok(s) => s,
        Err(err) => {
            return (
                EXIT_FAULT,
                String::new(),
                format!("[e2e] setup fault: invalid plan spec JSON: {err}\n"),
            );
        }
    };
    let res = init_plan(Path::new(run_dir), spec, script_override, run_id_override);
    (res.exit_code, String::new(), res.stderr)
}

fn cli_cab_step(args: &[String]) -> (i32, String, String) {
    if args.len() < 4 || args[2] != "--" {
        return (
            EXIT_CLI_USAGE,
            String::new(),
            "[e2e] usage: frr-harness e2e cab-step <run_dir> <step> -- <cmd> [args...]\n"
                .to_owned(),
        );
    }
    let res = run_cab_step(Path::new(&args[0]), &args[1], &args[3..]);
    (res.exit_code, String::new(), res.stderr)
}

fn cli_artifact_step(args: &[String]) -> (i32, String, String) {
    if args.len() < 4 {
        return (
            EXIT_CLI_USAGE,
            String::new(),
            "[e2e] usage: frr-harness e2e artifact-step <run_dir> <step> <object> <expected-digest|predicate> [-- <producer> [args...]]\n"
                .to_owned(),
        );
    }
    let run_dir = Path::new(&args[0]);
    let step_id = &args[1];
    let object_arg = &args[2];
    let expectation_arg = &args[3];
    let producer: &[String] = if args.len() == 4 {
        &[]
    } else if args[4] == "--" {
        &args[5..]
    } else {
        return (
            EXIT_CLI_USAGE,
            String::new(),
            "[e2e] artifact-step expects `--` before optional producer command\n".to_owned(),
        );
    };
    let res = run_artifact_step(run_dir, step_id, object_arg, expectation_arg, producer);
    (res.exit_code, String::new(), res.stderr)
}

fn cli_skip(args: &[String]) -> (i32, String, String) {
    if args.len() != 3 {
        return (
            EXIT_CLI_USAGE,
            String::new(),
            "[e2e] usage: frr-harness e2e skip <run_dir> <step> <reason>\n".to_owned(),
        );
    }
    let res = run_skip_step(Path::new(&args[0]), &args[1], &args[2]);
    (res.exit_code, String::new(), res.stderr)
}

fn cli_interrupt(args: &[String]) -> (i32, String, String) {
    if args.len() < 2 {
        return (
            EXIT_CLI_USAGE,
            String::new(),
            "[e2e] usage: frr-harness e2e interrupt <run_dir> <cause> [--step <step>] [--signal <sig>]\n"
                .to_owned(),
        );
    }
    let run_dir = Path::new(&args[0]);
    let cause = &args[1];
    let mut step: Option<&str> = None;
    let mut signal: Option<&str> = None;
    let mut i = 2usize;
    while i < args.len() {
        match args[i].as_str() {
            "--step" => {
                let Some(val) = args.get(i + 1) else {
                    return (
                        EXIT_CLI_USAGE,
                        String::new(),
                        "[e2e] --step requires a value\n".to_owned(),
                    );
                };
                step = Some(val.as_str());
                i += 2;
            }
            "--signal" => {
                let Some(val) = args.get(i + 1) else {
                    return (
                        EXIT_CLI_USAGE,
                        String::new(),
                        "[e2e] --signal requires a value\n".to_owned(),
                    );
                };
                signal = Some(val.as_str());
                i += 2;
            }
            other => {
                return (
                    EXIT_CLI_USAGE,
                    String::new(),
                    format!("[e2e] unexpected argument to `interrupt`: `{other}`\n"),
                );
            }
        }
    }
    let res = record_interruption(run_dir, cause, step, signal);
    (res.exit_code, String::new(), res.stderr)
}

fn cli_finish(args: &[String]) -> (i32, String, String) {
    if args.len() != 1 {
        return (
            EXIT_CLI_USAGE,
            String::new(),
            "[e2e] usage: frr-harness e2e finish <run_dir>\n".to_owned(),
        );
    }
    let res = finish_run(Path::new(&args[0]));
    (res.exit_code, String::new(), res.stderr)
}

fn cli_check_manifest(args: &[String]) -> (i32, String, String) {
    if args.len() != 2 {
        return (
            EXIT_CLI_USAGE,
            String::new(),
            "[e2e] usage: frr-harness e2e check-manifest <manifest.json> <out_report.json>\n"
                .to_owned(),
        );
    }
    let res = check_fixture_manifest(Path::new(&args[0]), Path::new(&args[1]));
    (res.exit_code, String::new(), res.stderr)
}
