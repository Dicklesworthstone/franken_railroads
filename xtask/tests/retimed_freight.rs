//! An actual pickup changes train performance, meet choice and kernel usage.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const SCENARIO: &str = include_str!("../../fixtures/shortline/retimed-freight.json");

fn run(path: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "run-physical",
            "--card",
            "shortline-mini/v1",
            "--seed",
            "42",
            "--freight",
        ])
        .arg(path)
        .args(args)
        .output()
        .unwrap()
}

fn success(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("freight-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn pickup_retimes_both_trains_and_resume_preserves_the_new_trace() {
    let dir = dir("retime");
    let path = dir.join("scenario.json");
    fs::write(&path, SCENARIO).unwrap();
    let full = success(run(&path, &[]));
    let [east, west] = [&full["trains"][0], &full["trains"][1]];
    assert_eq!(east["cars"], 10);
    assert_eq!(east["length_mm"], "232000");
    assert_eq!(east["gross_kg"], "1380000");
    assert_eq!(west["gross_kg"], "450000");
    assert_eq!(full["cars"], 19);
    assert_eq!(full["siding_train"], west["train"]);
    assert_eq!(
        full["totals"]["gross_mass_distance_kg_mm"],
        "48773092320000"
    );
    assert_eq!(full["totals"]["car_distance_mm"], "506430576");
    for movement in full["usage"].as_array().unwrap() {
        let train = if movement["train"] == east["train"] {
            east
        } else {
            west
        };
        assert_eq!(movement["gross_kg"], train["gross_kg"]);
    }
    let car_mm: u128 = full["usage"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| {
            let distance = u["distance_mm"].as_str().unwrap().parse::<u128>().unwrap();
            distance * if u["train"] == east["train"] { 10 } else { 9 }
        })
        .sum();
    assert_eq!(full["totals"]["car_distance_mm"], car_mm.to_string());
    let cut = dir.join("after-pickup.snap");
    let cut = cut.to_str().unwrap();
    let paused = success(run(&path, &["--max-events", "1", "--checkpoint", cut]));
    assert_eq!(paused["frontier_tick_ms"], -1);
    assert!(paused["usage"].as_array().unwrap().is_empty());
    assert_eq!(success(run(&path, &["--resume", cut])), full);

    let mut scenario: Value = serde_json::from_str(SCENARIO).unwrap();
    scenario["switches"] = json!([]);
    fs::write(&path, serde_json::to_vec(&scenario).unwrap()).unwrap();
    let lighter = success(run(&path, &[]));
    let original = &lighter["trains"][0];
    let speed = |v: &Value| {
        v["speed_mm_per_s"]
            .as_str()
            .unwrap()
            .parse::<u64>()
            .unwrap()
    };
    assert_eq!(speed(east), 11_080);
    assert_eq!(speed(original), 13_275);
    assert_eq!(lighter["siding_train"], original["train"]);
    assert_ne!(
        west["planned_tail_clear_ms"],
        lighter["trains"][1]["planned_tail_clear_ms"]
    );
    assert!(!run(&path, &["--resume", cut]).status.success());
}

#[test]
fn stale_pickup_is_refused_before_any_checkpoint_is_written() {
    let dir = dir("refuse");
    let file = dir.join("invalid.json");
    let mut scenario: Value = serde_json::from_str(SCENARIO).unwrap();
    scenario["switches"][0]["pick_up"] = json!([9]);
    fs::write(&file, serde_json::to_vec(&scenario).unwrap()).unwrap();
    let cut = dir.join("never-written.snap");
    let output = run(&file, &["--checkpoint", cut.to_str().unwrap()]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("departure exchange"));
    assert!(!cut.exists());
}
