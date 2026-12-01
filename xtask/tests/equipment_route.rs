use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/equipment-routes.json");

fn run(input: &Value, name: &str) -> Output {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("equipment-{name}-{}.json", std::process::id()));
    fs::write(&path, serde_json::to_vec(input).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["check-equipment-route", "--scenario"])
        .arg(path)
        .output()
        .unwrap()
}
fn report(output: Output, code: i32) -> Value {
    assert_eq!(
        output.status.code(),
        Some(code),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn same_ordered_cars_fit_the_bypass_but_not_the_canopy() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    let first = report(run(&scenario, "clearance"), 0);
    assert_eq!(first["admitted"], 1);
    let canopy = &first["routes"][0];
    assert_eq!(canopy["status"], "refused");
    assert_eq!(canopy["refusal_code"], "RC-410");
    assert_eq!(canopy["issue"]["reason"], "clearance_exceeded");
    assert_eq!(canopy["issue"]["span"]["name"], "Old canopy");
    assert_eq!(canopy["issue"]["vehicle"]["consist_index"], 1);
    assert_eq!(canopy["issue"]["vehicle"]["car"], "102");
    assert_eq!(first["routes"][1]["status"], "admitted");
    assert_eq!(
        first["routes"][1]["spans"][1]["conditions"],
        json!([{"speed_limit_mm_s":8000}])
    );
    scenario["cars"][1]["lading_revision"] = json!(2);
    scenario["cars"][1]["loaded_outline_mm"][2][1] = json!(4100);
    scenario["cars"][1]["loaded_outline_mm"][3][1] = json!(4100);
    let lowered = report(run(&scenario, "clearance"), 0);
    assert_eq!(lowered["admitted"], 2);
    assert_ne!(lowered["consist"]["digest"], first["consist"]["digest"]);
}

#[test]
fn late_occupation_closure_speed_and_missing_profile_have_distinct_outcomes() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    scenario["routes"][1]["passages"][1]["occupied_ms"] = json!([500000, 600000]);
    let boundary = report(run(&scenario, "dated"), 0);
    assert_eq!(boundary["routes"][1]["status"], "admitted");
    scenario["routes"][1]["passages"][1]["occupied_ms"] = json!([500000, 600001]);
    let closed = report(run(&scenario, "dated"), 3);
    assert_eq!(closed["routes"][1]["issue"]["reason"], "closed");
    scenario["routes"][1]["passages"][1]["occupied_ms"] = json!([160000, 240000]);
    scenario["routes"][1]["passages"][1]["speed_mm_s"] = json!(8500);
    let fast = report(run(&scenario, "dated"), 3);
    assert_eq!(fast["routes"][1]["issue"]["reason"], "speed_limit");
    assert_eq!(fast["routes"][1]["issue"]["maximum_mm_s"], 8000);
    scenario["spans"][2]["clearance"] = Value::Null;
    let unknown = report(run(&scenario, "dated"), 3);
    assert_eq!(unknown["routes"][1]["status"], "insufficient");
    assert_eq!(unknown["routes"][1]["refusal_code"], "RC-410");
    assert_eq!(unknown["routes"][1]["issue"]["reason"], "clearance_unknown");
}

#[test]
fn disconnected_candidates_are_invalid_input() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    scenario["routes"][0]["passages"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    let result = run(&scenario, "invalid");
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("does not start at node 10"));
}

#[test]
fn above_normal_rating_keeps_its_span_specific_condition() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    scenario["spans"][2]["rating"]["car_rows"][0]["normal_gross_kg"] = json!(65_000);
    scenario["spans"][2]["rating"]["above_normal"] = json!([{"special_movement":9}]);
    // The same condition on the approach cannot satisfy the bypass span.
    scenario["routes"][1]["passages"][0]["granted_special_movements"] = json!([9]);
    let blocked = report(run(&scenario, "normal"), 3);
    assert_eq!(
        blocked["routes"][1]["issue"]["reason"],
        "missing_special_movement"
    );
    assert_eq!(blocked["routes"][1]["issue"]["span"]["name"], "Bypass");
    scenario["routes"][1]["passages"][1]["granted_special_movements"] = json!([9]);
    let permitted = report(run(&scenario, "normal"), 0);
    assert_eq!(permitted["routes"][1]["status"], "admitted");
    let conditions = permitted["routes"][1]["spans"][1]["conditions"]
        .as_array()
        .unwrap();
    assert!(conditions.contains(&json!({"special_movement":9})));
}
