//! BD-0333 (`frr-6sf.7`) parent acceptance suite — cases 1–7 tying together
//! all four delivered children (`BD-0333.1`..`BD-0333.4`):
//!
//! 1. `rules_34_37_plants_named`
//! 2. `vocabulary_one_definition`
//! 3. `equation_lint_units`
//! 4. `state_machine_traces`
//! 5. `oracle_independence`
//! 6. `admission_registries_valid`
//! 7. `clean_r7_rules_34_37`

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;
use xtask::contracts::{
    self, EQUATIONS_PATH, EXIT_OK, EXIT_VIOLATIONS, FIXTURE_THREE_STATE_IMPL, KNOWN_ANSWERS_PATH,
    Options as ContractsOptions, RULE_EQUATION_UNITS, RULE_ORACLE_INDEPENDENCE, RULE_STATE_MACHINE,
    SectionFilter, StateMachineStepFn,
};
use xtask::deps::{BuildReceipt, PackageId, RootSpec, TargetTriple, Unit};
use xtask::registry::admissions::{
    CONSUMER_ADMISSIONS_PATH, PROBLEM_CLASSES_PATH, RULE_ADMISSION_CAPABILITY,
    RULE_ADMISSION_SCHEMA,
};
use xtask::registry::{self, Options as RegistryOptions};

static SEQ: AtomicU64 = AtomicU64::new(0);

const PLAN: &str = "COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md";
const CORPUS: &str = "tools/plan-check/fixtures/corpus.toml";
const CONTRACTS_DIR: &str = "tools/plan-check/contracts";
const IN_HASH: &str = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
const OUT_HASH: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";
const CLOSURE_HASH: &str =
    "blake3:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fresh(tag: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("bd0333_parent_acceptance")
        .join(format!("{tag}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

fn shared_rustc_scratch() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join("bd0333_parent_rustc_scratch")
}

fn put(ws: &Path, rel: &str, body: &str) {
    let p = ws.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::write(&p, body).unwrap_or_else(|e| panic!("write {}: {e}", p.display()));
}

fn run_plan_check(args: &[&str]) -> (Option<i32>, Vec<Value>) {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("plan-check")
        .arg("--repo")
        .arg(repo_root())
        .args(args)
        .output()
        .expect("spawn xtask plan-check");
    let stdout = String::from_utf8(out.stdout).expect("utf-8 stdout");
    let stderr = String::from_utf8_lossy(&out.stderr);
    if !stderr.is_empty() {
        eprintln!("[plan-check {args:?}] stderr:\n{stderr}");
    }
    let lines: Vec<Value> = stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("bad json {l:?}: {e}")))
        .collect();
    (out.status.code(), lines)
}

fn rustc_bin() -> std::ffi::OsString {
    std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into())
}

fn copy_contracts_crate(dst: &Path) {
    let origin = repo_root().join(CONTRACTS_DIR);
    fs::create_dir_all(dst.join("src")).expect("create contracts src dir");
    for rel in [
        "Cargo.toml",
        "src/lib.rs",
        "src/generated.rs",
        "src/projections.rs",
    ] {
        fs::copy(origin.join(rel), dst.join(rel)).unwrap_or_else(|e| panic!("copy {rel}: {e}"));
    }
}

fn rules_set(rules: &[&'static str]) -> BTreeSet<&'static str> {
    rules.iter().copied().collect()
}

/// Case 1: all six planted violations of rules 34–37 fail with their exact
/// rule names, and BD-0003.11's five `implemented by BD-0333` expected-red
/// markers are retired from `tools/plan-check/fixtures/corpus.toml`.
#[test]
fn rules_34_37_plants_named() {
    let corpus_text = fs::read_to_string(repo_root().join(CORPUS)).expect("read corpus.toml");
    assert!(
        !corpus_text.contains("implemented by BD-0333"),
        "BD-0003.11's five BD-0333 expected-red markers must be retired in {CORPUS}"
    );

    let five_corpus_plants = [
        ("r7-rule34-bd0328-on-bd0036", "plan-check/rule-34"),
        ("r7-rule35-bd0343-dropped", "plan-check/rule-35"),
        ("r7-rule35-empty-mutant-cell", "plan-check/rule-35"),
        ("r7-rule36-second-guaranteekind", "plan-check/rule-36"),
        ("r7-rule37-older-release-restored", "plan-check/rule-37"),
    ];
    for (plant_id, expected_rule) in five_corpus_plants {
        let (code, lines) = run_plan_check(&["--corpus", CORPUS, "--only", plant_id]);
        eprintln!("[case 1 corpus {plant_id}] code={code:?} lines={lines:?}");
        assert_eq!(
            code,
            Some(0),
            "corpus plant `{plant_id}` must pass with its exact rule `{expected_rule}`"
        );
        let row = lines
            .iter()
            .find(|l| l.get("id").and_then(Value::as_str) == Some(plant_id))
            .unwrap_or_else(|| panic!("missing corpus result row for `{plant_id}`: {lines:?}"));
        assert_eq!(row["verdict"], "pass", "plant `{plant_id}` verdict: {row}");
        assert_eq!(
            row["rule"], expected_rule,
            "plant `{plant_id}` rule mismatch: {row}"
        );
        assert_eq!(
            row["observed"],
            serde_json::json!([expected_rule]),
            "plant `{plant_id}` observed rules mismatch: {row}"
        );
        let summary = lines.last().expect("corpus summary line");
        assert_eq!(
            summary["expected_red"], 0,
            "all BD-0333 expected-red markers must be retired: {summary}"
        );
    }

    // Sixth plant (second rule-36 case from BD-0333's table): a shared-vocabulary
    // list type (`CounterexampleRef`) dropped from §35.1 fails `plan-check/rule-36`.
    let plan = fs::read_to_string(repo_root().join(PLAN)).expect("read committed plan");
    let anchor = "`frr-harness` holds §39.3's `CounterexampleRef` [DR EX-04]";
    assert_eq!(
        plan.matches(anchor).count(),
        1,
        "expected unique §35.1 anchor for CounterexampleRef"
    );
    let patched = plan.replacen(
        anchor,
        "`frr-harness` holds §39.3's `CounterexampleRefRemoved` [DR EX-04]",
        1,
    );
    let plan_path = fresh("r36-missing-home").join("plan.md");
    fs::write(&plan_path, patched).expect("write patched plan");
    let (code, lines) = run_plan_check(&["--plan", plan_path.to_str().unwrap()]);
    eprintln!("[case 1 6th plant missing §35.1 home] code={code:?}");
    assert_eq!(code, Some(3), "missing §35.1 home must fail with exit 3");
    assert!(
        lines.iter().any(|l| {
            l.get("rule").and_then(Value::as_str) == Some("plan-check/rule-36")
                && l.get("subject").and_then(Value::as_str) == Some("CounterexampleRef")
        }),
        "expected plan-check/rule-36 on CounterexampleRef, got {lines:?}"
    );
}

/// Case 2: the standalone contracts crate compiles cleanly, and planting an
/// erasing variant (adding a `GuaranteeKind` variant without an exhaustive
/// projection arm) fails to compile.
#[test]
fn vocabulary_one_definition() {
    let dir = fresh("vocab-one-def");
    copy_contracts_crate(&dir);

    let rmeta_ok = dir.join("ok.rmeta");
    let ok = Command::new(rustc_bin())
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--crate-name=frr_plan_contracts",
            "--emit=metadata",
            "-D",
            "warnings",
            "-o",
        ])
        .arg(&rmeta_ok)
        .arg(dir.join("src/lib.rs"))
        .output()
        .expect("compile clean contracts crate");
    assert!(
        ok.status.success(),
        "clean contracts crate must compile:\n{}",
        String::from_utf8_lossy(&ok.stderr)
    );

    // Plant an unprojected variant on GuaranteeKind; exhaustive match must reject it.
    let gen_path = dir.join("src/generated.rs");
    let generated = fs::read_to_string(&gen_path).expect("read generated.rs");
    let marker = "pub enum GuaranteeKind {\n";
    assert_eq!(
        generated.matches(marker).count(),
        1,
        "expected single GuaranteeKind definition"
    );
    let planted = generated.replacen(
        marker,
        "pub enum GuaranteeKind {\n    PlantedErasingVariant,\n",
        1,
    );
    fs::write(&gen_path, planted).expect("write planted generated.rs");

    let rmeta_bad = dir.join("bad.rmeta");
    let bad = Command::new(rustc_bin())
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--crate-name=frr_plan_contracts",
            "--emit=metadata",
            "-o",
        ])
        .arg(&rmeta_bad)
        .arg(dir.join("src/lib.rs"))
        .output()
        .expect("compile planted contracts crate");
    let stderr = String::from_utf8_lossy(&bad.stderr);
    eprintln!("[case 2 planted variant]\n{stderr}");
    assert!(
        !bad.status.success(),
        "erasing GuaranteeKind variant must fail to compile"
    );
    assert!(
        stderr.contains("E0004") || stderr.contains("non-exhaustive patterns"),
        "expected non-exhaustive match error, got:\n{stderr}"
    );
}

/// Case 3: the dollars-versus-car-hours plant (both raw-integer and newtype)
/// is refused with `contracts/equation-units`, while the typed `MoneyPer<CarHours>`
/// control passes.
#[test]
fn equation_lint_units() {
    let clean = contracts::run(&ContractsOptions {
        repo: repo_root(),
        only: SectionFilter::Equations,
        receipts_dir: None,
        scratch: Some(shared_rustc_scratch()),
    })
    .expect("run committed equations check");
    eprintln!("[case 3 clean]\n{:#}", clean.to_json());
    assert_eq!(clean.exit(), EXIT_OK, "typed control must pass: {clean:?}");

    let ws = fresh("eq-plant");
    copy_contracts_crate(&ws.join(CONTRACTS_DIR));
    put(
        &ws,
        EQUATIONS_PATH,
        r#"schema_version = 1

[[equation]]
id = "EQ-DR14-PLANT-RAW"
name = "dr14_plant_raw"
owner_section = "§32.2"
operand_units = ["Money", "CarHours"]
result_unit = "bool"
value_perimeter = "planted dollars-vs-car-hours raw comparison"
domain_assumptions = ["planted negative case"]
signature = "pub fn dr14_plant_raw(shadow_price: Money, delay: CarHours) -> bool"
body = "shadow_price.0 < delay.value() as i128"
implementation = "fixture:dr14-raw"

[[equation]]
id = "EQ-DR14-PLANT-NEWTYPE"
name = "dr14_plant_newtype"
owner_section = "§32.2"
operand_units = ["Money", "CarHours"]
result_unit = "bool"
value_perimeter = "planted dollars-vs-car-hours newtype comparison"
domain_assumptions = ["planted compile-fail case"]
signature = "pub fn dr14_plant_newtype(shadow_price: Money, delay: CarHours) -> bool"
body = "shadow_price == delay"
implementation = "fixture:dr14-newtype"
"#,
    );
    let planted = contracts::run(&ContractsOptions {
        repo: ws,
        only: SectionFilter::Equations,
        receipts_dir: None,
        scratch: Some(shared_rustc_scratch()),
    })
    .expect("run planted equations check");
    eprintln!("[case 3 planted]\n{:#}", planted.to_json());
    assert_eq!(planted.exit(), EXIT_VIOLATIONS);
    assert_eq!(planted.rules(), rules_set(&[RULE_EQUATION_UNITS]));
    assert!(
        planted
            .violations
            .iter()
            .any(|v| v.id == "EQ-DR14-PLANT-RAW")
    );
    assert!(
        planted
            .violations
            .iter()
            .any(|v| v.id == "EQ-DR14-PLANT-NEWTYPE")
    );
}

fn planted_accepts_forbidden(state: &str, event: &str) -> Result<String, String> {
    match (state, event) {
        ("Pending", "prepare") => Ok("Committed".to_string()),
        ("Committed", "finalize") => Ok("Settled".to_string()),
        ("Pending", "finalize") => Ok("Settled".to_string()),
        _ => Err("TransitionForbidden".to_string()),
    }
}

/// Case 4: a state-machine contract's allowed trace replays cleanly while its
/// forbidden trace is rejected; a planted implementation that accepts the
/// forbidden trace fails `contracts/state-machine`.
#[test]
fn state_machine_traces() {
    let clean = contracts::run(&ContractsOptions {
        repo: repo_root(),
        only: SectionFilter::StateMachines,
        receipts_dir: None,
        scratch: None,
    })
    .expect("run committed state machines");
    eprintln!("[case 4 clean]\n{:#}", clean.to_json());
    assert_eq!(clean.exit(), EXIT_OK, "clean contract must pass: {clean:?}");

    let mut impls: BTreeMap<String, StateMachineStepFn> = BTreeMap::new();
    impls.insert(
        FIXTURE_THREE_STATE_IMPL.to_string(),
        planted_accepts_forbidden,
    );
    let planted = contracts::run_with_impls(
        &ContractsOptions {
            repo: repo_root(),
            only: SectionFilter::StateMachines,
            receipts_dir: None,
            scratch: None,
        },
        &impls,
    )
    .expect("run planted state machine");
    eprintln!("[case 4 planted]\n{:#}", planted.to_json());
    assert_eq!(planted.exit(), EXIT_VIOLATIONS);
    assert_eq!(planted.rules(), rules_set(&[RULE_STATE_MACHINE]));
}

/// Case 5: committed independent known answers pass, while a known answer
/// whose oracle is the production path (or shares a helper via BD-0002's
/// closure) fails `contracts/oracle-independence`.
#[test]
fn oracle_independence() {
    let clean = contracts::run(&ContractsOptions {
        repo: repo_root(),
        only: SectionFilter::KnownAnswers,
        receipts_dir: None,
        scratch: None,
    })
    .expect("run committed known_answers");
    eprintln!("[case 5 clean]\n{:#}", clean.to_json());
    assert_eq!(
        clean.exit(),
        EXIT_OK,
        "clean known_answers must pass: {clean:?}"
    );

    let ws = fresh("ka-prod-and-shared");
    let prod_receipt = BuildReceipt {
        root: RootSpec {
            id: "prod-a".into(),
            package: "prod-a".into(),
            target: "lib".into(),
            features: vec![],
            profile: "dev".into(),
            lane: "open".into(),
            asupersync: "none".into(),
            test: false,
        },
        target: TargetTriple("aarch64-apple-darwin".into()),
        cargo_args: vec!["build".into()],
        binary: "target/debug/libprod_a.rlib".into(),
        binary_sha256: "0".repeat(64),
        root_unit: "prod_a-1".into(),
        units: vec![
            Unit {
                id: "prod_a-1".into(),
                package: PackageId("path+file:///ws/crates/prod-a#0.1.0".into()),
                kind: "lib".into(),
                crate_name: "prod_a".into(),
                test: false,
                features: vec![],
                outputs: vec!["libprod_a.rlib".into()],
                deps: vec![("shared_h".into(), "shared_h-1".into())],
                invoked: true,
            },
            Unit {
                id: "shared_h-1".into(),
                package: PackageId("path+file:///ws/crates/shared-h#0.1.0".into()),
                kind: "lib".into(),
                crate_name: "shared_h".into(),
                test: false,
                features: vec![],
                outputs: vec!["libshared_h.rlib".into()],
                deps: vec![],
                invoked: true,
            },
        ],
        unresolved_externs: vec![],
    };
    let oracle_receipt = BuildReceipt {
        root: RootSpec {
            id: "ora-a".into(),
            package: "ora-a".into(),
            target: "lib".into(),
            features: vec![],
            profile: "dev".into(),
            lane: "open".into(),
            asupersync: "none".into(),
            test: false,
        },
        target: TargetTriple("aarch64-apple-darwin".into()),
        cargo_args: vec!["build".into()],
        binary: "target/debug/libora_a.rlib".into(),
        binary_sha256: "0".repeat(64),
        root_unit: "ora_a-1".into(),
        units: vec![
            Unit {
                id: "ora_a-1".into(),
                package: PackageId("path+file:///ws/oracles/ora-a#0.1.0".into()),
                kind: "lib".into(),
                crate_name: "ora_a".into(),
                test: false,
                features: vec![],
                outputs: vec!["libora_a.rlib".into()],
                deps: vec![("shared_h".into(), "shared_h-1".into())],
                invoked: true,
            },
            Unit {
                id: "shared_h-1".into(),
                package: PackageId("path+file:///ws/crates/shared-h#0.1.0".into()),
                kind: "lib".into(),
                crate_name: "shared_h".into(),
                test: false,
                features: vec![],
                outputs: vec!["libshared_h.rlib".into()],
                deps: vec![],
                invoked: true,
            },
        ],
        unresolved_externs: vec![],
    };
    put(
        &ws,
        "receipts/prod-a.json",
        &serde_json::to_string_pretty(&prod_receipt).unwrap(),
    );
    put(
        &ws,
        "receipts/ora-a.json",
        &serde_json::to_string_pretty(&oracle_receipt).unwrap(),
    );
    put(
        &ws,
        KNOWN_ANSWERS_PATH,
        &format!(
            r#"schema_version = 1

[[known_answer]]
id = "KA-PROD-PATH"
owner_section = "§39.10"
fixture = "f1"
expected_value = "v1"
production_package = "frr-core"
production_path = "crates/frr-core/src/rng/philox.rs::philox4x32_10"

[known_answer.oracle]
name = "Production entry point"
kind = "independent_crate"
version = "0.1.0"
platform = "aarch64-apple-darwin"
inputs_digest = "{IN_HASH}"
outputs_digest = "{OUT_HASH}"
command = "self"
captured_by = "test"
date = "2026-12-03"
licence = "MIT"
independence = "planted self-oracle"
package = "frr-core"
source_path = "crates/frr-core/src/rng/philox.rs::philox4x32_10"

[[known_answer]]
id = "KA-SHARED-HELPER"
owner_section = "§39.10"
fixture = "f2"
expected_value = "v2"
production_package = "prod-a"
production_path = "crates/prod-a/src/solve.rs::run"
production_closure_receipt = "receipts/prod-a.json"

[known_answer.oracle]
name = "Shared helper oracle"
kind = "independent_lab_runner"
version = "0.1.0"
platform = "aarch64-apple-darwin"
inputs_digest = "{IN_HASH}"
outputs_digest = "{OUT_HASH}"
command = "ora-a"
captured_by = "test"
date = "2026-12-03"
licence = "MIT"
independence = "planted shared helper"
package = "ora-a"
source_path = "oracles/ora-a/src/check.rs"
closure_receipt = "receipts/ora-a.json"
"#
        ),
    );
    let planted = contracts::run(&ContractsOptions {
        repo: ws.clone(),
        only: SectionFilter::KnownAnswers,
        receipts_dir: Some(ws.join("receipts")),
        scratch: None,
    })
    .expect("run planted known_answers");
    eprintln!("[case 5 planted]\n{:#}", planted.to_json());
    assert_eq!(planted.exit(), EXIT_VIOLATIONS);
    assert_eq!(planted.rules(), rules_set(&[RULE_ORACLE_INDEPENDENCE]));
    assert!(planted.violations.iter().any(|v| v.id == "KA-PROD-PATH"));
    assert!(
        planted
            .violations
            .iter()
            .any(|v| v.id == "KA-SHARED-HELPER")
    );
}

/// Case 6: `registries/problem_classes.toml` and `registries/consumer_admissions.toml`
/// validate cleanly, and the three GATE-SUITE-1 plants (missing field,
/// `fsci_opt::linprog` as HiGHS, `fmine_lp` as MILP) fail with their rule names.
#[test]
fn admission_registries_valid() {
    let schemas = r#"[[registry]]
name = "problem-classes"
files = ["registries/problem_classes.toml"]
validator = "problem-classes"

[[registry]]
name = "consumer-admissions"
files = ["registries/consumer_admissions.toml"]
validator = "consumer-admissions"
"#;

    let setup = |tag: &str| {
        let ws = fresh(tag);
        put(&ws, "registries/_schemas.toml", schemas);
        fs::copy(
            repo_root().join(PROBLEM_CLASSES_PATH),
            ws.join(PROBLEM_CLASSES_PATH),
        )
        .expect("copy problem_classes.toml");
        fs::copy(
            repo_root().join(CONSUMER_ADMISSIONS_PATH),
            ws.join(CONSUMER_ADMISSIONS_PATH),
        )
        .expect("copy consumer_admissions.toml");
        ws
    };

    // Clean committed registries pass.
    let clean_ws = setup("adm-clean");
    let clean = registry::run(&RegistryOptions {
        repo: clean_ws,
        target: "registries".into(),
    })
    .expect("run clean admission check");
    assert_eq!(
        clean.exit(),
        registry::EXIT_OK,
        "committed admission registries must pass: {:?}",
        clean.violations
    );

    // Plant 1: missing required FoundationPin field (`fallback`).
    let ws1 = setup("adm-missing-field");
    put(
        &ws1,
        CONSUMER_ADMISSIONS_PATH,
        &format!(
            r#"schema_version = 1

[[admission]]
fixture = true
closure = "{CLOSURE_HASH}"
capability = "fnx_algorithms::network_simplex_int"
problem_class = 1
arithmetic = "ExactInteger"
determinism = 0
supported_size = "nodes <= 10_000"
fixtures = ["{IN_HASH}"]
limitations = ["entry-bounded i128"]

[admission.pin]
project = "franken_networkx"
posture = "Depend"
features = []
gate = "GATE-SUITE-1"

[admission.pin.artifact]
kind = "Package"
id = "fnx-algorithms"
version = "0.4.1"

[admission.pin.owner]
crate_name = "frr-flow"
section = "§16"
"#
        ),
    );
    let r1 = registry::run(&RegistryOptions {
        repo: ws1,
        target: "registries".into(),
    })
    .expect("run missing-field plant");
    assert_eq!(r1.exit(), registry::EXIT_VIOLATIONS);
    assert_eq!(r1.rules(), rules_set(&[RULE_ADMISSION_SCHEMA]));

    // Plant 2: `fsci_opt::linprog` admitted as HiGHS (`highs_sparse_presolved_lp`, class 7).
    let ws2 = setup("adm-linprog-highs");
    put(
        &ws2,
        CONSUMER_ADMISSIONS_PATH,
        &format!(
            r#"schema_version = 1

[[admission]]
fixture = true
closure = "{CLOSURE_HASH}"
capability = "fsci_opt::linprog"
problem_class = 7
arithmetic = "FloatPerIsa"
determinism = 3
supported_size = "vars <= 50_000"
fixtures = ["{IN_HASH}"]
limitations = ["not HiGHS"]

[admission.pin]
project = "frankenscipy"
posture = "Depend"
features = []
gate = "GATE-SUITE-1"
fallback = "refuse RC-533"

[admission.pin.artifact]
kind = "Package"
id = "fsci-opt"
version = "0.2.0"

[admission.pin.owner]
crate_name = "frr-plan-solve"
section = "§18"
"#
        ),
    );
    let r2 = registry::run(&RegistryOptions {
        repo: ws2,
        target: "registries".into(),
    })
    .expect("run linprog-as-HiGHS plant");
    assert_eq!(r2.exit(), registry::EXIT_VIOLATIONS);
    assert_eq!(r2.rules(), rules_set(&[RULE_ADMISSION_CAPABILITY]));

    // Plant 3: `fmine_lp` admitted as MILP (class 3).
    let ws3 = setup("adm-fmine-milp");
    put(
        &ws3,
        CONSUMER_ADMISSIONS_PATH,
        &format!(
            r#"schema_version = 1

[[admission]]
fixture = true
closure = "{CLOSURE_HASH}"
capability = "fmine_lp::solve_lp"
problem_class = 3
arithmetic = "FloatPerIsa"
determinism = 3
supported_size = "vars <= 5_000"
fixtures = ["{IN_HASH}"]
limitations = ["LP only, no integer branch-and-bound"]

[admission.pin]
project = "franken_mine"
posture = "Depend"
features = []
gate = "GATE-SUITE-1"
fallback = "refuse RC-533"

[admission.pin.artifact]
kind = "Package"
id = "fmine-lp"
version = "0.1.0"

[admission.pin.owner]
crate_name = "frr-plan-solve"
section = "§18"
"#
        ),
    );
    let r3 = registry::run(&RegistryOptions {
        repo: ws3,
        target: "registries".into(),
    })
    .expect("run fmine-as-MILP plant");
    assert_eq!(r3.exit(), registry::EXIT_VIOLATIONS);
    assert_eq!(r3.rules(), rules_set(&[RULE_ADMISSION_CAPABILITY]));
    eprintln!(
        "[case 6] clean=0 violations; missing-field={:?}, linprog-highs={:?}, fmine-milp={:?}",
        r1.rules(),
        r2.rules(),
        r3.rules()
    );
}

/// Case 7: the committed r7 plan passes rules 34–37 with all four known answers.
#[test]
fn clean_r7_rules_34_37() {
    let (code, lines) = run_plan_check(&["--workspace", repo_root().to_str().unwrap()]);
    assert_eq!(code, Some(0), "committed plan must pass plan-check");
    let summary = lines.last().expect("summary line");
    assert_eq!(summary["violations"], 0, "summary={summary}");

    let r7 = &summary["facts"]["r7"];
    // Rule 34: 6 roots, 103 beads in union closure, 0 forbidden, workspace checked.
    assert_eq!(r7["rule34"]["roots"], 6, "r7={r7}");
    assert_eq!(r7["rule34"]["closure"], 103, "r7={r7}");
    assert_eq!(r7["rule34"]["forbidden_found"], 0, "r7={r7}");
    assert_eq!(r7["rule34"]["crates"]["workspace_checked"], true, "r7={r7}");

    // Rule 35: 18 DR suite rows, filer BD-0348.
    assert_eq!(r7["rule35"]["rows"], 18, "r7={r7}");
    assert_eq!(r7["rule35"]["filers"], serde_json::json!(["BD-0348"]));

    // Rule 36: 53 shared-vocabulary types (29 enums, 24 structs) + 2 commented wire enums.
    assert_eq!(r7["rule36"]["types"], 53, "r7={r7}");
    assert_eq!(r7["rule36"]["enums"], 29, "r7={r7}");
    assert_eq!(r7["rule36"]["structs"], 24, "r7={r7}");
    assert_eq!(r7["rule36"]["wire_commented"], 2, "r7={r7}");

    // Rule 37: 0 retired phrase hits, 3/3 P-13 acceptance fixtures present.
    assert_eq!(r7["rule37"]["retired_hits"], 0, "r7={r7}");
    assert_eq!(r7["rule37"]["p13_fixtures"], 3, "r7={r7}");
    assert_eq!(r7["rule37"]["p13_expected"], 3, "r7={r7}");
    eprintln!("[case 7] clean r7 rules 34–37 verified: {r7}");
}
