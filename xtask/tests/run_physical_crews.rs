//! Command-level verification of optional crew and equipment guards on the same movement.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../fixtures/shortline")
        .join(name)
}
fn command(card: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_xtask"));
    c.args([
        "run-physical",
        "--card",
        "shortline-mini/v1",
        "--seed",
        "42",
        "--crew",
    ])
    .arg(card);
    c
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
fn qualified_call_covers_the_rear_and_survives_checkpoint_with_equipment() {
    let card = fixture("replay-crews.json");
    let equipment = fixture("replay-equipment.json");
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("crew-{}.checkpoint", std::process::id()));
    let full = report(
        command(&card)
            .arg("--equipment")
            .arg(&equipment)
            .output()
            .unwrap(),
    );
    assert_eq!(full["status"], "completed");
    assert_eq!(full["equipment"]["trains"].as_array().unwrap().len(), 2);
    let coverage = full["crew"]["coverage"].as_array().unwrap();
    assert_eq!(coverage.len(), 2);
    assert_eq!(coverage[0]["engineer"], "101");
    assert_eq!(coverage[1]["conductor"], "202");
    for c in coverage {
        assert!(c["release_ms"].as_i64().unwrap() > c["operate_until_ms"].as_i64().unwrap());
        assert_eq!(c["deadlines"].as_array().unwrap().len(), 2);
    }
    let paused = report(
        command(&card)
            .arg("--equipment")
            .arg(&equipment)
            .args(["--max-events", "7", "--checkpoint"])
            .arg(&scratch)
            .output()
            .unwrap(),
    );
    assert_eq!(paused["status"], "paused");
    assert_eq!(paused["crew"], full["crew"]);
    let resumed = report(
        command(&card)
            .arg("--equipment")
            .arg(&equipment)
            .arg("--resume")
            .arg(&scratch)
            .output()
            .unwrap(),
    );
    assert_eq!(resumed, full);
    let changed = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("changed-crews-{}.json", std::process::id()));
    let mut input: Value = serde_json::from_slice(&fs::read(&card).unwrap()).unwrap();
    input["version"] = json!(2);
    fs::write(&changed, serde_json::to_vec(&input).unwrap()).unwrap();
    let rejected = command(&changed)
        .arg("--equipment")
        .arg(&equipment)
        .arg("--resume")
        .arg(&scratch)
        .output()
        .unwrap();
    assert!(!rejected.status.success());
}

#[test]
fn actual_crew_markoff_prevents_committing_the_proposed_movement() {
    let card = fixture("replay-crews.json");
    let mut input: Value = serde_json::from_slice(&fs::read(&card).unwrap()).unwrap();
    let mut truth = input["roster"].clone();
    truth["employees"][0]["mark_off"] = json!([{"start":-86_400_000,"end":86_400_000}]);
    input["actual_roster"] = truth;
    let changed = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("crew-truth-{}.json", std::process::id()));
    fs::write(&changed, serde_json::to_vec(&input).unwrap()).unwrap();
    let result = command(&changed).output().unwrap();
    assert!(!result.status.success());
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(error.to_ascii_lowercase().contains("crew"), "{error}");
}
