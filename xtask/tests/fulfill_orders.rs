use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/accepted-order-supply.json");

fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}

fn run(scenario: &Value, case: &str) -> Output {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("order-supply-{case}-{}.json", std::process::id()));
    fs::write(&path, serde_json::to_vec(scenario).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["fulfill-orders", "--scenario"])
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
fn accepted_quote_flows_through_idempotent_orders_to_named_physical_supply() {
    let r = report(run(&fixture(), "chain"));
    assert_eq!(r["accepted_orders"], 2);
    assert_eq!(r["initial_cars"], 3);
    assert_eq!(r["assigned_cars"], 2);
    assert_eq!(r["unfilled_cars"], 1);
    assert_eq!(r["movement_manifests"][0]["cars"], json!(["10", "20"]));
    assert_eq!(r["closing_stock"][0]["cars"], json!(["30"]));
    assert_eq!(r["total_planning_cost_cents"], "1027");
    let decisions = r["commercial_decisions"].as_array().unwrap();
    assert_eq!(decisions[0]["per_car_cents"], "125000");
    assert_eq!(decisions[2]["status"], "acknowledged");
    assert_eq!(decisions[3]["repeated"], true);
    assert_eq!(decisions[2]["order"], decisions[3]["order"]);
    assert_eq!(decisions[2]["shipment"], decisions[3]["shipment"]);
    assert_eq!(decisions[5]["reason"], "capacity_declined");
    let supplied = r["assignments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["order"] == decisions[2]["order"])
        .unwrap();
    assert_eq!(supplied["shipment"], decisions[2]["shipment"]);
    assert_eq!(supplied["quote"], decisions[0]["quote"]);
    assert_eq!(supplied["cars"][0]["car"], "10");
    assert_eq!(supplied["cars"][0]["planned_supply_ms"], 22000);
    let outside = r["assignments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["order"] == decisions[4]["order"])
        .unwrap();
    assert_eq!(outside["shortfall_reason"], "no_bucket_in_horizon");
    assert_eq!(outside["unfilled_cars"], 1);
    assert_eq!(outside["unfilled_planning_cost_cents"], "1000");
    assert_eq!(r["reality"], "no-claim");
    assert!(
        r.get("charges").is_none(),
        "planned supply cannot earn revenue"
    );
    eprintln!("quote, acknowledgement, order, shipment and named cars retain one lineage");
}

#[test]
fn expired_acceptance_creates_no_order_or_supply_but_keeps_refusals_visible() {
    let mut s = fixture();
    s["messages"][1]["at_ms"] = json!(10000);
    let r = report(run(&s, "expired"));
    assert_eq!(r["commercial_decisions"][1]["reason"], "quote_expired");
    assert_eq!(r["commercial_decisions"][2]["reason"], "no_authority");
    assert_eq!(r["accepted_orders"], 0);
    assert_eq!(r["assigned_cars"], 0);
    assert_eq!(r["closing_stock"][0]["cars"], json!(["10", "20", "30"]));
    eprintln!("half-open quote expiry cannot create phantom orders or physical demand");
}

#[test]
fn order_window_end_excludes_the_train_arrival() {
    let mut s = fixture();
    for i in [2, 3] {
        s["messages"][i]["action"]["window"] = json!({"start":21000,"end":22000});
    }
    let r = report(run(&s, "exclusive-end"));
    assert_eq!(r["accepted_orders"], 2);
    assert_eq!(r["assigned_cars"], 0);
    assert_eq!(r["unfilled_cars"], 3);
    assert_eq!(r["movement_manifests"][0]["cars"], json!([]));
    eprintln!("arrival at the exclusive order end cannot be reported as fulfilled");
}

#[test]
fn scenario_table_order_does_not_change_commercial_or_physical_results() {
    let s = fixture();
    let mut expected = report(run(&s, "ordered"));
    let mut shuffled = s.clone();
    for field in ["messages", "cars", "yards", "sites", "moves"] {
        shuffled[field].as_array_mut().unwrap().reverse();
    }
    let mut actual = report(run(&shuffled, "shuffled"));
    expected.as_object_mut().unwrap().remove("input_digest");
    actual.as_object_mut().unwrap().remove("input_digest");
    assert_eq!(actual, expected);
    eprintln!("event sequences and canonical roster ordering survive input permutations");
}

#[test]
fn changed_request_retry_is_refused_without_reallocating_or_resetting_quantity() {
    let mut s = fixture();
    s["messages"][3]["action"]["cars"] = json!(3);
    let r = report(run(&s, "changed-retry"));
    assert_eq!(r["commercial_decisions"][3]["reason"], "conflict");
    assert_eq!(r["commercial_decisions"][4]["status"], "acknowledged");
    assert_eq!(r["commercial_decisions"][4]["remaining_authorized_cars"], 0);
    assert_eq!(r["accepted_orders"], 2);
    assert_eq!(r["assigned_cars"], 2);
    eprintln!("a changed retry cannot consume volume reserved by a different order");
}

#[test]
fn invalid_supply_and_future_or_duplicate_events_fail_without_a_plan() {
    let mut cases = Vec::new();
    let mut s = fixture();
    s["cars"][1]["car"] = s["cars"][0]["car"].clone();
    cases.push(("duplicate-car", s));
    let mut s = fixture();
    s["car_type"] = json!(6);
    cases.push(("wrong-type", s));
    let mut s = fixture();
    s["sites"][0]["yard"] = json!(99);
    cases.push(("unknown-site-yard", s));
    let mut s = fixture();
    s["messages"][5]["at_ms"] = json!(20001);
    cases.push(("future", s));
    let mut s = fixture();
    s["messages"][5]["sequence"] = json!(1);
    cases.push(("duplicate-event", s));
    for (case, s) in cases {
        let output = run(&s, case);
        assert_eq!(output.status.code(), Some(2), "{case}");
        assert!(output.stdout.is_empty(), "invalid {case} emitted a plan");
        assert!(!output.stderr.is_empty(), "invalid {case} lacks a reason");
    }
    eprintln!("invalid inputs and undelivered future decisions cannot enter a plan");
}

#[test]
fn impossible_physical_storage_has_a_domain_failure_instead_of_a_fake_allocation() {
    let mut s = fixture();
    s["yards"][0]["storage_capacity_cars"] = json!(0);
    let output = run(&s, "no-storage");
    assert_eq!(output.status.code(), Some(3));
    let r: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(r["status"], "infeasible");
    assert_eq!(r["reason"], "physical_supply_or_storage");
    assert!(r.get("assignments").is_none());
    eprintln!("shortfall penalties cannot dispose of physically unstoreable cars");
}
