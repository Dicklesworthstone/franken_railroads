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
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
#[cfg(any(
    feature = "mut-run-continue-after-fail",
    feature = "mut-run-script-summary",
    feature = "mut-run-exit1-ok"
))]
use std::sync::atomic::Ordering;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::e2elog::{
    AllocInfo, ArtifactStep, CAB_ONLY_FIELDS, CabStep, Digest, DigestAlgorithm,
    EXIT_INVALID_OR_INCOMPLETE, EXIT_USAGE, EXIT_VALID_MET, EXIT_VALID_UNMET, EnvelopeFlags,
    FaultPhase, InterruptionRecord, LogBudget, LogRecord, Plan, PlannedStep, PlannedStepKind,
    ReplayRef, RunnerFault, StepVerdict, SummaryRecord, ValidationVerdict, is_valid_claim_type,
    is_valid_refusal_code, validate_run_dir,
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

crate::define_mutant!(
    "mut-run-continue-after-fail",
    MUT_RUN_CONTINUE_AFTER_FAIL_ENABLED,
    MUT_RUN_CONTINUE_AFTER_FAIL_ACTIVATIONS,
    mut_run_continue_after_fail_activations
);
crate::define_mutant!(
    "mut-run-script-summary",
    MUT_RUN_SCRIPT_SUMMARY_ENABLED,
    MUT_RUN_SCRIPT_SUMMARY_ACTIVATIONS,
    mut_run_script_summary_activations
);
crate::define_mutant!(
    "mut-run-exit1-ok",
    MUT_RUN_EXIT1_OK_ENABLED,
    MUT_RUN_EXIT1_OK_ACTIVATIONS,
    mut_run_exit1_ok_activations
);

/// Help text for `frr-harness e2e`.
pub const E2E_CLI_HELP: &str = "\
frr-harness e2e — FrankenRailroads §45.2 e2e runner (BD-0049)

USAGE:
  frr-harness e2e plan <run_dir> --spec <spec.json | -> [--script <name>] [--run-id <id>]
  frr-harness e2e setup-fault <run_dir> <step> <cause>
  frr-harness e2e cab-step <run_dir> <step> -- <cmd> [args...]
  frr-harness e2e cab-digests  (stdin: 1-14 captured NDJSON lines, stdout: one BLAKE3 digest per line)
  frr-harness e2e artifact-step <run_dir> <step> <object> <expected-digest|predicate|sha256> [-- <producer> [args...]]
    sha256 records a computed digest for a planned predicate with no pinned digest.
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
    pub run_id: Option<String>,
    pub script: Option<String>,
    pub bead: String,
    #[serde(default)]
    pub self_test: bool,
    pub frr_binary: Option<String>,
    #[serde(default)]
    pub secret_values: Vec<String>,
    pub byte_budget: Option<u64>,
    pub summary_reserve_bytes: Option<u64>,
    pub interruption_reserve_bytes: Option<u64>,
    pub plant: Option<String>,
    pub reruns: Option<String>,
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
    // Hash only the bytes actually retained after masking. A null entry
    // records a sample, which cannot establish purity of the whole stream.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    cab_stderr_sha256: BTreeMap<String, Option<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    artifacts: BTreeMap<String, String>,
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
    fn new(exit_code: i32, stderr: impl Into<String>) -> Self {
        Self {
            exit_code,
            stderr: stderr.into(),
        }
    }
    fn ok(stderr: impl Into<String>) -> Self {
        Self::new(EXIT_OK, stderr)
    }
    fn unmet(stderr: impl Into<String>) -> Self {
        Self::new(EXIT_UNMET, stderr)
    }
    fn fault(stderr: impl Into<String>) -> Self {
        Self::new(EXIT_FAULT, stderr)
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

fn parse_load1(text: &str) -> Option<f64> {
    text.split_whitespace().find_map(|tok| {
        let v = tok.parse::<f64>().ok()?;
        (v.is_finite() && v >= 0.0).then(|| (v * 100.0).round() / 100.0)
    })
}

fn read_load1() -> Option<f64> {
    if let Ok(proc_load) = fs::read_to_string("/proc/loadavg")
        && let Some(v) = parse_load1(&proc_load)
    {
        return Some(v);
    }
    if cfg!(target_os = "macos")
        && let Ok(out) = Command::new("/usr/sbin/sysctl")
            .args(["-n", "vm.loadavg"])
            .output()
        && out.status.success()
    {
        return parse_load1(&String::from_utf8_lossy(&out.stdout));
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

fn load_state(run_dir: &Path) -> Result<RunnerState, StepResult> {
    // Only init_plan may start with an empty state. Losing a stop flag,
    // diagnostic budget, or digest must never restart an existing run.
    let raw = fs::read(state_path(run_dir)).map_err(|err| {
        StepResult::fault(format!("[e2e] cannot read runner_state.json: {err}\n"))
    })?;
    serde_json::from_slice(&raw).map_err(|err| {
        StepResult::fault(format!(
            "[e2e] invalid runner_state.json at {}:{}\n",
            err.line(),
            err.column()
        ))
    })
}

fn save_state(run_dir: &Path, state: &RunnerState) -> Result<(), String> {
    crate::write_pretty_json(&state_path(run_dir), state)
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
    let def_res = |v: Option<u64>, d: u64| v.unwrap_or_else(|| d.min(byte_budget / 3).max(512));
    let sr = def_res(spec.summary_reserve_bytes, DEFAULT_SUMMARY_RESERVE_BYTES);
    let ir = def_res(
        spec.interruption_reserve_bytes,
        DEFAULT_INTERRUPTION_RESERVE_BYTES,
    );
    if sr.saturating_add(ir) > byte_budget {
        return Err(format!(
            "byte_budget ({byte_budget}) is smaller than summary_reserve ({sr}) + interruption_reserve ({ir})"
        ));
    }
    Ok(LogBudget {
        byte_budget,
        bytes_used: Some(0),
        summary_reserve_bytes: sr,
        interruption_reserve_bytes: ir,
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
    let fault = |msg: String| StepResult::fault(format!("[e2e] setup fault: {msg}\n"));
    if let Err(err) = fs::create_dir_all(run_dir) {
        return fault(format!(
            "cannot create run dir `{}`: {err}",
            run_dir.display()
        ));
    }
    let path = plan_path(run_dir);
    if path.exists() {
        return fault(format!(
            "`{}` already exists (a run may only be planned once)",
            path.display()
        ));
    }
    let dir_name = || run_dir.file_name().unwrap_or_default().to_string_lossy();
    let run_id = run_id_override
        .or(spec.run_id.as_deref())
        .map_or_else(dir_name, Into::into);
    let script = script_override
        .or(spec.script.as_deref())
        .unwrap_or_default();
    if run_id.trim().is_empty() || script.trim().is_empty() || spec.bead.trim().is_empty() {
        return fault("plan requires non-empty `run_id`, `script`, and `bead`".into());
    }
    if spec.steps.is_empty() {
        return fault("plan must declare at least one step (V5)".into());
    }
    let budget = match build_budget(&spec) {
        Ok(b) => b,
        Err(err) => return fault(err),
    };
    let mut seen_steps = BTreeSet::new();
    for step in &spec.steps {
        let sid = step.step.as_str();
        if sid.trim().is_empty() {
            return fault("planned step ID must be non-empty".into());
        }
        if !seen_steps.insert(sid) {
            return fault(format!("duplicate planned step ID `{sid}`"));
        }
        // Projected artifact data cannot overwrite V1's null Cab fields.
        for key in &step.record {
            if step.kind != Some(PlannedStepKind::CabStep)
                && CAB_ONLY_FIELDS.contains(&key.as_str())
            {
                return fault(format!("step `{sid}` cannot record Cab-only field `{key}`"));
            }
        }
        if let Some(pred) = &step.predicate
            && let Err(e) = parse_predicate(pred)
        {
            return fault(format!("step `{sid}` has invalid predicate `{pred}`: {e}"));
        }
        if let Some(d) = &step.expected_digest
            && let Err(e) = Digest::parse(d)
        {
            return fault(format!(
                "step `{sid}` has invalid expected_digest `{d}`: {e}"
            ));
        }
        if let Some(rc) = &step.expected_refusal
            && !is_valid_refusal_code(rc)
        {
            return fault(format!("step `{sid}` has invalid expected_refusal `{rc}`"));
        }
    }
    let env_plant = env::var("E2E_PLANT")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let plan = Plan {
        run_id: run_id.into_owned(),
        script: script.to_owned(),
        bead: spec.bead,
        runner: Some(RUNNER_ID.to_owned()),
        self_test: spec.self_test,
        frr_binary: spec.frr_binary,
        secret_values: spec.secret_values,
        budget: Some(budget),
        plant: spec.plant.or(env_plant),
        reruns: spec.reruns,
        breakdown: spec.breakdown,
        steps: spec.steps,
    };
    if let Err(err) = crate::write_pretty_json(&path, &plan)
        .and_then(|()| save_state(run_dir, &RunnerState::default()))
    {
        return fault(err);
    }
    StepResult::ok(format!(
        "[e2e] planned `{}` run `{}` ({} steps) in {}\n",
        plan.script,
        plan.run_id,
        plan.steps.len(),
        run_dir.display()
    ))
}

fn budget_snapshot(plan: &Plan, run_dir: &Path, state: &RunnerState) -> Option<LogBudget> {
    plan.budget.as_ref().map(|b| LogBudget {
        byte_budget: b.byte_budget,
        bytes_used: Some(log_file_bytes(run_dir).saturating_add(state.sampled_bytes_admitted)),
        summary_reserve_bytes: b.summary_reserve_bytes,
        interruption_reserve_bytes: b.interruption_reserve_bytes,
        sampled_bytes_admitted: Some(state.sampled_bytes_admitted),
        truncated: Some(state.truncated),
    })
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
    let budget = budget_snapshot(plan, run_dir, state);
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
    let mut state = match load_state(run_dir) {
        Ok(state) => state,
        Err(err) => return err,
    };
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

fn cab_words(argv: &[String]) -> impl Iterator<Item = &str> {
    argv.iter()
        .skip(1)
        .map(String::as_str)
        .skip_while(|a| a.starts_with('-') || a.is_empty())
}

fn extract_cab_verb(argv: &[String]) -> String {
    cab_words(argv).next().unwrap_or("bare").into()
}

fn argv_digest(argv: &[String]) -> String {
    let canonical = serde_json::to_vec(argv).unwrap_or_default();
    Digest::blake3_bytes(&canonical).as_str().to_owned()
}

struct ChildCapture {
    status: std::process::ExitStatus,
    stdout: io::Result<Vec<u8>>,
    diag_admitted: u64,
    diag_truncated: bool,
    cab_stderr_sha256: Option<String>,
}

fn run_child_bounded(
    program: &str,
    args: &[String],
    cwd: &Path,
    diag_path: &Path,
    diag_budget: u64,
    capture_stdout_for_envelope: bool,
    secrets: &[String],
) -> Result<ChildCapture, io::Error> {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let (stdout_pipe, stderr_pipe) = (child.stdout.take(), child.stderr.take());

    let (mut diag_admitted, mut diag_truncated) = (0u64, false);
    let mut cab_stderr_sha256 = None;
    let cap = diag_budget.min(usize::MAX as u64) as usize;
    let out_cap = if capture_stdout_for_envelope {
        MAX_ENVELOPE_BYTES
    } else {
        cap
    };

    // Even if the diagnostic file cannot be written, reap the child before
    // reporting the output fault. It did launch and may have performed work.
    let stdout = std::thread::scope(|scope| {
        let oh = scope.spawn(move || drain_bounded(stdout_pipe, out_cap));
        let eh = scope.spawn(move || drain_bounded(stderr_pipe, cap));
        let (out, err) = (oh.join(), eh.join());
        let (out_buf, out_trunc) = out.map_err(|_| io::Error::other("stdout drain panicked"))??;
        let (err_buf, err_trunc) = err.map_err(|_| io::Error::other("stderr drain panicked"))??;

        let (mut diag, trunc, envelope) = if capture_stdout_for_envelope {
            (err_buf, err_trunc, out_buf)
        } else {
            let take_out = cap.min(out_buf.len());
            let mut combined = out_buf[..take_out].to_vec();
            let take_err = cap.saturating_sub(combined.len()).min(err_buf.len());
            combined.extend_from_slice(&err_buf[..take_err]);
            let t = out_trunc || err_trunc || take_out < out_buf.len() || take_err < err_buf.len();
            (combined, t, Vec::new())
        };
        // When no marker fits, the summary still records truncation. Never
        // spend the summary or interruption reserve on a diagnostic marker.
        diag_truncated = trunc;
        let marker =
            (trunc && cap >= TRUNCATION_MARKER.len()).then_some(TRUNCATION_MARKER.as_bytes());
        let marker_len = marker.map_or(0, <[u8]>::len);
        diag.truncate(cap - marker_len);
        mask_diagnostics(&mut diag, trunc, secrets);
        write_capture(diag_path, &diag, marker)?;
        diag_admitted = (diag.len() + marker_len) as u64;
        if capture_stdout_for_envelope && !trunc {
            cab_stderr_sha256 = Some(Digest::sha256_bytes(&diag).as_str().to_owned());
        }
        // A complete JSON prefix followed by discarded bytes can parse and
        // match its own recorded digest. Cab stdout is never a sample.
        if capture_stdout_for_envelope && out_trunc {
            return Err(io::Error::other("envelope.json exceeds 4 MiB"));
        }
        Ok(envelope)
    });

    Ok(ChildCapture {
        status: child.wait()?,
        stdout,
        diag_admitted,
        diag_truncated,
        cab_stderr_sha256,
    })
}

fn drain_bounded(pipe: Option<impl Read>, cap: usize) -> io::Result<(Vec<u8>, bool)> {
    let mut reader = pipe.ok_or_else(|| io::Error::other("missing child output pipe"))?;
    let (mut buf, mut chunk, mut truncated) = (Vec::new(), [0u8; 8192], false);
    loop {
        let n = match reader.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        };
        let room = cap.saturating_sub(buf.len());
        if room > 0 {
            buf.extend_from_slice(&chunk[..room.min(n)]);
        }
        if n > room {
            truncated = true;
        }
    }
    Ok((buf, truncated))
}

/// Preserve the byte budget and non-UTF-8 context. Check the original suffix
/// before masking each byte so overlapping matches are independent of order.
/// A sample may end partway through a declared value.
fn mask_diagnostics(bytes: &mut [u8], truncated: bool, secrets: &[String]) {
    if secrets.is_empty() {
        return;
    }
    let mut mask_until = 0;
    for i in 0..bytes.len() {
        let tail = &bytes[i..];
        for secret in secrets {
            let value = secret.as_bytes();
            if tail.starts_with(value) || (truncated && value.starts_with(tail)) {
                mask_until = mask_until.max(i + value.len().min(tail.len()));
            }
        }
        if i < mask_until {
            bytes[i] = b'*';
        }
    }
}

fn write_capture(path: &Path, body: &[u8], marker: Option<&[u8]>) -> io::Result<()> {
    let mut file = File::create_new(path)?;
    file.write_all(body)?;
    if let Some(m) = marker {
        file.write_all(m)?;
    }
    file.flush()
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

struct PreparedStep<'a> {
    run_dir: &'a Path,
    step_id: &'a str,
    plan: Plan,
    state: RunnerState,
    planned: PlannedStep,
}

impl PreparedStep<'_> {
    fn secret(&self, word: &str) -> bool {
        self.plan
            .secret_values
            .iter()
            .any(|s| !s.is_empty() && word.contains(s))
    }

    fn capture_dir(&mut self) -> Result<PathBuf, StepResult> {
        let dir = self.run_dir.join("steps").join(self.step_id);
        fs::create_dir_all(&dir).map_err(|err| {
            self.fault(
                FaultPhase::Output,
                &format!("creating step directory: {err}"),
            )
        })?;
        Ok(dir)
    }

    fn fault(&mut self, phase: FaultPhase, cause: &str) -> StepResult {
        record_fault(
            self.run_dir,
            &self.plan,
            &mut self.state,
            self.step_id,
            phase,
            cause,
        )
    }
    fn interrupt(&mut self, sig: Option<String>, cause: &str) -> StepResult {
        record_interruption_internal(
            self.run_dir,
            &self.plan,
            &mut self.state,
            Some(self.step_id),
            sig,
            cause,
        )
    }
    fn finalize(
        &mut self,
        kind_label: &str,
        rec: &LogRecord,
        verdict: StepVerdict,
        fail_reasons: &[String],
        fail_exit: i32,
    ) -> StepResult {
        let ctx = FinalizeCtx {
            run_dir: self.run_dir,
            plan: &self.plan,
            step_id: self.step_id,
            kind_label,
        };
        finalize_step_record(ctx, &mut self.state, rec, verdict, fail_reasons, fail_exit)
    }
    fn run_child(
        &mut self,
        prog: &str,
        args: &[String],
        diag: &Path,
        cap_stdout: bool,
        role: &str,
    ) -> Result<(i32, Vec<u8>), StepResult> {
        let budget = remaining_diag_budget(&self.plan, self.run_dir, &self.state);
        let cap = run_child_bounded(
            prog,
            args,
            self.run_dir,
            diag,
            budget,
            cap_stdout,
            &self.plan.secret_values,
        )
        .map_err(|e| {
            self.fault(
                FaultPhase::Launch,
                &format!("failed to launch {role}`{prog}`: {e}"),
            )
        })?;
        self.state.sampled_bytes_admitted = self
            .state
            .sampled_bytes_admitted
            .saturating_add(cap.diag_admitted);
        if cap.diag_truncated {
            self.state.truncated = true;
        }
        if cap_stdout {
            self.state
                .cab_stderr_sha256
                .insert(self.step_id.to_owned(), cap.cab_stderr_sha256);
        }
        let Some(code) = cap.status.code() else {
            let sig = termination_signal(cap.status)
                .map(|s| format!("SIG{s}"))
                .unwrap_or_else(|| "SIGNAL".into());
            let who = if role.is_empty() {
                "child"
            } else {
                role.trim()
            };
            let msg = format!(
                "{who} `{prog}` terminated by {sig} during step `{}`",
                self.step_id
            );
            return Err(self.interrupt(Some(sig), &msg));
        };
        let stdout = cap.stdout.map_err(|err| {
            let name = diag.file_name().unwrap_or_default().to_string_lossy();
            self.fault(
                FaultPhase::Output,
                &format!("capturing child output ({name}): {err}"),
            )
        })?;
        Ok((code, stdout))
    }
}

fn prepare_step<'a>(
    run_dir: &'a Path,
    step_id: &'a str,
    stopped_verb: &str,
    forbidden_kind: Option<(PlannedStepKind, &str)>,
) -> Result<PreparedStep<'a>, StepResult> {
    let plan =
        load_plan(run_dir).map_err(|e| StepResult::fault(format!("[e2e] setup fault: {e}\n")))?;
    let mut state = load_state(run_dir)?;
    if state.stopped || state.interrupted || state.finished {
        return Err(StepResult::unmet(format!(
            "[e2e] step `{step_id}` {stopped_verb} because run already stopped\n"
        )));
    }
    let mut fault = |msg: &str| {
        Err(record_fault(
            run_dir,
            &plan,
            &mut state,
            step_id,
            FaultPhase::Setup,
            msg,
        ))
    };
    let Some(planned) = plan.steps.iter().find(|s| s.step == step_id).cloned() else {
        return fault(&format!("step `{step_id}` is not declared in plan.json"));
    };
    if let Some((bad_kind, detail)) = forbidden_kind
        && planned.kind == Some(bad_kind)
    {
        return fault(detail);
    }
    Ok(PreparedStep {
        run_dir,
        step_id,
        plan,
        state,
        planned,
    })
}

struct ParsedCabEnvelope {
    env_value: Value,
    flags: EnvelopeFlags,
    observed_refusal: Option<String>,
    world_digest: Option<String>,
    artifact_digest: Option<String>,
    claim_type: Option<String>,
    reality: String,
    anchor_before: Option<String>,
    anchor_after: Option<String>,
    receipt_refs: Option<Vec<String>>,
    replay_refs: Vec<ReplayRef>,
}

fn parse_cab_envelope(stdout: &[u8], stateful: bool) -> Result<ParsedCabEnvelope, String> {
    let env_value: Value = serde_json::from_slice(stdout)
        .map_err(|e| format!("Cab stdout is not valid JSON envelope: {e}"))?;
    let obj = env_value
        .as_object()
        .ok_or("Cab envelope must be a JSON object")?;
    let fv = obj
        .get("flags")
        .ok_or("Cab envelope is missing required PO-CAB-1 `flags` object")?;
    let flags: EnvelopeFlags = serde_json::from_value(fv.clone())
        .map_err(|e| format!("malformed PO-CAB-1 `flags` object: {e}"))?;
    let observed_refusal = extract_envelope_refusal(obj)?;
    let digest = |field: &str| match obj.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Digest::parse(s)
            .map(|_| Some(s.clone()))
            .map_err(|e| format!("invalid envelope `{field}`: {e}")),
        Some(other) => Err(format!("invalid envelope `{field}`: {other}")),
    };
    let (world_digest, artifact_digest) = (digest("world_digest")?, digest("artifact_digest")?);
    let claim_type = match obj.get("claim_type") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if is_valid_claim_type(s) => Some(s.clone()),
        Some(other) => return Err(format!("invalid envelope `claim_type`: {other}")),
    };
    // BD-0036..40 log the read scope. A twin record confers no
    // calibration and must never replace a calibrated wire claim.
    let reality = if env_value["read_scope"] == "record" {
        if env_value["reality"] != "no-claim"
            || !matches!(
                env_value["event"].as_str(),
                Some("frr.net.project/1" | "frr.net.coverage/1" | "frr.net.rights/1")
            )
            || (observed_refusal.is_none()
                && (artifact_digest.is_none() || env_value["data"]["served"] != true))
        {
            return Err("invalid network record scope".into());
        }
        "record".into()
    } else {
        match obj.get("reality") {
            None | Some(Value::Null) => "no-claim".into(),
            Some(Value::String(s)) if !s.trim().is_empty() => s.clone(),
            Some(other) => return Err(format!("invalid envelope `reality`: {other}")),
        }
    };
    let opt_str = |k: &str| obj.get(k).and_then(Value::as_str).map(str::to_owned);
    let (anchor_before, anchor_after) = (opt_str("anchor_before"), opt_str("anchor_after"));
    let receipt_refs: Option<Vec<String>> =
        serde_json::from_value(env_value["receipt_refs"].clone())
            .map_err(|e| format!("invalid receipt_refs: {e}"))?;
    if stateful
        && (anchor_before.as_deref().is_none_or(|s| s.trim().is_empty())
            || anchor_after.as_deref().is_none_or(|s| s.trim().is_empty())
            || receipt_refs.is_none())
    {
        return Err(
            "stateful Cab step missing anchor_before, anchor_after, or receipt_refs".into(),
        );
    }
    let replay_refs = serde_json::from_value(env_value["replay_refs"].clone()).unwrap_or_default();
    Ok(ParsedCabEnvelope {
        env_value,
        flags,
        observed_refusal,
        world_digest,
        artifact_digest,
        claim_type,
        reality,
        anchor_before,
        anchor_after,
        receipt_refs,
        replay_refs,
    })
}

fn base_artifact_step(
    plan: &Plan,
    step: String,
    object: String,
    verdict: StepVerdict,
) -> ArtifactStep {
    ArtifactStep {
        ts_utc: utc_now_iso(),
        run_id: plan.run_id.clone(),
        script: plan.script.clone(),
        step,
        object,
        digest: None,
        verdict,
        duration_ms: 0,
        alloc: Some(current_alloc()),
        predicate: None,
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
    }
}

fn base_cab_step(
    plan: &Plan,
    step: String,
    verb: String,
    argv_digest: String,
    verdict: StepVerdict,
) -> CabStep {
    CabStep {
        ts_utc: utc_now_iso(),
        run_id: plan.run_id.clone(),
        script: plan.script.clone(),
        step,
        verb,
        argv_digest,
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
        verdict,
        reason: None,
        anchor_before: None,
        anchor_after: None,
        receipt_refs: None,
    }
}

struct FinalizeCtx<'a> {
    run_dir: &'a Path,
    plan: &'a Plan,
    step_id: &'a str,
    kind_label: &'a str,
}

fn finalize_step_record(
    ctx: FinalizeCtx<'_>,
    state: &mut RunnerState,
    rec: &LogRecord,
    verdict: StepVerdict,
    fail_reasons: &[String],
    fail_exit: i32,
) -> StepResult {
    // The log cannot retract a pass. Persist the diagnostic evidence before
    // appending that step's one record, so a write error can still be a fault.
    state.last_completed_step = Some(ctx.step_id.to_owned());
    if verdict == StepVerdict::Fail {
        state
            .first_failing
            .get_or_insert_with(|| ctx.step_id.to_owned());
        state.stopped = !cfg!(feature = "mut-run-continue-after-fail");
    }
    if let Err(err) = save_state(ctx.run_dir, state) {
        return record_fault(
            ctx.run_dir,
            ctx.plan,
            state,
            ctx.step_id,
            FaultPhase::Output,
            &format!("writing runner_state.json: {err}"),
        );
    }
    if let Err(err) = append_record(ctx.run_dir, rec) {
        return StepResult::fault(format!(
            "[e2e] failed to append {}: {err}\n",
            ctx.kind_label
        ));
    }
    if verdict == StepVerdict::Fail {
        let _ = write_crash_pack(ctx.run_dir, ctx.plan, ctx.step_id, rec);
        let msg = redact_secrets(fail_reasons.join("; "), &ctx.plan.secret_values);

        #[cfg(feature = "mut-run-continue-after-fail")]
        {
            MUT_RUN_CONTINUE_AFTER_FAIL_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "MUTANT_ACTIVATED: mut-run-continue-after-fail (continuing past failed {} `{}`: {msg})",
                ctx.kind_label, ctx.step_id
            );
            return StepResult::ok(format!(
                "[e2e] step `{}` FAILED ({msg}) [mut-run-continue-after-fail]\n",
                ctx.step_id
            ));
        }

        #[cfg(not(feature = "mut-run-continue-after-fail"))]
        {
            return StepResult {
                exit_code: fail_exit,
                stderr: format!("[e2e] step `{}` FAILED: {msg}\n", ctx.step_id),
            };
        }
    }

    StepResult::ok(format!("[e2e] step `{}` PASS\n", ctx.step_id))
}

/// Execute one Cab step (`e2e_cab_step <step> -- <cmd> [args...]`).
pub fn run_cab_step(run_dir: &Path, step_id: &str, argv: &[String]) -> StepResult {
    let bad = format!("step `{step_id}` is planned as artifact_step, not cab_step");
    let mut ctx = match prepare_step(
        run_dir,
        step_id,
        "skipped",
        Some((PlannedStepKind::ArtifactStep, &bad)),
    ) {
        Ok(ctx) => ctx,
        Err(res) => return res,
    };
    if argv.is_empty() {
        return ctx.fault(
            FaultPhase::Setup,
            "e2e_cab_step requires a command after `--`",
        );
    }

    let step_dir = match ctx.capture_dir() {
        Ok(dir) => dir,
        Err(res) => return res,
    };
    let mut verb = extract_cab_verb(argv);
    // A wrapper's first positional argument can be a whole command. Do not
    // copy it into the public verb field if it contains a declared value.
    // argv_digest below still identifies the original invocation.
    if ctx.secret(&verb) {
        verb = "[REDACTED]".into();
    }
    let arg_dig = argv_digest(argv);
    let snapshot = ctx.planned.fixture_id.as_deref() == Some("snapshot");
    let stdout_pin = ctx.planned.fixture_id.as_deref() == Some("stdout");
    if (snapshot || stdout_pin) && ctx.planned.expected_digest.is_none() {
        return ctx.fault(FaultPhase::Setup, "Cab step requires a fixture pin");
    }
    let mut input_dig = if let Some(id) = ctx.planned.artifact_input() {
        let Some(digest) = ctx.state.artifacts.get(id) else {
            return ctx.fault(FaultPhase::Setup, "Cab input artifact has not passed");
        };
        digest.clone()
    } else {
        let payload = json!({ "step": step_id, "verb": verb, "argv_digest": arg_dig });
        Digest::blake3_bytes(payload.to_string().as_bytes()).to_string()
    };

    let started = Instant::now();
    let (raw_exit_code, stdout) = match ctx.run_child(
        &argv[0],
        &argv[1..],
        &step_dir.join("stderr.diag"),
        true,
        "",
    ) {
        Ok(ok) => ok,
        Err(res) => return res,
    };
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);

    if let Err(err) = write_capture(&step_dir.join("envelope.json"), &stdout, None) {
        return ctx.fault(FaultPhase::Output, &format!("writing envelope.json: {err}"));
    }
    let output_dig = Digest::blake3_bytes(&stdout).as_str().to_owned();
    let env = match parse_cab_envelope(&stdout, ctx.planned.stateful) {
        Ok(parsed) => parsed,
        Err(err) => return ctx.fault(FaultPhase::Output, &err),
    };
    ctx.state.replay_refs.extend(env.replay_refs);
    // A record read has a checked network event even without a fixture
    // pin. Require all three identities to agree before logging its name.
    let data = &env.env_value["data"];
    let record = env.env_value["read_scope"] == "record";
    let pinned = snapshot || stdout_pin || ctx.planned.artifact_input().is_some();
    if let Some(name) = data["verb"].as_str()
        && ((!record && pinned) || (record && env.env_value["event"] == format!("frr.{name}/1")))
        && let Some((cluster, op)) = name.split_once('.')
        && cluster == verb
        && cab_words(argv).nth(1) == Some(op)
        && !ctx.secret(name)
    {
        verb = name.to_owned();
    }

    let expected_exit = ctx.planned.expected_exit.unwrap_or(0);
    let mut fail_reasons = Vec::new();
    if snapshot {
        // A single manifest uses its SHA-256 address. A multi-object
        // input is the BLAKE3 of the actual ordered SnapshotId set.
        // Never substitute the plan's expected digest for the observation.
        if let Some(id) = data["interpretation"]["snapshot"]
            .as_str()
            .filter(|s| crate::is_hex_64(s))
        {
            input_dig = format!("sha256:{id}");
            let selected = argv
                .windows(2)
                .filter(|w| w[0] == "--snapshot")
                .map(|w| w[1].as_str());
            if !selected.eq([id]) {
                fail_reasons.push("interpretation used another snapshot".into());
            }
        } else if let Some(ids) = data["snapshot_set"].as_array()
            && !argv.iter().any(|a| a == "--snapshot")
            && !ids.is_empty()
            && ids.windows(2).all(|w| w[0].as_str() < w[1].as_str())
            && ids
                .iter()
                .all(|id| id.as_str().is_some_and(crate::is_hex_64))
        {
            input_dig =
                Digest::blake3_bytes(data["snapshot_set"].to_string().as_bytes()).to_string();
        } else {
            return ctx.fault(
                FaultPhase::Output,
                "Cab did not identify its snapshot input",
            );
        }
        if ctx.planned.expected_digest.as_ref() != Some(&input_dig) {
            fail_reasons.push("snapshot digest differs from fixture pin".into());
        }
    } else if stdout_pin && ctx.planned.expected_digest.as_ref() != Some(&output_dig) {
        fail_reasons.push("Cab stdout differs from fixture pin".into());
    }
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
            fail_reasons.push("Cab exited with code 1 (forbidden by PO-CAB-4)".into());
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
    if env.observed_refusal.as_deref() != ctx.planned.expected_refusal.as_deref() {
        fail_reasons.push(format!(
            "refusal_code {:?} != expected {:?}",
            env.observed_refusal, ctx.planned.expected_refusal
        ));
    }
    if let Some(pred) = &ctx.planned.predicate {
        match evaluate_predicate(&env.env_value, pred) {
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
    let mut cs = base_cab_step(&ctx.plan, step_id.into(), verb, arg_dig, verdict);
    cs.world_digest = env.world_digest;
    cs.artifact_digest = env.artifact_digest;
    cs.input_digest = Some(input_dig);
    cs.output_digest = Some(output_dig);
    cs.exit_code = Some(logged_exit_code);
    cs.refusal_code = env.observed_refusal;
    cs.flags = Some(env.flags);
    cs.duration_ms = duration_ms;
    cs.claim_type = env.claim_type;
    cs.reality = env.reality;
    cs.anchor_before = env.anchor_before;
    cs.anchor_after = env.anchor_after;
    cs.receipt_refs = env.receipt_refs;
    let fail_exit = if logged_exit_code == 1 {
        EXIT_FAULT
    } else {
        EXIT_UNMET
    };
    ctx.finalize(
        "cab_step",
        &LogRecord::CabStep(cs),
        verdict,
        &fail_reasons,
        fail_exit,
    )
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

#[cfg(unix)]
type FileFingerprint = (u64, u64, i64, i64, i64, i64);
#[cfg(not(unix))]
type FileFingerprint = (u64, Option<SystemTime>);

fn file_fingerprint(path: &Path) -> Option<FileFingerprint> {
    let meta = fs::metadata(path).ok().filter(fs::Metadata::is_file)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some((
            meta.size(),
            meta.ino(),
            meta.mtime(),
            meta.mtime_nsec(),
            meta.ctime(),
            meta.ctime_nsec(),
        ))
    }
    #[cfg(not(unix))]
    Some((meta.len(), meta.modified().ok()))
}

/// Execute one artifact step (`e2e_artifact_step <step> <object> <expected-digest|predicate> [-- <producer>...]`).
pub fn run_artifact_step(
    run_dir: &Path,
    step_id: &str,
    object_arg: &str,
    expectation_arg: &str,
    producer: &[String],
) -> StepResult {
    let bad = format!("step `{step_id}` is planned as cab_step, not artifact_step");
    let mut ctx = match prepare_step(
        run_dir,
        step_id,
        "skipped",
        Some((PlannedStepKind::CabStep, &bad)),
    ) {
        Ok(ctx) => ctx,
        Err(res) => return res,
    };

    let step_dir = match ctx.capture_dir() {
        Ok(dir) => dir,
        Err(res) => return res,
    };
    let obj_path = if Path::new(object_arg).is_absolute() {
        PathBuf::from(object_arg)
    } else {
        run_dir.join(object_arg)
    };
    let pre_fp = (!producer.is_empty())
        .then(|| file_fingerprint(&obj_path))
        .flatten();

    let started = Instant::now();
    let child_exit = if !producer.is_empty() {
        match ctx.run_child(
            &producer[0],
            &producer[1..],
            &step_dir.join("producer.diag"),
            false,
            "producer ",
        ) {
            Ok((code, _)) => Some(code),
            Err(res) => return res,
        }
    } else {
        None
    };

    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let post_fp = file_fingerprint(&obj_path);
    let od = obj_path.display();
    if post_fp.is_none() {
        return ctx.fault(
            FaultPhase::Output,
            &format!("declared object `{od}` was not produced (child_exit={child_exit:?})"),
        );
    }
    if !producer.is_empty() && pre_fp.is_some() && post_fp == pre_fp {
        let msg = format!(
            "producer exited without writing declared object `{od}` (stale pre-existing file unchanged, child_exit={child_exit:?})"
        );
        return ctx.fault(FaultPhase::Output, &msg);
    }
    let raw_bytes = match fs::read(&obj_path) {
        Ok(b) => b,
        Err(err) => {
            return ctx.fault(
                FaultPhase::Output,
                &format!("cannot read declared object `{od}`: {err}"),
            );
        }
    };

    let expected_digest = ctx.planned.expected_digest.clone().or_else(|| {
        Digest::parse(expectation_arg)
            .ok()
            .map(|d| d.as_str().to_owned())
    });
    let predicate = ctx.planned.predicate.clone().or_else(|| {
        expected_digest
            .is_none()
            .then(|| expectation_arg.to_owned())
    });
    // Dynamic artifacts can declare their predicate ahead of the run but
    // have no known digest. A pinned digest always selects its own algorithm.
    let default_algo = if expectation_arg == "sha256" && ctx.planned.predicate.is_some() {
        DigestAlgorithm::Sha256
    } else {
        DigestAlgorithm::Blake3
    };
    let algo = expected_digest
        .as_deref()
        .and_then(|raw| Digest::parse(raw).ok())
        .map(|d| d.algorithm())
        .unwrap_or(default_algo);
    let actual_digest = match algo {
        DigestAlgorithm::Blake3 => Digest::blake3_bytes(&raw_bytes),
        DigestAlgorithm::Sha256 => Digest::sha256_bytes(&raw_bytes),
    };

    let (mut extra_fields, mut fail_reasons) = (BTreeMap::new(), Vec::new());
    if let Some(exp) = &expected_digest
        && actual_digest.as_str() != exp.as_str()
    {
        fail_reasons.push(format!("digest `{actual_digest}` != expected `{exp}`"));
    }
    if let Some(pred) = &predicate {
        let actx =
            match build_artifact_context(&obj_path, &raw_bytes, child_exit, actual_digest.as_str())
            {
                Ok(c) => c,
                Err(err) => return ctx.fault(FaultPhase::Output, &err),
            };
        if let Some(map) = actx.as_object() {
            for field in &ctx.planned.record {
                if let Some(val) = map.get(field) {
                    extra_fields.insert(field.clone(), val.clone());
                }
            }
        }
        match evaluate_predicate(&actx, pred) {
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
    let mut rec = base_artifact_step(&ctx.plan, step_id.into(), object_arg.into(), verdict);
    if verdict == StepVerdict::Pass
        && ctx
            .plan
            .steps
            .iter()
            .any(|s| s.artifact_input() == Some(step_id))
    {
        ctx.state
            .artifacts
            .insert(step_id.into(), actual_digest.as_str().into());
    }
    rec.digest = Some(actual_digest.as_str().to_owned());
    rec.duration_ms = duration_ms;
    rec.predicate = predicate;
    rec.child_exit = child_exit;
    rec.extra_fields = extra_fields;
    ctx.finalize(
        "artifact_step",
        &LogRecord::ArtifactStep(rec),
        verdict,
        &fail_reasons,
        EXIT_UNMET,
    )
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
            for (idx, line) in text
                .lines()
                .enumerate()
                .filter(|(_, l)| !l.trim().is_empty())
            {
                let parsed: Value = serde_json::from_str(line.trim()).map_err(|e| {
                    let od = obj_path.display();
                    format!(
                        "artifact `{od}` line {} is neither JSON nor JSON Lines: {e}",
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
                let (mut summary, mut steps_map, mut faults) = (Value::Null, Map::new(), 0u64);
                for rec in &recs {
                    if let Some(obj) = rec.as_object() {
                        match obj.get("tag").and_then(Value::as_str) {
                            Some("summary") => summary = rec.clone(),
                            Some(t @ ("runner_fault" | "cab_step" | "artifact_step")) => {
                                if t == "runner_fault" {
                                    faults += 1;
                                }
                                if let Some(s) = obj.get("step").and_then(Value::as_str) {
                                    steps_map.insert(s.to_owned(), rec.clone());
                                }
                            }
                            _ => {}
                        }
                    }
                }
                let val = serde_json::to_value(&report.verdict).unwrap_or(Value::Null);
                Map::from_iter([
                    ("records".into(), json!(recs.len())),
                    ("summary".into(), summary),
                    ("plan".into(), sub_plan),
                    ("faults".into(), json!(faults)),
                    ("steps".into(), Value::Object(steps_map)),
                    ("validator".into(), val),
                ])
            } else {
                Map::from_iter([("lines".into(), Value::Array(recs))])
            }
        }
    };
    map.insert("child_exit".to_owned(), json!(child_exit));
    map.insert("digest".to_owned(), json!(digest));
    Ok(Value::Object(map))
}

/// Record an explicit skip (`e2e_skip <step> <reason>`). Never counted as a pass.
pub fn run_skip_step(run_dir: &Path, step_id: &str, reason: &str) -> StepResult {
    let mut ctx = match prepare_step(run_dir, step_id, "not skipped", None) {
        Ok(ctx) => ctx,
        Err(res) => return res,
    };
    if reason.trim().is_empty() {
        return ctx.fault(FaultPhase::Setup, "skip requires a non-empty reason (V7)");
    }
    let rec = if ctx.planned.kind == Some(PlannedStepKind::CabStep) {
        let dig = Digest::blake3_bytes(step_id.as_bytes()).as_str().to_owned();
        let mut c = base_cab_step(
            &ctx.plan,
            step_id.into(),
            "skipped".into(),
            dig,
            StepVerdict::Skip,
        );
        c.reason = Some(reason.into());
        LogRecord::CabStep(c)
    } else {
        let obj = ctx.planned.object.unwrap_or_else(|| step_id.into());
        let mut a = base_artifact_step(&ctx.plan, step_id.into(), obj, StepVerdict::Skip);
        a.predicate = ctx.planned.predicate;
        a.reason = Some(reason.into());
        LogRecord::ArtifactStep(a)
    };
    ctx.state.last_completed_step = Some(step_id.into());
    if let Err(err) = save_state(run_dir, &ctx.state) {
        return record_fault(
            run_dir,
            &ctx.plan,
            &mut ctx.state,
            step_id,
            FaultPhase::Output,
            &format!("writing runner_state.json: {err}"),
        );
    }
    if let Err(err) = append_record(run_dir, &rec) {
        return StepResult::fault(format!("[e2e] failed to append skip record: {err}\n"));
    }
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
    let mut state = match load_state(run_dir) {
        Ok(state) => state,
        Err(err) => return err,
    };
    if state.interrupted {
        let report = validate_run_dir(run_dir);
        return StepResult {
            exit_code: EXIT_FAULT,
            stderr: format!("[e2e] finish: run was interrupted ({:?})\n", report.verdict),
        };
    }

    let (mut pre_summaries, mut has_interruption) = (0usize, false);
    let mut statuses = BTreeMap::new();
    let log = fs::read_to_string(log_path(run_dir)).unwrap_or_default();
    for line in log.lines() {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        match row["tag"].as_str() {
            Some("summary") => pre_summaries += 1,
            Some("interruption") => has_interruption = true,
            Some(tag @ ("cab_step" | "artifact_step" | "runner_fault")) => {
                if let Some(step) = row["step"].as_str() {
                    let kind = match (tag, row["verdict"].as_str()) {
                        ("runner_fault", _) => "fault",
                        (_, Some("pass")) => "pass",
                        (_, Some("fail")) => "fail",
                        (_, Some("skip")) => "skip",
                        _ => "unexecuted",
                    };
                    statuses.entry(step.to_owned()).or_insert(kind);
                }
            }
            _ => {}
        }
    }

    if has_interruption {
        return StepResult::fault(
            "[e2e] finish: interruption record present; summary not inferred\n",
        );
    }

    if !state.finished {
        for planned in &plan.steps {
            if statuses.contains_key(&planned.step) {
                continue;
            }
            let rec = build_unexecuted_record(&plan, planned);
            if let Err(err) = append_record(run_dir, &rec) {
                return StepResult::fault(format!(
                    "[e2e] finish: failed to append unexecuted step `{}`: {err}\n",
                    planned.step
                ));
            }
            statuses.insert(planned.step.clone(), "unexecuted");
        }

        let manifest_name = "run_manifest.json";
        let manifest_body = json!({
            "run_id": plan.run_id, "script": plan.script, "bead": plan.bead,
            "runner": plan.runner, "plan": "plan.json", "plant": plan.plant, "self_test": plan.self_test,
        });
        if let Err(err) = crate::write_pretty_json(&run_dir.join(manifest_name), &manifest_body) {
            return StepResult::fault(format!("[e2e] finish: writing run_manifest.json: {err}\n"));
        }

        // A valid summary is terminal evidence. Do not emit one while a
        // required state write can still fail.
        state.finished = true;
        if let Err(err) = save_state(run_dir, &state) {
            return StepResult::fault(format!("[e2e] finish: writing runner_state.json: {err}\n"));
        }
        if !should_skip_runner_summary(pre_summaries) {
            let (mut passed, mut failed, mut skipped, mut unexecuted, mut faults) = (0, 0, 0, 0, 0);
            let mut first_failing: Option<String> = None;
            for planned in &plan.steps {
                match statuses.get(&planned.step).copied().unwrap_or("unexecuted") {
                    "pass" => passed += 1,
                    "skip" => skipped += 1,
                    state @ ("fail" | "fault") => {
                        faults += u64::from(state == "fault");
                        failed += 1;
                        first_failing.get_or_insert_with(|| planned.step.clone());
                    }
                    _ => unexecuted += 1,
                }
            }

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
                budget: budget_snapshot(&plan, run_dir, &state),
                inventory_denominator: None,
            });
            if let Err(err) = append_record(run_dir, &summary) {
                return StepResult::fault(format!("[e2e] finish: append summary failed: {err}\n"));
            }
        }
    }

    let report = validate_run_dir(run_dir);
    let faults = state.has_runner_fault
        || report
            .records
            .iter()
            .any(|r| matches!(r, LogRecord::RunnerFault(_)));
    let code = match &report.verdict {
        ValidationVerdict::Invalid { .. } | ValidationVerdict::Incomplete { .. } => EXIT_FAULT,
        ValidationVerdict::Valid { .. } if faults => EXIT_FAULT,
        ValidationVerdict::Valid { met: true, .. } => EXIT_OK,
        ValidationVerdict::Valid { met: false, .. } => EXIT_UNMET,
    };
    let sc = &plan.script;
    let msg = match &report.verdict {
        ValidationVerdict::Valid { met, .. } => {
            format!("[e2e] finish `{sc}`: Valid (met={met}, faults={faults}, exit={code})\n")
        }
        ValidationVerdict::Invalid { first } => format!("[e2e] finish `{sc}`: Invalid {first}\n"),
        ValidationVerdict::Incomplete { last_step } => {
            format!("[e2e] finish `{sc}`: Incomplete (last_step={last_step:?})\n")
        }
    };
    StepResult::new(code, msg)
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
    let s = planned.step.clone();
    if planned.kind == Some(PlannedStepKind::CabStep) {
        let verb = planned
            .command
            .as_deref()
            .map(extract_cab_verb)
            .unwrap_or_else(|| s.clone());
        let dig = planned
            .command
            .as_deref()
            .map(argv_digest)
            .unwrap_or_else(|| Digest::blake3_bytes(s.as_bytes()).as_str().to_owned());
        LogRecord::CabStep(base_cab_step(plan, s, verb, dig, StepVerdict::Unexecuted))
    } else {
        let obj = planned.object.clone().unwrap_or_else(|| s.clone());
        let mut a = base_artifact_step(plan, s, obj, StepVerdict::Unexecuted);
        a.predicate = planned.predicate.clone();
        LogRecord::ArtifactStep(a)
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
    crate::write_pretty_json(&pack_dir.join("failing_record.json"), failing_record)?;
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
    crate::write_pretty_json(&pack_dir.join("bundle.json"), &bundle)
}

/// Verify every file listed in a [`FixtureDigestManifest`] against its committed
/// BLAKE3/SHA256 digest and write a JSON report (used by `e2e/runner_contract.sh` step 1).
pub fn check_fixture_manifest(manifest_path: &Path, out_path: &Path) -> StepResult {
    let mp = manifest_path.display();
    let Ok(raw) = fs::read_to_string(manifest_path) else {
        return StepResult::fault(format!("[e2e] check-manifest: cannot read `{mp}`\n"));
    };
    let manifest: FixtureDigestManifest = match serde_json::from_str(&raw) {
        Ok(m) => m,
        Err(e) => {
            return StepResult::fault(format!("[e2e] check-manifest: malformed `{mp}`: {e}\n"));
        }
    };
    let base_dir = manifest_path.parent().unwrap_or_else(|| Path::new("."));
    let (mut checked, mut mismatches) = (Vec::new(), 0usize);

    for entry in &manifest.entries {
        let row = match Digest::parse(&entry.digest) {
            Err(err) => {
                mismatches += 1;
                json!({"path": entry.path, "expected": entry.digest, "actual": null, "matched": false, "error": err})
            }
            Ok(exp) => match fs::read(base_dir.join(&entry.path)) {
                Ok(bytes) => {
                    let act = match exp.algorithm() {
                        DigestAlgorithm::Blake3 => Digest::blake3_bytes(&bytes),
                        DigestAlgorithm::Sha256 => Digest::sha256_bytes(&bytes),
                    };
                    let matched = act == exp;
                    mismatches += usize::from(!matched);
                    json!({"path": entry.path, "expected": exp.as_str(), "actual": act.as_str(), "matched": matched})
                }
                Err(err) => {
                    mismatches += 1;
                    json!({"path": entry.path, "expected": exp.as_str(), "actual": null, "matched": false, "error": err.to_string()})
                }
            },
        };
        checked.push(row);
    }
    let report = json!({
        "schema_version": manifest.schema_version, "manifest": mp.to_string(),
        "checked_count": checked.len(), "mismatches": mismatches,
        "all_matched": mismatches == 0 && !checked.is_empty(), "entries": checked,
    });
    if let Err(err) = crate::write_pretty_json(out_path, &report) {
        return StepResult::fault(format!("[e2e] check-manifest: {err}\n"));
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
    Lit(Value),
    Len(String),
    Path(String),
}

fn tokenize_predicate(input: &str) -> Result<Vec<PredToken>, String> {
    let b = input.as_bytes();
    let (mut pos, mut out) = (0usize, Vec::new());
    while pos < b.len() {
        while pos < b.len() && b[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= b.len() {
            break;
        }
        let rest = &input[pos..];
        if rest.starts_with("&&") {
            out.push(PredToken::And);
            pos += 2;
        } else if let Some(op) = ["==", "!=", ">=", "<=", ">", "<"]
            .into_iter()
            .find(|o| rest.starts_with(o))
        {
            out.push(PredToken::Op(op.into()));
            pos += op.len();
        } else if b[pos] == b'"' {
            let (start, mut esc) = (pos, false);
            pos += 1;
            while pos < b.len() {
                let c = b[pos];
                pos += 1;
                if esc {
                    esc = false;
                } else if c == b'\\' {
                    esc = true;
                } else if c == b'"' {
                    break;
                }
            }
            let raw = &input[start..pos];
            let s: String =
                serde_json::from_str(raw).map_err(|e| format!("bad string literal {raw}: {e}"))?;
            out.push(PredToken::Lit(Value::String(s)));
        } else if b[pos].is_ascii_digit()
            || (b[pos] == b'-' && b.get(pos + 1).is_some_and(u8::is_ascii_digit))
        {
            let start = pos;
            pos += 1;
            while pos < b.len() && (b[pos].is_ascii_digit() || b[pos] == b'.') {
                pos += 1;
            }
            let ns = &input[start..pos];
            let val = if ns.contains('.') {
                json!(
                    ns.parse::<f64>()
                        .map_err(|e| format!("bad float `{ns}`: {e}"))?
                )
            } else {
                json!(
                    ns.parse::<i64>()
                        .map_err(|e| format!("bad integer `{ns}`: {e}"))?
                )
            };
            out.push(PredToken::Lit(val));
        } else if let Some(after) = rest.strip_prefix("len(") {
            let close = after.find(')').ok_or("unclosed `len(` expression")?;
            let inner = after[..close].trim();
            if inner.is_empty() {
                return Err("empty `len()` argument".into());
            }
            out.push(PredToken::Len(inner.into()));
            pos += 4 + close + 1;
        } else if b[pos].is_ascii_alphabetic() || b[pos] == b'_' {
            let start = pos;
            while pos < b.len()
                && (b[pos].is_ascii_alphanumeric()
                    || matches!(b[pos], b'_' | b'.' | b'[' | b']' | b'-'))
            {
                pos += 1;
            }
            out.push(PredToken::Path(input[start..pos].into()));
        } else {
            return Err(format!("unexpected token at `{rest}`"));
        }
    }
    Ok(out)
}

fn parse_predicate(input: &str) -> Result<Vec<(PredToken, String, PredToken)>, String> {
    let tokens = tokenize_predicate(input)?;
    if tokens.is_empty() {
        return Err("empty predicate".into());
    }
    tokens
        .split(|t| *t == PredToken::And)
        .map(|parts| match parts {
            [lhs, PredToken::Op(op), rhs] => Ok((lhs.clone(), op.clone(), rhs.clone())),
            [_, bad, _] => Err(format!("expected comparison operator, got {bad:?}")),
            _ => Err(format!(
                "clause must have 3 tokens (<lhs> <op> <rhs>), got {}",
                parts.len()
            )),
        })
        .collect()
}

fn resolve_path<'a>(mut cur: &'a Value, path: &str) -> Option<&'a Value> {
    for seg in path.split('.') {
        if seg.is_empty() {
            return None;
        }
        if let Some((key, rest)) = seg.split_once('[') {
            if !key.is_empty() {
                cur = cur.as_object()?.get(key)?;
            }
            let idx: usize = rest.strip_suffix(']')?.parse().ok()?;
            cur = cur.as_array()?.get(idx)?;
        } else {
            cur = cur.as_object()?.get(seg)?;
        }
    }
    Some(cur)
}

fn eval_operand(ctx: &Value, tok: &PredToken) -> Result<Value, String> {
    match tok {
        PredToken::Lit(v) => Ok(v.clone()),
        PredToken::Len(path) => {
            let val = resolve_path(ctx, path)
                .ok_or_else(|| format!("missing path `{path}` for len()"))?;
            let n = match val {
                Value::Array(a) => a.len(),
                Value::Object(o) => o.len(),
                Value::String(s) => s.len(),
                _ => return Err(format!("path `{path}` has no length")),
            };
            Ok(json!(n))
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
    a == b || (a.is_number() && b.is_number() && a.as_f64() == b.as_f64())
}

/// Evaluate a `<lhs> <op> <rhs>` conjunction predicate against a JSON context.
pub fn evaluate_predicate(ctx: &Value, predicate: &str) -> Result<bool, String> {
    for (lhs, op, rhs) in parse_predicate(predicate)? {
        let (Ok(a), Ok(b)) = (eval_operand(ctx, &lhs), eval_operand(ctx, &rhs)) else {
            return Ok(false);
        };
        let ok = match op.as_str() {
            "==" => json_values_equal(&a, &b),
            "!=" => !json_values_equal(&a, &b),
            ">=" | "<=" | ">" | "<" => {
                let (Some(an), Some(bn)) = (a.as_f64(), b.as_f64()) else {
                    return Ok(false);
                };
                match op.as_str() {
                    ">=" => an >= bn,
                    "<=" => an <= bn,
                    ">" => an > bn,
                    _ => an < bn,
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

/// Hash the exact lines already read by the BD-0053 audit. Never reopen a path
/// or reserialize the JSON. Emit no partial list if a later frame is invalid.
fn cab_digests(mut input: impl BufRead) -> io::Result<String> {
    const MAX_COMMANDS: usize = 14;
    let mut line = Vec::new();
    let mut output = String::new();
    for _ in 0..MAX_COMMANDS {
        line.clear();
        let n = (&mut input)
            .take(MAX_ENVELOPE_BYTES as u64 + 1)
            .read_until(b'\n', &mut line)?;
        if n == 0 {
            break;
        }
        if n > MAX_ENVELOPE_BYTES
            || line.last() != Some(&b'\n')
            || line.iter().all(u8::is_ascii_whitespace)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "expected one bounded Cab line",
            ));
        }
        output.push_str(Digest::blake3_bytes(&line).as_str());
        output.push('\n');
    }
    if output.is_empty() || !input.fill_buf()?.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected 1-14 Cab lines",
        ));
    }
    Ok(output)
}

// ---------------------------------------------------------------- CLI dispatcher

/// Dispatch `frr-harness e2e <subcommand> ...` arguments. Returns `(exit_code, stdout, stderr)`.
/// Never emits exit code `1`.
pub fn run_cli_args(args: &[String]) -> (i32, String, String) {
    let Some(sub) = args.first().map(String::as_str) else {
        return (EXIT_CLI_USAGE, String::new(), E2E_CLI_HELP.into());
    };
    if matches!(sub, "-h" | "--help" | "help") {
        return (EXIT_OK, E2E_CLI_HELP.into(), String::new());
    }
    let rest = &args[1..];
    let use_err = |u: &str| (EXIT_CLI_USAGE, String::new(), format!("[e2e] usage: {u}\n"));
    let res = |r: StepResult| (r.exit_code, String::new(), r.stderr);
    match sub {
        "plan" => cli_plan(rest),
        // A script can discover a failed prerequisite before a child exists.
        // Keep faults, unexecuted rows and the summary under runner ownership.
        "setup-fault" if rest.len() == 3 && !rest[2].trim().is_empty() => {
            match prepare_step(Path::new(&rest[0]), &rest[1], "skipped", None) {
                Ok(mut ctx) => res(ctx.fault(FaultPhase::Setup, &rest[2])),
                Err(fault) => res(fault),
            }
        }
        "setup-fault" => use_err("frr-harness e2e setup-fault <run_dir> <step> <cause>"),
        "cab-digests" if rest.is_empty() => match cab_digests(io::stdin().lock()) {
            Ok(output) => (EXIT_OK, output, String::new()),
            Err(e) => (
                EXIT_FAULT,
                String::new(),
                format!("[e2e] cab-digests: {e}\n"),
            ),
        },
        "cab-digests" => use_err("frr-harness e2e cab-digests < envelopes.ndjson"),
        "cab-step" if rest.len() >= 4 && rest[2] == "--" => {
            res(run_cab_step(Path::new(&rest[0]), &rest[1], &rest[3..]))
        }
        "cab-step" => use_err("frr-harness e2e cab-step <run_dir> <step> -- <cmd> [args...]"),
        "artifact-step" if rest.len() == 4 || (rest.len() > 4 && rest[4] == "--") => {
            let prod = if rest.len() == 4 { &[][..] } else { &rest[5..] };
            res(run_artifact_step(
                Path::new(&rest[0]),
                &rest[1],
                &rest[2],
                &rest[3],
                prod,
            ))
        }
        "artifact-step" if rest.len() >= 4 => (
            EXIT_CLI_USAGE,
            String::new(),
            "[e2e] artifact-step expects `--` before optional producer command\n".into(),
        ),
        "artifact-step" => use_err(
            "frr-harness e2e artifact-step <run_dir> <step> <object> <expected-digest|predicate> [-- <producer> [args...]]",
        ),
        "skip" if rest.len() == 3 => res(run_skip_step(Path::new(&rest[0]), &rest[1], &rest[2])),
        "skip" => use_err("frr-harness e2e skip <run_dir> <step> <reason>"),
        "interrupt" if rest.len() >= 2 => {
            match parse_kv_flags(&rest[2..], "interrupt", &["--step", "--signal"]) {
                Ok(fl) => res(record_interruption(
                    Path::new(&rest[0]),
                    &rest[1],
                    fl.get("--step").copied(),
                    fl.get("--signal").copied(),
                )),
                Err(e) => e,
            }
        }
        "interrupt" => {
            use_err("frr-harness e2e interrupt <run_dir> <cause> [--step <step>] [--signal <sig>]")
        }
        "finish" if rest.len() == 1 => res(finish_run(Path::new(&rest[0]))),
        "finish" => use_err("frr-harness e2e finish <run_dir>"),
        "check-manifest" if rest.len() == 2 => res(check_fixture_manifest(
            Path::new(&rest[0]),
            Path::new(&rest[1]),
        )),
        "check-manifest" => {
            use_err("frr-harness e2e check-manifest <manifest.json> <out_report.json>")
        }
        other => (
            EXIT_CLI_USAGE,
            String::new(),
            format!("[e2e] unknown subcommand `{other}`\n\n{E2E_CLI_HELP}"),
        ),
    }
}

fn cli_err(code: i32, msg: impl Into<String>) -> (i32, String, String) {
    (code, String::new(), msg.into())
}

fn parse_kv_flags<'a>(
    args: &'a [String],
    cmd: &str,
    allowed: &[&str],
) -> Result<BTreeMap<&'a str, &'a str>, (i32, String, String)> {
    let (mut out, mut i) = (BTreeMap::new(), 0);
    while i < args.len() {
        let f = args[i].as_str();
        if !allowed.contains(&f) {
            return Err(cli_err(
                EXIT_CLI_USAGE,
                format!("[e2e] unexpected argument to `{cmd}`: `{f}`\n"),
            ));
        }
        let Some(v) = args.get(i + 1) else {
            let need = if f == "--spec" {
                "a file path or `-`"
            } else {
                "a value"
            };
            return Err(cli_err(
                EXIT_CLI_USAGE,
                format!("[e2e] {f} requires {need}\n"),
            ));
        };
        out.insert(f, v.as_str());
        i += 2;
    }
    Ok(out)
}

fn cli_plan(args: &[String]) -> (i32, String, String) {
    let Some(run_dir) = args.first() else {
        return cli_err(
            EXIT_CLI_USAGE,
            "[e2e] usage: frr-harness e2e plan <run_dir> --spec <file|-> [--script <name>] [--run-id <id>]\n",
        );
    };
    let flags = match parse_kv_flags(&args[1..], "plan", &["--spec", "--script", "--run-id"]) {
        Ok(f) => f,
        Err(e) => return e,
    };
    let load = || -> Result<PlanSpec, String> {
        let raw = match flags.get("--spec").copied() {
            Some("-") | None => {
                let mut buf = String::new();
                io::stdin()
                    .read_to_string(&mut buf)
                    .map_err(|e| format!("failed reading plan spec from stdin: {e}"))?;
                buf
            }
            Some(p) => {
                fs::read_to_string(p).map_err(|e| format!("cannot read plan spec `{p}`: {e}"))?
            }
        };
        serde_json::from_str(&raw).map_err(|e| format!("invalid plan spec JSON: {e}"))
    };
    let spec = match load() {
        Ok(s) => s,
        Err(e) => return cli_err(EXIT_FAULT, format!("[e2e] setup fault: {e}\n")),
    };
    let r = init_plan(
        Path::new(run_dir),
        spec,
        flags.get("--script").copied(),
        flags.get("--run-id").copied(),
    );
    (r.exit_code, String::new(), r.stderr)
}

#[cfg(test)]
mod capture_tests {
    use super::*;

    #[test]
    fn drain_retries_interrupts_but_rejects_incomplete_reads() {
        struct InterruptedOnce(bool);
        impl Read for InterruptedOnce {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                if std::mem::take(&mut self.0) {
                    Err(io::ErrorKind::Interrupted.into())
                } else {
                    Ok(0)
                }
            }
        }
        struct Fault;
        impl Read for Fault {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("capture fault"))
            }
        }
        let input = InterruptedOnce(true).chain(&b"ok"[..]);
        assert_eq!(
            drain_bounded(Some(input), 2).unwrap(),
            (b"ok".to_vec(), false)
        );
        let partial = (&b"ok"[..]).chain(Fault);
        let err = drain_bounded(Some(partial), 2).unwrap_err();
        eprintln!("error after a full prefix: {err}");
        assert_eq!(err.to_string(), "capture fault");
    }
}
