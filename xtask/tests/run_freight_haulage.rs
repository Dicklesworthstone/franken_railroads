//! Host haulage must use the host's real resources while conserving tenant freight custody.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/haulage-journey.json");
const FINISH: i64 = 70_000_000;
const DAY: i64 = 86_400_000;
const CLOSE: i64 = 40_000_000;

fn path(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-haulage-{label}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}

fn input(label: &str, scenario: &Value) -> PathBuf {
    let file = path(label);
    fs::write(&file, serde_json::to_vec(scenario).unwrap()).unwrap();
    file
}

fn command(input: &Path, until: i64, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(input)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}

fn run(input: &Path, until: i64, extra: &[&str]) -> Value {
    let output = command(input, until, extra);
    assert!(
        output.status.success(),
        "haulage failed at {until}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn refused(output: Output, category: &str) -> String {
    assert!(
        !output.status.success(),
        "{category}: invalid operation was accepted"
    );
    assert!(
        output.stdout.is_empty(),
        "{category}: refusal published a successful report"
    );
    let error = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        error.to_ascii_lowercase().contains(category),
        "expected {category} refusal, got {error}"
    );
    error
}

fn operation(scenario: &mut Value, mode: &str) {
    for service in scenario["physical"]["onward"].as_array_mut().unwrap() {
        service["operation"] = json!(mode);
    }
}

fn employee_mut(scenario: &mut Value, id: u64) -> &mut Value {
    scenario["physical"]["crew"]["roster"]["employees"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|person| person["employee"] == id)
        .unwrap()
}

fn locomotive_mut(scenario: &mut Value, id: u64) -> &mut Value {
    scenario["physical"]["power"]["units"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|unit| unit["id"] == id)
        .unwrap()
}

fn row_for_train<'a>(rows: &'a Value, train: &str) -> &'a Value {
    let found = rows
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["train"] == train)
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "one row for train {train}: {rows}");
    found[0]
}

fn crew<'a>(report: &'a Value, train: &str) -> &'a Value {
    row_for_train(&report["onward"]["crews"]["coverage"], train)
}

fn dispatch<'a>(report: &'a Value, train: &str) -> &'a Value {
    row_for_train(&report["onward"]["dispatch"], train)
}

fn right<'a>(report: &'a Value, train: &str) -> &'a Value {
    row_for_train(&report["onward"]["operating"], train)
}

fn unit<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["onward"]["power"]["fleet"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["locomotive"] == id)
        .unwrap()
}

fn execution(report: &Value, revision: u64) -> &Value {
    let found = report["onward"]["executions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["car"] == "1" && row["revision"] == revision)
        .collect::<Vec<_>>();
    assert_eq!(
        found.len(),
        1,
        "one car-1 execution for revision {revision}: {report}"
    );
    found[0]
}

fn location(report: &Value) -> &Value {
    &report["onward"]["car_locations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == "1")
        .unwrap()["location"]
}

fn custody(report: &Value) -> &Value {
    let rows = report["onward"]["interchange"]["custody_transfers"]
        .as_array()
        .unwrap();
    assert_eq!(
        rows.len(),
        1,
        "the commercial handoff must transfer custody once"
    );
    assert_eq!(rows[0]["car"], "1");
    assert_eq!(rows[0]["from_carrier"], 1);
    assert_eq!(rows[0]["to_carrier"], 2);
    &rows[0]
}

fn tick(value: &Value) -> i64 {
    value
        .as_i64()
        .unwrap_or_else(|| panic!("expected an exact tick: {value}"))
}

fn duration(row: &Value, field: &str) -> i64 {
    row[field].as_str().unwrap().parse().unwrap()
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
    for row in report["onward"]["operating"].as_array().unwrap() {
        assert!(tick(&row["departure_event"]["t"]) <= until);
    }
    for scope in ["physical", "onward"] {
        for row in report[scope]["interchange"]["events"].as_array().unwrap() {
            assert!(tick(&row["committed_by"]["t"]) <= until);
        }
    }
    for row in report["onward"]["crews"]["coverage"].as_array().unwrap() {
        assert!(tick(&row["called_ms"]) <= until);
        for field in ["departure_event", "clearance_event"] {
            if !row[field].is_null() {
                assert!(
                    tick(&row[field]["t"]) <= until,
                    "future crew {field}: {row}"
                );
            }
        }
    }
    for row in report["onward"]["dispatch"].as_array().unwrap() {
        let requested = tick(&row["requested_departure_ms"]);
        let observed = if row["departure_event"].is_null() {
            until
        } else {
            tick(&row["departure_event"]["t"])
        };
        assert!(requested <= observed && observed <= until);
        let waits =
            ["crew_wait_ms", "power_wait_ms", "traffic_wait_ms"].map(|field| duration(row, field));
        assert!(waits.iter().all(|wait| *wait >= 0));
        assert_eq!(
            waits.iter().sum::<i64>(),
            observed - requested,
            "wait accounting must cover each observed millisecond once: {row}"
        );
    }
    for row in report["delivered_reports"].as_array().unwrap() {
        assert!(tick(&row["delivered_ms"]) <= until);
    }
}

fn roundtrip(input: &Path, until: i64, full: &Value) -> Value {
    let checkpoint = path("checkpoint");
    let prefix = run(
        input,
        until,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    no_future_facts(&prefix, until);
    assert_eq!(
        run(input, until, &["--resume", checkpoint.to_str().unwrap()]),
        prefix
    );
    assert_eq!(
        run(input, FINISH, &["--resume", checkpoint.to_str().unwrap()]),
        *full,
        "haulage continuation changed named resources, custody or carriage after {until}"
    );
    prefix
}

fn assert_resources(report: &Value, mode: &str, operator: u64) {
    let assignments = if operator == 1 {
        [("3", "301", "302", "103"), ("4", "401", "402", "104")]
    } else {
        [("3", "501", "502", "203"), ("4", "601", "602", "204")]
    };
    for (train, engineer, conductor, locomotive) in assignments {
        let selected = crew(report, train);
        assert_eq!(selected["engineer"], engineer);
        assert_eq!(selected["conductor"], conductor);
        assert_eq!(selected["operating_carrier"], operator);
        assert_eq!(selected["status"], "movement_complete");
        assert_eq!(right(report, train)["operating_carrier"], operator);
        assert_eq!(right(report, train)["commercial_carrier"], 2);
        assert_eq!(right(report, train)["right_kind"], mode);
        assert!(!right(report, train)["permission_digest"].is_null());
        assert_eq!(
            right(report, train)["departure_event"],
            selected["departure_event"]
        );
        assert_eq!(unit(report, locomotive)["carrier"], operator);
        assert_eq!(unit(report, locomotive)["last_train"], train);
        assert!(unit(report, locomotive)["train"].is_null());
        assert_eq!(
            tick(&selected["release_ms"]) - tick(&selected["operate_until_ms"]),
            900_000
        );
    }
    for locomotive in if operator == 1 {
        ["203", "204"]
    } else {
        ["103", "104"]
    } {
        assert!(unit(report, locomotive)["train"].is_null());
        assert!(
            unit(report, locomotive)["last_train"].is_null(),
            "the other operator's idle locomotive was consumed"
        );
    }
    assert_eq!(crew(report, "1")["operating_carrier"], 1);
    assert_eq!(crew(report, "2")["operating_carrier"], 1);
    assert_eq!(unit(report, "101")["last_train"], "1");
    assert_eq!(unit(report, "102")["last_train"], "2");
}

#[test]
fn haulage_and_trackage_use_their_own_named_resources_with_the_same_tenant_carriage() {
    let mut reports = Vec::new();
    for (mode, operator, locomotive) in [("haulage", 1, "103"), ("trackage", 2, "203")] {
        let mut scenario = fixture();
        operation(&mut scenario, mode);
        assert!(scenario["physical"]["crew"]["wait_for_crew"].is_null());
        assert!(scenario["physical"]["power"]["wait_for_power"].is_null());
        let input = input(mode, &scenario);
        let full = run(&input, FINISH, &[]);
        assert_eq!(full["status"], "completed");
        assert_eq!(full["connections_made"], 1);
        assert_eq!(full["boarded"], 1);
        assert_eq!(full["missed"], 0);
        assert_eq!(full["replacements"], 0);
        assert_resources(&full, mode, operator);
        assert_eq!(custody(&full)["committed_by"]["t"], 31_000_000);
        assert_eq!(location(&full), &json!({"train":"3"}));
        let actual = execution(&full, 0);
        assert_eq!(actual["status"], "arrived");
        assert_eq!(
            actual["departure_event"],
            crew(&full, "3")["departure_event"]
        );
        assert_eq!(actual["arrival_event"], crew(&full, "3")["clearance_event"]);
        let departure = tick(&actual["departure_event"]["t"]);
        assert_eq!(departure, 40_600_000);
        let before = roundtrip(&input, departure - 1, &full);
        assert_eq!(location(&before), &json!({"train":"3"}));
        assert_eq!(custody(&before), custody(&full));
        assert_eq!(crew(&before, "3")["status"], "awaiting_departure");
        assert_eq!(crew(&before, "3")["operating_carrier"], operator);
        assert!(crew(&before, "3")["departure_event"].is_null());
        assert!(before["onward"]["operating"].as_array().unwrap().is_empty());
        assert!(unit(&before, locomotive)["train"].is_null());
        let entered = roundtrip(&input, departure, &full);
        assert_eq!(crew(&entered, "3")["status"], "operating");
        assert_eq!(unit(&entered, locomotive)["train"], "3");
        assert_eq!(unit(&entered, locomotive)["status"], "on_train");
        assert_eq!(execution(&entered, 0)["status"], "departed");
        assert!(execution(&entered, 0)["arrival_event"].is_null());
        reports.push(full);
    }
    assert_eq!(
        reports[0]["physical"]["car_arrivals"],
        reports[1]["physical"]["car_arrivals"]
    );
    assert_eq!(
        reports[0]["onward"]["interchange"],
        reports[1]["onward"]["interchange"]
    );
    assert_eq!(
        reports[0]["onward"]["car_departures"],
        reports[1]["onward"]["car_departures"]
    );
    assert_eq!(
        reports[0]["onward"]["destination_arrivals"],
        reports[1]["onward"]["destination_arrivals"]
    );
    eprintln!(
        "same tenant freight moves with host crew/power under haulage and tenant crew/power under trackage, including exact entry checkpoint continuation"
    );
}

#[test]
fn haulage_requires_both_finite_crew_and_power_cards() {
    for missing in ["crew", "power"] {
        let mut scenario = fixture();
        scenario["physical"]
            .as_object_mut()
            .unwrap()
            .remove(missing);
        let checkpoint = path("missing-resource");
        refused(
            command(
                &input(missing, &scenario),
                FINISH,
                &["--checkpoint", checkpoint.to_str().unwrap()],
            ),
            "haulage",
        );
        assert!(
            !checkpoint.exists(),
            "missing {missing} created an execution checkpoint"
        );
    }
    eprintln!(
        "host haulage cannot run without both declared individual crew and locomotive coverage"
    );
}

#[test]
fn idle_tenant_resources_cannot_replace_unavailable_host_resources() {
    for shortage in ["crew", "power"] {
        let mut scenario = fixture();
        if shortage == "crew" {
            for id in [301, 302, 401, 402, 701, 702] {
                employee_mut(&mut scenario, id)["mark_off"] = json!([{"start":0,"end":DAY}]);
            }
        } else {
            for id in [103, 104] {
                locomotive_mut(&mut scenario, id)["serviceable"] = json!(false);
            }
            // The incoming host engine does eventually reach yard 2. Keep it
            // genuinely unavailable instead of assuming that it cannot return.
            scenario["physical"]["power"]["duties"][0]["turnaround_ms"] = json!(50_000_000);
        }
        refused(command(&input(shortage, &scenario), FINISH, &[]), shortage);
        operation(&mut scenario, "trackage");
        let control = run(
            &input(&format!("{shortage}-tenant-control"), &scenario),
            FINISH,
            &[],
        );
        assert_eq!(control["connections_made"], 1);
        assert_eq!(execution(&control, 0)["status"], "arrived");
        assert_eq!(crew(&control, "3")["engineer"], "501");
        assert_eq!(crew(&control, "3")["operating_carrier"], 2);
        assert_eq!(unit(&control, "203")["last_train"], "3");
        assert_eq!(unit(&control, "204")["last_train"], "4");
        assert_eq!(custody(&control)["to_carrier"], 2);
    }
    eprintln!(
        "idle tenant employees and locomotives are usable for trackage but cannot silently cover an unavailable haulage host"
    );
}

#[test]
fn actual_operator_authorization_is_rechecked_at_entry_without_replacing_the_named_crew() {
    let mut scenario = fixture();
    let control = run(&input("actual-control", &scenario), FINISH, &[]);
    assert_eq!(crew(&control, "3")["engineer"], "301");
    let departure = tick(&crew(&control, "3")["departure_event"]["t"]);
    let mut actual = scenario["physical"]["crew"]["roster"].clone();
    actual["employees"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["employee"] == 301)
        .unwrap()["operating_carriers"] = json!([2]);
    assert!(
        actual["employees"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["employee"] == 701 && row["operating_carriers"] == json!([1])),
        "an eligible spare must remain to expose silent replacement"
    );
    scenario["physical"]["crew"]["actual_roster"] = actual;
    let input = input("actual-operator-mismatch", &scenario);
    let checkpoint = path("before-refused-entry");
    let before = run(
        &input,
        departure - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    assert_eq!(crew(&before, "3")["engineer"], "301");
    assert_eq!(crew(&before, "3")["operating_carrier"], 1);
    assert_eq!(crew(&before, "3")["status"], "awaiting_departure");
    assert!(crew(&before, "3")["departure_event"].is_null());
    assert!(unit(&before, "103")["train"].is_null());
    assert_eq!(custody(&before)["to_carrier"], 2);
    let bytes = fs::read(&checkpoint).unwrap();
    let error = refused(
        command(
            &input,
            departure,
            &[
                "--resume",
                checkpoint.to_str().unwrap(),
                "--checkpoint",
                checkpoint.to_str().unwrap(),
            ],
        ),
        "crew",
    );
    assert!(
        error
            .to_ascii_lowercase()
            .replace('_', "")
            .contains("operatingcarrier"),
        "entry must fail the actual operating-carrier authorization: {error}"
    );
    assert_eq!(
        fs::read(&checkpoint).unwrap(),
        bytes,
        "refused entry overwrote the previous committed prefix"
    );
    assert_eq!(
        run(
            &input,
            departure - 1,
            &["--resume", checkpoint.to_str().unwrap()]
        ),
        before
    );
    no_future_facts(&before, departure - 1);
    eprintln!(
        "actual authorization refuses the issued host engineer at entry, preserves the checkpoint, and never substitutes the available spare"
    );
}

#[test]
fn enabled_waiting_uses_host_crew_and_power_without_borrowing_idle_tenant_supply() {
    let mut scenario = fixture();
    let control = run(&input("wait-control", &scenario), FINISH, &[]);
    scenario["physical"]["power"]["wait_for_power"] = json!(true);
    scenario["physical"]["crew"]["wait_for_crew"] =
        json!({"retry_ms":60_000,"max_wait_ms":14_400_000});
    scenario["physical"]["power"]["duties"][0]["turnaround_ms"] = json!(50_000_000);
    locomotive_mut(&mut scenario, 103)["available_ms"] = json!(44_000_000);
    locomotive_mut(&mut scenario, 104)["available_ms"] = json!(49_000_000);
    for id in [301, 302] {
        employee_mut(&mut scenario, id)["mark_off"] = json!([{"start":0,"end":38_000_000}]);
    }
    for id in [401, 402, 701, 702] {
        employee_mut(&mut scenario, id)["mark_off"] = json!([{"start":0,"end":43_000_000}]);
    }
    let input = input("wait-for-host", &scenario);
    let full = run(&input, FINISH, &[]);
    assert_resources(&full, "haulage", 1);
    assert_eq!(full["connections_made"], 1);
    assert_eq!(full["missed"], 0);
    for (train, ready, markoff) in [("3", 44_000_000, 38_000_000), ("4", 49_000_000, 43_000_000)] {
        let movement = dispatch(&full, train);
        assert_eq!(tick(&movement["departure_event"]["t"]), ready);
        assert!(duration(movement, "crew_wait_ms") > 0);
        assert!(duration(movement, "power_wait_ms") > 0);
        assert_eq!(duration(movement, "traffic_wait_ms"), 0);
        assert!(tick(&crew(&full, train)["called_ms"]) >= markoff);
        assert_eq!(crew(&full, train)["operating_carrier"], 1);
    }
    assert_eq!(custody(&full), custody(&control));
    assert_eq!(
        tick(&execution(&full, 0)["arrival_event"]["t"])
            - tick(&execution(&control, 0)["arrival_event"]["t"]),
        44_000_000 - 40_600_000,
        "host resource waiting must delay the actual conserved freight car"
    );
    let waiting = roundtrip(&input, 43_000_000, &full);
    assert_eq!(dispatch(&waiting, "3")["status"], "held_for_power");
    assert!(execution(&waiting, 0)["departure_event"].is_null());
    assert_eq!(unit(&waiting, "103")["status"], "unavailable");
    assert_eq!(unit(&waiting, "203")["status"], "available");
    assert!(unit(&waiting, "203")["last_train"].is_null());
    assert_eq!(crew(&waiting, "3")["engineer"], "301");
    let entered = roundtrip(&input, 44_000_000, &full);
    assert_eq!(unit(&entered, "103")["train"], "3");
    assert!(unit(&entered, "203")["train"].is_null());
    no_future_facts(&full, FINISH);
    eprintln!(
        "both waiting calendars honor the actual host operator while tenant resources remain idle and actual freight arrival moves later"
    );
}

#[test]
fn missed_handoff_connection_recovers_under_host_haulage_without_retransferring_custody() {
    let mut scenario = fixture();
    scenario["physical"]["handoffs"][0]["members"][0]["documentation"][0]["at_ms"] = json!(CLOSE);
    let input = input("haulage-recovery", &scenario);
    let full = run(&input, FINISH, &[]);
    assert_eq!(full["missed"], 1);
    assert_eq!(full["replacements"], 1);
    assert_eq!(full["connections_made"], 1);
    assert_resources(&full, "haulage", 1);
    assert_eq!(execution(&full, 0)["status"], "missed");
    let recovered = execution(&full, 1);
    assert_eq!(recovered["train"], "4");
    assert_eq!(recovered["status"], "arrived");
    assert_eq!(
        recovered["departure_event"],
        crew(&full, "4")["departure_event"]
    );
    assert_eq!(
        recovered["arrival_event"],
        crew(&full, "4")["clearance_event"]
    );
    assert_eq!(location(&full), &json!({"train":"4"}));
    assert_eq!(custody(&full)["committed_by"]["t"], CLOSE);
    let reports = full["delivered_reports"].as_array().unwrap();
    assert_eq!(reports.len(), 1);
    let delivered = tick(&reports[0]["delivered_ms"]);
    assert_eq!(delivered, CLOSE + 900_000);
    assert_eq!(recovered["activated_ms"], delivered);
    let departures = full["onward"]["car_departures"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["car"] == "1")
        .collect::<Vec<_>>();
    assert_eq!(departures.len(), 1);
    assert_eq!(departures[0]["train"], "4");
    let before = roundtrip(&input, delivered - 1, &full);
    assert_eq!(before["replacements"], 0);
    assert!(
        before["onward"]["executions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["revision"] == 0)
    );
    assert_eq!(location(&before), &json!({"external_custodian":2}));
    assert_eq!(custody(&before), custody(&full));
    eprintln!(
        "a delivered miss recovers with the host's actual train-4 crew and power while retaining the one commercial custody transfer"
    );
}
