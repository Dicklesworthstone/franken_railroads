use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/dispatch-freight.json");

fn run(scenario: &Value, name: &str) -> Output {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("dispatch-{name}-{}.json", std::process::id()));
    fs::write(&path, serde_json::to_vec(scenario).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["dispatch-freight", "--scenario"])
        .arg(path)
        .output()
        .unwrap()
}

fn report(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn priority_booking_reroutes_without_spending_slots_on_declined_releases() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    let first = report(run(&scenario, "priority"));
    assert_eq!(first["requested"], 5);
    assert_eq!(first["booked"], 3);
    assert_eq!(first["unserved"], 2);
    let bookings = first["bookings"].as_array().unwrap();
    assert_eq!(bookings[0]["car"], "21");
    assert_eq!(bookings[0]["legs"][0]["name"], "mill-local");
    assert_eq!(bookings[0]["legs"][0]["handoff"], 15);
    assert_eq!(bookings[0]["legs"][1]["name"], "junction-express");
    assert_eq!(bookings[0]["delivery_ms"], 34_800_000);
    assert_eq!(bookings[1]["car"], "22");
    assert_eq!(bookings[1]["shipment"], bookings[0]["shipment"]);
    assert_eq!(bookings[1]["legs"][0]["name"], "mill-direct");
    assert_eq!(bookings[1]["delivery_ms"], 36_600_000);
    assert_eq!(bookings[2]["car"], "23");
    assert_eq!(bookings[2]["status"], "capacity_exhausted");
    assert_eq!(bookings[2]["full_section"]["service"], "junction-express");
    assert_eq!(bookings[3]["car"], "25");
    assert_eq!(bookings[3]["legs"][0]["name"], "mill-local");
    assert_eq!(bookings[4]["car"], "24");
    assert_eq!(bookings[4]["status"], "no_itinerary");
    assert_eq!(bookings[4]["first_gap"]["reason"], "missing_connection");
    for (usage, count) in first["utilization"]
        .as_array()
        .unwrap()
        .iter()
        .zip([2, 1, 1])
    {
        assert_eq!(usage["booked_cars"], count);
        assert_eq!(usage["available_cars"], 0);
    }
    scenario["requests"].as_array_mut().unwrap().reverse();
    let reversed = report(run(&scenario, "priority"));
    assert_eq!(first["bookings"], reversed["bookings"]);
    assert_eq!(first["utilization"], reversed["utilization"]);
}

#[test]
fn next_operating_day_has_its_own_capacity_and_pinned_handoff() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    scenario["requests"] = json!([scenario["requests"][2].clone()]);
    scenario["timetable"]["weekly"] = json!({
        "start_ms":0,"end_ms":172_800_000,
        "service_days":{"mill-local":3,"junction-express":3,"mill-direct":3}
    });
    scenario["capacities"] = json!([
        {"service":"mill-local","cars":1},{"service":"junction-express","cars":1},
        {"service":"mill-direct","cars":0},{"service":"junction-express","service_day":0,"cars":0}
    ]);
    let result = report(run(&scenario, "dated"));
    let trip = &result["bookings"][0];
    assert_eq!(trip["status"], "booked");
    assert_eq!(trip["legs"][0]["run"]["service_day"], 1);
    assert_eq!(trip["legs"][1]["run"]["service_day"], 1);
    assert_eq!(trip["delivery_ms"], 34_800_000 + 86_400_000);
    let rows = result["utilization"].as_array().unwrap();
    assert_eq!(rows.len(), 6);
    assert_eq!(rows.iter().filter(|r| r["booked_cars"] == 1).count(), 2);
    assert!(
        rows.iter()
            .filter(|r| r["run"]["service_day"] == 0)
            .all(|r| r["booked_cars"] == 0)
    );
    scenario["timetable"]["connections"][0]["handoff"] = Value::Null;
    let blocked = report(run(&scenario, "dated"));
    // The unchecked carrier change stays unavailable. The direct trip still
    // exists on the timetable, but neither day's direct service has space.
    assert_eq!(blocked["booked"], 0);
    assert_eq!(
        blocked["bookings"][0]["full_section"]["service"],
        "mill-direct"
    );
}

#[test]
fn duplicate_car_missing_capacity_and_absent_override_are_input_errors() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    let mut duplicate = scenario.clone();
    let request = duplicate["requests"][0].clone();
    duplicate["requests"].as_array_mut().unwrap().push(request);
    let result = run(&duplicate, "invalid");
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("DuplicateCar"));
    let mut missing = scenario.clone();
    missing["capacities"].as_array_mut().unwrap().pop();
    let result = run(&missing, "invalid");
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("missing capacity"));
    scenario["capacities"]
        .as_array_mut()
        .unwrap()
        .push(json!({"service":"mill-local","service_day":2,"cars":0}));
    let result = run(&scenario, "invalid");
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("absent occurrence"));
}
