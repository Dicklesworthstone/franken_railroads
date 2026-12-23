//! BDX-0059. Feed the real intervention output to the separate Python
//! enumeration and prefix walk. No Rust planner constructs expected values.
use frr_core::Digest;
use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::{Command, Output, Stdio},
    sync::OnceLock,
};

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn successful(label: &str, output: Output) -> Vec<u8> {
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{label}: {}\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

fn grid() -> &'static Path {
    static GRID: OnceLock<std::path::PathBuf> = OnceLock::new();
    GRID.get_or_init(|| {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("order-oracle-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let output = Command::new(XTASK)
            .args([
                "compare-car-orders",
                "--scenario",
                "fixtures/shortline/car-orders.json",
            ])
            .current_dir(ROOT)
            .output()
            .unwrap();
        let bytes = successful("native grid", output);
        let grid: Value = serde_json::from_slice(&bytes).unwrap();
        let rows = grid["cases"].as_array().unwrap();
        assert_eq!(rows.len(), 96);
        for row in rows {
            let input = row["scenario_json"].as_str().unwrap().as_bytes();
            assert_eq!(
                row["report"]["input_digest"],
                Digest::hash(input).to_string(),
                "native scenario identity for {}",
                row["context_id"]
            );
        }
        let path = dir.join("native-grid.json");
        fs::write(&path, bytes).unwrap();
        path
    })
}

fn check(case: &str) -> Value {
    let source = grid();
    let dir = source.parent().unwrap().join(case);
    fs::create_dir(&dir).unwrap();
    let output = Command::new("python3")
        .arg("-IB")
        .arg(Path::new(ROOT).join("e2e/lib/order_oracle_checks.py"))
        .args(["integration", XTASK, case])
        .stdin(Stdio::from(fs::File::open(source).unwrap()))
        .current_dir(dir)
        .output()
        .unwrap();
    let value: Value = serde_json::from_slice(&successful(case, output)).unwrap();
    eprintln!("{case} {value}");
    value
}

#[test]
fn full_tuple_census() {
    let results = check("full_tuple_census");
    assert_eq!(results["arms"], 96);
    assert_eq!(results["visited"], 32_928);
    assert_eq!(results["gap"], 0);
    assert_eq!(results["filled"], results["best"]);
    for defect in ["missing", "repeated"] {
        assert_eq!(results[defect]["rejected_at"]["check"], "census");
    }
    for defect in ["missing_case", "duplicate_case"] {
        assert_eq!(check(defect)["rejected_at"]["check"], "roster");
    }
}

#[test]
fn priority_preserving_tie() {
    let swap = check("priority_preserving_tie");
    assert_eq!(swap["rejected_at"]["check"], "selection");
    assert_eq!(swap["rejected_at"]["where"], "100");
}

#[test]
fn report_visibility() {
    let early = check("report_visibility");
    assert_eq!(early["rejected_at"]["check"], "report_unavailable");
    assert_eq!(early["rejected_at"]["actual"][1], 120_000);
}

#[test]
fn path_has_capacity() {
    let extra = check("path_has_capacity");
    assert_eq!(extra["rejected_at"]["check"], "capacity");
    assert_eq!(
        extra["rejected_at"]["actual"],
        serde_json::json!(["empty-feeder", [100, 101]])
    );
}

#[test]
fn cutoff_is_strict() {
    let tie = check("cutoff_is_strict");
    assert_eq!(tie["rejected_at"]["check"], "loaded_cutoff");
    assert_eq!(
        tie["rejected_at"]["actual"],
        serde_json::json!([3_600_000, 3_600_000])
    );
}

#[test]
fn failed_order_retry() {
    assert_eq!(check("failed_order_retry")["rejected_at"]["check"], "retry");
    assert_eq!(
        check("failed_retry_capacity")["rejected_at"]["check"],
        "book"
    );
    assert_eq!(
        check("wrong_attempt_usage")["rejected_at"]["check"],
        "attempts"
    );
    assert_eq!(check("spent_on_replay")["rejected_at"]["check"], "book");
}

#[test]
fn changed_inventory_changes_the_search_domain() {
    for (name, reason) in [
        ("repair_car", "mechanical"),
        ("wrong_site", "site_not_permitted"),
        ("wrong_type", "car_type"),
        ("unavailable_feeder", "empty_cutoff"),
    ] {
        assert_eq!(check(name)["rejected_at"]["check"], reason);
    }
    assert_eq!(check("repair")["visited"], 125);
    assert_eq!(check("different_type")["visited"], 729);
}

#[test]
fn feasible_greedy_gap_on_changed_demand_is_not_a_baseline_win() {
    let changed = check("greedy_gap");
    assert_eq!(changed["selection_matches"], true);
    assert_eq!(changed["filled"], 2);
    assert_eq!(changed["best"], 3);
    assert_eq!(changed["baseline"], false);
    assert_eq!(
        check("changed_as_original")["rejected_at"]["check"],
        "source"
    );
}
