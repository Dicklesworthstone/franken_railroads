use std::collections::BTreeSet;
use std::path::PathBuf;

use frr_harness::criteria::{
    CLAIM_LINT_CRITERION_KEY, CLAIM_LINT_MARKER_ID, CRITERIA_REL_PATH, CRITERIA_TOML, ClaimType,
    CoverageError, CriterionInventory, CriterionKind, ExpectedOutcome,
    GATE_NET_PARTY_CRITERION_KEY, InventoryError, Milestone, REQUIRED_M0_DEMOS,
    REQUIRED_M0_EXIT_GATES, REQUIRED_M1_DEMOS, REQUIRED_M1_EXIT_GATES, Subject, sha256_hex,
};

fn remove_criterion_block(toml_text: &str, criterion_key: &str) -> String {
    let needle = format!("criterion = \"{criterion_key}\"");
    let blocks: Vec<&str> = toml_text.split("\n[[criterion]]\n").collect();
    assert!(
        blocks.len() > 2,
        "expected multiple [[criterion]] blocks in criteria.toml"
    );
    let mut kept = vec![blocks[0]];
    let mut removed = 0usize;
    for block in &blocks[1..] {
        if block.lines().any(|line| line.trim() == needle) {
            removed += 1;
        } else {
            kept.push(block);
        }
    }
    assert_eq!(
        removed, 1,
        "expected to remove exactly one block for `{criterion_key}`, removed {removed}"
    );
    kept.join("\n[[criterion]]\n")
}

#[test]
fn inventory_covers_m0_exit_gates() {
    eprintln!(
        "checking that all 11 §43.5 M0 exit gates (§44.4 rule 26) each appear exactly once in the inventory"
    );
    let inv = CriterionInventory::load_builtin().expect("built-in criteria.toml must load");
    let covered = inv
        .verify_m0_exit_gates()
        .expect("all 11 M0 exit gates must be covered");

    assert_eq!(
        covered.len(),
        11,
        "M0 exit gate count must equal §44.4 rule 26 count (11)"
    );
    let expected: BTreeSet<String> = REQUIRED_M0_EXIT_GATES
        .iter()
        .map(|g| (*g).to_string())
        .collect();
    assert_eq!(covered, expected);

    let m0_rows: Vec<_> = inv.exit_gates(Milestone::M0).collect();
    assert_eq!(
        m0_rows.len(),
        11,
        "each M0 exit gate must appear exactly once"
    );
    for row in m0_rows {
        assert_eq!(row.milestone, Milestone::M0);
        assert_eq!(row.kind, CriterionKind::ExitGate);
        assert!(row.plan_line > 0, "{} missing plan_line", row.criterion);
        assert!(
            !row.source.trim().is_empty(),
            "{} missing source",
            row.criterion
        );
    }
}

#[test]
fn inventory_covers_m1_exit_gates() {
    eprintln!(
        "checking that all 55 §43.6 M1 exit gates (§44.4 rule 20 / BD-0176 closure) each appear exactly once"
    );
    let inv = CriterionInventory::load_builtin().expect("built-in criteria.toml must load");
    let covered = inv
        .verify_m1_exit_gates()
        .expect("all 55 M1 exit gates must be covered");

    assert_eq!(
        covered.len(),
        55,
        "M1 exit gate count must equal §44.4 rule 20 count (55)"
    );
    let expected: BTreeSet<String> = REQUIRED_M1_EXIT_GATES
        .iter()
        .map(|g| (*g).to_string())
        .collect();
    assert_eq!(covered, expected);

    let m1_rows: Vec<_> = inv.exit_gates(Milestone::M1).collect();
    assert_eq!(
        m1_rows.len(),
        55,
        "each M1 exit gate must appear exactly once"
    );
    for row in m1_rows {
        assert_eq!(row.milestone, Milestone::M1);
        assert_eq!(row.kind, CriterionKind::ExitGate);
        assert!(row.plan_line > 0, "{} missing plan_line", row.criterion);
        assert!(
            !row.source.trim().is_empty(),
            "{} missing source",
            row.criterion
        );
    }
}

#[test]
fn inventory_covers_demos() {
    eprintln!(
        "checking that all 3 §43.5 M0 demo bullets and all 3 §43.6 M1 demo bullets each have one case"
    );
    let inv = CriterionInventory::load_builtin().expect("built-in criteria.toml must load");
    let covered = inv
        .verify_demos()
        .expect("all M0 and M1 demo bullets must be covered");

    let expected: BTreeSet<String> = REQUIRED_M0_DEMOS
        .iter()
        .chain(REQUIRED_M1_DEMOS.iter())
        .map(|k| (*k).to_string())
        .collect();
    assert_eq!(covered, expected);
    assert_eq!(inv.demos(Milestone::M0).count(), 3);
    assert_eq!(inv.demos(Milestone::M1).count(), 3);

    // M1.demo.NS-6 mentions RC-402 as text only (BD-0047 C-12); verify source bullet is copied.
    let ns6_m1 = inv
        .get("M1.demo.NS-6")
        .expect("M1.demo.NS-6 must be registered");
    assert!(
        ns6_m1.source.contains("RC-402"),
        "M1.demo.NS-6 source must retain the §43.6 RC-402 bullet text"
    );
}

#[test]
fn inventory_rejects_duplicate_key() {
    eprintln!(
        "checking duplicate criterion key rejection (also kills mut-inv-dedupe-silent: loader must not keep first of two duplicate keys)"
    );
    let duplicated = format!(
        "{CRITERIA_TOML}\n\
[[criterion]]\n\
criterion = \"M0.exit.GATE-HARN-1\"\n\
milestone = \"M0\"\n\
kind = \"exit_gate\"\n\
gate_id = \"GATE-HARN-1\"\n\
plan_line = 21437\n\
source = \"duplicate planted case\"\n\
subject = {{ kind = \"present\", check = \"harness_week1_integrity\" }}\n\
expected = {{ kind = \"pass\" }}\n"
    );
    let err = CriterionInventory::load_from_str(&duplicated)
        .expect_err("duplicate criterion key must fail load");
    assert_eq!(
        err,
        InventoryError::DuplicateCriterionKey {
            key: "M0.exit.GATE-HARN-1".to_string(),
        }
    );

    // Also reject duplicate marker IDs.
    let dup_marker = format!(
        "{CRITERIA_TOML}\n\
[[marker]]\n\
marker = \"{CLAIM_LINT_MARKER_ID}\"\n\
capability = \"duplicate marker\"\n\
retire_with = \"BD-0021\"\n\
plan_line = 20332\n\
expected_failure = {{ code = \"CAP-DUP\", message = \"duplicate\" }}\n"
    );
    let err = CriterionInventory::load_from_str(&dup_marker)
        .expect_err("duplicate marker id must fail load");
    assert_eq!(
        err,
        InventoryError::DuplicateMarkerId {
            marker: CLAIM_LINT_MARKER_ID.to_string(),
        }
    );
}

#[test]
fn inventory_rejects_dangling_marker() {
    eprintln!(
        "checking absent subject marker enforcement: unregistered, omitted, and blank markers all fail load (kills mut-inv-marker-optional)"
    );
    let dangling = r#"
schema_version = 1

[[criterion]]
criterion = "M0.exit.GATE-SRC-FREEZE"
milestone = "M0"
kind = "exit_gate"
gate_id = "GATE-SRC-FREEZE"
plan_line = 21438
source = "GATE-SRC-FREEZE"
subject = { kind = "absent", marker = "MKR-DOES-NOT-EXIST" }
expected = { kind = "missing_capability", code = "CAP-X", message = "missing" }
"#;
    assert_eq!(
        CriterionInventory::load_from_str(dangling).expect_err("dangling marker must fail load"),
        InventoryError::DanglingMarker {
            criterion: "M0.exit.GATE-SRC-FREEZE".to_string(),
            marker: "MKR-DOES-NOT-EXIST".to_string(),
        }
    );

    // Kills mut-inv-marker-optional: an Absent subject with no marker field at all must fail load.
    let missing_marker = r#"
schema_version = 1

[[criterion]]
criterion = "M0.exit.GATE-SRC-FREEZE"
milestone = "M0"
kind = "exit_gate"
gate_id = "GATE-SRC-FREEZE"
plan_line = 21438
source = "GATE-SRC-FREEZE"
subject = { kind = "absent" }
expected = { kind = "missing_capability", code = "CAP-X", message = "missing" }
"#;
    assert_eq!(
        CriterionInventory::load_from_str(missing_marker)
            .expect_err("absent subject without marker must fail load"),
        InventoryError::MissingMarker {
            criterion: "M0.exit.GATE-SRC-FREEZE".to_string(),
        }
    );

    // Blank marker string must also fail load.
    let blank_marker = r#"
schema_version = 1

[[criterion]]
criterion = "M0.exit.GATE-SRC-FREEZE"
milestone = "M0"
kind = "exit_gate"
gate_id = "GATE-SRC-FREEZE"
plan_line = 21438
source = "GATE-SRC-FREEZE"
subject = { kind = "absent", marker = "   " }
expected = { kind = "missing_capability", code = "CAP-X", message = "missing" }
"#;
    assert_eq!(
        CriterionInventory::load_from_str(blank_marker)
            .expect_err("absent subject with blank marker must fail load"),
        InventoryError::MissingMarker {
            criterion: "M0.exit.GATE-SRC-FREEZE".to_string(),
        }
    );
}

#[test]
fn inventory_rejects_marker_without_expected_failure() {
    eprintln!(
        "checking that a marker with an empty expected_failure code or message fails load so no marker can accept arbitrary failures"
    );
    let empty_code = r#"
schema_version = 1

[[marker]]
marker = "MKR-TEST-EMPTY-CODE"
capability = "test capability — BD-0021"
retire_with = "BD-0021"
plan_line = 20332
expected_failure = { code = "", message = "missing capability" }
"#;
    assert_eq!(
        CriterionInventory::load_from_str(empty_code)
            .expect_err("marker with empty expected_failure.code must fail load"),
        InventoryError::EmptyExpectedFailure {
            marker: "MKR-TEST-EMPTY-CODE".to_string(),
            field: "code",
        }
    );

    let empty_message = r#"
schema_version = 1

[[marker]]
marker = "MKR-TEST-EMPTY-MSG"
capability = "test capability — BD-0021"
retire_with = "BD-0021"
plan_line = 20332
expected_failure = { code = "CAP-MISSING-TEST", message = "   " }
"#;
    assert_eq!(
        CriterionInventory::load_from_str(empty_message)
            .expect_err("marker with empty expected_failure.message must fail load"),
        InventoryError::EmptyExpectedFailure {
            marker: "MKR-TEST-EMPTY-MSG".to_string(),
            field: "message",
        }
    );

    let omitted_both = r#"
schema_version = 1

[[marker]]
marker = "MKR-TEST-EMPTY-BOTH"
capability = "test capability — BD-0021"
retire_with = "BD-0021"
plan_line = 20332
expected_failure = {}
"#;
    assert_eq!(
        CriterionInventory::load_from_str(omitted_both)
            .expect_err("marker with omitted expected_failure fields must fail load"),
        InventoryError::EmptyExpectedFailure {
            marker: "MKR-TEST-EMPTY-BOTH".to_string(),
            field: "code",
        }
    );
}

#[test]
fn inventory_rejects_deleted_case() {
    eprintln!(
        "checking that deleting any listed M0 exit gate, M1 exit gate, demo, or standing claim-lint case fails coverage"
    );
    // Delete one M0 exit gate.
    let dropped_m0 = remove_criterion_block(CRITERIA_TOML, "M0.exit.GATE-NET-RIGHTS");
    let inv = CriterionInventory::load_from_str(&dropped_m0)
        .expect("deleting one criterion still loads structurally");
    assert_eq!(
        inv.verify_coverage()
            .expect_err("missing M0 exit gate must fail coverage"),
        CoverageError::MissingCriteria {
            section: "§43.5 M0 exit gates",
            missing: vec!["GATE-NET-RIGHTS".to_string()],
        }
    );

    // Delete one M1 exit gate.
    let dropped_m1 = remove_criterion_block(CRITERIA_TOML, "M1.exit.GATE-KERN-3");
    let inv = CriterionInventory::load_from_str(&dropped_m1)
        .expect("deleting one M1 criterion still loads structurally");
    assert_eq!(
        inv.verify_coverage()
            .expect_err("missing M1 exit gate must fail coverage"),
        CoverageError::MissingCriteria {
            section: "§43.6 M1 exit gates",
            missing: vec!["GATE-KERN-3".to_string()],
        }
    );

    // Delete one demo bullet.
    let dropped_demo = remove_criterion_block(CRITERIA_TOML, "M1.demo.NS-6");
    let inv = CriterionInventory::load_from_str(&dropped_demo)
        .expect("deleting one demo still loads structurally");
    assert_eq!(
        inv.verify_coverage()
            .expect_err("missing demo bullet must fail coverage"),
        CoverageError::MissingCriteria {
            section: "§43.6 M1 demos",
            missing: vec!["M1.demo.NS-6".to_string()],
        }
    );

    // Delete the standing claim-lint case.
    let dropped_lint = remove_criterion_block(CRITERIA_TOML, CLAIM_LINT_CRITERION_KEY);
    let inv = CriterionInventory::load_from_str(&dropped_lint)
        .expect("deleting claim-lint case still loads structurally");
    assert_eq!(
        inv.verify_coverage()
            .expect_err("missing standing claim-lint case must fail coverage"),
        CoverageError::MissingClaimLintCase
    );
}

#[test]
fn inventory_claim_lint_registered_under_bd_0021_marker() {
    eprintln!(
        "checking that GATE-EPI-7 claim-lint case is registered expected-red under its BD-0021 marker (§39.9 line 20332)"
    );
    let inv = CriterionInventory::load_builtin().expect("built-in criteria.toml must load");
    let row = inv
        .verify_claim_lint_registered()
        .expect("claim-lint case must be registered");
    assert_eq!(row.criterion.as_str(), CLAIM_LINT_CRITERION_KEY);
    assert_eq!(row.gate_id.as_deref(), Some("GATE-EPI-7"));
    assert_eq!(row.claim_type, None, "GATE-EPI-7 is an Integrity check");

    let Subject::Absent { marker } = &row.subject else {
        panic!("week-one claim-lint case must be Absent under BD-0021 marker");
    };
    assert_eq!(marker.as_str(), CLAIM_LINT_MARKER_ID);
    let m = inv.marker(marker).expect("claim-lint marker must exist");
    assert_eq!(m.retire_with, "BD-0021");
    assert!(m.capability.contains("BD-0021"));
    assert_eq!(
        row.expected,
        ExpectedOutcome::MissingCapability(m.expected_failure.clone())
    );
}

#[test]
fn inventory_gate_net_party_records_stated_expected_failure_and_conflicted_fallback() {
    eprintln!(
        "checking GATE-NET-PARTY records 95% target vs 89.5% baseline (ID-38) and Conflicted fallback (§43.6 line 21483)"
    );
    let inv = CriterionInventory::load_builtin().expect("built-in criteria.toml must load");
    let row = inv
        .verify_gate_net_party_fallback()
        .expect("GATE-NET-PARTY must carry stated expected failure");
    assert_eq!(row.criterion.as_str(), GATE_NET_PARTY_CRITERION_KEY);
    assert_eq!(row.claim_type, Some(ClaimType::ValidatedScopedHoldout));
    let sef = row
        .stated_expected_failure
        .as_ref()
        .expect("stated_expected_failure must be populated");
    assert!(sef.target.contains("95%"));
    assert!(sef.baseline.contains("89.5%") && sef.baseline.contains("ID-38"));
    assert!(sef.fallback.contains("Conflicted"));
    assert_eq!(sef.plan_line, 21483);
}

#[test]
fn inventory_full_integrity_and_negative_controls() {
    eprintln!(
        "checking on-disk criteria.toml matches embedded digest, full coverage, zero unused markers, zero Reconciliation claims (ID-40), and subject/expected consistency"
    );
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("crates/frr-harness must sit two levels below workspace root")
        .to_path_buf();
    let disk_path = repo_root.join(CRITERIA_REL_PATH);
    let on_disk = CriterionInventory::load_from_path(&disk_path)
        .expect("on-disk criteria.toml must load cleanly");
    let builtin = CriterionInventory::load_builtin().expect("built-in criteria.toml must load");

    assert_eq!(on_disk, builtin);
    assert_eq!(
        on_disk.digest_sha256(),
        sha256_hex(CRITERIA_TOML.as_bytes())
    );
    assert_eq!(on_disk.digest_sha256().len(), 64);

    let report = on_disk
        .verify_coverage()
        .expect("committed criteria.toml must satisfy full M0 + M1 coverage");
    assert_eq!(report.m0_exit_gates, 11);
    assert_eq!(report.m1_exit_gates, 55);
    assert_eq!(report.m0_demos, 3);
    assert_eq!(report.m1_demos, 3);
    assert_eq!(report.standing_checks, 1);
    assert_eq!(report.total_criteria, 73);
    assert_eq!(report.present_count, 1);
    assert_eq!(report.absent_count, 72);
    assert!(
        on_disk.unused_markers().is_empty(),
        "committed criteria.toml must not contain unused markers: {:?}",
        on_disk.unused_markers()
    );
    assert!(
        on_disk
            .criteria()
            .iter()
            .all(|r| r.claim_type != Some(ClaimType::Reconciliation)),
        "ID-40: no M0/M1 public-data criterion may declare ClaimType::Reconciliation"
    );

    // Negative control: Absent subject expecting Pass must fail load.
    let absent_pass = r#"
schema_version = 1

[[marker]]
marker = "MKR-NEG-1"
capability = "test capability — BD-0021"
retire_with = "BD-0021"
plan_line = 20332
expected_failure = { code = "CAP-NEG", message = "not delivered" }

[[criterion]]
criterion = "M0.exit.GATE-SRC-FREEZE"
milestone = "M0"
kind = "exit_gate"
gate_id = "GATE-SRC-FREEZE"
plan_line = 21438
source = "GATE-SRC-FREEZE"
subject = { kind = "absent", marker = "MKR-NEG-1" }
expected = { kind = "pass" }
"#;
    assert_eq!(
        CriterionInventory::load_from_str(absent_pass)
            .expect_err("absent subject expecting Pass must fail load"),
        InventoryError::AbsentSubjectExpectedMismatch {
            criterion: "M0.exit.GATE-SRC-FREEZE".to_string(),
            marker: "MKR-NEG-1".to_string(),
        }
    );

    // Negative control: Present subject expecting MissingCapability must fail load.
    let present_missing = r#"
schema_version = 1

[[criterion]]
criterion = "M0.exit.GATE-HARN-1"
milestone = "M0"
kind = "exit_gate"
gate_id = "GATE-HARN-1"
plan_line = 21437
source = "GATE-HARN-1"
subject = { kind = "present", check = "harness_week1_integrity" }
expected = { kind = "missing_capability", code = "CAP-BAD", message = "wrong" }
"#;
    assert_eq!(
        CriterionInventory::load_from_str(present_missing)
            .expect_err("present subject expecting MissingCapability must fail load"),
        InventoryError::PresentSubjectExpectsMissingCapability {
            criterion: "M0.exit.GATE-HARN-1".to_string(),
        }
    );

    // Negative control: ID-40 prohibits ClaimType::Reconciliation on M0/M1 public-data criteria.
    let public_reconcile = r#"
schema_version = 1

[[criterion]]
criterion = "M0.exit.GATE-NET-RIGHTS"
milestone = "M0"
kind = "exit_gate"
gate_id = "GATE-NET-RIGHTS"
plan_line = 21439
source = "GATE-NET-RIGHTS"
claim_type = "reconciliation"
subject = { kind = "present", check = "rights_parity" }
expected = { kind = "pass" }
"#;
    assert_eq!(
        CriterionInventory::load_from_str(public_reconcile)
            .expect_err("ID-40 must reject Reconciliation on M0/M1 criteria"),
        InventoryError::PublicReconciliationClaim {
            criterion: "M0.exit.GATE-NET-RIGHTS".to_string(),
        }
    );
}
