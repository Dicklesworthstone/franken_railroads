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

const MULTISTOP: &[u8] = include_bytes!("../../fixtures/shortline/multistop-freight.json");

#[test]
fn two_cars_share_one_train_slot_on_disjoint_physical_sections() {
    let mut scenario: Value = serde_json::from_slice(MULTISTOP).unwrap();
    let first = report(run(&scenario, "multistop"));
    assert_eq!(first["booked"], 2);
    assert_eq!(first["bookings"][0]["legs"][0]["board_at_stop"], 1);
    assert_eq!(first["bookings"][1]["full_section"]["from_stop"], 1);
    assert_eq!(first["bookings"][2]["legs"][0]["set_out_at_stop"], 1);
    // The car is available at arrival, before the train departs the junction.
    assert_eq!(first["bookings"][2]["delivery_ms"], 30_600_000);
    assert_eq!(first["utilization"].as_array().unwrap().len(), 2);
    assert!(
        first["utilization"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["booked_cars"] == 1)
    );
    scenario["capacities"]
        .as_array_mut()
        .unwrap()
        .push(json!({"service":"valley-local","from_stop":1,"cars":2}));
    let expanded = report(run(&scenario, "multistop"));
    assert_eq!(expanded["bookings"][1]["legs"][0]["name"], "mill-through");
    assert_eq!(expanded["bookings"][2]["full_section"]["from_stop"], 0);
    assert_eq!(expanded["utilization"][1]["booked_cars"], 2);
}

#[test]
fn dated_section_override_and_junction_connection_use_real_set_out_arrival() {
    let mut scenario: Value = serde_json::from_slice(MULTISTOP).unwrap();
    scenario["timetable"]["services"] = json!([{"name":"spur","symbol":22,"section":1,"carrier":101,
        "block":43,"from":2,"to":4,"cutoff_ms":30_850_000,"depart_ms":31_000_000,"arrive_ms":32_000_000}]);
    scenario["timetable"]["connections"] =
        json!([{"inbound":"mill-junction","outbound":"spur","standard_ms":60_000}]);
    scenario["timetable"]["weekly"] =
        json!({"start_ms":0,"end_ms":172_800_000,"service_days":{"valley-local":3,"spur":3}});
    scenario["capacities"].as_array_mut().unwrap().extend([
        json!({"service":"valley-local","service_day":0,"from_stop":0,"cars":0}),
        json!({"service":"spur","cars":1}),
    ]);
    scenario["requests"] = json!([scenario["requests"][1].clone()]);
    scenario["requests"][0]["release"]["destination"] = json!(4);
    let result = report(run(&scenario, "multistop-connection"));
    let trip = &result["bookings"][0];
    assert_eq!(trip["legs"][0]["name"], "mill-junction");
    assert_eq!(trip["legs"][1]["name"], "spur");
    assert_eq!(trip["delivery_ms"], 86_400_000 + 32_000_000);
    assert_eq!(trip["legs"][0]["run"]["service_day"], 1);
    assert_eq!(result["utilization"].as_array().unwrap().len(), 6);
}

#[test]
fn ambiguous_block_cutoffs_and_nonexistent_physical_sections_fail_closed() {
    let mut scenario: Value = serde_json::from_slice(MULTISTOP).unwrap();
    scenario["timetable"]["trains"][0]["blocks"][1]["cutoff_ms"] = json!(28_100_000);
    let out = run(&scenario, "bad-calls");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("conflicting cutoffs"));
    let mut scenario: Value = serde_json::from_slice(MULTISTOP).unwrap();
    scenario["capacities"][0]["from_stop"] = json!(2);
    let out = run(&scenario, "bad-calls");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("absent section"));
}

#[test]
fn equally_timed_setouts_keep_the_proposal_id_but_have_distinct_checked_paths() {
    let mut scenario: Value = serde_json::from_slice(MULTISTOP).unwrap();
    let train = &mut scenario["timetable"]["trains"][0];
    // Distinct calls at the same tick. Both alternatives board block 41
    // at stop 0. All fields of the legacy proposal are therefore identical.
    train["stops"][1]["depart_ms"] = train["stops"][1]["arrive_ms"].clone();
    train["stops"][2]["arrive_ms"] = train["stops"][1]["arrive_ms"].clone();
    train["blocks"][2]["cutoff_ms"] = json!(30_599_000);
    scenario["requests"] = json!([scenario["requests"][1].clone()]);
    scenario["requests"][0]["release"]["destination"] = json!(2);
    let near = report(run(&scenario, "setout-path"));
    scenario["requests"][0]["release"]["destination"] = json!(3);
    let far = report(run(&scenario, "setout-path"));

    let near = &near["bookings"][0];
    let far = &far["bookings"][0];
    assert_eq!(near["legs"][0]["set_out_at_stop"], 1);
    assert_eq!(far["legs"][0]["set_out_at_stop"], 2);
    assert_eq!(near["delivery_ms"], far["delivery_ms"]);
    assert_eq!(
        near["itinerary_digest"],
        "f4c797417cda0cbaf6af0c1a0c4e47dbb951dd2ae6327eb85851cab04722dfd7"
    );
    assert_eq!(near["itinerary_digest"], far["itinerary_digest"]);
    assert_ne!(near["checked_path_digest"], far["checked_path_digest"]);
}

#[test]
fn a_dated_annulment_removes_every_block_and_extra_restores_the_connection() {
    let mut scenario: Value = serde_json::from_slice(MULTISTOP).unwrap();
    scenario["requests"] = json!([scenario["requests"][1].clone()]);
    scenario["timetable"]["weekly"] = json!({"start_ms":0,"end_ms":8*86_400_000,"service_days":{"valley-local":1},
        "exceptions":[{"service":"valley-local","service_day":0,"change":"annul"},{"service":"valley-local","service_day":2,"change":"extra"}]});
    let moved = report(run(&scenario, "changed-roster"));
    assert_eq!(moved["bookings"][0]["legs"][0]["run"]["service_day"], 2);
    assert_eq!(
        moved["bookings"][0]["delivery_ms"],
        2 * 86_400_000 + 33_000_000
    );
    assert!(
        moved["utilization"]
            .as_array()
            .unwrap()
            .iter()
            .all(|u| u["run"]["service_day"] != 0)
    );
    scenario["timetable"]["weekly"]["exceptions"][1]["service_day"] = json!(7);
    let out = run(&scenario, "changed-roster");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("UnchangedServiceDay"));
}
