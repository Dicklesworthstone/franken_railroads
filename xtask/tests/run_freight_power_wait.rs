//! Locomotive availability must change real departure, custody and crew duty.
//! Every railway input and duty limit in these command tests is synthetic.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/power-held-journey.json");
const FINISH: i64 = 70_000_000;
static NEXT: AtomicU64 = AtomicU64::new(0);

fn path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-power-wait-{name}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn input(name: &str, scenario: &Value) -> PathBuf {
    let p = path(name);
    fs::write(&p, serde_json::to_vec(scenario).unwrap()).unwrap();
    p
}

fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}

fn congested() -> Value {
    let mut scenario = fixture();
    scenario["physical"]["onward"][0]["speed_limit_mm_s"] = json!(2_000);
    scenario["physical"]["power"]["units"][2]["available_ms"] = json!(35_000_000);
    scenario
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
        "power-constrained journey failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn rejected(output: Output, category: &str) {
    assert!(
        !output.status.success(),
        "{category}: invalid journey was accepted"
    );
    assert!(
        output.stdout.is_empty(),
        "{category}: refusal published a successful observer report"
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.to_ascii_lowercase().contains(category),
        "expected {category} refusal, got {error}"
    );
    eprintln!("{category} refusal: {error}");
}

fn dispatch<'a>(report: &'a Value, train: &str) -> Option<&'a Value> {
    report["onward"]["dispatch"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == train)
}

fn unit<'a>(report: &'a Value, locomotive: &str) -> &'a Value {
    report["onward"]["power"]["fleet"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["locomotive"] == locomotive)
        .unwrap()
}

fn destination<'a>(report: &'a Value, car: &str) -> &'a Value {
    report["onward"]["destination_arrivals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap()
}

fn crew<'a>(report: &'a Value, train: &str) -> &'a Value {
    report["onward"]["crews"]["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == train)
        .unwrap()
}

fn tick(value: &Value) -> i64 {
    value
        .as_i64()
        .unwrap_or_else(|| panic!("expected exact tick: {value}"))
}

fn duration(row: &Value, field: &str) -> i64 {
    row[field]
        .as_str()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| panic!("missing exact {field}: {row}"))
}

fn inbound_arrival(report: &Value) -> i64 {
    let row = report["physical"]["car_arrivals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == "1" && row["train"] == "1")
        .unwrap();
    tick(&row["committed_by"]["t"])
}

fn no_future_commits(report: &Value, until: i64) {
    for row in report["onward"]["executions"].as_array().unwrap() {
        assert!(tick(&row["activated_ms"]) <= until);
        for field in ["departure_event", "arrival_event"] {
            if !row[field].is_null() {
                assert!(
                    tick(&row[field]["t"]) <= until,
                    "{field} leaked past the observation horizon {until}"
                );
            }
        }
    }
    for row in report["onward"]["destination_arrivals"].as_array().unwrap() {
        assert!(tick(&row["arrived_ms"]) <= until);
    }
    for row in report["onward"]["dispatch"].as_array().unwrap() {
        let requested = tick(&row["requested_departure_ms"]);
        assert!(requested <= until, "future dispatch request was disclosed");
        let observed = if row["departure_event"].is_null() {
            until
        } else {
            let departure = tick(&row["departure_event"]["t"]);
            assert!(departure <= until, "future departure was disclosed");
            departure
        };
        let power = duration(row, "power_wait_ms");
        let traffic = duration(row, "traffic_wait_ms");
        assert!(power >= 0 && traffic >= 0);
        assert_eq!(
            power + traffic,
            observed - requested,
            "each observed millisecond must be attributed once, never borrowed from the future"
        );
    }
}

#[test]
fn actual_locomotive_release_delays_departure_and_destination_arrival() {
    let scenario = fixture();
    let full = parsed(run(&input("actual-release", &scenario), FINISH, &[]));
    let mut control = scenario.clone();
    control["physical"]["power"]["duties"][0]["turnaround_ms"] = json!(600_000);
    let free = parsed(run(&input("short-turnaround", &control), FINISH, &[]));

    assert_eq!(full["status"], "completed");
    assert_eq!(full["connections_made"], 2);
    assert_eq!(full["missed"], 1);
    assert_eq!(full["replacements"], 1);
    let ready = inbound_arrival(&full) + 3_600_000;
    let held = dispatch(&full, "3").unwrap();
    let ordinary = dispatch(&free, "3").unwrap();
    let requested = tick(&held["requested_departure_ms"]);
    assert_eq!(requested, 30_600_000);
    assert!(
        ready > requested,
        "fixture must require an actual power hold"
    );
    assert_eq!(tick(&held["departure_event"]["t"]), ready);
    assert_eq!(duration(held, "power_wait_ms"), ready - requested);
    assert_eq!(duration(held, "traffic_wait_ms"), 0);
    assert_eq!(tick(&ordinary["departure_event"]["t"]), requested);
    assert_eq!(duration(ordinary, "power_wait_ms"), 0);
    assert_eq!(
        tick(&destination(&full, "1")["arrived_ms"]) - tick(&destination(&free, "1")["arrived_ms"]),
        ready - requested,
        "resource waiting must shift the actual conserved car, not only a diagnostic"
    );
    assert_eq!(
        full["physical"]["car_arrivals"], free["physical"]["car_arrivals"],
        "onward dispatch cannot change the incoming release that made power available"
    );
    assert_eq!(unit(&full, "101")["last_train"], "3");
    assert_eq!(unit(&full, "103")["last_train"], "4");
    assert_eq!(destination(&full, "1")["promise"], "4");
    assert_eq!(destination(&full, "1")["promised_delivery_ms"], 34_800_000);
    assert_eq!(destination(&full, "1")["revision"], 0);
    no_future_commits(&full, FINISH);
    eprintln!(
        "incoming release={}, express={held}",
        inbound_arrival(&full)
    );
}

#[test]
fn waiting_discloses_only_committed_custody_and_elapsed_power_hold() {
    let scenario = fixture();
    let p = input("causal-power", &scenario);
    let full = parsed(run(&p, FINISH, &[]));
    let arrival = inbound_arrival(&full);
    let ready = arrival + 3_600_000;
    let requested = tick(&dispatch(&full, "3").unwrap()["requested_departure_ms"]);
    let before_release = parsed(run(&p, arrival - 1, &[]));
    assert_eq!(unit(&before_release, "101")["train"], "1");
    assert_eq!(unit(&before_release, "101")["last_train"], Value::Null);
    assert_eq!(unit(&before_release, "101")["available_ms"], 0);
    assert!(dispatch(&before_release, "3").is_none());
    no_future_commits(&before_release, arrival - 1);

    let mut changed_future = scenario.clone();
    changed_future["physical"]["power"]["duties"][0]["turnaround_ms"] = json!(3_600_001);
    let twin = parsed(run(
        &input("causal-power-twin", &changed_future),
        arrival - 1,
        &[],
    ));
    assert_eq!(
        before_release["onward"]["power"], twin["onward"]["power"],
        "a future release cannot change the currently observed locomotive custody"
    );

    let released = parsed(run(&p, arrival, &[]));
    assert_eq!(unit(&released, "101")["train"], Value::Null);
    assert_eq!(unit(&released, "101")["last_train"], "1");
    assert_eq!(unit(&released, "101")["available_ms"], ready);
    assert_eq!(unit(&released, "101")["status"], "unavailable");
    assert!(dispatch(&parsed(run(&p, requested - 1, &[])), "3").is_none());
    for until in [requested, ready - 1] {
        let held = parsed(run(&p, until, &[]));
        let row = dispatch(&held, "3").unwrap();
        assert_eq!(row["status"], "held_for_power");
        assert_eq!(duration(row, "power_wait_ms"), until - requested);
        assert_eq!(duration(row, "traffic_wait_ms"), 0);
        assert!(row["departure_event"].is_null());
        assert_eq!(unit(&held, "101")["train"], Value::Null);
        no_future_commits(&held, until);
    }
    let started = parsed(run(&p, ready, &[]));
    assert_eq!(dispatch(&started, "3").unwrap()["status"], "departed");
    assert_eq!(unit(&started, "101")["train"], "3");
    assert_eq!(unit(&started, "101")["last_train"], "1");
    no_future_commits(&started, ready);
}

#[test]
fn power_then_traffic_waits_are_distinct_and_end_on_actual_entry() {
    let scenario = congested();
    let p = input("power-then-traffic", &scenario);
    let full = parsed(run(&p, FINISH, &[]));
    let complete = dispatch(&full, "4").unwrap();
    let requested = tick(&complete["requested_departure_ms"]);
    let power_ready = 35_000_000;
    let departure = tick(&complete["departure_event"]["t"]);
    assert_eq!(requested, 34_200_000);
    assert!(
        departure > power_ready,
        "the slow express must block the recovery"
    );
    assert_eq!(duration(complete, "power_wait_ms"), power_ready - requested);
    assert_eq!(
        duration(complete, "traffic_wait_ms"),
        departure - power_ready
    );
    assert_eq!(unit(&full, "103")["last_train"], "4");
    for (until, status, power, traffic) in [
        (requested, "held_for_power", 0, 0),
        (
            power_ready - 1,
            "held_for_power",
            power_ready - 1 - requested,
            0,
        ),
        (power_ready, "held_for_traffic", power_ready - requested, 0),
        (
            departure - 1,
            "held_for_traffic",
            power_ready - requested,
            departure - 1 - power_ready,
        ),
        (
            departure,
            "departed",
            power_ready - requested,
            departure - power_ready,
        ),
    ] {
        let observed = parsed(run(&p, until, &[]));
        let row = dispatch(&observed, "4").unwrap();
        assert_eq!(row["status"], status, "wrong wait phase at {until}: {row}");
        assert_eq!(duration(row, "power_wait_ms"), power);
        assert_eq!(duration(row, "traffic_wait_ms"), traffic);
        assert_eq!(row["departure_event"].is_null(), until < departure);
        no_future_commits(&observed, until);
    }
    let mut control = scenario;
    control["physical"]["onward"][0]["speed_limit_mm_s"] = json!(8_000);
    let clear = parsed(run(&input("power-with-clear-track", &control), FINISH, &[]));
    let clear_recovery = dispatch(&clear, "4").unwrap();
    assert_eq!(
        duration(clear_recovery, "power_wait_ms"),
        power_ready - requested
    );
    assert_eq!(duration(clear_recovery, "traffic_wait_ms"), 0);
    assert_eq!(tick(&clear_recovery["departure_event"]["t"]), power_ready);
    assert!(
        tick(&destination(&clear, "2")["arrived_ms"])
            < tick(&destination(&full, "2")["arrived_ms"])
    );
    assert_eq!(full["connections_made"], clear["connections_made"]);
    eprintln!("power and traffic hold: {complete}");
}

#[test]
fn checkpoint_resume_crosses_both_wait_phases_without_duplicate_work() {
    let p = input("resume", &congested());
    let full = parsed(run(&p, FINISH, &[]));
    let cp_power = path("during-power.snapshot");
    let cp_traffic = path("during-traffic.snapshot");
    let cp_final = path("complete.snapshot");
    let paused = parsed(run(
        &p,
        34_600_000,
        &["--checkpoint", cp_power.to_str().unwrap()],
    ));
    assert_eq!(dispatch(&paused, "4").unwrap()["status"], "held_for_power");
    let traffic = parsed(run(
        &p,
        35_000_001,
        &[
            "--resume",
            cp_power.to_str().unwrap(),
            "--checkpoint",
            cp_traffic.to_str().unwrap(),
        ],
    ));
    assert_eq!(
        dispatch(&traffic, "4").unwrap()["status"],
        "held_for_traffic"
    );
    assert_eq!(traffic, parsed(run(&p, 35_000_001, &[])));
    let resumed = parsed(run(
        &p,
        FINISH,
        &[
            "--resume",
            cp_traffic.to_str().unwrap(),
            "--checkpoint",
            cp_final.to_str().unwrap(),
        ],
    ));
    assert_eq!(
        resumed, full,
        "split replay changed custody, waits or arrivals"
    );
    assert_eq!(
        parsed(run(&p, FINISH, &["--resume", cp_final.to_str().unwrap()])),
        full,
        "same-horizon restore must not repeat a dispatch or resource release"
    );
}

#[test]
fn wait_policy_and_turnaround_are_bound_to_the_checkpoint() {
    let mut scenario = fixture();
    // Both policies admit this control. A rejection therefore proves the
    // checkpoint binding, rather than an unrelated inability to schedule.
    scenario["physical"]["power"]["duties"][0]["turnaround_ms"] = json!(600_000);
    let p = input("bound-policy", &scenario);
    let checkpoint = path("bound-policy.snapshot");
    parsed(run(
        &p,
        30_000_000,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    for field in ["policy", "turnaround"] {
        let mut changed = scenario.clone();
        if field == "policy" {
            changed["physical"]["power"]["wait_for_power"] = json!(false);
        } else {
            changed["physical"]["power"]["duties"][0]["turnaround_ms"] = json!(600_001);
        }
        rejected(
            run(
                &input(field, &changed),
                FINISH,
                &["--resume", checkpoint.to_str().unwrap()],
            ),
            "checkpoint",
        );
    }
}

#[test]
fn exact_named_assignments_wait_without_substituting_an_earlier_unit() {
    let mut scenario = fixture();
    scenario["physical"]["power"]["assignments"] = json!([
        {"train":1,"units":[{"locomotive":101,"powered":true}]},
        {"train":2,"units":[{"locomotive":102,"powered":true}]},
        {"train":3,"units":[{"locomotive":103,"powered":true}]},
        {"train":4,"units":[{"locomotive":101,"powered":true}]}
    ]);
    let full = parsed(run(&input("named-assignment", &scenario), FINISH, &[]));
    let express = dispatch(&full, "3").unwrap();
    assert_eq!(tick(&express["departure_event"]["t"]), 32_400_000);
    assert_eq!(duration(express, "power_wait_ms"), 1_800_000);
    assert_eq!(duration(express, "traffic_wait_ms"), 0);
    assert_eq!(unit(&full, "103")["last_train"], "3");
    assert_eq!(unit(&full, "101")["last_train"], "4");
    assert_eq!(full["connections_made"], 2);
}

#[test]
fn fixed_departures_and_impossible_fleets_still_refuse() {
    for declared in [false, true] {
        let mut scenario = fixture();
        if declared {
            scenario["physical"]["power"]["wait_for_power"] = json!(false);
        } else {
            scenario["physical"]["power"]
                .as_object_mut()
                .unwrap()
                .remove("wait_for_power");
        }
        rejected(
            run(&input("fixed-departure", &scenario), FINISH, &[]),
            "power",
        );
    }
    let mut shortage = fixture();
    shortage["physical"]["power"]["units"][2]["serviceable"] = json!(false);
    rejected(
        run(&input("no-eventual-power", &shortage), FINISH, &[]),
        "power",
    );
    let original: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/powered-journey.json"
    ))
    .unwrap();
    let original = parsed(run(
        &input("unchanged-fixed-fixture", &original),
        FINISH,
        &[],
    ));
    assert_eq!(original["status"], "completed");
    assert_eq!(
        tick(&dispatch(&original, "3").unwrap()["departure_event"]["t"]),
        30_600_000
    );
    assert_eq!(
        duration(dispatch(&original, "3").unwrap(), "power_wait_ms"),
        0
    );
}

#[test]
fn locomotive_wait_consumes_crew_duty_without_moving_the_report_time() {
    let crewed: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/crewed-journey.json"
    ))
    .unwrap();
    let mut held = fixture();
    held["physical"]["crew"] = crewed["physical"]["crew"].clone();
    // Keep the express crew's tour longer than the other calls so a tighter
    // shared limit isolates this train's real power wait.
    held["physical"]["crew"]["calls"][2]["terms"]["prepare_ms"] = json!(3_600_000);
    let mut free = held.clone();
    free["physical"]["power"]["duties"][0]["turnaround_ms"] = json!(600_000);
    let ordinary = parsed(run(&input("crew-free", &free), FINISH, &[]));
    let delayed = parsed(run(&input("crew-held", &held), FINISH, &[]));
    let early_crew = crew(&ordinary, "3");
    let late_crew = crew(&delayed, "3");
    assert_eq!(early_crew["called_ms"], late_crew["called_ms"]);
    assert_eq!(early_crew["report_ms"], late_crew["report_ms"]);
    let tour = |row: &Value| tick(&row["release_ms"]) - tick(&row["report_ms"]);
    let added_duty = tour(late_crew) - tour(early_crew);
    assert!(added_duty > 0);
    assert_eq!(
        added_duty,
        duration(dispatch(&delayed, "3").unwrap(), "power_wait_ms")
    );
    let limit = tour(early_crew) + added_duty / 2;
    assert!(
        delayed["onward"]["crews"]["coverage"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["train"] != "3")
            .all(|row| tour(row) <= limit),
        "the planted limit must isolate the express's power hold"
    );
    for scenario in [&mut free, &mut held] {
        scenario["physical"]["crew"]["roster"]["regimes"][0]["max_tour_duty_ms"] = json!(limit);
    }
    assert_eq!(
        parsed(run(&input("crew-admitted-control", &free), FINISH, &[]))["status"],
        "completed"
    );
    rejected(
        run(&input("crew-exhausted-by-power", &held), FINISH, &[]),
        "crew",
    );
    eprintln!("power hold added {added_duty} ms to the same crew tour; limit={limit}");
}
