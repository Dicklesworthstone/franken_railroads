//! Loaded orders that cannot obtain train space remain real, unexecuted
//! demand. Their absence from physical carriage also prevents earning revenue.
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

const MILL: &str = include_str!("../../fixtures/shortline/mill-supply-journey.json");

fn path(tag: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("capacity-supply-{tag}-{}.json", std::process::id()))
}

fn run(tag: &str, input: &Value, until: i64, extra: &[&str]) -> Output {
    let scenario = path(tag);
    fs::write(&scenario, serde_json::to_vec(input).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(scenario)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}

fn parsed(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn direct_mill(capacity: u32) -> Value {
    let mut value: Value = serde_json::from_str(MILL).unwrap();
    value["commercial"]["offers"][0]["rfq"]["lane"]["destination"] = json!(2);
    value["commercial"]["supply"]["instructions"][0]["destination"] = json!(2);
    value["commercial"]["management"]["settlements"] = json!([]);
    value["batches"] = json!([]);
    value["physical"]["onward"] = json!([]);
    value["timetable"]["connections"] = json!([]);
    value["timetable"]["services"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
    value["capacities"].as_array_mut().unwrap().truncate(1);
    value["capacities"][0]["cars"] = json!(capacity);
    value
}

fn booking<'a>(report: &'a Value, car: &str) -> &'a Value {
    report["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|event| event["bookings"].as_array())
        .flatten()
        .find(|booking| booking["car"] == car)
        .unwrap()
}

fn released<'a>(report: &'a Value, car: &str) -> &'a Value {
    report["commercial"]["released_cars"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap()
}

fn assert_unexecuted(report: &Value, car: &str) {
    assert!(released(report, car)["itinerary"].is_null());
    assert!(released(report, car)["arrival"].is_null());
    for field in ["car_arrivals", "terminal_completions"] {
        assert!(
            report["physical"][field]
                .as_array()
                .unwrap()
                .iter()
                .all(|event| event["car"] != car),
            "unbooked car {car} cannot supply {field}"
        );
    }
    assert!(
        report["commercial"]["charges"]
            .as_array()
            .unwrap()
            .iter()
            .all(|charge| charge["car"] != car.parse::<u64>().unwrap())
    );
    let service = report["terminal_service"]["cars"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap();
    assert_eq!(service["status"], "outside_execution");
    assert!(service["arrival_event"].is_null());
}

#[test]
fn partial_loaded_capacity_delivers_only_the_car_with_a_checked_booking() {
    let input = direct_mill(1);
    let report = parsed(run("partial", &input, 100_000_000, &[]));
    assert_eq!(booking(&report, "1")["status"], "booked");
    assert_eq!(booking(&report, "2")["status"], "capacity_exhausted");
    assert_eq!(
        report["commercial"]["released_cars"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(report["active"].as_array().unwrap().len(), 1);
    assert!(released(&report, "1")["arrival"].is_object());
    assert_unexecuted(&report, "2");
    assert_eq!(report["commercial"]["recognized_cents"], 136_000);
    assert_eq!(report["commercial"]["charges"].as_array().unwrap().len(), 2);
    assert_eq!(report["terminal_service"]["released_cars"], 2);
    assert_eq!(report["terminal_service"]["counts"]["arrived_on_time"], 1);
    assert_eq!(report["terminal_service"]["counts"]["outside_execution"], 1);

    let checkpoint = path("partial-checkpoint");
    let name = checkpoint.to_str().unwrap();
    let prefix = parsed(run("partial", &input, 17_020_000, &["--checkpoint", name]));
    assert_eq!(
        prefix["commercial"]["released_cars"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(prefix["commercial"]["recognized_cents"], 0);
    assert_eq!(
        parsed(run("partial", &input, 100_000_000, &["--resume", name])),
        report,
        "resuming must retain the later car's capacity refusal and lack of revenue"
    );
}

#[test]
fn through_service_leaves_denied_pool_stock_at_origin_and_earns_only_on_delivery() {
    let mut input: Value = serde_json::from_str(MILL).unwrap();
    input["capacities"][0]["cars"] = json!(1);
    input["commercial"]["management"]["settlements"] = json!([]);
    let report = parsed(run("through", &input, 100_000_000, &[]));
    assert_eq!(booking(&report, "1")["status"], "booked");
    assert_eq!(booking(&report, "2")["status"], "capacity_exhausted");
    assert_unexecuted(&report, "2");
    assert!(released(&report, "1")["arrival"].is_object());
    assert_eq!(report["commercial"]["recognized_cents"], 136_000);
    let held = report["onward"]["car_locations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == "2")
        .unwrap();
    assert_eq!(held["location"], json!({"external_custodian": 1}));
    assert!(
        report["onward"]["car_departures"]
            .as_array()
            .unwrap()
            .iter()
            .all(|event| event["car"] != "2")
    );
    assert!(
        report["onward"]["committed_transfers"]
            .as_array()
            .unwrap()
            .iter()
            .all(|event| !event["pick_up"].as_array().unwrap().contains(&json!("2")))
    );
}

#[test]
fn zero_train_capacity_preserves_all_loaded_orders_without_physical_delivery() {
    let report = parsed(run("zero", &direct_mill(0), 100_000_000, &[]));
    assert_eq!(
        report["commercial"]["released_cars"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(report["active"], json!([]));
    assert_eq!(report["boarding_outcomes"], json!([]));
    assert_eq!(report["commercial"]["charges"], json!([]));
    assert_eq!(report["commercial"]["recognized_cents"], 0);
    assert_eq!(report["terminal_service"]["counts"]["outside_execution"], 2);
    for car in ["1", "2"] {
        assert_eq!(booking(&report, car)["status"], "capacity_exhausted");
        assert_unexecuted(&report, car);
    }
}

#[test]
fn same_tick_priority_competes_together_but_later_priority_cannot_take_an_earlier_slot() {
    for (tag, at, winner) in [("same-tick", 17_020_000, "22"), ("later", 23_920_000, "1")] {
        let mut input = direct_mill(1);
        input["commercial"]["supply"]["instructions"][0]["priority"] = json!(1);
        input["batches"] = json!([{
            "at_ms": at,
            "requests": [{
                "priority": 0,
                "release": {"car":22,"shipment":9,"promise":6,"origin":1,"destination":2,"ready_ms":at},
                "promised_delivery_ms": 34_800_000
            }]
        }]);
        let report = parsed(run(tag, &input, 100_000_000, &[]));
        assert_eq!(booking(&report, winner)["status"], "booked");
        assert_eq!(report["active"].as_array().unwrap().len(), 1);
        assert_unexecuted(&report, "2");
        if winner == "1" {
            assert_eq!(booking(&report, "22")["status"], "capacity_exhausted");
            assert_eq!(report["commercial"]["recognized_cents"], 136_000);
        } else {
            assert_eq!(booking(&report, "1")["status"], "capacity_exhausted");
            assert_unexecuted(&report, "1");
            assert_eq!(report["commercial"]["recognized_cents"], 0);
        }
    }
}

#[test]
fn instructions_after_the_last_departure_preserve_loaded_stock_without_a_route() {
    let mut input = direct_mill(2);
    input["commercial"]["supply"]["instructions"][0]["instruction_delay_ms"] = json!(5_000_000);
    let report = parsed(run("late-release", &input, 100_000_000, &[]));
    assert_eq!(booking(&report, "1")["status"], "booked");
    assert_eq!(booking(&report, "2")["status"], "no_itinerary");
    assert_eq!(released(&report, "2")["released_ms"], 28_800_000);
    assert_unexecuted(&report, "2");
    assert_eq!(report["commercial"]["recognized_cents"], 136_000);
}

#[test]
fn authored_observations_still_require_a_checked_booking() {
    let mut input: Value = serde_json::from_str(include_str!(
        "../../fixtures/shortline/commercial-journey.json"
    ))
    .unwrap();
    input["capacities"][0]["cars"] = json!(0);
    let output = run("authored", &input, 100_000_000, &[]);
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.contains("must have a booked itinerary in its release batch"),
        "authored execution must not be silently dropped: {error}"
    );
}
