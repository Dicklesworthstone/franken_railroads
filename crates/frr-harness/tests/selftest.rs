//! BD-0050 (`frr-rlt.4`): Harness self-test and log validator (plan §40.1, §40.2, §31.17 PO-CAB-10).
//!
//! Covers all seventeen required test cases plus the head-11/head-12 historical
//! position cut reused by BD-0070:
//! 1. `selftest_examples_green` (PO-CAB-10)
//! 2. `selftest_malformed_logs_rejected` (all 8 BD-0048 negative log cases through BD-0049 runner)
//! 3. `admission_wrong_scope_receipt` (kills `mut-exit-scope-ignore`)
//! 4. `admission_claim_without_receipt`
//! 5. `admission_optional_notrun`
//! 6. `admission_mandatory_fail_no_fallback` (kills `mut-exit-notrun-as-met`)
//! 7. `admission_mandatory_fail_with_fallback`
//! 8. `rule9_promotion_scope_mismatch`
//! 9. `r3_unavailable_panel`
//! 10. `r3_underpowered_cohort`
//! 11. `r3_wrong_producer_build`
//! 12. `r3_exit_vs_claim_outcomes`
//! 13. `join_different_run_roots_fail` (kills `mut-exit-join-ignore-run-root`)
//! 14. `join_same_run_control_pass`
//! 15. `join_registered_independent_conjunction_pass`
//! 16. `recon_other_partner`, `recon_wrong_agreement_revision`, `recon_intent_only`, `recon_bound_control`
//! 17. `recon_synthetic_copy_kind`
//! + `selftest_head11_vs_head12_positions` (historical cut for BD-0070 reuse)

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use frr_harness::e2elog::{
    Digest, Plan, PlannedStep, PlannedStepKind, ProjectionKind, ReplayRef, ValidationVerdict,
    ViolationKind, validate_run_dir,
};
use frr_harness::exit::{
    ExitEvalReport, ExitVerdict, MissingItem, ScopeAxis, Verdict, evaluate_milestone,
    evaluate_milestone_at,
};
use frr_harness::runner::{
    EXIT_FAULT, EXIT_OK, PlanSpec, check_fixture_manifest, finish_run, init_plan,
    run_artifact_step, run_cab_step,
};
use serde::Deserialize;
use serde_json::{Value, json};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .canonicalize()
        .expect("canonicalize repo root")
}

fn scratch(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("bd0050_selftest")
        .join(format!("{label}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).expect("create selftest scratch dir");
    dir
}

fn copy_tree(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("mkdir dst");
    for entry in fs::read_dir(src).expect("read_dir src") {
        let p = entry.expect("dir entry").path();
        let name = p.file_name().expect("file_name");
        if name == ".DS_Store" {
            continue;
        }
        let target = dst.join(name);
        if p.is_dir() {
            copy_tree(&p, &target);
        } else {
            fs::copy(&p, &target).expect("copy fixture file");
        }
    }
}

fn sha256_str(bytes: &[u8]) -> String {
    Digest::sha256_bytes(bytes).as_str().to_owned()
}

fn canonical_json_bytes(val: &Value) -> Vec<u8> {
    let mut s = serde_json::to_string_pretty(val).expect("serialize canonical JSON");
    s.push('\n');
    s.into_bytes()
}

/// Stage a scratch copy of `fixtures/selftest/ledger/` containing only the
/// requested use file(s) under `uses/selftest/` so each test isolates its own
/// milestone verdict and mutant activation footprint.
fn stage_selftest_ledger(label: &str, use_files: &[&str]) -> PathBuf {
    let root = repo_root().join("fixtures/selftest/ledger");
    let dst = scratch(label);
    fs::copy(root.join("_index.jsonl"), dst.join("_index.jsonl")).expect("copy _index.jsonl");
    for sub in ["gate_keys", "gates", "receipts"] {
        copy_tree(&root.join(sub), &dst.join(sub));
    }
    let uses_dst = dst.join("uses/selftest");
    fs::create_dir_all(&uses_dst).expect("mkdir uses/selftest");
    for uf in use_files {
        fs::copy(root.join("uses/selftest").join(uf), uses_dst.join(uf))
            .unwrap_or_else(|e| panic!("copy use `{uf}`: {e}"));
    }
    dst
}

fn eval_single_use(label: &str, use_file: &str) -> ExitEvalReport {
    let dir = stage_selftest_ledger(label, &[use_file]);
    let rep = evaluate_milestone("selftest", &dir, None)
        .unwrap_or_else(|e| panic!("{label}: evaluate_milestone failed: {e}"));
    assert_eq!(rep.uses.len(), 1, "{label}: expected 1 evaluated use");
    assert!(
        rep.uses[0].receipt_defects.is_empty(),
        "{label}: unexpected receipt defects: {:?}",
        rep.uses[0].receipt_defects
    );
    rep
}

#[derive(Debug, Deserialize)]
struct GoldensFile {
    fixture_ledger_sha256: String,
    examples: BTreeMap<String, String>,
    selftest_decision_set_sha256: String,
}

fn load_goldens() -> GoldensFile {
    let path = repo_root().join("fixtures/selftest/examples/goldens.json");
    let raw = fs::read_to_string(&path).expect("read fixtures/selftest/examples/goldens.json");
    serde_json::from_str(&raw).expect("parse goldens.json")
}

fn dir_sha256(root: &Path) -> String {
    fn walk(base: &Path, cur: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in fs::read_dir(cur).expect("read_dir") {
            let p = e.expect("entry").path();
            if p.file_name().is_some_and(|n| n == ".DS_Store") {
                continue;
            }
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, fs::read(&p).expect("read file"));
            }
        }
    }
    let mut entries = BTreeMap::new();
    walk(root, root, &mut entries);
    let mut buf = Vec::new();
    for (rel, data) in entries {
        buf.extend_from_slice(rel.as_bytes());
        buf.push(0);
        buf.extend_from_slice(&(data.len() as u64).to_be_bytes());
        buf.extend_from_slice(&data);
    }
    sha256_str(&buf)
}

fn check_example_golden(name: &str, actual: &str, expected: &str) -> Result<(), String> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!(
            "example `{name}` digest `{actual}` != golden `{expected}`"
        ))
    }
}

/// Test 1 (PO-CAB-10): every harness example (`e2e/_template.sh`, runner CLI,
/// validator CLI, exit-evaluator CLI) runs as a controlled fixture command and
/// matches its committed golden digest; a planted stale golden fails.
#[test]
fn selftest_examples_green() {
    let repo = repo_root();
    let goldens = load_goldens();

    // Verify fixture ledger digest itself first.
    let ledger_sha = dir_sha256(&repo.join("fixtures/selftest/ledger"));
    assert_eq!(
        ledger_sha, goldens.fixture_ledger_sha256,
        "committed fixtures/selftest/ledger digest drifted"
    );

    // 1a. `e2e/_template.sh` controlled fixture run.
    let tpl_path = repo.join("e2e/_template.sh");
    let syntax = Command::new("bash")
        .args(["-n"])
        .arg(&tpl_path)
        .output()
        .expect("bash -n e2e/_template.sh");
    assert!(
        syntax.status.success(),
        "e2e/_template.sh syntax check failed: {}",
        String::from_utf8_lossy(&syntax.stderr)
    );
    let tpl_text = fs::read_to_string(&tpl_path).expect("read e2e/_template.sh");
    let j0 = tpl_text.find("<<'JSON'\n").expect("template JSON start") + "<<'JSON'\n".len();
    let j1 = tpl_text[j0..].find("\nJSON").expect("template JSON end") + j0;
    let tpl_spec_val: Value = serde_json::from_str(&tpl_text[j0..j1]).expect("parse template spec");
    let tpl_steps: Vec<PlannedStep> =
        serde_json::from_value(tpl_spec_val["steps"].clone()).expect("parse template steps");
    let tpl_step_names: Vec<String> = tpl_steps.iter().map(|s| s.step.clone()).collect();

    let tpl_run = scratch("ex-template");
    let stub_frr = repo.join("crates/frr-harness/fixtures/e2e/bin/frr");
    let spec = PlanSpec {
        run_id: Some("tpl-01".into()),
        script: Some("template_example".into()),
        bead: "BD-0050".into(),
        self_test: true,
        frr_binary: Some("crates/frr-harness/fixtures/e2e/bin/frr".into()),
        secret_values: Vec::new(),
        byte_budget: None,
        summary_reserve_bytes: None,
        interruption_reserve_bytes: None,
        plant: None,
        reruns: None,
        breakdown: None,
        steps: tpl_steps,
    };
    assert_eq!(
        init_plan(&tpl_run, spec, None, None).exit_code,
        EXIT_OK,
        "template init_plan"
    );
    let stub_s = stub_frr.to_string_lossy().into_owned();
    assert_eq!(
        run_cab_step(
            &tpl_run,
            "cab_happy_path",
            &[stub_s.clone(), "flags".into()]
        )
        .exit_code,
        EXIT_OK
    );
    assert_eq!(
        run_cab_step(
            &tpl_run,
            "cab_expected_refusal",
            &[stub_s, "check-refusal".into()]
        )
        .exit_code,
        EXIT_OK
    );
    let src_art = scratch("ex-template-art").join("ok.json");
    fs::write(&src_art, "{\"status\":\"ok\"}\n").expect("write ok.json");
    assert_eq!(
        run_artifact_step(
            &tpl_run,
            "artifact_check",
            "report.json",
            "status == \"ok\" && child_exit == 0",
            &[
                "cp".into(),
                src_art.to_string_lossy().into_owned(),
                tpl_run.join("report.json").to_string_lossy().into_owned(),
            ],
        )
        .exit_code,
        EXIT_OK
    );
    assert_eq!(finish_run(&tpl_run).exit_code, EXIT_OK);
    let vrep = validate_run_dir(&tpl_run);
    let vjson = serde_json::to_value(&vrep).expect("serialize ValidationReport");
    let mut recs: BTreeMap<String, Value> = BTreeMap::new();
    for r in vjson["records"].as_array().expect("records array") {
        let key = r
            .get("step")
            .and_then(Value::as_str)
            .unwrap_or_else(|| r["tag"].as_str().unwrap())
            .to_owned();
        recs.insert(key, r.clone());
    }
    let tpl_summary = json!({
        "artifact_verdict": recs["artifact_check"]["verdict"],
        "cab_happy_flags": recs["cab_happy_path"]["flags"],
        "cab_happy_verdict": recs["cab_happy_path"]["verdict"],
        "cab_refusal_code": recs["cab_expected_refusal"]["refusal_code"],
        "cab_refusal_exit": recs["cab_expected_refusal"]["exit_code"],
        "cab_refusal_verdict": recs["cab_expected_refusal"]["verdict"],
        "denominator": recs["summary"]["denominator"],
        "passed": recs["summary"]["passed"],
        "template_steps": tpl_step_names,
        "validator_met": vjson["verdict"]["met"],
        "validator_verdict": vjson["verdict"]["verdict"],
    });
    let tpl_digest = sha256_str(&canonical_json_bytes(&tpl_summary));
    check_example_golden(
        "example_template",
        &tpl_digest,
        &goldens.examples["example_template"],
    )
    .expect("example_template matches golden");

    // 1b. Runner example: `e2e --help` + `e2e check-manifest`.
    let (h_code, h_out, _) = frr_harness::runner::run_cli_args(&["--help".into()]);
    assert_eq!(h_code, EXIT_OK);
    let cm_out = scratch("ex-runner").join("check_manifest.json");
    let cm_res = check_fixture_manifest(
        &repo.join("crates/frr-harness/fixtures/e2e/manifest.json"),
        &cm_out,
    );
    assert_eq!(cm_res.exit_code, EXIT_OK);
    let cm_val: Value =
        serde_json::from_str(&fs::read_to_string(&cm_out).unwrap()).expect("parse manifest report");
    let runner_summary = json!({
        "all_matched": cm_val["all_matched"],
        "checked_count": cm_val["checked_count"],
        "entries": cm_val["entries"],
        "help_sha256": sha256_str(h_out.as_bytes()),
        "manifest": "crates/frr-harness/fixtures/e2e/manifest.json",
        "mismatches": cm_val["mismatches"],
    });
    let runner_digest = sha256_str(&canonical_json_bytes(&runner_summary));
    check_example_golden(
        "example_runner",
        &runner_digest,
        &goldens.examples["example_runner"],
    )
    .expect("example_runner matches golden");

    // 1c. Validator CLI example: `--help` + `validate-log fixtures/selftest/examples/valid_run`.
    let (vh_code, vh_out, _) = frr_harness::e2elog::run_cli_args(&["--help".into()]);
    assert_eq!(vh_code, EXIT_OK);
    let valid_run_dir = repo.join("fixtures/selftest/examples/valid_run");
    let (v_code, v_out, _) = frr_harness::e2elog::run_cli_args(&[
        "validate-log".into(),
        valid_run_dir.to_string_lossy().into_owned(),
    ]);
    assert_eq!(v_code, EXIT_OK);
    let v_val: Value = serde_json::from_str(&v_out).expect("parse validate-log stdout");
    let val_summary = json!({
        "exit_code": v_val["exit_code"],
        "help_sha256": sha256_str(vh_out.as_bytes()),
        "plan_bead": v_val["plan_bead"],
        "record_count": v_val["records"].as_array().unwrap().len(),
        "verdict": v_val["verdict"],
    });
    let val_digest = sha256_str(&canonical_json_bytes(&val_summary));
    check_example_golden(
        "example_validator",
        &val_digest,
        &goldens.examples["example_validator"],
    )
    .expect("example_validator matches golden");

    // 1d. Exit-evaluator CLI example: `exit-eval --help` + `exit-eval M0-fixture`.
    let (eh_code, eh_out, _) = frr_harness::exit::run_cli_args(&["--help".into()]);
    assert_eq!(eh_code, EXIT_OK);
    let m0_scratch = scratch("ex-exit-eval").join("m0_fixture");
    copy_tree(&repo.join("fixtures/exit_eval/m0_fixture"), &m0_scratch);
    let m0_rep_path = m0_scratch.join("m0_report.json");
    let (e_code, _, _) = frr_harness::exit::run_cli_args(&[
        "M0-fixture".into(),
        "--ledger".into(),
        m0_scratch.to_string_lossy().into_owned(),
        "--report".into(),
        m0_rep_path.to_string_lossy().into_owned(),
    ]);
    assert_eq!(e_code, EXIT_OK);
    let m0_bytes = fs::read(&m0_rep_path).expect("read m0_report.json");
    let m0_val: Value = serde_json::from_slice(&m0_bytes).expect("parse m0_report.json");
    let ex_summary = json!({
        "help_sha256": sha256_str(eh_out.as_bytes()),
        "milestone": m0_val["milestone"],
        "position": m0_val["position"],
        "report_sha256": sha256_str(&m0_bytes),
        "use_count": m0_val["uses"].as_array().unwrap().len(),
        "verdict": m0_val["verdict"],
    });
    let ex_digest = sha256_str(&canonical_json_bytes(&ex_summary));
    check_example_golden(
        "example_exit_eval",
        &ex_digest,
        &goldens.examples["example_exit_eval"],
    )
    .expect("example_exit_eval matches golden");

    // Planted negative control: a stale golden MUST fail detection.
    let stale_golden = "sha256:000000000000000000000000000000000000000000000000000000000000dead";
    let stale_err = check_example_golden("example_template", &tpl_digest, stale_golden)
        .expect_err("stale golden must fail");
    assert!(
        stale_err.contains("example_template") && stale_err.contains(stale_golden),
        "stale golden error must name example and expected digest: {stale_err}"
    );
    assert!(
        !goldens.selftest_decision_set_sha256.is_empty(),
        "decision-set golden must be populated"
    );
    eprintln!(
        "selftest_examples_green: all 4 harness examples matched committed goldens; stale golden rejected"
    );
}

fn planned_art_step(step: &str, obj: &str) -> PlannedStep {
    PlannedStep {
        step: step.into(),
        kind: Some(PlannedStepKind::ArtifactStep),
        required: true,
        stateful: false,
        object: Some(obj.into()),
        expected_digest: None,
        predicate: Some("ok == true".into()),
        expected_exit: None,
        expected_refusal: None,
        binary: None,
        command: None,
        fixture_id: None,
        record: Vec::new(),
    }
}

fn build_runner_art_run(label: &str, steps: Vec<PlannedStep>) -> PathBuf {
    let dir = scratch(label);
    let spec = PlanSpec {
        run_id: Some(format!("run-{label}")),
        script: Some("selftest_malformed".into()),
        bead: "BD-0050".into(),
        self_test: false,
        frr_binary: None,
        secret_values: Vec::new(),
        byte_budget: None,
        summary_reserve_bytes: None,
        interruption_reserve_bytes: None,
        plant: None,
        reruns: None,
        breakdown: None,
        steps: steps.clone(),
    };
    assert_eq!(init_plan(&dir, spec, None, None).exit_code, EXIT_OK);
    for st in &steps {
        let obj = st.object.as_deref().unwrap_or("out.json");
        fs::write(dir.join(obj), "{\"ok\":true}\n").expect("write artifact");
        assert_eq!(
            run_artifact_step(&dir, &st.step, obj, "ok == true", &[]).exit_code,
            EXIT_OK
        );
    }
    assert_eq!(finish_run(&dir).exit_code, EXIT_OK);
    dir
}

fn read_jsonl(dir: &Path) -> Vec<Value> {
    fs::read_to_string(dir.join("log.jsonl"))
        .expect("read log.jsonl")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("parse jsonl"))
        .collect()
}

fn write_jsonl(dir: &Path, recs: &[Value]) {
    let body: String = recs
        .iter()
        .map(|r| format!("{}\n", serde_json::to_string(r).unwrap()))
        .collect();
    fs::write(dir.join("log.jsonl"), body).expect("write log.jsonl");
}

fn assert_invalid(dir: &Path, case: &str, expected_rule: &str, expected_kind: ViolationKind) {
    let rep = validate_run_dir(dir);
    eprintln!("malformed case `{case}` -> {:?}", rep.verdict);
    match &rep.verdict {
        ValidationVerdict::Invalid { first } => {
            assert_eq!(first.rule, expected_rule, "{case}: wrong rule ({first})");
            assert_eq!(first.kind, expected_kind, "{case}: wrong kind ({first})");
            assert_eq!(rep.exit_code, EXIT_FAULT, "{case}: expected CV-4 exit 3");
        }
        other => {
            panic!("{case}: expected Invalid({expected_rule}/{expected_kind:?}), got {other:?}")
        }
    }
}

/// Test 2: the entire BD-0048 negative log set driven through BD-0049's runner
/// (missing field per tag, zero-step success, duplicated summary, omitted
/// required step, bad digest, inconsistent totals, exit code 1, sampled-vs-full
/// digest) -> each `Invalid` with its exact named violation.
#[test]
fn selftest_malformed_logs_rejected() {
    let repo = repo_root();
    let stub_frr = repo
        .join("crates/frr-harness/fixtures/e2e/bin/frr")
        .to_string_lossy()
        .into_owned();

    // 1. Missing field per tag (all 5 record tags: cab_step, artifact_step, runner_fault, summary, interruption).
    {
        // cab_step missing `flags`
        let d = scratch("mal-1-cab");
        let spec = PlanSpec {
            run_id: Some("r-cab".into()),
            script: Some("s".into()),
            bead: "BD-0050".into(),
            self_test: true,
            frr_binary: Some("crates/frr-harness/fixtures/e2e/bin/frr".into()),
            secret_values: Vec::new(),
            byte_budget: None,
            summary_reserve_bytes: None,
            interruption_reserve_bytes: None,
            plant: None,
            reruns: None,
            breakdown: None,
            steps: vec![PlannedStep {
                step: "s1".into(),
                kind: Some(PlannedStepKind::CabStep),
                required: true,
                stateful: false,
                object: None,
                expected_digest: None,
                predicate: Some("ok == true".into()),
                expected_exit: Some(0),
                expected_refusal: None,
                binary: None,
                command: None,
                fixture_id: None,
                record: Vec::new(),
            }],
        };
        assert_eq!(init_plan(&d, spec, None, None).exit_code, EXIT_OK);
        assert_eq!(
            run_cab_step(&d, "s1", &[stub_frr.clone(), "flags".into()]).exit_code,
            EXIT_OK
        );
        assert_eq!(finish_run(&d).exit_code, EXIT_OK);
        let mut recs = read_jsonl(&d);
        recs[0].as_object_mut().unwrap().remove("flags");
        write_jsonl(&d, &recs);
        assert_invalid(
            &d,
            "missing_field(cab_step)",
            "V1",
            ViolationKind::MissingField,
        );

        // artifact_step missing `object`
        let d = build_runner_art_run("mal-1-art", vec![planned_art_step("s1", "a.json")]);
        let mut recs = read_jsonl(&d);
        recs[0].as_object_mut().unwrap().remove("object");
        write_jsonl(&d, &recs);
        assert_invalid(
            &d,
            "missing_field(artifact_step)",
            "V1",
            ViolationKind::MissingField,
        );

        // runner_fault missing `phase`
        let d = scratch("mal-1-fault");
        let spec = PlanSpec {
            run_id: Some("r-flt".into()),
            script: Some("s".into()),
            bead: "BD-0050".into(),
            self_test: false,
            frr_binary: None,
            secret_values: Vec::new(),
            byte_budget: None,
            summary_reserve_bytes: None,
            interruption_reserve_bytes: None,
            plant: None,
            reruns: None,
            breakdown: None,
            steps: vec![planned_art_step("s1", "missing.json")],
        };
        assert_eq!(init_plan(&d, spec, None, None).exit_code, EXIT_OK);
        assert_eq!(
            run_artifact_step(&d, "s1", "missing.json", "ok == true", &[]).exit_code,
            EXIT_FAULT
        );
        let mut recs = read_jsonl(&d);
        recs[0].as_object_mut().unwrap().remove("phase");
        write_jsonl(&d, &recs);
        assert_invalid(
            &d,
            "missing_field(runner_fault)",
            "V1",
            ViolationKind::MissingField,
        );

        // summary missing `replay_refs`
        let d = build_runner_art_run("mal-1-sum", vec![planned_art_step("s1", "a.json")]);
        let mut recs = read_jsonl(&d);
        recs.last_mut()
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove("replay_refs");
        write_jsonl(&d, &recs);
        assert_invalid(
            &d,
            "missing_field(summary)",
            "V1",
            ViolationKind::MissingField,
        );

        // interruption missing `cause`
        let d = scratch("mal-1-intr");
        let spec = PlanSpec {
            run_id: Some("r-intr".into()),
            script: Some("s".into()),
            bead: "BD-0050".into(),
            self_test: false,
            frr_binary: None,
            secret_values: Vec::new(),
            byte_budget: None,
            summary_reserve_bytes: None,
            interruption_reserve_bytes: None,
            plant: None,
            reruns: None,
            breakdown: None,
            steps: vec![planned_art_step("s1", "a.json")],
        };
        assert_eq!(init_plan(&d, spec, None, None).exit_code, EXIT_OK);
        assert_eq!(
            frr_harness::runner::record_interruption(&d, "SIGTERM", Some("s1"), Some("SIGTERM"))
                .exit_code,
            EXIT_FAULT
        );
        let mut recs = read_jsonl(&d);
        recs[0].as_object_mut().unwrap().remove("cause");
        write_jsonl(&d, &recs);
        assert_invalid(
            &d,
            "missing_field(interruption)",
            "V1",
            ViolationKind::MissingField,
        );
    }

    // 2. Zero-step success (runner rejects zero-step plan; validator also rejects zero-step summary).
    {
        let d = build_runner_art_run("mal-2-zero", vec![planned_art_step("s1", "a.json")]);
        let mut plan: Plan =
            serde_json::from_str(&fs::read_to_string(d.join("plan.json")).unwrap()).unwrap();
        plan.steps.clear();
        fs::write(
            d.join("plan.json"),
            serde_json::to_string_pretty(&plan).unwrap(),
        )
        .unwrap();
        let mut recs = read_jsonl(&d);
        let mut sum = recs.pop().unwrap();
        sum["denominator"] = json!(0);
        sum["passed"] = json!(0);
        write_jsonl(&d, &[sum]);
        assert_invalid(&d, "zero_step_success", "V5", ViolationKind::ZeroSteps);
    }

    // 3. Duplicated summary.
    {
        let d = build_runner_art_run("mal-3-dupsum", vec![planned_art_step("s1", "a.json")]);
        let mut recs = read_jsonl(&d);
        let dup = recs.last().unwrap().clone();
        recs.push(dup);
        write_jsonl(&d, &recs);
        assert_invalid(&d, "duplicated_summary", "V3", ViolationKind::SummaryCount);
    }

    // 4. Omitted required step.
    {
        let d = build_runner_art_run(
            "mal-4-omit",
            vec![
                planned_art_step("s1", "a.json"),
                planned_art_step("s2", "b.json"),
            ],
        );
        let mut recs = read_jsonl(&d);
        recs.remove(1); // drop s2
        write_jsonl(&d, &recs);
        assert_invalid(
            &d,
            "omitted_required_step",
            "V2",
            ViolationKind::MissingStep,
        );
    }

    // 5. Bad digest.
    {
        let d = build_runner_art_run("mal-5-baddig", vec![planned_art_step("s1", "a.json")]);
        let mut recs = read_jsonl(&d);
        recs[0]["digest"] = json!("md5:not-a-registered-digest");
        write_jsonl(&d, &recs);
        assert_invalid(&d, "bad_digest", "V6", ViolationKind::Digest);
    }

    // 6. Inconsistent totals.
    {
        let d = build_runner_art_run("mal-6-totals", vec![planned_art_step("s1", "a.json")]);
        let mut recs = read_jsonl(&d);
        recs.last_mut().unwrap()["passed"] = json!(0);
        write_jsonl(&d, &recs);
        assert_invalid(&d, "inconsistent_totals", "V4", ViolationKind::Totals);
    }

    // 7. Exit code 1 driven end-to-end through the runner (`frr exit-one`).
    {
        let d = scratch("mal-7-exit1");
        let spec = PlanSpec {
            run_id: Some("r-exit1".into()),
            script: Some("s".into()),
            bead: "BD-0050".into(),
            self_test: true,
            frr_binary: Some("crates/frr-harness/fixtures/e2e/bin/frr".into()),
            secret_values: Vec::new(),
            byte_budget: None,
            summary_reserve_bytes: None,
            interruption_reserve_bytes: None,
            plant: None,
            reruns: None,
            breakdown: None,
            steps: vec![PlannedStep {
                step: "cab_exit1".into(),
                kind: Some(PlannedStepKind::CabStep),
                required: true,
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
            }],
        };
        assert_eq!(init_plan(&d, spec, None, None).exit_code, EXIT_OK);
        assert_eq!(
            run_cab_step(&d, "cab_exit1", &[stub_frr, "exit-one".into()]).exit_code,
            EXIT_FAULT
        );
        assert_eq!(finish_run(&d).exit_code, EXIT_FAULT);
        assert_invalid(&d, "exit_code_one", "V8", ViolationKind::CabExitCodeOne);
    }

    // 8. Sampled-vs-full digest comparison mismatch (V10).
    {
        let d = build_runner_art_run("mal-8-proj", vec![planned_art_step("s1", "a.json")]);
        let mut recs = read_jsonl(&d);
        let bad_ref = ReplayRef {
            receipt_id: "rec-01".into(),
            projection_kind: ProjectionKind::SampledProjection,
            digest: Digest::blake3_bytes(b"sampled").as_str().to_owned(),
            compared_against_kind: Some(ProjectionKind::FullTrace),
            compared_against_digest: Some(Digest::blake3_bytes(b"full").as_str().to_owned()),
        };
        recs.last_mut().unwrap()["replay_refs"] = json!([bad_ref]);
        write_jsonl(&d, &recs);
        assert_invalid(
            &d,
            "sampled_vs_full_digest",
            "V10",
            ViolationKind::ProjectionMismatch,
        );
    }
}

/// Test 3 (kills `mut-exit-scope-ignore`): passing receipt from wrong
/// `Jurisdiction` fails admission; predicate names the scope axis and eligible scope.
#[test]
fn admission_wrong_scope_receipt() {
    let rep = eval_single_use("case-03", "03-wrong-scope.md");
    eprintln!("admission_wrong_scope_receipt: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(
        !rep.uses[0].met,
        "wrong Jurisdiction receipt must not meet use"
    );
    let unsat = rep.uses[0]
        .unsatisfied
        .as_ref()
        .expect("unsatisfied predicate");
    assert!(
        unsat
            .missing
            .contains(&MissingItem::Scope(ScopeAxis::Jurisdiction)),
        "predicate must name ScopeAxis::Jurisdiction, got {:?}",
        unsat.missing
    );
    assert!(
        unsat
            .would_meet
            .iter()
            .any(|s| s.contains("Jurisdiction") && s.contains("US")),
        "would_meet must name eligible Jurisdiction=US, got {:?}",
        unsat.would_meet
    );
}

/// Test 4: typed claim with no `CheckReceiptRef` fails admission; predicate
/// names the missing receipt check key.
#[test]
fn admission_claim_without_receipt() {
    let rep = eval_single_use("case-04", "04-claim-no-receipt.md");
    eprintln!("admission_claim_without_receipt: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
    assert!(rep.uses[0].decision.selected.is_empty());
    let unsat = rep.uses[0]
        .unsatisfied
        .as_ref()
        .expect("unsatisfied predicate");
    assert!(
        unsat
            .missing
            .iter()
            .any(|m| matches!(m, MissingItem::CheckKey(k) if k.as_str() == "claim-check")),
        "predicate must name missing check key `claim-check`, got {:?}",
        unsat.missing
    );
    assert!(
        unsat.would_meet.iter().any(|s| s.contains("claim-check")),
        "would_meet must name unblocking receipt"
    );
}

/// Test 5: optional use `NotRun { cause }` leaves claim unopened, milestone
/// delivery unaffected (`ExitVerdict::Met`), and explains the optional state.
#[test]
fn admission_optional_notrun() {
    let rep = eval_single_use("case-05", "05-optional-notrun.md");
    eprintln!("admission_optional_notrun: {rep:?}");
    assert_eq!(
        rep.verdict,
        ExitVerdict::Met,
        "optional NotRun must not block milestone delivery"
    );
    assert!(!rep.uses[0].met, "optional NotRun must not open claim");
    assert!(
        matches!(&rep.uses[0].decision.verdict, Verdict::NotRun { cause } if cause.contains("optional")),
        "verdict must preserve NotRun cause: {:?}",
        rep.uses[0].decision.verdict
    );
    let unsat = rep.uses[0]
        .unsatisfied
        .as_ref()
        .expect("unsatisfied predicate explaining why claim is unopened");
    assert!(!unsat.would_meet.is_empty());
}

/// Test 6 (kills `mut-exit-notrun-as-met`): mandatory `Fail` without fallback
/// AND mandatory `NotRun` without fallback both leave use unmet, block milestone
/// exit, and name the failing/missing check in the doctor predicate.
#[test]
fn admission_mandatory_fail_no_fallback() {
    let dir = stage_selftest_ledger(
        "case-06",
        &["06a-mandatory-fail-no-fb.md", "06b-mandatory-notrun.md"],
    );
    let rep = evaluate_milestone("selftest", &dir, None).expect("evaluate case-06");
    eprintln!("admission_mandatory_fail_no_fallback: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);

    let fail_u = rep
        .uses
        .iter()
        .find(|u| u.use_path.ends_with("06a-mandatory-fail-no-fb.md"))
        .unwrap();
    assert!(!fail_u.met, "mandatory Fail without fallback must be unmet");
    assert_eq!(fail_u.decision.verdict, Verdict::Fail);
    let u_fail = fail_u.unsatisfied.as_ref().unwrap();
    assert!(
        u_fail
            .missing
            .iter()
            .any(|m| matches!(m, MissingItem::CheckKey(k) if k.as_str() == "mfail-check")),
        "predicate must name failing check `mfail-check`: {:?}",
        u_fail.missing
    );

    let notrun_u = rep
        .uses
        .iter()
        .find(|u| u.use_path.ends_with("06b-mandatory-notrun.md"))
        .unwrap();
    assert!(
        !notrun_u.met,
        "mandatory missing NotRun must stay unmet (kills mut-exit-notrun-as-met)"
    );
    assert!(matches!(notrun_u.decision.verdict, Verdict::NotRun { .. }));
    let u_nr = notrun_u.unsatisfied.as_ref().unwrap();
    assert!(
        u_nr.missing
            .iter()
            .any(|m| matches!(m, MissingItem::CheckKey(k) if k.as_str() == "mnr-check"))
    );
}

/// Test 7: mandatory `Fail` with pre-registered `FallbackExercised` witness
/// satisfies delivery with an outcome distinct from both case 6 (`Fail` unmet)
/// and `Pass`.
#[test]
fn admission_mandatory_fail_with_fallback() {
    let rep = eval_single_use("case-07", "07-mandatory-fail-with-fb.md");
    eprintln!("admission_mandatory_fail_with_fallback: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Met);
    assert!(rep.uses[0].met);
    assert!(rep.uses[0].unsatisfied.is_none());
    assert_eq!(rep.uses[0].decision.selected.len(), 1);
    assert!(
        matches!(&rep.uses[0].decision.verdict, Verdict::FallbackExercised { fallback } if fallback.as_str() == "fb-st-07"),
        "expected FallbackExercised(fb-st-07), distinct from Pass: {:?}",
        rep.uses[0].decision.verdict
    );
}

/// Test 8 (rule 9): validly signed receipt with `PromotionScope.desk_or_role = Dispatch`
/// is refused for a `Treasury` use.
#[test]
fn rule9_promotion_scope_mismatch() {
    let rep = eval_single_use("case-08", "08-rule9-promo-mismatch.md");
    eprintln!("rule9_promotion_scope_mismatch: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
    let unsat = rep.uses[0].unsatisfied.as_ref().unwrap();
    assert!(unsat.missing.contains(&MissingItem::Scope(ScopeAxis::Role)));
    assert!(
        unsat
            .would_meet
            .iter()
            .any(|s| s.contains("PromotionScope.desk_or_role") && s.contains("Treasury")),
        "would_meet must name required PromotionScope.desk_or_role == Treasury: {:?}",
        unsat.would_meet
    );
}

/// Test 9 (Round 3 case 1): GATE-DEC-2 filed `NotRun { cause: "panel unavailable" }`
/// with delivered decision workpaper -> delivery consumer met, claim consumer unmet.
#[test]
fn r3_unavailable_panel() {
    let dir = stage_selftest_ledger(
        "case-09",
        &["09a-r3-panel-delivery.md", "09b-r3-panel-claim.md"],
    );
    let rep = evaluate_milestone("selftest", &dir, None).expect("evaluate case-09");
    eprintln!("r3_unavailable_panel: {rep:?}");
    let delivery = rep
        .uses
        .iter()
        .find(|u| u.use_path.ends_with("09a-r3-panel-delivery.md"))
        .unwrap();
    let claim = rep
        .uses
        .iter()
        .find(|u| u.use_path.ends_with("09b-r3-panel-claim.md"))
        .unwrap();
    assert!(
        delivery.met,
        "delivery consumer accepting NotRun disposition with workpaper must be met"
    );
    assert!(
        matches!(&delivery.decision.verdict, Verdict::NotRun { cause } if cause == "panel unavailable")
    );
    assert!(
        !claim.met,
        "claim-promotion consumer must refuse NotRun panel"
    );
    assert!(claim.unsatisfied.is_some());
}

/// Test 10 (Round 3 case 2): GATE-EPI-6 underpowered prospective cohort
/// (`n_rule.met = false`) -> descriptive use met, confirmatory use unmet.
#[test]
fn r3_underpowered_cohort() {
    let dir = stage_selftest_ledger(
        "case-10",
        &[
            "10a-r3-cohort-descriptive.md",
            "10b-r3-cohort-confirmatory.md",
        ],
    );
    let rep = evaluate_milestone("selftest", &dir, None).expect("evaluate case-10");
    eprintln!("r3_underpowered_cohort: {rep:?}");
    let desc = rep
        .uses
        .iter()
        .find(|u| u.use_path.ends_with("10a-r3-cohort-descriptive.md"))
        .unwrap();
    let conf = rep
        .uses
        .iter()
        .find(|u| u.use_path.ends_with("10b-r3-cohort-confirmatory.md"))
        .unwrap();
    assert!(desc.met, "descriptive use must accept enrolled forecasts");
    assert!(
        !conf.met,
        "confirmatory use must reject underpowered cohort"
    );
    let unsat = conf.unsatisfied.as_ref().unwrap();
    assert!(
        unsat
            .missing
            .iter()
            .any(|m| matches!(m, MissingItem::Disposition(s) if s.contains("n_rule.met"))),
        "predicate must cite n_rule.met power failure: {:?}",
        unsat.missing
    );
}

/// Test 11 (Round 3 case 3): valid scoped receipt from wrong producer `BuildDigest`
/// is ineligible for a build-bound check.
#[test]
fn r3_wrong_producer_build() {
    let rep = eval_single_use("case-11", "11-r3-wrong-build.md");
    eprintln!("r3_wrong_producer_build: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
    let unsat = rep.uses[0].unsatisfied.as_ref().unwrap();
    assert!(
        unsat.missing.iter().any(
            |m| matches!(m, MissingItem::Disposition(s) if s.contains("producer build mismatch"))
        ),
        "predicate must explain producer build mismatch: {:?}",
        unsat.missing
    );
}

#[derive(Debug, Deserialize)]
struct PinnedClaimFile {
    cases: Vec<PinnedClaimCase>,
}

#[derive(Debug, Deserialize)]
struct PinnedClaimCase {
    case: String,
    gate: String,
    exit_delivery_outcome: String,
    exit_delivery_explanation: String,
    claim_outcome: String,
    claim_eligible: bool,
    claim_explanation: String,
}

/// Test 12: for Round-3 cases 9–11, the exit-evaluator outcome differs from the
/// pinned claim-evaluator expected record (`fixtures/selftest/pinned_claim_outcomes.json`)
/// and both carry non-empty explanations (reused by BD-0070 on Gauge's pure port).
#[test]
fn r3_exit_vs_claim_outcomes() {
    let raw = fs::read_to_string(repo_root().join("fixtures/selftest/pinned_claim_outcomes.json"))
        .expect("read pinned_claim_outcomes.json");
    let pinned: PinnedClaimFile = serde_json::from_str(&raw).expect("parse pinned claims");
    assert_eq!(pinned.cases.len(), 3);

    let dir = stage_selftest_ledger(
        "case-12",
        &[
            "09a-r3-panel-delivery.md",
            "09b-r3-panel-claim.md",
            "10a-r3-cohort-descriptive.md",
            "10b-r3-cohort-confirmatory.md",
            "11-r3-wrong-build.md",
        ],
    );
    let rep = evaluate_milestone("selftest", &dir, None).expect("evaluate case-12");
    let by_name = |suffix: &str| {
        rep.uses
            .iter()
            .find(|u| u.use_path.ends_with(suffix))
            .unwrap()
    };

    for pc in &pinned.cases {
        assert_ne!(
            pc.exit_delivery_outcome, pc.claim_outcome,
            "{}: exit and claim outcomes must be distinct",
            pc.case
        );
        assert!(!pc.exit_delivery_explanation.trim().is_empty());
        assert!(!pc.claim_explanation.trim().is_empty());
        assert!(!pc.claim_eligible, "{}: claim must stay unopened", pc.case);

        match pc.case.as_str() {
            "r3_unavailable_panel" => {
                assert_eq!(pc.gate, "GATE-DEC-2");
                assert!(by_name("09a-r3-panel-delivery.md").met);
                assert!(!by_name("09b-r3-panel-claim.md").met);
            }
            "r3_underpowered_cohort" => {
                assert_eq!(pc.gate, "GATE-EPI-6");
                assert!(by_name("10a-r3-cohort-descriptive.md").met);
                assert!(!by_name("10b-r3-cohort-confirmatory.md").met);
            }
            "r3_wrong_producer_build" => {
                assert_eq!(pc.gate, "GATE-ST-BUILD");
                let u = by_name("11-r3-wrong-build.md");
                assert!(!u.met);
                assert!(u.unsatisfied.is_some());
            }
            other => panic!("unexpected pinned case `{other}`"),
        }
    }
    eprintln!(
        "r3_exit_vs_claim_outcomes: verified distinct explained outcomes for all 3 Round-3 cases"
    );
}

/// Test 13 (kills `mut-exit-join-ignore-run-root`): two passing Shortline-1
/// receipts with matching broad scope and different run roots fail the combined use.
#[test]
fn join_different_run_roots_fail() {
    let rep = eval_single_use("case-13", "13-join-diff-runs.md");
    eprintln!("join_different_run_roots_fail: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(
        !rep.uses[0].met,
        "different run roots must fail same-run join"
    );
    let unsat = rep.uses[0].unsatisfied.as_ref().unwrap();
    assert!(
        unsat
            .missing
            .iter()
            .any(|m| matches!(m, MissingItem::Relationship(s) if s.contains("run_root"))),
        "predicate must cite missing run_root relationship: {:?}",
        unsat.missing
    );
}

/// Test 14: same-run Shortline-1 control passes and records verified linkage.
#[test]
fn join_same_run_control_pass() {
    let rep = eval_single_use("case-14", "14-join-same-run.md");
    eprintln!("join_same_run_control_pass: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Met);
    assert!(rep.uses[0].met);
    assert_eq!(rep.uses[0].decision.selected.len(), 2);
    assert!(rep.uses[0].decision.linkage.is_some());
}

/// Test 15: registered independent-arms conjunction passes with different run roots.
#[test]
fn join_registered_independent_conjunction_pass() {
    let rep = eval_single_use("case-15", "15-join-independent.md");
    eprintln!("join_registered_independent_conjunction_pass: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Met);
    assert!(rep.uses[0].met);
    assert_eq!(rep.uses[0].decision.selected.len(), 2);
}

/// Test 16a (ID-40): same-selector receipt for another partner leaves reconciliation unopened.
#[test]
fn recon_other_partner() {
    let rep = eval_single_use("case-16a", "16a-recon-other-partner.md");
    eprintln!("recon_other_partner: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
    let unsat = rep.uses[0].unsatisfied.as_ref().unwrap();
    assert!(
        unsat
            .missing
            .iter()
            .any(|m| matches!(m, MissingItem::Disposition(s) if s.contains("partner_operating")))
    );
}

/// Test 16b (ID-40): wrong agreement revision leaves reconciliation unopened.
#[test]
fn recon_wrong_agreement_revision() {
    let rep = eval_single_use("case-16b", "16b-recon-wrong-rev.md");
    eprintln!("recon_wrong_agreement_revision: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
    let unsat = rep.uses[0].unsatisfied.as_ref().unwrap();
    assert!(
        unsat
            .missing
            .iter()
            .any(|m| matches!(m, MissingItem::Disposition(s) if s.contains("partner_operating")))
    );
}

/// Test 16c (ID-40): month-9 intent-only record leaves reconciliation unopened.
#[test]
fn recon_intent_only() {
    let rep = eval_single_use("case-16c", "16c-recon-intent-only.md");
    eprintln!("recon_intent_only: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
    assert!(rep.uses[0].unsatisfied.is_some());
}

/// Test 16d (ID-40): correctly bound partner operating control resolves reconciliation.
#[test]
fn recon_bound_control() {
    let rep = eval_single_use("case-16d", "16d-recon-bound-control.md");
    eprintln!("recon_bound_control: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Met);
    assert!(rep.uses[0].met);
    assert_eq!(rep.uses[0].decision.verdict, Verdict::Pass);
}

/// Test 17 (ID-40 / MF-1): synthetic partner-shaped copy keeps its non-reconciliation
/// `CheckKind` (`Parity`) and never opens partner reconciliation.
#[test]
fn recon_synthetic_copy_kind() {
    let rep = eval_single_use("case-17", "17-recon-synthetic-copy.md");
    eprintln!("recon_synthetic_copy_kind: {rep:?}");
    assert_eq!(rep.verdict, ExitVerdict::Unmet);
    assert!(!rep.uses[0].met);
    let unsat = rep.uses[0].unsatisfied.as_ref().unwrap();
    assert!(
        unsat
            .missing
            .iter()
            .any(|m| matches!(m, MissingItem::Disposition(s) if s.contains("check kind mismatch"))),
        "predicate must explain CheckKind mismatch for synthetic copy: {:?}",
        unsat.missing
    );
}

/// Historical position cut (`head-11` vs `head-12`) for BD-0070 reuse:
/// `GATE-ST-JOIN-SAME/arm-b` is committed at `_index.jsonl` position 12, so
/// evaluating at position 11 leaves the same-run join unmet while position 12 meets it.
#[test]
fn selftest_head11_vs_head12_positions() {
    let d11 = stage_selftest_ledger("pos-11", &["14-join-same-run.md"]);
    let r11 = evaluate_milestone_at("selftest", &d11, None, Some(11)).expect("eval at pos 11");
    assert_eq!(r11.position, 11);
    assert_eq!(r11.verdict, ExitVerdict::Unmet);
    assert!(!r11.uses[0].met, "head-11 must not see position-12 arm-b");

    let d12 = stage_selftest_ledger("pos-12", &["14-join-same-run.md"]);
    let r12 = evaluate_milestone_at("selftest", &d12, None, Some(12)).expect("eval at pos 12");
    assert_eq!(r12.position, 12);
    assert_eq!(r12.verdict, ExitVerdict::Met);
    assert!(r12.uses[0].met, "head-12 must see both same-run arms");
    eprintln!("selftest_head11_vs_head12_positions: pos=11 Unmet, pos=12 Met");
}
