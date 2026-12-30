//! Exercise the registered CLI against its actual receipt files.
use serde_json::Value;
use std::{fs, path::Path, process::Command};

fn validate(path: &Path, code: i32) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_frr-bench"))
        .arg("validate")
        .arg(path)
        .output()
        .unwrap();
    eprintln!(
        "validate {}: {} {}",
        path.display(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(code));
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn t_kern_17_cli_exercises_all_three_strata_and_pins_its_inputs() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("t17-{}", std::process::id()));
    let out = Command::new(env!("CARGO_BIN_EXE_frr-bench"))
        .args([
            "run",
            "--workload",
            "t-kern-17",
            "--allocation",
            "unpinned",
            "--out",
        ])
        .arg(&root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "dry run {:?}: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    let receipt = root.join("receipt.json");
    let report = validate(&receipt, 0);
    assert_eq!(report["valid"], true);
    assert_eq!(report["host_contended"], true);
    assert_eq!(report["strata"], 3);
    let mut v: Value = serde_json::from_slice(&fs::read(&receipt).unwrap()).unwrap();
    for (i, kind) in ["queued-cancel", "active-cancel", "interactive-under-sweep"]
        .iter()
        .enumerate()
    {
        let run = &v["strata"][i];
        assert_eq!(run["kind"], *kind);
        let a = &run["summary"];
        eprintln!("observed {kind}: {a}");
        assert_eq!(a["enrolled"], 100);
        assert_eq!(a["caps_pass"], true);
        assert_eq!(a["censored_lower_bounds"], false);
        assert!(a["latency_pass"].is_null());
        for p in run["probes"].as_array().unwrap() {
            assert_eq!(p["census"]["workers"], 1);
            assert_eq!(p["census"]["queued_worlds"], 4);
            assert_eq!(p["census"]["finalizers"], if i == 0 { 2 } else { 1 });
            assert_eq!(
                p["disposition"],
                if i == 2 {
                    "eligible-response"
                } else {
                    "cancelled"
                }
            );
            if i == 2 {
                assert_eq!(p["census"]["retained_results"], 5);
            } else {
                assert!(p["finalizer_ns"].is_number());
            }
        }
    }
    let save = |name: &str, object: &Value| {
        let path = root.join(name);
        fs::write(&path, serde_json::to_vec(object).unwrap()).unwrap();
        assert_eq!(validate(&path, 3)["valid"], false);
    };
    let mut altered = v.clone();
    altered["strata"][1]["probes"].as_array_mut().unwrap().pop();
    save("missing-probe.json", &altered);
    let mut altered = v.clone();
    altered["strata"][1]["summary"]["p99_ns"] = Value::from(u64::MAX);
    save("edited-tail.json", &altered);
    let mut altered = v.clone();
    altered["strata"][2]["probes"][0]["index"] = 1.into();
    save("duplicate.json", &altered);
    for i in [0, 2] {
        let mut altered = v.clone();
        altered["strata"][i]["probes"][6]["disposition_ref"] = "0".repeat(64).into();
        save(&format!("substituted-terminal-{i}.json"), &altered);
    }
    let mut altered = v.clone();
    altered["strata"][2]["probes"][0]["census"]["retained_results"] = 0.into();
    save("missing-skewed-batch.json", &altered);
    let mut altered = v.clone();
    altered["strata"][0]["probes"][2]["arrival_ns"] = Value::from(u64::MAX);
    save("future-arrival.json", &altered);
    v["manifest"]["strata"][0]["endpoint"] = "cancel acceptance".into();
    save("new-origin.json", &v);
    let other = root.join("other");
    fs::create_dir(&other).unwrap();
    let other_receipt = other.join("receipt.json");
    fs::copy(&receipt, &other_receipt).unwrap();
    validate(&other_receipt, 3);
    fs::write(other.join("manifest.json"), b"{}").unwrap();
    validate(&other_receipt, 3);
}

// BD-0081. Use the real four-step run, then change one underlying
// observation at a time while leaving its passing summary intact.
const BATTERY: &str =
    "../../docs/evidence/BD-0081.3/2026-12-29/m1_ballast_battery/20261229T083109Z-27075";

fn copy_run(from: &Path, to: &Path) {
    fs::create_dir(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let file = entry.unwrap();
        let dest = to.join(file.file_name());
        if file.file_type().unwrap().is_dir() {
            copy_run(&file.path(), &dest);
        } else {
            fs::copy(file.path(), dest).unwrap();
        }
    }
}

fn battery(root: &Path, info: &str, code: i32) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_frr-bench"))
        .arg("validate")
        .arg(root.join("dry/receipt.json"))
        .arg("--battery")
        .arg(root)
        .output()
        .unwrap();
    let msg = String::from_utf8_lossy(&out.stdout);
    eprintln!("{info}: {msg} {}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(code));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["valid"], code == 0);
    if code == 3 {
        assert_eq!(v["rule"], "bench/ballast-battery");
    }
    v
}

#[test]
fn battery_and_suite_separate() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(BATTERY);
    let report = battery(&source, "retained battery", 0);
    let counts = &report["battery"];
    assert_eq!(counts["handoff_sha256"], frr_bench::t_kern_17::HANDOFF_V1);
    assert_eq!(counts["schedule_seeds"], 66);
    assert_eq!(counts["schedules"], 198);
    assert_eq!(counts["restart_trials"], 14);
    assert_eq!(counts["mutation_kills"].as_array().unwrap().len(), 5);
    assert_ne!(counts["schedule_trace"], counts["restart_trace"]);
    let temp =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ballast-{}", std::process::id()));
    fs::create_dir(&temp).unwrap();
    for (i, (file, pointer)) in [
        ("schedule.json", "/items/0/seeds"),
        ("schedule.json", "/items/0/bounds"),
        ("schedule.json", "/items/0/trace_classes"),
        ("schedule.json", "/items/0/restart/reopen"),
        ("schedule.json", "/items/0/store/after/disposition_seq"),
        ("restart.json", "/items/0/crash_cuts"),
        ("restart.json", "/items/0/mutations"),
        ("schedule.json", "/items/0/queue/depth"),
        (
            "schedule.json",
            "/items/0/worker/permits_released_at_retirement",
        ),
        ("schedule.json", "/items/0/store/after/heads"),
        (
            "schedule.json",
            "/additional/slice_cases/0/transcript_blake3",
        ),
        ("restart.json", "/items/10/restart/admissions_aborted"),
        ("restart.json", "/items/10/store/after/remaining"),
        ("restart.json", "/items/12/store/reopened"),
        ("restart.json", "/anchor_before"),
        ("mutations.json", "/report/mutants/0/activation"),
    ]
    .into_iter()
    .enumerate()
    {
        let root = temp.join(i.to_string());
        copy_run(&source, &root);
        let path = root.join(file);
        let mut data: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        *data.pointer_mut(pointer).unwrap() = Value::Null;
        fs::write(path, serde_json::to_vec(&data).unwrap()).unwrap();
        battery(&root, pointer, 3);
    }
}

#[test]
fn a_rewritten_kill_list_cannot_substitute_an_unregistered_failure() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(BATTERY);
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("retarget-{}", std::process::id()));
    copy_run(&source, &root);
    // Keep the activation and the two reports internally consistent with
    // the edited transcript. Only the independent registration disagrees.
    for name in [
        "registered.json",
        "mutations.json",
        "activation/mut-rt3-early-ack.stdout",
    ] {
        let path = root.join(name);
        let text = fs::read_to_string(&path).unwrap();
        let changed = text.replace("acknowledgement_follows_publication", "other_assertion");
        assert_ne!(text, changed, "{name}");
        fs::write(path, changed).unwrap();
    }
    let report = battery(&root, "substituted killer", 3);
    assert!(
        report["violations"][0]["detail"]
            .as_str()
            .unwrap()
            .contains("substituted mutation target")
    );
}

#[test]
fn rehashed_lost_commit_does_not_satisfy_the_battery() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(BATTERY);
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("fault-{}", std::process::id()));
    copy_run(&source, &root);
    let path = root.join("restart.json");
    let mut report: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let row = report["items"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|t| t["scenario"] == "acknowledgement")
        .unwrap();
    let before = row["native"]["anchor_before"].clone();
    assert_ne!(row["native"]["head"], before);
    for key in ["head", "anchor_after", "expected"] {
        row["native"][key] = before.clone();
    }
    row["store"]["after"]["heads"] = serde_json::json!([before]);
    let pin = |v: Value| {
        Value::String(frr_core::Digest::hash(&serde_json::to_vec(&v).unwrap()).to_string())
    };
    row["schedule_trace_digest"] = pin(serde_json::json!([
        "acknowledgement",
        row["seed"],
        before,
        before,
        true
    ]));
    let heads: Vec<_> = report["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["store"]["after"]["heads"].clone())
        .collect();
    let traces: Vec<_> = report["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["schedule_trace_digest"].clone())
        .collect();
    report["trace_digest"] = pin(Value::Array(traces));
    report["anchor_after"] = pin(Value::Array(heads));
    report["additional"]["anchor_after"] = report["anchor_after"].clone();
    fs::write(&path, serde_json::to_vec(&report).unwrap()).unwrap();
    let v = battery(&root, "coherent loss despite a delivery acknowledgement", 3);
    assert!(
        v["violations"][0]["detail"]
            .as_str()
            .unwrap()
            .contains("committed prefix")
    );
}

#[test]
fn a_declared_kill_needs_the_actual_activation_and_failure() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(BATTERY);
    for stream in ["stderr", "stdout"] {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("ballast-{stream}-{}", std::process::id()));
        copy_run(&source, &root);
        let path = root.join(format!("activation/mut-rt3-early-ack.{stream}"));
        let data = fs::read_to_string(&path).unwrap();
        let changed = data
            .replace("MUTANT_ACTIVATED:", "unrelated:")
            .replace(" ... FAILED", " ... ok");
        assert_ne!(data, changed);
        fs::write(path, changed).unwrap();
        battery(&root, stream, 3);
    }
}
