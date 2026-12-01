use serde_json::Value;
use std::process::Command;

#[test]
fn topology_command_outputs_reproducible_yard_routes_and_rejects_invalid_args() {
    let invoke = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg("gen-topology")
            .args(args)
            .output()
            .unwrap()
    };
    for (card, sites) in [("shortline-mini/v1", 4), ("shortline/v1", 13)] {
        let args = ["--card", card, "--seed", "18446744073709551615"];
        let output = invoke(&args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, invoke(&args).stdout);
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["lineage"]["family"], "Generated");
        assert_eq!(report["seed"], "18446744073709551615");
        assert_eq!(report["graph_digest"].as_str().unwrap().len(), 64);
        assert_eq!(report["sites"].as_array().unwrap().len(), sites);
        for site in report["sites"].as_array().unwrap() {
            assert!(site["distance_mm"].as_u64().unwrap() > 0);
            assert!(!site["links_from_yard"].as_array().unwrap().is_empty());
        }
    }
    for args in [
        vec!["--card", "unknown", "--seed", "2"],
        vec!["--card", "shortline/v1"],
        vec!["--card", "shortline/v1", "--seed", "-1"],
        vec!["--card", "shortline/v1", "--seed", "1", "--seed", "2"],
    ] {
        let output = invoke(&args);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}
