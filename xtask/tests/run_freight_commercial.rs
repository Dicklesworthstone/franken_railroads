//! Real command boundary, including the delayed physical recovery in the
//! Shortline fixture, frozen price, settlement timing and replay.
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

const INPUT: &str = include_str!("../../fixtures/shortline/commercial-journey.json");

fn path(tag: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("commercial-{tag}-{}.json", std::process::id()))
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

fn refused(output: Output, reason: &str) {
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains(reason), "expected {reason} in {error}");
}

#[test]
fn quote_to_arrival_to_cash_never_earns_on_a_plan() {
    let input = serde_json::from_str(INPUT).unwrap();
    let report = |at| parsed(run("timeline", &input, at, &[]));
    let before = report(1999);
    let c = &before["commercial"];
    assert_eq!(c["events"].as_array().unwrap().len(), 1);
    assert_eq!(c["events"][0]["message"]["kind"], "rfq");
    assert_eq!(c["released_cars"], json!([]));
    let booked = report(30_000_000);
    let c = &booked["commercial"];
    let events = &c["events"];
    let offer = &events[1]["message"];
    assert_eq!(offer["offer"]["per_car_cents"], 136_000);
    assert_eq!(offer["notice"]["recipients"][0]["status"], "timely");
    assert_eq!(offer["notice"]["recipients"][1]["status"], "outside_window");
    assert_eq!(
        events[2]["message"]["acceptance"]["offer"],
        offer["offer"]["id"]
    );
    let ack = &events[3]["message"];
    assert_eq!(ack["ack"], events[4]["message"]["ack"]);
    assert_eq!(events[4]["message"]["retry"], true);
    assert_eq!(events[5]["message"]["reason"], "capacity_declined");
    assert_eq!(ack["remaining_cars"], 0);
    assert_eq!(c["released_cars"].as_array().unwrap().len(), 2);
    assert_eq!(c["charges"], json!([]));
    assert_eq!(c["recognized_cents"], 0);
    let first = report(32_000_000);
    assert_eq!(first["commercial"]["recognized_cents"], 136_000);
    assert_eq!(first["commercial"]["charges"].as_array().unwrap().len(), 2);
    assert_eq!(
        first["commercial"]["management"]["periods"][0]["closing_cash_cents"],
        10_000
    );
    let both = report(100_000_000);
    let c = &both["commercial"];
    let charges = c["charges"].as_array().unwrap();
    assert_eq!(both["replacements"], 1);
    assert_eq!(c["recognized_cents"], 272_000);
    assert_eq!(charges.len(), 4);
    assert_eq!(charges[0], first["commercial"]["charges"][0]);
    for (i, line) in charges.iter().enumerate() {
        let car = &c["released_cars"][i / 2];
        assert_eq!(line["shipment"], ack["ack"]["shipment"]);
        assert_eq!(line["revision"], i / 2);
        assert_eq!(line["quote"], offer["offer"]["id"]);
        assert_eq!(line["itinerary"], car["itinerary"]);
        let actual = &both["terminal_service"]["cars"][i / 2];
        assert_eq!(actual["shipment"], car["shipment"]);
        assert_eq!(actual["arrival_event"], line["arrival"]);
        assert_eq!(line["earned_ms"], line["arrival"]["t"]);
    }
    let closes = c["management"]["periods"].as_array().unwrap();
    assert_eq!(closes.len(), 2);
    for (i, p) in closes.iter().enumerate() {
        assert_eq!(p["closing_cash_cents"], 90_000);
        assert_eq!(p["receipts_cents"], [80_000, 0][i]);
        let balance: i64 = p["open_items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["closing_cents"].as_i64().unwrap())
            .sum();
        assert_eq!(balance, [212_000, 192_000][i]);
    }
    assert_eq!(closes[0]["unapplied"][0]["remaining_cents"], 20_000);
    assert_eq!(closes[1]["unapplied"], json!([]));
}

#[test]
fn checkpoint_replays_exactly_and_cannot_reprice_history() {
    let mut input: Value = serde_json::from_str(INPUT).unwrap();
    let cp = path("partial");
    let name = cp.to_str().unwrap();
    let prefix = parsed(run("resume", &input, 32_000_000, &["--checkpoint", name]));
    assert_eq!(prefix["commercial"]["recognized_cents"], 136_000);
    let resumed = parsed(run("resume", &input, 100_000_000, &["--resume", name]));
    assert_eq!(resumed, parsed(run("resume", &input, 100_000_000, &[])));
    input["commercial"]["offers"][0]["rate"]["linehaul"]["cents"] = json!(1600);
    refused(
        run("resume", &input, 100_000_000, &["--resume", name]),
        "different scenario",
    );
}

#[test]
fn refusal_never_dispatches_an_unauthorized_load() {
    let input: Value = serde_json::from_str(INPUT).unwrap();
    let check = |v: &Value, reason| refused(run("refused", v, 50_000_000, &[]), reason);
    for field in [
        "/response/at_ms",
        "/response/shipper",
        "/change/deliveries/0/delivered_ms",
    ] {
        let mut bad = input.clone();
        *bad["commercial"]["offers"][0].pointer_mut(field).unwrap() = json!(5000);
        check(&bad, "no acknowledged commercial order");
    }
    let mut bad = input.clone();
    let extra = bad["commercial"]["loads"][0].clone();
    bad["commercial"]["loads"]
        .as_array_mut()
        .unwrap()
        .push(extra);
    check(&bad, "more loads than ordered cars");
    let mut bad = input.clone();
    bad["commercial"]["loads"][1]["released_ms"] = json!(30_000_000);
    check(&bad, "outside the accepted windows");
    let mut bad = input.clone();
    bad["commercial"]["orders"][1]["count"] = json!(1);
    let report = parsed(run("conflict", &bad, 32_000_000, &[]));
    assert_eq!(
        report["commercial"]["events"][4]["message"]["reason"],
        "conflict"
    );
    assert_eq!(report["commercial"]["recognized_cents"], 136_000);
}

#[test]
fn invalid_application_never_publishes_a_new_checkpoint() {
    let mut input: Value = serde_json::from_str(INPUT).unwrap();
    input["commercial"]["management"]["settlements"][1]["at_ms"] = json!(30_000_000);
    let cp = path("last-good");
    let name = cp.to_str().unwrap();
    parsed(run("invalid", &input, 29_999_999, &["--checkpoint", name]));
    let old = fs::read(&cp).unwrap();
    refused(
        run("invalid", &input, 50_000_000, &["--checkpoint", name]),
        "unknown open item",
    );
    assert_eq!(old, fs::read(cp).unwrap());
}

#[test]
fn handling_and_detention_follow_their_own_evidence() {
    let mut input: Value = serde_json::from_str(INPUT).unwrap();
    let card = &mut input["commercial"]["offers"][0]["rate"];
    card["accessorials"] = json!([{"kind":"switching","units":1,"cents_per_unit":1200}]);
    card["demurrage"] = json!({"serving_class":"class_iii","notice_ms":0,
        "free_hours":48,"first_days":4,"first_cents":5000,"later_cents":10000});
    input["commercial"]["loads"][0]["work"] = json!([
        {"kind":"switching","units":1,"at_ms":36_000_000}
    ]);
    input["commercial"]["loads"][0]["detention"] =
        json!({"placed_ms":40_000_000,"released_ms":220_000_000});
    let before = parsed(run("work", &input, 35_900_000, &[]));
    let c = &before["commercial"];
    assert_eq!(c["pricing_gaps"].as_array().unwrap().len(), 2);
    assert_eq!(c["recognized_cents"], 272_000);
    let during = parsed(run("work", &input, 100_000_000, &[]));
    assert_eq!(during["commercial"]["recognized_cents"], 273_200);
    assert_eq!(
        during["commercial"]["pricing_gaps"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let after = parsed(run("work", &input, 220_000_000, &[]));
    assert_eq!(after["commercial"]["recognized_cents"], 278_200);
    let lines = after["commercial"]["charges"].as_array().unwrap();
    let detention = lines
        .iter()
        .find(|c| c["line"]["code"] == "demurrage")
        .unwrap();
    assert_eq!(detention["line"]["amount_cents"], 5_000);
    assert_eq!(detention["earned_ms"], 220_000_000);
    assert_eq!(detention["car"], 1);
}

#[test]
fn an_unpaid_order_is_not_a_cash_receipt() {
    let mut input: Value = serde_json::from_str(INPUT).unwrap();
    input["commercial"]["management"]["settlements"] = json!([]);
    let report = parsed(run("unpaid", &input, 100_000_000, &[]));
    let commercial = &report["commercial"];
    assert_eq!(commercial["recognized_cents"], 272_000);
    let periods = commercial["management"]["periods"].as_array().unwrap();
    for period in periods {
        assert_eq!(period["closing_cash_cents"], 10_000);
        assert_eq!(period["receipts_cents"], 0);
        assert_eq!(period["open_items"].as_array().unwrap().len(), 4);
    }
}

#[test]
fn commercial_terms_must_match_the_physical_movement() {
    let mut input: Value = serde_json::from_str(INPUT).unwrap();
    input["commercial"]["offers"][0]["rate"]["linehaul"]["weight_kg"] = json!(70400);
    refused(
        run("weight", &input, 40_000_000, &[]),
        "billed weight differs from payload",
    );
    let mut input: Value = serde_json::from_str(INPUT).unwrap();
    input["commercial"]["carrier"] = json!(2);
    refused(
        run("origin", &input, 40_000_000, &[]),
        "origin carrier differs from quote",
    );
}
