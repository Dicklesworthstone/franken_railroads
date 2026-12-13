//! Exercise matched demand, physical arrival deltas and incomplete observations.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/shortline/physical-journey.json")
}
fn candidate(name: &str, change: impl FnOnce(&mut Value)) -> PathBuf {
    let mut scenario: Value = serde_json::from_slice(&fs::read(fixture()).unwrap()).unwrap();
    change(&mut scenario);
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("compare-{name}-{}.json", std::process::id()));
    fs::write(&path, serde_json::to_vec(&scenario).unwrap()).unwrap();
    path
}
fn run(left: &Path, right: &Path, until: i64) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["compare-freight", "--baseline"])
        .arg(left)
        .arg("--candidate")
        .arg(right)
        .args(["--until-ms", &until.to_string()])
        .output()
        .unwrap()
}
fn report(left: &Path, right: &Path, until: i64) -> Value {
    let out = run(left, right, until);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn extra_handling_server_advances_the_recovered_car_and_preserves_unknowns() {
    let right = candidate("two-servers", |s| {
        s["physical"]["yards"][1]["servers"] = json!(2);
        s["batches"][0]["requests"]
            .as_array_mut()
            .unwrap()
            .reverse();
    });
    let whole = report(&fixture(), &right, 50_000_000);
    assert_eq!(whole["released_cars"], 4);
    assert_eq!(whole["both_arrived"], 2);
    assert_eq!(whole["without_paired_arrival"], 2);
    let car = &whole["cars"][1];
    assert_eq!(car["car"], "2");
    let a = car["baseline"]["arrival_event"]["t"].as_i64().unwrap();
    let b = car["candidate"]["arrival_event"]["t"].as_i64().unwrap();
    assert!(
        b < a,
        "parallel handling should eliminate car 2's missed express"
    );
    assert_eq!(car["candidate_minus_baseline_ms"], (b - a).to_string());
    assert!(whole["cars"][2]["candidate_minus_baseline_ms"].is_null());

    let partial = report(&fixture(), &right, b);
    let car = &partial["cars"][1];
    assert!(car["baseline"]["arrival_event"].is_null());
    assert_eq!(car["candidate"]["arrival_event"]["t"], b);
    assert!(car["candidate_minus_baseline_ms"].is_null());
    let early = report(&fixture(), &right, 0);
    assert_eq!(early["released_cars"], 0);
    assert!(early["paired_total_delta_ms"].is_null());
    let same = report(&fixture(), &fixture(), 50_000_000);
    assert_eq!(same["unchanged_arrival"], 2);
    assert_eq!(same["paired_total_delta_ms"], "0");
}

#[test]
fn changed_demand_or_geography_refuses_a_comparison() {
    for (name, field, changed) in [
        (
            "deadline",
            "/batches/0/requests/0/promised_delivery_ms",
            json!(0),
        ),
        ("origin", "/batches/0/requests/0/release/origin", json!(99)),
        (
            "promise",
            "/batches/0/requests/0/release/promise",
            json!(99),
        ),
        ("ready", "/batches/0/requests/0/release/ready_ms", json!(0)),
        ("priority", "/batches/0/requests/0/priority", json!(3)),
        ("world", "/physical/seed", json!(999999)),
    ] {
        let right = candidate(name, |s| *s.pointer_mut(field).unwrap() = changed);
        let out = run(&fixture(), &right, 50_000_000);
        assert_eq!(out.status.code(), Some(2), "{name}");
        assert!(
            out.stdout.is_empty(),
            "{name} published a mismatched comparison"
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("comparison"),
            "{name}"
        );
    }
}
