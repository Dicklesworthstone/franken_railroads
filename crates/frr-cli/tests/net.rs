//! BD-0036: `frr net coverage --countries …` builds carrier A1 over the
//! committed NARN excerpts (20 arcs: 17 US, 2 CA, 1 MX) and reports the
//! selected arcs' coverage. Expected coverage lengths are an independent sum of each
//! arc's MILES in mm (half up), computed outside this crate.
use serde_json::Value;
use std::process::Command;

fn run(args: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_frr"))
        .args(["--robot", "net", "coverage"])
        .args(args)
        .output()
        .unwrap();
    let line = String::from_utf8(out.stdout).unwrap();
    eprint!("{}", String::from_utf8(out.stderr).unwrap());
    assert_eq!(out.status.code(), Some(0), "{line}");
    assert_eq!(line.lines().count(), 1, "single robot envelope");
    let env: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(env["data_digest"], frr_cli::data_digest(&env["data"]));
    assert_eq!(env["event"], "frr.net.coverage/1");
    env
}

#[test]
fn net_coverage_over_narn_excerpts() {
    let us = run(&["--countries", "US"]);
    let data = &us["data"];
    assert_eq!(data["served"], true, "{data}");
    assert_eq!(data["admitted"], false);
    assert!(data["coherence"].is_null(), "no admitted release set");
    assert_eq!(data["countries"], serde_json::json!(["US"]));
    assert_eq!(data["arcs"], 17);
    assert_eq!(data["links"], 18);
    // The macro carrier keeps the 12 NET M and I arcs; an independent walk
    // over the excerpt features (anchors at degree != 2, BNDRY 2 and parallel
    // ends) counts 5 links, and the same walk gives the 18 above.
    assert_eq!(data["macro_links"], 5);
    let coverage = &data["coverage"];
    assert_eq!(coverage["source_arc_mm"], 24_577_403);
    assert_eq!(coverage["covered_mm"], 24_577_403);
    assert_eq!(coverage["uncovered"], 0);
    assert_eq!(coverage["overlaps"], 0);
    assert_eq!(data["carrier_root"].as_str().map(str::len), Some(64));
    // Step 6: the summed geodesic lengths are a Python run of the integer
    // method; no arc is more than 0.5% off its MILES.
    assert_eq!(
        data["lengths"],
        serde_json::json!({"arcs": 17, "over": 0, "passes": true, "geodesic_mm": 24_577_454})
    );

    let border = run(&["--countries", "CA, MX"]);
    assert_eq!(border["data"]["arcs"], 3);
    assert_eq!(border["data"]["coverage"]["source_arc_mm"], 525_725);
    assert_eq!(border["data"]["lengths"]["geodesic_mm"], 525_726);
    assert_eq!(border["data"]["carrier_root"], data["carrier_root"]);

    // A bare call stays the M0 unserved read.
    let bare = run(&[]);
    assert_eq!(bare["data"]["served"], false);
}
