//! Empty allocation reaches the physical kernel before finite shipper work.
//! These tests use the actual command path, real force/occupancy admission and
//! committed car boundaries; no authored arrival can stand in for execution.
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

const INPUT: &str = include_str!("../../fixtures/shortline/physical-empty-supply.json");

fn path(tag: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("physical-empty-{tag}-{}.json", std::process::id()))
}
fn input() -> Value {
    serde_json::from_str(INPUT).unwrap()
}
fn run(tag: &str, value: &Value, until: i64, extra: &[&str]) -> Output {
    let scenario = path(tag);
    fs::write(&scenario, serde_json::to_vec(value).unwrap()).unwrap();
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
fn messages<'a>(report: &'a Value, kind: &str) -> Vec<&'a Value> {
    report["commercial"]["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["message"]["kind"] == kind)
        .collect()
}
fn released<'a>(report: &'a Value, car: &str) -> &'a Value {
    report["commercial"]["released_cars"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .expect("released named car")
}
fn refusal(value: &Value, reason: &str) {
    let output = run("refusal", value, 100_000_000, &[]);
    assert!(
        !output.status.success(),
        "invalid physical empty program was accepted"
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains(reason), "expected {reason} in {error}");
}

#[test]
fn physical_empty_supply_lifecycle() {
    let value = input();
    let final_report = parsed(run("full", &value, 100_000_000, &[]));
    let departures = messages(&final_report, "empty_departure_report");
    let arrivals = messages(&final_report, "empty_arrival_report");
    assert_eq!(
        departures.len(),
        1,
        "one optimizer-selected remote movement"
    );
    assert_eq!(
        arrivals.len(),
        1,
        "one committed setout for its entire named cut"
    );
    let depart = &departures[0]["message"];
    let arrive = &arrivals[0]["message"];
    assert_eq!(depart["basis"], "physical_replay");
    assert_eq!(arrive["basis"], "physical_replay");
    assert_eq!(depart["cars"], json!(["2"]));
    assert_eq!(depart["cars"], arrive["cars"]);
    assert_eq!(depart["source"], arrive["source"]);
    assert_eq!(depart["train"], "51");
    assert_eq!(depart["from"], 4);
    assert_eq!(depart["to"], 1);
    assert_eq!(departures[0]["at_ms"], depart["committed_by"]["t"]);
    assert_eq!(arrivals[0]["at_ms"], arrive["setout_by"]["t"]);
    let departed = departures[0]["at_ms"].as_i64().unwrap();
    let arrived = arrive["arrival_by"]["t"].as_i64().unwrap();
    let setout = arrivals[0]["at_ms"].as_i64().unwrap();
    assert!(
        departed < arrived && arrived < setout,
        "release follows actual rear clearance"
    );
    assert_eq!(
        released(&final_report, "2")["shipment"],
        released(&final_report, "1")["shipment"]
    );
    assert!(
        released(&final_report, "2")["released_ms"]
            .as_i64()
            .unwrap()
            > setout
    );
    assert_eq!(final_report["commercial"]["recognized_cents"], 272_000);

    let checkpoint = path("mid-empty-checkpoint");
    let name = checkpoint.to_str().unwrap();
    let prefix = parsed(run("prefix", &value, setout - 1, &["--checkpoint", name]));
    assert_eq!(messages(&prefix, "empty_departure_report").len(), 1);
    assert!(
        messages(&prefix, "empty_arrival_report").is_empty(),
        "uncommitted setout is unavailable"
    );
    assert!(
        !messages(&prefix, "placed")
            .iter()
            .any(|row| row["message"]["car"] == "2")
    );
    let resumed = parsed(run("resume", &value, 100_000_000, &["--resume", name]));
    assert_eq!(
        resumed, final_report,
        "mid-empty checkpoint preserves the entire journey"
    );

    let before = parsed(run("before", &value, departed - 1, &[]));
    assert!(messages(&before, "empty_departure_report").is_empty());
    assert!(messages(&before, "empty_arrival_report").is_empty());

    let mut faster = value.clone();
    faster["commercial"]["supply"]["physical_moves"]["moves"][0]["speed_limit_mm_s"] =
        json!(16_000);
    let fast = parsed(run("fast", &faster, 100_000_000, &[]));
    assert_eq!(
        messages(&fast, "empty_allocation"),
        messages(&final_report, "empty_allocation"),
        "future physical timings never rewrite the earlier allocation"
    );
    assert!(
        messages(&fast, "empty_arrival_report")[0]["at_ms"]
            .as_i64()
            .unwrap()
            < setout
    );
    assert!(
        released(&fast, "2")["released_ms"].as_i64().unwrap()
            < released(&final_report, "2")["released_ms"]
                .as_i64()
                .unwrap(),
        "physical empty speed must change loading availability"
    );
    assert_eq!(
        released(&fast, "1")["released_ms"],
        released(&final_report, "1")["released_ms"],
        "local stock is independent of the remote physical trip"
    );
    let mut reported = value.clone();
    reported["commercial"]["supply"]["physical_moves"] = Value::Null;
    reported["commercial"]["supply"]["move_reports"] = json!([{
        "movement":51,"departed_ms":departed,"arrived_ms":setout
    }]);
    let authored = parsed(run("authored", &reported, 100_000_000, &[]));
    assert_eq!(
        messages(&authored, "empty_departure_report")[0]["message"]["basis"],
        "authored_report"
    );
    assert_eq!(
        released(&authored, "2")["released_ms"],
        released(&final_report, "2")["released_ms"]
    );
    let loading_source = |report: &Value| {
        messages(report, "loaded")
            .into_iter()
            .find(|row| row["message"]["car"] == "2")
            .unwrap()["message"]["source"]
            .clone()
    };
    assert_ne!(
        loading_source(&authored),
        loading_source(&final_report),
        "identical authored timestamps must not impersonate physical source evidence"
    );
    eprintln!(
        "physical empty manifest, clearance, setout, prefix, resume and loading sensitivity checked"
    );
}

#[test]
fn physical_empty_routes_compete_for_real_track_capacity() {
    let mut value = input();
    let supply = &mut value["commercial"]["supply"];
    for car in supply["pool"]["cars"].as_array_mut().unwrap() {
        car["yard"] = json!(4);
    }
    for car in supply["inventory"].as_array_mut().unwrap() {
        car["yard"] = json!(4);
    }
    let mut second = supply["pool"]["moves"][0].clone();
    second["id"] = json!(52);
    supply["pool"]["moves"].as_array_mut().unwrap().push(second);
    let mut train = supply["physical_moves"]["moves"][0].clone();
    train["movement"] = json!(52);
    train["train"] = json!(52);
    supply["physical_moves"]["moves"]
        .as_array_mut()
        .unwrap()
        .push(train);
    supply["loading_sites"][0]["load_ms"] = json!(1_000_000);
    let full = parsed(run("contention", &value, 100_000_000, &[]));
    let departures = messages(&full, "empty_departure_report");
    assert_eq!(departures.len(), 2);
    assert_eq!(departures[0]["message"]["cars"], json!(["1"]));
    assert_eq!(departures[1]["message"]["cars"], json!(["2"]));
    assert_eq!(departures[0]["message"]["traffic_hold_ms"], 0);
    assert!(
        departures[1]["message"]["traffic_hold_ms"]
            .as_u64()
            .unwrap()
            > 0,
        "the second train cannot enter occupied tracks"
    );
    assert!(departures[0]["at_ms"].as_i64().unwrap() < departures[1]["at_ms"].as_i64().unwrap());
    let mut reordered = value.clone();
    reordered["commercial"]["supply"]["physical_moves"]["moves"]
        .as_array_mut()
        .unwrap()
        .reverse();
    reordered["commercial"]["supply"]["pool"]["cars"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let second = parsed(run("reordered", &reordered, 100_000_000, &[]));
    assert_eq!(
        messages(&full, "empty_departure_report"),
        messages(&second, "empty_departure_report")
    );
    assert_eq!(
        messages(&full, "empty_arrival_report"),
        messages(&second, "empty_arrival_report")
    );
    eprintln!("physical empty contention and deterministic ordering checked");
}

#[test]
fn physical_empty_supply_rejects_forged_and_disconnected_execution() {
    for (pointer, replacement, reason) in [
        (
            "/commercial/supply/move_reports",
            json!([{"movement":51,"departed_ms":4100000,"arrived_ms":4200000}]),
            "cannot override arrivals",
        ),
        (
            "/commercial/supply/physical_moves/moves",
            json!([]),
            "no physical card",
        ),
        (
            "/commercial/supply/physical_moves/moves/0/train",
            json!(1),
            "used by loaded freight",
        ),
        (
            "/commercial/supply/physical_moves/moves/0/movement",
            json!(99),
            "unknown physical empty movement",
        ),
        (
            "/commercial/supply/physical_moves/moves/0/ready_ms",
            json!(1_000_000),
            "precedes its planned departure",
        ),
        (
            "/commercial/supply/physical_moves/moves/0/speed_limit_mm_s",
            json!(1),
            "before the loaded phase",
        ),
        (
            "/commercial/supply/physical_moves/yards",
            json!([]),
            "has no anchor",
        ),
        (
            "/commercial/supply/physical_moves/yards/0/terminal",
            json!("yard"),
            "distinct anchors",
        ),
        (
            "/physical/freight/cars/1/loaded",
            json!(true),
            "must be empty",
        ),
        ("/physical/freight/cars/1/length_mm", json!(0), "InvalidCar"),
    ] {
        let mut value = input();
        *value.pointer_mut(pointer).unwrap() = replacement;
        refusal(&value, reason);
    }
    let mut value = input();
    value["physical"]["freight"]["cars"][1]["external_custodian"] = json!(2);
    refusal(&value, "carrier 1 custody");
    let mut value = input();
    value["timetable"]["services"][1]["cutoff_ms"] = json!(4_200_000);
    value["timetable"]["services"][1]["depart_ms"] = json!(4_300_000);
    value["timetable"]["services"][1]["arrive_ms"] = json!(5_000_000);
    refusal(&value, "every onward or positioning departure");

    let mut value = input();
    let supply = &mut value["commercial"]["supply"];
    supply["pool"]["yards"].as_array_mut().unwrap().push(json!({
        "id":5,"storage_capacity_cars":3,"holding_cents_per_car_bucket":10
    }));
    supply["physical_moves"]["yards"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "yard":5,"terminal":{"customer":3}
        }));
    supply["pool"]["moves"][0]["to"] = json!(5);
    supply["pool"]["moves"][0]["arrive_bucket"] = json!(2);
    supply["pool"]["moves"].as_array_mut().unwrap().push(json!({
        "id":52,"from":5,"to":1,"depart_bucket":2,"arrive_bucket":3,
        "capacity_cars":1,"move_cents_per_car":2500
    }));
    let mut onward = supply["physical_moves"]["moves"][0].clone();
    onward["movement"] = json!(52);
    onward["train"] = json!(52);
    onward["ready_ms"] = json!(7_100_000);
    supply["physical_moves"]["moves"]
        .as_array_mut()
        .unwrap()
        .push(onward);
    refusal(&value, "requires a declared transfer pool");
    eprintln!("physical empty source, identity, payload, scope and timing mutations rejected");
}

#[test]
fn unused_physical_empty_cards_do_not_fabricate_movements_or_loaded_revenue() {
    let mut value = input();
    for car in value["commercial"]["supply"]["inventory"]
        .as_array_mut()
        .unwrap()
    {
        car["mechanical"] = json!("held");
    }
    value["commercial"]["management"]["settlements"] = json!([]);
    let report = parsed(run("no-eligible-stock", &value, 100_000_000, &[]));
    assert!(messages(&report, "empty_departure_report").is_empty());
    assert!(messages(&report, "empty_arrival_report").is_empty());
    assert!(messages(&report, "shipping_instructions").is_empty());
    assert_eq!(
        messages(&report, "empty_allocation")[0]["message"]["unfilled"],
        2
    );
    assert_eq!(report["commercial"]["recognized_cents"], 0);
}
