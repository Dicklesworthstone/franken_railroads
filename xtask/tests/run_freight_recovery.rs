//! Later physical misses must drive delivered recovery and real rescue carriage.
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/multileg-recovery.json");
const FINISH: i64 = 70_000_000;
const CLOSE: i64 = 37_800_000;
const RESCUE_CLOSE: i64 = 44_400_000;
const REPORT_LAG: i64 = 900_000;
const OVERLAP: &str = include_str!("../../fixtures/shortline/overlapping-misses.json");
const DAY_END: i64 = 49_200_000;

fn path(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "later-recovery-{label}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}

fn input(label: &str, scenario: &Value) -> PathBuf {
    let path = path(label);
    fs::write(&path, serde_json::to_vec(scenario).unwrap()).unwrap();
    path
}

fn run(input: &Path, until: i64, extra: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(input)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "later recovery failed at {until}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn active<'a>(report: &'a Value, car: &str) -> &'a Value {
    let rows: Vec<_> = report["active"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["car"] == car)
        .collect();
    assert_eq!(rows.len(), 1, "one active itinerary per car: {report}");
    rows[0]
}

fn execution<'a>(report: &'a Value, car: &str, revision: u64, leg: u64) -> &'a Value {
    let rows: Vec<_> = report["onward"]["executions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["car"] == car && row["revision"] == revision && row["leg"] == leg)
        .collect();
    assert_eq!(
        rows.len(),
        1,
        "one execution for car {car} revision {revision} leg {leg}: {report}"
    );
    rows[0]
}

fn location<'a>(report: &'a Value, car: &str) -> &'a Value {
    &report["onward"]["car_locations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap()["location"]
}

fn transfers(report: &Value, car: &str, train: &str, operation: &str) -> usize {
    report["onward"]["committed_transfers"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["train"] == train)
        .flat_map(|row| row[operation].as_array().unwrap())
        .filter(|id| *id == car)
        .count()
}

fn booked(report: &Value, service: &str) -> u64 {
    report["utilization"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["service"] == service)
        .unwrap()["booked_cars"]
        .as_u64()
        .unwrap()
}

fn no_future_facts(report: &Value, until: i64) {
    for row in report["delivered_reports"].as_array().unwrap() {
        assert!(row["delivered_ms"].as_i64().unwrap() <= until);
    }
    for row in report["onward"]["executions"].as_array().unwrap() {
        assert!(row["activated_ms"].as_i64().unwrap() <= until);
        for field in ["departure_event", "arrival_event"] {
            if !row[field].is_null() {
                assert!(
                    row[field]["t"].as_i64().unwrap() <= until,
                    "future {field}: {row}"
                );
            }
        }
    }
    for row in report["onward"]["terminal_completions"].as_array().unwrap() {
        for field in ["arrived_by", "started_by", "finished_by"] {
            assert!(row[field]["t"].as_i64().unwrap() <= until);
        }
    }
    for row in report["onward"]["committed_transfers"].as_array().unwrap() {
        assert!(row["at_ms"].as_i64().unwrap() <= until);
    }
}

#[test]
fn later_fifo_miss_recovers_only_on_delivery_and_resumes_without_rewriting_history() {
    let input = input("delayed", &fixture());
    let whole = run(&input, FINISH, &[]);
    assert_eq!(whole["replacements"], 1);
    assert_eq!(whole["connections_made"], 4);
    assert_eq!(whole["missed"], 1);
    let deliveries = whole["delivered_reports"].as_array().unwrap();
    assert_eq!(
        deliveries.len(),
        1,
        "the made first connection creates no miss report"
    );
    let report = &deliveries[0];
    assert_eq!(report["car"], "2");
    assert_eq!(report["missed_leg"], 2);
    assert_eq!(report["location"], 3);
    let completion = whole["onward"]["terminal_completions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == "2" && row["train"] == "3")
        .unwrap();
    assert_eq!(completion["queue_ms"], "3600000");
    let ready = completion["finished_by"]["t"].as_i64().unwrap();
    assert!(
        ready > CLOSE,
        "the miss must come from the real one-server FIFO queue"
    );
    assert_eq!(report["ready_ms"], ready);
    assert_eq!(
        report["arrived_ms"],
        execution(&whole, "2", 0, 1)["arrival_event"]["t"]
    );
    assert_eq!(report["arrived_ms"], completion["arrived_by"]["t"]);
    assert_eq!(report["observed_ms"], ready);
    let delivered = report["delivered_ms"].as_i64().unwrap();
    assert_eq!(delivered, ready + REPORT_LAG);
    assert!(delivered < RESCUE_CLOSE);

    let replacement = active(&whole, "2");
    assert_eq!(replacement["revision"], 1);
    assert_eq!(replacement["shipment"], "10");
    assert_eq!(replacement["promise"], "7");
    assert_eq!(replacement["promised_delivery_ms"], 42_000_000);
    assert_eq!(replacement["built_at_ms"], delivered);
    assert_eq!(replacement["legs"].as_array().unwrap().len(), 1);
    assert_eq!(replacement["legs"][0]["name"], "customer-rescue");
    assert_eq!(replacement["legs"][0]["from"], 3);
    assert_eq!(replacement["legs"][0]["run"]["symbol"], 9);
    let history = whole["history"].as_array().unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["car"], "2");
    assert_eq!(history[0]["revision"], 0);
    assert_eq!(history[0]["promise"], replacement["promise"]);
    assert_eq!(
        history[0]["promised_delivery_ms"],
        replacement["promised_delivery_ms"]
    );

    let missed = execution(&whole, "2", 0, 2);
    assert_eq!(missed["train"], "4");
    assert_eq!(missed["status"], "missed");
    assert!(missed["departure_event"].is_null() && missed["arrival_event"].is_null());
    let rescued = execution(&whole, "2", 1, 0);
    assert_eq!(rescued["train"], "5");
    assert_eq!(rescued["status"], "arrived");
    assert_eq!(rescued["made_connection"], true);
    assert!(rescued["departure_event"]["t"].as_i64().unwrap() >= 45_000_000);
    for train in ["1", "3"] {
        assert_eq!(transfers(&whole, "2", train, "set_out"), 1);
    }
    assert_eq!(transfers(&whole, "2", "3", "pick_up"), 1);
    assert_eq!(transfers(&whole, "2", "4", "pick_up"), 0);
    assert_eq!(transfers(&whole, "2", "5", "pick_up"), 1);
    assert_eq!(location(&whole, "2"), &json!({"train":"5"}));
    assert_eq!(booked(&whole, "mill-local"), 2);
    assert_eq!(booked(&whole, "junction-express"), 2);
    assert_eq!(booked(&whole, "customer-local"), 1);
    assert_eq!(booked(&whole, "customer-rescue"), 1);
    let arrivals = whole["onward"]["destination_arrivals"].as_array().unwrap();
    assert_eq!(arrivals.len(), 2);
    let arrival = arrivals.iter().find(|row| row["car"] == "2").unwrap();
    assert_eq!(arrival["revision"], 1);
    assert_eq!(arrival["committed_by"], rescued["arrival_event"]);
    assert_eq!(arrival["promised_delivery_ms"], 42_000_000);
    assert!(
        arrival["arrival_lateness_ms"]
            .as_str()
            .unwrap()
            .parse::<u64>()
            .unwrap()
            > 0
    );
    assert_eq!(whole["terminal_service"]["counts"]["arrived_on_time"], 1);
    assert_eq!(whole["terminal_service"]["counts"]["arrived_late"], 1);

    let unobserved = run(&input, ready - 1, &[]);
    assert_eq!(
        unobserved["pending_planning_events"], 0,
        "the private future miss schedule must not leak before readiness exists"
    );
    let before = run(&input, delivered - 1, &[]);
    assert_eq!(before["replacements"], 0);
    assert!(before["delivered_reports"].as_array().unwrap().is_empty());
    assert_eq!(before["pending_planning_events"], 1);
    assert_eq!(active(&before, "2")["revision"], 0);
    assert_eq!(location(&before, "2"), &json!({"external_custodian":1}));
    assert!(
        before["onward"]["executions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["revision"] == 0)
    );
    let delivered_view = run(&input, delivered, &[]);
    assert_eq!(delivered_view["replacements"], 1);
    assert_eq!(active(&delivered_view, "2")["revision"], 1);
    assert_eq!(
        execution(&delivered_view, "2", 1, 0)["status"],
        "awaiting_boarding"
    );
    for prefix in [&before, &delivered_view] {
        assert_eq!(execution(prefix, "2", 0, 1), execution(&whole, "2", 0, 1));
        assert_eq!(execution(prefix, "2", 0, 2), missed);
    }
    for until in [CLOSE, delivered - 1, delivered] {
        let checkpoint = path("checkpoint");
        let paused = run(
            &input,
            until,
            &["--checkpoint", checkpoint.to_str().unwrap()],
        );
        no_future_facts(&paused, until);
        let resume = ["--resume", checkpoint.to_str().unwrap()];
        assert_eq!(run(&input, until, &resume), paused);
        assert_eq!(
            run(&input, FINISH, &resume),
            whole,
            "checkpoint continuation must not duplicate a report, replace twice, or change consumed event keys"
        );
    }
    eprintln!(
        "a real later FIFO miss waits for report delivery, keeps its promise and traversed reservations, rides the rescue, and resumes exactly"
    );
}

#[test]
fn a_report_delivered_after_the_rescue_cutoff_cannot_recover_retroactively() {
    let mut scenario = fixture();
    scenario["boardings"][1]["report_lag_ms"] = json!(12_000_000);
    let input = input("too-late", &scenario);
    let whole = run(&input, FINISH, &[]);
    assert_eq!(whole["replacements"], 0);
    assert_eq!(active(&whole, "2")["revision"], 0);
    assert!(whole["history"].as_array().unwrap().is_empty());
    let reports = whole["delivered_reports"].as_array().unwrap();
    assert_eq!(reports.len(), 1);
    assert!(reports[0]["delivered_ms"].as_i64().unwrap() > RESCUE_CLOSE);
    let decision = whole["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|event| event["kind"] == "miss_report")
        .unwrap();
    assert_eq!(decision["status"], "unchanged");
    assert_eq!(decision["reason"]["status"], "no_itinerary");
    assert_eq!(location(&whole, "2"), &json!({"external_custodian":1}));
    assert_eq!(transfers(&whole, "2", "4", "pick_up"), 0);
    assert_eq!(transfers(&whole, "2", "5", "pick_up"), 0);
    assert!(
        whole["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["car"] != "2")
    );
    assert_eq!(
        whole["terminal_service"]["counts"]["overdue_without_arrival"],
        1
    );
    eprintln!(
        "delayed knowledge after the rescue cutoff produces a real no-itinerary outcome without fabricated carriage"
    );
}

#[test]
fn a_replacement_can_continue_through_another_physical_transfer() {
    let mut scenario = fixture();
    // Both paths now share the same final delivery on the tail. Preserve the
    // original local as the initial lexicographic winner; the lower-symbol
    // tail still exercises fixed identities for a later discovered leg.
    scenario["timetable"]["services"][3]["symbol"] = json!(13);
    scenario["batches"][0]["requests"][1]["release"]["destination"] = json!(5);
    scenario["batches"][0]["requests"][1]["promised_delivery_ms"] = json!(59_200_000);
    scenario["timetable"]["services"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "name":"delivery-tail", "symbol":8, "section":1, "carrier":1, "block":55,
            "from":4, "to":5, "cutoff_ms":55_000_000, "depart_ms":55_600_000, "arrive_ms":59_200_000
        }));
    for inbound in ["customer-local", "customer-rescue"] {
        scenario["timetable"]["connections"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "inbound":inbound, "outbound":"delivery-tail", "standard_ms":480_000
            }));
    }
    scenario["capacities"]
        .as_array_mut()
        .unwrap()
        .push(json!({"service":"delivery-tail", "cars":1}));
    scenario["physical"]["yards"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "yard":5, "terminal":{"customer":3}, "servers":1
        }));
    scenario["physical"]["freight"]["cars"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id":32, "loaded":true, "length_mm":21000
        }));
    let mut onward = scenario["physical"]["onward"][2].clone();
    onward["train"] = json!(6);
    onward["movement"] = json!("delivery-tail");
    onward["cars"] = json!([32]);
    scenario["physical"]["onward"]
        .as_array_mut()
        .unwrap()
        .push(onward);
    for train in [4, 5] {
        scenario["physical"]["jobs"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "car":2, "train":train, "yard":4, "duration_ms":900_000
            }));
    }
    let input = input("recovered-tail", &scenario);
    let whole = run(&input, FINISH, &[]);
    assert_eq!(whole["replacements"], 1);
    let trip = active(&whole, "2");
    assert_eq!(trip["revision"], 1);
    assert_eq!(trip["legs"].as_array().unwrap().len(), 2);
    assert_eq!(trip["legs"][0]["name"], "customer-rescue");
    assert_eq!(trip["legs"][1]["name"], "delivery-tail");
    assert_eq!(trip["promised_delivery_ms"], 59_200_000);
    let first = execution(&whole, "2", 1, 0);
    let last = execution(&whole, "2", 1, 1);
    assert_eq!(first["status"], "arrived");
    assert_eq!(last["status"], "arrived");
    assert_eq!(last["train"], "6");
    assert_eq!(last["run"]["symbol"], 8);
    assert_eq!(transfers(&whole, "2", "5", "set_out"), 1);
    assert_eq!(transfers(&whole, "2", "6", "pick_up"), 1);
    assert_eq!(location(&whole, "2"), &json!({"train":"6"}));
    let work: Vec<_> = whole["onward"]["terminal_completions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["car"] == "2" && row["yard"] == 4)
        .collect();
    assert_eq!(
        work.len(),
        1,
        "the missed original train cannot supply invented terminal work"
    );
    assert_eq!(work[0]["train"], "5");
    assert_eq!(work[0]["arrived_by"], first["arrival_event"]);
    let destinations: Vec<_> = whole["onward"]["destination_arrivals"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["car"] == "2")
        .collect();
    assert_eq!(destinations.len(), 1);
    assert_eq!(destinations[0]["committed_by"], last["arrival_event"]);
    let until = first["arrival_event"]["t"].as_i64().unwrap();
    let checkpoint = path("rescued-prefix");
    let paused = run(
        &input,
        until,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    );
    no_future_facts(&paused, until);
    assert_eq!(execution(&paused, "2", 1, 0), first);
    assert!(
        paused["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["car"] != "2")
    );
    assert_eq!(
        run(&input, FINISH, &["--resume", checkpoint.to_str().unwrap()]),
        whole
    );
    eprintln!(
        "a recovered itinerary physically reaches its intermediate terminal, handles once, and continues to its actual final destination"
    );
}

#[test]
fn a_later_stage_rescue_collects_held_custody_without_repeating_the_setout() {
    // The local -> return feeder -> rescue path places the rescue in a later
    // declared stage. Car 2's failed local has already committed its setout
    // before rescue dispatch; the return feeder moves its own genuine consist.
    let scenario: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/held-recovery.json"
    ))
    .unwrap();
    let input = input("held-custody", &scenario);
    let whole = run(&input, FINISH, &[]);
    assert_eq!(whole["replacements"], 1);
    assert_eq!(whole["missed"], 1);
    assert_eq!(whole["connections_made"], 4);
    assert_eq!(active(&whole, "2")["revision"], 1);
    assert_eq!(active(&whole, "2")["promised_delivery_ms"], 42_000_000);
    assert_eq!(active(&whole, "2")["legs"][0]["name"], "customer-rescue");
    assert_eq!(execution(&whole, "1", 0, 2)["status"], "arrived");
    assert_eq!(execution(&whole, "2", 0, 2)["status"], "missed");
    let rescued = execution(&whole, "2", 1, 0);
    assert_eq!(rescued["status"], "arrived");
    assert_eq!(rescued["train"], "5");
    assert_eq!(location(&whole, "2"), &json!({"train":"5"}));
    assert_eq!(transfers(&whole, "2", "3", "set_out"), 1);
    assert_eq!(transfers(&whole, "2", "4", "pick_up"), 0);
    assert_eq!(transfers(&whole, "2", "6", "pick_up"), 0);
    assert_eq!(transfers(&whole, "2", "5", "pick_up"), 1);
    let moves = whole["onward"]["committed_transfers"].as_array().unwrap();
    let setout = moves
        .iter()
        .find(|row| row["train"] == "3" && row["set_out"].as_array().unwrap().contains(&json!("2")))
        .unwrap();
    let pickup = moves
        .iter()
        .find(|row| row["train"] == "5" && row["pick_up"].as_array().unwrap().contains(&json!("2")))
        .unwrap();
    let setout_at = setout["at_ms"].as_i64().unwrap();
    let pickup_at = pickup["at_ms"].as_i64().unwrap();
    assert_eq!(setout["committed_by"]["t"], setout["at_ms"]);
    assert_eq!(pickup["committed_by"]["t"], pickup["at_ms"]);
    assert_eq!(setout["terminal_anchor"], pickup["terminal_anchor"]);
    assert!(setout["terminal_anchor"].as_str().is_some());
    let completion = whole["onward"]["terminal_completions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == "2" && row["train"] == "3")
        .unwrap();
    assert!(setout_at > completion["finished_by"]["t"].as_i64().unwrap());
    let delivered = whole["delivered_reports"][0]["delivered_ms"]
        .as_i64()
        .unwrap();
    assert!(setout_at < delivered && delivered < pickup_at);
    let returned = whole["onward"]["dispatch"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["train"] == "6")
        .unwrap();
    assert_eq!(returned["status"], "departed");
    assert!(returned["departure_event"]["t"].as_i64().unwrap() < pickup_at);
    assert!(rescued["departure_event"]["t"].as_i64().unwrap() > pickup_at);
    let destinations: Vec<_> = whole["onward"]["destination_arrivals"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["car"] == "2")
        .collect();
    assert_eq!(destinations.len(), 1);
    assert_eq!(destinations[0]["committed_by"], rescued["arrival_event"]);
    assert_eq!(booked(&whole, "customer-local"), 1);
    assert_eq!(booked(&whole, "customer-rescue"), 1);

    for until in [setout_at, pickup_at - 1] {
        let checkpoint = path("held-prefix");
        let paused = run(
            &input,
            until,
            &["--checkpoint", checkpoint.to_str().unwrap()],
        );
        no_future_facts(&paused, until);
        assert_eq!(location(&paused, "2"), &json!({"external_custodian":1}));
        assert_eq!(transfers(&paused, "2", "3", "set_out"), 1);
        assert_eq!(transfers(&paused, "2", "5", "pick_up"), 0);
        assert_eq!(execution(&paused, "2", 0, 1), execution(&whole, "2", 0, 1));
        assert_eq!(execution(&paused, "2", 0, 2), execution(&whole, "2", 0, 2));
        let expected: Vec<_> = moves
            .iter()
            .filter(|row| row["at_ms"].as_i64().unwrap() <= until)
            .cloned()
            .collect();
        assert_eq!(paused["onward"]["committed_transfers"], json!(expected));
        let resume = ["--resume", checkpoint.to_str().unwrap()];
        assert_eq!(run(&input, until, &resume), paused);
        assert_eq!(run(&input, FINISH, &resume), whole);
    }
    eprintln!(
        "a later dispatch stage authenticates held terminal custody, preserves the original setout key, and physically picks up once after intervening traffic"
    );
}

fn unique_reports(report: &Value) -> &[Value] {
    let deliveries = report["delivered_reports"].as_array().unwrap();
    let events = &report["events"].as_array().unwrap()[1..];
    assert_eq!(deliveries.len(), events.len());
    let mut seen = BTreeSet::new();
    let mut previous = None;
    for (delivery, event) in deliveries.iter().zip(events) {
        let id = delivery["id"].as_str().unwrap();
        let key = (delivery["delivered_ms"].as_i64().unwrap(), id);
        assert!(seen.insert(id), "duplicate report {delivery}");
        assert!(previous.is_none_or(|old| old < key), "order at {delivery}");
        assert_eq!(event["report_id"], id);
        assert_eq!(event["at_ms"], key.0);
        assert_eq!(event["car"], delivery["car"]);
        assert_eq!(event["repeated"], false);
        previous = Some(key);
    }
    deliveries
}

#[test]
fn overlapping_junction_misses_recover_in_delivery_order_and_resume_exactly() {
    // The original 42-all-45-8-p1 input, including its byte-level identity.
    // Booking car 6 on Mill 2 adds a readiness event before car 19's close.
    let scenario = path("overlap");
    fs::write(&scenario, OVERLAP).unwrap();
    let whole = run(&scenario, DAY_END, &[]);
    assert_eq!(whole["status"], "completed");
    assert_eq!(whole["reality"], "no-claim");
    assert_eq!(whole["missed"], 9);
    assert_eq!(whole["replacements"], 8);
    assert_eq!(whole["history"].as_array().unwrap().len(), 8);
    let deliveries = unique_reports(&whole);
    assert_eq!(deliveries.len(), 9);
    let population: BTreeSet<_> = (1..=19).map(|id| id.to_string()).collect();
    for rows in [
        &whole["active"],
        &whole["terminal_service"]["cars"],
        &whole["onward"]["car_locations"],
    ] {
        let rows = rows.as_array().unwrap();
        assert_eq!(rows.len(), population.len());
        let actual: BTreeSet<_> = rows
            .iter()
            .map(|row| row["car"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(actual, population, "lost, duplicated or substituted car");
    }
    let arrivals = whole["onward"]["destination_arrivals"].as_array().unwrap();
    assert_eq!(arrivals.len(), 18);
    assert_eq!(
        whole["terminal_service"]["counts"]["overdue_without_arrival"],
        1
    );
    assert!(!arrivals.iter().any(|row| row["car"] == "14"));
    let mut junction = deliveries.iter().filter(|r| r["location"] == 3);
    for (car, inbound, missed, rescue, delivered) in [
        ("6", "3", "9", "10", 32_867_242_i64),
        ("7", "3", "9", "11", 33_118_242),
        ("19", "5", "10", "11", 36_192_240),
    ] {
        let miss = junction.next().unwrap();
        assert_eq!(miss["car"], car);
        assert_eq!(miss["missed_leg"], 2);
        assert_eq!(miss["delivered_ms"], delivered);
        assert_eq!(miss["observed_ms"], delivered - 480_000);
        assert_eq!(
            miss["arrived_ms"],
            execution(&whole, car, 0, 1)["arrival_event"]["t"]
        );
        let failed = execution(&whole, car, 0, 2);
        assert_eq!(failed["train"], missed);
        assert_eq!(failed["status"], "missed");
        assert!(failed["departure_event"].is_null() && failed["arrival_event"].is_null());
        let moved = execution(&whole, car, 1, 0);
        assert_eq!(moved["activated_ms"], delivered);
        assert_eq!(moved["train"], rescue);
        assert_eq!(moved["status"], "arrived");
        assert!(moved["departure_event"]["t"].as_i64().unwrap() > delivered);
        let arrival = arrivals.iter().find(|row| row["car"] == car).unwrap();
        assert_eq!(arrival["committed_by"], moved["arrival_event"]);
        assert_eq!(arrival["promise"], active(&whole, car)["promise"]);
        assert_eq!(transfers(&whole, car, inbound, "set_out"), 1);
        assert_eq!(transfers(&whole, car, missed, "pick_up"), 0);
        assert_eq!(transfers(&whole, car, rescue, "pick_up"), 1);
        assert_eq!(location(&whole, car), &json!({"train":rescue}));
    }
    assert!(junction.next().is_none());

    let delivered = 36_192_240;
    for until in [delivered - 1, delivered] {
        let file = path("overlap-checkpoint");
        let paused = run(&scenario, until, &["--checkpoint", file.to_str().unwrap()]);
        no_future_facts(&paused, until);
        let received = until == delivered;
        let prefix = unique_reports(&paused);
        assert_eq!(prefix, &deliveries[..8 + usize::from(received)]);
        assert_eq!(paused["pending_planning_events"], usize::from(!received));
        assert_eq!(active(&paused, "19")["revision"], usize::from(received));
        assert_eq!(
            execution(&paused, "19", 0, 2),
            execution(&whole, "19", 0, 2)
        );
        let resume = ["--resume", file.to_str().unwrap()];
        assert_eq!(run(&scenario, until, &resume), paused);
        assert_eq!(run(&scenario, DAY_END, &resume), whole);
    }
    eprintln!(
        "19 conserved cars, 3 Junction misses, 2 rescues on Mill 3, 1 overdue car, exact replay on both sides of car 19's delivery"
    );
}

#[test]
fn simultaneous_misses_compete_by_report_id_in_both_declaration_orders() {
    let mut scenario: Value = serde_json::from_str(OVERLAP).unwrap();
    // Car 6 finishes 251 s before car 7. Delay only its message so both
    // compete at the same time for the final unreserved place on Mill 2.
    let boardings = scenario["boardings"].as_array_mut().unwrap();
    let six = boardings.iter_mut().find(|r| r["car"] == 6).unwrap();
    six["report_lag_ms"] = json!(731_000);
    for label in ["original", "reversed"] {
        if label == "reversed" {
            scenario["boardings"].as_array_mut().unwrap().reverse();
        }
        // The scenario digest binds the original bytes. Each permutation
        // therefore has its own report ids and its own tie winner.
        let whole = run(&input(label, &scenario), DAY_END, &[]);
        let tied: Vec<_> = unique_reports(&whole)
            .iter()
            .filter(|row| row["delivered_ms"] == 33_118_242)
            .map(|row| row["car"].as_str().unwrap())
            .collect();
        assert!(tied == ["6", "7"] || tied == ["7", "6"], "{label} {tied:?}");
        assert_eq!(execution(&whole, tied[0], 1, 0)["train"], "10");
        assert_eq!(execution(&whole, tied[1], 1, 0)["train"], "11");
        eprintln!("{label} declarations, simultaneous delivery, Mill 2 then Mill 3 for {tied:?}");
    }
}
