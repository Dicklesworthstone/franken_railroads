//! BD-0293 (`frr-rlt.6`): GATE-HARN-1 record checks and decision-rule tests (plan §39.12).
//!
//! Tests 1–6 (7 test functions) run here; test 7 (`harn1_record_path_and_key`) lives in
//! `xtask/tests/harn1_ledger.rs` so it exercises the real BD-0005.1 `xtask::ledger` checker
//! rather than a duplicated re-implementation.
//!
//! Mutant coverage (§39.6):
//! - `mut-harn1-ignore-defects`: killed by `harn1_record_planted_vacuous_fails`,
//!   `harn1_record_planted_skip_fails`, and `harn1_record_planted_wrong_failure_fails`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use frr_harness::criteria::{CriterionInventory, Subject};
use frr_harness::harn1::{
    BD0012_USE_REL_PATH, CHECK_KEY, CUTOFF_DATE, FILER_BEAD, GATE_ID, Harn1Verdict, OWNER_ROW,
    RECORD_REL_PATH, REFERENCE_LANES, RecordCounts, evaluate_harn1, is_dated_by_cutoff,
    parse_gate_record, parse_gate_use, validate_bd0012_use, validate_gate_record,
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
    assert_eq!(receipt.execution.run_id.as_deref(), Some("46879453717"));
    for lane in REFERENCE_LANES {
        assert!(
            receipt.execution.lanes.iter().any(|l| l == lane),
            "filed record must cite reference lane `{lane}`"
        );
    }
    assert!(
        receipt.lane_report_digest("x86_64-linux").is_some()
            && receipt.lane_report_digest("aarch64-macos").is_some(),
        "two-lane record must cite both ISA week1 report digests: {:?}",
        receipt.evidence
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
        receipt.execution.run_id,
        receipt.execution.lanes,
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

    // Markers retired since the record was filed (each recorded in criteria.toml's [[retired]] with
    // the bead that delivered its capability) turn an expected-red criterion into a genuine pass; the
    // filed counts must equal the live counts with exactly those retirements undone.
    let retired = inventory.retired().len();
    let expected_counts = RecordCounts {
        denominator: report.denominator,
        genuine_pass: report.genuine_pass_count - retired,
        expected_red: report.expected_red_count + retired,
        defect: report.defect_count,
    };
    assert_eq!(
        receipt.counts(),
        Some(expected_counts),
        "filed record counts {:?} must equal the live week1 counts with documented retirements undone {:?}",
        receipt.counts(),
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
    assert_eq!(decision.genuine_pass, 1 + retired);
    assert_eq!(decision.expected_red, 72 - retired);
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

/// Use a synthetic filing over the actual live report so the CLI test also
/// runs in source archives. Hosted CI separately replays the original filing
/// from the original commit without changing a byte of the gate record.
#[test]
fn report_verification_binds_both_inventory_digests() {
    use frr_harness::{
        criteria::{CRITERIA_TOML, sha256_hex},
        harn1::run_cli_args,
    };
    let temp =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("harn1-inputs-{}", std::process::id()));
    fs::create_dir_all(&temp).unwrap();
    let path = |name: &str| temp.join(name).display().to_string();
    let original = load_filed_record();
    let mut filing: toml::Table =
        toml::from_str(original.split("+++").nth(1).expect("record front matter")).unwrap();
    let mut report = live_week1_report().clone();
    let inventory = CriterionInventory::load_builtin().unwrap();
    let criteria = path("input.toml");
    fs::write(&criteria, CRITERIA_TOML).unwrap();
    for row in filing["measured"].as_array_mut().unwrap() {
        let count = match row["name"].as_str().unwrap() {
            "GenuinePass" => report.genuine_pass_count,
            "ExpectedRed" => report.expected_red_count,
            "Defect" => report.defect_count,
            _ => continue,
        };
        row["value"] = toml::Value::String(count.to_string());
    }
    // Change the input without changing its semantics. Neither binding
    // alone suffices even when the lane digest, counts and verdict agree.
    let altered = format!("{CRITERIA_TOML}\n");
    let alternate = sha256_hex(altered.as_bytes());
    let file_digest = inventory.digest_sha256();
    let lane = match report.host_lane.lane_id.as_str() {
        "x86_64-linux" => "x86_64_linux_sha256",
        "aarch64-macos" => "aarch64_macos_sha256",
        _ => {
            // This is a CLI fixture on a non-reference host.
            report.host_lane.lane_id = "x86_64-linux".into();
            "x86_64_linux_sha256"
        }
    };
    let mut args = vec![
        "verify-report".to_string(),
        "--report".into(),
        path("report.json"),
        "--record".into(),
        path("fixture.md"),
        "--out".into(),
        path("result.json"),
        "--criteria".into(),
        criteria.clone(),
    ];
    for (case, input_hash, report_hash, bytes, expected) in [
        ("exact", file_digest, file_digest, CRITERIA_TOML, true),
        (
            "tampered file",
            file_digest,
            file_digest,
            altered.as_str(),
            false,
        ),
        (
            "report differs",
            file_digest,
            alternate.as_str(),
            CRITERIA_TOML,
            false,
        ),
        (
            "filing differs",
            alternate.as_str(),
            file_digest,
            CRITERIA_TOML,
            false,
        ),
    ] {
        fs::write(&criteria, bytes).unwrap();
        report.integrity.criteria_digest_sha256 = report_hash.to_string();
        let payload = serde_json::to_vec_pretty(&report).unwrap();
        fs::write(path("report.json"), &payload).unwrap();
        filing["evidence"][lane] = toml::Value::String(format!("sha256:{}", sha256_hex(&payload)));
        filing["inputs"].as_array_mut().unwrap()[0] =
            toml::Value::String(format!("sha256:{input_hash}"));
        let text = format!("+++\n{}+++\n", toml::to_string(&filing).unwrap());
        fs::write(path("fixture.md"), text).unwrap();
        let (rc, _, err) = run_cli_args(&args);
        assert_eq!(rc, if expected { 0 } else { 2 }, "{case}: {err}");
        let result: serde_json::Value =
            serde_json::from_slice(&fs::read(path("result.json")).unwrap()).unwrap();
        for key in [
            "digest_matches",
            "counts_match",
            "verdict_matches",
            "lanes_cited_ok",
        ] {
            assert_eq!(result[key], true, "{case}: {result}");
        }
        assert_eq!(result["criteria_match"], expected, "{case}: {result}");
        eprintln!("harn1 {case}: criteria_match={expected} rc={rc}");
    }
    // The digest can be present even if the corresponding lane wasn't run.
    // Both bindings must hold independently.
    filing["inputs"].as_array_mut().unwrap()[0] =
        toml::Value::String(format!("sha256:{file_digest}"));
    filing["scope"]["Lane"] = toml::Value::String("single-lane".into());
    let other = if lane == "x86_64_linux_sha256" {
        REFERENCE_LANES[1]
    } else {
        REFERENCE_LANES[0]
    };
    filing["execution"]["lanes"] = toml::Value::Array(vec![toml::Value::String(other.into())]);
    fs::write(
        path("fixture.md"),
        format!("+++\n{}+++\n", toml::to_string(&filing).unwrap()),
    )
    .unwrap();
    assert_eq!(run_cli_args(&args).0, 2);
    let result: serde_json::Value =
        serde_json::from_slice(&fs::read(path("result.json")).unwrap()).unwrap();
    for key in [
        "criteria_match",
        "counts_match",
        "verdict_matches",
        "lanes_cited_ok",
    ] {
        assert_eq!(result[key], true, "{key}: {result}");
    }
    assert_eq!(result["digest_matches"], false, "uncited lane: {result}");
    args.extend(["--criteria".into(), path("input.toml")]);
    assert_eq!(run_cli_args(&args).0, 2);
    args.truncate(args.len() - 3);
    assert_eq!(run_cli_args(&args).0, 2);
}

#[test]
fn each_reference_lane_needs_its_own_digest() {
    let mut r = parse_gate_record(&load_filed_record()).unwrap();
    r.execution.lanes = vec![REFERENCE_LANES[0].into()];
    assert!(!r.lanes_cited_ok(), "two-lane scope missing a lane");
    r.scope.insert("Lane".into(), "non-single-lane".into());
    assert!(!r.lanes_cited_ok(), "substring is not a declaration");
    r.scope.insert("Lane".into(), "single-lane".into());
    assert!(r.lanes_cited_ok());
    r.evidence.x86_64_linux_sha256 = None;
    assert!(!r.lanes_cited_ok(), "other lane's digest can't stand in");
    r.execution.lanes[0] = REFERENCE_LANES[1].into();
    assert!(r.lanes_cited_ok());
    r.execution.lanes.push(REFERENCE_LANES[1].into());
    assert!(!r.lanes_cited_ok(), "duplicate lanes");
    r.scope.clear();
    assert!(!r.lanes_cited_ok(), "two copies aren't two lanes");
    eprintln!("verified explicit single-lane scope and per-lane report digests");
}

#[test]
fn measured_counts_reject_duplicates_and_overflow() {
    let mut r = parse_gate_record(&load_filed_record()).unwrap();
    let mut row = r
        .measured
        .iter()
        .find(|m| m.name == "GenuinePass")
        .unwrap()
        .clone();
    row.value = "0".into();
    r.measured.push(row);
    assert_eq!(r.counts(), None);
    assert!(
        validate_gate_record(&r, None)
            .iter()
            .any(|p| p.contains("counts"))
    );
    r.measured.pop().unwrap();
    // A wrapping sum would equal the denominator even though no count is credible.
    for m in &mut r.measured {
        match m.name.as_str() {
            "GenuinePass" => m.value = usize::MAX.to_string(),
            "ExpectedRed" => m.value = (r.denominator.count + 1).to_string(),
            _ => {}
        }
    }
    let errors = validate_gate_record(&r, None);
    assert_eq!(errors, ["missing or inconsistent measured counts"]);
    let mut report = live_week1_report().clone();
    report.genuine_pass_count = usize::MAX;
    report.expected_red_count = report.denominator + 1;
    let d = evaluate_harn1(&report, &CriterionInventory::load_builtin().unwrap());
    assert_eq!(d.verdict, Harn1Verdict::Fail);
    assert!(d.reasons.iter().any(|p| p.contains("count summary")));
    eprintln!("rejected duplicate measurements and overflowing receipt and report totals");
}

#[test]
fn cutoff_requires_a_real_canonical_calendar_date() {
    for bad in [
        "2026-02-29",
        "1900-02-29",
        "2024-04-31",
        "2026-+2-01",
        "2026-1-001",
        "20é6-01-01",
    ] {
        assert!(!is_dated_by_cutoff(bad), "accepted {bad}");
    }
    assert!(is_dated_by_cutoff("2000-02-29"));
    eprintln!("checked canonical month widths and leap days including century exceptions");
}

#[test]
fn harn1_arguments_fail_before_input_or_output() {
    use frr_harness::harn1::run_cli_args;
    for invalid in [
        "verify-report --out a --out b",
        "verify-report --out a --criteria",
        "verify-report --report --out a",
        "verify-record --out a --criteria c",
        "verify-use --use a --use b --out c",
        "verify-use --out a --report b",
        "verify-record --out a --unknown b",
        "verify-record",
    ] {
        let args: Vec<_> = invalid.split_whitespace().map(str::to_owned).collect();
        let (rc, stdout, err) = run_cli_args(&args);
        assert_eq!(rc, 2, "{invalid}: {err}");
        assert!(
            stdout.is_empty()
                && (err.contains("invalid or repeated") || err.contains("missing --out")),
            "{invalid}: {err}"
        );
    }
    eprintln!("rejected duplicate, dangling, missing, unknown and cross-command inputs");
}
