//! Delayed calls must cover real onward trains without borrowing future crews
//! or erasing duty spent waiting for track and locomotives. Inputs are synthetic.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/crew-held-journey.json");
const FINISH: i64 = 70_000_000;
const PREPARE: i64 = 900_000;
const CALL_LEAD: i64 = 3_600_000;
const REST: i64 = 7_200_000;
const RETRY: i64 = 60_000;
static NEXT: AtomicU64 = AtomicU64::new(0);

fn path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-crew-wait-{name}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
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
        "crew waiting failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
fn refused(output: Output, category: &str) {
    assert!(
        !output.status.success(),
        "{category}: invalid scenario passed"
    );
    assert!(
        output.stdout.is_empty(),
        "{category}: refusal published a result"
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.to_ascii_lowercase().contains(category),
        "expected {category}, got {error}"
    );
    eprintln!("{category}: {error}");
}
fn crew<'a>(report: &'a Value, train: &str) -> Option<&'a Value> {
    report["onward"]["crews"]["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == train)
}
fn dispatch<'a>(report: &'a Value, train: &str) -> &'a Value {
    report["onward"]["dispatch"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == train)
        .unwrap()
}
fn tick(value: &Value) -> i64 {
    value
        .as_i64()
        .unwrap_or_else(|| panic!("missing exact tick: {value}"))
}
fn elapsed(row: &Value, field: &str) -> i64 {
    row[field]
        .as_str()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| panic!("missing exact {field}: {row}"))
}
fn no_future_facts(report: &Value, until: i64) {
    for row in report["onward"]["executions"].as_array().unwrap() {
        assert!(tick(&row["activated_ms"]) <= until);
        for field in ["departure_event", "arrival_event"] {
            if !row[field].is_null() {
                assert!(tick(&row[field]["t"]) <= until, "future {field}: {row}");
            }
        }
    }
    for row in report["onward"]["destination_arrivals"].as_array().unwrap() {
        assert!(tick(&row["arrived_ms"]) <= until);
    }
    for row in report["onward"]["dispatch"].as_array().unwrap() {
        let requested = tick(&row["requested_departure_ms"]);
        let observed = if row["departure_event"].is_null() {
            until
        } else {
            tick(&row["departure_event"]["t"])
        };
        assert!(requested <= observed && observed <= until);
        let waits: Vec<_> = ["crew_wait_ms", "power_wait_ms", "traffic_wait_ms"]
            .iter()
            .map(|field| elapsed(row, field))
            .collect();
        assert!(waits.iter().all(|&wait| wait >= 0));
        assert_eq!(waits.iter().sum::<i64>(), observed - requested, "{row}");
    }
    for row in report["onward"]["crews"]["coverage"].as_array().unwrap() {
        assert!(
            tick(&row["called_ms"]) <= until,
            "unissued crew leaked: {row}"
        );
        for field in ["operate_from_ms", "operate_until_ms"] {
            if !row[field].is_null() {
                assert!(tick(&row[field]) <= until, "future crew movement: {row}");
            }
        }
        let waits: i64 = ["crew_wait_ms", "power_wait_ms", "traffic_wait_ms"]
            .iter()
            .map(|field| elapsed(row, field))
            .sum();
        assert_eq!(waits, elapsed(row, "departure_wait_ms"), "{row}");
    }
}

#[test]
fn crew_wait_journey_and_checkpoint_resume_preserve_exact_assignments() {
    let p = input("journey", &fixture());
    let full = parsed(run(&p, FINISH, &[]));
    assert_eq!(full["status"], "completed");
    assert_eq!(full["connections_made"], 2);
    assert_eq!(full["missed"], 1);
    for (train, engineer, conductor) in [
        ("1", "101", "102"),
        ("2", "201", "202"),
        ("3", "301", "302"),
        ("4", "101", "102"),
    ] {
        let row = crew(&full, train).unwrap();
        assert_eq!(row["engineer"], engineer);
        assert_eq!(row["conductor"], conductor);
        assert_eq!(row["status"], "movement_complete");
        assert_eq!(
            tick(&row["release_ms"]) - tick(&row["operate_until_ms"]),
            900_000
        );
    }
    let express = crew(&full, "3").unwrap();
    assert_eq!(tick(&express["called_ms"]), 31_500_000);
    assert_eq!(tick(&express["report_ms"]) + PREPARE, 36_000_000);
    assert_eq!(elapsed(dispatch(&full, "3"), "crew_wait_ms"), 5_400_000);
    let recovery = crew(&full, "4").unwrap();
    let ready = tick(&crew(&full, "1").unwrap()["release_ms"]) + REST + CALL_LEAD + PREPARE;
    let requested = tick(&dispatch(&full, "4")["requested_departure_ms"]);
    let expected_basis = requested + (ready - requested + RETRY - 1) / RETRY * RETRY;
    assert_eq!(tick(&recovery["report_ms"]) + PREPARE, expected_basis);
    assert!(tick(&recovery["called_ms"]) >= ready - CALL_LEAD - PREPARE);
    assert_eq!(
        elapsed(dispatch(&full, "4"), "crew_wait_ms"),
        expected_basis - requested
    );
    no_future_facts(&full, FINISH);

    let cp = path("unissued.snapshot");
    let paused = parsed(run(&p, 31_499_999, &["--checkpoint", cp.to_str().unwrap()]));
    assert_eq!(dispatch(&paused, "3")["status"], "held_for_crew");
    assert!(
        crew(&paused, "3").is_none(),
        "future selected pair must remain private"
    );
    assert!(crew(&paused, "4").is_none());
    assert!(dispatch(&paused, "3")["departure_event"].is_null());
    no_future_facts(&paused, 31_499_999);
    let next = path("express-departed.snapshot");
    let advanced = parsed(run(
        &p,
        36_000_000,
        &[
            "--resume",
            cp.to_str().unwrap(),
            "--checkpoint",
            next.to_str().unwrap(),
        ],
    ));
    assert_eq!(advanced, parsed(run(&p, 36_000_000, &[])));
    no_future_facts(&advanced, 36_000_000);
    let last = path("completed.snapshot");
    let resumed = parsed(run(
        &p,
        FINISH,
        &[
            "--resume",
            next.to_str().unwrap(),
            "--checkpoint",
            last.to_str().unwrap(),
        ],
    ));
    assert_eq!(
        resumed, full,
        "split replay changed calls, waits or carriage"
    );
    assert_eq!(
        parsed(run(&p, FINISH, &["--resume", last.to_str().unwrap()])),
        full
    );
    eprintln!(
        "express calls at mark-off end; recovery reuses rested inbound pair at {expected_basis}"
    );
}

/// Both cars make the express, isolating its retry deadline from a second job.
fn one_onward() -> Value {
    let mut scenario = fixture();
    scenario["physical"]["yards"][1]["servers"] = json!(2);
    scenario["physical"]["onward"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["train"] == 3);
    scenario["physical"]["crew"]["calls"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["train"] != 4);
    scenario
}

#[test]
fn exact_wait_deadline_between_retry_ticks_is_tried_and_one_ms_short_refuses() {
    let mut scenario = one_onward();
    for employee in scenario["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap()
    {
        if employee["employee"] == 301 || employee["employee"] == 302 {
            employee["mark_off"][0]["end"] = json!(31_500_001);
        }
    }
    scenario["physical"]["crew"]["wait_for_crew"]["max_wait_ms"] = json!(5_400_001);
    let full = parsed(run(&input("exact-deadline", &scenario), FINISH, &[]));
    assert_eq!(tick(&crew(&full, "3").unwrap()["called_ms"]), 31_500_001);
    assert_eq!(elapsed(dispatch(&full, "3"), "crew_wait_ms"), 5_400_001);
    scenario["physical"]["crew"]["wait_for_crew"]["max_wait_ms"] = json!(5_400_000);
    refused(
        run(&input("deadline-one-short", &scenario), FINISH, &[]),
        "exhausted",
    );
}

#[test]
fn impossible_or_unbounded_call_searches_fail_without_publishing_a_run() {
    for (name, policy) in [
        ("zero-retry", json!({"retry_ms":0,"max_wait_ms":100})),
        (
            "too-many-candidates",
            json!({"retry_ms":1,"max_wait_ms":1024}),
        ),
        ("zero-wait", json!({"retry_ms":60_000,"max_wait_ms":0})),
    ] {
        let mut scenario = fixture();
        scenario["physical"]["crew"]["wait_for_crew"] = policy;
        refused(run(&input(name, &scenario), FINISH, &[]), "crew");
    }
    let mut scenario = fixture();
    for employee in scenario["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap()
    {
        if employee["employee"] == 301 || employee["employee"] == 302 {
            employee["mark_off"][0]["end"] = json!(86_400_000);
        }
    }
    scenario["physical"]["crew"]["wait_for_crew"]["max_wait_ms"] = json!(5_400_000);
    refused(
        run(&input("no-rested-pair", &scenario), FINISH, &[]),
        "exhausted",
    );
    scenario["physical"]["crew"]
        .as_object_mut()
        .unwrap()
        .remove("wait_for_crew");
    refused(
        run(&input("unchanged-fixed-mode", &scenario), FINISH, &[]),
        "crew",
    );
}

#[test]
fn crew_power_and_traffic_waits_keep_the_selected_call_and_count_duty() {
    let base = fixture();
    let control = parsed(run(&input("without-power", &base), FINISH, &[]));
    let mut scenario = base;
    let powered: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/power-held-journey.json"
    ))
    .unwrap();
    scenario["physical"]["power"] = powered["physical"]["power"].clone();
    scenario["physical"]["power"]["units"][2]["available_ms"] = json!(37_000_000);
    scenario["physical"]["power"]["assignments"] = json!([
        {"train":1,"units":[{"locomotive":101,"powered":true}]},
        {"train":2,"units":[{"locomotive":102,"powered":true}]},
        {"train":3,"units":[{"locomotive":103,"powered":true}]},
        {"train":4,"units":[{"locomotive":101,"powered":true}]}
    ]);
    let p = input("joint-resources", &scenario);
    let full = parsed(run(&p, FINISH, &[]));
    let earlier = crew(&control, "3").unwrap();
    let later = crew(&full, "3").unwrap();
    assert_eq!(later["engineer"], "301");
    assert_eq!(later["called_ms"], earlier["called_ms"]);
    assert_eq!(later["report_ms"], earlier["report_ms"]);
    assert_eq!(elapsed(dispatch(&full, "3"), "crew_wait_ms"), 5_400_000);
    assert_eq!(elapsed(dispatch(&full, "3"), "power_wait_ms"), 1_000_000);
    assert_eq!(tick(&later["operate_from_ms"]), 37_000_000);
    assert_eq!(
        tick(&later["release_ms"]) - tick(&earlier["release_ms"]),
        1_000_000
    );
    assert_eq!(full["connections_made"], control["connections_made"]);
    no_future_facts(&full, FINISH);
    let held = parsed(run(&p, 36_500_000, &[]));
    assert_eq!(dispatch(&held, "3")["status"], "held_for_power");
    assert_eq!(elapsed(dispatch(&held, "3"), "power_wait_ms"), 500_000);
    assert!(crew(&held, "3").unwrap()["operate_from_ms"].is_null());
    no_future_facts(&held, 36_500_000);
    eprintln!("crew call remains fixed while one million milliseconds of power wait consume duty");
}

#[test]
fn retry_policy_is_part_of_checkpoint_identity() {
    let mut scenario = fixture();
    let p = input("checkpoint-policy", &scenario);
    let checkpoint = path("policy.snapshot");
    parsed(run(
        &p,
        31_499_999,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    scenario["physical"]["crew"]["wait_for_crew"]["max_wait_ms"] = json!(14_400_001);
    let changed = input("changed-policy", &scenario);
    // The altered policy can complete independently; only resume must refuse.
    parsed(run(&changed, FINISH, &[]));
    refused(
        run(
            &changed,
            FINISH,
            &["--resume", checkpoint.to_str().unwrap()],
        ),
        "checkpoint",
    );
}

#[test]
fn actual_crew_loss_waits_for_entry_and_never_selects_a_truth_only_spare() {
    let mut scenario = one_onward();
    let control = parsed(run(
        &input("truth-boundary-control", &scenario),
        FINISH,
        &[],
    ));
    let chosen = crew(&control, "3").unwrap();
    assert_eq!(chosen["engineer"], "301");
    assert_eq!(chosen["conductor"], "302");
    let entry = tick(&chosen["operate_from_ms"]);

    let mut actual = scenario["physical"]["crew"]["roster"].clone();
    let employees = actual["employees"].as_array_mut().unwrap();
    // Complete eligible spares exist only in truth. A re-selection using that
    // roster would carry the train instead of reporting the issued crew's loss.
    for (original, replacement) in [(301, 401), (302, 402)] {
        let mut spare = employees
            .iter()
            .find(|row| row["employee"] == original)
            .unwrap()
            .clone();
        spare["employee"] = json!(replacement);
        spare["board_rank"] = json!(replacement);
        spare["mark_off"] = json!([]);
        employees.push(spare);
    }
    let engineer = employees
        .iter_mut()
        .find(|row| row["employee"] == 301)
        .unwrap();
    engineer["mark_off"] = json!([{"start": entry, "end": entry + 1}]);
    scenario["physical"]["crew"]["actual_roster"] = actual;
    let p = input("future-actual-loss", &scenario);
    let checkpoint = path("before-actual-loss.snapshot");
    let resume = ["--resume", checkpoint.to_str().unwrap()];
    let before = parsed(run(
        &p,
        entry - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    let waiting = crew(&before, "3").unwrap();
    for field in ["engineer", "conductor", "called_ms", "report_ms"] {
        assert_eq!(
            waiting[field], chosen[field],
            "future truth must not change the issued {field}"
        );
    }
    assert_eq!(waiting["status"], "awaiting_departure");
    assert!(waiting["departure_event"].is_null());
    assert!(waiting["operate_from_ms"].is_null());
    no_future_facts(&before, entry - 1);
    assert_eq!(
        parsed(run(&p, entry - 1, &resume)),
        before,
        "a checkpoint before entry must preserve the successful observed prefix"
    );

    let registry = frr_core::key::EntityKindRegistry::built_in().unwrap();
    let employee = frr_core::key::EntityKey::new_checked(registry.kind(8).unwrap(), 301).unwrap();
    for extra in [&[][..], &resume[..]] {
        let output = run(&p, entry, extra);
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains(&format!("Engineer {employee:?}")) && error.contains("Unavailable"),
            "entry must refuse the issued engineer, not retry or select a truth-only spare: {error}"
        );
        refused(output, "crew entry");
    }
    eprintln!(
        "future mark-off stays private until entry {entry}; both fresh and resumed entry refuse engineer 301"
    );
}
