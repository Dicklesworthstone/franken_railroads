use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use frr_harness::criteria::{
    CLAIM_LINT_CRITERION_KEY, CLAIM_LINT_MARKER_ID, CriterionInventory, MarkerId, sha256_hex,
};
use frr_harness::week1::{
    AssertionRecorder, CaseOutcome, CheckExecution, CrossIsaStatus, DefectKind, EvalSubject,
    ObservedFailure, PlanCheckConfig, Week1Config, Week1Report, default_report_path, evaluate_case,
    run_plan_check, run_week1_checker, run_week1_checker_with_overrides, write_report_json,
};

#[path = "support/week1_audit.rs"]
mod week1_audit;

use week1_audit::{
    audit_week1_closure, check_week0_archive_capture, scan_forbidden_runner_imports,
};

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("crates/frr-harness must sit two levels below repo root")
        .to_path_buf()
}

fn temp_dir(label: &str) -> PathBuf {
    let n = TMP_SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("week1-{label}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_week0_capture_fixture(dir: &Path, tamper_blob: bool) {
    let blobs = dir.join("blobs");
    fs::create_dir_all(&blobs).expect("create blobs dir");
    let payload = b"STB EP 724 fixture capture payload\n";
    let expected_sha = sha256_hex(payload);
    let disk_bytes: &[u8] = if tamper_blob {
        b"STB EP 724 TAMPERED capture payload\n"
    } else {
        payload
    };
    fs::write(blobs.join("ep724_sample.txt"), disk_bytes).expect("write fixture blob");

    let inventory = "\
[inventory]
schema = \"frr-week0-inventory/1\"
digest = \"sha256:fixture-digest\"

[[target]]
target_id = \"ep724-sample-fixture\"
";
    fs::write(dir.join("inventory.toml"), inventory).expect("write fixture inventory");

    let manifest_line = serde_json::json!({
        "target_id": "ep724-sample-fixture",
        "rel_path": "blobs/ep724_sample.txt",
        "sha256": expected_sha,
        "bytes": payload.len() as u64,
    });
    fs::write(dir.join("manifest.jsonl"), format!("{manifest_line}\n"))
        .expect("write fixture manifest");
}

/// A registered expected-red marker for the evaluator tests (the claim-lint marker they used was
/// retired by BD-0021.2).
const EXAMPLE_MARKER: &str = "MKR-BD-0059-M0-DEMO-TKERN1";

#[test]
fn week1_genuine_pass_accepted() {
    eprintln!(
        "checking that a real present-subject Week-0 archive capture check executes >= 1 assertions and yields GenuinePass, while a tampered capture fails"
    );
    let good_dir = temp_dir("archive-good");
    write_week0_capture_fixture(&good_dir, false);
    let exec = check_week0_archive_capture(&good_dir);
    assert!(
        exec.assertions_executed >= 6,
        "expected >= 6 real assertions, got {}",
        exec.assertions_executed
    );
    assert_eq!(exec.assertions_skipped, 0);
    assert_eq!(exec.failure, None);

    let outcome = evaluate_case(
        EvalSubject::Present {
            check: "week0_archive_capture",
        },
        &exec,
    );
    assert_eq!(
        outcome,
        CaseOutcome::GenuinePass {
            assertions_executed: exec.assertions_executed,
        }
    );
    assert!(!outcome.is_defect());

    // Honesty control: tampering the captured blob must fail with a real SHA-256 mismatch.
    let bad_dir = temp_dir("archive-tampered");
    write_week0_capture_fixture(&bad_dir, true);
    let bad_exec = check_week0_archive_capture(&bad_dir);
    assert!(bad_exec.failure.is_some());
    let bad_outcome = evaluate_case(
        EvalSubject::Present {
            check: "week0_archive_capture",
        },
        &bad_exec,
    );
    assert!(
        matches!(bad_outcome, CaseOutcome::Defect(DefectKind::UnexpectedFailure { ref detail }) if detail.contains("ARCHIVE-BLOB-SHA256") || detail.contains("ARCHIVE-BLOB-LEN")),
        "tampered capture must fail as UnexpectedFailure, got {bad_outcome:?}"
    );
}

#[test]
fn week1_expected_red_accepted() {
    eprintln!(
        "checking that an absent subject returning its marker's exact registered missing-capability failure yields ExpectedRed"
    );
    let inv = CriterionInventory::load_builtin().expect("built-in criteria.toml must load");
    let marker_id: MarkerId = serde_json::from_str(&format!("\"{EXAMPLE_MARKER}\"")).unwrap();
    let marker = inv.marker(&marker_id).expect("example marker must exist");

    let exec = CheckExecution::missing_capability(&marker.expected_failure);
    let outcome = evaluate_case(EvalSubject::Absent { marker }, &exec);
    assert_eq!(
        outcome,
        CaseOutcome::ExpectedRed {
            marker: marker.marker.clone(),
            capability: marker.capability.clone(),
            expected_failure: marker.expected_failure.clone(),
        }
    );
    assert!(!outcome.is_defect());
}

#[test]
fn week1_vacuous_pass_rejected() {
    eprintln!(
        "checking that a present subject returning success with 0 executed assertions (and a NoSubject pass) yields Defect(VacuousPass) and turns the integrity lane red (kills mut-week1-zero-assert-pass)"
    );
    let zero_assert_exec = CheckExecution::pass(0, vec!["stub returning Ok".to_string()]);
    let outcome = evaluate_case(
        EvalSubject::Present {
            check: "planted_zero_assert",
        },
        &zero_assert_exec,
    );
    assert!(
        matches!(outcome, CaseOutcome::Defect(DefectKind::VacuousPass { .. })),
        "zero-assertion pass must be rejected as Defect(VacuousPass), got {outcome:?}"
    );
    assert!(outcome.is_defect());

    // Decision-table row 8: No subject returning success -> Defect(VacuousPass).
    let no_subject_outcome =
        evaluate_case(EvalSubject::NoSubject, &CheckExecution::pass(1, vec![]));
    assert!(
        matches!(
            no_subject_outcome,
            CaseOutcome::Defect(DefectKind::VacuousPass { .. })
        ),
        "NoSubject pass must be Defect(VacuousPass), got {no_subject_outcome:?}"
    );

    // Full integrity lane turns red when a present case executes zero assertions.
    let mut overrides = BTreeMap::new();
    overrides.insert("M0.exit.GATE-HARN-1".to_string(), zero_assert_exec);
    let cfg = Week1Config::for_repo(repo_root());
    let report =
        run_week1_checker_with_overrides(&cfg, &overrides).expect("checker must return report");
    assert!(
        !report.integrity_lane_green,
        "integrity lane must turn red on a vacuous pass"
    );
    assert_eq!(report.defect_count, 1);
    let harn1 = report
        .cases
        .iter()
        .find(|c| c.criterion == "M0.exit.GATE-HARN-1")
        .expect("M0.exit.GATE-HARN-1 case must exist");
    assert!(matches!(
        harn1.outcome,
        CaseOutcome::Defect(DefectKind::VacuousPass { .. })
    ));
}

#[test]
fn week1_skipped_assertion_rejected() {
    eprintln!("checking that a planted skipped assertion yields Defect(SkippedAssertion)");
    let mut rec = AssertionRecorder::new();
    rec.record_pass("first assertion ran");
    rec.record_skip("planted skipped assertion");
    let exec = rec.finish();

    let outcome = evaluate_case(
        EvalSubject::Present {
            check: "planted_skip_check",
        },
        &exec,
    );
    assert!(
        matches!(
            outcome,
            CaseOutcome::Defect(DefectKind::SkippedAssertion { skipped: 1, .. })
        ),
        "skipped assertion must be rejected as Defect(SkippedAssertion), got {outcome:?}"
    );
    assert!(outcome.is_defect());
}

#[test]
fn week1_unexpected_failure_rejected() {
    eprintln!(
        "checking that a present subject with a false assertion and no marker yields Defect(UnexpectedFailure)"
    );
    let mut rec = AssertionRecorder::new();
    rec.record_assert(true, "OK-1", "control assertion passed");
    rec.record_assert(false, "REGRESSION-01", "planted false assertion");
    let exec = rec.finish();

    let outcome = evaluate_case(
        EvalSubject::Present {
            check: "planted_regression_check",
        },
        &exec,
    );
    assert!(
        matches!(
            outcome,
            CaseOutcome::Defect(DefectKind::UnexpectedFailure { ref detail })
            if detail.contains("REGRESSION-01") && detail.contains("planted false assertion")
        ),
        "false assertion on present subject must be Defect(UnexpectedFailure), got {outcome:?}"
    );
    assert!(outcome.is_defect());
}

#[test]
fn week1_wrong_failure_under_marker_rejected() {
    eprintln!(
        "checking that an absent subject failing with a different error code or message than its marker states yields Defect(WrongFailureUnderMarker) (kills mut-week1-marker-any)"
    );
    let inv = CriterionInventory::load_builtin().expect("built-in criteria.toml must load");
    let marker_id: MarkerId = serde_json::from_str(&format!("\"{EXAMPLE_MARKER}\"")).unwrap();
    let marker = inv.marker(&marker_id).expect("example marker must exist");

    let wrong_code_exec = CheckExecution::fail(
        0,
        "UNRELATED-INTERNAL-ERROR",
        "unrelated defect trying to hide under BD-0021 marker",
    );
    let outcome = evaluate_case(EvalSubject::Absent { marker }, &wrong_code_exec);
    assert_eq!(
        outcome,
        CaseOutcome::Defect(DefectKind::WrongFailureUnderMarker {
            marker: EXAMPLE_MARKER.to_string(),
            expected: marker.expected_failure.clone(),
            observed: ObservedFailure::new(
                "UNRELATED-INTERNAL-ERROR",
                "unrelated defect trying to hide under BD-0021 marker",
            ),
        })
    );
    assert!(outcome.is_defect());

    // Matching code with a different message must also fail as WrongFailureUnderMarker.
    let wrong_msg_exec = CheckExecution::fail(
        0,
        marker.expected_failure.code.clone(),
        "different failure message under matching code",
    );
    let outcome2 = evaluate_case(EvalSubject::Absent { marker }, &wrong_msg_exec);
    assert!(
        matches!(
            outcome2,
            CaseOutcome::Defect(DefectKind::WrongFailureUnderMarker { .. })
        ),
        "mismatched message under marker must yield WrongFailureUnderMarker, got {outcome2:?}"
    );
}

#[test]
fn week1_absent_subject_success_rejected() {
    eprintln!("checking that an absent subject reporting success yields Defect(VacuousPass)");
    let inv = CriterionInventory::load_builtin().expect("built-in criteria.toml must load");
    let marker_id: MarkerId = serde_json::from_str(&format!("\"{EXAMPLE_MARKER}\"")).unwrap();
    let marker = inv.marker(&marker_id).expect("example marker must exist");

    let success_exec = CheckExecution::pass(1, vec!["absent subject falsely succeeded".into()]);
    let outcome = evaluate_case(EvalSubject::Absent { marker }, &success_exec);
    assert!(
        matches!(outcome, CaseOutcome::Defect(DefectKind::VacuousPass { .. })),
        "absent subject reporting success must be Defect(VacuousPass), got {outcome:?}"
    );
    assert!(outcome.is_defect());
}

#[test]
fn week1_no_cab_in_closure() {
    eprintln!(
        "checking cargo metadata closure of frr-harness contains no frr-verbs/frr-cli/frr-daemon/asupersync and week1 has no BD-0048/BD-0049 module imports"
    );
    let audit = audit_week1_closure(&repo_root()).expect("cargo metadata audit must succeed");
    assert!(
        audit.closure_packages.contains("frr-harness"),
        "closure must contain frr-harness itself"
    );
    assert!(
        audit.forbidden_packages_found.is_empty(),
        "forbidden Cab/runtime crates in frr-harness closure: {:?}",
        audit.forbidden_packages_found
    );
    assert!(
        audit.forbidden_module_refs_found.is_empty(),
        "forbidden BD-0048/BD-0049 module references in week1: {:?}",
        audit.forbidden_module_refs_found
    );
    assert!(audit.is_clean());

    // Self-check that the import scanner catches a planted forbidden import.
    let planted = format!(
        "use {}::{};\n",
        "crate",
        concat!("e2e", "log::LogValidator")
    );
    assert!(
        !scan_forbidden_runner_imports(&planted).is_empty(),
        "import scanner must catch a planted BD-0048 module import"
    );
}

#[test]
fn week1_plan_check_invoked() {
    eprintln!(
        "checking that integrity lane fails when tools/plan-check is absent, interpreter is missing, or tools/plan-check returns nonzero, and passes on the real repo checker"
    );
    let root = repo_root();

    // 1. Absent tools/plan-check -> named failure, never a pass.
    let missing_dir = temp_dir("plan-check-missing");
    let mut cfg_missing = Week1Config::for_repo(&root);
    cfg_missing.plan_check.tool_path = missing_dir.join("missing_plan_check.py");
    let res_missing = run_plan_check(&cfg_missing.plan_check);
    assert!(!res_missing.passed);
    assert_eq!(
        res_missing.failure.as_ref().map(|f| f.code.as_str()),
        Some("PLAN-CHECK-MISSING")
    );
    let report_missing = run_week1_checker(&cfg_missing)
        .expect("checker must still emit a report on plan-check fail");
    assert!(!report_missing.integrity_lane_green);
    assert!(!report_missing.integrity.plan_check_ok);
    assert!(report_missing.defect_count >= 1);

    // 2. Missing Python interpreter -> named failure, never a pass.
    let mut cfg_bad_py = PlanCheckConfig::for_repo(&root);
    cfg_bad_py.python = OsString::from("frr-nonexistent-python-interpreter-xyz");
    let res_bad_py = run_plan_check(&cfg_bad_py);
    assert!(!res_bad_py.passed);
    assert_eq!(
        res_bad_py.failure.as_ref().map(|f| f.code.as_str()),
        Some("PLAN-CHECK-INTERPRETER-MISSING")
    );

    // 3. Planted nonzero exit from tools/plan-check -> named failure and integrity lane red.
    let fail_dir = temp_dir("plan-check-nonzero");
    let failing_script = fail_dir.join("failing_plan_check.py");
    fs::write(
        &failing_script,
        "import sys\nsys.stderr.write('planted plan-check failure\\n')\nsys.exit(3)\n",
    )
    .expect("write planted failing script");
    let mut cfg_nonzero = Week1Config::for_repo(&root);
    cfg_nonzero.plan_check.tool_path = failing_script;
    let res_nonzero = run_plan_check(&cfg_nonzero.plan_check);
    assert!(!res_nonzero.passed);
    assert_eq!(res_nonzero.exit_code, Some(3));
    assert_eq!(
        res_nonzero.failure.as_ref().map(|f| f.code.as_str()),
        Some("PLAN-CHECK-NONZERO")
    );
    let report_nonzero =
        run_week1_checker(&cfg_nonzero).expect("checker must emit report on nonzero plan-check");
    assert!(!report_nonzero.integrity_lane_green);
    assert!(!report_nonzero.integrity.plan_check_ok);
    assert!(report_nonzero.defect_count >= 1);

    // 4. Planted exit-0 stub without plan-check summary JSON -> rejected.
    let stub_script = fail_dir.join("stub_plan_check.py");
    fs::write(&stub_script, "import sys\nsys.exit(0)\n").expect("write stub script");
    let mut cfg_stub = PlanCheckConfig::for_repo(&root);
    cfg_stub.tool_path = stub_script;
    let res_stub = run_plan_check(&cfg_stub);
    assert!(!res_stub.passed);
    assert_eq!(
        res_stub.failure.as_ref().map(|f| f.code.as_str()),
        Some("PLAN-CHECK-NO-SUMMARY")
    );

    // 5. Real tools/plan-check/plan_check.py on the committed plan passes with 0 violations.
    let real_res = run_plan_check(&PlanCheckConfig::for_repo(&root));
    assert!(real_res.passed, "real plan-check must pass: {real_res:?}");
    assert_eq!(real_res.exit_code, Some(0));
    assert_eq!(real_res.violations, Some(0));
}

#[test]
fn week1_integrity_lane_green() {
    eprintln!(
        "running the full week-one checker over the committed repository and writing target/harness/week1_report.json"
    );
    let root = repo_root();
    let cfg = Week1Config::for_repo(&root);
    let report = run_week1_checker(&cfg).expect("week-one checker must succeed");

    assert!(
        report.integrity_lane_green,
        "week-one integrity lane must be green: {:#?}",
        report.integrity
    );
    assert!(report.criterion_lane_red_for_expected_only);
    assert_eq!(report.defect_count, 0);
    assert_eq!(report.denominator, 73);
    // Each documented retirement (criteria.toml [[retired]]) turns one expected-red case into a pass.
    let retired = CriterionInventory::load_builtin().unwrap().retired().len();
    assert_eq!(retired, 1, "BD-0021.2 retired the claim-lint marker");
    assert_eq!(report.genuine_pass_count, 1 + retired);
    assert_eq!(report.expected_red_count, 72 - retired);
    assert_eq!(report.runner, None, "runner must be null before §45.2");
    assert_eq!(
        report.host_lane.cross_isa_status,
        CrossIsaStatus::Unavailable
    );

    assert!(report.integrity.criteria_coverage_ok);
    assert!(report.integrity.obligations_ok);
    assert!(report.integrity.obligations_all_pending);
    assert_eq!(report.integrity.obligations_count, 309);
    assert!(report.integrity.fixtures_ok);
    assert_eq!(
        report.integrity.fixtures_count,
        36 + 1,
        "§39.5 plus BD-0070 Gauge"
    );
    assert!(report.integrity.plan_check_ok);
    assert_eq!(report.integrity.plan_check_exit_code, Some(0));
    assert!(report.integrity.claim_lint_registered_under_bd_0021);
    assert!(report.integrity.assertions_executed >= 6);

    // BD-0021.2: the claim-lint case runs the real lint over the scan scope and passes genuinely.
    let claim_lint = report
        .cases
        .iter()
        .find(|c| c.criterion == CLAIM_LINT_CRITERION_KEY)
        .expect("claim-lint case must be evaluated");
    assert!(
        matches!(&claim_lint.outcome, CaseOutcome::GenuinePass { assertions_executed } if *assertions_executed > 0),
        "claim-lint case must be a genuine pass (its marker {CLAIM_LINT_MARKER_ID} is retired), got {:?}",
        claim_lint.outcome
    );

    let report_path = default_report_path(&root);
    let digest = write_report_json(&report, &report_path).expect("write week1_report.json");
    assert_eq!(digest.len(), 64);

    let disk_text = fs::read_to_string(&report_path).expect("read back written report");
    let decoded: Week1Report =
        serde_json::from_str(&disk_text).expect("written report must round-trip as Week1Report");
    assert_eq!(decoded, report);
    eprintln!(
        "week1_report written to {} (sha256: {})",
        report_path.display(),
        digest
    );
}
