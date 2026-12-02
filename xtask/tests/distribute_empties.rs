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
