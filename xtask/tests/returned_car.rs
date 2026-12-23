//! Execute the actual offline runner at turnover, during loading, in flight,
//! and after the second report. No stock or billing event is supplied by a test.
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/returned-car-journey.json");
const DECIDE: i64 = 47_000_000;
const CLOSE: i64 = 50_000_000;
const END: i64 = 100_000_000;

fn case() -> Value {
    serde_json::from_slice(FIXTURE).unwrap()
}

fn path(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "returned-{label}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn write(label: &str, value: &Value) -> PathBuf {
    let file = path(label);
    let mut out = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&file)
        .unwrap();
    out.write_all(&serde_json::to_vec(value).unwrap()).unwrap();
    file
}

fn run(data: &Value, until: i64, resume: Option<&Path>, save: Option<&Path>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtask"));
    cmd.arg("run-freight")
        .arg("--scenario")
        .arg(write("case", data))
        .arg("--until-ms")
        .arg(until.to_string());
    if let Some(file) = resume {
        cmd.arg("--resume").arg(file);
    }
    if let Some(file) = save {
        cmd.arg("--checkpoint").arg(file);
    }
    cmd.output().unwrap()
}

fn parse(out: Output) -> Value {
    assert!(
        out.status.success(),
        "run-freight failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    let r = &report["returned"];
    eprintln!(
        "until={} car={} state={} release={} assignment={} train={} arrival={} cents={} cash={} fuel_ml={}",
        report["until_ms"],
        r["car"],
        r["status"],
        r["release_event"]["t"],
        r["winner"],
        r["train"],
        r["arrival_event"]["t"],
        report["commercial"]["recognized_cents"],
        rows(&report["commercial"]["management"]["periods"])
            .last()
            .map(|p| &p["closing_cash_cents"])
            .unwrap(),
        report["fuel"]["consumed_ml"]
    );
    report
}

fn at(data: &Value, until: i64) -> Value {
    parse(run(data, until, None, None))
}

fn refuse(data: &Value, saved: Option<&Path>, expected: &str) {
    let dest = path("must-stay-absent");
    let output = run(data, END, saved, Some(&dest));
    let reason = String::from_utf8_lossy(&output.stderr);
    eprintln!("negative expected {expected:?}, actual {reason}");
    assert!(
        !output.status.success() && reason.contains(expected),
        "wrong rejection: {reason}"
    );
    assert!(
        output.stdout.is_empty() && !dest.exists(),
        "published partial result for {expected}"
    );
}

fn rows(v: &Value) -> &[Value] {
    v.as_array()
        .unwrap_or_else(|| panic!("expected rows, got {v}"))
}

fn one<'a>(v: &'a Value, key: &str, value: Value) -> &'a Value {
    let mut found = rows(v).iter().filter(|r| r[key] == value);
    let row = found.next().unwrap_or_else(|| panic!("no {key}={value}"));
    assert!(found.next().is_none(), "duplicate {key}={value}");
    row
}

fn section(r: &Value) -> &Value {
    one(&r["utilization"], "service", json!("mill-return"))
}

fn no_stock(r: &Value) {
    let current = rows(&r["unloading"]["inventory"]);
    assert_eq!(current.len(), 1);
    assert_eq!(
        current[0]["car"], 2,
        "assigned car leaked into free inventory"
    );
}

fn backlog(v: &Value, reason: &str) -> Value {
    let r = at(v, END);
    let t = &r["returned"];
    assert_eq!(t["status"], "backlog");
    assert_eq!(t["reason"], reason);
    assert_eq!(t["unfilled_cars"], 2);
    assert!(t["assignment"].is_null() && t["departure_event"].is_null());
    assert_eq!(section(&r)["booked_cars"], 0);
    assert_eq!(rows(&r["commercial"]["released_cars"]).len(), 2);
    assert_eq!(r["commercial"]["recognized_cents"], 277_000);
    assert_eq!(r["commercial"]["recognized_operating_cost_cents"], 61_780);
    assert_eq!(rows(&r["fuel"]["events"]).len(), 40);
    r
}

#[test]
fn returned_car_once() {
    eprintln!(
        "enrolled one car, two simultaneous orders, one shipper retry, one allocator retry, one reversed input"
    );
    let mut v = case();
    let open = at(&v, DECIDE);
    let r = &open["returned"];
    assert_eq!(r["winner"], "81");
    assert_eq!(r["requested_cars"], 2);
    assert_eq!(r["unfilled_cars"], 1);
    assert_eq!(
        r["capacity"],
        json!({"service":"mill-return","day":0,"from_stop":0,
        "issued":1,"prior":0,"available":1,"reserved":1})
    );
    assert_eq!(section(&open)["available_cars"], 0);
    assert!(r["retry"].is_null() && r["placement_event"].is_null());
    assert_eq!(r["status"], "assigned");
    no_stock(&open);
    let retry = at(&v, DECIDE + 1);
    let t = &retry["returned"];
    assert_eq!(r["assignment"], t["assignment"]);
    assert_eq!(t["retry"]["reserved"], 1);
    assert_eq!(t["status"], "loading");
    assert_eq!(t["occupied_spots"], 1);
    for orders in [&t["orders"], &t["retry"]["orders"]] {
        let winner = one(orders, "order", json!("81"));
        assert_eq!(winner["assigned_cars"], 1);
        assert_eq!(winner["assignments"][0]["car"], "1");
        assert_eq!(winner["assignments"][0]["loaded_ready_ms"], CLOSE - 1);
        assert!(winner["assignments"][0]["empty"].is_null());
        let lost = one(orders, "order", json!("82"));
        assert_eq!(lost["unfilled_cars"], 1);
        assert_eq!(lost["rejected"][0]["reason"], "reserved");
        assert_eq!(lost["rejected"][0]["order"], "81");
    }
    assert!(
        rows(&t["retry"]["orders"])
            .iter()
            .all(|r| r["replayed"] == true)
    );
    let replies: Vec<_> = rows(&retry["commercial"]["events"])
        .iter()
        .filter(|e| e["at_ms"] == 44_100_000 && e["message"]["kind"] == "order_ack")
        .collect();
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0]["message"]["retry"], true);
    assert_eq!(replies[0]["message"]["remaining_cars"], 0);
    v["returned"]["orders"].as_array_mut().unwrap().reverse();
    let reverse = at(&v, END);
    assert_eq!(reverse["returned"]["winner"], "81");
    assert_eq!(section(&reverse)["booked_cars"], 1);
    assert_eq!(reverse["returned"]["status"], "released_empty");
}

#[test]
fn release_is_observed() {
    eprintln!("enrolled first completion, report -1/equal/+1, loading cutoff -1/equal/+1, pickup");
    let mut v = case();
    for tick in [35_100_003, DECIDE - 2, DECIDE - 1] {
        let r = at(&v, tick);
        assert_eq!(
            r["returned"],
            json!({"status":"awaiting_decision","pending":true})
        );
        assert_eq!(section(&r)["booked_cars"], 0);
        let car = one(&r["unloading"]["cars"], "car", json!("1"));
        assert_eq!(car["remaining_load_kg"], 0);
        assert_eq!(car["reported_event"].is_null(), tick < DECIDE - 1);
    }
    let before = at(&v, CLOSE - 1);
    assert_eq!(before["returned"]["status"], "awaiting_close");
    assert_eq!(before["returned"]["remaining_load_kg"], 90_000);
    assert_eq!(before["returned"]["loaded_event"]["t"], CLOSE - 1);
    assert!(before["returned"]["boarding_event"].is_null());
    assert!(
        before["returned"]["readiness_event"]["round"]
            .as_u64()
            .unwrap()
            > 0
    );
    let on = at(&v, CLOSE);
    assert_eq!(on["returned"]["status"], "boarded");
    assert_eq!(on["returned"]["boarding_event"]["t"], CLOSE);
    assert!(on["returned"]["pickup_event"].is_null());
    assert_eq!(
        at(&v, CLOSE + 1)["returned"]["pickup_event"]["t"],
        CLOSE + 1
    );
    for duration in [2_999_999, 3_000_000] {
        let mut late = case();
        late["returned"]["loading_ms"] = json!(duration);
        backlog(&late, "no_feasible_departure");
    }
    v["unloading"]["jobs"][0]["report_lag_ms"] = json!(11_899_997);
    let same = at(&v, DECIDE);
    let report = &same["returned"]["release_event"];
    assert_eq!(report["t"], DECIDE);
    assert!(report["phase"].as_u64() < same["returned"]["decision_event"]["phase"].as_u64());
    assert_eq!(same["returned"]["winner"], "81");
    v["unloading"]["jobs"][0]["report_lag_ms"] = json!(11_899_998);
    let delayed = backlog(&v, "release_not_observed");
    let arrived = one(&delayed["unloading"]["inventory"], "car", json!(1));
    assert_eq!(arrived["reported_ms"], DECIDE + 1);
    assert!(delayed["returned"]["release_event"].is_null());
}

fn correction() -> Value {
    json!({"car":1,"car_type":1,"yard":3,"reported_ms":DECIDE,
        "available_ms":35_100_003,"stock":"empty_available","mechanical":"in_service","may_serve":[9,19]})
}

#[test]
fn return_respects_custody() {
    eprintln!(
        "enrolled valid update, six equipment holds, wrong site, occupied train, zero capacity, stale update, changed equipment type, held first cycle, wrong engine and turnaround"
    );
    let mut valid = case();
    valid["returned"]["updated_inventory"] = correction();
    assert_eq!(at(&valid, END)["returned"]["status"], "released_empty");
    for (field, value, reason) in [
        ("stock", json!("assigned"), "already_assigned"),
        ("stock", json!("loaded"), "not_empty"),
        ("mechanical", json!("repair_only"), "repair_only"),
        ("mechanical", json!("held"), "held"),
        ("may_serve", json!([9]), "site_not_permitted"),
        ("available_ms", json!(DECIDE + 1), "not_available"),
    ] {
        let mut v = valid.clone();
        v["returned"]["updated_inventory"][field] = value.clone();
        let r = backlog(&v, reason);
        let retained = one(&r["unloading"]["inventory"], "car", json!(1));
        assert_eq!(retained[field], value);
        assert_eq!(retained["yard"], 3);
        assert_eq!(r["returned"]["first_custodian"], 1);
    }
    let mut site = case();
    site["returned"]["site"] = json!(99);
    backlog(&site, "wrong_site");
    let mut train = case();
    train["returned"]["train"] = json!(3);
    backlog(&train, "train_already_used");
    let mut full = case();
    full["capacities"][3]["cars"] = json!(0);
    let denied = backlog(&full, "no_capacity");
    assert_eq!(
        denied["returned"]["orders"][0]["rejected"][0]["reason"],
        "loaded_capacity"
    );
    valid["returned"]["updated_inventory"]["reported_ms"] = json!(DECIDE - 1);
    refuse(&valid, None, "stale return inventory");
    let mut wrong = case();
    wrong["returned"]["power_unit"] = json!(102);
    refuse(&wrong, None, "power");
    let mut held = case();
    held["physical"]["power"]["duties"][3]["turnaround_ms"] = json!(40_000_000);
    refuse(&held, None, "power");
    let mut altered = case();
    altered["unloading"]["inventory"][1]["car_type"] = json!(2);
    altered["commercial"]["offers"][1]["rfq"]["lane"]["car_type"] = json!(2);
    refuse(&altered, None, "equipment type differs");
    let mut stopped = case();
    stopped["capacities"][0]["cars"] = json!(0);
    stopped["commercial"]["management"]["settlements"] = json!([]);
    let r = at(&stopped, END);
    assert_eq!(r["status"], "paused");
    assert!(rows(&r["unloading"]["inventory"]).is_empty());
    assert_eq!(r["returned"]["reason"], "release_not_observed");
    assert_eq!(r["returned"]["unfilled_cars"], 2);
    assert_eq!(r["commercial"]["recognized_cents"], 0);
}

fn initial() -> Value {
    let mut v = case();
    v.as_object_mut().unwrap().remove("returned");
    v["commercial"]["offers"]
        .as_array_mut()
        .unwrap()
        .retain(|o| o["rfq"]["id"] == 71);
    v["commercial"]["orders"]
        .as_array_mut()
        .unwrap()
        .retain(|o| o["rfq"] == 71);
    v
}

fn tick(v: &Value, field: &str) -> i64 {
    v[field]["t"]
        .as_i64()
        .unwrap_or_else(|| panic!("missing {field} at {}", v["status"]))
}

#[test]
fn two_cycles_one_history() {
    eprintln!(
        "enrolled unchanged first cycle, returned train, partial cash, detention, four earn boundaries, unknown fuel basis"
    );
    let v = case();
    let baseline = at(&initial(), END);
    assert!(baseline.get("returned").is_none());
    let r = at(&v, END);
    assert_eq!(r["status"], "completed");
    let t = &r["returned"];
    assert_eq!(t["status"], "released_empty");
    let initial = one(&r["unloading"]["cars"], "car", json!("1"));
    assert_eq!(initial["reported_event"], t["release_event"]);
    assert_eq!(initial["completed_event"], t["first_completion"]);
    assert_eq!(t["equipment"]["tare_kg"], initial["tare_kg"]);
    assert_eq!(t["equipment"]["length_mm"], 21_000);
    assert_eq!(t["equipment"]["car_type"], 1);
    assert_eq!(t["location"], json!({"yard":2,"external_custodian":1}));
    assert_eq!(t["train"], "61");
    assert_eq!(t["custodian"], initial["custodian"]);
    assert_eq!(t["remaining_load_kg"], 0);
    let dest = &t["destination"];
    assert_eq!(dest["yard"], 2);
    assert_eq!(dest["unloaded_kg"], 90_000);
    let arrival = tick(t, "arrival_event");
    let complete = tick(dest, "completed_event");
    let reported = tick(dest, "reported_event");
    assert_ne!(t["release_event"], dest["reported_event"]);
    let events = [
        tick(t, "release_event"),
        tick(t, "decision_event"),
        tick(t, "placement_event"),
        tick(t, "loaded_event"),
        tick(t, "boarding_event"),
        tick(t, "pickup_event"),
        tick(t, "departure_event"),
        arrival,
        tick(t, "setout_event"),
        tick(dest, "placed_event"),
        complete,
        reported,
    ];
    assert!(
        events.windows(2).all(|w| w[0] < w[1]),
        "causal order {events:?}"
    );
    assert_eq!(events[6], 57_600_000);
    assert_eq!(complete, arrival + 60_000 + 1 + 300_000 + 1_200_000);
    assert_eq!(reported, complete + 600_000);
    let inventory = one(&r["unloading"]["inventory"], "car", json!(1));
    assert_eq!(inventory["yard"], 2);
    assert_eq!(inventory["reported_ms"], reported);
    assert_eq!(inventory["available_ms"], complete);
    assert_eq!(inventory["may_serve"], json!([9, 19]));
    let unit = one(&t["power"]["fleet"], "locomotive", json!("501"));
    assert_eq!(unit["last_train"], "61");
    assert_eq!(unit["available_ms"], arrival + 3_600_000);
    let idle = one(&t["power"]["fleet"], "locomotive", json!("502"));
    assert_eq!(idle["last_train"], "51");
    let coverage = one(&t["crews"]["coverage"], "train", json!("61"));
    let from = one(
        &r["onward"]["crews"]["coverage"],
        "engineer",
        coverage["engineer"].clone(),
    );
    assert!(matches!(from["train"].as_str(), Some("3" | "4")));
    assert!(
        from["release_ms"].as_i64().unwrap() + 7_200_000 <= coverage["called_ms"].as_i64().unwrap()
    );
    let original = &baseline["commercial"];
    let book = &r["commercial"];
    let charges = rows(&book["charges"]);
    assert_eq!(charges.len(), 9);
    assert_eq!(
        charges
            .iter()
            .map(|c| c["charge"].as_u64().unwrap())
            .collect::<BTreeSet<_>>()
            .len(),
        9
    );
    for charge in rows(&original["charges"]) {
        let next = one(&book["charges"], "leg", charge["leg"].clone());
        for key in [
            "charge",
            "line",
            "payer",
            "shipment",
            "arrival",
            "earned_ms",
            "quote",
        ] {
            assert_eq!(
                charge[key], next[key],
                "prior {key} changed on {}",
                charge["leg"]
            );
        }
    }
    let first = one(&book["charges"], "leg", json!("1:17:8:1:linehaul"));
    let second = one(&book["charges"], "leg", json!("1:17:81:1:linehaul"));
    assert_ne!(first["shipment"], second["shipment"]);
    assert_eq!(second["arrival"], t["arrival_event"]);
    assert_eq!(second["earned_ms"], arrival);
    let detention = one(&book["charges"], "leg", json!("1:17:81:1:demurrage"));
    assert_eq!(detention["earned_ms"], complete);
    assert_eq!(book["recognized_cents"], 415_500);
    let periods = &book["management"]["periods"];
    assert_eq!(periods[0], original["management"]["periods"][0]);
    assert_eq!(periods[0]["opening_cash_cents"], 10_000);
    assert_eq!(periods[1]["closing_cash_cents"], 90_000);
    let prior = one(&periods[0]["open_items"], "leg", first["leg"].clone());
    assert_eq!(prior["cash_applied_cents"], 60_000);
    let outstanding = one(&periods[1]["open_items"], "leg", first["leg"].clone());
    assert_eq!(outstanding["cash_applied_cents"], 20_000);
    assert_eq!(outstanding["closing_cents"], 55_000);
    let backhaul = one(&periods[1]["open_items"], "leg", second["leg"].clone());
    assert_eq!(backhaul["opening_cents"], 0);
    assert_eq!(backhaul["cash_applied_cents"], 0);
    assert_eq!(backhaul["closing_cents"], 135_000);
    let prior_fuel = rows(&baseline["fuel"]["events"]);
    let next_fuel = rows(&r["fuel"]["events"]);
    assert_eq!(prior_fuel.len(), 40);
    assert!(next_fuel.starts_with(prior_fuel));
    assert!(next_fuel.len() > prior_fuel.len());
    assert!(
        next_fuel[40..]
            .iter()
            .all(|e| e["kind"] == "consumed" && e["locomotive"] == "501" && e["train"] == "61")
    );
    assert_eq!(book["fuel"]["payables"], original["fuel"]["payables"]);
    let fuel = &book["fuel"]["totals"];
    for field in ["millilitres", "total_cents"] {
        let amount = |k: &str| fuel[k][field].as_i64().unwrap();
        assert_eq!(
            amount("opening") + amount("acquired"),
            amount("closing") + amount("consumed")
        );
    }
    assert!(book["recognized_crew_cost_cents"].as_i64().unwrap() > 50_496);
    assert!(book["recognized_modeled_fuel_cost_cents"].as_i64().unwrap() > 11_284);
    assert!(book["recognized_operating_cost_cents"].as_i64().unwrap() > 61_780);
    for (horizon, earned) in [
        (arrival - 1, 277_000),
        (arrival, 413_000),
        (complete - 1, 413_000),
        (complete, 415_500),
    ] {
        let cut = at(&v, horizon);
        assert_eq!(cut["commercial"]["recognized_cents"], earned);
        assert!(cut["returned"]["destination"]["reported_event"].is_null());
        no_stock(&cut);
    }
    let mut missing = v;
    missing["commercial"]["fuel"]["opening_values"]
        .as_array_mut()
        .unwrap()
        .retain(|r| r["location"]["id"] != 501);
    let incomplete = at(&missing, END);
    let financial = &incomplete["commercial"];
    assert_eq!(financial["recognized_cents"], 415_500);
    assert_eq!(financial["fuel"]["complete"], false);
    assert!(
        rows(&financial["fuel"]["gaps"])
            .iter()
            .any(|r| r["kind"] == "missing_basis")
    );
    assert!(financial["recognized_operating_cost_cents"].is_null());
    assert!(financial["revenue_less_recorded_operating_cost_cents"].is_null());
    assert_eq!(
        financial["management"]["periods"][1]["closing_cash_cents"],
        90_000
    );
}

#[test]
fn resume_binds_cycle() {
    eprintln!(
        "enrolled seven v4 restarts plus v3 compatibility and seven independent corruption cases"
    );
    let v = case();
    let full = at(&v, END);
    let t = &full["returned"];
    let mut saved = None;
    for until in [
        DECIDE - 1,
        DECIDE,
        DECIDE + 1,
        CLOSE - 1,
        CLOSE,
        57_600_000,
        tick(t, "arrival_event"),
    ] {
        let file = path("checkpoint");
        let before = parse(run(&v, until, None, Some(&file)));
        let same = parse(run(&v, until, Some(&file), None));
        assert_eq!(before, same, "same-cut replay at {until}");
        assert_eq!(
            parse(run(&v, END, Some(&file), None)),
            full,
            "resume at {until}"
        );
        if until == 57_600_000 {
            saved = Some(serde_json::from_slice::<Value>(&fs::read(&file).unwrap()).unwrap());
        }
    }
    let snapshot = saved.unwrap();
    assert_eq!(snapshot["schema"], "frr.boarding-recovery-snapshot/v4");
    for field in ["assignment", "movement", "boarding", "loading"] {
        let mut changed = snapshot.clone();
        assert!(changed["returned"][field].is_string());
        changed["returned"][field] = json!("00".repeat(32));
        refuse(&v, Some(&write("changed", &changed)), "return checkpoint");
    }
    let mut wrong_release = snapshot.clone();
    wrong_release["returned"]["release"]["oseq"] = json!(4);
    refuse(
        &v,
        Some(&write("changed", &wrong_release)),
        "return checkpoint",
    );
    let mut foreign = v.clone();
    foreign["returned"]["turnaround_ms"] = json!(3_600_001);
    refuse(
        &foreign,
        Some(&write("old", &snapshot)),
        "different scenario",
    );
    let mut duplicate = v;
    let job = duplicate["unloading"]["jobs"][0].clone();
    duplicate["unloading"]["jobs"]
        .as_array_mut()
        .unwrap()
        .push(job);
    refuse(&duplicate, None, "repeated");
    let old = initial();
    let file = path("v3");
    parse(run(&old, DECIDE, None, Some(&file)));
    let v3: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(v3["schema"], "frr.boarding-recovery-snapshot/v3");
    assert!(v3.get("returned").is_none());
    assert_eq!(parse(run(&old, END, Some(&file), None)), at(&old, END));
}
