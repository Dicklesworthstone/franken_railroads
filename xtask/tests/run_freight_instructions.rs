//! Canonical shipping admission consumes delivered loading evidence and the
//! physical payload, then preserves that binding through recovery and billing.
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

const MILL: &str = include_str!("../../fixtures/shortline/mill-supply-journey.json");
const LEGACY: &str = include_str!("../../fixtures/shortline/commercial-journey.json");

fn mill() -> Value {
    serde_json::from_str(MILL).unwrap()
}

fn path(tag: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-instructions-{tag}-{}.json",
        std::process::id()
    ))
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

fn refused(output: Output, case: &str) {
    assert!(!output.status.success(), "invalid {case} was accepted");
    assert!(output.stdout.is_empty(), "invalid {case} emitted a report");
    assert!(!output.stderr.is_empty(), "invalid {case} lacks a reason");
}

fn events<'a>(report: &'a Value, kind: &str) -> Vec<&'a Value> {
    report["commercial"]["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["message"]["kind"] == kind)
        .collect()
}

#[test]
fn delivered_loading_and_canonical_instructions_remain_joined_to_each_charge() {
    let report = parsed(run("lineage", &mill(), 100_000_000, &[]));
    let c = &report["commercial"];
    let allocation = events(&report, "empty_allocation")[0];
    let order = &allocation["message"]["orders"][0];
    let loaded = events(&report, "loaded");
    let instructions = events(&report, "shipping_instructions");
    assert_eq!(loaded.len(), 2);
    assert_eq!(instructions.len(), 2);
    assert_eq!(c["released_cars"].as_array().unwrap().len(), 2);
    for (index, car) in c["released_cars"].as_array().unwrap().iter().enumerate() {
        let completion = loaded
            .iter()
            .find(|row| row["message"]["car"] == car["car"])
            .unwrap();
        let message = instructions
            .iter()
            .find(|row| row["message"]["car"] == car["car"])
            .unwrap();
        let binding = &car["instruction"];
        assert_eq!(binding, &message["message"]["instruction"]);
        assert_eq!(binding["order"], order["order"]);
        assert_eq!(car["order"], order["order"]);
        assert_eq!(car["shipment"], order["shipment"]);
        assert_eq!(
            binding["shipment"].as_u64().unwrap().to_string(),
            car["shipment"].as_str().unwrap()
        );
        assert_eq!(binding["load_kg"], 90_000);
        assert_eq!(binding["ready_ms"], [16_900_000, 23_800_000][index]);
        assert_eq!(binding["released_ms"], car["released_ms"]);
        assert_eq!(binding["instructions_by"]["t"], message["at_ms"]);
        let evidence = &binding["loading"];
        assert_eq!(evidence["source"], completion["message"]["source"]);
        assert_eq!(
            evidence["completed_ms"],
            completion["message"]["completed_ms"]
        );
        assert_eq!(evidence["recorded_by"]["t"], completion["at_ms"]);
        assert_ne!(evidence["source"], "0".repeat(64));
        let car_id = car["car"].as_str().unwrap().parse::<u64>().unwrap();
        let charges: Vec<_> = c["charges"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|charge| charge["car"].as_u64() == Some(car_id))
            .collect();
        assert_eq!(charges.len(), 2);
        for charge in charges {
            assert_eq!(charge["shipment"], binding["shipment"]);
            assert_eq!(charge["quote"], car["quote"]);
            assert_eq!(charge["itinerary"], car["itinerary"]);
            assert_eq!(charge["arrival"], car["arrival"]);
            assert_eq!(charge["earned_ms"], car["arrival"]["t"]);
        }
    }
    assert_eq!(report["replacements"], 1);
    assert_eq!(c["recognized_cents"], 272_000);
    assert_eq!(c["management"]["periods"][1]["closing_cash_cents"], 90_000);
    eprintln!(
        "each physical payload keeps one canonical source and instruction through destination charging"
    );
}

#[test]
fn loading_report_lag_delays_knowledge_and_instruction_without_changing_ready_time() {
    let input = mill();
    let original = parsed(run("no-lag", &input, 100_000_000, &[]));
    let mut lagged = input;
    lagged["commercial"]["supply"]["loading_report_lag_ms"] = json!(60_000);
    let actual = parsed(run("lagged", &lagged, 100_000_000, &[]));
    let old_loaded = events(&original, "loaded");
    let new_loaded = events(&actual, "loaded");
    for index in 0..2 {
        assert_eq!(
            new_loaded[index]["at_ms"].as_i64().unwrap(),
            old_loaded[index]["at_ms"].as_i64().unwrap() + 60_000
        );
        assert_eq!(
            new_loaded[index]["message"]["completed_ms"],
            old_loaded[index]["message"]["completed_ms"]
        );
        assert_ne!(
            new_loaded[index]["message"]["source"],
            old_loaded[index]["message"]["source"]
        );
        let old = &original["commercial"]["released_cars"][index];
        let new = &actual["commercial"]["released_cars"][index];
        assert_eq!(
            new["released_ms"].as_i64().unwrap(),
            old["released_ms"].as_i64().unwrap() + 60_000
        );
        assert_eq!(
            new["instruction"]["ready_ms"],
            old["instruction"]["ready_ms"]
        );
        assert_eq!(
            new["instruction"]["instructions_by"]["t"],
            new["released_ms"]
        );
        assert_ne!(
            new["instruction"]["identity"],
            old["instruction"]["identity"]
        );
    }
    assert_eq!(actual["commercial"]["recognized_cents"], 272_000);
    assert_eq!(
        actual["commercial"]["management"],
        original["commercial"]["management"]
    );
    assert_eq!(actual["replacements"], 1);
    eprintln!(
        "report lag changes delivered evidence and release identity while keeping actual readiness intact"
    );
}

#[test]
fn future_loading_reports_and_instructions_do_not_leak_across_a_prefix() {
    let mut input = mill();
    input["commercial"]["supply"]["loading_report_lag_ms"] = json!(60_000);
    for (case, at, loaded, instructed) in [
        ("actual-first-completion", 16_900_000, 0, 0),
        ("before-first-report", 16_959_999, 0, 0),
        ("at-first-report", 16_960_000, 1, 0),
        ("before-first-instructions", 17_079_999, 1, 0),
        ("at-first-instructions", 17_080_000, 1, 1),
        ("actual-second-completion", 23_800_000, 1, 1),
        ("at-second-report", 23_860_000, 2, 1),
    ] {
        let r = parsed(run(case, &input, at, &[]));
        assert_eq!(events(&r, "loaded").len(), loaded, "{case}");
        assert_eq!(
            events(&r, "shipping_instructions").len(),
            instructed,
            "{case}"
        );
        assert_eq!(
            r["commercial"]["released_cars"].as_array().unwrap().len(),
            instructed,
            "{case}"
        );
        assert_eq!(r["commercial"]["recognized_cents"], 0);
        assert_eq!(r["commercial"]["charges"], json!([]));
    }
    eprintln!(
        "completed work becomes usable only at report delivery, then at the shipper instruction"
    );
}

#[test]
fn per_car_pricing_still_admits_the_physical_payload_and_legacy_loads_stay_compatible() {
    let mut input = mill();
    input["commercial"]["offers"][0]["rate"]["linehaul"] =
        json!({"basis":"per_car","cents":135_000});
    let r = parsed(run("per-car", &input, 100_000_000, &[]));
    for car in r["commercial"]["released_cars"].as_array().unwrap() {
        assert_eq!(car["instruction"]["load_kg"], 90_000);
        assert_eq!(car["instruction"]["loading"]["load_kg"], 90_000);
    }
    assert_eq!(r["commercial"]["recognized_cents"], 272_000);
    let legacy = parsed(run(
        "legacy",
        &serde_json::from_str(LEGACY).unwrap(),
        100_000_000,
        &[],
    ));
    assert_eq!(legacy["commercial"]["recognized_cents"], 272_000);
    for car in legacy["commercial"]["released_cars"].as_array().unwrap() {
        assert!(car["instruction"].is_null());
    }
    eprintln!("physical kilograms come from the roster even when the price contains no weight");
}

#[test]
fn zero_lag_and_reordered_supply_tables_keep_the_same_canonical_bindings() {
    let input = mill();
    let expected = parsed(run("canonical", &input, 100_000_000, &[]));
    let mut reordered = input;
    reordered["commercial"]["supply"]["loading_report_lag_ms"] = json!(0);
    for field in ["cars", "yards", "sites", "moves"] {
        reordered["commercial"]["supply"]["pool"][field]
            .as_array_mut()
            .unwrap()
            .reverse();
    }
    for field in ["loading_sites", "move_reports", "instructions", "inventory"] {
        reordered["commercial"]["supply"][field]
            .as_array_mut()
            .unwrap()
            .reverse();
    }
    reordered["commercial"]["orders"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let actual = parsed(run("reordered", &reordered, 100_000_000, &[]));
    assert_eq!(actual["commercial"], expected["commercial"]);
    assert_eq!(actual["terminal_service"], expected["terminal_service"]);
    eprintln!(
        "default zero lag and canonical table ordering preserve receipt identity and physical execution"
    );
}

#[test]
fn a_checkpoint_before_report_delivery_replays_canonical_instructions_once() {
    let mut input = mill();
    input["commercial"]["supply"]["loading_report_lag_ms"] = json!(60_000);
    let checkpoint = path("checkpoint");
    let name = checkpoint.to_str().unwrap();
    let prefix = parsed(run(
        "checkpoint-input",
        &input,
        16_959_999,
        &["--checkpoint", name],
    ));
    assert!(events(&prefix, "loaded").is_empty());
    assert!(events(&prefix, "shipping_instructions").is_empty());
    let saved = fs::read(&checkpoint).unwrap();
    let resumed = parsed(run(
        "checkpoint-input",
        &input,
        100_000_000,
        &["--resume", name],
    ));
    assert_eq!(
        resumed,
        parsed(run("checkpoint-input", &input, 100_000_000, &[]))
    );
    assert_eq!(events(&resumed, "shipping_instructions").len(), 2);
    assert_eq!(
        resumed["commercial"]["charges"].as_array().unwrap().len(),
        4
    );
    input["commercial"]["supply"]["loading_report_lag_ms"] = json!(60_001);
    refused(
        run("checkpoint-input", &input, 100_000_000, &["--resume", name]),
        "changed delivered loading history",
    );
    assert_eq!(saved, fs::read(checkpoint).unwrap());
    eprintln!("resume cannot duplicate the admitted payload or substitute later loading knowledge");
}

#[test]
fn report_delay_cannot_overflow_time_or_move_instructions_outside_the_order() {
    for (case, delay) in [("outside-order", 7_000_000), ("overflow", u64::MAX)] {
        let mut input = mill();
        input["commercial"]["supply"]["loading_report_lag_ms"] = json!(delay);
        refused(run(case, &input, 100_000_000, &[]), case);
    }
    eprintln!(
        "delivery delay preserves exact tick arithmetic and the accepted half-open order window"
    );
}

#[test]
fn zero_instruction_delay_releases_at_report_delivery_after_the_loading_phase() {
    let mut input = mill();
    input["commercial"]["supply"]["loading_report_lag_ms"] = json!(60_000);
    input["commercial"]["supply"]["instructions"][0]["instruction_delay_ms"] = json!(0);
    let before = parsed(run("zero-delay-before", &input, 16_959_999, &[]));
    assert!(events(&before, "loaded").is_empty());
    assert!(events(&before, "shipping_instructions").is_empty());
    assert_eq!(before["commercial"]["released_cars"], json!([]));

    let at = parsed(run("zero-delay-at", &input, 16_960_000, &[]));
    let loading = events(&at, "loaded");
    let instructions = events(&at, "shipping_instructions");
    assert_eq!(loading.len(), 1);
    assert_eq!(instructions.len(), 1);
    assert_eq!(loading[0]["at_ms"], 16_960_000);
    assert_eq!(instructions[0]["at_ms"], 16_960_000);
    let released = &at["commercial"]["released_cars"][0];
    let binding = &released["instruction"];
    assert_eq!(released["released_ms"], 16_960_000);
    assert_eq!(binding["ready_ms"], 16_900_000);
    assert_eq!(binding["loading"]["recorded_by"]["t"], 16_960_000);
    assert_eq!(binding["instructions_by"]["t"], 16_960_000);
    assert!(
        binding["loading"]["recorded_by"]["phase"].as_u64().unwrap()
            < binding["instructions_by"]["phase"].as_u64().unwrap()
    );
    assert_eq!(at["commercial"]["charges"], json!([]));

    let complete = parsed(run("zero-delay-complete", &input, 100_000_000, &[]));
    assert_eq!(events(&complete, "shipping_instructions").len(), 2);
    assert_eq!(complete["commercial"]["recognized_cents"], 272_000);
    eprintln!("same-tick instruction follows the delivered loading fact without inventing a delay");
}
