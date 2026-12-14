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

const MILL: &str = include_str!("../../fixtures/shortline/mill-supply-journey.json");

fn mill() -> Value {
    serde_json::from_str(MILL).unwrap()
}

fn messages<'a>(report: &'a Value, kind: &str) -> Vec<&'a Value> {
    report["commercial"]["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["message"]["kind"] == kind)
        .collect()
}

#[test]
fn supplied_cars_progress_from_an_empty_cut_through_loading_and_delivery() {
    let input = mill();
    let observe = |t| parsed(run("mill", &input, t, &[]));
    let prior = observe(999_999);
    assert!(messages(&prior, "empty_allocation").is_empty());
    let early = observe(10_300_000);
    let alloc = &messages(&early, "empty_allocation")[0]["message"];
    assert_eq!(
        alloc["orders"].as_array().unwrap().len(),
        1,
        "retry collapsed"
    );
    assert_eq!(
        alloc["orders"][0]["assignments"],
        json!([
            {"car":"1","planned_ms":10000000},{"car":"2","planned_ms":10000000}
        ])
    );
    assert_eq!(alloc["unfilled"], 0);
    assert_eq!(messages(&early, "placed").len(), 1);
    assert_eq!(messages(&early, "empty_departure_report").len(), 1);
    assert!(messages(&early, "empty_arrival_report").is_empty());
    assert!(messages(&early, "loaded").is_empty());
    assert_eq!(early["commercial"]["released_cars"], json!([]));
    let cp = path("mill-first-loaded");
    let name = cp.to_str().unwrap();
    let first = parsed(run("mill", &input, 17_020_000, &["--checkpoint", name]));
    assert_eq!(messages(&first, "loaded")[0]["at_ms"], 16_900_000);
    assert_eq!(messages(&first, "spot_started")[1]["at_ms"], 16_900_000);
    assert_eq!(messages(&first, "shipping_instructions").len(), 1);
    assert_eq!(
        first["commercial"]["released_cars"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(first["commercial"]["recognized_cents"], 0);
    let final_report = parsed(run("mill", &input, 100_000_000, &["--resume", name]));
    assert_eq!(final_report, observe(100_000_000));
    let cars = &final_report["commercial"]["released_cars"];
    assert_eq!(cars.as_array().unwrap().len(), 2);
    for (index, at) in [17_020_000, 23_920_000].into_iter().enumerate() {
        assert_eq!(cars[index]["shipment"], alloc["orders"][0]["shipment"]);
        assert_eq!(cars[index]["order"], alloc["orders"][0]["order"]);
        assert_eq!(cars[index]["released_ms"], at);
        assert_eq!(cars[index]["promise"], "4");
        assert!(cars[index]["arrival"].is_object());
    }
    assert_eq!(final_report["replacements"], 1);
    assert_eq!(final_report["commercial"]["recognized_cents"], 272_000);
    assert_eq!(
        final_report["commercial"]["management"]["periods"][1]["closing_cash_cents"],
        90_000
    );
}

#[test]
fn moving_the_supply_bottleneck_changes_releases_and_earned_revenue() {
    let mut v = mill();
    let run_mill = |v: &Value| parsed(run("bottleneck", v, 100_000_000, &[]));
    v["commercial"]["supply"]["loading_sites"][0]["spots"] = json!(2);
    let parallel = run_mill(&v);
    assert_eq!(
        parallel["commercial"]["released_cars"][1]["released_ms"],
        18_820_000
    );
    v["commercial"]["supply"]["move_reports"][0]["arrived_ms"] = json!(14_000_000);
    let delayed = run_mill(&v);
    assert_eq!(
        delayed["commercial"]["released_cars"][1]["released_ms"],
        21_020_000
    );
    assert_eq!(
        messages(&delayed, "empty_allocation"),
        messages(&parallel, "empty_allocation"),
        "late movement evidence must not rewrite the earlier allocation"
    );
    v["commercial"]["supply"]["pool"]["moves"] = json!([]);
    v["commercial"]["supply"]["move_reports"] = json!([]);
    let short = run_mill(&v);
    assert_eq!(
        messages(&short, "empty_allocation")[0]["message"]["unfilled"],
        1
    );
    assert_eq!(
        short["commercial"]["released_cars"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(short["commercial"]["recognized_cents"], 136_000);
    assert_eq!(short["replacements"], 0);
}

#[test]
fn supply_cannot_be_forged_or_used_twice() {
    for (field, value, reason) in [
        (
            "/commercial/supply/move_reports",
            json!([]),
            "MissingReport",
        ),
        (
            "/commercial/supply/pool/planning_at_ms",
            json!(5000),
            "precedes the order",
        ),
        (
            "/commercial/supply/instructions/0/payer",
            json!(43),
            "accepted payer",
        ),
        (
            "/commercial/supply/instructions/0/destination",
            json!(4),
            "accepted payer",
        ),
        (
            "/commercial/supply/pool/sites/0/yard",
            json!(4),
            "accepted origin",
        ),
        (
            "/commercial/supply/loading_sites/0/load_ms",
            json!(10_000_000),
            "OutsideWindow",
        ),
        (
            "/physical/freight/cars/0/loaded",
            json!(true),
            "must start empty",
        ),
        (
            "/physical/freight/east/cars/0",
            json!(24),
            "already assigned",
        ),
        (
            "/physical/freight/switches/0/pick_up/0",
            json!(2),
            "manual pickup",
        ),
        ("/physical/onward/0/cars/0", json!(24), "already parked"),
        (
            "/batches/0/requests/0/release/car",
            json!(24),
            "reserved pool car",
        ),
        ("/commercial/supply/train", json!("west"), "pool car"),
    ] {
        let mut v = mill();
        *v.pointer_mut(field).unwrap() = value;
        refused(run("forge-supply", &v, 100_000_000, &[]), reason);
    }
}

#[test]
fn no_suitable_supply_leaves_the_entire_order_open() {
    let mut v = mill();
    v["commercial"]["supply"]["pool"]["cars"][1]["yard"] = json!(4);
    v["commercial"]["supply"]["inventory"][1]["yard"] = json!(4);
    v["commercial"]["supply"]["pool"]["moves"] = json!([]);
    v["commercial"]["supply"]["move_reports"] = json!([]);
    v["commercial"]["management"]["settlements"] = json!([]);
    let report = parsed(run("no-supply", &v, 100_000_000, &[]));
    assert_eq!(
        messages(&report, "empty_allocation")[0]["message"]["unfilled"],
        2
    );
    assert!(messages(&report, "shipping_instructions").is_empty());
    assert_eq!(report["commercial"]["released_cars"], json!([]));
    assert_eq!(report["commercial"]["charges"], json!([]));
    assert_eq!(report["commercial"]["recognized_cents"], 0);
    assert_eq!(
        report["commercial"]["management"]["periods"][0]["closing_cash_cents"],
        10_000
    );
}

#[test]
fn eligibility_is_checked_before_assigning_a_replacement_empty() {
    for (field, value, reason) in [
        ("mechanical", json!("held"), "mechanical"),
        ("mechanical", json!("repair_only"), "mechanical"),
        ("reported_ms", json!(1000001), "unreported"),
        ("available_ms", json!(1000001), "not_available"),
        ("stock", json!("assigned"), "not_free_empty"),
        ("may_serve", json!([41]), "site_permission"),
        ("car_type", json!(99), "car_type"),
    ] {
        let mut v = mill();
        v["commercial"]["supply"]["inventory"][0][field] = value;
        let report = parsed(run("eligibility", &v, 100_000_000, &[]));
        let excluded = &messages(&report, "empty_excluded")[0]["message"];
        assert_eq!(excluded["reason"], reason);
        assert_eq!(excluded["car"], "2");
        assert_eq!(
            messages(&report, "empty_arrival_report")[0]["message"]["cars"],
            json!(["24"])
        );
        let cars = &report["commercial"]["released_cars"];
        assert_eq!(cars[1]["car"], "24");
        assert_eq!(report["commercial"]["recognized_cents"], 272_000);
        assert!(cars[1]["arrival"].is_object());
    }
}

#[test]
fn instructions_bind_the_actual_lading_and_canonical_loading_record() {
    let mut v = mill();
    let prefix = parsed(run("lading", &v, 24_000_000, &[]));
    let whole = parsed(run("lading", &v, 100_000_000, &[]));
    let issued = messages(&whole, "shipping_instructions");
    assert_eq!(issued, messages(&prefix, "shipping_instructions"));
    assert_eq!(issued.len(), 2);
    assert_ne!(
        issued[0]["message"]["release_id"],
        issued[1]["message"]["release_id"]
    );
    for (index, row) in issued.into_iter().enumerate() {
        let msg = &row["message"];
        let car = &whole["commercial"]["released_cars"][index];
        assert_eq!(msg["loading"]["order"], car["order"]);
        assert_eq!(msg["loading"]["load_kg"], 90_000);
        assert_eq!(msg["instructions_by"]["t"], car["released_ms"]);
        assert_eq!(
            msg["loading"]["completed_ms"],
            messages(&whole, "loaded")[index]["at_ms"]
        );
    }
    v["commercial"]["supply"]["instructions"][0]["load_kg"] = json!(90001);
    refused(run("lading", &v, 100_000_000, &[]), "WeightMismatch");
}

fn direct_mill() -> Value {
    let mut v = mill();
    v["commercial"]["offers"][0]["rfq"]["lane"]["destination"] = json!(2);
    v["commercial"]["supply"]["instructions"][0]["destination"] = json!(2);
    v["batches"] = json!([]);
    v["physical"]["onward"] = json!([]);
    v["timetable"]["connections"] = json!([]);
    v["timetable"]["services"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
    v["capacities"].as_array_mut().unwrap().truncate(1);
    v
}

#[test]
fn direct_terminal_arrival_earns_once_at_rear_clearance_without_a_transfer() {
    let v = direct_mill();
    let observe = |t| parsed(run("direct", &v, t, &[]));
    let whole = observe(100_000_000);
    let arrival = |car: &str| {
        &whole["physical"]["car_arrivals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["car"] == car && a["train"] == "1")
            .unwrap()["committed_by"]
    };
    let at = arrival("1")["t"].as_i64().unwrap();
    assert_ne!(at, 29_400_000, "the timetable is not an observed arrival");
    let cp = path("direct-before-arrival");
    let name = cp.to_str().unwrap();
    let before = parsed(run("direct", &v, at - 1, &["--checkpoint", name]));
    assert_eq!(before["terminal_service"]["counts"]["awaiting_arrival"], 2);
    assert_eq!(before["commercial"]["recognized_cents"], 0);
    assert_eq!(
        before["commercial"]["released_cars"][0]["arrival"],
        Value::Null
    );
    let exact = parsed(run("direct", &v, at, &["--resume", name]));
    assert_eq!(exact, observe(at));
    assert_eq!(exact["physical"]["terminal_completions"], json!([]));
    assert_eq!(exact["terminal_service"]["counts"]["arrived_on_time"], 2);
    assert_eq!(exact["boarding_outcomes"], json!([]));
    assert_eq!(exact["replacements"], 0);
    for (index, id) in ["1", "2"].into_iter().enumerate() {
        assert_eq!(
            &exact["commercial"]["released_cars"][index]["arrival"],
            arrival(id)
        );
        assert_eq!(
            &exact["terminal_service"]["cars"][index]["arrival_event"],
            arrival(id)
        );
    }
    assert_eq!(exact["commercial"]["recognized_cents"], 272_000);
    assert_eq!(
        exact["commercial"]["charges"],
        whole["commercial"]["charges"]
    );
    assert_eq!(
        whole["commercial"]["management"]["periods"][1]["closing_cash_cents"],
        90_000
    );
}

#[test]
fn a_direct_booking_cannot_earn_at_a_different_terminal() {
    let mut v = direct_mill();
    v["timetable"]["services"][0]["to"] = json!(3);
    v["commercial"]["offers"][0]["rfq"]["lane"]["destination"] = json!(3);
    v["commercial"]["supply"]["instructions"][0]["destination"] = json!(3);
    refused(
        run("wrong-direct", &v, 100_000_000, &[]),
        "no arrival at the booked destination",
    );
}

#[test]
fn direct_and_through_orders_share_the_local_and_earn_on_different_trains() {
    let mut v = mill();
    let p = &mut v["commercial"];
    p["management"]["settlements"] = json!([]);
    p["offers"][0]["rfq"]["cars"] = json!(1);
    p["offers"][0]["response"]["cars"] = json!(1);
    p["orders"][0]["count"] = json!(1);
    p["orders"].as_array_mut().unwrap().truncate(1);
    let mut other = p["offers"][0].clone();
    other["rfq"]["id"] = json!(72);
    other["rfq"]["lane"]["destination"] = json!(2);
    p["offers"].as_array_mut().unwrap().push(other);
    let mut order = p["orders"][0].clone();
    order["rfq"] = json!(72);
    order["request"] = json!(10);
    order["sequence"] = json!(2);
    order["at_ms"] = json!(7000);
    p["orders"].as_array_mut().unwrap().push(order);
    let instructions = p["supply"]["instructions"].as_array_mut().unwrap();
    let mut local = instructions[0].clone();
    local["request"] = json!(10);
    local["destination"] = json!(2);
    local["promise"] = json!(7);
    instructions.push(local);
    let observe = |t| parsed(run("mixed-terminal", &v, t, &[]));
    let first = observe(17_020_000);
    let locations = first["onward"]["car_locations"].as_array().unwrap();
    assert_eq!(locations.len(), 1, "future assignments stay private");
    assert_eq!(
        locations[0]["car"],
        first["commercial"]["released_cars"][0]["car"]
    );
    let at_local = observe(29_000_000);
    assert_eq!(at_local["commercial"]["recognized_cents"], 136_000);
    assert_eq!(at_local["terminal_service"]["counts"]["arrived_on_time"], 1);
    assert_eq!(
        at_local["terminal_service"]["counts"]["awaiting_arrival"],
        1
    );
    let whole = observe(100_000_000);
    assert_eq!(whole["commercial"]["recognized_cents"], 272_000);
    let loads = whole["commercial"]["released_cars"].as_array().unwrap();
    let direct = loads.iter().find(|c| c["request"] == 10).unwrap();
    let through = loads.iter().find(|c| c["request"] == 8).unwrap();
    assert_eq!(direct["arrival"]["target"], "0200000000000001");
    assert_ne!(direct["arrival"]["target"], through["arrival"]["target"]);
    assert!(through["arrival"]["t"].as_i64().unwrap() > direct["arrival"]["t"].as_i64().unwrap());
}
