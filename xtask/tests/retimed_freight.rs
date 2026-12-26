//! An actual pickup changes train performance, meet choice and kernel usage.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const SCENARIO: &str = include_str!("../../fixtures/shortline/retimed-freight.json");

fn run(path: &Path, args: &[&str]) -> Output {
    run_card(path, "shortline-mini/v1", args)
}

fn run_card(path: &Path, card: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["run-physical", "--card", card, "--seed", "42", "--freight"])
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

#[test]
fn full_shortline_profile_governs_both_directions_and_binds_checkpoints() {
    let dir = dir("profile");
    let path = dir.join("scenario.json");
    let checkpoint = dir.join("paused.snap");
    let mut scenario: Value = serde_json::from_str(SCENARIO).unwrap();
    scenario["profile"] = json!("profile:sl1-synthetic/v1");
    let write = |input: &Value| fs::write(&path, serde_json::to_vec(input).unwrap()).unwrap();
    write(&scenario);
    let full_card = "shortline/v1";
    let ambiguous = run_card(&path, full_card, &[]);
    assert!(!ambiguous.status.success());
    assert!(String::from_utf8_lossy(&ambiguous.stderr).contains("explicit ruling_grade_ppm"));
    for direction in ["east", "west"] {
        scenario[direction]
            .as_object_mut()
            .unwrap()
            .remove("ruling_grade_ppm");
    }
    write(&scenario);
    assert!(
        !run(&path, &[]).status.success(),
        "full profile admitted on mini layout"
    );
    let observed = success(run_card(&path, full_card, &[]));
    let trains = observed["trains"].as_array().unwrap();
    assert_eq!(trains[0]["ruling_grade_ppm"], 12_000);
    assert_eq!(trains[1]["ruling_grade_ppm"], 15_000);
    assert!(!trains[0]["rail_profile_digest"].is_null());
    let bound = frr_gen::generated::ShortlineCards::load()
        .unwrap()
        .digests();
    assert_eq!(
        trains[0]["rail_profile_digest"],
        bound.profile.to_content_hash().to_string()
    );
    assert_eq!(
        trains[0]["rail_profile_digest"],
        trains[1]["rail_profile_digest"]
    );
    let saved = checkpoint.to_str().unwrap();
    success(run_card(
        &path,
        full_card,
        &["--max-events", "2", "--checkpoint", saved],
    ));
    assert_eq!(
        success(run_card(&path, full_card, &["--resume", saved])),
        observed
    );
    scenario.as_object_mut().unwrap().remove("profile");
    scenario["east"]["ruling_grade_ppm"] = json!(12_000);
    scenario["west"]["ruling_grade_ppm"] = json!(15_000);
    write(&scenario);
    let manual = success(run_card(&path, full_card, &[]));
    assert_eq!(manual["totals"], observed["totals"]);
    for (index, train) in trains.iter().enumerate() {
        assert_eq!(
            manual["trains"][index]["planned_tail_clear_ms"],
            train["planned_tail_clear_ms"]
        );
        assert_eq!(
            manual["trains"][index]["speed_mm_per_s"],
            train["speed_mm_per_s"]
        );
    }
    assert_ne!(manual["input_digest"], observed["input_digest"]);
    assert!(
        !run_card(&path, full_card, &["--resume", saved])
            .status
            .success()
    );
}
