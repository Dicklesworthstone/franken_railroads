use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/empty-car-orders.json");
fn run(scenario: &Value, case: &str) -> Output {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("empty-{case}-{}.json", std::process::id()));
    fs::write(&path, serde_json::to_vec(scenario).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["distribute-empties", "--scenario"])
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
fn scarce_fleet_fills_the_higher_cost_order_within_slot_capacity() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    let first = report(run(&scenario, "scarce"));
    assert_eq!(first["total_cost_minor"], "2600");
    assert_eq!(
        first["cost_minor"],
        json!({"movement":"600","holding":"0","unfilled_orders":"2000"})
    );
    assert_eq!(
        first["cars"],
        json!({"initial":5,"closing":0,"requested":7,"delivered":5,"unfilled":2})
    );
    assert_eq!(first["movements"][0]["to"]["name"], "Grain elevator");
    assert_eq!(first["movements"][0]["cars"], 3);
    assert_eq!(first["movements"][1]["cars"], 2);
    assert_eq!(
        first["holds"],
        json!([{"yard":{"id":1, "name":"Interchange"},
        "intervals":[{"start_bucket":0,"end_bucket":1,"cars":2}]}])
    );
    assert_eq!(first["deliveries"][0]["bucket"], 1);
    assert_eq!(first["deliveries"][1]["bucket"], 2);
    assert_eq!(first["shortfalls"].as_array().unwrap().len(), 2);
    // The grain shortfall now costs less than moving a car.
    scenario["orders"][0]["penalty_minor_per_unfilled_car"] = json!(80);
    let alternate = report(run(&scenario, "scarce"));
    assert_eq!(alternate["total_cost_minor"], "770");
    assert_eq!(
        alternate["cars"],
        json!({"initial":5,"closing":2,"requested":7,"delivered":3,"unfilled":4})
    );
    assert_eq!(alternate["movements"].as_array().unwrap().len(), 1);
    assert_eq!(alternate["closing_stock"][0]["yard"]["name"], "Interchange");
    assert_ne!(alternate["model_digest"], first["model_digest"]);
    scenario["yards"][0]["holding_minor_per_car_bucket"] = json!(2);
    let holding = report(run(&scenario, "scarce"));
    assert_eq!(holding["cost_minor"]["holding"], "14");
    assert_eq!(holding["total_cost_minor"], "784");
}

#[test]
fn invalid_inputs_and_impossible_physical_stock_are_distinct() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    scenario["currency"] = json!("EUR");
    assert_eq!(run(&scenario, "invalid").status.code(), Some(2));
    scenario["currency"] = json!("CAD");
    scenario["moves"] = json!([]);
    scenario["yards"][0]["storage_capacity_cars"] = json!(0);
    let output = run(&scenario, "invalid");
    assert_eq!(
        output.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["status"], "infeasible");
    assert!(result.get("total_cost_minor").is_none());
}

const FLEET: &[u8] = include_bytes!("../../fixtures/shortline/shared-empty-moves.json");

#[test]
fn shared_length_and_mass_route_the_second_pool_onto_later_service() {
    let mut scenario: Value = serde_json::from_slice(FLEET).unwrap();
    let planned = report(run(&scenario, "shared-length"));
    assert_eq!(planned["total_cost_minor"], "450");
    assert_eq!(planned["shared_moves"][0]["length_mm"], 36_000);
    assert_eq!(planned["shared_moves"][0]["gross_kg"], 52_000);
    assert_eq!(planned["pools"][1]["deliveries"][1]["bucket"], 2);

    // Move 11 can now fit both boxcars by length, but the residual mass
    // after the hopper can carry only one. Input order changes nothing.
    scenario["shared_moves"][0]["capacity_mm"] = json!(52000);
    scenario["shared_moves"][0]["capacity_kg"] = json!(81999);
    scenario["pools"].as_array_mut().unwrap().reverse();
    let mass = report(run(&scenario, "shared-mass"));
    assert_eq!(mass["total_cost_minor"], "450");
    assert_eq!(mass["shared_moves"][0]["cars"], 2);
    assert_eq!(mass["pools"][0]["pool"]["id"], "1");
    scenario["shared_moves"][0]["capacity_kg"] = json!(82000);
    let exact = report(run(&scenario, "shared-exact"));
    assert_eq!(exact["total_cost_minor"], "300");
    assert_eq!(exact["shared_moves"][0]["cars"], 3);
    assert_eq!(exact["shared_moves"][1]["cars"], 0);
}

#[test]
fn restricted_offers_and_priority_affect_allocations_and_shortfalls() {
    let mut scenario: Value = serde_json::from_slice(FLEET).unwrap();
    scenario["pools"][1]["priority"] = json!(0);
    scenario["pools"][0]["priority"] = json!(1);
    let result = report(run(&scenario, "shared-priority"));
    assert_eq!(result["pools"][0]["pool"]["id"], "2");
    assert_eq!(result["pools"][0]["cars"]["delivered"], 2);
    assert_eq!(result["pools"][1]["cars"]["unfilled"], 1);
    assert_eq!(result["total_cost_minor"], "1200");

    // With no storage or eligible later move for the last pool, a
    // priority-conditioned failure must never claim global infeasibility.
    scenario["pools"][0]["yards"][0]["storage_capacity_cars"] = json!(0);
    let failed = run(&scenario, "shared-infeasible");
    assert_eq!(failed.status.code(), Some(3));
    let result: Value = serde_json::from_slice(&failed.stdout).unwrap();
    assert_eq!(result["status"], "infeasible_at_priority");
    assert_eq!(result["pool_id"], "1");
    assert!(result.get("total_cost_minor").is_none());
    scenario["pools"][1]["eligible_moves"][0]["move_id"] = json!(999);
    assert_eq!(run(&scenario, "shared-unknown").status.code(), Some(2));
}
