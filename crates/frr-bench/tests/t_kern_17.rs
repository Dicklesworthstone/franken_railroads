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
