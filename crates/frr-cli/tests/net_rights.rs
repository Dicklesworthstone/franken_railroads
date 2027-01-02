//! BD-0040. Exercise the checked grammar, binding and envelope at the binary.
use serde_json::{Value, json};
use std::process::Command;

fn read(args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_frr"))
        .args(["--robot", "net", "rights"])
        .args(args)
        .output()
        .unwrap();
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
    let body = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(0), "{body}");
    assert_eq!(body.lines().count(), 1);
    assert!(!body.to_lowercase().contains("reconcil"));
    assert!(!body.contains("SRC-US-094"));
    assert!(!body.contains("quarantine/"));
    let env: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(env["event"], "frr.net.rights/1");
    assert_eq!(env["data"]["op"], args[0]);
    assert_eq!(env["data_digest"], frr_cli::data_digest(&env["data"]));
    assert_eq!(env["warnings"][0]["code"], "degraded.read_only");
    if env["data"]["served"] == true {
        assert_eq!(env["reality"], "no-claim");
        assert_eq!(env["read_scope"], "record");
        assert_eq!(env["data"]["admitted"], false);
        assert_eq!(
            env["artifact_digest"],
            format!("blake3:{}", frr_cli::data_digest(&env["data"]))
        );
    }
    env
}

#[test]
fn parity_selects_only_the_registered_filing() {
    let args = ["parity", "--r1", "fixture:bnsf-2025-v1"];
    let env = read(&args);
    let data = &env["data"];
    assert_eq!(env["claim_type"], "Parity");
    assert_eq!(data["support"], "UnadmittedExcerpt");
    assert_eq!(data["filing"]["respondent"], "BNSF");
    assert_eq!(data["filing"]["fiscal_year_end"], "2025-12-31");
    assert_eq!(
        data["source_table"],
        include_str!("../../../fixtures/ingest/SRC-US-032/1.0/expected.digest").trim()
    );
    assert_eq!(data["source_table"], data["compared_table"]);
    assert_eq!(
        data["roster_digest"],
        frr_core::ContentHash::hash(include_bytes!(
            "../../../fixtures/net/rights/bnsf-2025.json"
        ))
        .to_string()
    );
    let again = read(&["parity", "--r1", data["filing_snapshot"].as_str().unwrap()]);
    assert_eq!(again["artifact_digest"], env["artifact_digest"]);
    let r = &data["report"];
    assert_eq!(r["admitted_narn"], false);
    assert_eq!(r["arithmetic"]["differences"], json!([]));
    assert_eq!(r["verdict"], "Fail");
    let cells = r["cells"].as_array().unwrap();
    assert_eq!(cells.len(), 403);
    let get = |area: &str, line, col: &str| {
        cells
            .iter()
            .find(|c| c["area"] == area && c["line"] == line && c["column"] == col)
            .unwrap()
    };
    assert_eq!(get("System", 11u64, "c")["filed"], 22925);
    assert_eq!(get("System", 57, "c")["filed"], 32858);
    assert_eq!(get("IncludedCanada", 57, "c")["filed"], 116);
    for c in cells {
        let code = c["area"].as_str().unwrap();
        let threshold = if c["schedule"] == 700 {
            code == "System" && c["line"] == 11 && c["column"] == "c"
        } else {
            code != "AllStates" && c["column"] == "b"
        };
        assert_eq!(threshold, !c["threshold"].is_null(), "{c}");
        if c["difference"] != "0" {
            assert!(
                !c["unsupported"].is_null() || !c["classes"].as_array().unwrap().is_empty(),
                "{c}"
            );
        }
    }
    for args in [
        &["parity"][..],
        &["parity", "--r1", "unregistered"],
        &["query", "--r1", "parity"],
    ] {
        let pending = read(args);
        assert_eq!(pending["data"]["served"], false);
        assert!(pending["artifact_digest"].is_null());
        assert!(pending["claim_type"].is_null());
    }
    eprintln!(
        "{} Open cells, threshold addresses checked, unbound selections remain unserved",
        cells.len()
    );
}

#[test]
fn canada_is_included_once_before_comparison() {
    let env = read(&["parity", "--r1", "fixture:bnsf-2025-double-canada"]);
    let d = &env["data"];
    assert_eq!(env["claim_type"], "Parity");
    assert_eq!(d["support"], "PlantedArithmeticControl");
    assert_ne!(d["source_table"], d["compared_table"]);
    let r = &d["report"];
    assert_eq!(r["verdict"], "Fail");
    assert_eq!(r["failure"], "FiledArithmetic");
    assert!(r["cells"].is_null());
    let failures = r["arithmetic"]["differences"].as_array().unwrap();
    assert!(
        failures.iter().any(|f| f["schedule"] == 700
            && f["area"] == "System"
            && f["line"] == 57
            && f["column"] == "c"
            && f["filed"] == 32974
            && f["calculated"] == 32858),
        "{r}"
    );
    eprintln!("planted arithmetic differences {failures:?}");
}

#[test]
fn operating_rights_query_reports_the_exact_transfer() {
    let env = read(&["query"]);
    assert!(env["claim_type"].is_null());
    let d = &env["data"];
    assert_eq!(d["support"], "SyntheticControl");
    assert_eq!(d["transit"]["permission"], "Supported");
    assert_eq!(d["local"]["permission"], "OutsideScope");
    assert_eq!(d["local"]["findings"][0]["predicate"], "Local");
    assert_eq!(d["transit"]["physical"], d["local"]["physical"]);
    assert_eq!(d["adjacent"]["permission"], "Unresolved");
    assert_eq!(d["adjacent"]["accepted_handoffs"], json!([]));
    assert_eq!(d["confirmed"]["permission"], "Supported");
    assert_eq!(d["confirmed"]["accepted_handoffs"], json!([2]));
    assert_eq!(d["confirmed"]["considered_handoffs"], json!([1, 2]));
    let legs = &d["confirmed"]["legs"];
    assert_eq!(legs[0]["operator"], 1);
    assert_eq!(legs[1]["operator"], 2);
    assert_eq!(legs[1]["handoff_evidence"].as_array().unwrap().len(), 3);
    eprintln!(
        "same physical access, separate local and transit results, confirmed custody evidence only"
    );
}
