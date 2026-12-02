//! Follow one released car through the real scenario adapter, planner and checker.
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const INPUT: &[u8] = include_bytes!("../../fixtures/shortline/connecting-freight.json");

fn run(name: &str, input: &Value) -> Output {
    let path =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}.json", std::process::id()));
    fs::write(&path, serde_json::to_vec(input).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["plan-trip", "--scenario"])
        .arg(path)
        .output()
        .unwrap()
}

fn report(output: Output, status: i32) -> Value {
    assert_eq!(
        output.status.code(),
        Some(status),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn transfer_or_later_direct_is_selected_by_the_actual_cutoff() {
    let mut scenario: Value = serde_json::from_slice(INPUT).unwrap();
    let initial = report(run("trip-choice", &scenario), 0);
    assert_eq!(initial["status"], "planned");
    assert!(
        initial["checked_path_digest"]
            .as_str()
            .is_some_and(|digest| digest.len() == 64)
    );
    assert_ne!(initial["checked_path_digest"], initial["itinerary_digest"]);
    assert_eq!(initial["planned_delivery_ms"], 34_800_000);
    assert_eq!(initial["legs"][0]["name"], "mill-local");
    assert_eq!(initial["legs"][0]["handoff"], 15);
    assert_eq!(initial["legs"][1]["name"], "junction-express");
    assert_eq!(initial["legs"][1]["block"], 52);
    assert_eq!(initial["legs"][1]["cutoff_ms"], 30_000_000);
    assert_eq!(report(run("trip-choice", &scenario), 0), initial);

    // The handoff becomes eligible exactly at close; no same-tick ordering
    // evidence is present in this scenario. The direct run still works.
    scenario["timetable"]["connections"][0]["handoff"]["eligible_ms"] = json!(30_000_000);
    let direct = report(run("trip-choice", &scenario), 0);
    assert_eq!(direct["legs"].as_array().unwrap().len(), 1);
    assert_eq!(direct["legs"][0]["name"], "mill-direct");
    assert_eq!(direct["planned_delivery_ms"], 36_600_000);
    assert_ne!(direct["input_digest"], initial["input_digest"]);
    assert_ne!(direct["itinerary_digest"], initial["itinerary_digest"]);

    scenario["timetable"]["services"]
        .as_array_mut()
        .unwrap()
        .pop();
    let missed = report(run("trip-choice", &scenario), 3);
    assert_eq!(missed["status"], "no_itinerary");
    assert_eq!(missed["first_gap"]["reason"], "missed_boarding");
    assert_eq!(missed["first_gap"]["cutoff_ms"], 30_000_000);

    scenario["timetable"]["connections"][0]["handoff"] = Value::Null;
    let blocked = report(run("trip-choice", &scenario), 3);
    assert_eq!(blocked["first_gap"]["reason"], "missing_handoff");
    assert_eq!(blocked["reachable_movements"], 1);
    assert!(blocked.get("itinerary_digest").is_none());
    assert!(blocked.get("checked_path_digest").is_none());
}

#[test]
fn invalid_service_and_typo_are_input_errors() {
    let mut scenario: Value = serde_json::from_slice(INPUT).unwrap();
    scenario["timetable"]["connections"][0]["inbound"] = json!("unlisted-service");
    let output = run("trip-bad", &scenario);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown service"));
    scenario["timetable"]["services"][0]["arrive_ms"] = json!(0);
    let output = run("trip-bad", &scenario);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("departure <= arrival"));
}

#[test]
fn dates_do_not_alias_across_the_week_boundary() {
    let mut scenario: Value = serde_json::from_slice(INPUT).unwrap();
    scenario["timetable"]["connections"] = json!([]);
    scenario["timetable"]["services"] = json!([{
        "name":"sunday-overnight", "symbol":12, "section":1, "carrier":101, "block":33, "from":1, "to":3,
        "cutoff_ms":604_200_000, "depart_ms":604_500_000, "arrive_ms":605_400_000
    }]);
    let overnight = report(run("trip-week", &scenario), 0);
    assert_eq!(overnight["planned_delivery_ms"], 605_400_000);
    assert_eq!(overnight["legs"][0]["run"]["service_day"], 6);
    scenario["timetable"]["services"][0]["arrive_ms"] = json!(605_400_000 + 604_800_000);
    assert_eq!(run("trip-week", &scenario).status.code(), Some(2));
}

const WEEKDAY_INPUT: &[u8] = include_bytes!("../../fixtures/shortline/weekday-freight.json");

#[test]
fn weekly_release_after_friday_cutoff_finds_monday_connection() {
    let mut scenario: Value = serde_json::from_slice(WEEKDAY_INPUT).unwrap();
    let day = 86_400_000;
    let result = report(run("trip-weekly", &scenario), 0);
    assert_eq!(result["legs"][0]["run"]["service_day"], 7);
    assert_eq!(result["legs"][0]["name"], "mill-local");
    assert_eq!(result["legs"][0]["handoff"], 15);
    assert_eq!(result["legs"][1]["run"]["service_day"], 7);
    assert_eq!(result["planned_delivery_ms"], 7 * day + 34_800_000);

    // An equality at the *repeated* interchange blocks boarding on day 7.
    // Treating the example's Monday eligibility as an absolute tick lets it pass.
    scenario["timetable"]["connections"][0]["handoff"]["eligible_ms"] = json!(30_000_000);
    let direct = report(run("trip-weekly", &scenario), 0);
    assert_eq!(direct["legs"][0]["name"], "mill-direct");
    assert_eq!(direct["planned_delivery_ms"], 7 * day + 36_600_000);
}

#[test]
fn weekly_connection_preserves_example_operating_date_displacement() {
    let mut scenario: Value = serde_json::from_slice(INPUT).unwrap();
    let day = 86_400_000;
    scenario["timetable"]["services"]
        .as_array_mut()
        .unwrap()
        .pop();
    let express = &mut scenario["timetable"]["services"][1];
    for field in ["cutoff_ms", "depart_ms", "arrive_ms"] {
        express[field] = json!(express[field].as_i64().unwrap() + day);
    }
    scenario["timetable"]["weekly"] = json!({
        "start_ms": 0, "end_ms": 9 * day,
        "service_days": {"mill-local":1, "junction-express":3}
    });
    scenario["release"]["ready_ms"] = json!(7 * day);
    let trip = report(run("trip-pair", &scenario), 0);
    // The express also operates Monday. Only Tuesday has a declared transfer.
    assert_eq!(trip["legs"][0]["run"]["service_day"], 7);
    assert_eq!(trip["legs"][1]["run"]["service_day"], 8);
    assert_eq!(trip["planned_delivery_ms"], 8 * day + 34_800_000);
}

#[test]
fn weekly_mask_typos_and_incomplete_rosters_fail_explicitly() {
    let mut scenario: Value = serde_json::from_slice(WEEKDAY_INPUT).unwrap();
    let mask = &mut scenario["timetable"]["weekly"]["service_days"];
    mask["mill-direct"] = json!(128);
    assert_eq!(run("trip-weekly-invalid", &scenario).status.code(), Some(2));
    scenario["timetable"]["weekly"]["service_days"]
        .as_object_mut()
        .unwrap()
        .remove("mill-direct");
    assert_eq!(run("trip-weekly-invalid", &scenario).status.code(), Some(2));
    scenario["timetable"]["weekly"]["service_days"]["mill-express"] = json!(31);
    assert_eq!(run("trip-weekly-invalid", &scenario).status.code(), Some(2));
}

#[test]
fn weekly_failure_reports_the_handoff_after_the_car_reaches_the_junction() {
    let mut scenario: Value = serde_json::from_slice(WEEKDAY_INPUT).unwrap();
    scenario["timetable"]["services"]
        .as_array_mut()
        .unwrap()
        .pop();
    scenario["timetable"]["weekly"]["service_days"]
        .as_object_mut()
        .unwrap()
        .remove("mill-direct");
    scenario["timetable"]["connections"][0]["handoff"] = Value::Null;
    let gap = report(run("trip-stranded", &scenario), 3);
    assert_eq!(gap["reachable_movements"], 1);
    assert_eq!(gap["first_gap"]["reason"], "missing_handoff");
    assert_eq!(gap["first_gap"]["inbound"]["service_day"], 7);
    assert_eq!(gap["first_gap"]["outbound"]["symbol"], 11);
}
