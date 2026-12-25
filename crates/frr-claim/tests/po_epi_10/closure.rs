//! Case 15. Query Cargo in the test worker without resolving over the
//! network. Geometry Car checks all eight CheckKinds against the same
//! embedded table in frr-harness/tests/exit.rs::check_kind_claim_type_table.
use frr_claim::{ResolvedCheck, lint};
use frr_core::gauge_wire::{ClaimType, ClaimTypeMappingTable};
use std::{collections::BTreeSet, process::Command};

fn cargo_output(args: &[&str]) -> String {
    let run = Command::new("cargo")
        .args(args)
        .args(["--offline", "--locked"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let diagnostics = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "cargo {args:?} failed: {diagnostics}");
    if !diagnostics.is_empty() {
        eprint!("{diagnostics}");
    }
    String::from_utf8(run.stdout).unwrap()
}

pub fn check() {
    // Every declared path, including inactive optional and dev edges.
    let metadata = cargo_output(&[
        "metadata",
        "--format-version",
        "1",
        "--no-deps",
        "--all-features",
    ]);
    let graph: serde_json::Value = serde_json::from_str(&metadata).unwrap();
    let packages = graph["packages"].as_array().unwrap();
    let names: BTreeSet<_> = packages
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    let gauge = packages.iter().find(|p| p["name"] == "frr-claim").unwrap();
    assert!(names.contains("frr-harness"));
    let edges: BTreeSet<_> = gauge["dependencies"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["name"].as_str().unwrap())
        .filter(|s| names.contains(s))
        .collect();
    assert_eq!(edges, BTreeSet::from(["frr-core"]));

    // Include transitive normal, build and test dependencies with the
    // package's entire feature set selected, even in an unmutated run.
    let tree = cargo_output(&[
        "tree",
        "-p",
        "frr-claim",
        "--all-features",
        "-e",
        "normal,build,dev",
        "--prefix",
        "none",
    ]);
    let resolved: BTreeSet<_> = tree
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .filter(|s| names.contains(s))
        .collect();
    assert_eq!(resolved, BTreeSet::from(["frr-claim", "frr-core"]));

    let table = ClaimTypeMappingTable::load_embedded().unwrap();
    let _: fn(&ResolvedCheck) -> Option<ClaimType> = ResolvedCheck::kind;
    let render: fn(Option<ClaimType>) -> &'static str = lint::relabel_for;
    for (kind, label) in [
        ("KnownAnswer", "known-answer"),
        ("Parity", "parity"),
        ("Holdout", "validated (scoped)"),
        ("Prospective", "scored"),
        ("Performance", "performance"),
    ] {
        let wire = table.resolve_claim_type(kind, None).unwrap().unwrap();
        let decoded = ClaimType::from_canonical_bytes(&wire.to_canonical_bytes()).unwrap();
        assert_eq!(decoded, wire);
        assert_eq!(render(Some(decoded)), label);
    }
    assert!(table.resolve_claim_type("Reconciliation", None).is_err());
    eprintln!(
        "case 15 workspace edges {edges:?}, feature closure {resolved:?}, receipt labels from frr-core ClaimType"
    );
}
