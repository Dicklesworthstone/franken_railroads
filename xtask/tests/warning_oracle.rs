//! BDX-0063. The independent search reads only the original assignment grid.
//! It has no access to the production warning results or the timing scorer.
use frr_core::Digest;
use serde_json::{Value, json};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
    sync::OnceLock,
};

fn grid() -> &'static [u8] {
    static DATA: OnceLock<Vec<u8>> = OnceLock::new();
    DATA.get_or_init(|| {
        let source =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/shortline/car-orders.json");
        let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["compare-car-orders", "--scenario"])
            .arg(source)
            .output()
            .unwrap();
        assert!(
            output.status.success() && output.stderr.is_empty(),
            "{:?}",
            output.stderr
        );
        let grid: Value = serde_json::from_slice(&output.stdout).unwrap();
        let cases = grid["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 96);
        for row in cases {
            let scenario = row["scenario_json"].as_str().unwrap().as_bytes();
            assert_eq!(
                row["report"]["input_digest"],
                Digest::hash(scenario).to_string(),
                "wrong native book for {}",
                row["context_id"]
            );
        }
        output.stdout
    })
}

fn check(name: &str) -> Value {
    let data = grid();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../e2e/lib/test_warning_oracle.py");
    let mut child = Command::new("python3")
        .arg("-IB")
        .arg(script)
        .arg(name)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(data).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{name} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["test"], name);
    eprintln!("{result}");
    result["observed"].take()
}

#[test]
fn blind_policy_pair() {
    let result = check("blind_policy_pair");
    assert_eq!(result["first_divergence"]["check"], "investment");
}

#[test]
fn binary_rule_counts() {
    let result = check("binary_rule_counts");
    assert_eq!(result["visited"], 64 + 3 * 4096 + 262144);
    assert_eq!(result["partitions"][0]["distinct_ties"], 2);
}

#[test]
fn split_invariance() {
    let result = check("split_invariance");
    assert_eq!(result["preserved_partitions"], 5);
    assert_eq!(
        result["noisy"],
        json!({"numerator":22860, "denominator":400})
    );
}

#[test]
fn accuracy_endpoints() {
    let result = check("accuracy_endpoints");
    assert_eq!(result["accuracy"][0]["gross"]["numerator"], 0);
    assert_eq!(
        result["accuracy"][6]["gross"],
        json!({"numerator":9800, "denominator":400})
    );
}

#[test]
fn zero_mass_state() {
    let result = check("zero_mass_state");
    assert_eq!(result["unreachable"]["mass"], 0);
    assert_eq!(result["added_mass"]["status"], "unresolved");
}

#[test]
fn receipt_misbinding() {
    let result = check("receipt_misbinding");
    assert_eq!(result["first_divergence"]["check"], "binding");
    assert_eq!(result["filled"], 3);
}

#[test]
fn exhaustion_is_unresolved() {
    let result = check("exhaustion_is_unresolved");
    assert_eq!(result["complete"], 4096);
    assert_eq!(
        result["partial"],
        json!({"status":"unresolved", "visited":4095, "required":4096})
    );
}

#[test]
fn future_stock() {
    let result = check("future_stock");
    assert_eq!(result["first_divergence"]["check"], "submission");
    assert_eq!(result["leak"]["check"], "opening_stock");
}

#[test]
fn event_order() {
    let result = check("event_order");
    assert_eq!(result["first_divergence"]["check"], "signal_delivery");
}
