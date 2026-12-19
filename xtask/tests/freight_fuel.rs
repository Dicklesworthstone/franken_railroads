//! Named power consumes stock; buying it, burning it and paying for it are
//! different events throughout the physical and commercial replay.
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FINISH: i64 = 100_000_000;
const SUPPLIED: i64 = 1_000_000;
const REFUELLED: i64 = 2_000_000;
const DEPARTURE: i64 = 25_800_000;
const PURCHASE_CENTS: i64 = 200_000;
const OPENING_CASH: i64 = 1_000_000;

fn path(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-fuel-{name}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn fixture() -> Value {
    let mut value: Value = serde_json::from_str(include_str!(
        "../../fixtures/shortline/commercial-journey.json"
    ))
    .unwrap();
    let powered: Value = serde_json::from_str(include_str!(
        "../../fixtures/shortline/powered-journey.json"
    ))
    .unwrap();
    value["physical"]["power"] = powered["physical"]["power"].clone();
    value["physical"]["power"]["assignments"] = json!([
        {"train":1,"units":[{"locomotive":101,"powered":true}]},
        {"train":2,"units":[{"locomotive":102,"powered":true}]},
        {"train":3,"units":[{"locomotive":101,"powered":true}]},
        {"train":4,"units":[{"locomotive":103,"powered":true}]}
    ]);
    // One ml/sec makes quantities independently checkable while retaining
    // fractional carry across tracks, meter boundaries and locomotive reuse.
    let rates = [3600_u64; 9];
    value["physical"]["fuel"] = json!({
        "rates":{"id":"synthetic-fuel","version":1,"ml_per_hour":rates},
        "tanks":[
            {"locomotive":101,"capacity_ml":1_000_000,"opening_ml":0},
            {"locomotive":102,"capacity_ml":1_000_000,"opening_ml":100_000},
            {"locomotive":103,"capacity_ml":1_000_000,"opening_ml":100_000}
        ],
        "pads":[{"id":1,"yard":1,"capacity_ml":1_000_000,"opening_ml":0}],
        "supplies":[{"id":71,"pad":1,"at_ms":SUPPLIED,"millilitres":100_000}],
        "refuels":[{"id":81,"pad":1,"locomotive":101,
                    "at_ms":REFUELLED,"millilitres":100_000}]
    });
    value["commercial"]["fuel"] = json!({
        "opening_values":[
            {"location":{"kind":"locomotive","id":102},"total_cents":100_000},
            {"location":{"kind":"locomotive","id":103},"total_cents":100_000}
        ],
        "supplies":[{"id":71,"supplier":"fuel-vendor","total_cents":PURCHASE_CENTS}]
    });
    value["commercial"]["management"]["opening_cash_cents"] = json!(OPENING_CASH);
    value["commercial"]["management"]["settlements"] = json!([]);
    value
}

fn input(name: &str, value: &Value) -> PathBuf {
    let file = path(name);
    fs::write(&file, serde_json::to_vec(value).unwrap()).unwrap();
    file
}

fn run(file: &Path, until: i64, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(file)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap()
}

fn parsed(output: Output) -> Value {
    assert!(
        output.status.success(),
        "fuel execution failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[path = "support/fuel_refusal.rs"]
mod fuel_refusal;
use fuel_refusal::refusal_prefix;

fn quantity(value: &Value) -> u64 {
    value.as_u64().unwrap_or_else(|| {
        value
            .as_str()
            .unwrap_or_else(|| panic!("missing exact quantity: {value}"))
            .parse()
            .unwrap()
    })
}

fn integer(value: &Value) -> i64 {
    value
        .as_i64()
        .unwrap_or_else(|| panic!("missing exact integer: {value}"))
}

fn fuel(report: &Value) -> &Value {
    if !report["fuel"].is_null() {
        &report["fuel"]
    } else if report["onward"]["fuel"].is_null() {
        &report["physical"]["fuel"]
    } else {
        &report["onward"]["fuel"]
    }
}

fn events<'a>(report: &'a Value, kind: &str) -> Vec<&'a Value> {
    fuel(report)["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["kind"] == kind)
        .collect()
}

fn tank<'a>(report: &'a Value, locomotive: &str) -> &'a Value {
    fuel(report)["tanks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["locomotive"] == locomotive)
        .unwrap()
}

fn book(report: &Value) -> &Value {
    &report["commercial"]["fuel"]
}

fn closing_period(report: &Value) -> &Value {
    report["commercial"]["management"]["periods"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
}

fn payable(report: &Value) -> &Value {
    closing_period(report)["open_items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["leg"] == "fuel:supply:71")
        .expect("actual acquisition creates one supplier payable")
}

fn assert_balance(report: &Value, until: i64) -> i64 {
    let state = fuel(report);
    assert_eq!(state["scope"], "powered_head_traversal");
    assert_eq!(state["basis"], "authored_synthetic_notch_rates");
    let mut consumed = BTreeMap::<&str, u64>::new();
    let mut durations = BTreeMap::<&str, u64>::new();
    for event in state["events"].as_array().unwrap() {
        assert!(integer(&event["committed_by"]["t"]) <= until);
    }
    for event in events(report, "consumed") {
        let locomotive = event["locomotive"].as_str().unwrap();
        *consumed.entry(locomotive).or_default() += quantity(&event["millilitres"]);
        let from = integer(&event["from_ms"]);
        let to = integer(&event["to_ms"]);
        assert!(from < to);
        assert_eq!(event["committed_by"]["t"], to);
        assert_eq!(event["notch"], 8);
        assert_eq!(event["rate_id"], "synthetic-fuel");
        assert_eq!(event["rate_version"], 1);
        assert_eq!(quantity(&event["ml_per_hour"]), 3600);
        assert_eq!(event["light_engine"], false);
        *durations.entry(locomotive).or_default() += u64::try_from(to - from).unwrap();
    }
    for (locomotive, duration) in durations {
        assert_eq!(consumed[locomotive], duration / 1000);
        assert_eq!(
            quantity(&tank(report, locomotive)["remainder"]),
            (duration % 1000) * 3600
        );
    }
    let burned: u64 = consumed.values().sum();
    let acquired: u64 = events(report, "acquired")
        .into_iter()
        .map(|row| quantity(&row["millilitres"]))
        .sum();
    let remaining: u64 = ["tanks", "pads"]
        .into_iter()
        .flat_map(|name| state[name].as_array().unwrap())
        .map(|row| quantity(&row["millilitres"]))
        .sum();
    assert_eq!(200_000 + acquired, burned + remaining);
    assert_eq!(quantity(&state["consumed_ml"]), burned);
    let totals = &book(report)["totals"];
    assert_eq!(quantity(&totals["opening"]["millilitres"]), 200_000);
    assert_eq!(quantity(&totals["acquired"]["millilitres"]), acquired);
    assert_eq!(quantity(&totals["consumed"]["millilitres"]), burned);
    assert_eq!(quantity(&totals["closing"]["millilitres"]), remaining);

    // Purchased stock costs two cents/ml, opening stock one cent/ml.
    // Transfer changes its location; actual consumption incurs the expense.
    let expense = i64::try_from(
        2 * consumed.get("101").copied().unwrap_or(0)
            + consumed.get("102").copied().unwrap_or(0)
            + consumed.get("103").copied().unwrap_or(0),
    )
    .unwrap();
    assert_eq!(integer(&totals["consumed"]["total_cents"]), expense);
    assert_eq!(integer(&totals["consumed"]["known_cents"]), expense);
    assert_eq!(
        integer(&totals["closing"]["total_cents"]),
        200_000 + i64::try_from(2 * acquired).unwrap() - expense
    );
    assert_eq!(
        report["commercial"]["recognized_modeled_fuel_cost_cents"],
        expense
    );
    expense
}

#[test]
fn named_power_burns_actual_head_time_and_reuses_one_conserved_tank() {
    let file = input("lifecycle", &fixture());
    let before = parsed(run(&file, SUPPLIED - 1, &[]));
    assert_eq!(assert_balance(&before, SUPPLIED - 1), 0);
    assert!(events(&before, "acquired").is_empty());
    assert!(events(&before, "refuelled").is_empty());
    assert_eq!(quantity(&tank(&before, "101")["millilitres"]), 0);

    let supplied = parsed(run(&file, SUPPLIED, &[]));
    assert_eq!(assert_balance(&supplied, SUPPLIED), 0);
    assert_eq!(events(&supplied, "acquired").len(), 1);
    assert_eq!(events(&supplied, "acquired")[0]["supply"], "71");
    assert_eq!(
        quantity(&fuel(&supplied)["pads"][0]["millilitres"]),
        100_000
    );
    assert_eq!(payable(&supplied)["closing_cents"], -PURCHASE_CENTS);
    assert_eq!(
        closing_period(&supplied)["closing_cash_cents"],
        OPENING_CASH
    );

    let refuelled = parsed(run(&file, REFUELLED, &[]));
    assert_eq!(assert_balance(&refuelled, REFUELLED), 0);
    assert_eq!(events(&refuelled, "refuelled").len(), 1);
    assert_eq!(events(&refuelled, "refuelled")[0]["refuel"], "81");
    assert_eq!(quantity(&tank(&refuelled, "101")["millilitres"]), 100_000);
    assert_eq!(quantity(&fuel(&refuelled)["pads"][0]["millilitres"]), 0);
    assert_eq!(payable(&refuelled)["closing_cents"], -PURCHASE_CENTS);

    let full = parsed(run(&file, FINISH, &[]));
    assert_eq!(full["status"], "completed");
    let expense = assert_balance(&full, FINISH);
    assert!(expense > 0 && expense < PURCHASE_CENTS);
    let burns = events(&full, "consumed");
    let trains: BTreeSet<_> = burns
        .iter()
        .map(|row| row["train"].as_str().unwrap())
        .collect();
    assert_eq!(trains, BTreeSet::from(["1", "2", "3", "4"]));
    let reused: BTreeSet<_> = burns
        .iter()
        .filter(|row| row["locomotive"] == "101")
        .map(|row| row["train"].as_str().unwrap())
        .collect();
    assert_eq!(reused, BTreeSet::from(["1", "3"]));
    assert_eq!(events(&full, "acquired").len(), 1);
    assert_eq!(events(&full, "refuelled").len(), 1);
    assert_eq!(full["commercial"]["recognized_cents"], 272_000);
    assert_eq!(
        full["commercial"]["revenue_less_modeled_fuel_cost_cents"],
        272_000 - expense
    );
    assert_eq!(payable(&full)["closing_cents"], -PURCHASE_CENTS);
    assert_eq!(closing_period(&full)["closing_cash_cents"], OPENING_CASH);
}

#[test]
fn fuel_shortage_refuses_the_actual_entry_without_poisoning_an_earlier_prefix() {
    let mut value = fixture();
    value["physical"]["fuel"]["refuels"] = json!([]);
    let file = input("shortage", &value);
    let control: Value =
        serde_json::from_str(include_str!("../../fixtures/shortline/fuel-journey.json")).unwrap();
    let full = parsed(run(&input("published-fuel", &control), FINISH, &[]));
    let entry = events(&full, "consumed")
        .into_iter()
        .find(|e| e["locomotive"] == "101")
        .unwrap();
    assert_eq!(entry["from_ms"], DEPARTURE);
    // The fixture burns 1 ml/s with no meter interrupting the first passage.
    let duration = u64::try_from(integer(&entry["to_ms"]) - DEPARTURE).unwrap();
    let required = format!("required_ml={}", duration.div_ceil(1000));
    let unit = format!("unit={}", entry["unit"]);
    let fields = [
        "locomotive=101",
        "train=1",
        "available_ml=0",
        &required,
        &unit,
    ];
    let early = refusal_prefix(
        &file,
        DEPARTURE,
        "onward physical",
        "TankShortage",
        "Movement",
        &fields,
    );
    assert_eq!(assert_balance(&early, DEPARTURE - 1), 0);
    assert_eq!(quantity(&tank(&early, "101")["millilitres"]), 0);
    assert_eq!(quantity(&fuel(&early)["pads"][0]["millilitres"]), 100_000);
    // With onward services removed the incoming replay owns the same guard.
    value["physical"]["onward"] = json!([]);
    for key in ["duties", "assignments"] {
        value["physical"]["power"][key]
            .as_array_mut()
            .unwrap()
            .retain(|r| r["train"].as_u64().unwrap() <= 2);
    }
    let incoming = refusal_prefix(
        &input("incoming-shortage", &value),
        DEPARTURE,
        "physical",
        "TankShortage",
        "Movement",
        &fields,
    );
    assert_eq!(quantity(&tank(&incoming, "101")["millilitres"]), 0);
    assert_eq!(payable(&early)["closing_cents"], -PURCHASE_CENTS);
    assert_eq!(closing_period(&early)["closing_cash_cents"], OPENING_CASH);
}

#[test]
fn refuelling_requires_the_actual_pad_and_an_unheld_locomotive() {
    let mut remote = fixture();
    remote["physical"]["fuel"]["pads"][0]["yard"] = json!(2);
    refusal_prefix(
        &input("remote-pad", &remote),
        REFUELLED,
        "onward physical",
        "RefuelLocation",
        "Grant",
        &["locomotive=101", "pad=1"],
    );

    let mut held = fixture();
    held["physical"]["fuel"]["tanks"][0]["opening_ml"] = json!(100_000);
    held["physical"]["fuel"]["refuels"][0]["at_ms"] = json!(DEPARTURE + 1);
    held["commercial"]["fuel"]["opening_values"]
        .as_array_mut()
        .unwrap()
        .push(json!({"location":{"kind":"locomotive","id":101},"total_cents":100_000}));
    refusal_prefix(
        &input("held-unit", &held),
        DEPARTURE + 1,
        "onward physical",
        "LocomotiveHeld",
        "Grant",
        &["locomotive=101", "train=1"],
    );

    let mut same_tick = fixture();
    same_tick["physical"]["fuel"]["refuels"][0]["at_ms"] = json!(DEPARTURE);
    refusal_prefix(
        &input("same-tick-refuel", &same_tick),
        DEPARTURE,
        "onward physical",
        "TankShortage",
        "Movement",
        &["locomotive=101", "train=1", "available_ml=0"],
    );

    let mut late = fixture();
    late["physical"]["fuel"]["supplies"][0]["at_ms"] = json!(REFUELLED + 1);
    let prior = refusal_prefix(
        &input("late-pad", &late),
        REFUELLED,
        "onward physical",
        "PadShortage",
        "Grant",
        &["pad=1", "available_ml=0", "requested_ml=100000"],
    );
    assert!(events(&prior, "acquired").is_empty());
    late["physical"]["fuel"]["supplies"][0]["at_ms"] = json!(REFUELLED);
    let supplied = parsed(run(&input("just-in-time-pad", &late), REFUELLED, &[]));
    assert_eq!(events(&supplied, "acquired").len(), 1);
    assert_eq!(events(&supplied, "refuelled").len(), 1);
    assert_eq!(quantity(&tank(&supplied, "101")["millilitres"]), 100_000);
    assert_eq!(quantity(&fuel(&supplied)["pads"][0]["millilitres"]), 0);
}

#[test]
fn buying_and_burning_fuel_do_not_move_cash_until_the_supplier_payment() {
    let mut value = fixture();
    let control = parsed(run(&input("cash-control", &value), FINISH, &[]));
    let expense = assert_balance(&control, FINISH);
    value["commercial"]["management"]["settlements"] = json!([
        {"kind":"cash_moved","transfer":"fuel-payment","party":"fuel-vendor",
         "at_ms":80_000_000,"cents":-PURCHASE_CENTS},
        {"kind":"cash_applied","id":"fuel-application","transfer":"fuel-payment",
         "leg":"fuel:supply:71","at_ms":80_000_001,"cents":PURCHASE_CENTS}
    ]);
    let file = input("cash-payment", &value);
    let before = parsed(run(&file, 79_999_999, &[]));
    assert_eq!(closing_period(&before)["closing_cash_cents"], OPENING_CASH);
    let transferred = parsed(run(&file, 80_000_000, &[]));
    assert_eq!(
        closing_period(&transferred)["closing_cash_cents"],
        OPENING_CASH - PURCHASE_CENTS
    );
    assert_eq!(
        closing_period(&transferred)["unapplied"][0]["remaining_cents"],
        -PURCHASE_CENTS
    );
    assert_eq!(payable(&transferred)["closing_cents"], -PURCHASE_CENTS);

    let paid = parsed(run(&file, FINISH, &[]));
    assert_eq!(assert_balance(&paid, FINISH), expense);
    assert_eq!(fuel(&paid), fuel(&control));
    assert_eq!(book(&paid), book(&control));
    assert_eq!(
        closing_period(&paid)["closing_cash_cents"],
        OPENING_CASH - PURCHASE_CENTS
    );
    assert_eq!(closing_period(&paid)["payments_cents"], PURCHASE_CENTS);
    assert_eq!(closing_period(&paid)["unapplied"], json!([]));
    assert_eq!(payable(&paid)["cash_applied_cents"], -PURCHASE_CENTS);
    assert_eq!(payable(&paid)["closing_cents"], 0);
    assert_eq!(
        paid["commercial"]["management"]["periods"][0],
        control["commercial"]["management"]["periods"][0]
    );
    assert_eq!(
        closing_period(&paid)["open_items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["family"] == "fuel_purchase")
            .count(),
        1,
        "opening stock, refuels and consumption must not create supplier obligations"
    );
}

#[test]
fn meter_partitions_preserve_fractional_stock_value_and_checkpoint_replay() {
    let mut value = fixture();
    let control = parsed(run(&input("meter-control", &value), FINISH, &[]));
    value["physical"]["fuel"]["meter_at_ms"] = json!([
        DEPARTURE + 1,
        DEPARTURE + 999,
        DEPARTURE + 1001,
        DEPARTURE + 100_001,
        DEPARTURE + 200_003
    ]);
    let file = input("metered", &value);
    let full = parsed(run(&file, FINISH, &[]));
    assert_eq!(
        assert_balance(&full, FINISH),
        assert_balance(&control, FINISH)
    );
    assert_eq!(fuel(&full)["tanks"], fuel(&control)["tanks"]);
    assert_eq!(fuel(&full)["pads"], fuel(&control)["pads"]);
    assert_eq!(book(&full)["totals"], book(&control)["totals"]);
    assert_eq!(
        full["commercial"]["management"],
        control["commercial"]["management"]
    );
    for field in [
        "car_departures",
        "destination_arrivals",
        "committed_transfers",
    ] {
        assert_eq!(full["onward"][field], control["onward"][field]);
    }
    assert!(events(&full, "consumed").len() > events(&control, "consumed").len());
    let at = DEPARTURE + 1001;
    let checkpoint = path("meter.snapshot");
    let name = checkpoint.to_str().unwrap();
    let prefix = parsed(run(&file, at, &["--checkpoint", name]));
    assert_balance(&prefix, at);
    assert_eq!(parsed(run(&file, FINISH, &["--resume", name])), full);
}

#[test]
fn unknown_purchase_basis_keeps_quantities_and_exposes_an_incomplete_cost() {
    let mut value = fixture();
    let control = parsed(run(&input("basis-control", &value), FINISH, &[]));
    value["commercial"]["fuel"]["supplies"][0]["total_cents"] = Value::Null;
    let unknown = parsed(run(&input("unknown-basis", &value), FINISH, &[]));
    assert_eq!(fuel(&unknown), fuel(&control));
    for total in ["opening", "acquired", "consumed", "closing"] {
        assert_eq!(
            book(&unknown)["totals"][total]["millilitres"],
            book(&control)["totals"][total]["millilitres"]
        );
    }
    assert!(book(&unknown)["totals"]["acquired"]["total_cents"].is_null());
    assert!(book(&unknown)["totals"]["consumed"]["total_cents"].is_null());
    assert!(unknown["commercial"]["recognized_modeled_fuel_cost_cents"].is_null());
    assert!(unknown["commercial"]["revenue_less_modeled_fuel_cost_cents"].is_null());
    assert!(
        closing_period(&unknown)["open_items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["family"] != "fuel_purchase"),
        "an unknown supplier price cannot become a zero-price obligation"
    );
    assert_eq!(closing_period(&unknown)["closing_cash_cents"], OPENING_CASH);
}

#[test]
fn a_management_close_meters_moving_heads_and_assigns_each_issue_to_one_period() {
    let mut value = fixture();
    let control = parsed(run(&input("period-control", &value), FINISH, &[]));
    let close = DEPARTURE + 1001;
    assert!(
        events(&control, "consumed")
            .iter()
            .any(|row| integer(&row["from_ms"]) < close && close < integer(&row["to_ms"])),
        "the close must fall inside a real head traversal"
    );
    assert!(value["physical"]["fuel"]["meter_at_ms"].is_null());
    value["commercial"]["management"]["close_ms"] = json!([close, FINISH]);
    let file = input("period-close", &value);
    let before = parsed(run(&file, close - 1, &[]));
    let at_close = parsed(run(&file, close, &[]));
    let closing_cost = assert_balance(&at_close, close);
    assert!(closing_cost > assert_balance(&before, close - 1));
    assert!(
        events(&at_close, "consumed")
            .iter()
            .any(|row| row["to_ms"] == close),
        "the financial close itself must meter the active head interval"
    );

    let full = parsed(run(&file, FINISH, &[]));
    assert_eq!(
        assert_balance(&full, FINISH),
        assert_balance(&control, FINISH)
    );
    assert_eq!(fuel(&full)["tanks"], fuel(&control)["tanks"]);
    assert_eq!(fuel(&full)["pads"], fuel(&control)["pads"]);
    assert_eq!(book(&full)["totals"], book(&control)["totals"]);
    assert_eq!(book(&full)["gaps"], json!([]));
    assert_eq!(book(&full)["complete"], true);
    for issue in book(&full)["issues"].as_array().unwrap() {
        let from = integer(&issue["from"]);
        let to = integer(&issue["to"]);
        assert!(!(from < close && close < to), "unmetered period straddle");
        assert_eq!(issue["committed_by"]["t"], to);
        let expected = if to <= close {
            json!({"after":null,"through":close})
        } else {
            assert!(from >= close);
            json!({"after":close,"through":FINISH})
        };
        assert_eq!(issue["period"], expected);
    }
    let mut before_ml = 0;
    let mut before_cents = 0;
    let mut after_ml = 0;
    let mut after_cents = 0;
    for group in book(&full)["groups"].as_array().unwrap() {
        let ml = quantity(&group["value"]["millilitres"]);
        let cents = integer(&group["value"]["total_cents"]);
        if group["period"]["through"] == close {
            assert!(group["period"]["after"].is_null());
            before_ml += ml;
            before_cents += cents;
        } else {
            assert_eq!(group["period"], json!({"after":close,"through":FINISH}));
            after_ml += ml;
            after_cents += cents;
        }
    }
    assert!(before_ml > 0 && after_ml > 0);
    assert_eq!(
        before_ml,
        quantity(&book(&at_close)["totals"]["consumed"]["millilitres"])
    );
    assert_eq!(before_cents, closing_cost);
    assert_eq!(
        before_ml + after_ml,
        quantity(&book(&full)["totals"]["consumed"]["millilitres"])
    );
    assert_eq!(
        before_cents + after_cents,
        integer(&book(&full)["totals"]["consumed"]["total_cents"])
    );
}

#[test]
fn fuel_crew_and_contracted_handling_share_one_operating_cost_projection() {
    let mut value = fixture();
    let terms: Value = serde_json::from_str(include_str!(
        "../../fixtures/shortline/terminal-handling-journey.json"
    ))
    .unwrap();
    value["physical"]["crew"] = terms["physical"]["crew"].clone();
    value["commercial"]["crew_pay"] = terms["commercial"]["crew_pay"].clone();
    value["commercial"]["terminal_handling"] = terms["commercial"]["terminal_handling"].clone();
    let complete = parsed(run(&input("all-operating-costs", &value), FINISH, &[]));
    let burned = assert_balance(&complete, FINISH);
    let wages = integer(&complete["commercial"]["recognized_crew_cost_cents"]);
    let handling = integer(&complete["commercial"]["recognized_terminal_handling_cost_cents"]);
    assert!(wages > 0);
    assert_eq!(handling, 3_800);
    assert_eq!(
        complete["commercial"]["recognized_operating_cost_cents"],
        wages + handling + burned
    );
    assert_eq!(
        complete["commercial"]["revenue_less_recorded_operating_cost_cents"],
        272_000 - wages - handling - burned
    );
    assert_eq!(
        complete["commercial"]["operating_cost_scope"],
        json!([
            "actual_crew_pay",
            "contracted_terminal_handling",
            "modeled_powered_head_fuel"
        ])
    );
    assert_eq!(
        closing_period(&complete)["closing_cash_cents"],
        OPENING_CASH
    );

    value["commercial"]["fuel"]["supplies"][0]["total_cents"] = Value::Null;
    let incomplete = parsed(run(
        &input("incomplete-operating-cost", &value),
        FINISH,
        &[],
    ));
    assert_eq!(
        incomplete["commercial"]["recognized_crew_cost_cents"],
        wages
    );
    assert_eq!(
        incomplete["commercial"]["recognized_terminal_handling_cost_cents"],
        handling
    );
    assert!(incomplete["commercial"]["recognized_operating_cost_cents"].is_null());
    assert!(incomplete["commercial"]["revenue_less_recorded_operating_cost_cents"].is_null());
}

#[test]
fn empty_engine_cannot_refuel_at_its_future_loaded_origin() {
    let mut value: Value = serde_json::from_str(include_str!(
        "../../fixtures/shortline/empty-fuel-journey.json"
    ))
    .unwrap();
    let refuel = value["physical"]["fuel"]["refuels"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["id"] == 82)
        .unwrap();
    refuel["at_ms"] = json!(2_000_000);
    let file = input("future-loaded-pad", &value);
    let earlier = refusal_prefix(
        &file,
        2_000_000,
        "empty resource",
        "RefuelLocation",
        "Grant",
        &["locomotive=501", "pad=1"],
    );
    assert!(events(&earlier, "refuelled").is_empty());
}
