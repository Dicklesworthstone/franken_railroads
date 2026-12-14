//! Empty positioning and loaded freight consume one physical fuel inventory.
//! Whole-lot prices and original FIFO offsets survive the phase boundary.
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const INPUT: &str = include_str!("../../fixtures/shortline/empty-fuel-journey.json");
const FINISH: i64 = 100_000_000;
const SUPPLIED: i64 = 1_000_000;
const EMPTY_REFUEL: i64 = 2_000_000;
const LOADED_REFUEL: i64 = 25_000_000;
const LOT_ML: u64 = 100_003;
const LOT_CENTS: u64 = 70_001;
const OPENING_ML: u64 = 400_006;
const OPENING_CENTS: i64 = 340_002;
const PURCHASE_ML: u64 = 100_000;
const PURCHASE_CENTS: i64 = 200_000;
const OPENING_CASH: i64 = 1_000_000;
const DENOMINATOR: u128 = 3_600_000;

fn path(tag: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-empty-fuel-{tag}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
    ))
}

fn input(tag: &str, value: &Value) -> PathBuf {
    let file = path(tag);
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
        "empty-to-loaded fuel execution failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn refused(output: Output, reason: &str) {
    assert!(
        !output.status.success(),
        "{reason}: invalid fuel execution succeeded"
    );
    assert!(
        output.stdout.is_empty(),
        "{reason}: refusal published a report"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("fuel"),
        "{reason}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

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
    assert!(
        !report["fuel"].is_null(),
        "report has no unified actual fuel prefix"
    );
    &report["fuel"]
}

fn rows<'a>(state: &'a Value, kind: &str) -> Vec<&'a Value> {
    state["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["kind"] == kind)
        .collect()
}

fn tank<'a>(state: &'a Value, locomotive: &str) -> &'a Value {
    state["tanks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["locomotive"] == locomotive)
        .unwrap_or_else(|| panic!("missing locomotive tank {locomotive}"))
}

fn pad(state: &Value, id: u32) -> &Value {
    state["pads"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == id)
        .unwrap_or_else(|| panic!("missing fuel pad {id}"))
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

fn empty_departure(report: &Value, train: &str) -> i64 {
    let row = report["commercial"]["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| {
            row["message"]["kind"] == "empty_departure_report" && row["message"]["train"] == train
        })
        .unwrap();
    integer(&row["at_ms"])
}

fn consumed(state: &Value, locomotive: &str) -> u64 {
    rows(state, "consumed")
        .into_iter()
        .filter(|row| row["locomotive"] == locomotive)
        .map(|row| quantity(&row["millilitres"]))
        .sum()
}

fn assert_exact_balance(report: &Value, until: i64) -> i64 {
    let state = fuel(report);
    let mut numerators = BTreeMap::<&str, u128>::new();
    let mut burnt = BTreeMap::<&str, u64>::new();
    for row in state["events"].as_array().unwrap() {
        assert!(
            integer(&row["committed_by"]["t"]) <= until,
            "future fuel event escaped its horizon"
        );
    }
    for row in rows(state, "consumed") {
        let locomotive = row["locomotive"].as_str().unwrap();
        let train = row["train"].as_str().unwrap();
        let (notch, rate) = match train {
            "50" => (7, 2801_u64),
            "51" | "52" | "1" | "2" | "3" | "4" => (8, 3601),
            other => panic!("unexpected physical fuel train {other}"),
        };
        assert_eq!(
            row["notch"], notch,
            "each phase must use its own admitted notch"
        );
        assert_eq!(quantity(&row["ml_per_hour"]), rate);
        assert_eq!(row["rate_id"], "synthetic-empty-and-loaded-fuel");
        assert_eq!(row["light_engine"], false);
        let from = integer(&row["from_ms"]);
        let to = integer(&row["to_ms"]);
        assert!(from < to);
        assert_eq!(row["committed_by"]["t"], to);
        *numerators.entry(locomotive).or_default() +=
            u128::from(rate) * u128::try_from(to - from).unwrap();
        *burnt.entry(locomotive).or_default() += quantity(&row["millilitres"]);
    }
    for locomotive in ["501", "502", "102", "103"] {
        let numerator = numerators.get(locomotive).copied().unwrap_or(0);
        assert_eq!(
            burnt.get(locomotive).copied().unwrap_or(0),
            u64::try_from(numerator / DENOMINATOR).unwrap()
        );
        assert_eq!(
            quantity(&tank(state, locomotive)["remainder"]),
            u64::try_from(numerator % DENOMINATOR).unwrap(),
            "phase handoff reset accrued fractional fuel for {locomotive}"
        );
    }
    let acquired: u64 = rows(state, "acquired")
        .into_iter()
        .map(|row| quantity(&row["millilitres"]))
        .sum();
    let burned: u64 = burnt.values().sum();
    let remaining: u64 = ["tanks", "pads"]
        .into_iter()
        .flat_map(|name| state[name].as_array().unwrap())
        .map(|row| quantity(&row["millilitres"]))
        .sum();
    assert_eq!(OPENING_ML + acquired, burned + remaining);
    assert_eq!(quantity(&state["consumed_ml"]), burned);

    // Original nonintegral-price lots remain ahead of the later purchase.
    // The purchase is a payable and stock, not a second opening or an expense.
    let first = burnt.get("501").copied().unwrap_or(0);
    let second = burnt.get("502").copied().unwrap_or(0);
    assert!(
        first < LOT_ML && second < LOT_ML,
        "fixture must retain the original lots"
    );
    let expense = i64::try_from(
        LOT_CENTS * first / LOT_ML
            + LOT_CENTS * second / LOT_ML
            + burnt.get("102").copied().unwrap_or(0)
            + burnt.get("103").copied().unwrap_or(0),
    )
    .unwrap();
    let totals = &book(report)["totals"];
    assert_eq!(quantity(&totals["opening"]["millilitres"]), OPENING_ML);
    assert_eq!(integer(&totals["opening"]["total_cents"]), OPENING_CENTS);
    assert_eq!(quantity(&totals["acquired"]["millilitres"]), acquired);
    assert_eq!(
        integer(&totals["acquired"]["total_cents"]),
        i64::try_from(2 * acquired).unwrap()
    );
    assert_eq!(quantity(&totals["consumed"]["millilitres"]), burned);
    assert_eq!(integer(&totals["consumed"]["total_cents"]), expense);
    assert_eq!(quantity(&totals["closing"]["millilitres"]), remaining);
    assert_eq!(
        integer(&totals["closing"]["total_cents"]),
        OPENING_CENTS + i64::try_from(2 * acquired).unwrap() - expense
    );
    assert_eq!(book(report)["gaps"], json!([]));
    assert_eq!(book(report)["complete"], true);
    assert_eq!(
        report["commercial"]["recognized_modeled_fuel_cost_cents"],
        expense
    );
    assert_eq!(closing_period(report)["closing_cash_cents"], OPENING_CASH);

    let payables: Vec<_> = closing_period(report)["open_items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["family"] == "fuel_purchase")
        .collect();
    if acquired == 0 {
        assert!(payables.is_empty());
    } else {
        assert_eq!(acquired, PURCHASE_ML);
        assert_eq!(
            payables.len(),
            1,
            "phase continuation duplicated the supplier payable"
        );
        assert_eq!(payables[0]["leg"], "fuel:supply:71");
        assert_eq!(payables[0]["closing_cents"], -PURCHASE_CENTS);
    }
    expense
}

#[test]
fn original_lots_and_fractional_stock_span_empty_transfers_and_loaded_freight() {
    let value: Value = serde_json::from_str(INPUT).unwrap();
    let file = input("continuation", &value);
    let whole = parsed(run(&file, FINISH, &[]));
    assert_eq!(whole["status"], "completed");
    let expense = assert_exact_balance(&whole, FINISH);
    let empty = &whole["empty_resources"]["fuel"];
    let loaded = &whole["onward"]["fuel"];
    assert!(!empty.is_null() && !loaded.is_null());
    assert_eq!(fuel(&whole), loaded);
    assert_eq!(
        loaded["movement_scope"],
        "empty_supply_incoming_onward_and_positioning"
    );
    let trains: BTreeSet<_> = rows(loaded, "consumed")
        .into_iter()
        .map(|row| row["train"].as_str().unwrap())
        .collect();
    assert_eq!(
        trains,
        BTreeSet::from(["50", "51", "52", "1", "2", "3", "4"])
    );
    let reused: BTreeSet<_> = rows(loaded, "consumed")
        .into_iter()
        .filter(|row| row["locomotive"] == "501")
        .map(|row| row["train"].as_str().unwrap())
        .collect();
    assert_eq!(reused, BTreeSet::from(["50", "52", "1", "3"]));
    assert_eq!(rows(loaded, "acquired").len(), 1);
    assert_eq!(rows(loaded, "refuelled").len(), 2);
    for event in empty["events"].as_array().unwrap() {
        assert_eq!(
            loaded["events"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|row| *row == event)
                .count(),
            1,
            "merged journal must include each actual empty event exactly once"
        );
    }

    let empty_quantity = consumed(empty, "501");
    assert!(empty_quantity > 0);
    assert_ne!(
        quantity(&tank(empty, "501")["remainder"]),
        0,
        "fixture must cross the phase boundary with accrued fractional fuel"
    );
    let first_loaded = rows(loaded, "consumed")
        .into_iter()
        .find(|row| row["train"] == "1" && quantity(&row["millilitres"]) > 0)
        .unwrap();
    let issue = book(&whole)["issues"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["committed_by"] == first_loaded["committed_by"])
        .unwrap();
    let fragment = &issue["fragments"][0];
    assert_eq!(
        fragment["lot"],
        json!({"kind":"opening","id":"opening:locomotive:501"})
    );
    assert_eq!(
        quantity(&fragment["from_ml"]),
        empty_quantity,
        "loaded work must continue the original cumulative-floor lot offset"
    );
    assert_eq!(fragment["acquired_by"]["t"], 0);
    assert_eq!(
        pad(empty, 2)["terminal_anchor"],
        pad(loaded, 2)["terminal_anchor"],
        "pad at an empty-only yard must survive into carried inventory"
    );
    assert_eq!(quantity(&pad(loaded, 2)["millilitres"]), 0);
    assert_eq!(
        quantity(&tank(loaded, "502")["millilitres"]),
        LOT_ML - consumed(empty, "502"),
        "engine unused after empty positioning must keep remaining stock"
    );
    assert_eq!(
        whole["commercial"]["revenue_less_modeled_fuel_cost_cents"],
        integer(&whole["commercial"]["recognized_cents"]) - expense
    );
    eprintln!(
        "one FIFO book and payable cover seven trains; lot offsets, fractional carry and an empty-only fuel pad survive loading"
    );
}

#[test]
fn empty_prefix_hides_future_seed_stock_and_checkpoint_resume_matches_full_run() {
    let value: Value = serde_json::from_str(INPUT).unwrap();
    let file = input("prefix", &value);
    let whole = parsed(run(&file, FINISH, &[]));
    let before_purchase = parsed(run(&file, SUPPLIED - 1, &[]));
    assert_exact_balance(&before_purchase, SUPPLIED - 1);
    assert!(rows(fuel(&before_purchase), "acquired").is_empty());
    assert_eq!(quantity(&pad(fuel(&before_purchase), 1)["millilitres"]), 0);

    let departure = empty_departure(&whole, "50");
    let before = parsed(run(&file, departure - 1, &[]));
    assert_exact_balance(&before, departure - 1);
    assert_eq!(quantity(&tank(fuel(&before), "501")["millilitres"]), LOT_ML);
    assert_eq!(quantity(&tank(fuel(&before), "502")["millilitres"]), LOT_ML);
    assert!(rows(fuel(&before), "consumed").is_empty());
    assert!(
        before["onward"]["fuel"].is_null() && before["physical"]["fuel"].is_null(),
        "private final empty stock must not appear in loaded observers before handoff"
    );

    let during = rows(&whole["empty_resources"]["fuel"], "consumed")
        .into_iter()
        .find(|row| row["train"] == "50")
        .map(|row| integer(&row["committed_by"]["t"]))
        .unwrap();
    assert!(during > departure && during < LOADED_REFUEL);
    let checkpoint = path("during-empty.snapshot");
    let prefix = parsed(run(
        &file,
        during,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    assert_exact_balance(&prefix, during);
    assert!(!rows(fuel(&prefix), "consumed").is_empty());
    assert!(prefix["onward"]["fuel"].is_null() && prefix["physical"]["fuel"].is_null());
    assert!(
        rows(fuel(&prefix), "refuelled")
            .iter()
            .all(|row| row["refuel"] != "82"),
        "later refuel cannot fund an earlier empty prefix"
    );
    assert_eq!(
        parsed(run(
            &file,
            FINISH,
            &["--resume", checkpoint.to_str().unwrap()]
        )),
        whole
    );
    eprintln!(
        "pre-purchase, pre-entry and mid-empty reports expose only committed stock; empty checkpoint resume reproduces the merged result"
    );
}

#[test]
fn future_empty_fuel_shortage_preserves_earlier_prefix_and_refuses_actual_entry() {
    let mut value: Value = serde_json::from_str(INPUT).unwrap();
    let baseline = parsed(run(&input("shortage-control", &value), FINISH, &[]));
    let departure = empty_departure(&baseline, "50");
    value["physical"]["fuel"]["tanks"][0]["opening_ml"] = json!(0);
    value["commercial"]["fuel"]["opening_values"][0]["total_cents"] = json!(0);
    let file = input("empty-shortage", &value);
    let early = parsed(run(&file, departure - 1, &[]));
    assert_eq!(quantity(&tank(fuel(&early), "501")["millilitres"]), 0);
    assert!(rows(fuel(&early), "consumed").is_empty());
    assert_eq!(rows(fuel(&early), "acquired").len(), 1);
    assert_eq!(
        integer(&book(&early)["totals"]["acquired"]["total_cents"]),
        PURCHASE_CENTS
    );
    assert_eq!(closing_period(&early)["closing_cash_cents"], OPENING_CASH);
    assert!(early["onward"]["fuel"].is_null());
    let failed_checkpoint = path("failed-entry.snapshot");
    refused(
        run(
            &file,
            departure,
            &["--checkpoint", failed_checkpoint.to_str().unwrap()],
        ),
        "first empty train has no physical fuel",
    );
    assert!(
        !failed_checkpoint.exists(),
        "fuel refusal published a checkpoint"
    );
    eprintln!(
        "a failed private handoff probe preserves earlier prefixes; actual empty entry enforces stock before publication"
    );
}

#[test]
fn refuel_between_phases_uses_actual_carried_location_and_empty_only_pad_is_real() {
    let value: Value = serde_json::from_str(INPUT).unwrap();
    let file = input("refuel-between-phases", &value);
    let before = parsed(run(&file, LOADED_REFUEL - 1, &[]));
    let after = parsed(run(&file, LOADED_REFUEL, &[]));
    assert_exact_balance(&before, LOADED_REFUEL - 1);
    assert_exact_balance(&after, LOADED_REFUEL);
    assert!(integer(&after["empty_resources"]["completed_ms"]) < LOADED_REFUEL);
    assert_eq!(
        quantity(&tank(fuel(&after), "501")["millilitres"]),
        quantity(&tank(fuel(&before), "501")["millilitres"]) + 20_000
    );
    assert_eq!(
        quantity(&pad(fuel(&after), 1)["millilitres"]) + 20_000,
        quantity(&pad(fuel(&before), 1)["millilitres"])
    );
    assert_eq!(
        book(&before)["totals"]["consumed"],
        book(&after)["totals"]["consumed"]
    );
    let transferred = rows(fuel(&after), "refuelled")
        .into_iter()
        .find(|row| row["refuel"] == "82")
        .unwrap();
    assert_eq!(transferred["committed_by"]["t"], LOADED_REFUEL);
    assert_eq!(transferred["pad"], 1);
    assert_eq!(transferred["locomotive"], "501");

    // The engine started at yard 2, but empty train 52 really left it at yard 1.
    // Resetting custody at loading would incorrectly accept this later refuel.
    let mut wrong_loaded_pad = value.clone();
    wrong_loaded_pad["physical"]["fuel"]["pads"][0]["yard"] = json!(2);
    let wrong = input("wrong-carried-pad", &wrong_loaded_pad);
    parsed(run(&wrong, LOADED_REFUEL - 1, &[]));
    refused(
        run(&wrong, LOADED_REFUEL, &[]),
        "refuel at obsolete starting yard",
    );

    // Yard 4 exists only in the empty program. It remains a physical pad,
    // checked against locomotive 502's real location at the refuel event.
    let mut wrong_empty_pad = value;
    wrong_empty_pad["physical"]["fuel"]["pads"][1]["yard"] = json!(1);
    let wrong = input("wrong-empty-pad", &wrong_empty_pad);
    parsed(run(&wrong, EMPTY_REFUEL - 1, &[]));
    refused(
        run(&wrong, EMPTY_REFUEL, &[]),
        "empty refuel at wrong physical pad",
    );
    eprintln!(
        "between-phase refill moves stock once at actual custody; empty-only and carried-location pad refusals occur at their real events"
    );
}
