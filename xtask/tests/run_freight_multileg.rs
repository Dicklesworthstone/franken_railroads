//! Genuine multileg carriage, finite intermediate work and a later held miss.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/multileg-journey.json");
const FINISH: i64 = 50_000_000;
const FINAL_CLOSE: i64 = 37_800_000;

fn path(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "multileg-{label}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}
fn input(label: &str, scenario: &Value) -> PathBuf {
    let p = path(label);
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
fn parsed(result: Output) -> Value {
    assert!(
        result.status.success(),
        "multileg execution failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).unwrap()
}
fn refused(result: Output, reason: &str) {
    assert!(!result.status.success(), "accepted {reason}");
    assert!(result.stdout.is_empty(), "refusal published observer facts");
    assert!(
        String::from_utf8_lossy(&result.stderr).contains(reason),
        "expected {reason}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
}
fn execution<'a>(report: &'a Value, car: &str, leg: u64) -> &'a Value {
    report["onward"]["executions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car && row["leg"] == leg && row["revision"] == 0)
        .unwrap_or_else(|| panic!("missing car {car} leg {leg}: {report}"))
}
fn completion<'a>(report: &'a Value, car: &str) -> &'a Value {
    report["onward"]["terminal_completions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car && row["train"] == "3")
        .unwrap_or_else(|| panic!("missing onward terminal work for car {car}: {report}"))
}
fn location<'a>(report: &'a Value, car: &str) -> &'a Value {
    &report["onward"]["car_locations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap()["location"]
}
fn tick(event: &Value) -> i64 {
    event["t"].as_i64().unwrap()
}
fn transfer_count(report: &Value, car: &str, train: &str, operation: &str) -> usize {
    report["onward"]["committed_transfers"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["train"] == train)
        .flat_map(|row| row[operation].as_array().unwrap())
        .filter(|id| *id == car)
        .count()
}
fn no_future_facts(report: &Value, until: i64) {
    for row in report["onward"]["executions"].as_array().unwrap() {
        assert!(row["activated_ms"].as_i64().unwrap() <= until);
        for field in ["departure_event", "arrival_event"] {
            if !row[field].is_null() {
                assert!(tick(&row[field]) <= until, "future {field}: {row}");
            }
        }
    }
    for row in report["onward"]["terminal_completions"].as_array().unwrap() {
        for field in ["arrived_by", "started_by", "finished_by"] {
            assert!(tick(&row[field]) <= until, "future terminal {field}: {row}");
        }
    }
    for row in report["onward"]["committed_transfers"].as_array().unwrap() {
        assert!(row["at_ms"].as_i64().unwrap() <= until);
    }
    for row in report["onward"]["car_departures"].as_array().unwrap() {
        assert!(tick(&row["committed_by"]) <= until);
    }
    for row in report["onward"]["destination_arrivals"].as_array().unwrap() {
        assert!(row["arrived_ms"].as_i64().unwrap() <= until);
    }
}

fn terminal_visit<'a>(report: &'a Value, car: &str, train: &str) -> &'a Value {
    report["onward"]["terminal_completions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car && row["train"] == train)
        .unwrap_or_else(|| panic!("missing terminal visit for car {car} train {train}: {report}"))
}

fn reentrant_fixture() -> Value {
    serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/reentrant-terminal.json"
    ))
    .unwrap()
}

#[test]
fn a_returning_journey_waits_for_earlier_terminal_reservations_and_resumes_exactly() {
    let p = input("shared-pool", &reentrant_fixture());
    let finish = 80_000_000;
    let whole = parsed(run(&p, finish, &[]));
    assert_eq!(whole["connections_made"], 8);
    assert_eq!(whole["missed"], 0);
    assert_eq!(whole["replacements"], 0);
    assert_eq!(whole["onward"]["pending_terminal_events"], 0);
    for car in ["1", "2"] {
        for (leg, train) in [(1, "3"), (2, "4"), (3, "5"), (4, "6")] {
            assert_eq!(execution(&whole, car, leg)["status"], "arrived");
            assert_eq!(execution(&whole, car, leg)["train"], train);
        }
        assert_eq!(location(&whole, car), &json!({"train":"6"}));
        assert_eq!(transfer_count(&whole, car, "5", "set_out"), 1);
        assert_eq!(transfer_count(&whole, car, "6", "pick_up"), 1);
    }
    assert_eq!(
        whole["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        whole["physical"]["terminal_completions"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let work = whole["onward"]["terminal_completions"].as_array().unwrap();
    assert_eq!(
        work.len(),
        7,
        "incoming work must not be reported a second time"
    );
    let earlier = terminal_visit(&whole, "30", "3");
    let first = terminal_visit(&whole, "1", "5");
    let second = terminal_visit(&whole, "2", "5");
    let arrived = tick(&first["arrived_by"]);
    assert_eq!(
        first["arrived_by"],
        execution(&whole, "1", 3)["arrival_event"]
    );
    assert_eq!(
        second["arrived_by"],
        execution(&whole, "2", 3)["arrival_event"]
    );
    assert!(tick(&earlier["started_by"]) < arrived && arrived < tick(&earlier["finished_by"]));
    assert_eq!(tick(&first["started_by"]), tick(&earlier["finished_by"]));
    assert_eq!(tick(&second["started_by"]), tick(&first["finished_by"]));
    for visit in [first, second] {
        assert_eq!(visit["yard"], 3);
        assert_eq!(visit["server"], 0);
        assert_eq!(visit["work_ms"], "600000");
        assert!(visit["queue_ms"].as_str().unwrap().parse::<u64>().unwrap() > 0);
    }
    for until in [arrived, tick(&first["finished_by"])] {
        let cp = path("shared-pool-prefix");
        let paused = parsed(run(&p, until, &["--checkpoint", cp.to_str().unwrap()]));
        no_future_facts(&paused, until);
        if until == arrived {
            assert_eq!(location(&paused, "1"), &json!({"train":"5"}));
            assert_eq!(location(&paused, "2"), &json!({"train":"5"}));
            assert_eq!(paused["onward"]["pending_terminal_events"], 5);
        }
        let expected: Vec<_> = work
            .iter()
            .filter(|row| tick(&row["finished_by"]) <= until)
            .cloned()
            .collect();
        assert_eq!(paused["onward"]["terminal_completions"], json!(expected));
        let resume = ["--resume", cp.to_str().unwrap()];
        assert_eq!(parsed(run(&p, until, &resume)), paused);
        assert_eq!(parsed(run(&p, finish, &resume)), whole);
    }
    eprintln!(
        "a five-leg physical journey revisits a busy terminal, waits for its old reservation, and resumes every original work fact exactly"
    );
}

#[test]
fn onward_work_shares_incoming_servers_without_releasing_or_double_counting_them() {
    let mut scenario = reentrant_fixture();
    scenario["timetable"]["services"][3]["to"] = json!(2);
    scenario["timetable"]["services"][4]["from"] = json!(2);
    for job in scenario["physical"]["jobs"].as_array_mut().unwrap() {
        if job["train"] == 5 {
            job["yard"] = json!(2);
        }
    }
    scenario["physical"]["jobs"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "car":3, "train":"east", "yard":2, "duration_ms":35_000_000
        }));
    let p = input("incoming-shared-pool", &scenario);
    let finish = 80_000_000;
    let whole = parsed(run(&p, finish, &[]));
    assert_eq!(whole["connections_made"], 8);
    assert_eq!(whole["missed"], 0);
    assert_eq!(whole["onward"]["pending_terminal_events"], 0);
    let initial = whole["physical"]["terminal_completions"]
        .as_array()
        .unwrap();
    assert_eq!(initial.len(), 3);
    let occupied = initial.iter().find(|row| row["car"] == "3").unwrap();
    assert_eq!(occupied["server"], 0);
    let first = terminal_visit(&whole, "1", "5");
    let second = terminal_visit(&whole, "2", "5");
    let arrived = tick(&first["arrived_by"]);
    assert!(tick(&occupied["started_by"]) < arrived && arrived < tick(&occupied["finished_by"]));
    assert_eq!(first["yard"], 2);
    assert_eq!(
        first["server"], 1,
        "the incoming job still owns server zero"
    );
    assert_eq!(second["server"], 1);
    assert_eq!(first["queue_ms"], "0");
    assert_eq!(second["queue_ms"], "600000");
    assert_eq!(tick(&first["started_by"]), arrived);
    assert_eq!(tick(&second["started_by"]), tick(&first["finished_by"]));
    let onward = whole["onward"]["terminal_completions"].as_array().unwrap();
    assert_eq!(onward.len(), 7);
    assert!(onward.iter().all(|row| row["train"] != "1"));
    let cp = path("incoming-reservation-prefix");
    let paused = parsed(run(&p, arrived, &["--checkpoint", cp.to_str().unwrap()]));
    no_future_facts(&paused, arrived);
    assert_eq!(paused["physical"]["pending_terminal_events"], 1);
    assert_eq!(paused["onward"]["pending_terminal_events"], 4);
    let resume = ["--resume", cp.to_str().unwrap()];
    assert_eq!(parsed(run(&p, arrived, &resume)), paused);
    assert_eq!(parsed(run(&p, finish, &resume)), whole);
    eprintln!(
        "returning freight uses the second server while initial incoming work retains the first, with one report and event count per job"
    );
}

#[test]
fn three_leg_journey_preserves_fifo_custody_and_checkpoint_prefixes() {
    let p = input("journey", &fixture());
    let whole = parsed(run(&p, FINISH, &[]));
    assert_eq!(whole["onward"]["executions"].as_array().unwrap().len(), 4);
    assert_eq!(whole["connections_made"], 3);
    assert_eq!(whole["onward"]["connections_made"], 3);
    assert_eq!(whole["missed"], 1);
    assert_eq!(whole["replacements"], 0);
    for car in ["1", "2"] {
        let row = execution(&whole, car, 1);
        assert_eq!(row["train"], "3");
        assert_eq!(row["status"], "arrived");
        assert_eq!(row["made_connection"], true);
        assert_eq!(transfer_count(&whole, car, "1", "set_out"), 1);
        assert_eq!(transfer_count(&whole, car, "3", "pick_up"), 1);
        assert_eq!(transfer_count(&whole, car, "3", "set_out"), 1);
    }
    let carried = execution(&whole, "1", 2);
    let missed = execution(&whole, "2", 2);
    assert_eq!(carried["train"], "4");
    assert_eq!(carried["status"], "arrived");
    assert_eq!(carried["made_connection"], true);
    assert_eq!(missed["status"], "missed");
    assert_eq!(missed["made_connection"], false);
    assert!(missed["departure_event"].is_null() && missed["arrival_event"].is_null());
    assert_eq!(transfer_count(&whole, "1", "4", "pick_up"), 1);
    assert_eq!(transfer_count(&whole, "2", "4", "pick_up"), 0);
    assert_eq!(location(&whole, "1"), &json!({"train":"4"}));
    assert_eq!(location(&whole, "2"), &json!({"external_custodian":1}));

    let first = completion(&whole, "1");
    let second = completion(&whole, "2");
    let arrived = tick(&first["arrived_by"]);
    let finished = tick(&first["finished_by"]);
    assert_eq!(
        first["arrived_by"],
        execution(&whole, "1", 1)["arrival_event"]
    );
    assert_eq!(
        second["arrived_by"],
        execution(&whole, "2", 1)["arrival_event"]
    );
    assert_eq!(first["yard"], 3);
    assert_eq!(second["yard"], 3);
    assert_eq!(first["queue_ms"], "0");
    assert_eq!(second["queue_ms"], "3600000");
    assert_eq!(finished - arrived, 3_600_000);
    assert_eq!(tick(&second["finished_by"]) - arrived, 7_200_000);
    assert!(finished < FINAL_CLOSE && FINAL_CLOSE < tick(&second["finished_by"]));
    let departure = tick(&carried["departure_event"]);
    let arrival = tick(&carried["arrival_event"]);
    assert!(FINAL_CLOSE < departure && departure < arrival);
    let destinations = whole["onward"]["destination_arrivals"].as_array().unwrap();
    assert_eq!(
        destinations.len(),
        1,
        "intermediate arrivals are not destination arrivals"
    );
    assert_eq!(destinations[0]["car"], "1");
    assert_eq!(destinations[0]["committed_by"], carried["arrival_event"]);
    assert_eq!(whole["terminal_service"]["released_cars"], 2);
    assert_eq!(whole["terminal_service"]["counts"]["arrived_on_time"], 1);
    assert_eq!(
        whole["terminal_service"]["counts"]["overdue_without_arrival"],
        1
    );
    assert_eq!(whole["terminal_service"]["counts"]["outside_execution"], 0);
    no_future_facts(&whole, FINISH);

    let before_work = parsed(run(&p, finished - 1, &[]));
    assert!(
        before_work["onward"]["terminal_completions"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(location(&before_work, "1"), &json!({"train":"3"}));
    assert_eq!(location(&before_work, "2"), &json!({"train":"3"}));
    for until in [arrived, FINAL_CLOSE] {
        let cp = path("checkpoint");
        let paused = parsed(run(&p, until, &["--checkpoint", cp.to_str().unwrap()]));
        no_future_facts(&paused, until);
        assert!(
            paused["onward"]["destination_arrivals"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        if until == FINAL_CLOSE {
            assert_eq!(
                execution(&paused, "1", 2)["status"],
                "eligible_awaiting_departure"
            );
            assert_eq!(execution(&paused, "2", 2)["status"], "missed");
            assert_eq!(paused["connections_made"], 2);
        }
        let resume = ["--resume", cp.to_str().unwrap()];
        assert_eq!(
            parsed(run(&p, until, &resume)),
            paused,
            "same-horizon resume duplicated facts"
        );
        assert_eq!(
            parsed(run(&p, FINISH, &resume)),
            whole,
            "resume changed the multileg journey"
        );
    }
    let before_arrival = parsed(run(&p, arrival - 1, &[]));
    assert_eq!(execution(&before_arrival, "1", 2)["status"], "departed");
    assert!(
        before_arrival["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    no_future_facts(&before_arrival, arrival - 1);
    eprintln!("two physical transfers, FIFO miss, exact custody and checkpoint prefixes checked");
    fourth_leg_with_lower_service_symbol_preserves_consumed_keys();
}

fn fourth_leg_with_lower_service_symbol_preserves_consumed_keys() {
    let mut scenario = fixture();
    let mut service = scenario["timetable"]["services"][2].clone();
    service["name"] = json!("ridge-local");
    // The previous supplemental row has symbol 12. Introducing symbol 9 at
    // the next transfer used to renumber its already consumed EventKeys.
    service["symbol"] = json!(9);
    service["block"] = json!(54);
    service["from"] = json!(4);
    service["to"] = json!(5);
    service["cutoff_ms"] = json!(44_400_000);
    service["depart_ms"] = json!(45_000_000);
    service["arrive_ms"] = json!(48_600_000);
    scenario["timetable"]["services"]
        .as_array_mut()
        .unwrap()
        .push(service);
    scenario["timetable"]["connections"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "inbound":"customer-local", "outbound":"ridge-local", "standard_ms":480_000
        }));
    scenario["capacities"].as_array_mut().unwrap().push(json!({
        "service":"ridge-local", "cars":2
    }));
    for request in scenario["batches"][0]["requests"].as_array_mut().unwrap() {
        request["release"]["destination"] = json!(5);
        request["promised_delivery_ms"] = json!(48_600_000);
    }
    // shortline-mini/v1 provides three generated customer terminals. Preserve
    // the existing locomotive makeup and add a genuine, distinct seed car.
    scenario["physical"]["yards"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "yard":5, "terminal":{"customer":3}, "servers":1
        }));
    let mut seed = scenario["physical"]["freight"]["cars"][0].clone();
    seed["id"] = json!(31);
    scenario["physical"]["freight"]["cars"]
        .as_array_mut()
        .unwrap()
        .push(seed);
    let mut train = scenario["physical"]["onward"][1].clone();
    train["train"] = json!(5);
    train["movement"] = json!("ridge-local");
    train["cars"] = json!([31]);
    scenario["physical"]["onward"]
        .as_array_mut()
        .unwrap()
        .push(train);
    for car in [1, 2] {
        scenario["physical"]["jobs"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "car":car, "train":4, "yard":4, "duration_ms":900_000
            }));
    }
    let p = input("lower-symbol-fourth-leg", &scenario);
    let whole = parsed(run(&p, FINISH, &[]));
    assert_eq!(whole["connections_made"], 4);
    assert_eq!(whole["missed"], 1);
    assert_eq!(whole["onward"]["executions"].as_array().unwrap().len(), 5);
    assert_eq!(execution(&whole, "1", 3)["train"], "5");
    assert_eq!(execution(&whole, "1", 3)["run"]["symbol"], 9);
    assert_eq!(execution(&whole, "1", 3)["status"], "arrived");
    assert_eq!(execution(&whole, "2", 2)["status"], "missed");
    assert_eq!(location(&whole, "1"), &json!({"train":"5"}));
    assert_eq!(location(&whole, "2"), &json!({"external_custodian":1}));
    assert_eq!(transfer_count(&whole, "1", "4", "set_out"), 1);
    assert_eq!(transfer_count(&whole, "1", "5", "pick_up"), 1);
    assert_eq!(transfer_count(&whole, "2", "5", "pick_up"), 0);
    let work = whole["onward"]["terminal_completions"].as_array().unwrap();
    assert_eq!(
        work.len(),
        3,
        "the missed car must not acquire invented work on train 4"
    );
    let last_work = work.iter().find(|row| row["train"] == "4").unwrap();
    assert_eq!(last_work["car"], "1");
    assert_eq!(
        last_work["arrived_by"],
        execution(&whole, "1", 2)["arrival_event"]
    );
    assert_eq!(
        tick(&last_work["finished_by"]) - tick(&last_work["arrived_by"]),
        900_000
    );
    assert!(tick(&last_work["finished_by"]) < 44_400_000);
    let arrivals = whole["onward"]["destination_arrivals"].as_array().unwrap();
    assert_eq!(arrivals.len(), 1);
    assert_eq!(
        arrivals[0]["committed_by"],
        execution(&whole, "1", 3)["arrival_event"]
    );
    assert_eq!(arrivals[0]["promised_delivery_ms"], 48_600_000);
    no_future_facts(&whole, FINISH);

    let before_last_close = tick(&last_work["arrived_by"]);
    let first_checkpoint = path("before-lower-symbol-close");
    let paused = parsed(run(
        &p,
        before_last_close,
        &["--checkpoint", first_checkpoint.to_str().unwrap()],
    ));
    no_future_facts(&paused, before_last_close);
    assert_eq!(execution(&paused, "1", 2), execution(&whole, "1", 2));
    assert_eq!(execution(&paused, "1", 3)["status"], "awaiting_boarding");
    let first_resume = ["--resume", first_checkpoint.to_str().unwrap()];
    assert_eq!(parsed(run(&p, before_last_close, &first_resume)), paused);
    let second_checkpoint = path("after-lower-symbol-close");
    let closed = parsed(run(
        &p,
        44_400_000,
        &[
            "--resume",
            first_checkpoint.to_str().unwrap(),
            "--checkpoint",
            second_checkpoint.to_str().unwrap(),
        ],
    ));
    assert_eq!(closed, parsed(run(&p, 44_400_000, &[])));
    assert_eq!(
        execution(&closed, "1", 2),
        execution(&paused, "1", 2),
        "consumed higher-symbol movement and binding keys changed after the lower-symbol close"
    );
    assert_eq!(
        execution(&closed, "1", 3)["status"],
        "eligible_awaiting_departure"
    );
    no_future_facts(&closed, 44_400_000);
    assert_eq!(
        parsed(run(
            &p,
            FINISH,
            &["--resume", second_checkpoint.to_str().unwrap()]
        )),
        whole
    );
    eprintln!("fourth lower-symbol leg preserves consumed keys across successive checkpoints");
}

#[test]
fn another_intermediate_server_carries_both_cars_to_the_destination() {
    let mut scenario = fixture();
    scenario["physical"]["yards"][2]["servers"] = json!(2);
    let report = parsed(run(&input("two-servers", &scenario), FINISH, &[]));
    assert_eq!(report["connections_made"], 4);
    assert_eq!(report["missed"], 0);
    assert_eq!(
        report["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    for car in ["1", "2"] {
        assert_eq!(execution(&report, car, 2)["status"], "arrived");
        assert_eq!(completion(&report, car)["queue_ms"], "0");
        assert_eq!(location(&report, car), &json!({"train":"4"}));
    }
    assert_eq!(
        tick(&completion(&report, "1")["finished_by"]),
        tick(&completion(&report, "2")["finished_by"])
    );
    eprintln!("an added intermediate handling server changes actual final carriage");
}

#[test]
fn an_upstream_miss_does_not_fabricate_the_next_arrival_or_terminal_job() {
    let mut scenario = fixture();
    scenario["physical"]["yards"][1]["servers"] = json!(1);
    let report = parsed(run(&input("upstream-miss", &scenario), FINISH, &[]));
    assert_eq!(execution(&report, "2", 1)["status"], "missed");
    assert!(
        !report["onward"]["executions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["car"] == "2" && row["leg"] == 2)
    );
    assert!(
        !report["onward"]["terminal_completions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["car"] == "2")
    );
    assert!(
        !report["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["car"] == "2")
    );
    assert_eq!(location(&report, "2"), &json!({"external_custodian":1}));
    assert_eq!(report["terminal_service"]["counts"]["outside_execution"], 0);
    assert_eq!(
        report["terminal_service"]["counts"]["overdue_without_arrival"],
        1
    );
    eprintln!("declared downstream work cannot replace a missing physical source arrival");
}

#[test]
fn deferred_jobs_and_onward_rows_do_not_choose_fifo_order() {
    let original = fixture();
    let baseline = parsed(run(&input("ordered", &original), FINISH, &[]));
    let mut reversed = original;
    reversed["physical"]["jobs"]
        .as_array_mut()
        .unwrap()
        .reverse();
    reversed["physical"]["onward"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let report = parsed(run(&input("reversed", &reversed), FINISH, &[]));
    for field in [
        "terminal_completions",
        "committed_transfers",
        "car_locations",
        "destination_arrivals",
    ] {
        assert_eq!(
            report["onward"][field], baseline["onward"][field],
            "input order changed {field}"
        );
    }
    for car in ["1", "2"] {
        for leg in [1, 2] {
            for field in ["status", "departure_event", "arrival_event"] {
                assert_eq!(
                    execution(&report, car, leg)[field],
                    execution(&baseline, car, leg)[field]
                );
            }
        }
    }
    eprintln!("FIFO and physical custody are independent of authored row order");
}

#[test]
fn malformed_deferred_terminal_jobs_are_refused_before_observation() {
    for (field, value, reason) in [
        ("train", json!(999), "unknown onward train"),
        ("duration_ms", json!(0), "duration_ms must be positive"),
        ("yard", json!(2), "must use its destination yard"),
        ("yard", json!(999), "unknown yard"),
        ("car", json!(999), "unknown car"),
    ] {
        let mut scenario = fixture();
        scenario["physical"]["jobs"][2][field] = value;
        refused(run(&input("invalid-job", &scenario), FINISH, &[]), reason);
    }
    let mut scenario = fixture();
    let duplicate = scenario["physical"]["jobs"][2].clone();
    scenario["physical"]["jobs"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    refused(
        run(&input("duplicate-job", &scenario), FINISH, &[]),
        "duplicate deferred terminal job",
    );
    eprintln!(
        "unknown train, yard, car, wrong destination, zero work and duplicate visits refused"
    );
}

#[test]
fn future_actual_crew_loss_does_not_leak_downstream_facts_before_entry() {
    let mut scenario = fixture();
    let crewed: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/crewed-journey.json"
    ))
    .unwrap();
    let mut crew = crewed["physical"]["crew"].clone();
    for employee in crew["roster"]["employees"].as_array_mut().unwrap() {
        if employee["employee"] == 401 || employee["employee"] == 402 {
            employee["terminal"] = json!(3);
        }
    }
    scenario["physical"]["crew"] = crew;
    let control = parsed(run(&input("crew-control", &scenario), FINISH, &[]));
    let selected = control["onward"]["crews"]["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == "3")
        .unwrap();
    assert_eq!(selected["engineer"], "301");
    let entry = selected["operate_from_ms"].as_i64().unwrap();
    let mut actual = scenario["physical"]["crew"]["roster"].clone();
    let engineer = actual["employees"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["employee"] == 301)
        .unwrap();
    engineer["mark_off"] = json!([{"start":entry, "end":entry+1}]);
    scenario["physical"]["crew"]["actual_roster"] = actual;
    let p = input("future-crew-loss", &scenario);
    let cp = path("crew-prefix");
    let before = parsed(run(&p, entry - 1, &["--checkpoint", cp.to_str().unwrap()]));
    no_future_facts(&before, entry - 1);
    for field in ["terminal_completions", "destination_arrivals"] {
        assert!(
            before["onward"][field].as_array().unwrap().is_empty(),
            "future {field}"
        );
    }
    assert!(
        !before["onward"]["executions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["leg"] == 2)
    );
    let resume = ["--resume", cp.to_str().unwrap()];
    assert_eq!(parsed(run(&p, entry - 1, &resume)), before);
    for extra in [&[][..], &resume[..]] {
        let output = run(&p, entry, extra);
        assert!(String::from_utf8_lossy(&output.stderr).contains("Unavailable"));
        refused(output, "crew entry");
    }
    eprintln!("future crew truth stays private; actual entry refusal emits no downstream facts");
}
