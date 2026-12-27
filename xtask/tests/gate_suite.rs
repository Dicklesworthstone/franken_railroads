//! BD-0081.1. These scratch CV-7 envelopes exercise the real filing and replay
//! code. Native observations in this file are planted test inputs only.
mod common;
use common::{file, fixture, put, read};
use frr_store::suite::{CaseVerdict, memory};
use serde_json::{Value as Json, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};
use xtask::ledger;

const GATE: &str = "GATE-SUITE-3";
const KEYS: &str = "registries/gate_keys/GATE-SUITE-3.toml";
const CV7: &str = "docs/delivery/receipts/BD-0081.1/2026-12-27-store.json";
const DIR: &str = "docs/delivery/gates/GATE-SUITE-3";
const EVENT: &str = "docs/delivery/events/2026-12-27-kill-suite-2-fired.md";
const FILER: &str = "BD-0081.1";
const DATE: &str = "2026-12-27";

fn repo(observations: &[Json]) -> PathBuf {
    let dir = fixture("suite-3");
    put(&dir, KEYS, &read(KEYS));
    fs::create_dir_all(dir.join(DIR)).unwrap();
    let mut artifacts = Vec::new();
    for (i, v) in observations.iter().enumerate() {
        let path = format!("fixtures/observation-{i}.json");
        let data = v.to_string();
        put(&dir, &path, &data);
        let hash = ledger::sha256_hex(data.as_bytes());
        artifacts.push(json!({"path":path,"sha256":format!("sha256:{hash}")}));
    }
    let envelope = json!({
        "bead":FILER,"kind":"digest","date":DATE,"commit":"a".repeat(40),
        "lane":"synthetic-test-only","runner":null,"run_dir_digest":null,
        "summary":null,"tests":[],"artifacts":artifacts
    });
    file(&dir, CV7, &envelope.to_string());
    dir
}

fn decide(dir: &Path, key: &str, opts: &[&str], code: i32) -> Json {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let report = dir.join(format!(
        "result-{}.json",
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(dir)
        .args(["gate-record", GATE, "--key", key, "--receipts", CV7])
        .args(opts)
        .arg("--report")
        .arg(&report)
        .output()
        .unwrap();
    eprintln!("{key} {opts:?} {output:?}");
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    let r: Json = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
    eprintln!(
        "{key} {} {:?} {}",
        r["verdict"], r["invalid_evidence"], r["reason"]
    );
    assert_eq!(r["unresolved_evidence"], json!([]));
    if code == 0 {
        assert_eq!(r["invalid_evidence"], json!([]));
    } else {
        assert_eq!(r["verdict"], "invalid");
        assert!(r["record"].is_null());
    }
    r
}

fn profile() -> Json {
    json!({
        "schema":"frr.native.durability/1","os":"linux","filesystem_id":"fixture",
        "fsqlite":"0.5.1","revision":"b6586d7a50645dbda4e94afb06d4a3a2c789a2ab",
        "features":["native"],"extensions":[],"journal":"wal","synchronous":"full",
        "install":["write","file_sync_all","verify","atomic_rename","directory_sync_all"],
        "scope":"process reopen only","power_loss_qualified":false
    })
}

fn semantic(fail: Option<&str>) -> Json {
    let baseline = memory::run_full(44);
    assert!(baseline.all_passed());
    let mut planted = baseline.clone();
    if let Some(case) = fail {
        planted
            .results
            .iter_mut()
            .find(|r| r.case == case)
            .unwrap()
            .verdict = CaseVerdict::Fail {
            detail: "injected native divergence".into(),
        };
    }
    json!({"schema":"frr.store.semantic/1","driver":"0.1.0","os":"linux","arch":"x86_64",
        "observation":{"profile":profile(),"memory":baseline,"drained_memory":baseline,"native":planted}})
}

fn plant(dir: &Path, key: &str, verdict: &str) -> String {
    let path = format!("{DIR}/{DATE}-{key}.md");
    let r = decide(
        dir,
        key,
        &["--write", &path, "--reviewer", "fixture-reviewer"],
        0,
    );
    assert_eq!(r["verdict"], verdict, "{r}");
    let text = fs::read_to_string(dir.join(&path)).unwrap();
    assert_eq!(r["record"], text);
    assert_eq!(
        decide(dir, key, &["--check", &path], 0)["record_matches"],
        true
    );
    path
}

#[test]
fn key_file_matches_declared_keys() {
    let src = read(KEYS);
    assert_eq!(ledger::key_file_problems(GATE, &src), Vec::<String>::new());
    let table: toml::Table = src.parse().unwrap();
    let keys = table["keys"].as_table().unwrap();
    assert_eq!(keys.len(), 5);
    for name in [
        "suite-parity",
        "crash-cuts",
        "isolation",
        "reopen",
        "backlog",
    ] {
        assert_eq!(keys[name]["filer"].as_str(), Some(FILER));
        assert!(keys[name].get("retired").is_none());
        let kind = if name == "backlog" {
            "Performance"
        } else {
            "Integrity"
        };
        assert_eq!(keys[name]["kind"].as_str(), Some(kind));
    }
    let rest = src.split_once("[keys.backlog]").unwrap().0;
    let last = &src[rest.len()..];
    for (bad, expected) in [
        (
            format!("{src}\n{}", last.replace("keys.backlog", "keys.throughput")),
            "throughput",
        ),
        (rest.to_owned(), "backlog"),
        (
            format!("{rest}{}", last.replace(FILER, "BD-0081")),
            "backlog",
        ),
    ] {
        let issues = ledger::key_file_problems(GATE, &bad);
        eprintln!("changed {expected}: {issues:?}");
        assert!(issues.iter().any(|s| s.contains(expected)));
    }
}

#[test]
fn record_rejects_undeclared_key() {
    let root = fixture("undeclared");
    put(&root, KEYS, &read(KEYS));
    for (bad, rule) in [
        ("suite_parity", "ledger/path-shape"),
        ("throughput", "ledger/undeclared-key"),
    ] {
        let path = format!("{DIR}/{DATE}-{bad}.md");
        let raw = common::record(GATE, bad, DATE, Some(FILER), "\"Pass\"", common::LINK);
        put(&root, &path, &raw);
        let checks = common::rules(&common::run(&root));
        assert!(checks.contains(&(rule, path)), "{checks:?}");
    }
}

#[test]
fn record_rejects_missing_verdict() {
    let text = common::record(
        GATE,
        "isolation",
        DATE,
        Some(FILER),
        "\"Pass\"",
        common::LINK,
    );
    let mut t = ledger::front_matter(&text).unwrap();
    assert!(ledger::record_problems(&t, false).is_empty());
    t.remove("verdict");
    for bad in [None, Some("filed")] {
        if let Some(v) = bad {
            t.insert("verdict".into(), toml::Value::String(v.into()));
        }
        let issues = ledger::record_problems(&t, false);
        eprintln!("verdict {bad:?} has {issues:?}");
        assert!(issues.iter().any(|s| s.contains("verdict")));
    }
}

#[test]
fn record_rejects_perf_without_host() {
    let dir = repo(&[json!({"schema":frr_bench::backlog::SCHEMA})]);
    let r = decide(&dir, "backlog", &[], 3);
    assert!(
        r["invalid_evidence"][0]["rule"]
            .as_str()
            .unwrap()
            .contains("bench/missing-host"),
        "{r}"
    );
    assert!(!dir.join(EVENT).exists());
}

#[test]
fn record_rejects_merged_kinds() {
    let dir = repo(&[semantic(None), json!({"schema":frr_bench::backlog::SCHEMA})]);
    for key in ["isolation", "backlog"] {
        let r = decide(&dir, key, &[], 3);
        assert_eq!(
            r["invalid_evidence"][0]["rule"],
            "merged Integrity and Performance evidence"
        );
    }
}

#[test]
fn notrun_on_missing_evidence() {
    let dir = repo(&[semantic(None)]);
    plant(&dir, "suite-parity", "pass");
    plant(&dir, "isolation", "pass");
    let path = plant(&dir, "crash-cuts", "not-run");
    let text = fs::read_to_string(dir.join(path)).unwrap();
    let t = ledger::front_matter(&text).unwrap();
    assert_eq!(
        t["verdict"]["NotRun"]["cause"].as_str(),
        Some("missing native observation for this platform")
    );
    assert!(t["scope"]["Profile"].as_str().unwrap().contains("x86_64"));
    assert!(text.contains("Ineligible for M1 exit"));
    assert!(!dir.join(EVENT).exists());
}

#[test]
fn kill_event_on_fail() {
    let dir = repo(&[semantic(Some("isolation"))]);
    let preview = decide(&dir, "isolation", &[], 0);
    assert_eq!(preview["verdict"], "fail");
    assert!(!dir.join(EVENT).exists());
    let path = plant(&dir, "isolation", "fail");
    let text = fs::read_to_string(dir.join(&path)).unwrap();
    let event = fs::read_to_string(dir.join(EVENT)).unwrap();
    let t = ledger::front_matter(&event).unwrap();
    assert_eq!(t["event"].as_str(), Some("KillFired"));
    assert_eq!(t["gate"].as_str(), Some("KILL-SUITE-2"));
    assert_eq!(t["check"].as_str(), Some("isolation"));
    assert_eq!(t["scope"], ledger::front_matter(&text).unwrap()["scope"]);
    for s in [event.as_str(), text.as_str()] {
        assert!(
            s.contains("unqualified") && s.contains("memory driver") && s.contains("KILL-SUITE-2")
        );
    }
    put(&dir, EVENT, &event.replace("memory driver", "other driver"));
    assert_eq!(
        decide(&dir, "isolation", &["--check", &path], 0)["record_matches"],
        false
    );
}

#[test]
fn threshold_change_needs_adr() {
    let key = read(KEYS);
    let revised = key.replace(
        "measured backlog under concurrent append and queries",
        "p99 <= 1 s",
    );
    assert_ne!(revised, key);
    let errors = ledger::key_file_problems(GATE, &revised);
    eprintln!("post hoc threshold: {errors:?}");
    assert!(
        errors
            .iter()
            .any(|s| s.contains("backlog") && s.contains("ADR") && s.contains("new gate version"))
    );
}

#[test]
fn semantic_inputs_are_bound_to_reference_scope_and_artifact() {
    let v = semantic(Some("reader_pin_survives_reclaim"));
    let dir = repo(std::slice::from_ref(&v));
    let isolation = decide(&dir, "isolation", &[], 0);
    assert_eq!(isolation["verdict"], "fail");
    assert!(
        isolation["record"]
            .as_str()
            .unwrap()
            .contains("reader_pin_survives_reclaim")
    );
    put(
        &dir,
        "fixtures/observation-0.json",
        &semantic(None).to_string(),
    );
    let mismatch = decide(&dir, "isolation", &[], 3);
    assert_eq!(
        mismatch["invalid_evidence"][0]["rule"],
        "artifact sha256 mismatch"
    );
    for (path, value, why) in [
        ("/driver", json!("foreign"), "driver version mismatch"),
        ("/arch", json!(" "), "missing target architecture"),
        ("/os", json!("other"), "driver OS mismatch"),
        (
            "/observation/memory/seed",
            json!(45),
            "memory results differ",
        ),
        (
            "/observation/profile/power_loss_qualified",
            json!(true),
            "durability profile",
        ),
        (
            "/observation/native/results/0/case",
            json!("forged"),
            "case or cut order",
        ),
    ] {
        let mut bad = v.clone();
        *bad.pointer_mut(path).unwrap() = value;
        let r = decide(&repo(&[bad]), "suite-parity", &[], 3);
        assert!(
            r["invalid_evidence"][0]["rule"]
                .as_str()
                .unwrap()
                .contains(why),
            "{r}"
        );
    }
}

#[test]
fn process_cuts_and_storage_model_are_separate() {
    use frr_core::Digest;
    use frr_store::memory::CrashPoint;
    let mut observations = vec![semantic(None)];
    let digest = Digest::hash(profile().to_string().as_bytes()).to_string();
    let before = Digest::hash(b"before").to_string();
    let committed = Digest::hash(b"after").to_string();
    for cut in CrashPoint::ALL {
        let after = if cut == CrashPoint::Acknowledgement {
            &committed
        } else {
            &before
        };
        observations.push(json!({
            "cut":cut.as_str(),"verified":true,"prefix_verified":true,
            "disposition_verified":true,"anchor_before":before,"anchor_after":after,"expected":after,
            "pid":9,"seed":44,"signal":9,"profile_digest":digest
        }));
    }
    let no_model = decide(&repo(&observations), "crash-cuts", &[], 0);
    assert_eq!(no_model["verdict"], "not-run");
    observations.push(json!({
        "schema":"frr.store.fault-model/1","driver":"0.1.0","os":"linux","arch":"x86_64",
        "observation":{"storage_fault_model":{
            "profile":profile(),"metadata":"actual closed database preserved",
            "model":"external-object-drop-unsynced/1","lost_directory_control":"cell_corrupted",
            "file_sync":true,"directory_sync":true,"survived":true,"live_readback":true
        }}
    }));
    let pass = decide(&repo(&observations), "crash-cuts", &[], 0);
    assert_eq!(pass["verdict"], "pass");
    assert_eq!(pass["figures"][1]["value"], 5);
    assert_eq!(pass["figures"][2]["value"], 1);
    for cut in 1..=5 {
        let mut bad = observations.clone();
        bad[cut]["prefix_verified"] = json!(false);
        assert_eq!(
            decide(&repo(&bad), "crash-cuts", &[], 0)["verdict"],
            "fail",
            "cut {cut}"
        );
    }
    observations.last_mut().unwrap()["observation"]["storage_fault_model"]["survived"] =
        json!(false);
    assert_eq!(
        decide(&repo(&observations), "crash-cuts", &[], 0)["verdict"],
        "fail"
    );
}
