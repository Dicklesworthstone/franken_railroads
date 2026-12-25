//! BD-0047.2 unit tests for `registries/obligations.toml` and `frr_harness::obligations`.
//!
//! Covers all eight required tests plus the §39.6 `mut-obl-status-any` potency mutant:
//! - `obligations_load_all`
//! - `obligations_all_pending`
//! - `obligations_reject_duplicate`
//! - `obligations_reject_missing`
//! - `obligations_reject_internal_without_reason`
//! - `obligations_reject_tombstoned_id`
//! - `obligations_reject_empty_mutations`
//! - `obligations_reject_unevidenced_status` (kills `--features mut-obl-status-any`)

use frr_harness::obligations::{
    OBLIGATIONS_TOML, ObligationError, ObligationRegistry, ObligationStatus, PlanObligationIndex,
    extract_plan_obligations,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("crates/frr-harness sits two directories below repo root")
        .to_path_buf()
}

fn read_plan() -> String {
    let path = repo_root().join("COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md");
    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()))
}

fn read_registry_text() -> String {
    let path = repo_root().join("registries/obligations.toml");
    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()))
}

/// Invoke `tools/plan-check/plan_check.py`'s exact extractor (`parse`, `ev["po_def"]`,
/// `denylist`) under `python3 -I` so `obligations_load_all` and `obligations_reject_tombstoned_id`
/// cannot disagree with `tools/plan-check`.
fn extract_via_plan_check_py() -> PlanObligationIndex {
    let root = repo_root();
    let python = std::env::var_os("PYTHON").unwrap_or_else(|| "python3".into());
    let script = r#"
import sys
root = sys.argv[1]
sys.path.insert(0, root + "/tools/plan-check")
import plan_check as pc
text = open(root + "/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md", encoding="utf-8").read()
m = pc.parse(text)
e = pc.ev(m, {})
deny, old, tomb = pc.denylist(m)
for po, ln in sorted(e["po_def"].items()):
    print(f"DEF\t{po}\t{ln}")
for po in sorted(x for x in old if x.startswith("PO-")):
    print(f"OLD\t{po}")
for po in sorted(x for x in tomb if x.startswith("PO-")):
    print(f"TOMB\t{po}")
"#;
    let output = Command::new(python)
        .arg("-I")
        .arg("-c")
        .arg(script)
        .arg(&root)
        .output()
        .expect("failed to invoke python3 -I for tools/plan-check extractor");
    assert!(
        output.status.success(),
        "tools/plan-check extractor failed (status {:?}): {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("plan-check stdout must be UTF-8");
    let mut po_def = BTreeMap::new();
    let mut old_po_ids = BTreeSet::new();
    let mut tombstoned_po_ids = BTreeSet::new();
    for line in stdout.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        match parts.as_slice() {
            ["DEF", po, ln] => {
                let line_no: usize = ln.parse().expect("line number must parse");
                po_def.insert((*po).to_string(), line_no);
            }
            ["OLD", po] => {
                old_po_ids.insert((*po).to_string());
            }
            ["TOMB", po] => {
                tombstoned_po_ids.insert((*po).to_string());
            }
            _ => panic!("unexpected extractor line: {line:?}"),
        }
    }
    let denied_po_ids: BTreeSet<String> = old_po_ids.union(&tombstoned_po_ids).cloned().collect();
    let live_po_ids: BTreeSet<String> = po_def
        .keys()
        .filter(|id| !tombstoned_po_ids.contains(*id))
        .cloned()
        .collect();
    let tombstoned_plan_pos: BTreeSet<String> = po_def
        .keys()
        .filter(|id| tombstoned_po_ids.contains(*id))
        .cloned()
        .collect();
    PlanObligationIndex {
        po_def,
        live_po_ids,
        tombstoned_plan_pos,
        old_po_ids,
        tombstoned_po_ids,
        denied_po_ids,
    }
}

/// Remove a single `[[obligation]]` block identified by `id = "<target>"`.
fn remove_obligation_block(toml_text: &str, target_id: &str) -> String {
    let needle = format!("id = \"{target_id}\"");
    let mut kept = Vec::new();
    let mut blocks = toml_text.split("\n[[obligation]]\n");
    let header = blocks.next().expect("registry header");
    kept.push(header.to_string());
    let mut removed = 0usize;
    for block in blocks {
        if block.lines().next() == Some(needle.as_str()) {
            removed += 1;
        } else {
            kept.push(format!("\n[[obligation]]\n{block}"));
        }
    }
    assert_eq!(
        removed, 1,
        "expected to remove exactly one block for {target_id}"
    );
    kept.concat()
}

/// Replace a single line inside the `[[obligation]]` block for `target_id`.
fn patch_obligation_line(
    toml_text: &str,
    target_id: &str,
    prefix: &str,
    replacement: &str,
) -> String {
    let needle = format!("id = \"{target_id}\"");
    let mut in_target = false;
    let mut replaced = 0usize;
    let mut out = String::with_capacity(toml_text.len() + 64);
    for line in toml_text.lines() {
        if line == "[[obligation]]" {
            in_target = false;
        } else if line == needle {
            in_target = true;
        }
        if in_target && line.starts_with(prefix) {
            out.push_str(replacement);
            replaced += 1;
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    assert_eq!(
        replaced, 1,
        "expected to patch exactly one line starting with `{prefix}` in `{target_id}`"
    );
    out
}

#[test]
fn obligations_load_all() {
    let plan_text = read_plan();
    let rust_index = extract_plan_obligations(&plan_text);
    let py_index = extract_via_plan_check_py();

    assert_eq!(
        rust_index, py_index,
        "Rust plan extractor must agree identically with tools/plan-check/plan_check.py"
    );
    assert!(
        !py_index.live_po_ids.is_empty(),
        "plan must define live §6–§38 POs"
    );

    let disk_text = read_registry_text();
    assert_eq!(
        disk_text, OBLIGATIONS_TOML,
        "embedded OBLIGATIONS_TOML must match registries/obligations.toml on disk"
    );
    let registry =
        ObligationRegistry::load_from_str_with_denied(&disk_text, &py_index.denied_po_ids)
            .expect("registries/obligations.toml must load cleanly");
    registry
        .validate_against_plan(&py_index)
        .expect("registries/obligations.toml must match every §6–§38 PO extracted by plan-check");

    assert_eq!(
        registry.entries().len(),
        py_index.live_po_ids.len(),
        "every live §6–§38 PO must appear exactly once"
    );
    assert!(
        registry.tombstone_ids().contains("PO-ECON-10"),
        "tombstoned PO-ECON-10 (§22.15, ID-25) must appear in [[tombstone]]"
    );
    // Verify DR suite counterexamples are wired onto PO-DET-7/8/9 and the rest of §39.5 DR table.
    let dr_cases_wired: BTreeSet<&str> = registry
        .rows()
        .flat_map(|row| row.counterexamples.iter().map(|ce| ce.case.as_str()))
        .collect();
    assert_eq!(
        dr_cases_wired.len(),
        18,
        "all 18 §39.5 DR suite counterexample cases must be attached to their owning POs"
    );
    for po in ["PO-DET-7", "PO-DET-8", "PO-DET-9"] {
        let entry = registry.get(po).unwrap_or_else(|| panic!("missing {po}"));
        assert!(
            !entry.row.counterexamples.is_empty(),
            "{po} must carry its §39.5 DR CounterexampleRef triples"
        );
    }

    eprintln!(
        "obligations_load_all: verified {} live §6–§38 POs + {} tombstones against tools/plan-check (310 plan PO rows = {} live + {} tombstoned; 18 DR suite cases wired)",
        registry.entries().len(),
        registry.tombstones().len(),
        py_index.live_po_ids.len(),
        py_index.tombstoned_plan_pos.len(),
    );
}

#[test]
fn obligations_all_pending() {
    let historical = frr_harness::obligations::evidence::WEEK_ONE;
    let registry = frr_harness::obligations::evidence::historical(historical)
        .expect("the pinned week-one registry must load cleanly");
    assert!(
        registry.all_pending(),
        "every PO in week one must have status = pending"
    );
    for entry in registry.entries() {
        assert_eq!(
            entry.status,
            ObligationStatus::Pending,
            "PO {} must start at Pending in week one",
            entry.row.id
        );
    }

    // Negative control: advancing one row with an evidence receipt makes all_pending() false.
    let advanced = patch_obligation_line(
        historical,
        "PO-DET-1",
        "status = \"pending\"",
        "status = \"evidenced\"\nreceipts = [\"docs/delivery/receipts/BD-0016/2026-12-01-core.json\"]",
    );
    let advanced_reg = ObligationRegistry::load_from_str(&advanced)
        .expect("evidenced row with a receipt must load");
    assert!(
        !advanced_reg.all_pending(),
        "registry with an evidenced row must not report all_pending()"
    );
    eprintln!(
        "obligations_all_pending: confirmed all {} week-one POs are Pending and evidenced control returns false",
        registry.entries().len()
    );
}

#[test]
fn obligations_reject_duplicate() {
    let dup = format!(
        "{OBLIGATIONS_TOML}\n[[obligation]]\nid = \"PO-KERN-4\"\nplan_line = 7352\nowner = \"§15\"\ncrate_path = \"crates/frr-kernel\"\ntests = [\"PO-KERN-4\"]\nmutations = [\"mut-po-kern-4\"]\nfixtures = []\nreach = {{ kind = \"internal\", reason = \"duplicate test row\" }}\ndet_class = \"D0\"\ncounterexamples = []\nstatus = \"pending\"\n"
    );
    let err = ObligationRegistry::load_from_str(&dup)
        .expect_err("duplicate PO-KERN-4 row must fail load");
    assert!(
        matches!(err, ObligationError::DuplicatePo { ref id } if id == "PO-KERN-4"),
        "expected DuplicatePo for PO-KERN-4, got {err:?}"
    );
    eprintln!("obligations_reject_duplicate: rejected duplicate PO-KERN-4 with {err}");
}

#[test]
fn obligations_reject_missing() {
    let plan = extract_plan_obligations(&read_plan());
    let missing_one = remove_obligation_block(OBLIGATIONS_TOML, "PO-KERN-4");
    let registry = ObligationRegistry::load_from_str(&missing_one)
        .expect("syntactically valid registry with one row removed still parses");
    let err = registry
        .validate_against_plan(&plan)
        .expect_err("removing PO-KERN-4 must fail plan coverage");
    assert!(
        matches!(err, ObligationError::MissingPo { ref missing } if missing.as_slice() == ["PO-KERN-4"]),
        "expected MissingPo([PO-KERN-4]), got {err:?}"
    );
    eprintln!("obligations_reject_missing: removing PO-KERN-4 rejected with {err}");
}

#[test]
fn obligations_reject_internal_without_reason() {
    for bad_reach in [
        "reach = { kind = \"internal\", reason = \"\" }",
        "reach = { kind = \"internal\", reason = \"   \" }",
    ] {
        let mutated = patch_obligation_line(OBLIGATIONS_TOML, "PO-KERN-4", "reach = ", bad_reach);
        let err = ObligationRegistry::load_from_str(&mutated)
            .expect_err("Reach::Internal with empty or whitespace reason must fail");
        assert!(
            matches!(err, ObligationError::EmptyInternalReason { ref id } if id == "PO-KERN-4"),
            "expected EmptyInternalReason for PO-KERN-4 ({bad_reach}), got {err:?}"
        );
    }
    eprintln!("obligations_reject_internal_without_reason: empty and whitespace reasons refused");
}

#[test]
fn obligations_reject_tombstoned_id() {
    let plan = extract_via_plan_check_py();
    // Test App. B.5 old IDs (both non-leading-zero like PO-MONEY-1 / PO-DEG-1 and leading-zero PO-KERN-01)
    // plus the tombstoned §22.15 PO-ECON-10.
    for retired in ["PO-MONEY-1", "PO-DEG-1", "PO-KERN-01", "PO-ECON-10"] {
        assert!(
            plan.denied_po_ids.contains(retired),
            "{retired} must be in plan-check's App. B.5/B.6 deny-list"
        );
        let planted = format!(
            "{OBLIGATIONS_TOML}\n[[obligation]]\nid = \"{retired}\"\nplan_line = 22984\nowner = \"§15\"\ncrate_path = \"crates/frr-kernel\"\ntests = [\"PO-KERN-1\"]\nmutations = [\"mut-retired\"]\nfixtures = []\nreach = {{ kind = \"internal\", reason = \"planted retired id\" }}\ndet_class = \"D0\"\ncounterexamples = []\nstatus = \"pending\"\n"
        );
        let err = ObligationRegistry::load_from_str_with_denied(&planted, &plan.denied_po_ids)
            .expect_err("retired/tombstoned PO id must fail load");
        assert!(
            matches!(err, ObligationError::TombstonedOrDeniedId { ref id, .. } if id == retired),
            "expected TombstonedOrDeniedId for {retired}, got {err:?}"
        );
    }
    eprintln!(
        "obligations_reject_tombstoned_id: App. B.5 old IDs (PO-MONEY-1, PO-DEG-1, PO-KERN-01) and tombstoned PO-ECON-10 refused"
    );
}

#[test]
fn obligations_reject_empty_mutations() {
    let mutated = patch_obligation_line(
        OBLIGATIONS_TOML,
        "PO-KERN-4",
        "mutations = ",
        "mutations = []",
    );
    let err = ObligationRegistry::load_from_str(&mutated)
        .expect_err("row with empty mutations must fail load");
    assert!(
        matches!(err, ObligationError::EmptyMutations { ref id } if id == "PO-KERN-4"),
        "expected EmptyMutations for PO-KERN-4, got {err:?}"
    );
    eprintln!("obligations_reject_empty_mutations: zero mutations refused with {err}");
}

#[test]
fn obligations_reject_unevidenced_status() {
    // Case 1: non-pending known status (`evidenced`) with empty receipt list.
    let evidenced_empty = patch_obligation_line(
        OBLIGATIONS_TOML,
        "PO-KERN-4",
        "status = \"pending\"",
        "status = \"evidenced\"\nreceipts = []",
    );
    let err_empty = ObligationRegistry::load_from_str(&evidenced_empty)
        .expect_err("evidenced status with empty receipts must fail load");
    assert!(
        matches!(
            err_empty,
            ObligationError::UnevidencedStatus { ref id, ref status }
                if id == "PO-KERN-4" && status == "evidenced"
        ),
        "expected UnevidencedStatus for PO-KERN-4 evidenced with empty receipts, got {err_empty:?}"
    );

    // Case 2: non-pending known status (`evidenced`) with omitted receipts field.
    let evidenced_omitted = patch_obligation_line(
        OBLIGATIONS_TOML,
        "PO-KERN-4",
        "status = \"pending\"",
        "status = \"evidenced\"",
    );
    let err_omitted = ObligationRegistry::load_from_str(&evidenced_omitted)
        .expect_err("evidenced status with omitted receipts must fail load");
    assert!(
        matches!(
            err_omitted,
            ObligationError::UnevidencedStatus { ref id, ref status }
                if id == "PO-KERN-4" && status == "evidenced"
        ),
        "expected UnevidencedStatus for PO-KERN-4 evidenced with omitted receipts, got {err_omitted:?}"
    );

    // Case 3: arbitrary non-pending status (`implemented`) with empty receipts.
    let implemented_empty = patch_obligation_line(
        OBLIGATIONS_TOML,
        "PO-KERN-4",
        "status = \"pending\"",
        "status = \"implemented\"\nreceipts = []",
    );
    let err_arbitrary = ObligationRegistry::load_from_str(&implemented_empty)
        .expect_err("arbitrary non-pending status without evidence must fail load");
    assert!(
        matches!(
            err_arbitrary,
            ObligationError::UnevidencedStatus { ref id, ref status }
                if id == "PO-KERN-4" && status == "implemented"
        ),
        "expected UnevidencedStatus for PO-KERN-4 implemented with empty receipts, got {err_arbitrary:?}"
    );

    // Case 4: malformed row checks (unknown status even with receipts, pending with receipts,
    // unknown TOML field, invalid claim_type, invalid guarantee).
    let unknown_with_receipt = patch_obligation_line(
        OBLIGATIONS_TOML,
        "PO-KERN-4",
        "status = \"pending\"",
        "status = \"implemented\"\nreceipts = [\"docs/delivery/receipts/BD-0113/2026-12-01.json\"]",
    );
    assert!(
        matches!(
            ObligationRegistry::load_from_str(&unknown_with_receipt),
            Err(ObligationError::InvalidStatus { ref id, .. }) if id == "PO-KERN-4"
        ),
        "unknown status must fail even with receipts"
    );

    let pending_with_receipt = patch_obligation_line(
        OBLIGATIONS_TOML,
        "PO-KERN-4",
        "status = \"pending\"",
        "status = \"pending\"\nreceipts = [\"docs/delivery/receipts/BD-0113/2026-12-01.json\"]",
    );
    assert!(
        matches!(
            ObligationRegistry::load_from_str(&pending_with_receipt),
            Err(ObligationError::PendingWithReceipts { ref id }) if id == "PO-KERN-4"
        ),
        "pending row must not carry receipts"
    );

    let bad_claim = patch_obligation_line(
        OBLIGATIONS_TOML,
        "PO-KERN-4",
        "status = \"pending\"",
        "claim_type = \"PublicReconciliation\"\nstatus = \"pending\"",
    );
    assert!(
        matches!(
            ObligationRegistry::load_from_str(&bad_claim),
            Err(ObligationError::InvalidClaimType { ref id, .. }) if id == "PO-KERN-4"
        ),
        "invalid §39.2 claim_type must fail load"
    );

    let bad_guarantee = patch_obligation_line(
        OBLIGATIONS_TOML,
        "PO-KERN-4",
        "status = \"pending\"",
        "guarantee = \"ConfidenceInterval\"\nstatus = \"pending\"",
    );
    assert!(
        matches!(
            ObligationRegistry::load_from_str(&bad_guarantee),
            Err(ObligationError::InvalidGuaranteeKind { ref id, .. }) if id == "PO-KERN-4"
        ),
        "invalid §8.3 guarantee must fail load"
    );

    eprintln!(
        "obligations_reject_unevidenced_status: unevidenced/unknown/malformed statuses, claim_type and guarantee rejected"
    );
}

#[test]
fn registry_claim_labels_are_unresolved_wire_targets() {
    use frr_core::gauge_wire::ClaimTypeTarget;
    use frr_harness::obligations::{RegistryClaimType, VALID_CLAIM_TYPES};
    let labels = [
        "KnownAnswer",
        "Parity",
        "ValidatedScoped(Holdout)",
        "ValidatedScoped(Prospective)",
        "Reconciliation",
        "Performance",
    ];
    assert_eq!(VALID_CLAIM_TYPES, labels);
    for label in labels {
        let toml = patch_obligation_line(
            OBLIGATIONS_TOML,
            "PO-KERN-4",
            "status = \"pending\"",
            &format!("claim_type = \"{label}\"\nstatus = \"pending\""),
        );
        let registry = ObligationRegistry::load_from_str(&toml).unwrap();
        let token: &RegistryClaimType = registry
            .get("PO-KERN-4")
            .unwrap()
            .row
            .claim_type
            .as_ref()
            .unwrap();
        assert_eq!(token.as_str(), label);
        assert_eq!(serde_json::to_value(token).unwrap(), label);
    }
    for invalid in [
        ClaimTypeTarget::None.as_label(),
        "Reconciliation(42)",
        "ValidatedScoped",
    ] {
        assert!(matches!(
            RegistryClaimType::new("PO-KERN-4", invalid),
            Err(ObligationError::InvalidClaimType { .. })
        ));
    }
    eprintln!("six registry labels survive TOML and JSON without inventing a receipt partner");
}
