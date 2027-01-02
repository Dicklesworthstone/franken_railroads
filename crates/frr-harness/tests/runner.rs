//! BD-0049 unit tests for the §45.2 e2e runner contract (`crates/frr-harness/src/runner.rs`).
//!
//! Twelve required unit tests from the BD-0049 test table, covering:
//! 1. `runner_failing_step_stops` (kills `mut-run-continue-after-fail`)
//! 2. `runner_expected_refusal_passes`
//! 3. `runner_missing_executable_fails`
//! 4. `runner_wrong_refusal_fails`
//! 5. `runner_failed_assertion_fails`
//! 6. `runner_byte_cap_keeps_summary`
//! 7. `runner_interruption_recorded`
//! 8. `runner_summary_not_script_writable` (kills `mut-run-script-summary`)
//! 9. `runner_artifact_step_digest`
//! 10. `runner_exit_one_rejected` (kills `mut-run-exit1-ok`)
//! 11. `runner_producer_child_faults`
//! 12. `runner_plant_recorded`

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use frr_harness::e2elog::{
    Digest, FaultPhase, LogRecord, PlannedStep, PlannedStepKind, StepVerdict, ValidationVerdict,
    ViolationKind, validate_run_dir,
};
use frr_harness::runner::{
    EXIT_FAULT, EXIT_OK, EXIT_UNMET, PlanSpec, TRUNCATION_MARKER, finish_run, init_plan,
    run_artifact_step, run_cab_step,
};
use serde_json::{Value, json};

static RUN_SEQ: AtomicU64 = AtomicU64::new(0);

fn fresh_run_dir(label: &str) -> PathBuf {
    let seq = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("bd0049_runner_tests")
        .join(format!("{label}_{pid}_{seq}_{nanos}"));
    fs::create_dir_all(&dir).expect("create unique scratch run dir");
    dir
}

fn harness_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_frr-harness"))
}

#[test]
fn setup_failure_before_launch_keeps_the_denominator() {
    let dir = fresh_run_dir("setup-fault");
    let spec = self_test_spec(
        "setup_failure",
        vec![
            cab_planned("robot_docs", 0, None, None),
            cab_planned("later", 0, None, None),
        ],
    );
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
    let output = Command::new(harness_bin())
        .args(["e2e", "setup-fault"])
        .arg(&dir)
        .args(["robot_docs", "nonempty HOME"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(EXIT_FAULT));
    assert_eq!(finish_run(&dir).exit_code, EXIT_FAULT);
    let records = read_jsonl_values(&dir);
    assert_eq!(records.len(), 3);
    assert_eq!(records[0]["phase"], "setup");
    assert_eq!(records[0]["cause"], "nonempty HOME");
    assert_eq!(records[1]["verdict"], "unexecuted");
    assert_eq!(records[2]["first_failing"], "robot_docs");
    assert_eq!(records[2]["passed"], 0);
    assert!(matches!(
        validate_run_dir(&dir).verdict,
        ValidationVerdict::Valid { met: false, .. }
    ));
    eprintln!("setup fault before first Cab launch, one unexecuted, zero passes");
}

fn stub_frr_path() -> PathBuf {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/e2e/bin/frr");
    assert!(p.is_file(), "fixture stub must exist at `{}`", p.display());
    p
}

fn stub_frr_str() -> String {
    stub_frr_path().to_string_lossy().into_owned()
}

fn cab_planned(
    step: &str,
    expected_exit: i32,
    expected_refusal: Option<&str>,
    predicate: Option<&str>,
) -> PlannedStep {
    PlannedStep {
        step: step.to_owned(),
        kind: Some(PlannedStepKind::CabStep),
        required: true,
        stateful: false,
        object: None,
        expected_digest: None,
        predicate: predicate.map(str::to_owned),
        expected_exit: Some(expected_exit),
        expected_refusal: expected_refusal.map(str::to_owned),
        binary: None,
        command: None,
        fixture_id: None,
        record: Vec::new(),
    }
}

fn artifact_planned(
    step: &str,
    object: &str,
    expected_digest: Option<&str>,
    predicate: Option<&str>,
) -> PlannedStep {
    PlannedStep {
        step: step.to_owned(),
        kind: Some(PlannedStepKind::ArtifactStep),
        required: true,
        stateful: false,
        object: Some(object.to_owned()),
        expected_digest: expected_digest.map(str::to_owned),
        predicate: predicate.map(str::to_owned),
        expected_exit: None,
        expected_refusal: None,
        binary: None,
        command: None,
        fixture_id: None,
        record: Vec::new(),
    }
}

fn self_test_spec(script: &str, steps: Vec<PlannedStep>) -> PlanSpec {
    PlanSpec {
        run_id: Some(format!("{script}-run")),
        script: Some(script.to_owned()),
        bead: "BD-0049".to_owned(),
        self_test: true,
        frr_binary: Some("crates/frr-harness/fixtures/e2e/bin/frr".to_owned()),
        secret_values: Vec::new(),
        byte_budget: None,
        summary_reserve_bytes: None,
        interruption_reserve_bytes: None,
        plant: None,
        reruns: None,
        breakdown: None,
        steps,
    }
}

fn read_jsonl_values(run_dir: &Path) -> Vec<Value> {
    let raw = fs::read_to_string(run_dir.join("log.jsonl")).expect("read log.jsonl");
    raw.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<Value>(l).expect("valid json line"))
        .collect()
}

fn run_harness_cli(
    args: &[&str],
    envs: &[(&str, &str)],
    remove_envs: &[&str],
) -> (i32, String, String) {
    let mut cmd = Command::new(harness_bin());
    cmd.args(args);
    for key in remove_envs {
        cmd.env_remove(key);
    }
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("spawn frr-harness CLI");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    for line in stderr.lines() {
        if line.contains("MUTANT_ACTIVATED:") {
            eprintln!("{line}");
        }
    }
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr,
    )
}

#[test]
fn runner_failing_step_stops() {
    let dir = fresh_run_dir("failing_step_stops");
    let frr = stub_frr_str();
    let spec = self_test_spec(
        "test_stop_rule",
        vec![
            cab_planned("step1_flags", 0, None, None),
            cab_planned("step2_wrong_refusal", 4, Some("RC-313"), None),
            cab_planned("step3_after", 0, None, None),
            cab_planned("step4_after", 0, None, None),
        ],
    );
    let init = init_plan(&dir, spec, None, None);
    assert_eq!(init.exit_code, EXIT_OK, "init_plan failed: {}", init.stderr);

    // Emulate e2e/lib/runner.sh's stop-on-nonzero loop.
    let invocations: [(&str, Vec<String>); 4] = [
        ("step1_flags", vec![frr.clone(), "flags".to_owned()]),
        (
            "step2_wrong_refusal",
            vec![frr.clone(), "check-refusal".to_owned()],
        ),
        ("step3_after", vec![frr.clone(), "flags".to_owned()]),
        ("step4_after", vec![frr, "state-check".to_owned()]),
    ];

    let mut stopped_at: Option<&str> = None;
    for (step_id, argv) in &invocations {
        let res = run_cab_step(&dir, step_id, argv);
        if res.exit_code != EXIT_OK {
            stopped_at = Some(step_id);
            break;
        }
    }

    let fin = finish_run(&dir);
    let report = validate_run_dir(&dir);
    assert_eq!(
        stopped_at,
        Some("step2_wrong_refusal"),
        "failing step 2 must stop the script before steps 3-4 execute; finish={fin:?}, verdict={:?}",
        report.verdict
    );
    assert_eq!(
        fin.exit_code, EXIT_UNMET,
        "failing step must exit non-zero (CV-4 exit 2): {}",
        fin.stderr
    );
    assert!(
        matches!(report.verdict, ValidationVerdict::Valid { met: false, .. }),
        "log must validate as Valid(met=false), got {:?}",
        report.verdict
    );

    let mut step2_refusal = None;
    let mut step3_verdict = None;
    let mut step4_verdict = None;
    let mut summary = None;
    for rec in &report.records {
        match rec {
            LogRecord::CabStep(c) if c.step == "step2_wrong_refusal" => {
                assert_eq!(c.verdict, StepVerdict::Fail, "step2 must record fail");
                step2_refusal = c.refusal_code.clone();
            }
            LogRecord::CabStep(c) if c.step == "step3_after" => {
                step3_verdict = Some(c.verdict);
            }
            LogRecord::CabStep(c) if c.step == "step4_after" => {
                step4_verdict = Some(c.verdict);
            }
            LogRecord::Summary(s) => summary = Some(s.clone()),
            _ => {}
        }
    }

    assert_eq!(
        step2_refusal.as_deref(),
        Some("RC-617"),
        "observed refusal code RC-617 must be logged on failing step 2"
    );
    assert_eq!(
        step3_verdict,
        Some(StepVerdict::Unexecuted),
        "step 3 must be recorded unexecuted after step 2 fails"
    );
    assert_eq!(
        step4_verdict,
        Some(StepVerdict::Unexecuted),
        "step 4 must be recorded unexecuted after step 2 fails"
    );

    let sum = summary.expect("summary record must be present");
    assert_eq!(sum.denominator, 4);
    assert_eq!(sum.passed, 1);
    assert_eq!(sum.failed, 1);
    assert_eq!(sum.unexecuted, 2);
    assert_eq!(sum.first_failing.as_deref(), Some("step2_wrong_refusal"));
    assert!(
        dir.join("crash_pack/bundle.json").is_file()
            && dir.join("crash_pack/failing_record.json").is_file(),
        "crash pack replay bundle must be retained on failing step"
    );
}

#[test]
fn runner_expected_refusal_passes() {
    let dir = fresh_run_dir("expected_refusal_passes");
    let frr = stub_frr_str();
    let spec = self_test_spec(
        "test_expected_refusal",
        vec![
            cab_planned("expected_refusal", 4, Some("RC-617"), None),
            cab_planned("next_assertion", 0, None, Some("state.ready == true")),
        ],
    );
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);

    let r1 = run_cab_step(
        &dir,
        "expected_refusal",
        &[frr.clone(), "check-refusal".to_owned()],
    );
    assert_eq!(
        r1.exit_code, EXIT_OK,
        "planned typed refusal RC-617 (exit 4) must pass its step: {}",
        r1.stderr
    );

    let r2 = run_cab_step(&dir, "next_assertion", &[frr, "state-check".to_owned()]);
    assert_eq!(
        r2.exit_code, EXIT_OK,
        "next assertion step after expected refusal must run and pass: {}",
        r2.stderr
    );

    let fin = finish_run(&dir);
    assert_eq!(fin.exit_code, EXIT_OK, "finish failed: {}", fin.stderr);

    let report = validate_run_dir(&dir);
    assert!(
        matches!(report.verdict, ValidationVerdict::Valid { met: true, .. }),
        "expected Valid(met=true), got {:?}",
        report.verdict
    );

    let mut saw_refusal_pass = false;
    let mut saw_next_pass = false;
    for rec in &report.records {
        if let LogRecord::CabStep(c) = rec {
            if c.step == "expected_refusal" {
                assert_eq!(c.exit_code, Some(4));
                assert_eq!(c.refusal_code.as_deref(), Some("RC-617"));
                assert_eq!(c.verdict, StepVerdict::Pass);
                saw_refusal_pass = true;
            } else if c.step == "next_assertion" {
                assert_eq!(c.exit_code, Some(0));
                assert_eq!(c.verdict, StepVerdict::Pass);
                saw_next_pass = true;
            }
        }
    }
    assert!(saw_refusal_pass && saw_next_pass);
}

#[test]
fn runner_missing_executable_fails() {
    let dir = fresh_run_dir("missing_executable_fails");
    let spec = self_test_spec(
        "test_missing_exec",
        vec![
            cab_planned("missing_bin", 0, None, None),
            cab_planned("after_missing", 0, None, None),
        ],
    );
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);

    let r1 = run_cab_step(
        &dir,
        "missing_bin",
        &[
            "/nonexistent/frr-missing-executable-bd0049".to_owned(),
            "flags".to_owned(),
        ],
    );
    assert_eq!(
        r1.exit_code, EXIT_FAULT,
        "missing binary must return CV-4 exit 3: {}",
        r1.stderr
    );

    let fin = finish_run(&dir);
    assert_eq!(
        fin.exit_code, EXIT_FAULT,
        "run with launch runner_fault must exit 3: {}",
        fin.stderr
    );

    let report = validate_run_dir(&dir);
    assert!(
        matches!(report.verdict, ValidationVerdict::Valid { met: false, .. }),
        "log with runner_fault must validate structurally as unmet, got {:?}",
        report.verdict
    );

    let mut saw_launch_fault = false;
    let mut saw_unexecuted = false;
    for rec in &report.records {
        match rec {
            LogRecord::RunnerFault(f) if f.step == "missing_bin" => {
                assert_eq!(f.phase, FaultPhase::Launch);
                saw_launch_fault = true;
            }
            LogRecord::CabStep(c) if c.step == "after_missing" => {
                assert_eq!(c.verdict, StepVerdict::Unexecuted);
                saw_unexecuted = true;
            }
            LogRecord::Summary(s) => {
                assert_eq!(s.faults, Some(1));
                assert_eq!(s.failed, 1);
                assert_eq!(s.unexecuted, 1);
                assert_eq!(s.first_failing.as_deref(), Some("missing_bin"));
            }
            _ => {}
        }
    }
    assert!(saw_launch_fault, "must log runner_fault with phase launch");
    assert!(saw_unexecuted, "remaining step must be unexecuted");
}

// BDX-0055: force a real filesystem error while leaving the log writable.
// This exercises the harness self-test contract, not a live Cab session.
fn assert_capture_fault(dir: &Path, step: &str, object: &str) {
    assert_eq!(finish_run(dir).exit_code, EXIT_FAULT, "{object}");
    let report = validate_run_dir(dir);
    eprintln!("capture {step}/{object}: {:?}", report.verdict);
    assert!(matches!(
        report.verdict,
        ValidationVerdict::Valid { met: false, .. }
    ));
    let records = read_jsonl_values(dir);
    assert_eq!(records.len(), 3, "{records:?}");
    assert_eq!(records[0]["tag"], "runner_fault");
    assert_eq!(records[0]["step"], step);
    assert_eq!(records[0]["phase"], "output");
    assert!(records[0]["cause"].as_str().unwrap().contains(object));
    assert_eq!(records[1]["step"], "later");
    assert_eq!(records[1]["verdict"], "unexecuted");
    assert_eq!(records[2]["tag"], "summary");
    assert_eq!(records[2]["first_failing"], step);
    assert_eq!(records[2]["faults"], 1);
    assert_eq!(records[2]["passed"], 0);
    assert_eq!(records[2]["unexecuted"], 1);
}

#[test]
fn runner_capture_write_fault() {
    for object in ["envelope.json", "stderr.diag"] {
        let dir = fresh_run_dir("cab_capture");
        let spec = self_test_spec(
            "test_capture",
            vec![
                cab_planned("accepted_refusal", 4, Some("RC-617"), None),
                cab_planned("later", 0, None, None),
            ],
        );
        assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
        fs::create_dir_all(dir.join("steps/accepted_refusal").join(object)).unwrap();
        let result = run_cab_step(
            &dir,
            "accepted_refusal",
            &[stub_frr_str(), "check-refusal".to_owned()],
        );
        assert_eq!(result.exit_code, EXIT_FAULT, "{object}: {}", result.stderr);
        assert_capture_fault(&dir, "accepted_refusal", object);
    }
}

#[test]
fn fault_propagation() {
    let dir = fresh_run_dir("diagnostic_persistence");
    let spec = self_test_spec(
        "test_diagnostic_persistence",
        vec![
            cab_planned("refusal", 4, Some("RC-617"), None),
            cab_planned("later", 0, None, None),
        ],
    );
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
    fs::create_dir_all(dir.join("steps/refusal/stderr.diag")).unwrap();
    let refusal = run_cab_step(&dir, "refusal", &[stub_frr_str(), "check-refusal".into()]);
    assert_eq!(refusal.exit_code, EXIT_FAULT, "{}", refusal.stderr);
    let later = run_cab_step(&dir, "later", &[stub_frr_str(), "flags".into()]);
    assert_eq!(later.exit_code, EXIT_UNMET, "{}", later.stderr);
    assert!(!dir.join("steps/later").exists());
    assert_capture_fault(&dir, "refusal", "stderr.diag");
    let records = read_jsonl_values(&dir);
    for (key, expected) in [("denominator", 2), ("failed", 1), ("skipped", 0)] {
        assert_eq!(records[2][key], expected);
    }
    let pack = dir.join("crash_pack");
    let read = |file: &str| -> Value {
        serde_json::from_slice(&fs::read(pack.join(file)).unwrap()).unwrap()
    };
    let plan = fs::read(dir.join("plan.json")).unwrap();
    let bundle = read("bundle.json");
    assert_eq!(fs::read(pack.join("plan.json")).unwrap(), plan);
    assert_eq!(read("failing_record.json"), records[0]);
    assert_eq!(bundle["failing_step"], "refusal");
    assert_eq!(bundle["run_id"], records[0]["run_id"]);
    assert_eq!(bundle["plan_digest"], Digest::blake3_bytes(&plan).as_str());
    eprintln!("output fault retained the plan and failing record, zero passes, one unexecuted");
}

#[test]
fn runner_producer_diag_fault() {
    let dir = fresh_run_dir("producer_capture");
    let spec = self_test_spec(
        "test_producer_capture",
        vec![
            artifact_planned("produce", "out.json", None, Some("ready == true")),
            cab_planned("later", 0, None, None),
        ],
    );
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
    fs::create_dir_all(dir.join("steps/produce/producer.diag")).unwrap();
    let result = run_artifact_step(
        &dir,
        "produce",
        "out.json",
        "ready == true",
        &[
            "/bin/sh".to_owned(),
            "-c".to_owned(),
            r#"printf '{"ready":true}' > out.json"#.to_owned(),
        ],
    );
    assert_eq!(result.exit_code, EXIT_FAULT, "{}", result.stderr);
    assert_eq!(
        fs::read_to_string(dir.join("out.json")).unwrap(),
        r#"{"ready":true}"#
    );
    assert_capture_fault(&dir, "produce", "producer.diag");
}

#[test]
fn runner_cab_stdout_cannot_pass_on_a_valid_truncated_prefix() {
    // The runner fixture emits a valid envelope. Pad it to the limit, then
    // cross the boundary with one additional byte in the negative case.
    for extra in [0, 1] {
        let dir = fresh_run_dir("cab_stdout_limit");
        let mut steps = vec![cab_planned("boundary", 0, None, None)];
        if extra == 1 {
            steps.push(cab_planned("later", 0, None, None));
        }
        let spec = self_test_spec("test_stdout_limit", steps);
        assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
        let result = run_cab_step(
            &dir,
            "boundary",
            &[
                "/bin/sh".into(),
                "-c".into(),
                r#"line=$("$1" flags) || exit 2
                   printf '%s%*s\n' "$line" "$((4194304 - ${#line} - 1 + $2))" ''"#
                    .into(),
                "pad".into(),
                stub_frr_str(),
                extra.to_string(),
            ],
        );
        eprintln!("Cab stdout 4 MiB + {extra}: {}", result.stderr);
        let path = dir.join("steps/boundary/envelope.json");
        if extra == 0 {
            assert_eq!(result.exit_code, EXIT_OK);
            assert_eq!(fs::metadata(path).unwrap().len(), 4 << 20);
            assert_eq!(finish_run(&dir).exit_code, EXIT_OK);
        } else {
            assert_eq!(result.exit_code, EXIT_FAULT);
            assert!(!path.exists());
            assert_capture_fault(&dir, "boundary", "envelope.json");
        }
    }
}

#[test]
fn runner_capture_state_integrity() {
    let start = |label: &str| {
        let dir = fresh_run_dir(label);
        let spec = self_test_spec(label, vec![cab_planned("flags", 0, None, None)]);
        assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
        dir
    };
    let run = |path: &Path| run_cab_step(path, "flags", &[stub_frr_str(), "flags".into()]);

    let clean = start("test_complete_state");
    assert_eq!(run(&clean).exit_code, EXIT_OK);
    assert_eq!(finish_run(&clean).exit_code, EXIT_OK);
    assert_eq!(finish_run(&clean).exit_code, EXIT_OK);
    assert_eq!(read_jsonl_values(&clean).len(), 2, "only one summary");

    // Losing the state after a failure must not permit another launch.
    let dir = fresh_run_dir("test_broken_stop");
    let spec = self_test_spec(
        "test_broken_stop",
        vec![
            cab_planned("fail", 4, Some("RC-617"), None),
            cab_planned("flags", 0, None, None),
        ],
    );
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
    assert_eq!(
        run_cab_step(&dir, "fail", &[stub_frr_str(), "flags".into()]).exit_code,
        EXIT_UNMET
    );
    OpenOptions::new()
        .append(true)
        .open(dir.join("runner_state.json"))
        .unwrap()
        .write_all(b"broken state")
        .unwrap();
    let blocked = run(&dir);
    assert_eq!(blocked.exit_code, EXIT_FAULT);
    assert!(blocked.stderr.contains("runner_state.json"));
    assert!(!dir.join("steps/flags").exists());
    assert_eq!(finish_run(&dir).exit_code, EXIT_FAULT);
    assert_eq!(read_jsonl_values(&dir).len(), 1);

    // Preserve the original state in this fresh fixture. The child blocks the
    // next write *after* launch and still emits a valid Cab envelope.
    let dir = start("test_state_collision");
    let result = run_cab_step(&dir, "flags", &[
        "/bin/sh".into(), "-c".into(),
        r#"mv runner_state.json initial-state.json && mkdir runner_state.json && exec "$1" flags"#.into(),
        "state_fixture".into(), stub_frr_str(),
    ]);
    assert_eq!(result.exit_code, EXIT_FAULT, "{}", result.stderr);
    assert!(dir.join("initial-state.json").is_file());
    assert!(dir.join("steps/flags/envelope.json").is_file());
    let records = read_jsonl_values(&dir);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["tag"], "runner_fault");
    assert_eq!(records[0]["phase"], "output");
    assert!(
        records[0]["cause"]
            .as_str()
            .unwrap()
            .contains("runner_state.json")
    );
    assert_eq!(finish_run(&dir).exit_code, EXIT_FAULT);

    // A summary must not claim a manifest that failed to materialize.
    let dir = start("test_manifest_collision");
    assert_eq!(run(&dir).exit_code, EXIT_OK);
    fs::create_dir(dir.join("run_manifest.json")).unwrap();
    let result = finish_run(&dir);
    assert_eq!(result.exit_code, EXIT_FAULT);
    assert!(result.stderr.contains("run_manifest.json"));
    assert_eq!(read_jsonl_values(&dir).len(), 1, "no successful summary");
    eprintln!(
        "state control finished twice with one summary; corrupt stop, blocked state write and blocked manifest refused"
    );
}

#[test]
fn runner_cab_digest_audit() {
    let dir = fresh_run_dir("cab_digests");
    let run = |name: &str, bytes: &[u8]| {
        let path = dir.join(name);
        fs::write(&path, bytes).unwrap();
        Command::new(harness_bin())
            .args(["e2e", "cab-digests"])
            .stdin(fs::File::open(path).unwrap())
            .output()
            .unwrap()
    };
    const CAP: usize = 4 << 20;
    let mut frames = b"{}\n{} \n{}\r\n".to_vec();
    frames.extend(b"{}\n".repeat(10));
    frames.extend_from_slice(b"{}");
    frames.resize(frames.len() + CAP - 3, b' ');
    frames.push(b'\n');
    let good = run("full", &frames);
    assert_eq!(good.status.code(), Some(EXIT_OK), "{good:?}");
    let expected: String = frames
        .split_inclusive(|b| *b == b'\n')
        .map(|line| format!("{}\n", Digest::blake3_bytes(line).as_str()))
        .collect();
    assert_eq!(good.stdout, expected.as_bytes());
    frames.insert(frames.len() - 1, b' ');
    for (name, bytes) in [
        ("empty", Vec::new()),
        ("short", b"{}\n{}".to_vec()),
        ("blank", b"{}\n \n".to_vec()),
        ("extra", b"{}\n".repeat(15)),
        ("oversize", frames),
    ] {
        let bad = run(name, &bytes);
        assert_eq!(bad.status.code(), Some(EXIT_FAULT), "{name}: {bad:?}");
        assert!(bad.stdout.is_empty(), "partial digest list for {name}");
    }

    // Generate complete, empty and sampled diagnostics through real child
    // pipes. The Python audit below consumes these retained bytes and digests.
    let inputs = dir.join("diagnostics");
    let mut spec = self_test_spec(
        "test_stderr",
        vec![
            cab_planned("verbs", 0, None, None),
            cab_planned("help", 0, None, None),
            cab_planned("noisy", 0, None, None),
        ],
    );
    spec.secret_values = vec!["MASKME".into()];
    spec.byte_budget = Some(16384);
    assert_eq!(init_plan(&inputs, spec, None, None).exit_code, EXIT_OK);
    let masked = run_cab_step(
        &inputs,
        "verbs",
        &[
            "/bin/sh".into(),
            "-c".into(),
            r#"printf '\377:MASKME\r\n' >&2; exec "$1" flags"#.into(),
            "diagnostic".into(),
            stub_frr_str(),
        ],
    );
    assert_eq!(masked.exit_code, EXIT_OK, "{}", masked.stderr);
    for (step, verb) in [("help", "flags"), ("noisy", "flood")] {
        let result = run_cab_step(&inputs, step, &[stub_frr_str(), verb.into()]);
        assert_eq!(result.exit_code, EXIT_OK, "{}", result.stderr);
    }
    // An ordinary bounded harness run may finish with a diagnostic sample.
    assert_eq!(finish_run(&inputs).exit_code, EXIT_OK);
    assert_eq!(
        fs::read(inputs.join("steps/verbs/stderr.diag")).unwrap(),
        b"\xff:******\r\n"
    );
    assert!(
        fs::read(inputs.join("steps/help/stderr.diag"))
            .unwrap()
            .is_empty()
    );
    let state: Value =
        serde_json::from_slice(&fs::read(inputs.join("runner_state.json")).unwrap()).unwrap();
    assert_eq!(
        state["cab_stderr_sha256"]["verbs"],
        Digest::sha256_bytes(b"\xff:******\r\n").as_str()
    );
    assert_eq!(
        state["cab_stderr_sha256"]["help"],
        Digest::sha256_bytes(b"").as_str()
    );
    assert_eq!(state["cab_stderr_sha256"].get("noisy"), Some(&Value::Null));

    // Exercise the production Python-to-Rust subprocess and evaluate the actual
    // shell predicate on synthetic wire controls, without running the Cab itself.
    let e2e = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../e2e");
    let result = Command::new("python3")
        .args([
            "-IB",
            "-c",
            "import runpy, sys; runpy.run_path(sys.argv[1])['exercise_native_audit'](sys.argv[2])",
        ])
        .arg(e2e.join("lib/test_cab_cli.py"))
        .arg(&dir)
        .env("FRR_HARNESS_BIN", harness_bin())
        .output()
        .expect("run the Cab audit with python3");
    assert!(result.status.success(), "{result:?}");
    let replay = Command::new("python3")
        .arg("-IB")
        .arg(e2e.join("lib/test_cab_replay.py"))
        .env("CAB_AUDIT_SCRATCH", &dir)
        .env("FRR_HARNESS_BIN", harness_bin())
        .output()
        .expect("run Cab replay unit cases with python3");
    let output = String::from_utf8_lossy(&replay.stderr);
    eprintln!("{output}");
    assert!(replay.status.success(), "{replay:?}");
    for name in [
        "test_exact_capture_digest",
        "test_swapped_captures",
        "test_refusal_capture",
        "test_existing_digest_binding",
        "test_capture_pair_attribution",
        "test_duplicate_payload_pair",
        "test_line_ending_bound",
        "test_exact_read_cap",
        "test_broken_lineage",
        "test_timing_comparator",
        "test_hosted_plants_require_the_named_cause",
    ] {
        assert!(
            output
                .lines()
                .any(|line| line.starts_with(name) && line.ends_with("... ok")),
            "native Cab replay case did not pass: {name}"
        );
    }
    let shell = fs::read_to_string(e2e.join("m0_cab_cli.sh")).unwrap();
    let p15 = shell
        .lines()
        .find_map(|line| line.strip_prefix("P15='")?.strip_suffix('\''))
        .unwrap();
    let summary = |case: &str| -> Value {
        serde_json::from_slice(&fs::read(dir.join(case).join("envelopes.json")).unwrap()).unwrap()
    };
    let mut intact = summary("intact");
    let damaged = summary("damaged");
    eprintln!("Cab capture self-test: intact={intact} damaged={damaged}");
    assert!(frr_harness::runner::evaluate_predicate(&intact, p15).unwrap());
    assert_eq!(intact["verified_stderr"], 14);
    intact["verified_stderr"] = json!(13);
    assert!(!frr_harness::runner::evaluate_predicate(&intact, p15).unwrap());
    intact["verified_stderr"] = json!(14);
    assert_eq!(intact["verified_digests"], 14);
    intact["verified_digests"] = json!(13);
    assert!(!frr_harness::runner::evaluate_predicate(&intact, p15).unwrap());
    assert_eq!(damaged["verified_digests"], 12);
    assert_eq!(
        damaged["capture_errors"],
        json!([
            "output digest mismatch: verbs",
            "output digest mismatch: help"
        ])
    );
    assert!(!frr_harness::runner::evaluate_predicate(&damaged, p15).unwrap());
    for (case, error) in [
        ("cleared", "stderr digest mismatch: verbs"),
        ("changed", "stderr digest mismatch: verbs"),
        ("sampled", "truncated stderr: verbs"),
    ] {
        let result = summary(case);
        eprintln!("Cab diagnostic self-test: {case}={result}");
        assert_eq!(result["verified_digests"], 14);
        assert_eq!(result["verified_stderr"], 13);
        assert_eq!(result["capture_errors"], json!([error]));
        assert!(!frr_harness::runner::evaluate_predicate(&result, p15).unwrap());
    }
}

#[test]
fn runner_masks_declared_values_in_diagnostics() {
    // Synthetic values only. Both streams pass through real child pipes and
    // files. Splitting a value across producer stdout/stderr must also work.
    let dir = fresh_run_dir("masked_diagnostics");
    let mut spec = self_test_spec(
        "test_diag_mask",
        vec![
            cab_planned("request", 0, None, None),
            artifact_planned("report", "out.json", None, Some("ready == true")),
        ],
    );
    spec.secret_values = vec!["MASKME".into(), "ME_TOO".into()];
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
    let result = run_cab_step(
        &dir,
        "request",
        &[
            "/bin/sh".into(),
            "-c".into(),
            r#"printf '\377:MASKME_TOO:ok' >&2; exec "$1" flags"#.into(),
            "diagnostic".into(),
            stub_frr_str(),
        ],
    );
    assert_eq!(result.exit_code, EXIT_OK, "{}", result.stderr);
    let result = run_artifact_step(
        &dir,
        "report",
        "out.json",
        "ready == true",
        &[
            "/bin/sh".into(),
            "-c".into(),
            r#"printf 'before:MAS'; printf 'KME:after' >&2; printf '{"ready":true}' > out.json"#
                .into(),
        ],
    );
    assert_eq!(result.exit_code, EXIT_OK, "{}", result.stderr);
    assert_eq!(finish_run(&dir).exit_code, EXIT_OK);
    let cab = fs::read(dir.join("steps/request/stderr.diag")).unwrap();
    let producer = fs::read(dir.join("steps/report/producer.diag")).unwrap();
    assert_eq!(cab, b"\xff:**********:ok");
    assert_eq!(producer, b"before:******:after");
    let records = read_jsonl_values(&dir);
    assert_eq!(records[0]["verb"], "[REDACTED]");
    assert_eq!(
        records.last().unwrap()["budget"]["sampled_bytes_admitted"],
        (cab.len() + producer.len()) as u64
    );
    eprintln!("both diagnostic streams masked, admitted bytes unchanged");

    // A short diagnostic sample can cut through the middle of a value.
    let dir = fresh_run_dir("masked_prefix");
    let mut spec = self_test_spec("test_diag_cut", vec![cab_planned("short", 0, None, None)]);
    spec.secret_values = vec!["MASKME".into()];
    spec.byte_budget = Some(8196);
    spec.summary_reserve_bytes = Some(4096);
    spec.interruption_reserve_bytes = Some(4096);
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
    let result = run_cab_step(
        &dir,
        "short",
        &[
            "/bin/sh".into(),
            "-c".into(),
            r#"printf ':MASKME' >&2; exec "$1" flags"#.into(),
            "diagnostic".into(),
            stub_frr_str(),
        ],
    );
    assert_eq!(result.exit_code, EXIT_OK, "{}", result.stderr);
    assert_eq!(finish_run(&dir).exit_code, EXIT_OK);
    assert_eq!(
        fs::read(dir.join("steps/short/stderr.diag")).unwrap(),
        b":***"
    );
    assert_eq!(
        read_jsonl_values(&dir).last().unwrap()["budget"]["truncated"],
        true
    );
    eprintln!("four-byte diagnostic cap masks a cut value, preserves summary");
}

#[test]
fn runner_short_diagnostic_budget_preserves_the_reserves() {
    for room in [0, 1, TRUNCATION_MARKER.len() - 1, TRUNCATION_MARKER.len()] {
        let dir = fresh_run_dir("short_diagnostics");
        let mut spec = self_test_spec("test_diag_limit", vec![cab_planned("noisy", 0, None, None)]);
        spec.byte_budget = Some(8192 + room as u64);
        spec.summary_reserve_bytes = Some(4096);
        spec.interruption_reserve_bytes = Some(4096);
        assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
        let result = run_cab_step(&dir, "noisy", &[stub_frr_str(), "flood".into()]);
        assert_eq!(result.exit_code, EXIT_OK, "{}", result.stderr);
        assert_eq!(finish_run(&dir).exit_code, EXIT_OK);
        let diag = fs::read(dir.join("steps/noisy/stderr.diag")).unwrap();
        let records = read_jsonl_values(&dir);
        let budget = &records.last().unwrap()["budget"];
        eprintln!("diagnostic budget {room}, admitted {} bytes", diag.len());
        assert_eq!(diag.len(), room);
        assert_eq!(budget["truncated"], true);
        assert_eq!(budget["sampled_bytes_admitted"], room as u64);
        if room == TRUNCATION_MARKER.len() {
            assert_eq!(diag, TRUNCATION_MARKER.as_bytes());
        }
    }
}

#[test]
fn runner_wrong_refusal_fails() {
    let dir = fresh_run_dir("wrong_refusal_fails");
    let frr = stub_frr_str();
    let spec = self_test_spec(
        "test_wrong_refusal",
        vec![cab_planned("expect_rc313", 4, Some("RC-313"), None)],
    );
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);

    let dir_str = dir.to_string_lossy().into_owned();
    let (_step_rc, _out, step_err) = run_harness_cli(
        &[
            "e2e",
            "cab-step",
            &dir_str,
            "expect_rc313",
            "--",
            &frr,
            "check-refusal",
        ],
        &[("FRR_STUB_REFUSAL", "RC-302"), ("FRR_STUB_EXIT", "4")],
        &["E2E_PLANT"],
    );

    let fin = finish_run(&dir);
    assert_eq!(
        fin.exit_code, EXIT_UNMET,
        "wrong refusal must produce failing receipt (exit 2); step_err={step_err}, fin={}",
        fin.stderr
    );

    let report = validate_run_dir(&dir);
    assert!(
        matches!(report.verdict, ValidationVerdict::Valid { met: false, .. }),
        "expected Valid(met=false), got {:?}",
        report.verdict
    );

    let cab = report
        .records
        .iter()
        .find_map(|r| match r {
            LogRecord::CabStep(c) if c.step == "expect_rc313" => Some(c),
            _ => None,
        })
        .expect("cab_step record must exist");
    assert_eq!(cab.verdict, StepVerdict::Fail);
    assert_eq!(cab.exit_code, Some(4));
    assert_eq!(cab.refusal_code.as_deref(), Some("RC-302"));
}

#[test]
fn runner_failed_assertion_fails() {
    let dir = fresh_run_dir("failed_assertion_fails");
    let frr = stub_frr_str();
    let spec = self_test_spec(
        "test_failed_assertion",
        vec![cab_planned(
            "state_must_be_ready",
            0,
            None,
            Some("state.ready == true"),
        )],
    );
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);

    let dir_str = dir.to_string_lossy().into_owned();
    let (_step_rc, _out, step_err) = run_harness_cli(
        &[
            "e2e",
            "cab-step",
            &dir_str,
            "state_must_be_ready",
            "--",
            &frr,
            "state-check",
        ],
        &[("FRR_STUB_STATE_READY", "false")],
        &["E2E_PLANT"],
    );

    let fin = finish_run(&dir);
    assert_eq!(
        fin.exit_code, EXIT_UNMET,
        "exit 0 with false state assertion must fail the run (exit 2); step_err={step_err}, fin={}",
        fin.stderr
    );

    let report = validate_run_dir(&dir);
    assert!(
        matches!(report.verdict, ValidationVerdict::Valid { met: false, .. }),
        "expected Valid(met=false), got {:?}",
        report.verdict
    );
    let cab = report
        .records
        .iter()
        .find_map(|r| match r {
            LogRecord::CabStep(c) if c.step == "state_must_be_ready" => Some(c),
            _ => None,
        })
        .expect("cab_step record must exist");
    assert_eq!(cab.exit_code, Some(0), "child really exited 0");
    assert_eq!(
        cab.verdict,
        StepVerdict::Fail,
        "exit 0 alone must NOT pass when state assertion is false"
    );
}

#[test]
fn runner_byte_cap_keeps_summary() {
    let dir = fresh_run_dir("byte_cap_keeps_summary");
    let frr = stub_frr_str();
    let mut spec = self_test_spec("test_byte_cap", vec![cab_planned("noisy", 0, None, None)]);
    spec.byte_budget = Some(8192);
    spec.summary_reserve_bytes = Some(2048);
    spec.interruption_reserve_bytes = Some(2048);
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);

    let dir_str = dir.to_string_lossy().into_owned();
    let (step_rc, _out, step_err) = run_harness_cli(
        &["e2e", "cab-step", &dir_str, "noisy", "--", &frr, "flood"],
        &[("FRR_STUB_FLOOD_BYTES", "65536")],
        &["E2E_PLANT"],
    );
    assert_eq!(step_rc, EXIT_OK, "flooding step failed: {step_err}");

    let fin = finish_run(&dir);
    assert_eq!(
        fin.exit_code, EXIT_OK,
        "terminal summary must survive diagnostic flood: {}",
        fin.stderr
    );

    let diag_path = dir.join("steps/noisy/stderr.diag");
    let diag_text = fs::read_to_string(&diag_path).expect("read stderr.diag");
    assert!(
        diag_text.contains(TRUNCATION_MARKER.trim()),
        "truncated diagnostics must carry truncation marker"
    );
    assert!(
        diag_text.len() <= 4096,
        "diagnostics ({} bytes) must stay within byte_budget - reserves (4096)",
        diag_text.len()
    );

    let report = validate_run_dir(&dir);
    assert!(
        matches!(report.verdict, ValidationVerdict::Valid { met: true, .. }),
        "summary must be present and valid after flood, got {:?}",
        report.verdict
    );
    let summary = report
        .records
        .iter()
        .find_map(|r| match r {
            LogRecord::Summary(s) => Some(s),
            _ => None,
        })
        .expect("summary must be present");
    let budget = summary.budget.as_ref().expect("summary budget recorded");
    assert_eq!(budget.truncated, Some(true));
    assert_eq!(budget.byte_budget, 8192);
    assert_eq!(budget.summary_reserve_bytes, 2048);
    assert_eq!(budget.interruption_reserve_bytes, 2048);
}

#[test]
fn runner_interruption_recorded() {
    let dir = fresh_run_dir("interruption_recorded");
    let frr = stub_frr_str();
    let spec = self_test_spec(
        "test_interrupt",
        vec![cab_planned("hang_step", 0, None, None)],
    );
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);

    let pid_file = dir.join("stub_hang.pid");
    let child = Command::new(harness_bin())
        .args([
            "e2e",
            "cab-step",
            &dir.to_string_lossy(),
            "hang_step",
            "--",
            &frr,
            "hang",
        ])
        .env("FRR_STUB_PID_FILE", &pid_file)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn frr-harness cab-step hang");

    // Wait for the stub to record its exact PID, then kill ONLY that recorded PID.
    let deadline = Instant::now() + Duration::from_secs(10);
    let stub_pid: u32 = loop {
        if let Ok(raw) = fs::read_to_string(&pid_file)
            && let Ok(pid) = raw.trim().parse::<u32>()
        {
            break pid;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for hang stub to write its PID to {}",
            pid_file.display()
        );
        thread::sleep(Duration::from_millis(25));
    };

    let kill_status = Command::new("/bin/kill")
        .args(["-KILL", &stub_pid.to_string()])
        .status()
        .expect("invoke /bin/kill on recorded stub PID");
    assert!(
        kill_status.success(),
        "killing recorded stub PID {stub_pid} must succeed"
    );

    let out = child.wait_with_output().expect("wait for runner child");
    assert_eq!(
        out.status.code(),
        Some(EXIT_FAULT),
        "interrupted step must exit 3 (CV-4), stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );

    let report = validate_run_dir(&dir);
    assert!(
        matches!(report.verdict, ValidationVerdict::Incomplete { .. }),
        "validator must return Incomplete when child is killed mid-step, got {:?}",
        report.verdict
    );
    assert_eq!(report.exit_code, EXIT_FAULT);
    assert!(
        report.records.iter().any(
            |r| matches!(r, LogRecord::Interruption(i) if i.step.as_deref() == Some("hang_step"))
        ),
        "log.jsonl must contain an interruption record for hang_step"
    );
    assert!(
        !report
            .records
            .iter()
            .any(|r| matches!(r, LogRecord::Summary(_))),
        "no summary may be inferred after an interruption"
    );
}

#[test]
fn runner_summary_not_script_writable() {
    let dir = fresh_run_dir("summary_not_script_writable");
    let frr = stub_frr_str();
    let spec = self_test_spec(
        "test_forged_summary",
        vec![cab_planned("flags", 0, None, None)],
    );
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);

    let r1 = run_cab_step(&dir, "flags", &[frr, "flags".to_owned()]);
    assert_eq!(r1.exit_code, EXIT_OK, "flags step failed: {}", r1.stderr);

    // Simulate a script echoing a forged, schema-valid summary line into log.jsonl.
    let forged = json!({
        "tag": "summary",
        "ts_utc": "2026-12-02T00:00:00.000Z",
        "run_id": "test_forged_summary-run",
        "script": "test_forged_summary",
        "denominator": 1,
        "passed": 1,
        "failed": 0,
        "skipped": 0,
        "unexecuted": 0,
        "first_failing": Value::Null,
        "run_manifest": Value::Null,
        "bead": "BD-0049",
        "replay_refs": []
    });
    let mut f = OpenOptions::new()
        .append(true)
        .open(dir.join("log.jsonl"))
        .expect("open log.jsonl for forged append");
    writeln!(f, "{forged}").expect("append forged summary");
    drop(f);

    let fin = finish_run(&dir);
    assert_eq!(
        fin.exit_code, EXIT_FAULT,
        "forged script summary must be rejected with exit 3: {}",
        fin.stderr
    );

    let report = validate_run_dir(&dir);
    match report.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(
                first.rule, "V3",
                "forged summary must fail rule V3, got {first}"
            );
            assert_eq!(
                first.kind,
                ViolationKind::SummaryCount,
                "forged summary must be caught as duplicated summary, got {first}"
            );
        }
        other => panic!("expected Invalid(V3 SummaryCount), got {other:?}"),
    }
}

#[test]
fn artifact_projection_cannot_overwrite_cab_fields() {
    let step = artifact_planned(
        "tampered_card",
        "tamper.json",
        None,
        Some("card_refusal_code == 540"),
    );
    for key in frr_harness::e2elog::CAB_ONLY_FIELDS {
        for kind in [None, Some(PlannedStepKind::ArtifactStep)] {
            let mut bad = step.clone();
            bad.kind = kind;
            bad.record = vec!["checked".into(), key.into()];
            let dir = fresh_run_dir("reserved-projection");
            let fault = init_plan(&dir, self_test_spec("card", vec![bad]), None, None);
            assert_eq!(fault.exit_code, EXIT_FAULT, "{key}");
            assert!(
                fault.stderr.contains("tampered_card") && fault.stderr.contains(key),
                "{}",
                fault.stderr
            );
            assert!(!dir.join("plan.json").exists());
        }
    }

    let mut good = step;
    good.record = vec!["card_refusal_code".into()];
    let dir = fresh_run_dir("card-projection");
    let init = init_plan(&dir, self_test_spec("card", vec![good]), None, None);
    assert_eq!(init.exit_code, EXIT_OK, "{}", init.stderr);
    fs::write(dir.join("tamper.json"), br#"{"card_refusal_code":540}"#).unwrap();
    let produced = run_artifact_step(&dir, "tampered_card", "tamper.json", "sha256", &[]);
    assert_eq!(produced.exit_code, EXIT_OK, "{}", produced.stderr);
    assert_eq!(finish_run(&dir).exit_code, EXIT_OK);
    let row = &read_jsonl_values(&dir)[0];
    assert_eq!(row.get("refusal_code"), Some(&Value::Null));
    assert_eq!(row["card_refusal_code"], 540);
    eprintln!(
        "all Cab-only keys rejected at plan time. Valid artifact logged RC-540 under its own key."
    );
}

#[test]
fn dynamic_artifact_sha256_still_checks_planned_predicate() {
    for (ok, expected) in [(true, EXIT_OK), (false, EXIT_UNMET)] {
        let dir = fresh_run_dir("dynamic-sha256");
        let spec = self_test_spec(
            "dynamic",
            vec![artifact_planned(
                "envelopes",
                "envelopes.json",
                None,
                Some("child_exit == null && ok == true"),
            )],
        );
        assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
        let payload = json!({"ok": ok}).to_string();
        fs::write(dir.join("envelopes.json"), &payload).unwrap();
        let step = run_artifact_step(&dir, "envelopes", "envelopes.json", "sha256", &[]);
        assert_eq!(step.exit_code, expected, "{}", step.stderr);
        assert_eq!(finish_run(&dir).exit_code, expected);
        let records = read_jsonl_values(&dir);
        assert_eq!(
            records[0]["digest"],
            Digest::sha256_bytes(payload.as_bytes()).as_str()
        );
        assert_eq!(records[0]["child_exit"], Value::Null);
        eprintln!("dynamic SHA-256 artifact ok={ok}, expected exit {expected}");
    }
}

#[test]
fn runner_measures_artifact_input_and_validator_rechecks_order_and_bytes() {
    let bytes = b"{\"inventory\":[\"primary\",\"copy\"]}";
    let expected = Digest::blake3_bytes(bytes).as_str().to_owned();
    let setup = || {
        let dir = fresh_run_dir("source_inventory");
        let mut read = cab_planned("read", 0, None, None);
        read.fixture_id = Some("artifact:setup".into());
        let mut other = cab_planned("regular", 0, None, None);
        other.fixture_id = Some("FX-OTHER".into());
        let plan = self_test_spec(
            "source_inventory",
            vec![
                artifact_planned("setup", "input.json", Some(&expected), None),
                read,
                other,
            ],
        );
        assert_eq!(init_plan(&dir, plan, None, None).exit_code, EXIT_OK);
        fs::write(dir.join("input.json"), bytes).unwrap();
        dir
    };
    let argv = [stub_frr_str(), "flags".into()];
    let dir = setup();
    assert_eq!(
        run_artifact_step(&dir, "setup", "input.json", &expected, &[]).exit_code,
        EXIT_OK
    );
    assert_eq!(run_cab_step(&dir, "read", &argv).exit_code, EXIT_OK);
    assert_eq!(run_cab_step(&dir, "regular", &argv).exit_code, EXIT_OK);
    let result = finish_run(&dir);
    assert_eq!(result.exit_code, EXIT_OK, "{}", result.stderr);
    let log = read_jsonl_values(&dir);
    assert_eq!(log[0]["digest"], expected);
    assert_eq!(log[1]["input_digest"], expected);
    assert_eq!(log[1]["argv_digest"], log[2]["argv_digest"]);
    assert_ne!(log[2]["input_digest"], expected);
    let plan = fs::read_to_string(dir.join("plan.json")).unwrap();
    let reject = |rows: &[Value]| {
        let raw = rows
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        let check = frr_harness::e2elog::validate_log_str(&plan, &raw);
        let ValidationVerdict::Invalid { first } = check.verdict else {
            panic!("invalid input accepted")
        };
        assert_eq!(first.rule, "V6");
        assert_eq!(first.field.as_deref(), Some("input_digest"));
    };
    let mut swapped = log.clone();
    swapped[1]["input_digest"] = log[2]["input_digest"].clone();
    reject(&swapped);
    let mut reordered = log;
    reordered.swap(0, 1);
    reject(&reordered);
    let premature = setup();
    assert_eq!(
        run_cab_step(&premature, "read", &argv).exit_code,
        EXIT_FAULT
    );
    assert!(!premature.join("steps/read/envelope.json").exists());
    assert_eq!(finish_run(&premature).exit_code, EXIT_FAULT);
    eprintln!(
        "Artifact-bound and ordinary calls retained the same argv digest. A swapped input, forward reference and premature use all failed."
    );
}

#[test]
fn record_scope_cannot_grant_calibration_or_an_unserved_read() {
    // Runner parser self-test. Exercise the actual network binaries in
    // net_carrier_build, net_rights_parity and net_sa_firewall_wiring.
    let envelope = json!({
        "event":"frr.net.project/1","read_scope":"record","reality":"no-claim",
        "flags":{"movement_authority_issued":false,"track_safety_signoff":false,
                 "regulatory_compliance_claim":false,"real_carrier_forecast":false},
        "artifact_digest":format!("blake3:{}", "a".repeat(64)),
        "data":{"served":true,"verb":"net.project"},
    });
    for (field, value, exit) in [
        ("read_scope", json!("record"), EXIT_OK),
        ("reality", json!("record"), EXIT_FAULT),
        ("reality", json!({"calibrated":{}}), EXIT_FAULT),
        ("event", json!("frr.doctor/1"), EXIT_FAULT),
        ("artifact_digest", Value::Null, EXIT_FAULT),
        ("data", json!({"served":false}), EXIT_FAULT),
        ("receipt_refs", json!([0]), EXIT_FAULT),
    ] {
        let mut changed = envelope.clone();
        changed[field] = value;
        let dir = fresh_run_dir("scope");
        let spec = self_test_spec("scope", vec![cab_planned("read", 0, None, None)]);
        assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
        fs::write(dir.join("net"), "cat reply.json\n").unwrap();
        fs::write(dir.join("reply.json"), changed.to_string()).unwrap();
        let r = run_cab_step(&dir, "read", &["sh".into(), "net".into(), "project".into()]);
        assert_eq!(r.exit_code, exit, "{field}: {}", r.stderr);
        assert_eq!(finish_run(&dir).exit_code, exit, "{field}");
        if exit == EXIT_OK {
            let read = &read_jsonl_values(&dir)[0];
            assert_eq!(read["reality"], "record");
            assert_eq!(read["verb"], "net.project");
        }
    }
    eprintln!("record scope bound to an uncalibrated network read and a real artifact or refusal");
}

#[test]
fn unpinned_record_verb_requires_matching_event_data_and_command() {
    // Match the stateful BD-0039 read and both BD-0040 call shapes.
    // Neither an operand nor a caller-supplied reality label is a verb.
    for (op, data, event, stateful, secret, expected) in [
        ("coverage", "coverage", "coverage", true, "", "net.coverage"),
        ("rights", "rights", "rights", true, "", "net.rights"),
        ("rights", "rights", "rights", false, "", "net.rights"),
        ("coverage", "coverage", "rights", true, "", "net"),
        ("coverage", "rights", "coverage", true, "", "net"),
        ("operand", "coverage", "coverage", true, "", "net"),
        ("coverage", "coverage", "coverage", true, "coverage", "net"),
        ("coverage", "coverage", "", true, "", "net"),
    ] {
        let mut reply = json!({
            "event":format!("frr.net.{event}/1"),
            "flags":{"movement_authority_issued":false,"track_safety_signoff":false,
                     "regulatory_compliance_claim":false,"real_carrier_forecast":false},
            "artifact_digest":format!("blake3:{}", "c".repeat(64)),
            "data":{"served":true,"verb":format!("net.{data}")},
            "anchor_before":"a","anchor_after":"a","receipt_refs":["p","q"],
            "reality":"no-claim","read_scope":"record"
        });
        if event.is_empty() {
            reply["event"] = json!("frr.net.coverage/1");
            reply["read_scope"] = Value::Null;
            reply["reality"] = json!("record");
        }
        let dir = fresh_run_dir("record-name");
        let mut step = cab_planned("read", 0, None, None);
        step.stateful = stateful;
        let mut spec = self_test_spec("record-name", vec![step]);
        if !secret.is_empty() {
            spec.secret_values.push(secret.into());
        }
        assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
        fs::write(dir.join("net"), "cat reply.json\n").unwrap();
        fs::write(dir.join("reply.json"), reply.to_string()).unwrap();
        let read = run_cab_step(&dir, "read", &["sh".into(), "net".into(), op.into()]);
        assert_eq!(read.exit_code, EXIT_OK, "{}", read.stderr);
        let finished = finish_run(&dir);
        assert_eq!(finished.exit_code, EXIT_OK, "{}", finished.stderr);
        let row = &read_jsonl_values(&dir)[0];
        assert_eq!(row["verb"], expected, "{op} {data} {event} {stateful}");
        eprintln!(
            "network read op={op} data={data} event={event} stateful={stateful} logged={expected}"
        );
    }
}

#[test]
fn runner_stdout_pin_measures_the_entire_envelope() {
    let reply = json!({
        "ok":true,"flags":{"movement_authority_issued":false,"track_safety_signoff":false,
            "regulatory_compliance_claim":false,"real_carrier_forecast":false},
        "data":{"verb":"net.project","claim_type":"Parity"},
    });
    let bytes = format!("{reply}\n");
    let expected = Digest::blake3_bytes(bytes.as_bytes()).to_string();
    let stripped = Digest::blake3_bytes(bytes.trim_end().as_bytes()).to_string();
    for (pin, exit) in [
        (Some(&expected), EXIT_OK),
        (Some(&stripped), EXIT_UNMET),
        (None, EXIT_FAULT),
    ] {
        let dir = fresh_run_dir("stdout");
        let mut step = cab_planned("parity", 0, None, None);
        step.fixture_id = Some("stdout".into());
        step.expected_digest = pin.cloned();
        let spec = self_test_spec("stdout", vec![step]);
        assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
        fs::write(dir.join("net"), "cat reply.json\n").unwrap();
        fs::write(dir.join("reply.json"), &bytes).unwrap();
        let result = run_cab_step(
            &dir,
            "parity",
            &["sh".into(), "net".into(), "project".into()],
        );
        assert_eq!(result.exit_code, exit, "{}", result.stderr);
        let finished = finish_run(&dir);
        assert_eq!(finished.exit_code, exit, "{}", finished.stderr);
        let mut rows = read_jsonl_values(&dir);
        if exit != EXIT_FAULT {
            assert_eq!(rows[0]["verb"], "net.project");
            assert_eq!(rows[0]["output_digest"], expected);
        }
        if exit == EXIT_OK {
            rows[0]["output_digest"] = json!(stripped);
            let log = rows
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            let plan = fs::read_to_string(dir.join("plan.json")).unwrap();
            let report = frr_harness::e2elog::validate_log_str(&plan, &log);
            let ValidationVerdict::Invalid { first } = report.verdict else {
                panic!("a changed passing stdout digest must invalidate the log");
            };
            assert_eq!(first.rule, "V6");
            assert_eq!(first.field.as_deref(), Some("output_digest"));
        }
    }
    eprintln!(
        "Cab stdout pin checked including LF, missing pin, wrong pin and altered passing log"
    );
}

#[test]
fn runner_snapshot_input_is_measured_and_bound() {
    // A BD-0049 runner self-test. The R-1 e2e plan uses the real frr binary.
    let a = "1".repeat(64);
    let b = "2".repeat(64);
    let pin = format!("sha256:{a}");
    let ids = json!([a, b]);
    let combined = Digest::blake3_bytes(ids.to_string().as_bytes()).to_string();
    let check = |data: Value, selected: Option<&str>, expected: Option<&str>, exit: i32| {
        let dir = fresh_run_dir("snapshot");
        let mut step = cab_planned("interpret", 0, None, None);
        step.fixture_id = Some("snapshot".into());
        step.expected_digest = expected.map(str::to_owned);
        let spec = self_test_spec("snapshot", vec![step]);
        assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
        let envelope = json!({
            "ok":true,"flags":{"movement_authority_issued":false,"track_safety_signoff":false,
                "regulatory_compliance_claim":false,"real_carrier_forecast":false},
            "data":data,
        });
        fs::write(dir.join("src"), "cat reply.json\n").unwrap();
        fs::write(dir.join("reply.json"), envelope.to_string()).unwrap();
        let mut args = vec!["sh".to_owned(), "src".into(), "interpret".into()];
        if let Some(id) = selected {
            args.extend(["--snapshot".into(), id.into()]);
        }
        let result = run_cab_step(&dir, "interpret", &args);
        assert_eq!(result.exit_code, exit, "{}", result.stderr);
        let finished = finish_run(&dir);
        assert_eq!(finished.exit_code, exit, "{}", finished.stderr);
        let mut rows = read_jsonl_values(&dir);
        if exit == EXIT_OK {
            assert_eq!(rows[0]["verb"], "src.interpret");
            assert_eq!(rows[0]["input_digest"], expected.unwrap());
            assert_ne!(rows[0]["input_digest"], rows[0]["argv_digest"]);
            rows[0]["input_digest"] = json!(format!("sha256:{b}"));
            let log = rows
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            let plan = fs::read_to_string(dir.join("plan.json")).unwrap();
            let report = frr_harness::e2elog::validate_log_str(&plan, &log);
            let ValidationVerdict::Invalid { first } = report.verdict else {
                panic!("a changed input must invalidate the log");
            };
            assert_eq!(first.rule, "V6");
            assert_eq!(first.field.as_deref(), Some("input_digest"));
        }
    };
    let read = || json!({"verb":"src.interpret","interpretation":{"snapshot":a}});
    check(read(), Some(&a), Some(&pin), EXIT_OK);
    check(read(), Some(&b), Some(&pin), EXIT_UNMET);
    check(read(), Some(&a), Some(&combined), EXIT_UNMET);
    check(read(), Some(&a), None, EXIT_FAULT);
    let many = || json!({"verb":"src.interpret","snapshot_set":ids});
    check(many(), None, Some(&combined), EXIT_OK);
    check(many(), Some(&a), Some(&combined), EXIT_FAULT);
    for bad in [
        json!([]),
        json!([a, a]),
        json!([b, a]),
        json!([1]),
        json!(["short"]),
        json!(null),
    ] {
        check(
            json!({"snapshot_digest":combined,"snapshot_set":bad}),
            None,
            Some(&combined),
            EXIT_FAULT,
        );
    }
    eprintln!(
        "Verified single and combined snapshot digests, mismatched selections, invalid sets and edited log inputs"
    );
}

#[test]
fn runner_artifact_step_digest() {
    // Subcase 1: matching digest passes.
    let dir_ok = fresh_run_dir("artifact_digest_match");
    let payload = b"{\"kind\":\"receipt\",\"value\":42}\n";
    let expected = Digest::blake3_bytes(payload).as_str().to_owned();
    let spec_ok = PlanSpec {
        run_id: Some("digest-ok".to_owned()),
        script: Some("test_artifact_digest".to_owned()),
        bead: "BD-0049".to_owned(),
        self_test: false,
        frr_binary: None,
        secret_values: Vec::new(),
        byte_budget: None,
        summary_reserve_bytes: None,
        interruption_reserve_bytes: None,
        plant: None,
        reruns: None,
        breakdown: None,
        steps: vec![artifact_planned(
            "check_obj",
            "payload.json",
            Some(&expected),
            None,
        )],
    };
    assert_eq!(init_plan(&dir_ok, spec_ok, None, None).exit_code, EXIT_OK);
    fs::write(dir_ok.join("payload.json"), payload).expect("write matching payload");

    let step_ok = run_artifact_step(&dir_ok, "check_obj", "payload.json", &expected, &[]);
    assert_eq!(
        step_ok.exit_code, EXIT_OK,
        "matching digest failed: {}",
        step_ok.stderr
    );
    let fin_ok = finish_run(&dir_ok);
    assert_eq!(
        fin_ok.exit_code, EXIT_OK,
        "finish failed: {}",
        fin_ok.stderr
    );
    assert!(matches!(
        validate_run_dir(&dir_ok).verdict,
        ValidationVerdict::Valid { met: true, .. }
    ));

    // Subcase 2: mismatched digest fails.
    let dir_bad = fresh_run_dir("artifact_digest_mismatch");
    let spec_bad = PlanSpec {
        run_id: Some("digest-bad".to_owned()),
        script: Some("test_artifact_digest".to_owned()),
        bead: "BD-0049".to_owned(),
        self_test: false,
        frr_binary: None,
        secret_values: Vec::new(),
        byte_budget: None,
        summary_reserve_bytes: None,
        interruption_reserve_bytes: None,
        plant: None,
        reruns: None,
        breakdown: None,
        steps: vec![artifact_planned(
            "check_obj",
            "payload.json",
            Some(&expected),
            None,
        )],
    };
    assert_eq!(init_plan(&dir_bad, spec_bad, None, None).exit_code, EXIT_OK);
    fs::write(
        dir_bad.join("payload.json"),
        b"{\"kind\":\"receipt\",\"value\":99}\n",
    )
    .expect("write mismatched payload");

    let _step_bad = run_artifact_step(&dir_bad, "check_obj", "payload.json", &expected, &[]);
    let fin_bad = finish_run(&dir_bad);
    assert_ne!(
        fin_bad.exit_code, EXIT_OK,
        "mismatched artifact digest must fail: {}",
        fin_bad.stderr
    );
    let lines = read_jsonl_values(&dir_bad);
    let art = lines
        .iter()
        .find(|v| v.get("tag").and_then(Value::as_str) == Some("artifact_step"))
        .expect("artifact_step record must be logged");
    assert_eq!(
        art.get("verdict").and_then(Value::as_str),
        Some("fail"),
        "mismatched digest must log verdict=fail"
    );
    assert!(
        dir_bad.join("crash_pack/failing_record.json").is_file(),
        "crash pack must be written on mismatched digest"
    );
}

#[test]
fn runner_exit_one_rejected() {
    let dir = fresh_run_dir("exit_one_rejected");
    let frr = stub_frr_str();
    let spec = self_test_spec(
        "test_exit_one",
        vec![cab_planned("cab_exit_one", 0, None, None)],
    );
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);

    let _step = run_cab_step(&dir, "cab_exit_one", &[frr, "exit-one".to_owned()]);
    let fin = finish_run(&dir);
    let report = validate_run_dir(&dir);

    assert_eq!(
        fin.exit_code, EXIT_FAULT,
        "Cab exit 1 must be rejected with exit 3: {}",
        fin.stderr
    );

    let lines = read_jsonl_values(&dir);
    let cab = lines
        .iter()
        .find(|v| v.get("tag").and_then(Value::as_str) == Some("cab_step"))
        .expect("cab_step must be logged");
    assert_eq!(cab.get("exit_code").and_then(Value::as_i64), Some(1));
    assert_eq!(cab.get("verdict").and_then(Value::as_str), Some("fail"));

    match report.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V8", "validator must flag V8, got {first}");
            assert_eq!(first.kind, ViolationKind::CabExitCodeOne);
        }
        other => panic!("expected Invalid(V8 CabExitCodeOne), got {other:?}"),
    }
}

#[test]
fn runner_producer_child_faults() {
    // 1. Missing producer -> runner_fault phase=launch, exit 3.
    let dir_launch = fresh_run_dir("producer_missing");
    let spec_launch = PlanSpec {
        run_id: Some("prod-launch".to_owned()),
        script: Some("test_producer".to_owned()),
        bead: "BD-0049".to_owned(),
        self_test: false,
        frr_binary: None,
        secret_values: Vec::new(),
        byte_budget: None,
        summary_reserve_bytes: None,
        interruption_reserve_bytes: None,
        plant: None,
        reruns: None,
        breakdown: None,
        steps: vec![artifact_planned(
            "produce",
            "out.json",
            None,
            Some("ok == true"),
        )],
    };
    assert_eq!(
        init_plan(&dir_launch, spec_launch, None, None).exit_code,
        EXIT_OK
    );
    let r_launch = run_artifact_step(
        &dir_launch,
        "produce",
        "out.json",
        "ok == true",
        &["/nonexistent/producer-bd0049".to_owned()],
    );
    assert_eq!(r_launch.exit_code, EXIT_FAULT);
    let fin_launch = finish_run(&dir_launch);
    assert_eq!(fin_launch.exit_code, EXIT_FAULT);
    let rep_launch = validate_run_dir(&dir_launch);
    assert!(
        rep_launch.records.iter().any(|r| matches!(
            r,
            LogRecord::RunnerFault(f) if f.step == "produce" && f.phase == FaultPhase::Launch
        )),
        "missing producer must log runner_fault phase=launch"
    );

    // 2a. Producer exits 0 without writing declared object -> runner_fault phase=output, exit 3.
    let dir_no_out = fresh_run_dir("producer_no_output");
    let spec_no_out = PlanSpec {
        run_id: Some("prod-no-out".to_owned()),
        script: Some("test_producer".to_owned()),
        bead: "BD-0049".to_owned(),
        self_test: false,
        frr_binary: None,
        secret_values: Vec::new(),
        byte_budget: None,
        summary_reserve_bytes: None,
        interruption_reserve_bytes: None,
        plant: None,
        reruns: None,
        breakdown: None,
        steps: vec![artifact_planned(
            "produce",
            "missing.json",
            None,
            Some("ok == true"),
        )],
    };
    assert_eq!(
        init_plan(&dir_no_out, spec_no_out, None, None).exit_code,
        EXIT_OK
    );
    let r_no_out = run_artifact_step(
        &dir_no_out,
        "produce",
        "missing.json",
        "ok == true",
        &["/bin/sh".to_owned(), "-c".to_owned(), "exit 0".to_owned()],
    );
    assert_eq!(r_no_out.exit_code, EXIT_FAULT);
    assert_eq!(finish_run(&dir_no_out).exit_code, EXIT_FAULT);
    let rep_no_out = validate_run_dir(&dir_no_out);
    assert!(
        rep_no_out.records.iter().any(|r| matches!(
            r,
            LogRecord::RunnerFault(f) if f.step == "produce" && f.phase == FaultPhase::Output
        )),
        "producer exiting 0 without writing object must log runner_fault phase=output"
    );

    // 2b. Stale object pre-exists from an earlier run; no-op producer exits 0 without touching it -> phase=output, exit 3.
    let dir_stale = fresh_run_dir("producer_stale_object");
    let spec_stale = PlanSpec {
        run_id: Some("prod-stale".to_owned()),
        script: Some("test_producer".to_owned()),
        bead: "BD-0049".to_owned(),
        self_test: false,
        frr_binary: None,
        secret_values: Vec::new(),
        byte_budget: None,
        summary_reserve_bytes: None,
        interruption_reserve_bytes: None,
        plant: None,
        reruns: None,
        breakdown: None,
        steps: vec![artifact_planned(
            "produce",
            "stale.json",
            None,
            Some("ok == true"),
        )],
    };
    assert_eq!(
        init_plan(&dir_stale, spec_stale, None, None).exit_code,
        EXIT_OK
    );
    fs::write(dir_stale.join("stale.json"), b"{\"ok\":true}\n").expect("plant stale object");
    let r_stale = run_artifact_step(
        &dir_stale,
        "produce",
        "stale.json",
        "ok == true",
        &["/bin/sh".to_owned(), "-c".to_owned(), "exit 0".to_owned()],
    );
    assert_eq!(
        r_stale.exit_code, EXIT_FAULT,
        "stale object left untouched by no-op producer must fault with phase=output"
    );
    assert_eq!(finish_run(&dir_stale).exit_code, EXIT_FAULT);
    let rep_stale = validate_run_dir(&dir_stale);
    assert!(
        rep_stale.records.iter().any(|r| matches!(
            r,
            LogRecord::RunnerFault(f) if f.step == "produce" && f.phase == FaultPhase::Output
        )),
        "stale object from earlier run must produce runner_fault phase=output"
    );

    // 3. Producer writes object and exits 2 -> ordinary artifact_step with child_exit=2 judged by predicate.
    let dir_exit2 = fresh_run_dir("producer_exit_two");
    let pred = "ready == true && child_exit == 2";
    let spec_exit2 = PlanSpec {
        run_id: Some("prod-exit2".to_owned()),
        script: Some("test_producer".to_owned()),
        bead: "BD-0049".to_owned(),
        self_test: false,
        frr_binary: None,
        secret_values: Vec::new(),
        byte_budget: None,
        summary_reserve_bytes: None,
        interruption_reserve_bytes: None,
        plant: None,
        reruns: None,
        breakdown: None,
        steps: vec![artifact_planned("produce", "out.json", None, Some(pred))],
    };
    assert_eq!(
        init_plan(&dir_exit2, spec_exit2, None, None).exit_code,
        EXIT_OK
    );
    let r_exit2 = run_artifact_step(
        &dir_exit2,
        "produce",
        "out.json",
        pred,
        &[
            "/bin/sh".to_owned(),
            "-c".to_owned(),
            "printf '{\"ready\":true}\\n' > out.json; exit 2".to_owned(),
        ],
    );
    assert_eq!(
        r_exit2.exit_code, EXIT_OK,
        "producer exiting 2 after writing object matching predicate must pass: {}",
        r_exit2.stderr
    );
    assert_eq!(finish_run(&dir_exit2).exit_code, EXIT_OK);
    let rep_exit2 = validate_run_dir(&dir_exit2);
    assert!(matches!(
        rep_exit2.verdict,
        ValidationVerdict::Valid { met: true, .. }
    ));
    let art = rep_exit2
        .records
        .iter()
        .find_map(|r| match r {
            LogRecord::ArtifactStep(a) if a.step == "produce" => Some(a),
            _ => None,
        })
        .expect("artifact_step must be logged");
    assert_eq!(art.child_exit, Some(2));
    assert_eq!(art.exit_code, None, "Cab-only exit_code must remain null");
    assert_eq!(art.verdict, StepVerdict::Pass);
}

#[test]
fn runner_plant_recorded() {
    let frr = stub_frr_str();
    let base_spec = json!({
        "bead": "BD-0049",
        "self_test": true,
        "frr_binary": "crates/frr-harness/fixtures/e2e/bin/frr",
        "steps": [
            {
                "step": "flags",
                "kind": "cab_step",
                "required": true,
                "expected_exit": 0
            }
        ]
    });

    // Subcase A: with E2E_PLANT=wrong_refusal -> both plan.json and summary carry `plant: "wrong_refusal"`.
    let dir_planted = fresh_run_dir("plant_set");
    let spec_file_a = dir_planted.join("spec.json");
    fs::write(&spec_file_a, base_spec.to_string()).expect("write spec a");
    let run_a = dir_planted.join("run");
    let run_a_str = run_a.to_string_lossy().into_owned();
    let spec_a_str = spec_file_a.to_string_lossy().into_owned();

    let (rc, _, err) = run_harness_cli(
        &[
            "e2e",
            "plan",
            &run_a_str,
            "--spec",
            &spec_a_str,
            "--script",
            "plant_test",
            "--run-id",
            "plant-a",
        ],
        &[("E2E_PLANT", "wrong_refusal")],
        &[],
    );
    assert_eq!(rc, EXIT_OK, "plan with E2E_PLANT failed: {err}");
    let (rc, _, err) = run_harness_cli(
        &["e2e", "cab-step", &run_a_str, "flags", "--", &frr, "flags"],
        &[("E2E_PLANT", "wrong_refusal")],
        &[],
    );
    assert_eq!(rc, EXIT_OK, "cab-step failed: {err}");
    let (rc, _, err) = run_harness_cli(
        &["e2e", "finish", &run_a_str],
        &[("E2E_PLANT", "wrong_refusal")],
        &[],
    );
    assert_eq!(rc, EXIT_OK, "finish failed: {err}");

    let plan_a: Value =
        serde_json::from_str(&fs::read_to_string(run_a.join("plan.json")).expect("read plan a"))
            .expect("parse plan a");
    assert_eq!(
        plan_a.get("plant").and_then(Value::as_str),
        Some("wrong_refusal"),
        "plan.json must carry plant=wrong_refusal"
    );
    let lines_a = read_jsonl_values(&run_a);
    let sum_a = lines_a
        .iter()
        .find(|v| v.get("tag").and_then(Value::as_str) == Some("summary"))
        .expect("summary a");
    assert_eq!(
        sum_a.get("plant").and_then(Value::as_str),
        Some("wrong_refusal"),
        "summary must carry plant=wrong_refusal"
    );
    let rep_a = validate_run_dir(&run_a);
    assert_eq!(rep_a.plan_plant.as_deref(), Some("wrong_refusal"));
    assert!(
        !rep_a.eligible_for_criterion_evidence("BD-0049"),
        "planted run must never count as criterion evidence"
    );

    // Subcase B: without E2E_PLANT -> neither plan.json nor summary carries `plant`.
    let dir_clean = fresh_run_dir("plant_unset");
    let spec_file_b = dir_clean.join("spec.json");
    fs::write(&spec_file_b, base_spec.to_string()).expect("write spec b");
    let run_b = dir_clean.join("run");
    let run_b_str = run_b.to_string_lossy().into_owned();
    let spec_b_str = spec_file_b.to_string_lossy().into_owned();

    let (rc, _, err) = run_harness_cli(
        &[
            "e2e",
            "plan",
            &run_b_str,
            "--spec",
            &spec_b_str,
            "--script",
            "plant_test",
            "--run-id",
            "plant-b",
        ],
        &[],
        &["E2E_PLANT"],
    );
    assert_eq!(rc, EXIT_OK, "clean plan failed: {err}");
    let (rc, _, err) = run_harness_cli(
        &["e2e", "cab-step", &run_b_str, "flags", "--", &frr, "flags"],
        &[],
        &["E2E_PLANT"],
    );
    assert_eq!(rc, EXIT_OK, "clean cab-step failed: {err}");
    let (rc, _, err) = run_harness_cli(&["e2e", "finish", &run_b_str], &[], &["E2E_PLANT"]);
    assert_eq!(rc, EXIT_OK, "clean finish failed: {err}");

    let plan_b: Value =
        serde_json::from_str(&fs::read_to_string(run_b.join("plan.json")).expect("read plan b"))
            .expect("parse plan b");
    assert!(
        plan_b.as_object().is_some_and(|o| !o.contains_key("plant")),
        "plan.json must omit `plant` when E2E_PLANT is unset: {plan_b}"
    );
    let lines_b = read_jsonl_values(&run_b);
    let sum_b = lines_b
        .iter()
        .find(|v| v.get("tag").and_then(Value::as_str) == Some("summary"))
        .expect("summary b");
    assert!(
        sum_b.as_object().is_some_and(|o| !o.contains_key("plant")),
        "summary must omit `plant` when E2E_PLANT is unset: {sum_b}"
    );
}
