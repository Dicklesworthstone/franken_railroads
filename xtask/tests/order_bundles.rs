//! BDX-0060. Exercise the public file boundary and the real native comparator.
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

fn command(name: &str, input: &Path, expected: i32) -> Vec<u8> {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([name, "--scenario"])
        .arg(input)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(expected),
        "{name} {}: {}",
        input.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty(), "{name} {:?}", output.stderr);
    output.stdout
}

fn save(label: &str, raw: &[u8]) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bundles-{}-{label}.json", std::process::id()));
    fs::File::create_new(&path).unwrap().write_all(raw).unwrap();
    path
}

fn unresolved(name: &str, raw: &[u8], cause: &str) {
    let result = command("order-bundles", &save(name, raw), 2);
    let report: Value = serde_json::from_slice(&result).unwrap();
    assert_eq!(report["schema"], "frr.shortline-order-bundles/v1");
    assert_eq!(report["status"], "unresolved");
    assert_eq!(report["cells"], json!([]));
    assert!(report.get("timing_changes").is_none());
    assert!(
        report["reason"].as_str().unwrap().contains(cause),
        "{name}: {report}"
    );
    eprintln!("{name} refused without an estimate: {}", report["reason"]);
}

#[test]
fn saved_order_plans_are_replayed_before_emitting_any_estimates() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/shortline/car-orders.json");
    let bytes = command("compare-car-orders", &path, 0);
    let mut grid: Value = serde_json::from_slice(&bytes).unwrap();
    let direct = command("order-bundles", &path, 0);
    let result: Value = serde_json::from_slice(&direct).unwrap();
    assert_eq!(result["source_sha256"], grid["source_sha256"]);
    assert_eq!(result["status"], "resolved");
    assert_eq!(result["scope"], "evaluator_only");
    assert_eq!(result["reality"], "no-claim");
    let cells = result["cells"].as_array().unwrap();
    assert_eq!(cells.len(), 6);
    for cell in cells {
        assert_eq!(cell["plans"].as_array().unwrap().len(), 16);
        assert_eq!(cell["terms"].as_array().unwrap().len(), 16);
        assert_eq!(cell["marginals"].as_array().unwrap().len(), 76);
    }
    assert_eq!(result["timing_changes"].as_array().unwrap().len(), 112);
    let rows = grid["cases"].as_array_mut().unwrap();
    assert_eq!(rows.len(), 96);
    rows.reverse();
    let reversed = save("permuted", &serde_json::to_vec(&grid).unwrap());
    assert_eq!(direct, command("order-bundles", &reversed, 0));
    eprintln!(
        "96 plans, 456 marginal comparisons, 112 timing comparisons, identical after reversal"
    );

    let refuse = |name: &str, altered: &Value, cause| {
        unresolved(name, &serde_json::to_vec(altered).unwrap(), cause);
    };
    let mut changed = grid.clone();
    changed["cases"].as_array_mut().unwrap().pop();
    refuse("missing", &changed, "missing context");
    let mut changed = grid.clone();
    changed["cases"][1] = grid["cases"][0].clone();
    refuse("duplicate", &changed, "duplicate context");
    let mut changed = grid.clone();
    changed["cases"][0]["report"]["orders"][0]["assignments"][0]["loaded"]["delivery_ms"] =
        json!(0);
    refuse("forged-receipt", &changed, "replay mismatch");
    grid["source_sha256"] = json!("different-source");
    refuse("context", &grid, "baseline");
    unresolved("truncated", &bytes[..bytes.len() / 2], "comparison JSON");
}
