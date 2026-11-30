//! BD-0007.3 tests 1–8 and the `e2e/week0_runner_selftest.sh` run, against
//! the real `e2e/lib/week0_runner.sh` and `e2e/lib/week0_validate.py`.
//!
//! Each case writes a small script under `CARGO_TARGET_TMPDIR` that sources the
//! runner by absolute path, runs it with `bash`, and reads the run directory.
//! Nothing in the source tree is written and nothing is deleted.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn scratch() -> PathBuf {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bd0007-3-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

struct Run {
    out: Output,
    dir: PathBuf,
}

impl Run {
    fn code(&self) -> Option<i32> {
        self.out.status.code()
    }

    fn records(&self) -> Vec<Value> {
        let text = fs::read_to_string(self.dir.join("log.jsonl")).unwrap_or_default();
        text.lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    fn step(&self, id: &str) -> Value {
        self.records()
            .into_iter()
            .find(|r| r["step"] == id && r["tag"] != "interruption")
            .unwrap_or_else(|| panic!("no record for step {id}"))
    }

    fn summary(&self) -> Value {
        let s: Vec<Value> = self
            .records()
            .into_iter()
            .filter(|r| r["tag"] == "summary")
            .collect();
        assert_eq!(s.len(), 1, "exactly one summary");
        s[0].clone()
    }

    fn validate(&self) -> (Value, Option<i32>) {
        let out = Command::new("python3")
            .arg("-I")
            .arg(repo().join("e2e/lib/week0_validate.py"))
            .arg("validate")
            .arg(&self.dir)
            .output()
            .expect("spawn python3");
        let v: Value = serde_json::from_slice(&out.stdout).expect("validator prints JSON");
        eprintln!(
            "validate {} -> {v} (exit {:?})",
            self.dir.display(),
            out.status.code()
        );
        (v, out.status.code())
    }
}

/// Write `<name>.sh` (runner sourced by absolute path, then `body`), run it.
fn run(name: &str, body: &str, env: &[(&str, &str)]) -> Run {
    let root = scratch();
    let script = root.join(format!("{name}.sh"));
    let lib = repo().join("e2e/lib/week0_runner.sh");
    fs::write(
        &script,
        format!("set -euo pipefail\nsource \"{}\"\n{body}\n", lib.display()),
    )
    .unwrap();
    let out_root = root.join("out");
    let mut cmd = Command::new("bash");
    cmd.arg(&script)
        .env("W0_OUT_ROOT", &out_root)
        .env("W0_RUN_ID", name)
        .env_remove("E2E_PLANT");
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("spawn bash");
    eprintln!(
        "[{name}] exit {:?}\nstderr:\n{}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    Run {
        out,
        dir: out_root.join(name).join(name),
    }
}

const WRITE_OK: &str = r#"sh -c 'printf "{\"violations\": 0, \"rows\": 3}" > r.json'"#;

/// Test 1: a failing step stops the run; later steps are `unexecuted` and
/// their producers never run; the summary names the failing step; exit 2.
#[test]
fn w0_failing_step_stops() {
    let r = run(
        "t1_stop",
        &format!(
            r#"w0_plan BD-0007.3 s1 r.json 'violations == 0' s2 r.json 'rows == 99' s3 m.json 'ran == 1' s4 r.json 'violations == 0'
w0_artifact_step s1 r.json 'violations == 0' -- {WRITE_OK}
w0_artifact_step s2 r.json 'rows == 99'
w0_artifact_step s3 m.json 'ran == 1' -- sh -c 'printf "{{\"ran\": 1}}" > m.json'
w0_artifact_step s4 r.json 'violations == 0'
w0_finish"#
        ),
        &[],
    );
    assert_eq!(r.code(), Some(2));
    assert_eq!(r.step("s1")["verdict"], "pass");
    assert_eq!(r.step("s2")["verdict"], "fail");
    assert_eq!(r.step("s3")["verdict"], "unexecuted");
    assert_eq!(r.step("s4")["verdict"], "unexecuted");
    assert!(
        !r.dir.join("m.json").exists(),
        "s3's producer must not run after s2 failed"
    );
    let s = r.summary();
    assert_eq!(s["first_failing"], "s2");
    assert_eq!(
        (
            s["passed"].as_u64(),
            s["failed"].as_u64(),
            s["unexecuted"].as_u64()
        ),
        (Some(1), Some(1), Some(2))
    );
    assert_eq!(r.validate().1, Some(2));
}

/// Test 2: three passing steps give denominator 3, passed 3, exit 0.
#[test]
fn w0_all_pass_exit0() {
    let r = run(
        "t2_pass",
        &format!(
            r#"w0_plan BD-0007.3 a r.json 'violations == 0' b r.json 'rows >= 3 && rows < 4' c r.json 'child_exit == null'
w0_artifact_step a r.json 'violations == 0' -- {WRITE_OK}
w0_artifact_step b r.json 'rows >= 3 && rows < 4'
w0_artifact_step c r.json 'child_exit == null'
w0_finish"#
        ),
        &[],
    );
    assert_eq!(r.code(), Some(0));
    let s = r.summary();
    assert_eq!(
        (s["denominator"].as_u64(), s["passed"].as_u64()),
        (Some(3), Some(3))
    );
    assert_eq!(s["runner"], "week0-minimal");
    assert_eq!(s["bead"], "BD-0007.3");
    let (v, code) = r.validate();
    assert_eq!(
        (v["verdict"].as_str(), v["met"].as_bool(), code),
        (Some("Valid"), Some(true), Some(0))
    );
    assert!(
        r.dir.join("plan.json").is_file(),
        "plan.json is written before execution"
    );
}

/// Test 3: a producer that cannot launch is a `runner_fault` (launch); a
/// producer that exits 0 without its object is a fault (output); both exit 3.
/// A producer's own non-zero exit is only `child_exit`, judged by the
/// predicate. A malformed predicate is refused at plan time.
#[test]
fn w0_setup_fault_exit3() {
    let launch = run(
        "t3_launch",
        r#"w0_plan BD-0007.3 p r.json 'violations == 0' q r.json 'violations == 0'
w0_artifact_step p r.json 'violations == 0' -- frr-w0-definitely-missing
w0_artifact_step q r.json 'violations == 0'
w0_finish"#,
        &[],
    );
    assert_eq!(launch.code(), Some(3));
    assert_eq!(launch.step("p")["tag"], "runner_fault");
    assert_eq!(launch.step("p")["phase"], "launch");
    assert_eq!(launch.step("q")["verdict"], "unexecuted");

    let missing = run(
        "t3_output",
        r#"w0_plan BD-0007.3 p r.json 'violations == 0'
w0_artifact_step p r.json 'violations == 0' -- true
w0_finish"#,
        &[],
    );
    assert_eq!(missing.code(), Some(3));
    assert_eq!(missing.step("p")["phase"], "output");

    let child2 = run(
        "t3_child_exit",
        r#"w0_plan BD-0007.3 p r.json 'violations == 0 && child_exit == 2'
w0_artifact_step p r.json 'violations == 0 && child_exit == 2' -- sh -c 'printf "{\"violations\": 0}" > r.json; exit 2'
w0_finish"#,
        &[],
    );
    assert_eq!(
        child2.code(),
        Some(0),
        "the child's exit is data for the predicate, not the verdict"
    );
    assert_eq!(child2.step("p")["child_exit"], 2);

    let bad_pred = run(
        "t3_bad_predicate",
        "w0_plan BD-0007.3 p r.json 'rows ~ 3'\nw0_finish",
        &[],
    );
    assert_eq!(bad_pred.code(), Some(3));
    assert!(!bad_pred.dir.join("plan.json").exists());
}

/// Test 4: a script that writes its own (well-formed) summary is rejected as
/// a duplicated summary (V3); exit 3.
#[test]
fn w0_forged_summary_rejected() {
    let r = run(
        "t4_forge",
        &format!(
            r#"w0_plan BD-0007.3 a r.json 'violations == 0'
w0_artifact_step a r.json 'violations == 0' -- {WRITE_OK}
printf '%s\n' '{{"tag":"summary","ts_utc":"2026-11-30T00:00:00.000Z","run_id":"t4_forge","script":"t4_forge","denominator":1,"passed":1,"failed":0,"skipped":0,"unexecuted":0,"faults":0,"first_failing":null,"run_manifest":null,"bead":"BD-0007.3","replay_refs":[],"runner":"week0-minimal"}}' >> "$W0_RUN_DIR/log.jsonl"
w0_finish"#
        ),
        &[],
    );
    assert_eq!(r.code(), Some(3));
    let (v, code) = r.validate();
    assert_eq!(
        (v["verdict"].as_str(), v["rule"].as_str(), code),
        (Some("Invalid"), Some("V3"), Some(3))
    );
}

/// Test 5: a step outside `plan.json` is refused by the runner (setup fault)
/// and, if appended to the log by hand, rejected by the validator (V2).
#[test]
fn w0_unplanned_step_rejected() {
    let r = run(
        "t5_unplanned",
        &format!(
            r#"w0_plan BD-0007.3 a r.json 'violations == 0'
w0_artifact_step extra r.json 'violations == 0' -- {WRITE_OK}
w0_finish"#
        ),
        &[],
    );
    assert_eq!(r.code(), Some(3));
    assert_eq!(r.step("extra")["phase"], "setup");
    let (v, _) = r.validate();
    assert_eq!(v["rule"], "V2");

    let hand = run(
        "t5_hand_written",
        &format!(
            r#"w0_plan BD-0007.3 a r.json 'violations == 0'
w0_artifact_step a r.json 'violations == 0' -- {WRITE_OK}
sed -e 's/"step":"a"/"step":"bonus"/' "$W0_RUN_DIR/log.jsonl" > "$W0_RUN_DIR/bonus.jsonl"
cat "$W0_RUN_DIR/bonus.jsonl" >> "$W0_RUN_DIR/log.jsonl"
w0_finish"#
        ),
        &[],
    );
    assert_eq!(hand.code(), Some(3));
    let (v, code) = hand.validate();
    assert_eq!((v["rule"].as_str(), code), (Some("V2"), Some(3)));
}

/// Test 6: a run killed before `w0_finish` has no summary and validates as
/// `Incomplete`, never a pass; an `exit 1` mid-run is recorded as an
/// interruption and exits 3.
#[test]
fn w0_missing_summary_incomplete() {
    let killed = run(
        "t6_killed",
        &format!(
            r#"w0_plan BD-0007.3 a r.json 'violations == 0' b r.json 'violations == 0'
w0_artifact_step a r.json 'violations == 0' -- {WRITE_OK}
kill -KILL $$"#
        ),
        &[],
    );
    assert_eq!(killed.code(), None, "killed by a signal");
    assert!(killed.records().iter().all(|r| r["tag"] != "summary"));
    let (v, code) = killed.validate();
    assert_eq!((v["verdict"].as_str(), code), (Some("Incomplete"), Some(3)));

    let bailed = run(
        "t6_exit1",
        &format!(
            r#"w0_plan BD-0007.3 a r.json 'violations == 0' b r.json 'violations == 0'
w0_artifact_step a r.json 'violations == 0' -- {WRITE_OK}
false"#
        ),
        &[],
    );
    assert_eq!(bailed.code(), Some(3), "never exit 1");
    let interruption: Vec<Value> = bailed
        .records()
        .into_iter()
        .filter(|r| r["tag"] == "interruption")
        .collect();
    assert_eq!(interruption.len(), 1);
    assert_eq!(interruption[0]["step"], "b");
    assert_eq!(bailed.validate().0["verdict"], "Incomplete");
}

/// Test 7: a skipped required step is counted skipped, never passed; exit 2.
/// A skip without a reason is refused.
#[test]
fn w0_skip_not_pass() {
    let r = run(
        "t7_skip",
        &format!(
            r#"w0_plan BD-0007.3 a r.json 'violations == 0' b r.json 'violations == 0'
w0_artifact_step a r.json 'violations == 0' -- {WRITE_OK}
w0_skip b 'fixture server unavailable on this host'
w0_finish"#
        ),
        &[],
    );
    assert_eq!(r.code(), Some(2));
    let s = r.summary();
    assert_eq!(
        (s["passed"].as_u64(), s["skipped"].as_u64()),
        (Some(1), Some(1))
    );
    assert_eq!(
        r.step("b")["reason"],
        "fixture server unavailable on this host"
    );
    let (v, code) = r.validate();
    assert_eq!((v["met"].as_bool(), code), (Some(false), Some(2)));

    let no_reason = run(
        "t7_no_reason",
        "w0_plan BD-0007.3 a r.json 'violations == 0'\nw0_skip a ' '",
        &[],
    );
    assert_eq!(no_reason.code(), Some(3));
}

fn keys(v: &Value) -> Vec<String> {
    let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
    k.sort();
    k
}

fn sorted(list: &[&str]) -> Vec<String> {
    let mut k: Vec<String> = list.iter().map(|s| (*s).to_string()).collect();
    k.sort();
    k
}

/// Test 8: field names equal BD-0048/BD-0049's lists (plus CV-8's
/// `predicate` and the Week-0 `child_exit`); Cab-only fields are null.
#[test]
fn w0_record_shape_matches_bd0049() {
    const CAB_ONLY: [&str; 11] = [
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
    let mut artifact = vec![
        "tag",
        "ts_utc",
        "run_id",
        "script",
        "step",
        "object",
        "digest",
        "predicate",
        "child_exit",
        "verdict",
        "duration_ms",
        "alloc",
    ];
    artifact.extend(CAB_ONLY);

    let ok = run(
        "t8_shapes",
        &format!(
            r#"w0_plan BD-0007.3 a r.json 'violations == 0' b r.json 'violations == 0'
w0_artifact_step a r.json 'violations == 0' -- {WRITE_OK}
w0_artifact_step b r.json 'violations == 0' -- frr-w0-definitely-missing
w0_finish"#
        ),
        &[],
    );
    let a = ok.step("a");
    assert_eq!(keys(&a), sorted(&artifact));
    for k in CAB_ONLY {
        assert!(a[k].is_null(), "{k} must be null on an artifact step");
    }
    assert!(a["digest"].as_str().unwrap().starts_with("sha256:"));
    assert_eq!(
        keys(&ok.step("b")),
        sorted(&[
            "tag", "ts_utc", "run_id", "script", "step", "cause", "phase"
        ])
    );
    let s = ok.summary();
    for k in [
        "denominator",
        "passed",
        "failed",
        "skipped",
        "unexecuted",
        "first_failing",
        "run_manifest",
        "bead",
        "replay_refs",
        "runner",
    ] {
        assert!(s.get(k).is_some(), "summary lacks {k}");
    }
    assert!(
        s.get("plant").is_none(),
        "no plant field on an unplanted run"
    );

    let planted = run(
        "t8_plant",
        &format!(
            "w0_plan BD-0007.3 a r.json 'violations == 0'\nw0_artifact_step a r.json 'violations == 0' -- {WRITE_OK}\nw0_finish"
        ),
        &[("E2E_PLANT", "demo_plant")],
    );
    assert_eq!(planted.summary()["plant"], "demo_plant");
    let plan: Value =
        serde_json::from_str(&fs::read_to_string(planted.dir.join("plan.json")).unwrap()).unwrap();
    assert_eq!(plan["plant"], "demo_plant");

    let killed = run(
        "t8_interrupt",
        "w0_plan BD-0007.3 a r.json 'violations == 0'\nfalse",
        &[],
    );
    let i: Vec<Value> = killed
        .records()
        .into_iter()
        .filter(|r| r["tag"] == "interruption")
        .collect();
    assert_eq!(
        keys(&i[0]),
        sorted(&["tag", "ts_utc", "run_id", "script", "step", "cause"])
    );
}

/// `e2e/week0_runner_selftest.sh`: green exits 0 with denominator 3; the
/// planted `forge_summary` run exits 3.
#[test]
fn week0_runner_selftest_e2e() {
    let root = scratch().join("selftest");
    let script = repo().join("e2e/week0_runner_selftest.sh");
    let go = |run_id: &str, plant: Option<&str>| {
        let mut cmd = Command::new("bash");
        cmd.arg(&script)
            .env("W0_OUT_ROOT", &root)
            .env("W0_RUN_ID", run_id)
            .env_remove("E2E_PLANT");
        if let Some(p) = plant {
            cmd.env("E2E_PLANT", p);
        }
        let out = cmd.output().unwrap();
        eprintln!(
            "[selftest {run_id}] exit {:?}\n{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        );
        Run {
            out,
            dir: root.join("week0_runner_selftest").join(run_id),
        }
    };
    let green = go("green", None);
    assert_eq!(green.code(), Some(0));
    let s = green.summary();
    assert_eq!(
        (s["denominator"].as_u64(), s["passed"].as_u64()),
        (Some(3), Some(3))
    );
    assert_eq!(green.step("sub_fail")["child_exit"], 2);
    assert_eq!(green.step("sub_launch_fault")["child_exit"], 3);

    let forged = go("forged", Some("forge_summary"));
    assert_eq!(forged.code(), Some(3));
    assert_eq!(forged.step("sub_pass")["phase"], "output");
    assert_eq!(forged.summary()["plant"], "forge_summary");
}
