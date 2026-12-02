//! BD-0293 (`frr-rlt.6`): GATE-HARN-1 record checks and decision-rule tests (plan §39.12).
//!
//! Test names match the BD-0293 bead specification verbatim (tests 1–7, with test 5 split
//! into two functions, totaling 8 tests).
//!
//! Mutant coverage (§39.6):
//! - `mut-harn1-ignore-defects`: killed by `harn1_record_planted_vacuous_fails`,
//!   `harn1_record_planted_skip_fails`, and `harn1_record_planted_wrong_failure_fails`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use frr_harness::criteria::{CriterionInventory, Subject};
use frr_harness::harn1::{
    BD0012_USE_REL_PATH, CHECK_KEY, CUTOFF_DATE, FILER_BEAD, GATE_ID, GATE_KEY_REL_PATH,
    Harn1Verdict, OWNER_ROW, RECORD_REL_PATH, REFERENCE_LANES, RecordCounts, evaluate_harn1,
    is_dated_by_cutoff, parse_gate_record, parse_gate_use, validate_bd0012_use,
    validate_gate_record, validate_record_path_and_key,
};
use frr_harness::week1::{
    CaseOutcome, DefectKind, ObservedFailure, Week1Config, Week1Report, run_week1_checker,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize repo root")
}

/// Regenerate the week-one checker report in-process once per test binary invocation
/// (never read a committed copy of a CI artifact).
fn live_week1_report() -> &'static Week1Report {
    static REPORT: OnceLock<Week1Report> = OnceLock::new();
    REPORT.get_or_init(|| {
        let repo = repo_root();
        let cfg = Week1Config::for_repo(&repo);
        run_week1_checker(&cfg).expect("in-process run_week1_checker must succeed")
    })
}

fn load_filed_record() -> String {
    let path = repo_root().join(RECORD_REL_PATH);
    fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "failed to read filed GATE-HARN-1 record {}: {e}",
            path.display()
        )
    })
}

/// Test 1: the filed record carries gate ID, evidence links (CI run IDs, run-report digests),
/// verdict, date, and reviewer per BD-0005.
#[test]
fn harn1_record_template_valid() {
    let repo = repo_root();
    let text = load_filed_record();
    let receipt = parse_gate_record(&text)
        .unwrap_or_else(|e| panic!("failed to parse filed GATE-HARN-1 front matter: {e}"));

    let problems = validate_gate_record(&receipt, Some(&repo));
    assert!(
        problems.is_empty(),
        "filed GATE-HARN-1 record failed BD-0005 template validation: {problems:#?}"
    );
    assert_eq!(receipt.gate, GATE_ID);
    assert_eq!(receipt.check, CHECK_KEY);
    assert_eq!(receipt.kind, "Integrity");
    assert_eq!(receipt.filer, FILER_BEAD);
    assert_eq!(receipt.reviewer, "FoggySpring");
    assert_eq!(receipt.owner_row, OWNER_ROW);
    assert_eq!(receipt.execution_run_id.as_deref(), Some("46879453717"));
    for lane in REFERENCE_LANES {
        assert!(
            receipt.execution_lanes.iter().any(|l| l == lane),
            "filed record must cite reference lane `{lane}`"
        );
    }
    assert!(
        receipt.lane_report_digests.contains_key("x86_64-linux")
            && receipt.lane_report_digests.contains_key("aarch64-macos"),
        "two-lane record must cite both ISA week1 report digests: {:?}",
        receipt.lane_report_digests
    );
    assert!(
        receipt.verdict == "Pass" || receipt.verdict == "Fail",
        "verdict must be Pass or Fail (never Pending), got {:?}",
        receipt.verdict
    );

    // Negative controls: Pending verdict, missing reviewer, or broken evidence link must fail.
    let mut pending_copy = receipt.clone();
    pending_copy.verdict = "Pending".to_string();
    let pending_probs = validate_gate_record(&pending_copy, Some(&repo));
    assert!(
        pending_probs.iter().any(|p| p.contains("Pending")),
        "Pending verdict must be rejected: {pending_probs:#?}"
    );

    let mut no_reviewer = receipt.clone();
    no_reviewer.reviewer.clear();
    let rev_probs = validate_gate_record(&no_reviewer, Some(&repo));
    assert!(
        rev_probs.iter().any(|p| p.contains("reviewer")),
        "empty reviewer must be rejected: {rev_probs:#?}"
    );

    let mut broken_link = receipt.clone();
    broken_link
        .evidence_links
        .push("docs/delivery/receipts/BD-9999/nonexistent.json".to_string());
    let link_probs = validate_gate_record(&broken_link, Some(&repo));
    assert!(
        link_probs.iter().any(|p| p.contains("does not resolve")),
        "unresolved evidence link must be rejected: {link_probs:#?}"
    );

    eprintln!(
        "harn1_record_template_valid: validated {} links, run_id={:?}, lanes={:?}, verdict={}",
        receipt.evidence_links.len(),
        receipt.execution_run_id,
        receipt.execution_lanes,
        receipt.verdict
    );
}

/// Test 2: `date` <= 2026-12-07 (end of week 1 of M0).
#[test]
fn harn1_record_dated_by_cutoff() {
    let text = load_filed_record();
    let receipt = parse_gate_record(&text).expect("parse filed record");
    assert!(
        is_dated_by_cutoff(&receipt.date),
        "filed record date `{}` exceeds GATE-HARN-1 cutoff `{CUTOFF_DATE}`",
        receipt.date
    );
    assert!(
        is_dated_by_cutoff("2026-12-07"),
        "exact cutoff date 2026-12-07 must be accepted"
    );
    assert!(
        !is_dated_by_cutoff("2026-12-08"),
        "late date 2026-12-08 must be rejected"
    );
    assert!(
        !is_dated_by_cutoff("not-a-date"),
        "malformed date must be rejected"
    );

    eprintln!(
        "harn1_record_dated_by_cutoff: date={} <= cutoff={CUTOFF_DATE} (late 2026-12-08 rejected)",
        receipt.date
    );
}

/// Test 3: regenerate counts in-process via `run_week1_checker` and confirm the filed
/// record's counts and verdict match both the live report and `evaluate_harn1`.
#[test]
fn harn1_record_counts_match_report() {
    let repo = repo_root();
    let text = load_filed_record();
    let receipt = parse_gate_record(&text).expect("parse filed record");
    let inventory = CriterionInventory::load_builtin().expect("load builtin criteria inventory");
    let report = live_week1_report();
    let decision = evaluate_harn1(report, &inventory);

    let expected_counts = RecordCounts {
        denominator: report.denominator,
        genuine_pass: report.genuine_pass_count,
        expected_red: report.expected_red_count,
        defect: report.defect_count,
    };
    assert_eq!(
        receipt.counts,
        Some(expected_counts),
        "filed record counts {:?} must equal in-process week1 checker report counts {:?}",
        receipt.counts,
        expected_counts
    );
    assert_eq!(
        receipt.verdict,
        decision.verdict.as_str(),
        "filed record verdict `{}` must equal evaluate_harn1 verdict `{}` (reasons={:?})",
        receipt.verdict,
        decision.verdict.as_str(),
        decision.reasons
    );
    assert_eq!(decision.verdict, Harn1Verdict::Pass);
    assert_eq!(decision.denominator, 73);
    assert_eq!(decision.genuine_pass, 1);
    assert_eq!(decision.expected_red, 72);
    assert_eq!(decision.defect, 0);

    // Also verify BD-0012's registered use cites this exact record and requires Pass.
    let use_path = repo.join(BD0012_USE_REL_PATH);
    let use_text = fs::read_to_string(&use_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", use_path.display()));
    let use_doc = parse_gate_use(&use_text).expect("parse BD-0012 use file");
    let use_probs = validate_bd0012_use(&use_doc, RECORD_REL_PATH);
    assert!(
        use_probs.is_empty(),
        "BD-0012 use file failed validation: {use_probs:#?}"
    );

    eprintln!(
        "harn1_record_counts_match_report: in-process checker matched record (denom={}, genuine={}, expected_red={}, defect={}, verdict={})",
        decision.denominator,
        decision.genuine_pass,
        decision.expected_red,
        decision.defect,
        decision.verdict.as_str()
    );
}

/// Test 4: an in-memory copy of the run report with one planted vacuous pass yields
/// verdict `Fail` under the decision rules (kills `mut-harn1-ignore-defects`).
#[test]
fn harn1_record_planted_vacuous_fails() {
    let inventory = CriterionInventory::load_builtin().expect("load builtin criteria inventory");
    let mut planted = live_week1_report().clone();

    let target = planted
        .cases
        .iter_mut()
        .find(|c| matches!(c.outcome, CaseOutcome::GenuinePass { .. }))
        .expect("clean week1 report must contain a GenuinePass case");
    target.outcome = CaseOutcome::Defect(DefectKind::VacuousPass {
        reason: "planted vacuous pass: 0 assertions executed".to_string(),
    });
    planted.genuine_pass_count -= 1;
    planted.defect_count += 1;
    planted.integrity_lane_green = false;
    planted.criterion_lane_red_for_expected_only = false;

    let decision = evaluate_harn1(&planted, &inventory);
    assert_eq!(
        decision.verdict,
        Harn1Verdict::Fail,
        "planted vacuous pass must fail GATE-HARN-1 (decision={decision:#?})"
    );
    assert_eq!(decision.defect, 1);

    eprintln!(
        "harn1_record_planted_vacuous_fails: verdict={} defect={} reasons={:?}",
        decision.verdict.as_str(),
        decision.defect,
        decision.reasons
    );
}

/// Test 5a: an in-memory copy of the run report with one planted skipped assertion yields
/// verdict `Fail` under the decision rules (kills `mut-harn1-ignore-defects`).
#[test]
fn harn1_record_planted_skip_fails() {
    let inventory = CriterionInventory::load_builtin().expect("load builtin criteria inventory");
    let mut planted = live_week1_report().clone();

    let target = planted
        .cases
        .iter_mut()
        .find(|c| matches!(c.outcome, CaseOutcome::GenuinePass { .. }))
        .expect("clean week1 report must contain a GenuinePass case");
    target.outcome = CaseOutcome::Defect(DefectKind::SkippedAssertion {
        skipped: 1,
        detail: "planted skipped assertion in present-subject check".to_string(),
    });
    planted.genuine_pass_count -= 1;
    planted.defect_count += 1;
    planted.integrity_lane_green = false;
    planted.criterion_lane_red_for_expected_only = false;

    let decision = evaluate_harn1(&planted, &inventory);
    assert_eq!(
        decision.verdict,
        Harn1Verdict::Fail,
        "planted skipped assertion must fail GATE-HARN-1 (decision={decision:#?})"
    );
    assert_eq!(decision.defect, 1);

    eprintln!(
        "harn1_record_planted_skip_fails: verdict={} defect={} reasons={:?}",
        decision.verdict.as_str(),
        decision.defect,
        decision.reasons
    );
}

/// Test 5b: an in-memory copy of the run report with an unrelated failure under an
/// absent-subject marker yields verdict `Fail` (kills `mut-harn1-ignore-defects`).
#[test]
fn harn1_record_planted_wrong_failure_fails() {
    let inventory = CriterionInventory::load_builtin().expect("load builtin criteria inventory");
    let mut planted = live_week1_report().clone();

    let target = planted
        .cases
        .iter_mut()
        .find(|c| matches!(c.outcome, CaseOutcome::ExpectedRed { .. }))
        .expect("clean week1 report must contain an ExpectedRed case");
    let (marker_id, expected_failure) = match &target.outcome {
        CaseOutcome::ExpectedRed {
            marker,
            expected_failure,
            ..
        } => (marker.as_str().to_string(), expected_failure.clone()),
        _ => unreachable!(),
    };
    target.outcome = CaseOutcome::Defect(DefectKind::WrongFailureUnderMarker {
        marker: marker_id,
        expected: expected_failure,
        observed: ObservedFailure::new(
            "UNRELATED-RUNTIME-PANIC",
            "planted unrelated failure under absent-subject marker",
        ),
    });
    planted.expected_red_count -= 1;
    planted.defect_count += 1;
    planted.integrity_lane_green = false;
    planted.criterion_lane_red_for_expected_only = false;

    let decision = evaluate_harn1(&planted, &inventory);
    assert_eq!(
        decision.verdict,
        Harn1Verdict::Fail,
        "planted unrelated failure under marker must fail GATE-HARN-1 (decision={decision:#?})"
    );
    assert_eq!(decision.defect, 1);

    eprintln!(
        "harn1_record_planted_wrong_failure_fails: verdict={} defect={} reasons={:?}",
        decision.verdict.as_str(),
        decision.defect,
        decision.reasons
    );
}

/// Test 6: a report whose only passes are genuine present-subject passes (>= 1 assertion
/// executed) and whose absent subjects return their registered failures yields `Pass`.
#[test]
fn harn1_record_present_subject_pass_accepted() {
    let inventory = CriterionInventory::load_builtin().expect("load builtin criteria inventory");
    let report = live_week1_report();

    let mut genuine_present = 0usize;
    for case in &report.cases {
        if let CaseOutcome::GenuinePass {
            assertions_executed,
        } = case.outcome
        {
            assert!(
                assertions_executed >= 1,
                "genuine pass `{}` must execute >= 1 assertion",
                case.criterion
            );
            let row = inventory
                .get(&case.criterion)
                .expect("report criterion must exist in inventory");
            assert!(
                matches!(row.subject, Subject::Present { .. }),
                "only present-subject cases may return GenuinePass: `{}`",
                case.criterion
            );
            genuine_present += 1;
        }
    }
    assert!(
        genuine_present >= 1,
        "week-one report must contain at least one genuine present-subject pass"
    );

    let decision = evaluate_harn1(report, &inventory);
    assert_eq!(
        decision.verdict,
        Harn1Verdict::Pass,
        "honest present-subject pass report must yield Pass (decision={decision:#?})"
    );
    assert_eq!(decision.genuine_pass, genuine_present);
    assert_eq!(decision.defect, 0);
    assert!(decision.reasons.is_empty());

    eprintln!(
        "harn1_record_present_subject_pass_accepted: accepted {} genuine present-subject pass(es), {} expected-red, 0 defects -> Pass",
        decision.genuine_pass, decision.expected_red
    );
}

/// Test 7: the record's path matches CV-1 and its `check` is `week1-harness`, declared in
/// `registries/gate_keys/GATE-HARN-1.toml`; a copy under lower-case `docs/delivery/gates/gate-harn-1/`
/// fails `ledger/path-shape`, and a copy with an undeclared key fails `ledger/undeclared-key`.
#[test]
fn harn1_record_path_and_key() {
    let repo = repo_root();
    assert!(
        repo.join(GATE_KEY_REL_PATH).is_file(),
        "key declaration file `{GATE_KEY_REL_PATH}` must exist"
    );
    let text = load_filed_record();
    let receipt = parse_gate_record(&text).expect("parse filed record");
    assert_eq!(receipt.check, CHECK_KEY);

    let ok_violations = validate_record_path_and_key(&repo, RECORD_REL_PATH, &receipt);
    assert!(
        ok_violations.is_empty(),
        "filed record path & key must validate cleanly: {ok_violations:#?}"
    );

    // Lower-case gate folder must fail `ledger/path-shape`.
    let lowercase_path = "docs/delivery/gates/gate-harn-1/2026-12-02-week1-harness.md";
    let lc_violations = validate_record_path_and_key(&repo, lowercase_path, &receipt);
    assert!(
        lc_violations.iter().any(|v| v.rule == "ledger/path-shape"),
        "lower-case folder `{lowercase_path}` must trigger ledger/path-shape, got: {lc_violations:#?}"
    );

    // Undeclared key (`week1-acceptance`) must fail `ledger/undeclared-key`.
    let mut undeclared_receipt = receipt.clone();
    undeclared_receipt.check = "week1-acceptance".to_string();
    let undeclared_path = "docs/delivery/gates/GATE-HARN-1/2026-12-02-week1-acceptance.md";
    let uk_violations = validate_record_path_and_key(&repo, undeclared_path, &undeclared_receipt);
    assert!(
        uk_violations
            .iter()
            .any(|v| v.rule == "ledger/undeclared-key"),
        "undeclared key `{undeclared_path}` must trigger ledger/undeclared-key, got: {uk_violations:#?}"
    );

    eprintln!(
        "harn1_record_path_and_key: valid={RECORD_REL_PATH}, lowercase->ledger/path-shape, undeclared->ledger/undeclared-key"
    );
}
