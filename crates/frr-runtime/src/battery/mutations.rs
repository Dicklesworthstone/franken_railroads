#![cfg(test)]
//! Consume the original registry runner's exact baseline, activation and
//! failure evidence. The E2E producer always runs it anew and keeps its
//! raw streams. Unit tests replay captures, not gate evidence.
use super::*;
use manifest::MUTANTS;
use std::{collections::BTreeSet, fs, process::Command};

fn expected(id: &str) -> (&'static str, &'static str, &'static [&'static str]) {
    match id {
        "mut-rt3-early-ack" => (
            "frr-runtime",
            "lib:lab::rt3::tests",
            &["acknowledgement_follows_publication"],
        ),
        "mut-rt3-stale-head-first" => (
            "frr-runtime",
            "lib:lab::rt3::tests",
            &["retry_after_intervening_commit"],
        ),
        "mut-rt3-key-across-principals" => (
            "frr-runtime",
            "lib:lab::rt3::tests",
            &["key_scope_and_payload_conflict"],
        ),
        "mut-rt2-gc-heads-only" => (
            "frr-store",
            "lib:suite::memory::tests",
            &[
                "reclaim_races_install",
                "reclaim_races_publish",
                "retained_reader_resume",
            ],
        ),
        "mut-rt1-per-slice-cap-reset" => (
            "frr-runtime",
            "lib:sweep::tests",
            &[
                "two_plus_two_plus_one",
                "two_plus_two_plus_one_with_reconnect",
            ],
        ),
        _ => panic!("unknown target {id}"),
    }
}

fn names_match(actual: &Value, suite: &str, names: &[&str]) -> bool {
    let prefix = suite.strip_prefix("lib:").unwrap();
    actual.as_array().is_some_and(|v| {
        v.len() == names.len()
            && names
                .iter()
                .all(|name| v.contains(&json!(format!("{prefix}::{name}"))))
    })
}

pub(super) fn failures(report: &Value) -> Vec<String> {
    let baseline = report["baselines"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let rows = report["mutants"].as_array().map_or(&[][..], Vec::as_slice);
    let mut failures = vec![];
    if report["schema"] != "frr-mutation-report/1"
        || baseline.len() != 3
        || rows.len() != MUTANTS.len()
    {
        failures.push("unexpected report schema or denominator".to_owned());
    }
    for id in MUTANTS {
        let (package, test, names) = expected(id);
        let matching: Vec<_> = rows.iter().filter(|row| row["id"] == id).collect();
        let green = baseline.iter().any(|b| {
            b["package"] == package
                && b["test"] == test
                && b["exit_code"] == 0
                && b["ok"] == true
                && b["reason"].is_null()
        });
        if !matches!(matching.as_slice(),[m] if green && m["package"]==package && m["test"]==test &&
            m["verdict"]=="Killed" && m["reason"].is_null() && m["activation"].as_u64().is_some_and(|n|n>0) &&
            m["exit_code"].as_i64().is_some_and(|v|v>0) &&
            names_match(&m["kills"],test,names) && names_match(&m["failed"],test,names))
        {
            failures.push(id.to_owned());
        }
    }
    if failures.is_empty()
        && (report["summary"]["killed"] != MUTANTS.len()
            || report["summary"]["invalid_run"] != 0
            || report["summary"]["survived"] != 0)
    {
        failures.push("inconsistent mutation totals".to_owned());
    }
    failures
}

pub(super) fn run(dir: &Path, plant: bool) -> Value {
    let path = dir.join("registered.json");
    let captures = dir.join("activation");
    assert!(!path.exists() && !captures.exists());
    let mut declared = BTreeSet::new();
    for native in [false, true] {
        for row in manifest::load(native)["scenarios"].as_array().unwrap() {
            for id in row["mutations"].as_array().unwrap() {
                declared.insert(id.as_str().unwrap().to_owned());
            }
        }
    }
    assert_eq!(declared, BTreeSet::from(MUTANTS.map(String::from)));
    // Use the same Cargo profile as the running native test executable.
    // A copied binary, a PATH entry or an unrelated target tree cannot
    // silently supply the mutation verifier.
    let exe = env::current_exe().unwrap();
    let profile = exe
        .ancestors()
        .find(|p| p.ends_with("debug") || p.ends_with("release"))
        .expect("run the test artifact in its Cargo profile");
    let mut cmd = Command::new(profile.join("xtask"));
    cmd.current_dir(env::var_os("E2E_REPO").expect("repository root"))
        .arg("mutants")
        .env_remove("FRR_BATTERY_NOOP");
    if plant {
        cmd.env("FRR_BATTERY_NOOP", MUTANTS[0]);
    }
    for id in &declared {
        cmd.args(["--only", id]);
    }
    let status = cmd
        .arg("--report")
        .arg(&path)
        .arg("--capture-dir")
        .arg(&captures)
        .status()
        .unwrap();
    let report: Value = serde_json::from_reader(File::open(path).unwrap()).unwrap();
    let mut failed = failures(&report);
    for id in &declared {
        let marker = format!("MUTANT_ACTIVATED: {id}");
        let mut active = false;
        for stream in ["stderr", "stdout"] {
            let bytes = fs::read_to_string(captures.join(format!("{id}.{stream}"))).unwrap();
            if bytes.contains(&marker) {
                active = true;
            }
        }
        if !active {
            failed.push(format!("{id}: activation missing"));
        }
    }
    let passed = failed.is_empty() && status.success();
    eprintln!(
        "declared={} failed={failed:?} runner={status}",
        declared.len()
    );
    json!({"declared":declared,"failed":failed,"passed":passed,"runner_exit":status.code(),"report":report})
}
