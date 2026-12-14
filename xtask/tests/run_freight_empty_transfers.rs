//! Real empty transfers before loading, including finite shared handling,
//! formation with no seed cars, and the original car/shipment conservation.
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

const INPUT: &str = include_str!("../../fixtures/shortline/physical-empty-transfer.json");
fn input() -> Value {
    serde_json::from_str(INPUT).unwrap()
}
fn path(tag: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("empty-transfer-{tag}-{}.json", std::process::id()))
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
        .filter(|row| row["message"]["kind"] == kind)
        .collect()
}
fn movement<'a>(report: &'a Value, kind: &str, id: u64) -> &'a Value {
    messages(report, kind)
        .into_iter()
        .find(|row| row["message"]["movement"] == id)
        .unwrap()
}
fn release<'a>(report: &'a Value, car: &str) -> &'a Value {
    report["commercial"]["released_cars"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap()
}
fn at(row: &Value) -> i64 {
    row["at_ms"].as_i64().unwrap()
}
fn completed(report: &Value) -> Value {
    json!(messages(report, "empty_transfer_completed"))
}

#[test]
fn two_feeders_form_a_real_train_after_both_physical_transfers() {
    let report = parsed(run("two-feeders", &input(), 100_000_000, &[]));
    let departures = messages(&report, "empty_departure_report");
    assert_eq!(departures.len(), 3);
    assert_eq!(
        movement(&report, "empty_departure_report", 50)["message"]["cars"],
        json!(["1"])
    );
    assert_eq!(
        movement(&report, "empty_departure_report", 51)["message"]["cars"],
        json!(["2"])
    );
    let joined = movement(&report, "empty_departure_report", 52);
    assert_eq!(joined["message"]["cars"], json!(["1", "2"]));
    assert_eq!(joined["message"]["consist"], json!(["1", "2"]));
    let pickup = movement(&report, "empty_transfer_pickup", 52);
    assert_eq!(pickup["message"]["cars"], json!(["1", "2"]));
    assert_eq!(pickup["message"]["yard"], 5);
    let work = messages(&report, "empty_transfer_completed");
    assert_eq!(work.len(), 2);
    for row in &work {
        let inbound = row["message"]["inbound"].as_u64().unwrap();
        assert!(at(pickup) > at(row));
        assert!(at(pickup) > at(movement(&report, "empty_arrival_report", inbound)));
        assert_eq!(row["message"]["server"], 0);
        assert_eq!(row["message"]["work_ms"], 3_000_000);
    }
    assert!(
        work[1]["message"]["started_by"]["t"].as_i64().unwrap() >= at(work[0]),
        "one server cannot overlap jobs"
    );
    assert!(at(joined) > at(pickup));
    assert!(joined["message"]["transfer_hold_ms"].as_u64().unwrap() > 0);
    let mill = movement(&report, "empty_arrival_report", 52);
    for car in ["1", "2"] {
        assert!(release(&report, car)["released_ms"].as_i64().unwrap() > at(mill));
        assert!(release(&report, car)["arrival"].is_object());
    }
    assert_eq!(
        release(&report, "1")["shipment"],
        release(&report, "2")["shipment"]
    );
    assert_eq!(report["commercial"]["recognized_cents"], 272_000);
    assert_eq!(
        report["commercial"]["released_cars"]
            .as_array()
            .unwrap()
            .len(),
        2,
        "no seed or duplicate car"
    );
    eprintln!(
        "two real feeders, conserved empty train formation, finite handling, loaded shipment and revenue checked"
    );
}

#[test]
fn local_stock_and_transferred_stock_keep_one_physical_consist() {
    let mut v = input();
    let supply = &mut v["commercial"]["supply"];
    for car in supply["pool"]["cars"].as_array_mut().unwrap() {
        if car["car"] == 1 {
            car["yard"] = json!(5);
        }
    }
    for car in supply["inventory"].as_array_mut().unwrap() {
        if car["car"] == 1 {
            car["yard"] = json!(5);
        }
    }
    supply["pool"]["moves"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["id"] != 50);
    supply["physical_moves"]["moves"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["movement"] != 50);
    let report = parsed(run("local-stock", &v, 100_000_000, &[]));
    let joined = movement(&report, "empty_departure_report", 52);
    assert_eq!(joined["message"]["cars"], json!(["1", "2"]));
    assert_eq!(
        joined["message"]["consist"],
        json!(["2", "1"]),
        "the one pickup inserts transferred cars at the head"
    );
    assert_eq!(
        movement(&report, "empty_transfer_pickup", 52)["message"]["cars"],
        json!(["2"])
    );
    assert_eq!(
        messages(&report, "empty_transfer_completed").len(),
        1,
        "local stock needs no fictitious inbound job"
    );
    assert_eq!(report["commercial"]["recognized_cents"], 272_000);
}

#[test]
fn successive_empty_transfers_keep_the_same_cars_and_completed_work() {
    let mut v = input();
    let supply = &mut v["commercial"]["supply"];
    for pointer in ["pool", "inventory"] {
        let cars = if pointer == "pool" {
            &mut supply[pointer]["cars"]
        } else {
            &mut supply[pointer]
        };
        for car in cars.as_array_mut().unwrap() {
            car["yard"] = json!(4);
        }
    }
    let moves = supply["pool"]["moves"].as_array_mut().unwrap();
    moves.iter_mut().find(|m| m["id"] == 51).unwrap()["capacity_cars"] = json!(2);
    moves.iter_mut().find(|m| m["id"] == 52).unwrap()["to"] = json!(2);
    moves.push(json!({
        "id":53,"from":2,"to":1,"depart_bucket":3,"arrive_bucket":4,
        "capacity_cars":2,"move_cents_per_car":2500
    }));
    let mut third = supply["physical_moves"]["moves"][2].clone();
    third["movement"] = json!(53);
    third["train"] = json!(53);
    third["ready_ms"] = json!(10_100_000);
    supply["physical_moves"]["moves"]
        .as_array_mut()
        .unwrap()
        .push(third);
    supply["physical_moves"]["transfer_yards"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "yard":2,"servers":1,"handling_ms":500_000
        }));
    let report = parsed(run("successive", &v, 100_000_000, &[]));
    assert_eq!(messages(&report, "empty_departure_report").len(), 3);
    assert_eq!(messages(&report, "empty_transfer_completed").len(), 4);
    for id in [51, 52, 53] {
        assert_eq!(
            movement(&report, "empty_departure_report", id)["message"]["cars"],
            json!(["1", "2"])
        );
    }
    for (inbound, outbound, yard) in [(51, 52, 5), (52, 53, 2)] {
        let pickup = movement(&report, "empty_transfer_pickup", outbound);
        assert_eq!(pickup["message"]["yard"], yard);
        assert_eq!(pickup["message"]["cars"], json!(["1", "2"]));
        assert!(at(pickup) > at(movement(&report, "empty_arrival_report", inbound)));
        for job in messages(&report, "empty_transfer_completed")
            .into_iter()
            .filter(|row| row["message"]["inbound"] == inbound)
        {
            assert!(at(pickup) > at(job));
            assert_eq!(job["message"]["outbound"], outbound);
        }
    }
    assert_eq!(report["commercial"]["recognized_cents"], 272_000);
    for car in ["1", "2"] {
        assert!(
            release(&report, car)["released_ms"].as_i64().unwrap()
                > at(movement(&report, "empty_arrival_report", 53))
        );
    }
    v["commercial"]["supply"]["physical_moves"]["transfer_yards"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let reordered = parsed(run("successive-reordered", &v, 100_000_000, &[]));
    assert_eq!(completed(&report), completed(&reordered));
    eprintln!(
        "three legs, two actual formations, two finite handling pools and one conserved delivered car pair checked"
    );
}

#[test]
fn transfer_capacity_and_feeder_delay_propagate_to_loading_without_replanning() {
    let v = input();
    let one = parsed(run("one-server", &v, 100_000_000, &[]));
    let mut parallel = v.clone();
    parallel["commercial"]["supply"]["physical_moves"]["transfer_yards"][0]["servers"] = json!(2);
    let two = parsed(run("two-servers", &parallel, 100_000_000, &[]));
    assert_eq!(
        messages(&one, "empty_allocation"),
        messages(&two, "empty_allocation")
    );
    assert!(
        at(movement(&two, "empty_departure_report", 52))
            < at(movement(&one, "empty_departure_report", 52))
    );
    assert!(
        release(&two, "2")["released_ms"].as_i64().unwrap()
            < release(&one, "2")["released_ms"].as_i64().unwrap()
    );
    let mut late = v.clone();
    for row in late["commercial"]["supply"]["physical_moves"]["moves"]
        .as_array_mut()
        .unwrap()
    {
        if row["movement"] != 52 {
            row["ready_ms"] = json!(6_100_000);
        }
    }
    let delayed = parsed(run("late-feeders", &late, 100_000_000, &[]));
    assert_eq!(
        messages(&one, "empty_allocation"),
        messages(&delayed, "empty_allocation")
    );
    assert!(
        at(movement(&delayed, "empty_transfer_pickup", 52))
            > at(movement(&one, "empty_transfer_pickup", 52))
    );
    assert!(
        release(&delayed, "2")["released_ms"].as_i64().unwrap()
            > release(&one, "2")["released_ms"].as_i64().unwrap()
    );
    assert_ne!(
        completed(&one),
        completed(&delayed),
        "changed physical input must change its evidence"
    );
}

#[test]
fn transfer_boundaries_hide_future_work_and_resume_exactly() {
    let v = input();
    let whole = parsed(run("whole", &v, 100_000_000, &[]));
    let done = messages(&whole, "empty_transfer_completed");
    let cutoff = at(done[0]);
    let cp = path("after-first-job");
    let name = cp.to_str().unwrap();
    let prefix = parsed(run("prefix", &v, cutoff, &["--checkpoint", name]));
    assert_eq!(messages(&prefix, "empty_transfer_completed").len(), 1);
    assert!(messages(&prefix, "empty_transfer_pickup").is_empty());
    assert!(
        !messages(&prefix, "empty_departure_report")
            .iter()
            .any(|e| e["message"]["movement"] == 52)
    );
    assert!(messages(&prefix, "shipping_instructions").is_empty());
    let resumed = parsed(run("resume", &v, 100_000_000, &["--resume", name]));
    assert_eq!(resumed, whole);
    let before = parsed(run("before-complete", &v, cutoff - 1, &[]));
    assert!(messages(&before, "empty_transfer_completed").is_empty());
    let mut reordered = v;
    for pointer in [
        "/commercial/supply/physical_moves/moves",
        "/commercial/supply/physical_moves/yards",
        "/commercial/supply/pool/moves",
        "/commercial/supply/pool/cars",
        "/commercial/supply/inventory",
    ] {
        reordered
            .pointer_mut(pointer)
            .unwrap()
            .as_array_mut()
            .unwrap()
            .reverse();
    }
    let permuted = parsed(run("permuted", &reordered, 100_000_000, &[]));
    for kind in [
        "empty_departure_report",
        "empty_arrival_report",
        "empty_transfer_started",
        "empty_transfer_completed",
        "empty_transfer_pickup",
        "shipping_instructions",
    ] {
        assert_eq!(
            messages(&whole, kind),
            messages(&permuted, kind),
            "input order changed {kind}"
        );
    }
}

#[test]
fn transfers_need_real_positive_resources_and_each_selected_train() {
    for (pointer, replacement, reason) in [
        (
            "/commercial/supply/physical_moves/transfer_yards",
            json!([]),
            "requires a declared transfer pool",
        ),
        (
            "/commercial/supply/physical_moves/transfer_yards/0/servers",
            json!(0),
            "positive servers",
        ),
        (
            "/commercial/supply/physical_moves/transfer_yards/0/handling_ms",
            json!(0),
            "positive servers",
        ),
        (
            "/commercial/supply/physical_moves/transfer_yards/0/handling_ms",
            json!(25_000_000),
            "before the loaded phase",
        ),
        (
            "/commercial/supply/physical_moves/transfer_yards/0/yard",
            json!(98),
            "unknown yard",
        ),
        (
            "/commercial/supply/physical_moves/moves/2/train",
            json!(51),
            "identity is repeated",
        ),
    ] {
        let mut v = input();
        *v.pointer_mut(pointer).unwrap() = replacement;
        let result = run("refusal", &v, 100_000_000, &[]);
        assert!(!result.status.success());
        let message = String::from_utf8_lossy(&result.stderr);
        assert!(message.contains(reason), "expected {reason} in {message}");
    }
    let mut v = input();
    v["commercial"]["supply"]["physical_moves"]["moves"]
        .as_array_mut()
        .unwrap()
        .pop();
    let result = run("missing-train", &v, 100_000_000, &[]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("no physical card"));
}
