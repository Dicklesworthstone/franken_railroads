use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/car-orders.json");
static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}

fn run(scenario: &Value, name: &str) -> Output {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "car-orders-{name}-{}-{}.json",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&path, serde_json::to_vec(scenario).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["assign-car-orders", "--scenario"])
        .arg(path)
        .output()
        .unwrap()
}

fn report(output: Output) -> Value {
    assert!(
        output.status.success(),
        "car-order command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn order<'a>(result: &'a Value, batch: usize, id: &str) -> &'a Value {
    result["batches"][batch]["orders"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["order"] == id)
        .unwrap()
}

fn usage<'a>(result: &'a Value, batch: usize, service: &str) -> &'a Value {
    result["batches"][batch]["utilization"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["service"] == service)
        .unwrap()
}

fn only_first_order(scenario: &mut Value) {
    scenario["batches"].as_array_mut().unwrap().truncate(1);
    scenario["batches"][0]["orders"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
}

#[test]
fn customer_orders_reserve_named_empty_and_loaded_trips_once() {
    let result = report(run(&fixture(), "chain"));
    assert_eq!(result["schema"], "frr.car-orders/v1");
    assert_eq!(result["status"], "planned");
    assert_eq!(result["reality"], "no-claim");
    assert_eq!(result["scope"], "terminal_supply_and_loaded_itineraries");
    assert_eq!(result["unique_order_count"], 3);
    assert_eq!(result["requested_cars"], 3);
    assert_eq!(result["assigned_cars"], 2);
    assert_eq!(result["unfilled_cars"], 1);

    let first = order(&result, 0, "100");
    assert_eq!(first["shipment"], "900");
    assert_eq!(first["promise"], "1100");
    assert_eq!(first["site"], "7");
    assert_eq!(first["assigned_cars"], 1);
    let assigned = &first["assignments"][0];
    assert_eq!(assigned["car"], "2");
    assert_eq!(assigned["supplied_ms"], 1_800_000);
    assert_eq!(assigned["loading_start_ms"], 1_800_000);
    assert_eq!(assigned["loaded_ready_ms"], 2_400_000);
    assert_eq!(assigned["empty"]["legs"][0]["name"], "empty-feeder");
    assert_eq!(assigned["empty"]["delivery_ms"], 1_800_000);
    assert_eq!(assigned["loaded"]["legs"][0]["name"], "mill-loaded");
    assert_eq!(assigned["loaded"]["delivery_ms"], 6_000_000);
    for trip in ["empty", "loaded"] {
        assert!(assigned[trip]["itinerary_digest"].is_string());
        assert!(assigned[trip]["checked_path_digest"].is_string());
    }
    assert!(first["rejected"].as_array().unwrap().iter().any(|row| {
        row["car"] == "1"
            && row["reason"] == "mechanical"
            && row["disposition"] == "repair_only"
    }));

    let short = order(&result, 0, "101");
    assert_eq!(short["assigned_cars"], 0);
    assert_eq!(short["unfilled_cars"], 1);
    assert!(short["rejected"].as_array().unwrap().iter().any(|row| {
        row["car"] == "3"
            && row["reason"] == "empty_capacity"
            && row["full_section"]["service"] == "empty-feeder"
    }));
    assert_eq!(order(&result, 0, "102")["status"], "awaiting_report");

    let replay = order(&result, 1, "100");
    assert_eq!(replay["replayed"], true);
    assert_eq!(replay["evaluated_at_ms"], 0);
    assert_eq!(replay["assignments"], first["assignments"]);
    let later = &order(&result, 1, "102")["assignments"][0];
    assert_eq!(later["car"], "4");
    assert!(later["empty"].is_null());
    assert_eq!(later["loaded"]["legs"][0]["name"], "mill-late-loaded");
    assert_eq!(later["loaded"]["delivery_ms"], 9_600_000);
    for (service, before, after) in [
        ("empty-feeder", 1, 1),
        ("mill-loaded", 1, 1),
        ("mill-late-loaded", 0, 1),
    ] {
        assert_eq!(usage(&result, 0, service)["booked_cars"], before);
        assert_eq!(usage(&result, 1, service)["booked_cars"], after);
    }
}

#[test]
fn failed_loaded_route_leaves_the_named_car_and_feeder_slot_for_the_next_order() {
    let mut scenario = fixture();
    scenario["batches"].as_array_mut().unwrap().truncate(1);
    scenario["batches"][0]["orders"]
        .as_array_mut()
        .unwrap()
        .truncate(2);
    scenario["batches"][0]["orders"][0]["destination"] = json!(99);
    let result = report(run(&scenario, "rollback"));
    assert_eq!(order(&result, 0, "100")["assigned_cars"], 0);
    let reasons = order(&result, 0, "100")["rejected"]
        .as_array()
        .unwrap();
    assert!(
        reasons
            .iter()
            .any(|row| row["car"] == "2" && row["reason"] == "loaded_route")
    );
    assert_eq!(order(&result, 0, "101")["assignments"][0]["car"], "2");
    assert_eq!(usage(&result, 0, "empty-feeder")["booked_cars"], 1);
    assert_eq!(usage(&result, 0, "mill-loaded")["booked_cars"], 1);
    assert_eq!(usage(&result, 0, "mill-late-loaded")["booked_cars"], 0);
}

#[test]
fn empty_and_loaded_orders_compete_for_the_same_physical_train_section() {
    let mut scenario = fixture();
    scenario["batches"].as_array_mut().unwrap().truncate(1);
    scenario["batches"][0]["orders"]
        .as_array_mut()
        .unwrap()
        .truncate(2);
    let local = &mut scenario["batches"][0]["orders"][1];
    local["loading_yard"] = json!(1);
    local["destination"] = json!(2);
    local["window_start_ms"] = json!(0);
    local["window_end_ms"] = json!(600_000);
    local["loading_ms"] = json!(300_000);
    let full = report(run(&scenario, "shared"));
    assert_eq!(order(&full, 0, "100")["assignments"][0]["car"], "2");
    assert_eq!(order(&full, 0, "101")["assigned_cars"], 0);
    assert!(
        order(&full, 0, "101")["rejected"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["car"] == "3"
                && row["reason"] == "loaded_capacity"
                && row["full_section"]["service"] == "empty-feeder")
    );
    scenario["capacities"][0]["cars"] = json!(2);
    let available = report(run(&scenario, "shared-more"));
    assert_eq!(order(&available, 0, "101")["assignments"][0]["car"], "3");
    assert!(order(&available, 0, "101")["assignments"][0]["empty"].is_null());
    assert_eq!(usage(&available, 0, "empty-feeder")["booked_cars"], 2);
}

#[test]
fn loading_completion_can_equal_window_end_but_not_boarding_cutoff() {
    let mut scenario = fixture();
    only_first_order(&mut scenario);
    scenario["inventory"] = json!([scenario["inventory"][1].clone()]);
    scenario["capacities"][2]["cars"] = json!(0);
    scenario["batches"][0]["orders"][0]["window_end_ms"] = json!(2_400_000);
    let boundary = report(run(&scenario, "window-end"));
    assert_eq!(boundary["assigned_cars"], 1);
    assert_eq!(
        order(&boundary, 0, "100")["assignments"][0]["loaded_ready_ms"],
        2_400_000
    );

    scenario["batches"][0]["orders"][0]["window_end_ms"] = json!(2_399_999);
    let too_short = report(run(&scenario, "window-too-short"));
    assert_eq!(too_short["assigned_cars"], 0);
    assert_eq!(
        order(&too_short, 0, "100")["rejected"][0]["reason"],
        "loading_window"
    );
    assert_eq!(usage(&too_short, 0, "empty-feeder")["booked_cars"], 0);

    scenario["batches"][0]["orders"][0]["window_end_ms"] = json!(2_400_000);
    scenario["timetable"]["services"][1]["cutoff_ms"] = json!(2_400_000);
    let cutoff = report(run(&scenario, "cutoff"));
    assert_eq!(cutoff["assigned_cars"], 0);
    assert_eq!(usage(&cutoff, 0, "empty-feeder")["booked_cars"], 0);
}

#[test]
fn mechanical_stock_type_and_site_eligibility_cannot_be_bypassed_by_local_supply() {
    for disposition in ["held", "repair_only", "unresolved"] {
        let mut scenario = fixture();
        only_first_order(&mut scenario);
        scenario["inventory"][0]["mechanical"] = json!(disposition);
        let result = report(run(&scenario, disposition));
        assert_eq!(order(&result, 0, "100")["assignments"][0]["car"], "2");
    }
    for stock in ["loaded", "assigned"] {
        let mut scenario = fixture();
        only_first_order(&mut scenario);
        scenario["inventory"][0]["mechanical"] = json!("in_service");
        scenario["inventory"][0]["stock"] = json!(stock);
        let result = report(run(&scenario, stock));
        assert_eq!(order(&result, 0, "100")["assignments"][0]["car"], "2");
    }
    let mut scenario = fixture();
    only_first_order(&mut scenario);
    scenario["inventory"][1]["may_serve"] = json!([]);
    let result = report(run(&scenario, "site-permission"));
    assert_eq!(order(&result, 0, "100")["assignments"][0]["car"], "3");
    let rejected = order(&result, 0, "100")["rejected"]
        .as_array()
        .unwrap();
    assert!(rejected.iter().any(|row| {
        row["car"] == "2" && row["reason"] == "site_not_permitted" && row["site"] == "7"
    }));
    assert!(
        rejected
            .iter()
            .any(|row| row["car"] == "5" && row["reason"] == "car_type")
    );
}

#[test]
fn future_orders_and_inventory_do_not_enter_current_assignments_or_totals() {
    let mut scenario = fixture();
    scenario["batches"].as_array_mut().unwrap().truncate(1);
    let result = report(run(&scenario, "future"));
    assert_eq!(result["unique_order_count"], 2);
    assert_eq!(result["requested_cars"], 2);
    assert_eq!(result["assigned_cars"], 1);
    assert_eq!(result["unfilled_cars"], 1);
    assert_eq!(order(&result, 0, "102")["status"], "awaiting_report");
    assert!(order(&result, 0, "102")["assignments"].is_null());
    assert!(
        order(&result, 0, "101")["rejected"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["car"] == "4" && row["reason"] == "report_unavailable")
    );
    assert_eq!(usage(&result, 0, "mill-late-loaded")["booked_cars"], 0);
}

#[test]
fn retry_of_a_shortfall_keeps_its_original_decision_after_new_inventory_arrives() {
    let mut scenario = fixture();
    let short = scenario["batches"][0]["orders"][1].clone();
    scenario["batches"][1]["orders"]
        .as_array_mut()
        .unwrap()
        .push(short);
    let result = report(run(&scenario, "shortfall-retry"));
    let original = order(&result, 0, "101");
    let replayed = order(&result, 1, "101");
    assert_eq!(replayed["replayed"], true);
    assert_eq!(replayed["evaluated_at_ms"], 0);
    assert_eq!(replayed["assignments"], original["assignments"]);
    assert_eq!(replayed["rejected"], original["rejected"]);
    assert_eq!(replayed["unfilled_cars"], 1);
    assert_eq!(order(&result, 1, "102")["assignments"][0]["car"], "4");
    assert_eq!(result["unique_order_count"], 3);
    assert_eq!(result["requested_cars"], 3);
    assert_eq!(result["assigned_cars"], 2);
}

#[test]
fn partial_order_fill_counts_unique_physical_cars_and_retains_the_shortfall() {
    let mut scenario = fixture();
    only_first_order(&mut scenario);
    scenario["batches"][0]["orders"][0]["count"] = json!(3);
    scenario["capacities"][0]["cars"] = json!(2);
    scenario["capacities"][1]["cars"] = json!(2);
    let result = report(run(&scenario, "partial"));
    let filled = order(&result, 0, "100");
    assert_eq!(filled["requested_cars"], 3);
    assert_eq!(filled["assigned_cars"], 2);
    assert_eq!(filled["unfilled_cars"], 1);
    assert_eq!(filled["assignments"][0]["car"], "2");
    assert_eq!(filled["assignments"][1]["car"], "3");
    assert_eq!(usage(&result, 0, "empty-feeder")["booked_cars"], 2);
    assert_eq!(usage(&result, 0, "mill-loaded")["booked_cars"], 2);
    assert_eq!(usage(&result, 0, "mill-late-loaded")["booked_cars"], 0);
}

#[test]
fn input_order_does_not_change_priority_decisions_or_reservations() {
    let original = fixture();
    let first = report(run(&original, "canonical"));
    let mut permuted = original.clone();
    permuted["inventory"].as_array_mut().unwrap().reverse();
    permuted["capacities"].as_array_mut().unwrap().reverse();
    for batch in permuted["batches"].as_array_mut().unwrap() {
        batch["orders"].as_array_mut().unwrap().reverse();
    }
    let second = report(run(&permuted, "permuted"));
    assert_ne!(first["input_digest"], second["input_digest"]);
    assert_eq!(first["batches"], second["batches"]);
    assert_eq!(first["orders"], second["orders"]);
    assert_eq!(first["utilization"], second["utilization"]);
}

#[test]
fn changed_order_retries_and_malformed_inventory_or_windows_fail_as_input_errors() {
    let base = fixture();
    let mut changed = base.clone();
    changed["batches"][1]["orders"][0]["count"] = json!(2);
    let mut duplicate_car = base.clone();
    let car = duplicate_car["inventory"][1].clone();
    duplicate_car["inventory"]
        .as_array_mut()
        .unwrap()
        .push(car);
    let mut duplicate_order = base.clone();
    let order = duplicate_order["batches"][0]["orders"][0].clone();
    duplicate_order["batches"][0]["orders"]
        .as_array_mut()
        .unwrap()
        .push(order);
    let mut empty_window = base.clone();
    empty_window["batches"][0]["orders"][0]["window_end_ms"] = json!(1_800_000);
    let mut missing_capacity = base;
    missing_capacity["capacities"]
        .as_array_mut()
        .unwrap()
        .pop();
    for (scenario, label) in [
        (changed, "changed-retry"),
        (duplicate_car, "duplicate-car"),
        (duplicate_order, "duplicate-order"),
        (empty_window, "empty-window"),
        (missing_capacity, "missing-capacity"),
    ] {
        let result = run(&scenario, label);
        assert_eq!(
            result.status.code(),
            Some(2),
            "{label}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(result.stdout.is_empty(), "{label} must not publish a plan");
        assert!(!result.stderr.is_empty(), "{label} needs a diagnostic");
    }
}

#[test]
fn changing_carrier_at_loading_requires_the_dated_handoff_before_cutoff() {
    let mut scenario = fixture();
    only_first_order(&mut scenario);
    scenario["inventory"] = json!([scenario["inventory"][1].clone()]);
    scenario["timetable"]["services"]
        .as_array_mut()
        .unwrap()
        .truncate(2);
    scenario["capacities"].as_array_mut().unwrap().truncate(2);
    scenario["timetable"]["services"][1]["carrier"] = json!(202);

    let missing = report(run(&scenario, "missing-loading-handoff"));
    let declined = order(&missing, 0, "100");
    assert_eq!(declined["assigned_cars"], 0);
    assert_eq!(declined["rejected"][0]["reason"], "loaded_route");
    assert_eq!(
        declined["rejected"][0]["first_gap"]["reason"],
        "missing_handoff"
    );
    assert_eq!(usage(&missing, 0, "empty-feeder")["booked_cars"], 0);

    scenario["timetable"]["connections"] = json!([{
        "inbound": "empty-feeder",
        "outbound": "mill-loaded",
        "standard_ms": 1_200_000,
        "handoff": {
            "interchange": 15,
            "from_carrier": 101,
            "to_carrier": 202,
            "eligible_ms": 3_000_000
        }
    }]);
    let admitted = report(run(&scenario, "admitted-loading-handoff"));
    assert_eq!(admitted["assigned_cars"], 1);
    let assignment = &order(&admitted, 0, "100")["assignments"][0];
    assert_eq!(assignment["car"], "2");
    assert_eq!(assignment["empty"]["legs"][0]["name"], "empty-feeder");
    assert_eq!(assignment["loaded"]["legs"][0]["name"], "mill-loaded");
    let evidence = &assignment["loading_handoff"];
    assert_eq!(evidence["inbound_run"]["symbol"], 10);
    assert_eq!(evidence["outbound_run"]["symbol"], 11);
    assert_eq!(evidence["standard_ms"], 1_200_000);
    assert_eq!(evidence["interchange"], 15);
    assert_eq!(evidence["from_carrier"], 101);
    assert_eq!(evidence["to_carrier"], 202);
    assert_eq!(evidence["eligible_ms"], 3_000_000);

    scenario["timetable"]["connections"][0]["handoff"]["eligible_ms"] = json!(3_600_000);
    let boundary = report(run(&scenario, "loading-handoff-at-cutoff"));
    assert_eq!(boundary["assigned_cars"], 0);
    assert_eq!(usage(&boundary, 0, "empty-feeder")["booked_cars"], 0);
    assert_eq!(usage(&boundary, 0, "mill-loaded")["booked_cars"], 0);
    assert_eq!(
        order(&boundary, 0, "100")["rejected"][0]["first_gap"]["reason"],
        "missed_boarding"
    );
}
