//! BD-0333.4 unit tests for `registries/consumer_admissions.toml` and
//! `registries/problem_classes.toml` schema & GATE-SUITE-1 planted cases.
//!
//! Nine required unit tests from the BD-0333.4 test table:
//! 1. `admission_complete_record_passes`
//! 2. `admission_missing_field_fails` (all 9 ConsumerAdmission + 7 FoundationPin = 16 fields; kills `mut-adm-skip-pin-fields`)
//! 3. `admission_linprog_as_highs_fails` (GATE-SUITE-1 plant; kills `mut-adm-prefix-capability`)
//! 4. `admission_fmine_lp_as_milp_fails` (GATE-SUITE-1 plant)
//! 5. `admission_unregistered_class_fails` (kills `mut-adm-accept-unknown-class`)
//! 6. `admission_empty_fixtures_fails`
//! 7. `admission_wrong_package_fails`
//! 8. `problem_classes_unique_ids`
//! 9. `admission_registry_deterministic`

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::registry::admissions::{
    ADMISSION_REQUIRED_FIELDS, CONSUMER_ADMISSIONS_PATH, PIN_REQUIRED_FIELDS, PROBLEM_CLASSES_PATH,
    RULE_ADMISSION_CAPABILITY, RULE_ADMISSION_SCHEMA, RULE_PROBLEM_CLASS,
};
use xtask::registry::{self, EXIT_OK, EXIT_VIOLATIONS, Options, Report};

static SEQ: AtomicU64 = AtomicU64::new(0);

const HASH_CLOSURE: &str =
    "blake3:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const HASH_FIXTURE_1: &str =
    "blake3:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HASH_FIXTURE_2: &str =
    "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

const MINIMAL_SCHEMAS: &str = r#"[[registry]]
name = "problem-classes"
files = ["registries/problem_classes.toml"]
validator = "problem-classes"

[[registry]]
name = "consumer-admissions"
files = ["registries/consumer_admissions.toml"]
validator = "consumer-admissions"
"#;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn scratch_ws(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("bd0333_4_admissions")
        .join(format!("{label}-{}-{n}", std::process::id()));
    let reg_dir = dir.join("registries");
    fs::create_dir_all(&reg_dir).expect("create scratch registries dir");
    fs::write(reg_dir.join("_schemas.toml"), MINIMAL_SCHEMAS).expect("write _schemas.toml");
    fs::copy(
        repo_root().join(PROBLEM_CLASSES_PATH),
        dir.join(PROBLEM_CLASSES_PATH),
    )
    .expect("copy committed problem_classes.toml");
    dir
}

fn write_admissions(ws: &Path, body: &str) {
    fs::write(ws.join(CONSUMER_ADMISSIONS_PATH), body).expect("write consumer_admissions.toml");
}

fn run_check(ws: &Path) -> Report {
    let report = registry::run(&Options {
        repo: ws.to_path_buf(),
        target: "registries".to_owned(),
    })
    .unwrap_or_else(|(code, err)| panic!("registry-check returned error {code}: {err}"));
    eprintln!("{:#}", report.to_json());
    report
}

fn rules_set(rules: &[&'static str]) -> BTreeSet<&'static str> {
    rules.iter().copied().collect()
}

/// Complete valid fixture `ConsumerAdmission` TOML table for `fnx_algorithms::network_simplex_int`.
fn valid_fnx_admission_table() -> toml::Table {
    let raw = format!(
        r#"fixture = true
closure = "{HASH_CLOSURE}"
capability = "fnx_algorithms::network_simplex_int"
problem_class = 1
arithmetic = "ExactInteger"
determinism = 0
supported_size = "nodes <= 10_000, edges <= 50_000, entry-bounded i64 weights/capacities"
fixtures = ["{HASH_FIXTURE_1}", "{HASH_FIXTURE_2}"]
limitations = ["entry-bounded i128 internals; not a stochastic operating-plan optimizer"]

[pin]
project = "franken_networkx"
posture = "Depend"
features = []
gate = "GATE-SUITE-1"
fallback = "frr-flow in-repo exact small-graph simplex"

[pin.artifact]
kind = "Package"
id = "fnx-algorithms"
version = "0.4.1"

[pin.owner]
crate_name = "frr-flow"
section = "§16"
"#
    );
    raw.parse().expect("parse valid fixture admission")
}

fn render_admissions_doc(rows: Vec<toml::Table>) -> String {
    let mut doc = toml::Table::new();
    doc.insert("schema_version".to_owned(), toml::Value::Integer(1));
    doc.insert(
        "admission".to_owned(),
        toml::Value::Array(rows.into_iter().map(toml::Value::Table).collect()),
    );
    toml::to_string_pretty(&doc).expect("serialize consumer_admissions.toml")
}

/// Case 1: complete fixture record for `fnx_algorithms::network_simplex_int`
/// (integer min-cost flow, `ExactInteger`, D0 exact) passes.
#[test]
fn admission_complete_record_passes() {
    let ws = scratch_ws("complete");
    write_admissions(
        &ws,
        &render_admissions_doc(vec![valid_fnx_admission_table()]),
    );

    let report = run_check(&ws);
    assert_eq!(
        report.exit(),
        EXIT_OK,
        "complete valid admission must pass; violations: {:?}",
        report.violations
    );
    assert!(report.violations.is_empty());
    assert_eq!(
        report.files.get(CONSUMER_ADMISSIONS_PATH),
        Some(&("consumer-admissions".to_owned(), 1))
    );
}

/// Case 2: each field of `ConsumerAdmission` (9) and `FoundationPin` (7) removed
/// in turn must fail with `registry/admission-schema` (16 variants total).
#[test]
fn admission_missing_field_fails() {
    assert_eq!(ADMISSION_REQUIRED_FIELDS.len(), 9);
    assert_eq!(PIN_REQUIRED_FIELDS.len(), 7);

    // 9 ConsumerAdmission fields removed in turn.
    for field in ADMISSION_REQUIRED_FIELDS {
        let ws = scratch_ws(&format!("missing-adm-{field}"));
        let mut row = valid_fnx_admission_table();
        assert!(
            row.remove(field).is_some(),
            "fixture must contain ConsumerAdmission field `{field}`"
        );
        write_admissions(&ws, &render_admissions_doc(vec![row]));

        let report = run_check(&ws);
        assert_eq!(
            report.exit(),
            EXIT_VIOLATIONS,
            "removing ConsumerAdmission.{field} must fail"
        );
        assert_eq!(
            report.rules(),
            rules_set(&[RULE_ADMISSION_SCHEMA]),
            "removing ConsumerAdmission.{field} must fail only {RULE_ADMISSION_SCHEMA}, got {:?}",
            report.violations
        );
        assert!(
            report.violations.iter().any(|v| v
                .detail
                .contains(&format!("missing required field `{field}`"))),
            "removing ConsumerAdmission.{field} must name `{field}`, got {:?}",
            report.violations
        );
    }

    // 7 FoundationPin fields removed in turn.
    for field in PIN_REQUIRED_FIELDS {
        let ws = scratch_ws(&format!("missing-pin-{field}"));
        let mut row = valid_fnx_admission_table();
        let pin = row
            .get_mut("pin")
            .and_then(toml::Value::as_table_mut)
            .expect("pin table");
        assert!(
            pin.remove(field).is_some(),
            "fixture must contain FoundationPin field `{field}`"
        );
        write_admissions(&ws, &render_admissions_doc(vec![row]));

        let report = run_check(&ws);
        assert_eq!(
            report.exit(),
            EXIT_VIOLATIONS,
            "removing FoundationPin.{field} must fail (check mut-adm-skip-pin-fields)"
        );
        assert_eq!(
            report.rules(),
            rules_set(&[RULE_ADMISSION_SCHEMA]),
            "removing FoundationPin.{field} must fail only {RULE_ADMISSION_SCHEMA}, got {:?}",
            report.violations
        );
        assert!(
            report.violations.iter().any(|v| v
                .detail
                .contains(&format!("missing required field `{field}`"))),
            "removing FoundationPin.{field} must name `{field}`, got {:?}",
            report.violations
        );
    }
}

/// Case 3 (GATE-SUITE-1 plant): `fsci_opt::linprog` admitted as "HiGHS" must fail
/// with `registry/admission-capability` (both under the HiGHS problem class and
/// via the `LinprogMethod::Highs` path suffix; kills `mut-adm-prefix-capability`).
#[test]
fn admission_linprog_as_highs_fails() {
    // Sub-plant 3a: `fsci_opt::linprog` claiming problem_class 7 (`highs_sparse_presolved_lp`).
    let ws_class = scratch_ws("linprog-as-highs-class");
    let body_class = format!(
        r#"schema_version = 1

[[admission]]
fixture = true
closure = "{HASH_CLOSURE}"
capability = "fsci_opt::linprog"
problem_class = 7
arithmetic = "FloatPerIsa"
determinism = 2
supported_size = "dense rows <= 500"
fixtures = ["{HASH_FIXTURE_1}"]
limitations = ["dense LU, no presolve; HiGHS is not linked"]

[admission.pin]
project = "frankenscipy"
posture = "Depend"
features = []
gate = "GATE-SUITE-1"
fallback = "frr-plan-solve exact small-case oracle"

[admission.pin.artifact]
kind = "Package"
id = "fsci-opt"
version = "0.5.1"

[admission.pin.owner]
crate_name = "frr-plan-solve"
section = "§34.2"
"#
    );
    write_admissions(&ws_class, &body_class);
    let rep_class = run_check(&ws_class);
    assert_eq!(
        rep_class.exit(),
        EXIT_VIOLATIONS,
        "fsci_opt::linprog admitted under HiGHS class must fail"
    );
    assert_eq!(
        rep_class.rules(),
        rules_set(&[RULE_ADMISSION_CAPABILITY]),
        "fsci_opt::linprog as HiGHS class must fail with {RULE_ADMISSION_CAPABILITY}, got {:?}",
        rep_class.violations
    );

    // Sub-plant 3b: `fsci_opt::linprog::Highs` masquerading under `fsci_opt::linprog`'s prefix
    // for problem_class 2 (`dense_lp_small_medium`). Kills `mut-adm-prefix-capability`.
    let ws_prefix = scratch_ws("linprog-as-highs-prefix");
    let body_prefix = format!(
        r#"schema_version = 1

[[admission]]
fixture = true
closure = "{HASH_CLOSURE}"
capability = "fsci_opt::linprog::Highs"
problem_class = 2
arithmetic = "FloatPerIsa"
determinism = 2
supported_size = "dense rows <= 500"
fixtures = ["{HASH_FIXTURE_1}"]
limitations = ["LinprogMethod::Highs enum name is not the HiGHS solver"]

[admission.pin]
project = "frankenscipy"
posture = "Depend"
features = []
gate = "GATE-SUITE-1"
fallback = "frr-plan-solve exact small-case oracle"

[admission.pin.artifact]
kind = "Package"
id = "fsci-opt"
version = "0.5.1"

[admission.pin.owner]
crate_name = "frr-plan-solve"
section = "§34.2"
"#
    );
    write_admissions(&ws_prefix, &body_prefix);
    let rep_prefix = run_check(&ws_prefix);
    assert_eq!(
        rep_prefix.exit(),
        EXIT_VIOLATIONS,
        "fsci_opt::linprog::Highs must fail exact capability check (check mut-adm-prefix-capability)"
    );
    assert_eq!(
        rep_prefix.rules(),
        rules_set(&[RULE_ADMISSION_CAPABILITY]),
        "fsci_opt::linprog::Highs must fail with {RULE_ADMISSION_CAPABILITY}, got {:?}",
        rep_prefix.violations
    );
}

/// Case 4 (GATE-SUITE-1 plant): `fmine_lp` admitted as a MILP solver (class 3)
/// must fail with `registry/admission-capability`.
#[test]
fn admission_fmine_lp_as_milp_fails() {
    let ws = scratch_ws("fmine-lp-as-milp");
    let body = format!(
        r#"schema_version = 1

[[admission]]
fixture = true
closure = "{HASH_CLOSURE}"
capability = "fmine_lp"
problem_class = 3
arithmetic = "CertifiedOutwardRounded"
determinism = 2
supported_size = "CSR nonzeros <= 1_000_000"
fixtures = ["{HASH_FIXTURE_1}"]
limitations = ["restarted PDHG LP relaxation only; no MILP"]

[admission.pin]
project = "franken_mining"
posture = "Lift"
features = []
gate = "GATE-SUITE-1"
fallback = "frr-plan-solve branch-and-bound heuristic"

[admission.pin.artifact]
kind = "SourceRevision"
repo = "franken_mining"
rev = "1ea859e774ba0000000000000000000000000000"
package = "fmine-lp"

[admission.pin.owner]
crate_name = "frr-plan-solve"
section = "§34.2"
"#
    );
    write_admissions(&ws, &body);

    let report = run_check(&ws);
    assert_eq!(
        report.exit(),
        EXIT_VIOLATIONS,
        "fmine_lp admitted as MILP solver must fail"
    );
    assert_eq!(
        report.rules(),
        rules_set(&[RULE_ADMISSION_CAPABILITY]),
        "fmine_lp as MILP must fail with {RULE_ADMISSION_CAPABILITY}, got {:?}",
        report.violations
    );
    assert!(
        report
            .violations
            .iter()
            .any(|v| v.detail.contains("fmine_lp")
                && v.detail.contains("small_milp_branch_and_bound")),
        "violation must name fmine_lp and MILP class, got {:?}",
        report.violations
    );
}

/// Case 5: a `problem_class` id absent from `problem_classes.toml` fails with
/// `registry/problem-class` (kills `mut-adm-accept-unknown-class`).
#[test]
fn admission_unregistered_class_fails() {
    let ws = scratch_ws("unregistered-class");
    let mut row = valid_fnx_admission_table();
    row.insert("problem_class".to_owned(), toml::Value::Integer(999));
    write_admissions(&ws, &render_admissions_doc(vec![row]));

    let report = run_check(&ws);
    assert_eq!(
        report.exit(),
        EXIT_VIOLATIONS,
        "unregistered problem_class 999 must fail (check mut-adm-accept-unknown-class)"
    );
    assert_eq!(
        report.rules(),
        rules_set(&[RULE_PROBLEM_CLASS]),
        "unregistered class must fail with {RULE_PROBLEM_CLASS}, got {:?}",
        report.violations
    );
    assert!(
        report
            .violations
            .iter()
            .any(|v| v.detail.contains("ProblemClassId(999)")),
        "violation must cite ProblemClassId(999), got {:?}",
        report.violations
    );
}

/// Case 6: `fixtures = []` fails with `registry/admission-schema`.
#[test]
fn admission_empty_fixtures_fails() {
    let ws = scratch_ws("empty-fixtures");
    let mut row = valid_fnx_admission_table();
    row.insert("fixtures".to_owned(), toml::Value::Array(Vec::new()));
    write_admissions(&ws, &render_admissions_doc(vec![row]));

    let report = run_check(&ws);
    assert_eq!(report.exit(), EXIT_VIOLATIONS);
    assert_eq!(
        report.rules(),
        rules_set(&[RULE_ADMISSION_SCHEMA]),
        "empty fixtures must fail with {RULE_ADMISSION_SCHEMA}, got {:?}",
        report.violations
    );
    assert!(
        report
            .violations
            .iter()
            .any(|v| v.detail.contains("fixtures") && v.detail.contains("at least 1")),
        "violation must report empty fixtures, got {:?}",
        report.violations
    );
}

/// Case 7: `capability` in crate A with `pin` naming package B fails with
/// `registry/admission-capability`.
#[test]
fn admission_wrong_package_fails() {
    let ws = scratch_ws("wrong-package");
    let mut row = valid_fnx_admission_table();
    let pin = row
        .get_mut("pin")
        .and_then(toml::Value::as_table_mut)
        .expect("pin");
    let artifact = pin
        .get_mut("artifact")
        .and_then(toml::Value::as_table_mut)
        .expect("artifact");
    artifact.insert("id".to_owned(), toml::Value::String("fsci-opt".to_owned()));
    write_admissions(&ws, &render_admissions_doc(vec![row]));

    let report = run_check(&ws);
    assert_eq!(report.exit(), EXIT_VIOLATIONS);
    assert_eq!(
        report.rules(),
        rules_set(&[RULE_ADMISSION_CAPABILITY]),
        "crate/package mismatch must fail with {RULE_ADMISSION_CAPABILITY}, got {:?}",
        report.violations
    );
    assert!(
        report
            .violations
            .iter()
            .any(|v| v.detail.contains("fnx_algorithms") && v.detail.contains("fsci-opt")),
        "violation must name both crate and pinned package, got {:?}",
        report.violations
    );
}

/// Case 8: duplicate `ProblemClassId` fails; the committed `registries/`
/// (`problem_classes.toml` and `consumer_admissions.toml`) passes cleanly.
#[test]
fn problem_classes_unique_ids() {
    // Planted duplicate ProblemClassId(1) in a scratch workspace.
    let ws = scratch_ws("dup-class-id");
    let orig = fs::read_to_string(ws.join(PROBLEM_CLASSES_PATH)).expect("read problem_classes");
    let dup = format!(
        r#"{orig}
[[problem_class]]
id = 1
name = "duplicate_min_cost_flow"
statement = "Planted duplicate id = 1."
admissible_arithmetic = ["ExactInteger"]
implemented_by = ["fnx_algorithms::network_simplex_int"]
plan_ref = "§34.4 planted duplicate"
"#
    );
    fs::write(ws.join(PROBLEM_CLASSES_PATH), dup).expect("write duplicated problem_classes");
    write_admissions(&ws, "schema_version = 1\n");

    let rep_dup = run_check(&ws);
    assert_eq!(
        rep_dup.exit(),
        EXIT_VIOLATIONS,
        "duplicate ProblemClassId must fail"
    );
    assert_eq!(
        rep_dup.rules(),
        rules_set(&[RULE_PROBLEM_CLASS]),
        "duplicate id must fail with {RULE_PROBLEM_CLASS}, got {:?}",
        rep_dup.violations
    );
    assert!(
        rep_dup
            .violations
            .iter()
            .any(|v| v.detail.contains("share id = 1")),
        "violation must identify duplicate id = 1, got {:?}",
        rep_dup.violations
    );

    // Real committed registries pass cleanly.
    let rep_real = registry::run(&Options {
        repo: repo_root(),
        target: "registries".to_owned(),
    })
    .unwrap_or_else(|(c, e)| panic!("real registries check failed ({c}): {e}"));
    assert_eq!(
        rep_real.exit(),
        EXIT_OK,
        "committed registries/ must validate cleanly; violations: {:?}",
        rep_real.violations
    );
    assert_eq!(
        rep_real.files.get(PROBLEM_CLASSES_PATH),
        Some(&("problem-classes".to_owned(), 9))
    );
    assert_eq!(
        rep_real.files.get(CONSUMER_ADMISSIONS_PATH),
        Some(&("consumer-admissions".to_owned(), 2)),
        "both BD-0347 fixture-only records must be counted"
    );
}

/// Case 9: two validation runs produce byte-identical JSON reports (both clean
/// and multi-violation inputs).
#[test]
fn admission_registry_deterministic() {
    // Clean populated run.
    let ws_clean = scratch_ws("det-clean");
    write_admissions(
        &ws_clean,
        &render_admissions_doc(vec![valid_fnx_admission_table()]),
    );
    let r1 = format!("{:#}\n", run_check(&ws_clean).to_json());
    let r2 = format!("{:#}\n", run_check(&ws_clean).to_json());
    assert_eq!(r1, r2, "clean validation report must be byte-identical");

    // Multi-violation run (exercises violation ordering determinism across all 3 rules).
    let ws_dirty = scratch_ws("det-dirty");
    let mut row_a = valid_fnx_admission_table();
    row_a.insert("problem_class".to_owned(), toml::Value::Integer(888));
    row_a.insert("fixtures".to_owned(), toml::Value::Array(Vec::new()));
    let mut row_b = valid_fnx_admission_table();
    row_b.insert(
        "capability".to_owned(),
        toml::Value::String("fmine_lp".to_owned()),
    );
    row_b.insert("problem_class".to_owned(), toml::Value::Integer(3));
    write_admissions(&ws_dirty, &render_admissions_doc(vec![row_a, row_b]));

    let d1 = format!("{:#}\n", run_check(&ws_dirty).to_json());
    let d2 = format!("{:#}\n", run_check(&ws_dirty).to_json());
    assert_eq!(
        d1, d2,
        "multi-violation validation report must be byte-identical"
    );
}
