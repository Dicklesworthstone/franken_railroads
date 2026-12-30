//! BD-0036: `frr net coverage --countries …` builds carrier A1 over the
//! committed NARN excerpts (20 arcs: 17 US, 2 CA, 1 MX) and reports the
//! selected arcs' coverage. Expected coverage lengths are an independent sum of each
//! arc's MILES in mm (half up), computed outside this crate.
use serde_json::Value;
use std::process::Command;

fn run(args: &[&str]) -> Value {
    network("coverage", args)
}

fn network(verb: &str, args: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_frr"))
        .args(["--robot", "net", verb])
        .args(args)
        .output()
        .unwrap();
    let line = String::from_utf8(out.stdout).unwrap();
    eprint!("{}", String::from_utf8(out.stderr).unwrap());
    assert_eq!(out.status.code(), Some(0), "{line}");
    assert_eq!(line.lines().count(), 1, "single robot envelope");
    let env: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(env["data_digest"], frr_cli::data_digest(&env["data"]));
    assert_eq!(env["event"], format!("frr.net.{verb}/1"));
    env
}

const LINES: &str = "329b910f81bffc0f917abf0d3e98534af7a340c4de6a91440b2dca929b2ec3f7";

#[test]
fn exact_narn_excerpt_preview_is_reproducible_and_unadmitted() {
    let compact = network("project", &["--mode", "narn-parity", "--release", LINES]);
    let explicit = network(
        "project",
        &[
            "--release",
            LINES,
            "--level",
            "meso",
            "--mode",
            "narn-parity",
            "--lane-ceiling",
            "open",
        ],
    );
    assert_eq!(compact["data"], explicit["data"]);
    let data = &compact["data"];
    assert_eq!(compact["reality"], "no-claim");
    assert_eq!(data["served"], true, "{compact}");
    assert_eq!(data["admitted"], false);
    assert_eq!(data["support"], "UnadmittedExcerpt");
    assert_eq!(data["narn_parity"], "Unavailable");
    for key in ["projection_receipt", "coherence", "claim_type"] {
        assert_eq!(data.get(key), Some(&Value::Null));
    }
    assert_eq!(data["lines"], LINES);
    assert_eq!(
        data["nodes"],
        "aedebbf10ade4cc875318a2f74d11a5ded2bd435cae49433f552b30665d25bab"
    );
    assert_eq!(data["arcs"], 20);
    assert_eq!(data["endpoints"], 28);
    assert_eq!(data["dangling_arcs"], 2);
    // Independent byte split of the committed page and b3sum on each
    // object. Include every blank, null slot and original decimal token.
    assert_eq!(data["feature_bytes"], 16663);
    assert_eq!(
        data["feature_root"],
        "3206651970b791de4c49d3abc542d1a7bbd9b523e24fb11bb82ceb2eed0280ed"
    );
    assert_eq!(
        data["canonical_table"],
        include_str!("../../../fixtures/ingest/SRC-NA-001/1.0/expected.digest").trim_end()
    );
    assert_eq!(data["graph_digest"].as_str().map(str::len), Some(64));
    assert_eq!(
        compact["artifact_digest"],
        format!("blake3:{}", frr_cli::data_digest(data))
    );
    eprintln!(
        "unadmitted NARN source graph {} and 20-feature replay {}",
        data["graph_digest"], data["feature_root"]
    );
}

#[test]
fn projection_never_substitutes_the_excerpt_for_another_request() {
    for args in [
        &[][..],
        &["--mode", "narn-parity"],
        &["--release", LINES],
        &["--mode", "record", "--release", LINES],
        &["--mode", "narn-parity", "--release", "latest"],
        &[
            "--mode",
            "narn-parity",
            "--release",
            LINES,
            "--level",
            "macro",
        ],
        &[
            "--mode",
            "narn-parity",
            "--release",
            LINES,
            "--lane-ceiling",
            "private",
        ],
    ] {
        let env = network("project", args);
        assert_eq!(env["data"]["served"], false, "{args:?} {env}");
        assert!(env["data"]["feature_root"].is_null() && env["artifact_digest"].is_null());
    }
    eprintln!("unserved: missing pins, another release, mode, level or lane");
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

fn receipt(args: &[&str]) -> Value {
    let env = run(args);
    assert_eq!(
        env["artifact_digest"],
        format!("blake3:{}", frr_cli::data_digest(&env["data"]))
    );
    assert_eq!(env["reality"], "no-claim");
    assert_eq!(env["data"]["admitted"], false);
    env["data"].clone()
}

#[test]
fn countries_partition_pinned_coverage_without_promoting_excerpts() {
    let all = receipt(&["--countries", "US,CA,MX"]);
    let rows = &all["rows"];
    eprintln!(
        "BD-0039 three-country excerpt root={} scope={}",
        all["carrier_root"], all["coverage_scope"]
    );
    assert_eq!(all["coverage_scope"], "All");
    assert_eq!(all["synthetic"], false);
    assert_eq!(all["respondent_assignments"], "Unavailable");
    assert_eq!(all["residuals"], serde_json::json!([]));
    assert_eq!(rows.as_object().unwrap().len(), 3);
    for (code, count, mm) in [
        ("US", 17, 24_577_403),
        ("CA", 2, 86_429),
        ("MX", 1, 439_296),
    ] {
        let row = &rows[code];
        assert_eq!(row["country"], code);
        assert_eq!(row["support"], "UnadmittedExcerpt");
        assert!(row["manifest"].is_null() && row["coherence"].is_null());
        assert_eq!(row["narn_parity"], "Unavailable");
        assert_eq!(row["lines"]["revision"], all["lines"]);
        assert_eq!(row["nodes"]["revision"], all["nodes"]);
        assert_eq!(row["provisional_identity"], code == "MX");
        assert_eq!(row["lengths"]["arcs"], count);
        assert_eq!(row["verdict"], "Pass");
        assert_eq!(row["coverage"]["source_arc_mm"], mm);
        assert_eq!(row["coverage"]["covered_mm"], mm);
        assert_eq!(row["coverage"]["by_parent"]["SRC-NA-001"]["covered_mm"], mm);
        assert_eq!(row["coverage"]["routed_mm"], 0);
        let net = row["by_net"].as_object().unwrap();
        assert_eq!(net.len(), 10);
        assert_eq!(
            net.values()
                .map(|v| v["covered_mm"].as_u64().unwrap())
                .sum::<u64>(),
            mm
        );
    }
    assert_eq!(all, receipt(&["--countries", "MX,US,CA"]));
    let partial = receipt(&["--countries", "CA"]);
    assert_eq!(partial["rows"], serde_json::json!({"CA":rows["CA"]}));
    assert!(partial["coverage_scope"].is_null());
    for invalid in ["ZZ", "US,NO", "fixture:unknown", "US,,CA"] {
        let env = run(&["--countries", invalid]);
        assert_eq!(env["data"]["served"], false, "{invalid}: {env}");
        assert!(
            env.get("artifact_digest").is_none(),
            "unserved invocation must not issue a receipt"
        );
    }
}

#[test]
fn planted_mexico_omission_keeps_source_and_qualifies_no_claim() {
    let good = receipt(&["--countries", "US,CA,MX"]);
    let d = receipt(&["--countries", "fixture:mx-omission"]);
    eprintln!(
        "planted MX footprint: scope={}, residuals={}",
        d["coverage_scope"], d["residuals"]
    );
    assert_eq!(d["fixture"], "fixture:mx-omission");
    assert_eq!(d["synthetic"], true);
    assert_eq!(d["lines"], good["lines"]);
    assert_eq!(d["nodes"], good["nodes"]);
    assert_ne!(d["carrier_root"], good["carrier_root"]);
    assert_eq!(d["arcs"], 20);
    assert_eq!(d["links"], 17);
    assert_eq!(
        d["coverage"]["source_arc_mm"],
        good["coverage"]["source_arc_mm"]
    );
    assert_eq!(d["coverage"]["covered_mm"], 24_663_832);
    assert_eq!(d["coverage_scope"], "UsOnly");
    assert_eq!(d["rows"]["US"], good["rows"]["US"]);
    assert_eq!(d["rows"]["CA"]["verdict"], "Pass");
    assert_eq!(d["rows"]["CA"]["disposition"]["kind"], "Omitted");
    let mx = &d["rows"]["MX"];
    assert_eq!(mx["verdict"], "Fail");
    assert_eq!(mx["coverage"]["covered_mm"], 0);
    assert_eq!(
        mx["disposition"],
        serde_json::json!({
            "kind":"Omitted","country":"MX","reasons":["Uncovered"],"fallback":"UsOnly"
        })
    );
    let gaps = &mx["coverage"]["uncovered"];
    assert_eq!(
        gaps,
        &serde_json::json!([{
            "source":"SRC-NA-001","revision":d["lines"],"fra_arc_id":900034,"from_mm":0,"to_mm":439_296
        }])
    );
    assert_eq!(d["respondent_assignments"], "Fixture");
    assert_eq!(
        d["residuals"],
        serde_json::json!([
            {"respondent":"fixture-a","state":"OR","unavailable_mm":0,"intervals":[]},
            {"respondent":"fixture-b","state":"BJ","unavailable_mm":439_296,"intervals":gaps},
            {"respondent":"fixture-b","state":"NT","unavailable_mm":0,"intervals":[]}
        ])
    );
    assert_eq!(receipt(&["--countries", "US,CA,MX"]), good);
}
