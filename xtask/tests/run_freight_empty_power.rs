//! One finite locomotive fleet powers empty positioning and loaded freight.
//! These scenarios run the real CLI, physical replay and independent power check.
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

const INPUT: &str = include_str!("../../fixtures/shortline/empty-power-journey.json");
const FINISH: i64 = 100_000_000;

fn path(tag: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "empty-power-{tag}-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
fn run(tag: &str, value: &Value, until: i64, extra: &[&str]) -> Output {
    let scenario = path(tag);
    fs::write(&scenario, serde_json::to_vec(value).unwrap()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(scenario)
        .args(["--until-ms", &until.to_string()])
        .args(extra)
        .output()
        .unwrap();
    eprintln!(
        "case={tag} until={until} exit={:?} stderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}
fn parsed(output: Output) -> Value {
    assert!(
        output.status.success(),
        "named empty power execution failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
fn refused(output: Output, reason: &str) {
    assert_eq!(output.status.code(), Some(2), "{reason}");
    assert!(
        !output.status.success(),
        "{reason}: invalid locomotive chain was accepted"
    );
    assert!(
        output.stdout.is_empty(),
        "{reason}: refusal emitted a successful observer report"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("power"),
        "{reason}: expected a power refusal, got {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn checkpoint_cannot_replace_power_scenario() {
    // The original prefix test reused this tag for its input and output.
    let original = path("before-first-departure");
    let saved = path("before-first-departure");
    assert_ne!(original, saved);
    fs::write(&original, INPUT).unwrap();
    let refused = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-freight", "--scenario"])
        .arg(&original)
        .args(["--until-ms", "4099999", "--checkpoint"])
        .arg(&original)
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&refused.stderr);
    eprintln!("same-path checkpoint refused: {error}");
    assert_eq!(refused.status.code(), Some(2));
    assert!(refused.stdout.is_empty());
    assert!(error.contains("checkpoint must not overwrite the scenario"));
    assert_eq!(fs::read(&original).unwrap(), INPUT.as_bytes());
    assert!(!saved.exists());
}
fn unit<'a>(power: &'a Value, locomotive: &str) -> &'a Value {
    power["fleet"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["locomotive"] == locomotive)
        .unwrap_or_else(|| panic!("missing locomotive {locomotive}: {power}"))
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
fn at(row: &Value) -> i64 {
    row["at_ms"].as_i64().unwrap()
}
fn release<'a>(report: &'a Value, car: &str) -> &'a Value {
    report["commercial"]["released_cars"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == car)
        .unwrap()
}
fn turnaround(value: &mut Value, train: u64, duration: u64) {
    value["physical"]["power"]["duties"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["train"] == train)
        .unwrap()["turnaround_ms"] = json!(duration);
}

#[test]
fn turnaround_is_binding() {
    let mut input: Value = serde_json::from_str(INPUT).unwrap();
    let control = parsed(run("turn-control", &input, FINISH, &[]));
    let clear = movement(&control, "empty_arrival_report", 50)["message"]["arrival_by"]["t"]
        .as_i64()
        .unwrap();
    let first = at(movement(&control, "empty_departure_report", 52));
    let eligible = first + 1_000_000;
    turnaround(&mut input, 50, u64::try_from(eligible - clear).unwrap());
    let checkpoint = path("turn-prefix");
    let before = parsed(run(
        "turn-before",
        &input,
        eligible - 1,
        &["--checkpoint", checkpoint.to_str().unwrap()],
    ));
    let free = unit(&before["empty_resources"]["power"], "501");
    assert_eq!(free["last_train"], "50");
    assert_eq!(free["available_ms"], eligible);
    assert_eq!(free["status"], "unavailable");
    assert!(free["train"].is_null());
    assert_eq!(messages(&before, "empty_departure_report").len(), 2);
    let entered = parsed(run("turn-enter", &input, eligible, &[]));
    let held = unit(&entered["empty_resources"]["power"], "501");
    assert_eq!(held["at_anchor"], free["at_anchor"]);
    assert_eq!(held["train"], "52");
    let admitted = movement(&entered, "empty_departure_report", 52);
    let msg = &admitted["message"];
    let ms = |field: &str| msg[field].as_i64().unwrap();
    assert_eq!(at(admitted), eligible);
    assert_eq!(
        ms("requested_ms") + ms("transfer_hold_ms"),
        ms("transfer_ready_ms")
    );
    assert_eq!(
        ms("transfer_ready_ms") + ms("traffic_hold_ms") + ms("power_hold_ms") + ms("crew_hold_ms"),
        eligible
    );
    assert!(ms("power_hold_ms") >= 1_000_000);
    eprintln!(
        "501 rear_clear={clear} earliest={eligible} entry={} transfer={} power={} traffic={}",
        msg["committed_by"],
        ms("transfer_hold_ms"),
        ms("power_hold_ms"),
        ms("traffic_hold_ms")
    );
    let later = parsed(run(
        "turn-after",
        &input,
        FINISH,
        &["--resume", checkpoint.to_str().unwrap()],
    ));
    assert_eq!(later, parsed(run("turn-direct", &input, FINISH, &[])));
    for train in [50, 51] {
        for (kind, key) in [
            ("empty_departure_report", "committed_by"),
            ("empty_arrival_report", "arrival_by"),
        ] {
            assert_eq!(
                movement(&later, kind, train)["message"][key],
                movement(&control, kind, train)["message"][key],
                "prior {kind} train {train} moved"
            );
        }
    }
    for car in ["1", "2"] {
        let old = release(&control, car)["released_ms"].as_i64().unwrap();
        let new = release(&later, car)["released_ms"].as_i64().unwrap();
        eprintln!("car={car} control_release={old} waited_release={new}");
        assert!(new > old);
    }
    assert_eq!(unit(&later["onward"]["power"], "501")["last_train"], "3");
    assert_eq!(
        unit(&later["onward"]["power"], "502"),
        unit(&control["empty_resources"]["power"], "502")
    );
}

#[test]
fn one_named_fleet_survives_empty_transfer_loading_waiting_and_resume() {
    let original: Value = serde_json::from_str(INPUT).unwrap();
    let whole = parsed(run("whole", &original, FINISH, &[]));
    assert_eq!(whole["status"], "completed");
    assert_eq!(whole["commercial"]["recognized_cents"], 272_000);
    assert_eq!(messages(&whole, "empty_departure_report").len(), 3);
    assert_eq!(
        movement(&whole, "empty_departure_report", 52)["message"]["cars"],
        json!(["1", "2"]),
        "named power cannot change the allocated or physically transferred cars"
    );
    let empty = &whole["empty_resources"]["power"];
    let loaded = &whole["onward"]["power"];
    assert_eq!(empty["fleet"].as_array().unwrap().len(), 4);
    assert_eq!(loaded["fleet"].as_array().unwrap().len(), 4);
    assert_eq!(unit(empty, "501")["last_train"], "52");
    assert_eq!(unit(loaded, "501")["last_train"], "3");
    assert_eq!(unit(loaded, "102")["last_train"], "2");
    assert_eq!(unit(loaded, "103")["last_train"], "4");
    assert_eq!(
        unit(loaded, "502")["last_train"],
        "51",
        "the loaded phase must retain the unused engine's actual empty duty"
    );
    assert_eq!(
        unit(empty, "502")["at_anchor"],
        unit(loaded, "502")["at_anchor"],
        "an engine at the empty-only transfer yard cannot teleport"
    );
    assert_ne!(
        unit(empty, "501")["at_anchor"],
        unit(loaded, "501")["at_anchor"]
    );
    for fleet in [empty, loaded] {
        for row in fleet["fleet"].as_array().unwrap() {
            assert!(row["train"].is_null());
            assert_eq!(row["status"], "available");
        }
    }

    let departure = at(movement(&whole, "empty_departure_report", 50));
    let checkpoint = path("before-first-departure");
    let checkpoint_name = checkpoint.to_str().unwrap();
    let before = parsed(run(
        "before-first-departure",
        &original,
        departure - 1,
        &["--checkpoint", checkpoint_name],
    ));
    let before_unit = unit(&before["empty_resources"]["power"], "501");
    assert!(before_unit["train"].is_null());
    assert!(before_unit["last_train"].is_null());
    assert_eq!(before_unit["available_ms"], 0);
    assert!(
        before["onward"]["power"].is_null() && before["physical"]["power"].is_null(),
        "the final empty fleet may not leak into a prefix through loaded observers"
    );
    assert!(messages(&before, "empty_departure_report").is_empty());
    let entered = parsed(run("first-entry", &original, departure, &[]));
    assert_eq!(
        unit(&entered["empty_resources"]["power"], "501")["train"],
        "50"
    );
    assert!(
        entered["onward"]["power"].is_null(),
        "loaded power must remain hidden while empty positioning is active"
    );
    let resumed = parsed(run(
        "resumed",
        &original,
        FINISH,
        &["--resume", checkpoint_name],
    ));
    assert_eq!(resumed, whole, "checkpoint changed named resource custody");

    let empty_done = at(movement(&whole, "empty_arrival_report", 52));
    let handed_over = parsed(run("phase-handoff", &original, empty_done, &[]));
    let carried = unit(&handed_over["onward"]["power"], "501");
    assert_eq!(carried["last_train"], "52");
    assert_eq!(carried["at_anchor"], unit(empty, "501")["at_anchor"]);
    assert_eq!(
        carried["available_ms"],
        unit(empty, "501")["available_ms"],
        "handoff must carry actual availability, including turnaround"
    );
    assert!(carried["train"].is_null());

    // Rear clearance of the loaded train provides an independently committed
    // observation time within its movement, rather than an assumed timetable.
    let arrival = whole["physical"]["car_arrivals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["car"] == "1" && row["train"] == "1")
        .unwrap()["committed_by"]["t"]
        .as_i64()
        .unwrap();
    let carrying = parsed(run("loaded-movement", &original, arrival - 1, &[]));
    assert_eq!(unit(&carrying["onward"]["power"], "501")["train"], "1");

    // Force a real power wait after the transfer pool has already prepared the
    // cars. The unit's release comes from the actual empty arrival, not the
    // optimizer's bucket. Keep the added delay small enough for the loaded phase.
    let old_departure = at(movement(&whole, "empty_departure_report", 52));
    let rear_clear = movement(&whole, "empty_arrival_report", 50)["message"]["arrival_by"]["t"]
        .as_i64()
        .unwrap();
    let mut delayed = original.clone();
    let added_turnaround = u64::try_from(old_departure - rear_clear + 1_000_000).unwrap();
    turnaround(&mut delayed, 50, added_turnaround);
    let waited = parsed(run("turnaround-wait", &delayed, FINISH, &[]));
    let admitted = movement(&waited, "empty_departure_report", 52);
    assert!(at(admitted) >= old_departure + 1_000_000);
    assert!(admitted["message"]["power_hold_ms"].as_u64().unwrap() > 0);
    assert_eq!(
        messages(&whole, "empty_allocation"),
        messages(&waited, "empty_allocation")
    );
    for car in ["1", "2"] {
        assert!(
            release(&waited, car)["released_ms"].as_i64().unwrap()
                > release(&whole, car)["released_ms"].as_i64().unwrap(),
            "actual empty power delay must propagate to loading"
        );
    }
    delayed["physical"]["power"]["wait_for_power"] = json!(false);
    refused(
        run("fixed-duty-overlap", &delayed, FINISH, &[]),
        "fixed-time reuse before turnaround",
    );

    let mut unavailable_after_empty = original.clone();
    turnaround(&mut unavailable_after_empty, 52, 100_000_000);
    refused(
        run(
            "loaded-reuse-before-turnaround",
            &unavailable_after_empty,
            FINISH,
            &[],
        ),
        "loaded duty must retain the empty duty's turnaround",
    );

    for (pointer, replacement, reason) in [
        (
            "/physical/power/units/0/yard",
            json!(1),
            "wrong initial locomotive location",
        ),
        (
            "/physical/power/assignments/2/units/0/locomotive",
            json!(9999),
            "unknown assigned locomotive",
        ),
        (
            "/physical/power/duties/2/locomotives",
            json!(2),
            "physical and named complement mismatch",
        ),
    ] {
        let mut invalid = original.clone();
        *invalid.pointer_mut(pointer).unwrap() = replacement;
        refused(run("invalid-chain", &invalid, FINISH, &[]), reason);
    }
    let mut missing = original.clone();
    missing["physical"]["power"]["duties"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["train"] != 52);
    refused(
        run("missing-empty-duty", &missing, FINISH, &[]),
        "missing selected empty duty",
    );

    let mut reordered = original;
    for pointer in [
        "/physical/power/units",
        "/physical/power/duties",
        "/physical/power/assignments",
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
    let permuted = parsed(run("permuted", &reordered, FINISH, &[]));
    assert_eq!(
        whole["empty_resources"]["power"],
        permuted["empty_resources"]["power"]
    );
    assert_eq!(whole["onward"]["power"], permuted["onward"]["power"]);
    for id in [50, 51, 52] {
        assert_eq!(
            at(movement(&whole, "empty_departure_report", id)),
            at(movement(&permuted, "empty_departure_report", id))
        );
    }
    assert_eq!(
        whole["commercial"]["recognized_cents"],
        permuted["commercial"]["recognized_cents"]
    );
    eprintln!(
        "one finite fleet covered three empty trains and four loaded services; actual custody, turnaround waiting, prefix isolation, resume and invalid chains checked"
    );
}
