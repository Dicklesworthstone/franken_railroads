use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const FIXTURE: &[u8] = include_bytes!("../../fixtures/shortline/yard-capacity.json");

fn run(name: &str, scenario: &Value) -> Output {
    let file = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("yard-{name}-{}.json", std::process::id()));
    fs::write(&file, serde_json::to_vec(scenario).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["yard-capacity", "--scenario"])
        .arg(file)
        .output()
        .unwrap()
}

#[test]
fn reduced_receiving_capacity_names_both_jobs_and_a_delayed_cut_fits() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    let overloaded = run("overload", &scenario);
    assert_eq!(
        overloaded.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&overloaded.stderr)
    );
    let report: Value = serde_json::from_slice(&overloaded.stdout).unwrap();
    assert_eq!(report["status"], "overloaded");
    let conflict = &report["conflicts"][0];
    assert_eq!(conflict["name"], "North receiving");
    assert_eq!(conflict["from_ms"], 30_600_000);
    assert_eq!(conflict["to_ms"], 32_400_000);
    assert_eq!(conflict["required_slots"], "2");
    assert_eq!(conflict["available_slots"], 1);
    assert_eq!(conflict["contributors"][0]["name"], "Inbound mill local");
    assert_eq!(conflict["contributors"][0]["source"]["symbol"], 10);
    assert_eq!(
        conflict["contributors"][1]["name"],
        "Outbound interchange cut"
    );
    assert_eq!(conflict["contributors"][1]["source"]["id"], 204);
    scenario["jobs"][1]["from_ms"] = json!(32_400_000);
    let fixed = run("overload", &scenario);
    assert_eq!(fixed.status.code(), Some(0));
    let report: Value = serde_json::from_slice(&fixed.stdout).unwrap();
    assert_eq!(report["status"], "fits");
    assert_eq!(report["peaks"][0]["required_slots"], "1");
}

#[test]
fn missing_track_supply_is_reported_as_invalid_input() {
    let mut scenario: Value = serde_json::from_slice(FIXTURE).unwrap();
    scenario["tracks"][0]["supply"]
        .as_array_mut()
        .unwrap()
        .remove(1);
    let unknown = run("missing", &scenario);
    assert_eq!(unknown.status.code(), Some(2));
    let detail = String::from_utf8_lossy(&unknown.stderr);
    for value in [
        "missing capacity on track 8",
        "30600000, 32400000",
        "Inbound mill local",
        "Outbound interchange cut",
    ] {
        assert!(detail.contains(value), "{detail} lacks {value}");
    }
}
