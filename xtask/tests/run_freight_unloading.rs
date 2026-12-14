//! Actual destination carriage feeds finite customer work and the next empty order.
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/customer-cycle-journey.json");
const FINISH: i64 = 100_000_000;
const SPOTTING: i64 = 300_000;
const UNLOADING: i64 = 1_200_000;
const REPORT_LAG: i64 = 600_000;

fn path(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "unloading-{label}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
fn fixture() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}
fn run(label: &str, scenario: &Value, until: i64, extra: &[&str]) -> Output {
    let input = path(label);
    fs::write(&input, serde_json::to_vec(scenario).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(input)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}
fn parsed(output: Output) -> Value {
    assert!(
        output.status.success(),
        "customer-cycle command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
fn refused(output: Output, reason: &str) {
    assert!(!output.status.success(), "accepted invalid customer work");
    assert!(output.stdout.is_empty(), "refusal published customer facts");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(reason),
        "expected {reason}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
fn direct(capacity: u32) -> Value {
    let mut value = fixture();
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
    value["unloading"]["sites"][0]["yard"] = json!(2);
    value
}
fn car<'a>(report: &'a Value, serial: &str) -> &'a Value {
    report["unloading"]["cars"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == serial)
        .unwrap_or_else(|| panic!("missing unloading car {serial}: {report}"))
}
fn released<'a>(report: &'a Value, serial: &str) -> &'a Value {
    report["commercial"]["released_cars"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == serial)
        .unwrap()
}
fn tick(row: &Value, field: &str) -> i64 {
    row[field]["t"]
        .as_i64()
        .unwrap_or_else(|| panic!("missing committed {field}: {row}"))
}
fn no_future_facts(report: &Value, until: i64) {
    for row in report["unloading"]["cars"].as_array().unwrap() {
        for field in [
            "arrival_event",
            "setout_event",
            "started_event",
            "placed_event",
            "completed_event",
            "reported_event",
        ] {
            if !row[field].is_null() {
                assert!(
                    tick(row, field) <= until,
                    "future {field} at {until}: {row}"
                );
            }
        }
        if row["started_event"].is_null() {
            assert!(row["tare_kg"].is_null());
            assert!(row["remaining_load_kg"].is_null());
        }
        if row["completed_event"].is_null() {
            assert!(row["unloaded_kg"].is_null());
            assert!(row["release_to_empty_ms"].is_null());
        }
    }
    for row in report["unloading"]["inventory"].as_array().unwrap() {
        assert!(row["reported_ms"].as_i64().unwrap() <= until);
        assert_eq!(row["stock"], "empty_available");
    }
}
fn finished_chain(row: &Value) {
    assert_eq!(row["status"], "released_empty");
    assert_eq!(row["site"], 19);
    assert_eq!(row["custodian"], 1);
    assert!(tick(row, "setout_event") >= tick(row, "arrival_event") + 60_000);
    assert!(tick(row, "started_event") > tick(row, "setout_event"));
    assert_eq!(
        tick(row, "placed_event") - tick(row, "started_event"),
        SPOTTING
    );
    assert_eq!(
        tick(row, "completed_event") - tick(row, "placed_event"),
        UNLOADING
    );
    assert_eq!(
        tick(row, "reported_event") - tick(row, "completed_event"),
        REPORT_LAG
    );
    assert!(row["tare_kg"].as_u64().unwrap() > 0);
    assert_eq!(row["remaining_load_kg"], 0);
}

#[test]
fn through_delivery_preserves_shipping_lineage_and_releases_the_actual_payload() {
    let report = parsed(run("through", &fixture(), FINISH, &[]));
    let work = &report["unloading"];
    assert_eq!(
        work["cycle_definition"],
        "released_loaded_to_released_empty"
    );
    assert_eq!(work["cars"].as_array().unwrap().len(), 2);
    for field in ["placed_cars", "unloaded_cars", "reported_empty_cars"] {
        assert_eq!(work[field], 2);
    }
    assert_eq!(work["unloaded_kg"], "180000");
    assert_eq!(work["occupied_spots"], 0);
    assert_eq!(work["pending"], false);
    assert_eq!(work["inventory"].as_array().unwrap().len(), 2);
    for serial in ["1", "2"] {
        let row = car(&report, serial);
        finished_chain(row);
        assert_eq!(row["yard"], 3);
        assert_eq!(row["unloaded_kg"], 90_000);
        let load = released(&report, serial);
        for field in ["shipment", "promise", "itinerary"] {
            assert_eq!(row[field], load[field], "lost {field} for car {serial}");
        }
        assert_eq!(row["arrival_event"], load["arrival"]);
        assert_eq!(
            row["release_to_empty_ms"],
            (tick(row, "completed_event") - load["released_ms"].as_i64().unwrap()).to_string()
        );
        let delivery = report["onward"]["destination_arrivals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|event| event["car"] == serial)
            .unwrap();
        assert_eq!(row["arrival_event"], delivery["committed_by"]);
        let stock = work["inventory"]
            .as_array()
            .unwrap()
            .iter()
            .find(|stock| stock["car"] == serial.parse::<u64>().unwrap())
            .unwrap();
        assert_eq!(stock["yard"], 3);
        assert_eq!(stock["available_ms"], row["completed_event"]["t"]);
        assert_eq!(stock["reported_ms"], row["reported_event"]["t"]);
    }
    no_future_facts(&report, FINISH);
    eprintln!(
        "through carriage, actual setout, 180,000kg unloading, lineage and reported stock checked"
    );
}

#[test]
fn direct_delivery_queues_one_customer_spot_and_a_second_spot_changes_completion() {
    let single = direct(2);
    let one = parsed(run("one-spot", &single, FINISH, &[]));
    let first = car(&one, "1");
    let second = car(&one, "2");
    for row in [first, second] {
        finished_chain(row);
        assert_eq!(row["train"], "1");
        assert_eq!(row["yard"], 2);
        assert_eq!(row["spot"], 0);
    }
    assert_eq!(first["arrival_event"]["t"], second["arrival_event"]["t"]);
    assert_eq!(
        tick(second, "started_event"),
        tick(first, "completed_event")
    );
    assert_eq!(
        tick(second, "completed_event") - tick(first, "completed_event"),
        SPOTTING + UNLOADING
    );
    let mut parallel = single.clone();
    parallel["unloading"]["sites"][0]["spots"] = json!(2);
    let two = parsed(run("two-spots", &parallel, FINISH, &[]));
    assert_eq!(car(&two, "1")["spot"], 0);
    assert_eq!(car(&two, "2")["spot"], 1);
    for serial in ["1", "2"] {
        let row = car(&two, serial);
        finished_chain(row);
        assert_eq!(row["arrival_event"], car(&one, serial)["arrival_event"]);
        assert_eq!(row["setout_event"], car(&one, serial)["setout_event"]);
        assert_eq!(tick(row, "started_event"), tick(row, "setout_event") + 1);
        assert_eq!(row["tare_kg"], car(&one, serial)["tare_kg"]);
    }
    assert!(tick(car(&two, "2"), "completed_event") < tick(second, "completed_event"));
    assert_eq!(
        two["unloading"]["unloaded_kg"],
        one["unloading"]["unloaded_kg"]
    );
    let occupied = parsed(run(
        "both-occupied",
        &parallel,
        tick(car(&two, "2"), "started_event"),
        &[],
    ));
    assert_eq!(occupied["unloading"]["occupied_spots"], 2);
    assert_eq!(occupied["unloading"]["unloaded_cars"], 0);
    let mut permuted = single;
    permuted["unloading"]["jobs"]
        .as_array_mut()
        .unwrap()
        .reverse();
    permuted["unloading"]["inventory"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let reordered = parsed(run("reordered", &permuted, FINISH, &[]));
    assert_eq!(
        reordered["unloading"], one["unloading"],
        "input order cannot choose the spot queue"
    );
    eprintln!(
        "direct arrival, finite spot queue, independent parallel work and canonical order checked"
    );
}

#[test]
fn payload_changes_only_at_completion_and_empty_inventory_waits_for_the_report() {
    let scenario = direct(2);
    let whole = parsed(run("boundaries-full", &scenario, FINISH, &[]));
    let final_car = car(&whole, "1");
    let start = tick(final_car, "started_event");
    let placed = tick(final_car, "placed_event");
    let completed = tick(final_car, "completed_event");
    let reported = tick(final_car, "reported_event");
    let early = parsed(run("unreleased", &scenario, 0, &[]));
    assert!(early["unloading"]["cars"].as_array().unwrap().is_empty());
    assert!(
        early["unloading"]["inventory"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    for (until, status, load) in [
        (
            tick(final_car, "arrival_event") - 1,
            "awaiting_destination",
            None,
        ),
        (start - 1, "awaiting_customer_spot", None),
        (start, "spotting", Some(90_000)),
        (placed - 1, "spotting", Some(90_000)),
        (placed, "unloading", Some(90_000)),
        (completed - 1, "unloading", Some(90_000)),
        (completed, "empty_unreported", Some(0)),
        (reported - 1, "empty_unreported", Some(0)),
        (reported, "released_empty", Some(0)),
    ] {
        let prefix = parsed(run("boundary", &scenario, until, &[]));
        let row = car(&prefix, "1");
        no_future_facts(&prefix, until);
        assert_eq!(row["status"], status, "wrong status at {until}");
        assert_eq!(
            row["remaining_load_kg"],
            json!(load),
            "wrong payload at {until}"
        );
        if load.is_some() {
            assert_eq!(
                row["tare_kg"], final_car["tare_kg"],
                "unloading must preserve tare"
            );
        }
        if until < completed {
            assert_eq!(prefix["unloading"]["unloaded_cars"], 0);
            assert_eq!(prefix["unloading"]["unloaded_kg"], "0");
        } else {
            assert_eq!(row["unloaded_kg"], 90_000);
        }
        if until < reported {
            assert!(row["reported_event"].is_null());
            assert!(
                prefix["unloading"]["inventory"]
                    .as_array()
                    .unwrap()
                    .is_empty()
            );
        } else {
            assert_eq!(
                prefix["unloading"]["inventory"].as_array().unwrap().len(),
                1
            );
        }
        assert_eq!(
            prefix["unloading"]["pending"], true,
            "second car still needs work"
        );
    }
    eprintln!(
        "arrival, spotting, unloading, completion and report horizons preserve payload and information"
    );
}

#[test]
fn mid_unloading_and_unreported_checkpoints_resume_exactly_and_reject_future_state() {
    let scenario = direct(2);
    let full_checkpoint = path("full-checkpoint");
    let whole = parsed(run(
        "checkpoint-full",
        &scenario,
        FINISH,
        &["--checkpoint", full_checkpoint.to_str().unwrap()],
    ));
    let whole_saved: Value = serde_json::from_slice(&fs::read(&full_checkpoint).unwrap()).unwrap();
    for until in [
        tick(car(&whole, "1"), "placed_event"),
        tick(car(&whole, "1"), "completed_event"),
    ] {
        let checkpoint = path("prefix-checkpoint");
        let prefix = parsed(run(
            "checkpoint-prefix",
            &scenario,
            until,
            &["--checkpoint", checkpoint.to_str().unwrap()],
        ));
        no_future_facts(&prefix, until);
        let resume = ["--resume", checkpoint.to_str().unwrap()];
        assert_eq!(
            parsed(run("same-prefix", &scenario, until, &resume)),
            prefix
        );
        assert_eq!(parsed(run("resumed", &scenario, FINISH, &resume)), whole);
        let mut forged: Value = serde_json::from_slice(&fs::read(&checkpoint).unwrap()).unwrap();
        forged["unloading"] = whole_saved["unloading"].clone();
        let forged_path = path("future-state");
        fs::write(&forged_path, serde_json::to_vec(&forged).unwrap()).unwrap();
        let output_checkpoint = path("refused-output");
        refused(
            run(
                "forged",
                &scenario,
                FINISH,
                &[
                    "--resume",
                    forged_path.to_str().unwrap(),
                    "--checkpoint",
                    output_checkpoint.to_str().unwrap(),
                ],
            ),
            "unloading checkpoint is not the exact committed prefix",
        );
        assert!(
            !output_checkpoint.exists(),
            "failed resume must not publish a checkpoint"
        );
    }
    eprintln!(
        "occupied and unreported prefixes resume exactly; valid future state cannot impersonate an earlier horizon"
    );
}

#[test]
fn capacity_held_loaded_cars_never_unload_or_enter_the_empty_pool() {
    for capacity in [0, 1] {
        let report = parsed(run("capacity-held", &direct(capacity), FINISH, &[]));
        assert_eq!(report["unloading"]["unloaded_cars"], capacity);
        assert_eq!(report["unloading"]["reported_empty_cars"], capacity);
        assert_eq!(
            report["unloading"]["unloaded_kg"],
            (u64::from(capacity) * 90_000).to_string()
        );
        assert_eq!(
            report["unloading"]["inventory"].as_array().unwrap().len(),
            capacity as usize
        );
        assert_eq!(report["unloading"]["pending"], true);
        for serial in if capacity == 0 {
            vec!["1", "2"]
        } else {
            vec!["2"]
        } {
            let row = car(&report, serial);
            assert_eq!(row["status"], "awaiting_destination");
            for field in [
                "itinerary",
                "arrival_event",
                "setout_event",
                "started_event",
                "placed_event",
                "completed_event",
                "reported_event",
                "tare_kg",
                "remaining_load_kg",
                "unloaded_kg",
                "release_to_empty_ms",
            ] {
                assert!(row[field].is_null(), "held car {serial} fabricated {field}");
            }
            assert!(released(&report, serial)["arrival"].is_null());
        }
        no_future_facts(&report, FINISH);
    }
    eprintln!(
        "zero and partial train capacity retain loaded demand without inventing unloading or empty stock"
    );
}

#[test]
fn a_recovered_itinerary_unloads_only_after_its_actual_rescue_delivery() {
    let mut scenario: Value = serde_json::from_slice(include_bytes!(
        "../../fixtures/shortline/multileg-recovery.json"
    ))
    .unwrap();
    scenario["unloading"] = fixture()["unloading"].clone();
    scenario["unloading"]["sites"][0]["yard"] = json!(4);
    let whole = parsed(run("recovery", &scenario, FINISH, &[]));
    assert_eq!(whole["replacements"], 1);
    assert_eq!(whole["unloading"]["reported_empty_cars"], 2);
    let rescued = car(&whole, "2");
    finished_chain(rescued);
    assert_eq!(rescued["train"], "5");
    let active = whole["active"]
        .as_array()
        .unwrap()
        .iter()
        .find(|trip| trip["car"] == "2")
        .unwrap();
    assert_eq!(active["revision"], 1);
    assert_eq!(active["legs"][0]["name"], "customer-rescue");
    assert_eq!(rescued["itinerary"], active["itinerary_digest"]);
    let execution = whole["onward"]["executions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == "2" && row["revision"] == 1 && row["leg"] == 0)
        .unwrap();
    assert_eq!(rescued["arrival_event"], execution["arrival_event"]);
    let miss = &whole["delivered_reports"][0];
    for until in [
        miss["delivered_ms"].as_i64().unwrap() - 1,
        tick(rescued, "arrival_event") - 1,
    ] {
        let checkpoint = path("recovery-prefix");
        let prefix = parsed(run(
            "recovery-before-arrival",
            &scenario,
            until,
            &["--checkpoint", checkpoint.to_str().unwrap()],
        ));
        no_future_facts(&prefix, until);
        assert_eq!(car(&prefix, "2")["status"], "awaiting_destination");
        assert!(car(&prefix, "2")["started_event"].is_null());
        assert!(car(&prefix, "2")["remaining_load_kg"].is_null());
        assert!(
            prefix["unloading"]["inventory"]
                .as_array()
                .unwrap()
                .iter()
                .all(|stock| stock["car"] != 2)
        );
        assert_eq!(
            parsed(run(
                "recovery-resumed",
                &scenario,
                FINISH,
                &["--resume", checkpoint.to_str().unwrap()]
            )),
            whole
        );
    }
    eprintln!(
        "delivered miss, replacement itinerary, rescue arrival and unloading preserve one causal chain"
    );
}

fn assign_stock(stock: &Value, at: i64) -> Value {
    let scenario = json!({
        "timetable": {"plan":7,"version":2,"services":[{
            "name":"next-loaded","symbol":50,"section":1,"carrier":1,"block":80,
            "from":3,"to":1,"cutoff_ms":at+1_200_000,
            "depart_ms":at+1_800_000,"arrive_ms":at+3_600_000
        }],"connections":[]},
        "capacities":[{"service":"next-loaded","cars":2}],
        "inventory":stock,
        "batches":[{"at_ms":at,"orders":[{
            "id":200,"priority":0,"site":19,"shipment":901,"promise":1101,
            "car_type":1,"count":2,"loading_yard":3,"destination":1,
            "window_start_ms":at,"window_end_ms":at+900_000,
            "loading_ms":300_000,"reported_ms":at
        }]}]
    });
    let input = path("next-car-order");
    fs::write(&input, serde_json::to_vec(&scenario).unwrap()).unwrap();
    parsed(
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["assign-car-orders", "--scenario"])
            .arg(input)
            .output()
            .unwrap(),
    )
}

#[test]
fn reported_inventory_feeds_the_next_order_without_clearing_mechanical_or_site_restrictions() {
    let scenario = fixture();
    let report = parsed(run("inventory", &scenario, FINISH, &[]));
    let stock = &report["unloading"]["inventory"];
    let at = stock
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["reported_ms"].as_i64().unwrap())
        .max()
        .unwrap()
        + 1;
    let next = assign_stock(stock, at);
    assert_eq!(next["assigned_cars"], 2);
    assert_eq!(next["unfilled_cars"], 0);
    let assignments = next["batches"][0]["orders"][0]["assignments"]
        .as_array()
        .unwrap();
    assert_eq!(
        assignments
            .iter()
            .map(|row| row["car"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["1", "2"]
    );
    assert!(
        assignments.iter().all(|row| row["empty"].is_null()),
        "delivered empties are already at the next loading yard"
    );
    let mut restricted = scenario.clone();
    for facts in restricted["unloading"]["inventory"].as_array_mut().unwrap() {
        if facts["car"] == 1 {
            facts["mechanical"] = json!("repair_only");
        } else {
            facts["may_serve"] = json!([9]);
        }
    }
    let constrained = parsed(run("restricted-inventory", &restricted, FINISH, &[]));
    assert_eq!(
        constrained["unloading"]["unloaded_cars"], 2,
        "restrictions cannot rewrite performed unloading"
    );
    let next = assign_stock(&constrained["unloading"]["inventory"], at);
    assert_eq!(next["assigned_cars"], 0);
    assert_eq!(next["unfilled_cars"], 2);
    let rejected = next["batches"][0]["orders"][0]["rejected"]
        .as_array()
        .unwrap();
    assert!(rejected.iter().any(|row| {
        row["car"] == "1" && row["reason"] == "mechanical" && row["disposition"] == "repair_only"
    }));
    assert!(rejected.iter().any(|row| {
        row["car"] == "2" && row["reason"] == "site_not_permitted" && row["site"] == "19"
    }));
    let mut unreported = scenario;
    unreported["unloading"]["inventory"] = json!([]);
    let no_facts = parsed(run("no-equipment-facts", &unreported, FINISH, &[]));
    assert_eq!(no_facts["unloading"]["reported_empty_cars"], 2);
    assert!(
        no_facts["unloading"]["inventory"]
            .as_array()
            .unwrap()
            .is_empty(),
        "unloading cannot invent car type or clearance"
    );
    eprintln!(
        "destination stock fills the next order; absent facts, repair-only cars and site restrictions remain binding"
    );
}

#[test]
fn customer_work_rejects_wrong_destinations_duplicate_cars_and_authored_arrival_claims() {
    for (pointer, value, reason) in [
        (
            "/unloading/sites/0/yard",
            json!(2),
            "site differs from the shipment destination",
        ),
        ("/unloading/sites/0/spots", json!(0), "has no spots"),
        (
            "/unloading/jobs/1/car",
            json!(1),
            "car is repeated or has no loaded release",
        ),
        (
            "/unloading/jobs/0/unload_ms",
            json!(0),
            "durations must be positive",
        ),
        (
            "/unloading/inventory/0/car",
            json!(24),
            "unloading inventory car has no unloading job",
        ),
    ] {
        let mut scenario = fixture();
        *scenario.pointer_mut(pointer).unwrap() = value;
        refused(run("bad-program", &scenario, FINISH, &[]), reason);
    }
    for stock in ["assigned", "loaded"] {
        let mut reassigned = fixture();
        reassigned["unloading"]["inventory"][0]["stock"] = json!(stock);
        reassigned["unloading"]["inventory"][0]["reported_ms"] = json!(99_000_000);
        reassigned["unloading"]["inventory"][0]["available_ms"] = json!(99_000_000);
        refused(
            run("later-stock-report", &reassigned, FINISH, &[]),
            "unloading inventory must be frozen by the loaded release",
        );
    }
    let mut authored = fixture();
    authored["unloading"]["jobs"][0]["arrival_ms"] = json!(1);
    refused(
        run("authored-arrival", &authored, FINISH, &[]),
        "unknown field `arrival_ms`",
    );
    eprintln!(
        "wrong yards, duplicate cars, zero work, unrelated or later reassigned stock and authored arrivals are refused"
    );
}
