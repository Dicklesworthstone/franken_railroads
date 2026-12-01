//! Exercise repeated dispatch and report-driven recovery through the real CLI.
use serde_json::{Value, json};
use std::{fs, path::Path, process::{Command, Output}};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/missed-connection.json");

fn run(input: &Value, name: &str) -> Output {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("recovery-{name}-{}.json", std::process::id()));
    fs::write(&path, serde_json::to_vec(input).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["recover-freight", "--scenario"]).arg(path).output().unwrap()
}

fn report(input: &Value, name: &str) -> Value {
    let output = run(input, name);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn active(value: &Value, car: &str) -> Value {
    value["active"].as_array().unwrap().iter()
        .find(|row| row["car"] == car).unwrap().clone()
}

fn usage(value: &Value, service: &str) -> u64 {
    value["utilization"].as_array().unwrap().iter()
        .find(|row| row["service"] == service).unwrap()["booked_cars"].as_u64().unwrap()
}

#[test]
fn recovery_scenario_preserves_reservations_reports_and_promises() {
    let scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    let result = report(&scenario, "complete");
    assert_eq!(result["replacements"], 1, "one delivered miss replaces one itinerary");
    assert_eq!(result["repeated_reports"], 1, "redelivery must be idempotent");
    assert_eq!(result["refused_reports"], 1, "a distinct stale attempt must not replace again");
    assert_eq!(result["active"].as_array().unwrap().len(), 2);
    assert_eq!(result["history"].as_array().unwrap().len(), 1);
    let recovered = active(&result, "20");
    assert_eq!(recovered["revision"], 1);
    assert_eq!(recovered["shipment"], "7");
    assert_eq!(recovered["promise"], "4");
    assert_eq!(recovered["promised_delivery_ms"], 34_800_000);
    assert_eq!(recovered["planned_delivery_ms"], 38_400_000);
    assert_eq!(recovered["predicted_lateness_ms"], "3600000");
    assert_eq!(recovered["legs"][0]["name"], "junction-recovery");
    assert_eq!(result["history"][0]["revision"], 0);
    assert_eq!(result["history"][0]["planned_delivery_ms"], 34_800_000);
    assert_ne!(result["history"][0]["evidence_cut"], recovered["evidence_cut"]);
    assert_eq!(usage(&result, "mill-local"), 1, "the traversed prefix stays occupied");
    assert_eq!(usage(&result, "junction-express"), 0, "only the missed suffix is released");
    assert_eq!(usage(&result, "junction-recovery"), 2, "the intervening batch retains its place");
    assert!(result["events"].as_array().unwrap().iter().any(|event|
        event["kind"] == "release_batch"
            && event["bookings"][0]["car"] == "22"
            && event["bookings"][0]["status"] == "capacity_exhausted"));
    let replacement = result["events"].as_array().unwrap().iter()
        .find(|event| event["status"] == "replaced").unwrap();
    assert_eq!(replacement["at_ms"], 31_200_000);
    assert_eq!(replacement["opening_handoff"]["interchange"], 15);
    assert_eq!(replacement["opening_handoff"]["from_carrier"], 101);
    assert_eq!(replacement["opening_handoff"]["to_carrier"], 202);

    let mut paused = scenario.clone();
    paused["until_ms"] = json!(31_140_000);
    let before_delivery = report(&paused, "before-report");
    assert_eq!(before_delivery["replacements"], 0, "observed truth must wait for report delivery");
    assert_eq!(active(&before_delivery, "20")["revision"], 0);
    assert!(before_delivery["history"].as_array().unwrap().is_empty());
    assert_eq!(usage(&before_delivery, "junction-express"), 1);
    assert_eq!(usage(&before_delivery, "junction-recovery"), 1);

    let mut full = scenario.clone();
    full["capacities"][2]["cars"] = json!(1);
    let no_room = report(&full, "full");
    assert_eq!(no_room["replacements"], 0);
    assert_eq!(active(&no_room, "20")["revision"], 0);
    assert!(no_room["history"].as_array().unwrap().is_empty());
    assert_eq!(usage(&no_room, "junction-express"), 1, "failed recovery is atomic");
    assert_eq!(usage(&no_room, "junction-recovery"), 1);
    assert!(no_room["events"].as_array().unwrap().iter().any(|event|
        event["status"] == "unchanged" && event["reason"]["status"] == "capacity_exhausted"));

    let mut no_handoff = scenario.clone();
    no_handoff["timetable"]["connections"][1]["handoff"] = Value::Null;
    let refused_handoff = report(&no_handoff, "handoff");
    assert_eq!(refused_handoff["replacements"], 0, "rebasing origin must not erase prior custody");
    assert_eq!(active(&refused_handoff, "20")["revision"], 0);
    assert_eq!(usage(&refused_handoff, "junction-express"), 1);

    let mut reversed = scenario.clone();
    reversed["batches"].as_array_mut().unwrap().reverse();
    reversed["reports"].as_array_mut().unwrap().reverse();
    let reordered = report(&reversed, "order");
    assert_eq!(result["utilization"], reordered["utilization"]);
    // Input cuts intentionally bind the complete scenario bytes, including
    // its serialization. Compare operational state without digest claims.
    for value in [&result, &reordered] {
        assert_eq!(active(value, "20")["revision"], 1);
        assert_eq!(active(value, "20")["legs"], recovered["legs"]);
        assert_eq!(active(value, "21")["planned_delivery_ms"], 38_400_000);
    }
}

#[test]
fn conflicting_promises_and_reversed_report_chronology_are_input_errors() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    scenario["batches"][1]["requests"][0]["release"]["promise"] = json!(4);
    let output = run(&scenario, "promise");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("conflicting shipment or deadline"));
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    scenario["reports"][0]["observed_ms"] = json!(32_000_000);
    let output = run(&scenario, "chronology");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("reversed chronology"));
}
