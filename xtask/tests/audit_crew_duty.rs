use serde_json::Value;
use std::{path::Path, process::Command};

#[test]
fn actual_journal_reports_first_violating_tick_in_an_open_securement() {
    let exe = env!("CARGO_BIN_EXE_xtask");
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/crew/actual_duty_audit.json");
    let output = Command::new(exe)
        .args(["audit-crew-duty", "--scenario"])
        .arg(path)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "{:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    let audit: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(audit["status"], "violation");
    assert_eq!(audit["regime_id"], 5);
    assert_eq!(audit["regime_version"], 1);
    assert_eq!(audit["employees"][0]["status"], "within_limits");
    let second = &audit["employees"][1];
    assert_eq!(second["employee_serial"], 2);
    assert_eq!(second["evidence_cut"], 9);
    let v = &second["report"]["violations"];
    assert_eq!(
        (v[0]["clause"].as_str(), v[0]["at"].as_i64()),
        (Some("tour_duty"), Some(7))
    );
    assert_eq!(
        (v[1]["clause"].as_str(), v[1]["at"].as_i64()),
        (Some("rolling_duty"), Some(8))
    );
    assert!(
        Command::new(exe)
            .args(["audit-crew-duty", "--help"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(
        Command::new(exe)
            .arg("audit-crew-duty")
            .output()
            .unwrap()
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn incomplete_prefix_and_open_overrun_are_both_visible_to_the_operator() {
    use std::{
        fs::OpenOptions,
        io::Write,
        time::{SystemTime, UNIX_EPOCH},
    };
    let mut facts: Value =
        serde_json::from_str(include_str!("../../fixtures/crew/actual_duty_audit.json")).unwrap();
    facts["employees"][1]["history"]["basis"] = "missing".into();
    facts["employees"][1]["history"]["records"] = serde_json::json!([]);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "frr-audit-duty-{}-{stamp}.json",
        std::process::id()
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    file.write_all(&serde_json::to_vec(&facts).unwrap())
        .unwrap();
    drop(file);
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["audit-crew-duty", "--scenario"])
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "{:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    let audit: Value = serde_json::from_slice(&output.stdout).unwrap();
    let employee = &audit["employees"][1];
    assert_eq!(audit["status"], "violation");
    assert_eq!(employee["status"], "violation");
    assert_eq!(
        employee["report"]["incomplete_history"],
        serde_json::json!(["minimum_rest", "tour_duty", "rolling_duty"])
    );
    assert_eq!(employee["report"]["violations"][0]["at"], 7);
    assert_eq!(employee["report"]["violations"][1]["at"], 8);
}
