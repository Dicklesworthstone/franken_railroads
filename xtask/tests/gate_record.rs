//! BD-0059. Drive the actual dispatcher and registry on isolated CV-7
//! producer captures. No scheduled-core claim is made from test data.
mod common;
#[path = "gate_record/receipts.rs"]
mod receipts;

use common::{file, put, read};
use receipts::*;
use serde_json::{Value as Json, json};
use std::{fs, path::Path, process::Command};
use xtask::ledger;

const PAIR: &[&str] = &[PERF, PURE];
const WRITE: &[&str] = &["--write", RECORD, "--reviewer", "test-fixture-only"];

fn judge(t: Json, p: Json) -> Json {
    run(&pair(t, p), PAIR, &[], 0)
}
fn passing() -> Json {
    perf(800, 800, 800, false)
}
fn invalid(r: &Json, rule: &str) {
    assert_eq!(r["verdict"], "fail", "invalid receipt got a decision");
    assert_eq!(r["reason"], "invalid-evidence");
    assert!(
        r["invalid_evidence"].to_string().contains(rule),
        "wrong validity rule: {}",
        r["invalid_evidence"]
    );
}

#[test]
fn gate_record_schema_valid() {
    let d = pair(passing(), purity());
    let r = run(&d, PAIR, WRITE, 0);
    let text = fs::read_to_string(d.join(RECORD)).unwrap();
    let t = ledger::front_matter(&text).unwrap();
    assert!(ledger::record_problems(&t, false).is_empty());
    assert_eq!(t["verdict"].as_str(), Some("Pass"));
    assert_eq!(t["filer"].as_str(), Some("BD-0059"));
    assert_eq!(
        t["spec"].as_str(),
        Some("sha256:8073971cf2f337bb7b4f3ce533c9c3bf56fece3388233d06284c0be729e56197")
    );
    assert_eq!(t["measured"].as_array().unwrap().len(), 9);
    assert_eq!(r["figures"].as_array().unwrap().len(), 9);
    assert_eq!(r["evidence"].as_array().unwrap().len(), 2);
    for (i, path) in PAIR.iter().enumerate() {
        let sha = format!(
            "sha256:{}",
            ledger::sha256_hex(&fs::read(d.join(path)).unwrap())
        );
        assert_eq!(r["evidence"][i]["path"], *path);
        assert_eq!(r["evidence"][i]["sha256"], sha);
        assert!(text.contains(&sha));
    }
    for term in [
        "500000 events/s",
        "HYPOTHESIS",
        "TARGET",
        "1.1 µs",
        "2 µs",
        "1 µs",
        "71.8 min/year",
        "host-contended false",
        "2-3,8",
    ] {
        assert!(text.contains(term), "record omitted {term}");
    }
    ledger::append_index(&d, &d.join(RECORD), None, "2026-12-26T00:00:00Z").unwrap();
    assert_eq!(common::run(&d).exit(), 0);
    assert_eq!(
        run(&d, PAIR, &["--check", RECORD], 0)["record_matches"],
        true
    );
    eprintln!(
        "BD-0005 template, owner row, nine measured figures, both indexed evidence digests and replay verified"
    );
}

#[test]
fn verdict_rule() {
    for (sub, region, con, want) in [
        (800, 800, 800, "pass"),
        (1500, 800, 1800, "fail-floor"),
        (800, 800, 2500, "fail-redesign"),
        (2001, 800, 1800, "fail-redesign"),
        (800, 2001, 1800, "fail-redesign"),
        (1001, 800, 2001, "fail-redesign"),
    ] {
        let r = judge(perf(sub, region, con, false), purity());
        assert_eq!(
            r["verdict"], want,
            "wrong consequence for queue {sub}/{region}/{con} ns"
        );
        assert!(r["reason"].is_null());
    }
}

#[test]
fn inclusive_boundaries_pass() {
    for ps in [800_000, 1_200_000] {
        let mut t = perf(1000, 2000, 2000, false);
        t["calibration"] = calibration(ps, false);
        let r = judge(t, purity());
        assert_eq!(
            r["verdict"], "pass",
            "inclusive floor or spin bound was rejected"
        );
        assert_eq!(r["figures"][5]["events_per_second"], 500000.0);
        assert_eq!(r["figures"][5]["below_500k"], false);
    }
}

#[test]
fn missing_allocation_invalid() {
    let mut t = passing();
    t.as_object_mut().unwrap().remove("allocation");
    invalid(&judge(t, purity()), "allocation");
    let mut t = passing();
    t["runs"][2]["host"]["applied_affinity"] = json!("8");
    invalid(&judge(t, purity()), "allocation changed");
    let mut t = passing();
    t["allocation"]["host"]["scheduled_cores"] = json!(4);
    invalid(&judge(t, purity()), "affinity");
    let mut t = passing();
    t["runs"][0]["load_milli"] = json!([100, 3001]);
    invalid(&judge(t, purity()), "contention mismatch");
}

#[test]
fn missing_potency_invalid() {
    let mut t = passing();
    t.as_object_mut().unwrap().remove("calibration");
    invalid(&judge(t, purity()), "calibration");
    for delta in [600_000, 1_201_000] {
        let mut t = passing();
        t["calibration"] = calibration(delta, false);
        invalid(&judge(t, purity()), "spin potency");
    }
    let mut t = passing();
    t["calibration"]["capture"]["result"]["pairs"][8]["spin_ns"] = json!(10);
    invalid(&judge(t, purity()), "potency pair");
}

#[test]
fn purity_failure_invalid() {
    let mut p = purity();
    p["violations"] = json!(1);
    p["details"] = json!([{"source":"frr-kernel","rule":"kernel/runtime"}]);
    invalid(&judge(passing(), p), "PO-KERN-2 violations");
    let mut p = purity();
    p["selections"][0]["packages"]
        .as_array_mut()
        .unwrap()
        .push(json!("asupersync v0.7.0|"));
    invalid(&judge(passing(), p), "kernel/runtime");
    let mut p = purity();
    p["selections"].as_array_mut().unwrap().pop();
    invalid(&judge(passing(), p), "missing production feature");
    let mut p = purity();
    p["selections"][0]["target"] = json!("native");
    invalid(&judge(passing(), p), "partial selection");
}

#[test]
fn host_contended_sole_basis_not_pass() {
    for ns in [800, 2500] {
        let t = perf(ns, ns, ns, true);
        let d = pair(t, purity());
        let r = run(&d, PAIR, &[], 0);
        assert_eq!(r["verdict"], "fail");
        assert_eq!(r["reason"], "host-contended");
        assert!(r["record"].as_str().unwrap().contains("Rerun BD-0057"));
        file(&d, SECOND, &cv7("BD-0057", passing()).to_string());
        let both = run(&d, &[PERF, PURE, SECOND], &[], 0);
        assert_eq!(both["figures"].as_array().unwrap().len(), 18);
        assert_eq!(
            both["verdict"], "pass",
            "a slow contended sample cannot order redesign"
        );
        assert_eq!(
            both,
            run(&d, &[SECOND, PERF, PURE], &[], 0),
            "receipt ordering changed the verdict or report"
        );
    }
}

#[test]
fn margin_to_target_reported() {
    let r = judge(perf(800, 800, 1600, false), purity());
    assert_eq!(r["verdict"], "pass");
    let con = &r["figures"][5];
    assert_eq!(con["world"], "continental");
    assert_eq!(con["variant"], "queue");
    assert_eq!(con["margin_to_target_us"], 0.49, "40-minute budget delta");
    assert_eq!(con["margin_to_1_1_us"], 0.50, "exact 1.1 µs delta");
    assert_eq!(con["events_per_second"], 625000.0);
    assert_eq!(con["at_most_1_1_us"], false);
    eprintln!("1.6 µs/event passes M0 and exceeds both ID-33 targets");
}

#[test]
fn unregistered_rule_refused() {
    let d = pair(passing(), purity());
    dispatch(&d, "GATE-KERN-9", "m0-spike", PAIR, WRITE, 2);
    dispatch(&d, "GATE-KERN-1", "m1-floor", PAIR, WRITE, 2);
    for key in [
        read(KEY).replace("BD-0059", "BD-0120"),
        read(KEY) + "\nretired = \"2026-12-26\"\n",
    ] {
        put(&d, KEY, &key);
        run(&d, PAIR, WRITE, 2);
    }
    assert!(!d.join(RECORD).exists());
}

fn write_floor(d: &Path) {
    let r = run(d, PAIR, WRITE, 0);
    assert_eq!(r["verdict"], "fail-floor");
    ledger::append_index(d, &d.join(RECORD), None, "2026-12-26T00:00:00Z").unwrap();
}

#[test]
fn filed_record_checked() {
    let d = pair(perf(1500, 800, 1800, false), purity());
    write_floor(&d);
    let original = fs::read_to_string(d.join(RECORD)).unwrap();
    assert_eq!(
        run(&d, PAIR, &["--check", RECORD], 0)["record_matches"],
        true
    );
    for (from, to) in [
        ("verdict = \"Fail\"", "verdict = \"Pass\""),
        ("**fail-floor**", "**pass**"),
        ("BD-0059", "BD-0120"),
        ("1.1 µs/event", "2.5 µs/event"),
    ] {
        let bad = original.replacen(from, to, 1);
        assert_ne!(bad, original, "plant absent {from}");
        put(&d, "edited.md", &bad);
        assert_eq!(
            run(&d, PAIR, &["--check", "edited.md"], 0)["record_matches"],
            false
        );
    }
    assert_eq!(
        run(&d, PAIR, WRITE, 5)["verdict"],
        "fail-floor",
        "write collision reports I/O"
    );
    assert_eq!(fs::read_to_string(d.join(RECORD)).unwrap(), original);
    // An explicit scratch run for the seven-step e2e control. Its receipts
    // are fixtures and never enter the project's delivery ledger.
    // Run the milestone evaluator against an actual registered use in
    // this scratch tree. A legitimate fail-floor must be readable even
    // when that use cannot meet its Pass criterion.
    file(
        &d,
        "docs/delivery/uses/M0-exit/GATE-KERN-1.md",
        r#"+++
consumer = "M0-exit"
gate = "GATE-KERN-1"
spec_revision = "sha256:8073971cf2f337bb7b4f3ce533c9c3bf56fece3388233d06284c0be729e56197"
trigger = "exercise the spike receipt parser in an isolated test ledger"
required_keys = ["m0-spike"]
required_kind = "Performance"
rule = "all-of"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0059"

[scope_selector]
Profile = "T-KERN-1/m0-spike"
+++
"#,
    );
    assert_eq!(common::run(&d).exit(), 0);
    eprintln!("M0_GATE_KERN1_PLANTED_ROOT={}", d.display());
}

#[test]
fn unresolved_evidence_exit3() {
    let d = pair(passing(), purity());
    let r = run(&d, &[PERF, "absent.json"], &[], 3);
    assert_eq!(r["unresolved_evidence"], json!(["absent.json"]));
    assert!(r["record"].is_null());
    put(
        &d,
        PERF,
        &cv7("BD-0057", perf(800, 800, 2500, false)).to_string(),
    );
    invalid(&run(&d, PAIR, &[], 0), "indexed sha256");
}

#[test]
fn bound_artifacts_schema_and_revision() {
    let d = empty();
    let raw = passing().to_string();
    let path = "docs/evidence/BD-0057/measurement.json";
    put(&d, path, &raw);
    let mut rec = cv7("BD-0057", Json::Null);
    rec["artifacts"] =
        json!([{"path":path,"sha256":format!("sha256:{}",ledger::sha256_hex(raw.as_bytes()))}]);
    file(&d, PERF, &rec.to_string());
    file(&d, PURE, &cv7("BD-0058", purity()).to_string());
    assert_eq!(run(&d, PAIR, &[], 0)["verdict"], "pass");
    put(&d, path, &format!("{raw}\n"));
    invalid(&run(&d, PAIR, &[], 0), "artifact sha256");
    for (name, v, rule) in [
        ("lane", json!(1), "CV-7 schema"),
        ("commit", json!("c".repeat(40)), "revisions differ"),
        (
            "tests",
            json!([{"name":"PO-KERN-2","verdict":"fail"}]),
            "unsuccessful",
        ),
    ] {
        let d = empty();
        let mut bad = cv7("BD-0057", passing());
        bad[name] = v;
        file(&d, PERF, &bad.to_string());
        file(&d, PURE, &cv7("BD-0058", purity()).to_string());
        invalid(&run(&d, PAIR, &[], 0), rule);
    }
}

#[test]
fn swapped_cohort_or_inconsistent_rates_cannot_decide() {
    for (key, bad, rule) in [
        ("workload_digest", json!("f".repeat(64)), "wrong workload"),
        (
            "events_per_core_second",
            json!(99999999999_u64),
            "invalid time",
        ),
        ("variant", json!("queue"), "duplicate"),
    ] {
        let mut t = passing();
        t["runs"][1]["result"][key] = bad;
        invalid(&judge(t, purity()), rule);
    }
}

#[test]
fn no_report_written_on_usage_and_io_failures_are_distinct() {
    let d = pair(passing(), purity());
    run(&d, PAIR, &["--write", RECORD], 2);
    run(
        &d,
        PAIR,
        &["--write", RECORD, "--reviewer", "unreviewed"],
        2,
    );
    run(&d, &[PERF, PERF, PURE], &[], 2);
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(&d)
        .args([
            "gate-record",
            "GATE-KERN-1",
            "--key",
            "m0-spike",
            "--receipts",
            PERF,
            PURE,
            "--report",
            "missing-dir/out.json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(5));
    assert!(!d.join(RECORD).exists());
    eprintln!(
        "missing reviewer, duplicate input, and unwritable destination never wrote a gate record"
    );
}
