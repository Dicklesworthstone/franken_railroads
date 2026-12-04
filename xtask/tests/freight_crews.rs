//! Real crew coverage on incoming and onward freight movements, including traffic holds.
//! All employees, limits and railway inputs in these command tests are synthetic.
mod common;

use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FINISH: i64 = 70_000_000;
const DAY: i64 = 86_400_000;
static NEXT: AtomicU64 = AtomicU64::new(0);

fn path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-crews-{name}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn input(name: &str, scenario: &Value) -> PathBuf {
    let p = path(name);
    fs::write(&p, serde_json::to_vec(scenario).unwrap()).unwrap();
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
        "crewed freight execution failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn refused(output: Output, reason: &str) {
    assert!(
        !output.status.success(),
        "{reason}: invalid crew coverage was accepted"
    );
    assert!(
        output.stdout.is_empty(),
        "{reason}: refusal must not emit a successful observer report"
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.to_ascii_lowercase().contains("crew"),
        "{reason}: expected a crew refusal, got {error}"
    );
    eprintln!("{reason}: {error}");
}

fn employee(id: u64, terminal: u32, role: &str) -> Value {
    json!({
        "employee": id,
        "terminal": terminal,
        "board_rank": id,
        "certificates": [{
            "role": role,
            "jurisdiction": 1,
            "valid": {"start": -DAY, "end": DAY}
        }],
        "territories": [{
            "territory": 7,
            "valid": {"start": -DAY, "end": DAY}
        }],
        "rest_windows": [{"start": -DAY, "end": DAY}],
        "history": {
            "basis": "declared_rested",
            "from_ms": -DAY,
            "through_ms": -DAY,
            "records": []
        }
    })
}

fn fixture(congested: bool) -> Value {
    let mut scenario: Value =
        serde_json::from_str(&common::read("fixtures/shortline/physical-journey.json")).unwrap();
    let base: Value =
        serde_json::from_str(&common::read("fixtures/shortline/replay-crews.json")).unwrap();
    let mut roster = base["roster"].clone();
    // Give every train enough staff to isolate the physical duty integration.
    // The incoming westbound call, express and recovery share terminal 2.
    roster["employees"] = json!([
        employee(101, 1, "engineer"),
        employee(102, 1, "conductor"),
        employee(201, 2, "engineer"),
        employee(202, 2, "conductor"),
        employee(301, 2, "engineer"),
        employee(302, 2, "conductor"),
        employee(401, 2, "engineer"),
        employee(402, 2, "conductor")
    ]);
    roster["regimes"][0]["max_tour_duty_ms"] = json!(72_000_000);
    scenario["physical"]["crew"] = json!({
        "version": 1,
        "territory": 7,
        "jurisdiction": 1,
        "roster": roster,
        "calls": (1..=4).map(|train| json!({
            "train": train,
            "terms": base["eastbound"].clone()
        })).collect::<Vec<_>>()
    });
    if congested {
        // The original schedule stays fixed; the express creates the hold.
        scenario["physical"]["onward"][0]["speed_limit_mm_s"] = json!(2000);
    }
    scenario
}

fn rows(report: &Value) -> &[Value] {
    report["onward"]["crews"]["coverage"]
        .as_array()
        .unwrap_or_else(|| panic!("missing onward crew coverage: {report}"))
}

fn crew(report: &Value, train: &str) -> Value {
    rows(report)
        .iter()
        .find(|row| row["train"] == train)
        .unwrap_or_else(|| panic!("missing crew for train {train}: {report}"))
        .clone()
}

fn clock(row: &Value, field: &str) -> i64 {
    row[field]
        .as_i64()
        .unwrap_or_else(|| panic!("missing integer {field}: {row}"))
}

fn elapsed(row: &Value) -> i64 {
    row["traffic_wait_ms"]
        .as_str()
        .and_then(|v| v.parse().ok())
        .or_else(|| row["traffic_wait_ms"].as_i64())
        .unwrap_or_else(|| panic!("missing exact traffic wait: {row}"))
}

fn duty(row: &Value) -> i64 {
    clock(row, "release_ms") - clock(row, "report_ms")
}

fn change_employee(scenario: &mut Value, id: u64, field: &str, value: Value) {
    let person = scenario["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|person| person["employee"] == id)
        .unwrap();
    person[field] = value;
}

#[test]
fn every_actual_train_has_named_crew_through_tail_clearance_and_securement() {
    let scenario = fixture(false);
    let report = parsed(run(&input("all-trains", &scenario), FINISH, &[]));
    assert_eq!(report["status"], "completed");
    assert_eq!(report["connections_made"], 2);
    assert_eq!(rows(&report).len(), 4);
    let mut assigned = BTreeSet::new();
    for (train, engineer, conductor) in [
        ("1", "101", "102"),
        ("2", "201", "202"),
        ("3", "301", "302"),
        ("4", "401", "402"),
    ] {
        let row = crew(&report, train);
        assert_eq!(row["engineer"], engineer);
        assert_eq!(row["conductor"], conductor);
        assert!(assigned.insert(row["engineer"].as_str().unwrap().to_owned()));
        assert!(assigned.insert(row["conductor"].as_str().unwrap().to_owned()));
        assert_eq!(row["status"], "movement_complete");
        assert!(clock(&row, "called_ms") < clock(&row, "report_ms"));
        assert!(clock(&row, "report_ms") < clock(&row, "operate_from_ms"));
        assert!(clock(&row, "operate_from_ms") < clock(&row, "operate_until_ms"));
        assert_eq!(
            clock(&row, "release_ms") - clock(&row, "operate_until_ms"),
            900_000,
            "train {train}: securement and handover must both count"
        );
        assert_eq!(
            clock(&row, "operate_from_ms"),
            row["departure_event"]["t"].as_i64().unwrap()
        );
        assert_eq!(
            clock(&row, "operate_until_ms"),
            row["clearance_event"]["t"].as_i64().unwrap()
        );
        assert!(!row["assignment"].is_null());
        eprintln!("train {train}: {row}");
    }

    // The selected carrying cars independently witness the guarded onward trains.
    for (car, revision, train) in [("1", 0, "3"), ("2", 1, "4")] {
        let execution = report["onward"]["executions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["car"] == car && row["revision"] == revision)
            .unwrap();
        let row = crew(&report, train);
        assert_eq!(execution["departure_event"], row["departure_event"]);
        assert_eq!(execution["arrival_event"], row["clearance_event"]);
    }
}

#[test]
fn traffic_wait_consumes_the_fixed_report_to_release_duty_budget() {
    let mut free = fixture(false);
    // A long authored preparation for recovery makes its duty the binding
    // obligation even when the slow express has a longer running time.
    free["physical"]["crew"]["calls"][3]["terms"]["prepare_ms"] = json!(18_000_000);
    let mut held = free.clone();
    held["physical"]["onward"][0]["speed_limit_mm_s"] = json!(2000);

    let free_report = parsed(run(&input("budget-free", &free), FINISH, &[]));
    let held_report = parsed(run(&input("budget-held", &held), FINISH, &[]));
    let free_crew = crew(&free_report, "4");
    let held_crew = crew(&held_report, "4");
    assert_eq!(free_crew["called_ms"], held_crew["called_ms"]);
    assert_eq!(free_crew["report_ms"], held_crew["report_ms"]);
    assert_eq!(
        elapsed(&free_crew),
        0,
        "the control must run without a traffic hold"
    );
    assert!(
        elapsed(&held_crew) > 0,
        "fixture must produce a real traffic hold"
    );
    assert_eq!(duty(&held_crew) - duty(&free_crew), elapsed(&held_crew));
    let limit = duty(&free_crew) + (duty(&held_crew) - duty(&free_crew)) / 2;
    assert!(duty(&free_crew) <= limit && limit < duty(&held_crew));
    assert!(
        rows(&held_report)
            .iter()
            .filter(|row| row["train"] != "4")
            .all(|row| duty(row) <= limit),
        "only the recovery crew may be exhausted by this planted limit"
    );
    for scenario in [&mut free, &mut held] {
        scenario["physical"]["crew"]["roster"]["regimes"][0]["max_tour_duty_ms"] = json!(limit);
    }
    assert_eq!(
        parsed(run(&input("budget-free-admitted", &free), FINISH, &[]))["status"],
        "completed"
    );
    refused(
        run(&input("budget-traffic-exhausted", &held), FINISH, &[]),
        "mandatory waiting cannot be erased by moving the report time",
    );
}

#[test]
fn first_out_uses_rested_alternates_when_earlier_employees_are_unavailable() {
    let mut scenario = fixture(false);
    for id in [301, 302] {
        change_employee(
            &mut scenario,
            id,
            "mark_off",
            json!([{"start": 0, "end": DAY}]),
        );
    }
    scenario["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap()
        .extend([employee(501, 2, "engineer"), employee(502, 2, "conductor")]);
    let report = parsed(run(&input("rested-alternates", &scenario), FINISH, &[]));
    let express = crew(&report, "3");
    let recovery = crew(&report, "4");
    assert_eq!(express["engineer"], "401");
    assert_eq!(express["conductor"], "402");
    assert_eq!(recovery["engineer"], "501");
    assert_eq!(recovery["conductor"], "502");
    assert_eq!(report["connections_made"], 2);
    for row in rows(&report) {
        assert_ne!(row["engineer"], "301");
        assert_ne!(row["conductor"], "302");
    }
    eprintln!("rested alternatives carry both cars: {express}; {recovery}");
}

#[test]
fn overlapping_jobs_cannot_reuse_the_express_crew_for_recovery() {
    let mut scenario = fixture(true);
    let control = parsed(run(&input("overlap-control", &scenario), FINISH, &[]));
    let express = crew(&control, "3");
    let recovery = crew(&control, "4");
    assert!(
        clock(&express, "report_ms") < clock(&recovery, "report_ms")
            && clock(&recovery, "report_ms") < clock(&express, "release_ms"),
        "fixture must overlap the two crews' actual duty intervals"
    );
    scenario["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap()
        .retain(|person| person["employee"] != 401 && person["employee"] != 402);
    refused(
        run(&input("overlap-no-relief", &scenario), FINISH, &[]),
        "the express pair is already reserved when recovery reports",
    );
}

#[test]
fn actual_roster_rechecks_the_same_named_pair_only_when_entry_is_attempted() {
    let mut scenario = fixture(true);
    // An eligible spare pair makes unauthorized silent replacement observable.
    scenario["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap()
        .extend([employee(501, 2, "engineer"), employee(502, 2, "conductor")]);
    let control = parsed(run(&input("truth-control", &scenario), FINISH, &[]));
    let recovery = crew(&control, "4");
    assert_eq!(recovery["engineer"], "401");
    let entry = clock(&recovery, "operate_from_ms");
    let mut actual = scenario["physical"]["crew"]["roster"].clone();
    let engineer = actual["employees"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|person| person["employee"] == 401)
        .unwrap();
    engineer["mark_off"] = json!([{"start": 0, "end": DAY}]);
    scenario["physical"]["crew"]["actual_roster"] = actual;
    let p = input("truth-markoff", &scenario);

    let before = parsed(run(&p, entry - 1, &[]));
    let waiting = crew(&before, "4");
    assert_eq!(waiting["engineer"], "401");
    assert_eq!(waiting["status"], "awaiting_departure");
    assert!(waiting["operate_from_ms"].is_null());
    assert!(waiting["departure_event"].is_null());
    refused(
        run(&p, entry, &[]),
        "actual mark-off refuses the assigned engineer at the first physical entry",
    );
}

#[test]
fn observer_hides_future_calls_and_realized_timing_during_the_traffic_hold() {
    let scenario = fixture(true);
    let p = input("causal-crew-observer", &scenario);
    let full = parsed(run(&p, FINISH, &[]));
    let first_call = rows(&full)
        .iter()
        .map(|row| clock(row, "called_ms"))
        .min()
        .unwrap();
    let before_any_call = parsed(run(&p, first_call - 1, &[]));
    assert!(rows(&before_any_call).is_empty());

    let recovery = crew(&full, "4");
    let called = clock(&recovery, "called_ms");
    let before_call = parsed(run(&p, called - 1, &[]));
    assert!(rows(&before_call).iter().all(|row| row["train"] != "4"));
    let at_call = parsed(run(&p, called, &[]));
    let called_row = crew(&at_call, "4");
    assert_eq!(called_row["status"], "called");
    assert_eq!(called_row["engineer"], recovery["engineer"]);
    assert_eq!(called_row["conductor"], recovery["conductor"]);

    let requested = scenario["timetable"]["services"][2]["depart_ms"]
        .as_i64()
        .unwrap();
    let entry = clock(&recovery, "operate_from_ms");
    assert!(entry > requested);
    let until = requested + (entry - requested) / 2;
    let held = parsed(run(&p, until, &[]));
    let row = crew(&held, "4");
    assert_eq!(row["status"], "awaiting_departure");
    assert_eq!(elapsed(&row), until - requested);
    for field in [
        "operate_from_ms",
        "operate_until_ms",
        "release_ms",
        "departure_event",
        "clearance_event",
    ] {
        assert!(
            row[field].is_null(),
            "{field} disclosed a future movement: {row}"
        );
    }
    assert!(
        row["deadlines"].is_null() || row["deadlines"].as_array().is_some_and(Vec::is_empty),
        "private future congestion must not disclose its derived deadlines"
    );
    for visible in rows(&held) {
        assert!(clock(visible, "called_ms") <= until);
        for field in ["departure_event", "clearance_event"] {
            if !visible[field].is_null() {
                assert!(visible[field]["t"].as_i64().unwrap() <= until);
            }
        }
    }

    let entered = parsed(run(&p, entry, &[]));
    let row = crew(&entered, "4");
    assert_eq!(row["status"], "operating");
    assert_eq!(clock(&row, "operate_from_ms"), entry);
    assert!(row["operate_until_ms"].is_null());
    assert!(row["clearance_event"].is_null());
    assert!(row["release_ms"].is_null());
    assert_eq!(elapsed(&row), entry - requested);
}

#[test]
fn crewed_checkpoints_resume_before_call_during_wait_and_after_entry() {
    let scenario = fixture(true);
    let p = input("crew-checkpoints", &scenario);
    let full = parsed(run(&p, FINISH, &[]));
    let recovery = crew(&full, "4");
    let horizons = [
        clock(&recovery, "called_ms") - 1,
        clock(&recovery, "report_ms"),
        clock(&recovery, "operate_from_ms") - 1,
        clock(&recovery, "operate_from_ms"),
        clock(&recovery, "operate_until_ms"),
    ];
    for until in horizons {
        let checkpoint = path("checkpoint");
        let paused = parsed(run(
            &p,
            until,
            &["--checkpoint", checkpoint.to_str().unwrap()],
        ));
        let resumed = parsed(run(&p, FINISH, &["--resume", checkpoint.to_str().unwrap()]));
        assert_eq!(
            resumed, full,
            "crew continuation changed after horizon {until}"
        );
        for row in rows(&paused) {
            assert!(clock(row, "called_ms") <= until);
        }
        eprintln!("crew checkpoint {until} resumed with identical report");
    }

    let checkpoint = path("changed-card-checkpoint");
    parsed(run(
        &p,
        clock(&recovery, "operate_from_ms") - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    let mut changed = scenario;
    // There remains only one engineer at terminal 1: this changes the source
    // identity without changing which employee the first call would select.
    change_employee(&mut changed, 101, "board_rank", json!(999));
    let result = run(
        &input("changed-crew-card", &changed),
        FINISH,
        &["--resume", checkpoint.to_str().unwrap()],
    );
    assert!(
        !result.status.success(),
        "restore accepted a changed crew source"
    );
    assert!(result.stdout.is_empty());
}

#[test]
fn incoming_only_execution_enforces_and_reports_its_two_crew_calls() {
    let mut scenario = fixture(false);
    scenario["physical"]
        .as_object_mut()
        .unwrap()
        .remove("onward");
    scenario["physical"]["crew"]["calls"]
        .as_array_mut()
        .unwrap()
        .retain(|call| call["train"].as_u64().unwrap() <= 2);
    let report = parsed(run(&input("incoming-only", &scenario), FINISH, &[]));
    let coverage = report["physical"]["crews"]["coverage"].as_array().unwrap();
    assert_eq!(coverage.len(), 2);
    assert!(
        coverage
            .iter()
            .any(|row| row["train"] == "1" && row["engineer"] == "101")
    );
    assert!(
        coverage
            .iter()
            .any(|row| row["train"] == "2" && row["engineer"] == "201")
    );
    assert!(
        coverage
            .iter()
            .all(|row| row["status"] == "movement_complete")
    );
}

#[test]
fn crew_card_requires_exactly_one_call_for_every_executed_train() {
    let base = fixture(false);
    for defect in ["missing", "duplicate", "unknown"] {
        let mut scenario = base.clone();
        let calls = scenario["physical"]["crew"]["calls"]
            .as_array_mut()
            .unwrap();
        match defect {
            "missing" => {
                calls.pop();
            }
            "duplicate" => calls.push(calls[3].clone()),
            "unknown" => calls[3]["train"] = json!(99),
            _ => unreachable!(),
        }
        refused(
            run(&input(defect, &scenario), FINISH, &[]),
            &format!("{defect} physical crew call"),
        );
    }
}
