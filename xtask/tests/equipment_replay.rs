//! End-to-end generated topology, admission, live entry recheck and resume.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const CARD: &str = include_str!("../../fixtures/shortline/replay-equipment.json");
const FREIGHT: &str = include_str!("../../fixtures/shortline/retimed-freight.json");

fn dir(test: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("replay-equipment-{test}-{}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    path
}
fn run(card: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "run-physical",
            "--card",
            "shortline-mini/v1",
            "--seed",
            "42",
            "--equipment",
        ])
        .arg(card)
        .args(extra)
        .output()
        .unwrap()
}
fn report(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn fixed_meet_checks_the_real_spans_and_refuses_a_low_siding_envelope() {
    let tmp = dir("fixed");
    let card = tmp.join("envelope.json");
    fs::write(&card, CARD).unwrap();
    let full = report(run(&card, &[]));
    assert_eq!(full["status"], "completed");
    assert_eq!(full["equipment"]["basis"], "declared_synthetic_equipment");
    let trains = full["equipment"]["trains"].as_array().unwrap();
    assert_eq!(trains[0]["cars"].as_array().unwrap().len(), 10);
    assert_eq!(trains[1]["cars"].as_array().unwrap().len(), 18);
    assert_eq!(trains[0]["locomotives"], 0);
    assert_eq!(
        trains
            .iter()
            .map(|r| r["spans"].as_u64().unwrap())
            .sum::<u64>() as usize,
        full["usage"].as_array().unwrap().len()
    );
    let mut input: Value = serde_json::from_str(CARD).unwrap();
    input["siding"] = input["route"].clone();
    let profile = &mut input["siding"]["clearance"]["free_outline_mm"];
    profile[2][1] = json!(3900);
    profile[3][1] = json!(3900);
    fs::write(&card, serde_json::to_vec(&input).unwrap()).unwrap();
    let cut = tmp.join("refused.snapshot");
    let fail = run(
        &card,
        &["--max-events", "0", "--checkpoint", cut.to_str().unwrap()],
    );
    assert!(!fail.status.success());
    let reason = String::from_utf8_lossy(&fail.stderr);
    assert!(
        reason.contains("RC-410") && reason.contains("ClearanceExceeded"),
        "{reason}"
    );
    assert!(!cut.exists());
}

#[test]
fn freight_power_and_post_pickup_basis_resume_exactly_and_changed_lading_refuses_entry() {
    let tmp = dir("freight");
    let card = tmp.join("profile.json");
    fs::write(&card, CARD).unwrap();
    let freight = tmp.join("train.json");
    fs::write(&freight, FREIGHT).unwrap();
    let f = freight.to_str().unwrap();
    let full = report(run(&card, &["--operation", "haulage", "--freight", f]));
    let east = &full["equipment"]["trains"][0];
    assert_eq!(east["locomotives"], 1);
    assert_eq!(
        east["cars"],
        json!(["1", "2", "3", "4", "5", "6", "7", "8", "18", "19"])
    );
    assert_eq!(east["speed_mm_s"], 11_080);
    let checkpoint = tmp.join("switched.snap");
    let snap = checkpoint.to_str().unwrap();
    let args = [
        "--operation",
        "haulage",
        "--freight",
        f,
        "--max-events",
        "1",
        "--checkpoint",
        snap,
    ];
    let paused = report(run(&card, &args));
    assert_eq!(paused["status"], "paused");
    assert_eq!(paused["frontier_tick_ms"], -1);
    assert_eq!(
        report(run(
            &card,
            &["--operation", "haulage", "--freight", f, "--resume", snap]
        )),
        full
    );
    let mut card_data: Value = serde_json::from_str(CARD).unwrap();
    card_data["entry_lading_revisions"] = json!({"18":2});
    fs::write(&card, serde_json::to_vec(&card_data).unwrap()).unwrap();
    let stale_snapshot = run(
        &card,
        &["--operation", "haulage", "--freight", f, "--resume", snap],
    );
    assert!(!stale_snapshot.status.success());
    let next = tmp.join("truth.snap");
    // Proposal passes; the switch before first entry still commits and checkpoints.
    let paused = report(run(
        &card,
        &[
            "--freight",
            f,
            "--max-events",
            "1",
            "--checkpoint",
            next.to_str().unwrap(),
        ],
    ));
    assert!(paused["usage"].as_array().unwrap().is_empty());
    let fail = run(&card, &["--freight", f, "--resume", next.to_str().unwrap()]);
    let reason = String::from_utf8_lossy(&fail.stderr);
    assert!(!fail.status.success());
    assert!(
        reason.contains("RC-731") && reason.contains("StaleBasis"),
        "{reason}"
    );
}

#[test]
fn equipment_input_is_preserved_if_selected_as_output() {
    let tmp = dir("collision");
    let card = tmp.join("profile.json");
    fs::write(&card, CARD).unwrap();
    let fail = run(&card, &["--report", card.to_str().unwrap()]);
    assert_eq!(fail.status.code(), Some(2));
    assert_eq!(fs::read_to_string(&card).unwrap(), CARD);
}
