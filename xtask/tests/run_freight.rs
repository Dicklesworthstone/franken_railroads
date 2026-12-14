//! Real CLI coverage of committed boarding outcomes and delivered recovery.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/executed-connection.json");
fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("run-freight-{name}-{}.json", std::process::id()))
}
fn input(name: &str, value: &Value) -> PathBuf {
    let p = path(name);
    fs::write(&p, serde_json::to_vec_pretty(value).unwrap()).unwrap();
    p
}
fn run(p: &Path, until: i64, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(p)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}
fn parsed(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
fn active(report: &Value, car: &str) -> Value {
    report["active"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["car"] == car)
        .unwrap()
        .clone()
}
fn usage(report: &Value, service: &str) -> u64 {
    report["utilization"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["service"] == service)
        .unwrap()["booked_cars"]
        .as_u64()
        .unwrap()
}

#[test]
fn committed_miss_waits_for_delivery_and_preserves_promise_and_prefix() {
    let v: Value = serde_json::from_slice(FIXTURE).unwrap();
    let p = input("delayed", &v);
    let before = parsed(run(&p, 31_199_999, &[]));
    assert_eq!(
        before["missed"], 1,
        "actual readiness after cutoff must miss even before departure"
    );
    assert_eq!(
        before["replacements"], 0,
        "truth must not be consumed before report delivery"
    );
    assert!(before["delivered_reports"].as_array().unwrap().is_empty());
    assert_eq!(active(&before, "20")["revision"], 0);
    assert_eq!(usage(&before, "junction-express"), 1);
    let after = parsed(run(&p, 32_700_000, &[]));
    assert_eq!(after["replacements"], 1);
    assert_eq!(
        after["missed"], 1,
        "a successful replacement must not rewrite the missed attempt"
    );
    assert_eq!(
        after["delivered_reports"][0]["ready_ms"], 30_360_000,
        "connection standard governs readiness"
    );
    assert_eq!(after["delivered_reports"][0]["delivered_ms"], 31_200_000);
    let car = active(&after, "20");
    assert_eq!(car["revision"], 1);
    assert_eq!(car["shipment"], "7");
    assert_eq!(car["promise"], "4");
    assert_eq!(car["promised_delivery_ms"], 34_800_000);
    assert_eq!(car["planned_delivery_ms"], 38_400_000);
    assert_eq!(car["predicted_lateness_ms"], "3600000");
    assert_eq!(after["history"].as_array().unwrap().len(), 1);
    assert_eq!(
        usage(&after, "mill-local"),
        1,
        "traversed prefix stays reserved"
    );
    assert_eq!(usage(&after, "junction-express"), 0);
    assert_eq!(
        usage(&after, "junction-recovery"),
        2,
        "intervening car keeps its place"
    );
}

#[test]
fn checkpoint_before_delivery_resumes_identically_without_duplicate_recovery() {
    let v: Value = serde_json::from_slice(FIXTURE).unwrap();
    let p = input("resume", &v);
    let cp = path("checkpoint");
    let final_cp = path("checkpoint-final");
    let cp_s = cp.to_str().unwrap();
    let final_s = final_cp.to_str().unwrap();
    let paused = parsed(run(&p, 31_199_999, &["--checkpoint", cp_s]));
    assert_eq!(paused["replacements"], 0);
    let resumed = parsed(run(
        &p,
        32_700_000,
        &["--resume", cp_s, "--checkpoint", final_s],
    ));
    let uninterrupted = parsed(run(&p, 32_700_000, &[]));
    assert_eq!(
        resumed, uninterrupted,
        "state, trace, histories and checkpoint identity must all match"
    );
    let again = parsed(run(&p, 32_700_000, &["--resume", final_s]));
    assert_eq!(
        again, uninterrupted,
        "same-horizon resume cannot reapply a report"
    );
    assert!(
        !run(&p, 31_000_000, &["--resume", cp_s]).status.success(),
        "resume cannot turn back the clock"
    );
}

#[test]
fn same_tick_readiness_uses_committed_order_and_one_close_per_boarding() {
    let mut v: Value = serde_json::from_slice(FIXTURE).unwrap();
    v["capacities"][0]["cars"] = json!(2);
    v["capacities"][1]["cars"] = json!(2);
    let mut second = v["batches"][0]["requests"][0].clone();
    second["release"]["car"] = json!(23);
    second["release"]["shipment"] = json!(10);
    second["release"]["promise"] = json!(7);
    v["batches"][0]["requests"]
        .as_array_mut()
        .unwrap()
        .push(second);
    v["boardings"][0]["arrived_ms"] = json!(29_520_000);
    v["boardings"][0]["available_ms"] = json!(29_520_000);
    let mut late = v["boardings"][0].clone();
    late["car"] = json!(23);
    late["same_tick"] = json!("after_close");
    v["boardings"].as_array_mut().unwrap().push(late);
    let p = input("same-tick", &v);
    let r = parsed(run(&p, 30_000_000, &[]));
    assert_eq!(r["eligible_at_cutoff"], 1);
    assert_eq!(
        r["boarded"], 0,
        "cutoff eligibility alone is not physical carriage"
    );
    assert_eq!(r["connections_made"], 0);
    assert_eq!(r["missed"], 1);
    assert_eq!(
        r["boarding_events"], 3,
        "two readiness commits share one run/stop/block closure"
    );
    let outcomes = r["boarding_outcomes"].as_array().unwrap();
    assert_eq!(outcomes[0]["close_event"], outcomes[1]["close_event"]);
    assert!(
        r["delivered_reports"].as_array().unwrap().is_empty(),
        "lag applies even at equal ticks"
    );
    let final_r = parsed(run(&p, 32_700_000, &[]));
    assert_eq!(final_r["replacements"], 1);
    assert_eq!(
        active(&final_r, "20")["revision"],
        0,
        "the cutoff-eligible car must not be replanned without a miss"
    );
    assert_eq!(active(&final_r, "23")["revision"], 1);
}

#[test]
fn full_recovery_preserves_incumbent_and_reports_the_slot_owner() {
    let mut v: Value = serde_json::from_slice(FIXTURE).unwrap();
    v["capacities"][2]["cars"] = json!(1);
    let p = input("full", &v);
    let r = parsed(run(&p, 32_700_000, &[]));
    assert_eq!(r["replacements"], 0);
    assert_eq!(active(&r, "20")["revision"], 0);
    assert!(r["history"].as_array().unwrap().is_empty());
    assert_eq!(
        usage(&r, "junction-express"),
        1,
        "failed replacement must keep the old reservation"
    );
    let refusal = r["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["status"] == "unchanged")
        .unwrap();
    assert_eq!(refusal["reason"]["status"], "capacity_exhausted");
    assert_eq!(refusal["reservation_owners"][0]["car"], "21");
}

#[test]
fn changed_inputs_corrupt_snapshots_and_bad_execution_facts_refuse() {
    let v: Value = serde_json::from_slice(FIXTURE).unwrap();
    let p = input("bad-source", &v);
    let cp = path("bad-checkpoint");
    parsed(run(&p, 31_199_999, &["--checkpoint", cp.to_str().unwrap()]));
    let mut changed = v.clone();
    changed["boardings"][0]["report_lag_ms"] = json!(0);
    let other = input("changed", &changed);
    assert!(
        !run(&other, 32_700_000, &["--resume", cp.to_str().unwrap()])
            .status
            .success()
    );
    let mut saved: Value = serde_json::from_slice(&fs::read(&cp).unwrap()).unwrap();
    saved["until_ms"] = json!(32_700_000);
    let tampered = input("tampered", &saved);
    assert!(
        !run(&p, 32_700_000, &["--resume", tampered.to_str().unwrap()])
            .status
            .success(),
        "changing horizon must not expose undelivered state"
    );
    changed = v.clone();
    changed["boardings"][0]["available_ms"] = json!(0);
    let invalid = input("chronology", &changed);
    assert!(!run(&invalid, 32_700_000, &[]).status.success());
    changed = v.clone();
    changed["boardings"][0]["car"] = json!(21);
    let later = input("later-car", &changed);
    assert!(
        !run(&later, 32_700_000, &[]).status.success(),
        "an observation cannot silently attach to an unissued itinerary"
    );
}

#[test]
fn staggered_loads_share_capacity_and_resume_between_releases() {
    let mut v: Value = serde_json::from_slice(FIXTURE).unwrap();
    let before_second = 24_899_999;
    let mut other = v["batches"][0].clone();
    other["at_ms"] = json!(before_second + 1);
    other["requests"][0]["release"]["car"] = json!(23);
    other["requests"][0]["release"]["ready_ms"] = json!(before_second + 1);
    v["batches"].as_array_mut().unwrap().push(other);
    v["capacities"][0]["cars"] = json!(2);
    v["capacities"][1]["cars"] = json!(2);
    let mut event = v["boardings"][0].clone();
    event["car"] = json!(23);
    event["arrived_ms"] = json!(29_400_000);
    event["available_ms"] = json!(29_990_000);
    v["boardings"].as_array_mut().unwrap().push(event);
    let p = input("staggered", &v);
    let cp = path("staggered-checkpoint");
    let snapshot = cp.to_str().unwrap();
    let first = parsed(run(&p, before_second, &["--checkpoint", snapshot]));
    assert_eq!(first["active"].as_array().unwrap().len(), 1);
    assert_eq!(usage(&first, "mill-local"), 1);
    let final_report = parsed(run(&p, 40_000_000, &["--resume", snapshot]));
    assert_eq!(final_report, parsed(run(&p, 40_000_000, &[])));
    assert_eq!(usage(&final_report, "mill-local"), 2);
    assert_eq!(
        active(&final_report, "23")["built_at_ms"],
        before_second + 1
    );
    assert_eq!(final_report["eligible_at_cutoff"], 1);
    assert_eq!(final_report["missed"], 1);
    assert_eq!(final_report["replacements"], 1);
}

#[test]
fn earlier_recovery_cannot_lend_a_stale_reservation_to_a_later_observation() {
    let mut v: Value = serde_json::from_slice(FIXTURE).unwrap();
    // Car 20 takes the remaining recovery slot at 31,140,000, before
    // car 22 is released. Without the report, 22 would have booked it.
    v["boardings"].as_array_mut().unwrap().push(json!({
        "car":22,"leg":0,"arrived_ms":31500000,"available_ms":31500000,
        "same_tick":"before_close","report_lag_ms":0
    }));
    let p = input("stale-reservation", &v);
    let cp = path("stale-snapshot");
    let name = cp.to_str().unwrap();
    parsed(run(&p, 31_200_000, &["--checkpoint", name]));
    let prior = fs::read(&cp).unwrap();
    let out = run(&p, 40_000_000, &["--resume", name, "--checkpoint", name]);
    assert!(!out.status.success());
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(
        error.contains("no longer matches its release booking"),
        "{error}"
    );
    assert_eq!(fs::read(cp).unwrap(), prior);
}
