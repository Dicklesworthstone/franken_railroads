//! Exercise complete crew calls, effective freight capacity and priority ordering.
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const FIXTURE: &str = include_str!("../../fixtures/shortline/crewed-freight.json");
fn scenario() -> Value {
    serde_json::from_str(FIXTURE).unwrap()
}
fn run(scenario: &Value, name: &str) -> Output {
    run_command("dispatch-crews", scenario, name)
}
fn run_command(command: &str, scenario: &Value, name: &str) -> Output {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("crew-dispatch-{name}-{}.json", std::process::id()));
    fs::write(&path, serde_json::to_vec(scenario).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([command, "--scenario"])
        .arg(path)
        .output()
        .unwrap()
}
fn report(scenario: &Value, name: &str) -> Value {
    let result = run(scenario, name);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).unwrap()
}
fn call<'a>(result: &'a Value, name: &str) -> &'a Value {
    result["crew_calls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["service"] == name)
        .unwrap()
}

#[test]
fn reserved_crews_and_expired_qualifications_reroute_freight_to_relief() {
    let mut s = scenario();
    let r = report(&s, "relief");
    assert_eq!(
        (r["staffed_runs"].as_u64(), r["unstaffed_runs"].as_u64()),
        (Some(2), Some(1))
    );
    let quarry = call(&r, "quarry-turn");
    assert_eq!(quarry["engineer"], "101");
    assert_eq!(quarry["conductor"], "102");
    let express = call(&r, "river-express");
    assert_eq!(express["status"], "unstaffed");
    let rejects = express["rejections"].as_array().unwrap();
    for (employee, reason) in [
        ("101", "reserved"),
        ("103", "expired_certificate"),
        ("105", "territory"),
    ] {
        assert!(
            rejects.iter().any(|r| r["employee"] == employee
                && r["role"] == "engineer"
                && r["reason"] == reason),
            "{rejects:?}"
        );
    }
    let relief = call(&r, "valley-relief");
    assert_eq!(relief["engineer"], "105");
    assert_eq!(relief["conductor"], "106");
    let rows = r["bookings"].as_array().unwrap();
    assert_eq!(rows[0]["status"], "booked");
    assert_eq!(rows[0]["legs"][0]["name"], "valley-relief");
    assert_eq!(rows[1]["status"], "crew_unavailable");
    assert_eq!(rows[1]["required_calls"][0]["service"], "river-express");
    assert_eq!(rows[2]["status"], "no_itinerary");
    let express_space = r["utilization"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["service"] == "river-express")
        .unwrap();
    assert_eq!(express_space["published_capacity_cars"], 2);
    assert_eq!(express_space["capacity_cars"], 0);
    assert_eq!(express_space["booked_cars"], 0);
    s["crew"]["employees"].as_array_mut().unwrap().reverse();
    s["freight"]["requests"].as_array_mut().unwrap().reverse();
    let reversed = report(&s, "relief");
    assert_eq!(r["crew_calls"], reversed["crew_calls"]);
    assert_eq!(r["utilization"], reversed["utilization"]);
    assert_eq!(r["bookings"], reversed["bookings"]);
}

#[test]
fn zero_published_slots_cannot_be_repaired_by_staffing_the_run() {
    let mut s = scenario();
    s["freight"]["capacities"][1]["cars"] = json!(0);
    let r = report(&s, "sold");
    assert_eq!(r["bookings"][1]["status"], "capacity_exhausted");
    assert_eq!(r["bookings"][1]["full_section"]["service"], "river-express");
}

#[test]
fn dated_service_carrier_selects_only_its_authorized_crew_board() {
    let mut s = scenario();
    for service in s["freight"]["timetable"]["services"]
        .as_array_mut()
        .unwrap()
    {
        service["carrier"] = json!(2);
    }
    let held = report(&s, "foreign-board");
    assert_eq!(held["staffed_runs"], 0);
    for row in held["crew_calls"].as_array().unwrap() {
        assert_eq!(row["operating_carrier"], 2);
        assert!(
            row["rejections"]
                .as_array()
                .unwrap()
                .iter()
                .any(|rejection| {
                    rejection["reason"] == "operating_carrier"
                        && rejection["detail"]["operating_carrier"] == 2
                })
        );
    }
    for employee in s["crew"]["employees"].as_array_mut().unwrap() {
        employee["operating_carriers"] = json!([2]);
    }
    let admitted = report(&s, "tenant-board");
    assert_eq!(admitted["staffed_runs"], 2);
    assert_eq!(call(&admitted, "quarry-turn")["engineer"], "101");
    assert_eq!(call(&admitted, "valley-relief")["conductor"], "106");
    eprintln!(
        "dated service carrier refuses the foreign board and admits the same named employees only with explicit operator authorization"
    );
}

#[test]
fn curtailed_rest_or_incomplete_credentials_cannot_staff_an_entire_train() {
    let mut s = scenario();
    s["crew"]["employees"][4]["rest_windows"] = json!([]);
    let r = report(&s, "history");
    assert_eq!(call(&r, "valley-relief")["status"], "unstaffed");
    assert_eq!(r["booked"], 0);
    assert_eq!(r["bookings"][0]["status"], "crew_unavailable");
    s["crew"]["employees"][4]["rest_windows"] = json!([{"start":0,"end":86_400_000}]);
    s["crew"]["employees"][4]["territories"][0]["valid"]["end"] = json!(45_000_001);
    let r = report(&s, "tail");
    // Territory qualification must cover final securement and handover as well as the last revenue call.
    assert_eq!(call(&r, "valley-relief")["status"], "unstaffed");
    assert_eq!(r["booked"], 0);
}

#[test]
fn unknown_or_missing_call_evidence_is_an_input_error() {
    let mut s = scenario();
    s["calls"].as_object_mut().unwrap().remove("river-express");
    let output = run(&s, "missing");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing crew call"));
}

#[test]
fn rolling_work_history_blocks_the_only_qualified_relief_engineer() {
    let mut s = scenario();
    s["crew"]["employees"][3]["history"] = json!({
        "basis":"declared_rested","from_ms":-23_400_000,"through_ms":27_000_000,
        "records":[{"from":-23_400_000,"to":1_200_000,"activity":"operating"},
                   {"from":1_200_000,"to":1_800_000,"activity":"securement"},
                   {"from":1_800_000,"to":10_800_000,"activity":"rest"},
                   {"from":10_800_000,"to":26_400_000,"activity":"operating"},
                   {"from":26_400_000,"to":27_000_000,"activity":"securement"}]
    });
    let r = report(&s, "rolling");
    let relief = call(&r, "valley-relief");
    let rejected = relief["rejections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["employee"] == "105" && v["role"] == "engineer")
        .unwrap();
    assert_eq!(rejected["reason"], "hos");
    assert_eq!(
        rejected["detail"]["fault"]["limit_exceeded"]["clause"],
        "rolling_duty"
    );
    assert_eq!(r["booked"], 0);
}

#[test]
fn malformed_regime_is_input_error_even_without_eligible_candidates() {
    let mut s = scenario();
    s["crew"]["employees"] = json!([]);
    s["crew"]["regimes"][0]["rolling"]["max_duty_ms"] = json!(0);
    let out = run(&s, "invalid-regime");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("invalid crew regime"));
}

#[test]
fn call_binds_terminal_to_terminal_even_if_the_freight_only_uses_middle_stops() {
    let mut s = scenario();
    let table = &mut s["freight"]["timetable"];
    table["services"].as_array_mut().unwrap().pop();
    table["trains"] = json!([{
        "name":"valley-relief","symbol":120,"section":0,"carrier":1,
        "stops":[{"yard":8,"arrive_ms":37_800_000,"depart_ms":37_800_000},
                 {"yard":1,"arrive_ms":39_300_000,"depart_ms":39_600_000},
                 {"yard":3,"arrive_ms":45_000_000,"depart_ms":45_300_000},
                 {"yard":7,"arrive_ms":46_800_000,"depart_ms":47_100_000}],
        "blocks":[{"name":"mill-freight","block":120,"board_at_stop":1,"set_out_at_stop":2,"cutoff_ms":39_000_000}]
    }]);
    let r = report(&s, "whole-train");
    let denied = call(&r, "valley-relief");
    assert_eq!(denied["status"], "unstaffed");
    assert_eq!(denied["from"], 8);
    assert_eq!(denied["to"], 7);
    assert_eq!(denied["release_ms"], 48_000_000);
    assert_eq!(r["booked"], 0);
    let rejection = denied["rejections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["employee"] == "105" && v["role"] == "engineer")
        .unwrap();
    assert_eq!(rejection["reason"], "wrong_terminal");
}

#[test]
fn adding_a_complete_relief_pair_restores_the_faster_run_at_its_published_capacity() {
    let mut s = scenario();
    let employees = s["crew"]["employees"].as_array_mut().unwrap();
    for (i, serial) in [(0, 201), (1, 202)] {
        let mut spare = employees[i].clone();
        spare["employee"] = json!(serial);
        spare["board_rank"] = json!(serial);
        employees.push(spare);
    }
    let r = report(&s, "restaffed");
    assert_eq!(r["unstaffed_runs"], 0);
    assert_eq!(call(&r, "river-express")["engineer"], "201");
    assert_eq!(call(&r, "river-express")["conductor"], "202");
    for booking in r["bookings"].as_array().unwrap().iter().take(2) {
        assert_eq!(booking["legs"][0]["name"], "river-express");
        assert_eq!(booking["delivery_ms"], 39_600_000);
    }
}

#[test]
fn ordinary_freight_command_honors_the_same_crew_calls_and_bookings() {
    let fixture = scenario();
    let crew_report = report(&fixture, "explicit-crew");
    let mut freight = fixture["freight"].clone();
    freight["staffing"] = json!({ "crew": fixture["crew"], "calls": fixture["calls"] });
    let result = run_command("dispatch-freight", &freight, "normal-staffing");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let normal: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(normal["schema"], "frr.crewed-freight/v1");
    assert_eq!(normal["crew_calls"], crew_report["crew_calls"]);
    assert_eq!(normal["utilization"], crew_report["utilization"]);
    let bookings = normal["bookings"].as_array().unwrap();
    assert_eq!(bookings[0]["status"], "booked");
    assert_eq!(bookings[0]["delivery_ms"], 45_000_000);
    assert_eq!(bookings[1]["status"], "crew_unavailable");
    assert_eq!(bookings[2]["status"], "no_itinerary");
    let mut ambiguous = fixture;
    ambiguous["freight"] = freight;
    let invalid = run(&ambiguous, "duplicated-staffing");
    assert_eq!(invalid.status.code(), Some(2));
}
