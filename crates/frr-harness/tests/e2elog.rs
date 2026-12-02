use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use frr_harness::e2elog::{
    ARTIFACT_STEP_REQUIRED_FIELDS, AllocInfo, ArtifactStep, CAB_ONLY_FIELDS,
    CAB_STEP_REQUIRED_FIELDS, CLI_HELP, CabStep, Digest, E2E_LOG_SCHEMA_JSON, E2E_PLAN_SCHEMA_JSON,
    EXIT_INVALID_OR_INCOMPLETE, EXIT_USAGE, EXIT_VALID_MET, EXIT_VALID_UNMET, EnvelopeFlags,
    FIXED_CLAIM_TYPES, FaultPhase, INTERRUPTION_REQUIRED_FIELDS, InterruptionRecord, LogBudget,
    LogRecord, Plan, PlannedStep, PlannedStepKind, ProjectionKind, RUNNER_FAULT_REQUIRED_FIELDS,
    ReplayRef, RunnerFault, SUMMARY_REQUIRED_FIELDS, StepVerdict, SummaryRecord, ValidationVerdict,
    ViolationKind, run_cli_args, validate_log_str,
};
use serde_json::{Value, json};

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_run_dir(label: &str) -> PathBuf {
    let n = TMP_SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("e2elog-{label}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).expect("create e2elog temp dir");
    dir
}

fn b3(label: &str) -> String {
    Digest::blake3_bytes(label.as_bytes()).as_str().to_owned()
}

fn s256(label: &str) -> String {
    Digest::sha256_bytes(label.as_bytes()).as_str().to_owned()
}

fn sample_alloc() -> AllocInfo {
    AllocInfo {
        cores: Some(16),
        load1: Some(2.5),
        scheduled_cores: Some(4),
        host_contended: Some(false),
    }
}

fn sample_budget() -> LogBudget {
    LogBudget {
        byte_budget: 1_048_576,
        bytes_used: Some(2048),
        summary_reserve_bytes: 4096,
        interruption_reserve_bytes: 4096,
        sampled_bytes_admitted: Some(0),
        truncated: Some(false),
    }
}

fn sample_cab_step(step: &str) -> CabStep {
    CabStep {
        ts_utc: "2026-12-02T01:00:00.000Z".to_owned(),
        run_id: "run-001".to_owned(),
        script: "e2e_test".to_owned(),
        step: step.to_owned(),
        verb: "doctor".to_owned(),
        argv_digest: b3("argv-doctor"),
        world_digest: Some(b3("world-v1")),
        artifact_digest: None,
        input_digest: Some(b3("req-1")),
        output_digest: Some(b3("env-1")),
        exit_code: Some(0),
        refusal_code: None,
        flags: Some(EnvelopeFlags::default()),
        duration_ms: 12,
        alloc: sample_alloc(),
        claim_type: Some("KnownAnswer".to_owned()),
        reality: "no-claim".to_owned(),
        verdict: StepVerdict::Pass,
        reason: None,
        anchor_before: None,
        anchor_after: None,
        receipt_refs: None,
    }
}

fn sample_artifact_step(step: &str, object: &str, digest: String) -> ArtifactStep {
    ArtifactStep {
        ts_utc: "2026-12-02T01:00:01.000Z".to_owned(),
        run_id: "run-001".to_owned(),
        script: "e2e_test".to_owned(),
        step: step.to_owned(),
        object: object.to_owned(),
        digest: Some(digest),
        verdict: StepVerdict::Pass,
        duration_ms: 5,
        alloc: Some(AllocInfo {
            cores: Some(16),
            load1: Some(2.5),
            scheduled_cores: None,
            host_contended: None,
        }),
        predicate: Some("rows == 10".to_owned()),
        child_exit: Some(0),
        reason: None,
        verb: None,
        argv_digest: None,
        world_digest: None,
        artifact_digest: None,
        input_digest: None,
        output_digest: None,
        exit_code: None,
        refusal_code: None,
        flags: None,
        claim_type: None,
        reality: None,
        extra_fields: BTreeMap::new(),
    }
}

fn sample_runner_fault(step: &str, phase: FaultPhase) -> RunnerFault {
    RunnerFault {
        ts_utc: "2026-12-02T01:00:02.000Z".to_owned(),
        run_id: "run-001".to_owned(),
        script: "e2e_test".to_owned(),
        step: step.to_owned(),
        cause: "optional diagnostic helper binary missing".to_owned(),
        phase,
    }
}

fn sample_summary(
    bead: &str,
    denominator: u64,
    passed: u64,
    failed: u64,
    skipped: u64,
    unexecuted: u64,
    first_failing: Option<&str>,
) -> SummaryRecord {
    SummaryRecord {
        ts_utc: "2026-12-02T01:00:03.000Z".to_owned(),
        run_id: "run-001".to_owned(),
        script: "e2e_test".to_owned(),
        denominator,
        passed,
        failed,
        skipped,
        unexecuted,
        first_failing: first_failing.map(str::to_owned),
        run_manifest: Some("manifest:run-001".to_owned()),
        bead: bead.to_owned(),
        replay_refs: Vec::new(),
        faults: None,
        runner: Some("frr-harness".to_owned()),
        plant: None,
        reruns: None,
        budget: Some(sample_budget()),
        inventory_denominator: None,
    }
}

fn sample_interruption(step: Option<&str>) -> InterruptionRecord {
    InterruptionRecord {
        ts_utc: "2026-12-02T01:00:04.000Z".to_owned(),
        run_id: "run-001".to_owned(),
        script: "e2e_test".to_owned(),
        step: step.map(str::to_owned),
        cause: "received SIGTERM before finish".to_owned(),
        last_step: Some("step_one".to_owned()),
        signal: Some("SIGTERM".to_owned()),
        budget: Some(sample_budget()),
    }
}

fn sample_plan(bead: &str, steps: Vec<PlannedStep>) -> Plan {
    Plan {
        run_id: "run-001".to_owned(),
        script: "e2e_test".to_owned(),
        bead: bead.to_owned(),
        runner: Some("frr-harness".to_owned()),
        self_test: false,
        frr_binary: None,
        secret_values: Vec::new(),
        budget: Some(sample_budget()),
        plant: None,
        reruns: None,
        breakdown: None,
        steps,
    }
}

fn planned_cab(step: &str, required: bool) -> PlannedStep {
    PlannedStep {
        step: step.to_owned(),
        kind: Some(PlannedStepKind::CabStep),
        required,
        stateful: false,
        object: None,
        expected_digest: None,
        predicate: None,
        expected_exit: Some(0),
        expected_refusal: None,
        binary: None,
        command: None,
        fixture_id: None,
        record: Vec::new(),
    }
}

fn planned_artifact(
    step: &str,
    object: &str,
    expected_digest: Option<String>,
    required: bool,
) -> PlannedStep {
    PlannedStep {
        step: step.to_owned(),
        kind: Some(PlannedStepKind::ArtifactStep),
        required,
        stateful: false,
        object: Some(object.to_owned()),
        expected_digest,
        predicate: Some("rows == 10".to_owned()),
        expected_exit: None,
        expected_refusal: None,
        binary: None,
        command: None,
        fixture_id: None,
        record: Vec::new(),
    }
}

fn to_jsonl(values: &[Value]) -> String {
    let mut out = String::new();
    for v in values {
        out.push_str(&serde_json::to_string(v).expect("serialize JSON line"));
        out.push('\n');
    }
    out
}

fn rec_val(rec: &LogRecord) -> Value {
    serde_json::to_value(rec).expect("serialize LogRecord")
}

/// Test 1 (BD-0048): dropping any required field on each tag is rejected naming the field,
/// and a runner_fault phase outside setup/launch/output is rejected.
#[test]
fn log_rejects_missing_field_per_tag() {
    let art_digest = b3("report-json");
    let plan = sample_plan(
        "BD-0056",
        vec![
            planned_cab("s_cab", true),
            planned_artifact("s_art", "report.json", Some(art_digest.clone()), true),
            planned_artifact("s_fault", "diag.json", None, false),
        ],
    );
    let plan_json = serde_json::to_string(&plan).unwrap();

    let cab_base = rec_val(&LogRecord::CabStep(sample_cab_step("s_cab")));
    let art_base = rec_val(&LogRecord::ArtifactStep(sample_artifact_step(
        "s_art",
        "report.json",
        art_digest,
    )));
    let fault_base = rec_val(&LogRecord::RunnerFault(sample_runner_fault(
        "s_fault",
        FaultPhase::Launch,
    )));
    let intr_base = rec_val(&LogRecord::Interruption(sample_interruption(Some(
        "s_fault",
    ))));
    let mut sum = sample_summary("BD-0056", 3, 2, 1, 0, 0, Some("s_fault"));
    sum.faults = Some(1);
    let sum_base = rec_val(&LogRecord::Summary(sum));

    // Baseline with all records intact (including interruption preceding summary per V3) passes.
    let baseline = validate_log_str(
        &plan_json,
        &to_jsonl(&[
            cab_base.clone(),
            art_base.clone(),
            fault_base.clone(),
            intr_base.clone(),
            sum_base.clone(),
        ]),
    );
    assert_eq!(
        baseline.verdict,
        ValidationVerdict::Valid {
            met: true,
            unmet_required: Vec::new()
        },
        "baseline log for Test 1 must validate cleanly"
    );

    // 1a. cab_step: all 18 verbatim fields (plus tag).
    assert_eq!(
        CAB_STEP_REQUIRED_FIELDS.len(),
        19,
        "cab_step must require tag + all 18 verbatim fields"
    );
    for &field in &CAB_STEP_REQUIRED_FIELDS {
        let mut mutated = cab_base.clone();
        mutated.as_object_mut().unwrap().remove(field);
        let report = validate_log_str(
            &plan_json,
            &to_jsonl(&[
                mutated,
                art_base.clone(),
                fault_base.clone(),
                sum_base.clone(),
            ]),
        );
        eprintln!("[test1] cab_step drop `{field}` -> {:?}", report.verdict);
        match report.verdict {
            ValidationVerdict::Invalid { first } => {
                assert_eq!(first.rule, "V1");
                assert_eq!(first.kind, ViolationKind::MissingField);
                assert_eq!(
                    first.field.as_deref(),
                    Some(field),
                    "dropped cab_step field must be named"
                );
            }
            other => panic!("expected Invalid(MissingField `{field}`), got {other:?}"),
        }
    }

    // 1b. artifact_step: step, object, digest, verdict (and all required fields).
    for &field in &ARTIFACT_STEP_REQUIRED_FIELDS {
        let mut mutated = art_base.clone();
        mutated.as_object_mut().unwrap().remove(field);
        let report = validate_log_str(
            &plan_json,
            &to_jsonl(&[
                cab_base.clone(),
                mutated,
                fault_base.clone(),
                sum_base.clone(),
            ]),
        );
        eprintln!(
            "[test1] artifact_step drop `{field}` -> {:?}",
            report.verdict
        );
        match report.verdict {
            ValidationVerdict::Invalid { first } => {
                assert_eq!(first.rule, "V1");
                assert_eq!(first.kind, ViolationKind::MissingField);
                assert_eq!(first.field.as_deref(), Some(field));
            }
            other => panic!("expected Invalid(MissingField `{field}`), got {other:?}"),
        }
    }

    // 1c. runner_fault: step, cause, phase (and all required fields) + invalid phase.
    for &field in &RUNNER_FAULT_REQUIRED_FIELDS {
        let mut mutated = fault_base.clone();
        mutated.as_object_mut().unwrap().remove(field);
        let report = validate_log_str(
            &plan_json,
            &to_jsonl(&[
                cab_base.clone(),
                art_base.clone(),
                mutated,
                sum_base.clone(),
            ]),
        );
        eprintln!(
            "[test1] runner_fault drop `{field}` -> {:?}",
            report.verdict
        );
        match report.verdict {
            ValidationVerdict::Invalid { first } => {
                assert_eq!(first.rule, "V1");
                assert_eq!(first.kind, ViolationKind::MissingField);
                assert_eq!(first.field.as_deref(), Some(field));
            }
            other => panic!("expected Invalid(MissingField `{field}`), got {other:?}"),
        }
    }
    for bad_phase in ["teardown", "exec", "", "SETUP"] {
        let mut mutated = fault_base.clone();
        mutated
            .as_object_mut()
            .unwrap()
            .insert("phase".to_owned(), Value::String(bad_phase.to_owned()));
        let report = validate_log_str(
            &plan_json,
            &to_jsonl(&[
                cab_base.clone(),
                art_base.clone(),
                mutated,
                sum_base.clone(),
            ]),
        );
        eprintln!(
            "[test1] runner_fault invalid phase `{bad_phase}` -> {:?}",
            report.verdict
        );
        match report.verdict {
            ValidationVerdict::Invalid { first } => {
                assert_eq!(first.rule, "V1");
                assert_eq!(first.kind, ViolationKind::InvalidFieldValue);
                assert_eq!(first.field.as_deref(), Some("phase"));
            }
            other => panic!("expected Invalid(InvalidFieldValue `phase`), got {other:?}"),
        }
    }

    // 1d. summary: denominator, four counts, first_failing, run_manifest, bead, replay_refs.
    for &field in &SUMMARY_REQUIRED_FIELDS {
        let mut mutated = sum_base.clone();
        mutated.as_object_mut().unwrap().remove(field);
        let report = validate_log_str(
            &plan_json,
            &to_jsonl(&[
                cab_base.clone(),
                art_base.clone(),
                fault_base.clone(),
                mutated,
            ]),
        );
        eprintln!("[test1] summary drop `{field}` -> {:?}", report.verdict);
        match report.verdict {
            ValidationVerdict::Invalid { first } => {
                assert_eq!(first.rule, "V1");
                assert_eq!(first.kind, ViolationKind::MissingField);
                assert_eq!(first.field.as_deref(), Some(field));
            }
            other => panic!("expected Invalid(MissingField `{field}`), got {other:?}"),
        }
    }

    // 1e. interruption: required fields (tested with trailing summary so V1 is isolated from V9).
    for &field in &INTERRUPTION_REQUIRED_FIELDS {
        let mut mutated = intr_base.clone();
        mutated.as_object_mut().unwrap().remove(field);
        let report = validate_log_str(
            &plan_json,
            &to_jsonl(&[
                cab_base.clone(),
                art_base.clone(),
                fault_base.clone(),
                mutated,
                sum_base.clone(),
            ]),
        );
        eprintln!(
            "[test1] interruption drop `{field}` -> {:?}",
            report.verdict
        );
        match report.verdict {
            ValidationVerdict::Invalid { first } => {
                assert_eq!(first.rule, "V1");
                assert_eq!(first.kind, ViolationKind::MissingField);
                assert_eq!(first.field.as_deref(), Some(field));
            }
            other => panic!("expected Invalid(MissingField `{field}`), got {other:?}"),
        }
    }

    // 1f. Stateful cab_step requires anchor_before, anchor_after, receipt_refs.
    let mut stateful_step = planned_cab("s_stateful", true);
    stateful_step.stateful = true;
    let stateful_plan =
        serde_json::to_string(&sample_plan("BD-0056", vec![stateful_step])).unwrap();
    let stateful_sum = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0056", 1, 1, 0, 0, 0, None,
    )));
    for missing in ["anchor_before", "anchor_after", "receipt_refs"] {
        let mut c = sample_cab_step("s_stateful");
        c.anchor_before = Some("rev:10".to_owned());
        c.anchor_after = Some("rev:11".to_owned());
        c.receipt_refs = Some(vec!["rcpt:001".to_owned()]);
        match missing {
            "anchor_before" => c.anchor_before = None,
            "anchor_after" => c.anchor_after = None,
            "receipt_refs" => c.receipt_refs = None,
            _ => unreachable!(),
        }
        let report = validate_log_str(
            &stateful_plan,
            &to_jsonl(&[rec_val(&LogRecord::CabStep(c)), stateful_sum.clone()]),
        );
        eprintln!(
            "[test1] stateful cab_step missing `{missing}` -> {:?}",
            report.verdict
        );
        match report.verdict {
            ValidationVerdict::Invalid { first } => {
                assert_eq!(first.kind, ViolationKind::MissingField);
                assert_eq!(first.field.as_deref(), Some(missing));
            }
            other => panic!("expected Invalid(MissingField `{missing}`), got {other:?}"),
        }
    }
}

/// Test 2 (BD-0048): zero-step plan with a pass summary -> Invalid(ZeroSteps).
#[test]
fn log_rejects_zero_step_success() {
    let plan = sample_plan("BD-0056", Vec::new());
    let summary = sample_summary("BD-0056", 0, 0, 0, 0, 0, None);
    let report = validate_log_str(
        &serde_json::to_string(&plan).unwrap(),
        &to_jsonl(&[rec_val(&LogRecord::Summary(summary))]),
    );
    eprintln!("[test2] zero-step plan verdict -> {:?}", report.verdict);
    match report.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V5");
            assert_eq!(first.kind, ViolationKind::ZeroSteps);
        }
        other => panic!("expected Invalid(ZeroSteps), got {other:?}"),
    }
}

/// Test 3 (BD-0048): two summary lines -> Invalid(SummaryCount); summary not last -> SummaryNotLast.
#[test]
fn log_rejects_duplicated_summary() {
    let plan = sample_plan("BD-0056", vec![planned_cab("s1", true)]);
    let plan_json = serde_json::to_string(&plan).unwrap();
    let step = rec_val(&LogRecord::CabStep(sample_cab_step("s1")));
    let sum = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0056", 1, 1, 0, 0, 0, None,
    )));

    let dup_report = validate_log_str(
        &plan_json,
        &to_jsonl(&[step.clone(), sum.clone(), sum.clone()]),
    );
    eprintln!("[test3] duplicated summary -> {:?}", dup_report.verdict);
    match dup_report.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V3");
            assert_eq!(first.kind, ViolationKind::SummaryCount);
        }
        other => panic!("expected Invalid(SummaryCount), got {other:?}"),
    }

    let not_last = validate_log_str(&plan_json, &to_jsonl(&[sum, step]));
    eprintln!("[test3] summary not last -> {:?}", not_last.verdict);
    match not_last.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V3");
            assert_eq!(first.kind, ViolationKind::SummaryNotLast);
        }
        other => panic!("expected Invalid(SummaryNotLast), got {other:?}"),
    }
}

/// Test 4 (BD-0048): planned step absent from the log -> Invalid(MissingStep).
#[test]
fn log_rejects_omitted_required_step() {
    let plan = sample_plan(
        "BD-0056",
        vec![planned_cab("step_one", true), planned_cab("step_two", true)],
    );
    let step1 = rec_val(&LogRecord::CabStep(sample_cab_step("step_one")));
    let sum = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0056", 2, 1, 0, 0, 1, None,
    )));

    let report = validate_log_str(
        &serde_json::to_string(&plan).unwrap(),
        &to_jsonl(&[step1, sum]),
    );
    eprintln!("[test4] omitted planned step -> {:?}", report.verdict);
    match report.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V2");
            assert_eq!(first.kind, ViolationKind::MissingStep);
            assert_eq!(first.step.as_deref(), Some("step_two"));
        }
        other => panic!("expected Invalid(MissingStep `step_two`), got {other:?}"),
    }
}

/// Test 5 (BD-0048): malformed output_digest and mismatched artifact digest -> Invalid(Digest);
/// matching sha256 artifact digest (Week-0 / BD-0010 form) validates; mixing blake3/sha256 fails.
#[test]
fn log_rejects_bad_digest() {
    // 5a. Malformed output_digest on cab_step.
    let cab_plan =
        serde_json::to_string(&sample_plan("BD-0056", vec![planned_cab("s1", true)])).unwrap();
    let mut bad_cab = sample_cab_step("s1");
    bad_cab.output_digest = Some("md5:not-a-valid-digest".to_owned());
    let sum1 = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0056", 1, 1, 0, 0, 0, None,
    )));
    let bad_out = validate_log_str(
        &cab_plan,
        &to_jsonl(&[rec_val(&LogRecord::CabStep(bad_cab)), sum1.clone()]),
    );
    eprintln!("[test5] malformed output_digest -> {:?}", bad_out.verdict);
    match bad_out.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V6");
            assert_eq!(first.kind, ViolationKind::Digest);
            assert_eq!(first.field.as_deref(), Some("output_digest"));
        }
        other => panic!("expected Invalid(Digest `output_digest`), got {other:?}"),
    }

    // 5b. Artifact digest differing from plan expected_digest.
    let expected_b3 = b3("expected-payload");
    let actual_b3 = b3("tampered-payload");
    let art_plan = serde_json::to_string(&sample_plan(
        "BD-0056",
        vec![planned_artifact(
            "s_art",
            "out.json",
            Some(expected_b3.clone()),
            true,
        )],
    ))
    .unwrap();
    let mismatch = validate_log_str(
        &art_plan,
        &to_jsonl(&[
            rec_val(&LogRecord::ArtifactStep(sample_artifact_step(
                "s_art", "out.json", actual_b3,
            ))),
            sum1.clone(),
        ]),
    );
    eprintln!("[test5] artifact digest mismatch -> {:?}", mismatch.verdict);
    match mismatch.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V6");
            assert_eq!(first.kind, ViolationKind::Digest);
            assert_eq!(first.field.as_deref(), Some("digest"));
        }
        other => panic!("expected Invalid(Digest), got {other:?}"),
    }

    // 5c. Mixing sha256 against blake3 plan is rejected (V6: never mix algorithms).
    let mixed = validate_log_str(
        &art_plan,
        &to_jsonl(&[
            rec_val(&LogRecord::ArtifactStep(sample_artifact_step(
                "s_art",
                "out.json",
                s256("expected-payload"),
            ))),
            sum1,
        ]),
    );
    eprintln!(
        "[test5] algorithm mix blake3 vs sha256 -> {:?}",
        mixed.verdict
    );
    match mixed.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V6");
            assert_eq!(first.kind, ViolationKind::Digest);
            assert_eq!(first.field.as_deref(), Some("digest"));
        }
        other => panic!("expected Invalid(Digest) on algorithm mix, got {other:?}"),
    }

    // 5d. Well-formed sha256 artifact digest matching sha256 plan (BD-0010 Week-0 form) validates.
    let expected_sha = s256("week0-ep724-workbook");
    let w0_plan = serde_json::to_string(&sample_plan(
        "BD-0010",
        vec![planned_artifact(
            "ep724_target",
            "archive/ep724.xlsx",
            Some(expected_sha.clone()),
            true,
        )],
    ))
    .unwrap();
    let w0_sum = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0010", 1, 1, 0, 0, 0, None,
    )));
    let w0_ok = validate_log_str(
        &w0_plan,
        &to_jsonl(&[
            rec_val(&LogRecord::ArtifactStep(sample_artifact_step(
                "ep724_target",
                "archive/ep724.xlsx",
                expected_sha,
            ))),
            w0_sum,
        ]),
    );
    eprintln!("[test5] week0 sha256 match -> {:?}", w0_ok.verdict);
    assert_eq!(
        w0_ok.verdict,
        ValidationVerdict::Valid {
            met: true,
            unmet_required: Vec::new()
        }
    );
}

/// Test 6 (BD-0048): repeated step ID and unplanned step ID are each rejected under V2.
#[test]
fn log_rejects_repeated_and_unexpected_step() {
    let plan = sample_plan("BD-0056", vec![planned_cab("s1", true)]);
    let plan_json = serde_json::to_string(&plan).unwrap();
    let s1 = rec_val(&LogRecord::CabStep(sample_cab_step("s1")));
    let s_extra = rec_val(&LogRecord::CabStep(sample_cab_step("s_unplanned")));
    let sum1 = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0056", 1, 1, 0, 0, 0, None,
    )));

    let repeated = validate_log_str(
        &plan_json,
        &to_jsonl(&[s1.clone(), s1.clone(), sum1.clone()]),
    );
    eprintln!("[test6] repeated step -> {:?}", repeated.verdict);
    match repeated.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V2");
            assert_eq!(first.kind, ViolationKind::RepeatedStep);
            assert_eq!(first.step.as_deref(), Some("s1"));
        }
        other => panic!("expected Invalid(RepeatedStep), got {other:?}"),
    }

    let unexpected = validate_log_str(&plan_json, &to_jsonl(&[s1, s_extra, sum1]));
    eprintln!("[test6] unexpected step -> {:?}", unexpected.verdict);
    match unexpected.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V2");
            assert_eq!(first.kind, ViolationKind::UnexpectedStep);
            assert_eq!(first.step.as_deref(), Some("s_unplanned"));
        }
        other => panic!("expected Invalid(UnexpectedStep), got {other:?}"),
    }
}

/// Test 7 (BD-0048, kills `mut-val-skip-totals`): summary passed count off by one -> Invalid(Totals).
#[test]
fn log_rejects_inconsistent_totals() {
    let plan = sample_plan(
        "BD-0056",
        vec![planned_cab("s1", true), planned_cab("s2", true)],
    );
    let plan_json = serde_json::to_string(&plan).unwrap();
    let s1 = rec_val(&LogRecord::CabStep(sample_cab_step("s1")));
    let s2 = rec_val(&LogRecord::CabStep(sample_cab_step("s2")));

    // Off by one: 2 passing steps, summary claims passed=1 (sum=1 != denominator=2).
    let sum_off_by_one = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0056", 2, 1, 0, 0, 0, None,
    )));
    let report = validate_log_str(
        &plan_json,
        &to_jsonl(&[s1.clone(), s2.clone(), sum_off_by_one]),
    );
    eprintln!("[test7] passed off by one -> {:?}", report.verdict);
    match report.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V4");
            assert_eq!(first.kind, ViolationKind::Totals);
        }
        other => panic!("expected Invalid(Totals), got {other:?}"),
    }

    // Balanced sum (1 + 0 + 1 == 2) that still disagrees with the 2 passing step records.
    let sum_shifted = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0056", 2, 1, 0, 1, 0, None,
    )));
    let shifted = validate_log_str(&plan_json, &to_jsonl(&[s1, s2, sum_shifted]));
    eprintln!("[test7] shifted counts -> {:?}", shifted.verdict);
    match shifted.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V4");
            assert_eq!(first.kind, ViolationKind::Totals);
        }
        other => panic!("expected Invalid(Totals) on shifted counts, got {other:?}"),
    }
}

/// Test 8 (BD-0048, kills `mut-val-accept-exit1`): cab_step exit_code=1 rejected (PO-CAB-4);
/// artifact_step child_exit=1 is permitted as predicate data.
#[test]
fn log_rejects_exit_code_one() {
    let cab_plan =
        serde_json::to_string(&sample_plan("BD-0056", vec![planned_cab("s_cab", true)])).unwrap();
    let mut bad_cab = sample_cab_step("s_cab");
    bad_cab.exit_code = Some(1);
    bad_cab.verdict = StepVerdict::Fail;
    let sum_fail = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0056",
        1,
        0,
        1,
        0,
        0,
        Some("s_cab"),
    )));

    let report = validate_log_str(
        &cab_plan,
        &to_jsonl(&[rec_val(&LogRecord::CabStep(bad_cab)), sum_fail]),
    );
    eprintln!("[test8] cab_step exit_code=1 -> {:?}", report.verdict);
    match report.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V8");
            assert_eq!(first.kind, ViolationKind::CabExitCodeOne);
            assert_eq!(first.field.as_deref(), Some("exit_code"));
        }
        other => panic!("expected Invalid(CabExitCodeOne), got {other:?}"),
    }

    // Control: artifact_step with child_exit=1 is data for its predicate and MUST validate.
    let d = b3("child-exit-1-object");
    let art_plan = serde_json::to_string(&sample_plan(
        "BD-0056",
        vec![planned_artifact("s_art", "out.json", Some(d.clone()), true)],
    ))
    .unwrap();
    let mut art = sample_artifact_step("s_art", "out.json", d);
    art.child_exit = Some(1);
    art.predicate = Some("child_exit == 1".to_owned());
    let sum_pass = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0056", 1, 1, 0, 0, 0, None,
    )));
    let control = validate_log_str(
        &art_plan,
        &to_jsonl(&[rec_val(&LogRecord::ArtifactStep(art)), sum_pass]),
    );
    eprintln!(
        "[test8] artifact_step child_exit=1 control -> {:?}",
        control.verdict
    );
    assert_eq!(
        control.verdict,
        ValidationVerdict::Valid {
            met: true,
            unmet_required: Vec::new()
        }
    );
}

/// Test 9a (BD-0048): reasonless skip is rejected under V7.
#[test]
fn log_skip_without_reason_rejected() {
    let plan = sample_plan("BD-0056", vec![planned_cab("s_skip", true)]);
    let plan_json = serde_json::to_string(&plan).unwrap();
    let sum = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0056", 1, 0, 0, 1, 0, None,
    )));

    for bad_reason in [None, Some(""), Some("   ")] {
        let mut c = sample_cab_step("s_skip");
        c.verdict = StepVerdict::Skip;
        c.input_digest = None;
        c.output_digest = None;
        c.exit_code = None;
        c.flags = None;
        c.reason = bad_reason.map(str::to_owned);

        let report = validate_log_str(
            &plan_json,
            &to_jsonl(&[rec_val(&LogRecord::CabStep(c)), sum.clone()]),
        );
        eprintln!(
            "[test9a] skip with reason={bad_reason:?} -> {:?}",
            report.verdict
        );
        match report.verdict {
            ValidationVerdict::Invalid { first } => {
                assert_eq!(first.rule, "V7");
                assert_eq!(first.kind, ViolationKind::SkipWithoutReason);
                assert_eq!(first.field.as_deref(), Some("reason"));
            }
            other => panic!("expected Invalid(SkipWithoutReason), got {other:?}"),
        }
    }
}

/// Test 9b (BD-0048): reasoned skip of a required step gives Valid { met: false }.
#[test]
fn log_required_skip_unmet() {
    let plan = sample_plan(
        "BD-0056",
        vec![
            planned_cab("s_pass", true),
            planned_cab("s_req_skip", true),
            planned_artifact("s_req_unexec", "out.json", None, true),
        ],
    );
    let plan_json = serde_json::to_string(&plan).unwrap();

    let s_pass = sample_cab_step("s_pass");
    let mut s_skip = sample_cab_step("s_req_skip");
    s_skip.verdict = StepVerdict::Skip;
    s_skip.input_digest = None;
    s_skip.output_digest = None;
    s_skip.exit_code = None;
    s_skip.flags = None;
    s_skip.reason = Some("host lacks sealed fixture volume".to_owned());

    let mut s_unexec = sample_artifact_step("s_req_unexec", "out.json", b3("unused"));
    s_unexec.digest = None;
    s_unexec.child_exit = None;
    s_unexec.verdict = StepVerdict::Unexecuted;

    let sum = sample_summary("BD-0056", 3, 1, 0, 1, 1, None);
    let report = validate_log_str(
        &plan_json,
        &to_jsonl(&[
            rec_val(&LogRecord::CabStep(s_pass)),
            rec_val(&LogRecord::CabStep(s_skip)),
            rec_val(&LogRecord::ArtifactStep(s_unexec)),
            rec_val(&LogRecord::Summary(sum)),
        ]),
    );
    eprintln!("[test9b] required skip/unexecuted -> {:?}", report.verdict);
    assert_eq!(
        report.verdict,
        ValidationVerdict::Valid {
            met: false,
            unmet_required: vec!["s_req_skip".to_owned(), "s_req_unexec".to_owned()],
        }
    );
    assert_eq!(report.exit_code, EXIT_VALID_UNMET);
    assert!(!report.eligible_for_criterion_evidence("BD-0056"));
}

/// Test 10 (BD-0048, kills `mut-val-summary-optional`): interruption record with no summary
/// returns Incomplete, never Valid/pass.
#[test]
fn log_missing_summary_incomplete() {
    let plan = sample_plan(
        "BD-0056",
        vec![planned_cab("step_one", true), planned_cab("step_two", true)],
    );
    let plan_json = serde_json::to_string(&plan).unwrap();
    let step1 = rec_val(&LogRecord::CabStep(sample_cab_step("step_one")));
    let intr = rec_val(&LogRecord::Interruption(sample_interruption(Some(
        "step_two",
    ))));

    let report = validate_log_str(&plan_json, &to_jsonl(&[step1.clone(), intr]));
    eprintln!(
        "[test10] interruption without summary -> {:?}",
        report.verdict
    );
    assert_eq!(
        report.verdict,
        ValidationVerdict::Incomplete {
            last_step: Some("step_one".to_owned()),
        }
    );
    assert_eq!(report.exit_code, EXIT_INVALID_OR_INCOMPLETE);

    // Abrupt kill before even writing an interruption record is also Incomplete, never pass.
    let abrupt = validate_log_str(&plan_json, &to_jsonl(&[step1]));
    eprintln!(
        "[test10] abrupt EOF without summary -> {:?}",
        abrupt.verdict
    );
    assert_eq!(
        abrupt.verdict,
        ValidationVerdict::Incomplete {
            last_step: Some("step_one".to_owned()),
        }
    );
}

/// Test 11 (BD-0048): replay reference comparing sampled projection with full-trace digest rejected.
#[test]
fn log_sampled_vs_full_digest_rejected() {
    let plan = sample_plan("BD-0172", vec![planned_cab("s1", true)]);
    let plan_json = serde_json::to_string(&plan).unwrap();
    let s1 = rec_val(&LogRecord::CabStep(sample_cab_step("s1")));

    // 11a. Direct comparison on one ReplayRef: sampled_projection vs full_trace.
    let mut sum_bad = sample_summary("BD-0172", 1, 1, 0, 0, 0, None);
    sum_bad.replay_refs.push(ReplayRef {
        receipt_id: "replay:ep-001".to_owned(),
        projection_kind: ProjectionKind::SampledProjection,
        digest: b3("sampled-trace-digest"),
        compared_against_kind: Some(ProjectionKind::FullTrace),
        compared_against_digest: Some(b3("full-trace-digest")),
    });
    let report = validate_log_str(
        &plan_json,
        &to_jsonl(&[s1.clone(), rec_val(&LogRecord::Summary(sum_bad))]),
    );
    eprintln!("[test11] sampled vs full_trace -> {:?}", report.verdict);
    match report.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V10");
            assert_eq!(first.kind, ViolationKind::ProjectionMismatch);
        }
        other => panic!("expected Invalid(ProjectionMismatch), got {other:?}"),
    }

    // 11b. Same receipt_id referenced under both sampled_projection and full_trace.
    let mut sum_mixed = sample_summary("BD-0172", 1, 1, 0, 0, 0, None);
    sum_mixed.replay_refs.push(ReplayRef {
        receipt_id: "replay:ep-001".to_owned(),
        projection_kind: ProjectionKind::SampledProjection,
        digest: b3("sampled-trace-digest"),
        compared_against_kind: None,
        compared_against_digest: None,
    });
    sum_mixed.replay_refs.push(ReplayRef {
        receipt_id: "replay:ep-001".to_owned(),
        projection_kind: ProjectionKind::FullTrace,
        digest: b3("full-trace-digest"),
        compared_against_kind: None,
        compared_against_digest: None,
    });
    let mixed = validate_log_str(
        &plan_json,
        &to_jsonl(&[s1.clone(), rec_val(&LogRecord::Summary(sum_mixed))]),
    );
    eprintln!(
        "[test11] mixed receipt projection kinds -> {:?}",
        mixed.verdict
    );
    match mixed.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V10");
            assert_eq!(first.kind, ViolationKind::ProjectionMismatch);
        }
        other => panic!("expected Invalid(ProjectionMismatch), got {other:?}"),
    }

    // 11c. Control: same-projection comparisons pass.
    let mut sum_ok = sample_summary("BD-0172", 1, 1, 0, 0, 0, None);
    sum_ok.replay_refs.push(ReplayRef {
        receipt_id: "replay:ep-001-sample".to_owned(),
        projection_kind: ProjectionKind::SampledProjection,
        digest: b3("sampled-trace-digest"),
        compared_against_kind: Some(ProjectionKind::SampledProjection),
        compared_against_digest: Some(b3("sampled-trace-digest")),
    });
    sum_ok.replay_refs.push(ReplayRef {
        receipt_id: "replay:ep-001-full".to_owned(),
        projection_kind: ProjectionKind::FullTrace,
        digest: b3("full-trace-digest"),
        compared_against_kind: Some(ProjectionKind::FullTrace),
        compared_against_digest: Some(b3("full-trace-digest")),
    });
    let ok = validate_log_str(
        &plan_json,
        &to_jsonl(&[s1, rec_val(&LogRecord::Summary(sum_ok))]),
    );
    eprintln!("[test11] matched projection kinds -> {:?}", ok.verdict);
    assert_eq!(
        ok.verdict,
        ValidationVerdict::Valid {
            met: true,
            unmet_required: Vec::new()
        }
    );
}

/// Test 12 (BD-0048): well-formed log with one cab_step (expected refusal, verdict pass),
/// one artifact_step, and one runner_fault on a non-required diagnostic step validates,
/// keeping all three variants distinguishable in the parsed output.
#[test]
fn log_variant_controls_pass() {
    let art_digest = s256("manifest-sha256-payload");
    let mut cab_planned = planned_cab("cab_expected_refusal", true);
    cab_planned.stateful = true;
    cab_planned.expected_exit = Some(7);
    cab_planned.expected_refusal = Some("RC-302".to_owned());

    let plan = sample_plan(
        "BD-0056",
        vec![
            cab_planned,
            planned_artifact(
                "artifact_verify",
                "manifest.json",
                Some(art_digest.clone()),
                true,
            ),
            planned_artifact("diag_probe", "diag.json", None, false),
        ],
    );

    let mut cab = sample_cab_step("cab_expected_refusal");
    cab.exit_code = Some(7);
    cab.refusal_code = Some("RC-302".to_owned());
    cab.verdict = StepVerdict::Pass;
    cab.anchor_before = Some("belief_rev:100".to_owned());
    cab.anchor_after = Some("belief_rev:100".to_owned());
    cab.receipt_refs = Some(vec!["receipt:refusal-rc302".to_owned()]);

    let art = sample_artifact_step("artifact_verify", "manifest.json", art_digest);
    let fault = sample_runner_fault("diag_probe", FaultPhase::Launch);
    let mut sum = sample_summary("BD-0056", 3, 2, 1, 0, 0, Some("diag_probe"));
    sum.faults = Some(1);

    let report = validate_log_str(
        &serde_json::to_string(&plan).unwrap(),
        &to_jsonl(&[
            rec_val(&LogRecord::CabStep(cab)),
            rec_val(&LogRecord::ArtifactStep(art)),
            rec_val(&LogRecord::RunnerFault(fault)),
            rec_val(&LogRecord::Summary(sum)),
        ]),
    );
    eprintln!("[test12] variant controls -> {:?}", report.verdict);
    assert_eq!(
        report.verdict,
        ValidationVerdict::Valid {
            met: true,
            unmet_required: Vec::new(),
        }
    );
    assert_eq!(report.records.len(), 4);
    assert!(
        matches!(&report.records[0], LogRecord::CabStep(c) if c.refusal_code.as_deref() == Some("RC-302") && c.verdict == StepVerdict::Pass),
        "record 0 must stay a distinguishable CabStep"
    );
    assert!(
        matches!(&report.records[1], LogRecord::ArtifactStep(a) if a.object == "manifest.json" && a.verdict == StepVerdict::Pass),
        "record 1 must stay a distinguishable ArtifactStep"
    );
    assert!(
        matches!(&report.records[2], LogRecord::RunnerFault(f) if f.phase == FaultPhase::Launch && f.step == "diag_probe"),
        "record 2 must stay a distinguishable RunnerFault"
    );
    assert!(
        matches!(&report.records[3], LogRecord::Summary(_)),
        "record 3 must stay a distinguishable Summary"
    );
}

/// Test 13 (BD-0048): unknown claim_type ("Validated") rejected naming `claim_type`;
/// `"ValidatedScoped:Holdout"` and `null` (and other closed vocabulary values) accepted.
#[test]
fn log_rejects_unknown_claim_type() {
    let plan =
        serde_json::to_string(&sample_plan("BD-0056", vec![planned_cab("s1", true)])).unwrap();
    let sum = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0056", 1, 1, 0, 0, 0, None,
    )));

    for bad in [
        "Validated",
        "Reconciliation",
        "Reconciliation:",
        "Reconciliation:bad partner",
        "ValidatedScoped(Holdout)",
        "",
    ] {
        let mut c = sample_cab_step("s1");
        c.claim_type = Some(bad.to_owned());
        let report = validate_log_str(
            &plan,
            &to_jsonl(&[rec_val(&LogRecord::CabStep(c)), sum.clone()]),
        );
        eprintln!("[test13] bad claim_type `{bad}` -> {:?}", report.verdict);
        match report.verdict {
            ValidationVerdict::Invalid { first } => {
                assert_eq!(first.rule, "V1");
                assert_eq!(first.kind, ViolationKind::InvalidFieldValue);
                assert_eq!(
                    first.field.as_deref(),
                    Some("claim_type"),
                    "rejected claim_type must name `claim_type`"
                );
            }
            other => panic!("expected Invalid(InvalidFieldValue `claim_type`), got {other:?}"),
        }
    }

    for good in [
        Some("ValidatedScoped:Holdout"),
        Some("ValidatedScoped:Prospective"),
        Some("KnownAnswer"),
        Some("Parity"),
        Some("Performance"),
        Some("Reconciliation:Partner-01"),
        None,
    ] {
        let mut c = sample_cab_step("s1");
        c.claim_type = good.map(str::to_owned);
        let report = validate_log_str(
            &plan,
            &to_jsonl(&[rec_val(&LogRecord::CabStep(c)), sum.clone()]),
        );
        eprintln!("[test13] good claim_type {good:?} -> {:?}", report.verdict);
        assert_eq!(
            report.verdict,
            ValidationVerdict::Valid {
                met: true,
                unmet_required: Vec::new()
            }
        );
    }
}

/// Test 14 (BD-0048): fixture stub `frr-harness/fixtures/e2e/bin/frr` rejected in BD-0068
/// under V12; accepted in BD-0049 with `self_test: true` (and ineligible as criterion evidence).
#[test]
fn log_stub_outside_self_test_rejected() {
    let stub = "frr-harness/fixtures/e2e/bin/frr";
    let step = rec_val(&LogRecord::CabStep(sample_cab_step("s1")));

    // 14a. BD-0068 declaring fixture stub (self_test=false) -> rejected under V12.
    let mut bad_plan = sample_plan("BD-0068", vec![planned_cab("s1", true)]);
    bad_plan.frr_binary = Some(stub.to_owned());
    let sum_68 = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0068", 1, 1, 0, 0, 0, None,
    )));
    let rejected = validate_log_str(
        &serde_json::to_string(&bad_plan).unwrap(),
        &to_jsonl(&[step.clone(), sum_68.clone()]),
    );
    eprintln!(
        "[test14] BD-0068 stub self_test=false -> {:?}",
        rejected.verdict
    );
    match rejected.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V12");
            assert_eq!(first.kind, ViolationKind::StubOutsideSelfTest);
        }
        other => panic!("expected Invalid(StubOutsideSelfTest), got {other:?}"),
    }

    // 14b. BD-0068 setting self_test=true is STILL rejected under V12.
    bad_plan.self_test = true;
    let rejected_flag = validate_log_str(
        &serde_json::to_string(&bad_plan).unwrap(),
        &to_jsonl(&[step.clone(), sum_68]),
    );
    eprintln!(
        "[test14] BD-0068 stub self_test=true -> {:?}",
        rejected_flag.verdict
    );
    match rejected_flag.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V12");
            assert_eq!(first.kind, ViolationKind::StubOutsideSelfTest);
        }
        other => panic!("expected Invalid(StubOutsideSelfTest), got {other:?}"),
    }

    // 14c. BD-0049 declaring stub WITHOUT self_test=true -> rejected under V12.
    let mut bd49_no_flag = sample_plan("BD-0049", vec![planned_cab("s1", true)]);
    bd49_no_flag.frr_binary = Some(stub.to_owned());
    bd49_no_flag.self_test = false;
    let sum_49 = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0049", 1, 1, 0, 0, 0, None,
    )));
    let rejected_no_flag = validate_log_str(
        &serde_json::to_string(&bd49_no_flag).unwrap(),
        &to_jsonl(&[step.clone(), sum_49.clone()]),
    );
    eprintln!(
        "[test14] BD-0049 stub self_test=false -> {:?}",
        rejected_no_flag.verdict
    );
    match rejected_no_flag.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V12");
            assert_eq!(first.kind, ViolationKind::StubOutsideSelfTest);
        }
        other => panic!("expected Invalid(StubOutsideSelfTest), got {other:?}"),
    }

    // 14d. BD-0049 declaring stub WITH self_test=true -> validates, never counts as criterion evidence.
    bd49_no_flag.self_test = true;
    let allowed = validate_log_str(
        &serde_json::to_string(&bd49_no_flag).unwrap(),
        &to_jsonl(&[step, sum_49]),
    );
    eprintln!(
        "[test14] BD-0049 stub self_test=true -> {:?}",
        allowed.verdict
    );
    assert_eq!(
        allowed.verdict,
        ValidationVerdict::Valid {
            met: true,
            unmet_required: Vec::new()
        }
    );
    assert!(allowed.plan_self_test);
    assert!(!allowed.eligible_for_criterion_evidence("BD-0068"));
    assert!(!allowed.eligible_for_criterion_evidence("BD-0049"));
}

/// Rule V11 coverage: raw secret argument declared in plan.json is rejected if leaked in log.jsonl,
/// and the validator never echoes the raw secret back into its error message.
#[test]
fn log_rejects_secret_argument_value_v11() {
    let secret = "frr-bootstrap-secret-998877";
    let mut plan = sample_plan("BD-0056", vec![planned_cab("s1", true)]);
    plan.secret_values.push(secret.to_owned());
    let plan_json = serde_json::to_string(&plan).unwrap();
    let sum = rec_val(&LogRecord::Summary(sample_summary(
        "BD-0056", 1, 1, 0, 0, 0, None,
    )));

    // Clean run (argv_digest only) validates.
    let clean = validate_log_str(
        &plan_json,
        &to_jsonl(&[
            rec_val(&LogRecord::CabStep(sample_cab_step("s1"))),
            sum.clone(),
        ]),
    );
    assert_eq!(
        clean.verdict,
        ValidationVerdict::Valid {
            met: true,
            unmet_required: Vec::new()
        }
    );

    // Leaked raw secret inside a record string field fails under V11 without echoing the secret.
    let mut leaked = sample_cab_step("s1");
    leaked.reality = format!("leaked:{secret}");
    let bad = validate_log_str(
        &plan_json,
        &to_jsonl(&[rec_val(&LogRecord::CabStep(leaked)), sum]),
    );
    eprintln!("[v11] secret leak verdict -> {:?}", bad.verdict);
    match bad.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, "V11");
            assert_eq!(first.kind, ViolationKind::SecretLeak);
            assert!(
                !first.detail.contains(secret),
                "violation detail must not echo raw secret value"
            );
        }
        other => panic!("expected Invalid(SecretLeak), got {other:?}"),
    }
}

/// Acceptance criterion 1: JSON Schemas (`e2e_log.schema.json`, `e2e_plan.schema.json`) and Rust
/// serde types for all five record variants and Plan agree in a round-trip check.
#[test]
fn schema_and_rust_types_agree_round_trip() {
    let log_schema: Value =
        serde_json::from_str(E2E_LOG_SCHEMA_JSON).expect("parse e2e_log.schema.json");
    let plan_schema: Value =
        serde_json::from_str(E2E_PLAN_SCHEMA_JSON).expect("parse e2e_plan.schema.json");
    assert_eq!(
        log_schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert_eq!(
        plan_schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );

    let defs = log_schema["$defs"].as_object().expect("$defs object");

    // 1. Required key sets in JSON Schema match Rust validator constants 1-for-1.
    let expected_required: [(&str, &[&str]); 5] = [
        ("cab_step", &CAB_STEP_REQUIRED_FIELDS),
        ("artifact_step", &ARTIFACT_STEP_REQUIRED_FIELDS),
        ("runner_fault", &RUNNER_FAULT_REQUIRED_FIELDS),
        ("summary", &SUMMARY_REQUIRED_FIELDS),
        ("interruption", &INTERRUPTION_REQUIRED_FIELDS),
    ];
    for (variant, rust_fields) in expected_required {
        let schema_req: BTreeSet<&str> = defs[variant]["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let rust_req: BTreeSet<&str> = rust_fields.iter().copied().collect();
        assert_eq!(
            schema_req, rust_req,
            "schema required fields drifted from Rust validator for `{variant}`"
        );
    }

    // 2. Enumerated vocabularies agree between schema and Rust.
    let schema_fixed_claims: BTreeSet<&str> = defs["claim_type"]["oneOf"][1]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let rust_fixed_claims: BTreeSet<&str> = FIXED_CLAIM_TYPES.iter().copied().collect();
    assert_eq!(schema_fixed_claims, rust_fixed_claims);

    // 3. Round-trip every LogRecord variant and verify serialized keys are declared in schema.
    let mut cab = sample_cab_step("s_cab");
    cab.anchor_before = Some("rev:1".to_owned());
    cab.anchor_after = Some("rev:2".to_owned());
    cab.receipt_refs = Some(vec!["rcpt:1".to_owned()]);

    let art = sample_artifact_step("s_art", "out.json", b3("out"));
    let fault = sample_runner_fault("s_fault", FaultPhase::Output);
    let mut sum = sample_summary("BD-0048", 3, 2, 1, 0, 0, Some("s_fault"));
    sum.faults = Some(1);
    sum.replay_refs.push(ReplayRef {
        receipt_id: "replay:1".to_owned(),
        projection_kind: ProjectionKind::FullTrace,
        digest: b3("trace"),
        compared_against_kind: Some(ProjectionKind::FullTrace),
        compared_against_digest: Some(b3("trace")),
    });
    let intr = sample_interruption(Some("s_fault"));

    let samples = [
        LogRecord::CabStep(cab),
        LogRecord::ArtifactStep(art),
        LogRecord::RunnerFault(fault),
        LogRecord::Summary(sum),
        LogRecord::Interruption(intr),
    ];

    for sample in &samples {
        let json_val = serde_json::to_value(sample).expect("serialize LogRecord");
        let roundtripped: LogRecord =
            serde_json::from_value(json_val.clone()).expect("deserialize LogRecord");
        assert_eq!(
            &roundtripped,
            sample,
            "round-trip drifted for {}",
            sample.tag()
        );

        let tag = sample.tag();
        let props = defs[tag]["properties"].as_object().expect("properties");
        let obj = json_val.as_object().expect("record object");
        for key in obj.keys() {
            assert!(
                props.contains_key(key),
                "serialized key `{key}` on `{tag}` missing from e2e_log.schema.json"
            );
        }
        for &req in expected_required
            .iter()
            .find(|(name, _)| *name == tag)
            .unwrap()
            .1
        {
            assert!(
                obj.contains_key(req),
                "serialized `{tag}` omitted required key `{req}`"
            );
        }
        if tag == "artifact_step" {
            for &cab_only in &CAB_ONLY_FIELDS {
                assert_eq!(
                    obj.get(cab_only),
                    Some(&Value::Null),
                    "artifact_step must serialize Cab-only field `{cab_only}` as null"
                );
            }
        }
    }

    // 4. Round-trip Plan against e2e_plan.schema.json.
    let plan = sample_plan(
        "BD-0049",
        vec![
            planned_cab("s1", true),
            planned_artifact("s2", "out.json", Some(b3("out")), true),
        ],
    );
    let plan_val = serde_json::to_value(&plan).unwrap();
    let plan_rt: Plan = serde_json::from_value(plan_val.clone()).unwrap();
    assert_eq!(plan_rt, plan);
    let plan_props = plan_schema["properties"].as_object().unwrap();
    for key in plan_val.as_object().unwrap().keys() {
        assert!(
            plan_props.contains_key(key),
            "Plan key `{key}` missing from e2e_plan.schema.json"
        );
    }
    let step_props = plan_schema["$defs"]["planned_step"]["properties"]
        .as_object()
        .unwrap();
    for step_val in plan_val["steps"].as_array().unwrap() {
        for key in step_val.as_object().unwrap().keys() {
            assert!(
                step_props.contains_key(key),
                "PlannedStep key `{key}` missing from e2e_plan.schema.json"
            );
        }
    }
    eprintln!(
        "[schema] verified JSON Schema <-> Rust serde agreement across all 5 record tags and Plan"
    );
}

/// CLI `frr-harness validate-log <run_dir>` and `--help` contract (never emits exit code 1).
#[test]
fn cli_validate_log_and_help_contract() {
    let (help_code, help_out, help_err) = run_cli_args(&["--help".to_owned()]);
    assert_eq!(help_code, EXIT_VALID_MET);
    assert_eq!(help_out, CLI_HELP);
    assert!(help_err.is_empty());
    assert!(help_out.contains("validate-log <run_dir>"));

    let (usage_code, _, _) = run_cli_args(&["unknown-subcmd".to_owned()]);
    assert_eq!(usage_code, EXIT_USAGE);
    assert_ne!(usage_code, 1);

    // Valid + met run directory -> exit 0.
    let met_dir = temp_run_dir("cli-met");
    let plan = sample_plan("BD-0056", vec![planned_cab("s1", true)]);
    let log = to_jsonl(&[
        rec_val(&LogRecord::CabStep(sample_cab_step("s1"))),
        rec_val(&LogRecord::Summary(sample_summary(
            "BD-0056", 1, 1, 0, 0, 0, None,
        ))),
    ]);
    fs::write(
        met_dir.join("plan.json"),
        serde_json::to_string_pretty(&plan).unwrap(),
    )
    .unwrap();
    fs::write(met_dir.join("log.jsonl"), log).unwrap();

    let (code, stdout, stderr) = run_cli_args(&[
        "validate-log".to_owned(),
        met_dir.to_string_lossy().into_owned(),
    ]);
    eprintln!("[cli] met run -> exit {code}, stderr: {}", stderr.trim());
    assert_eq!(code, EXIT_VALID_MET);
    let parsed: Value = serde_json::from_str(&stdout).expect("CLI stdout is JSON");
    assert_eq!(parsed["verdict"]["verdict"], json!("Valid"));
    assert_eq!(parsed["verdict"]["met"], json!(true));

    // Unreadable run directory -> exit 3 (never 1).
    let missing_dir = met_dir.join("does_not_exist");
    let (miss_code, _, _) = run_cli_args(&[
        "validate-log".to_owned(),
        missing_dir.to_string_lossy().into_owned(),
    ]);
    assert_eq!(miss_code, EXIT_INVALID_OR_INCOMPLETE);
}
