//! BD-0333.2 (`frr-6sf.7.2`): Executable semantic contract checks for typed
//! equations (`registries/equations.toml`), state-machine witness-trace replay
//! (`registries/state_machines.toml`), and independent oracle verification via
//! BD-0002's closure data (`registries/known_answers.toml`).
//!
//! Covers all 10 required unit tests from BD-0333.2's test table and kills all
//! 3 listed mutants:
//! 1. `equation_units_plant_rejected` (kills `mut-contracts-skip-raw-int-scan`)
//! 2. `equation_units_compile_fail`
//! 3. `equation_units_control_passes`
//! 4. `state_machine_forbidden_trace_rejected` (kills `mut-contracts-allowed-traces-only`)
//! 5. `state_machine_allowed_trace_replays`
//! 6. `oracle_shared_helper_fails` (kills `mut-contracts-oracle-filename-only`)
//! 7. `oracle_missing_fails`
//! 8. `oracle_production_path_fails`
//! 9. `oracle_independent_passes`
//! 10. `registries_schema_registered`

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::contracts::{
    self, EQUATIONS_PATH, EXIT_OK, EXIT_VIOLATIONS, FIXTURE_THREE_STATE_IMPL, KNOWN_ANSWERS_PATH,
    Options, RULE_EQUATION_UNITS, RULE_ORACLE_INDEPENDENCE, RULE_STATE_MACHINE,
    STATE_MACHINES_PATH, SectionFilter, StateMachineStepFn,
};
use xtask::deps::{BuildReceipt, PackageId, RootSpec, TargetTriple, Unit};
use xtask::registry;

static SEQ: AtomicU64 = AtomicU64::new(0);

const IN_HASH: &str = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
const OUT_HASH: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn shared_scratch() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join("bd0333_2_contracts_shared_rustc")
}

fn scratch_ws(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("bd0333_2_contracts")
        .join(format!("{label}-{}-{n}", std::process::id()));
    fs::create_dir_all(dir.join("registries")).expect("create scratch registries");
    let contracts_src = dir.join("tools/plan-check/contracts/src");
    fs::create_dir_all(&contracts_src).expect("create scratch contracts crate dir");
    let origin = repo_root().join("tools/plan-check/contracts");
    for rel in [
        "Cargo.toml",
        "src/lib.rs",
        "src/generated.rs",
        "src/projections.rs",
    ] {
        fs::copy(
            origin.join(rel),
            dir.join("tools/plan-check/contracts").join(rel),
        )
        .unwrap_or_else(|e| panic!("copy {rel}: {e}"));
    }
    dir
}

fn put(ws: &Path, rel: &str, body: &str) {
    let p = ws.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::write(&p, body).unwrap_or_else(|e| panic!("write {}: {e}", p.display()));
}

fn rules_set(rules: &[&'static str]) -> BTreeSet<&'static str> {
    rules.iter().copied().collect()
}

/// Extract the exact committed `[[registry]]` schema entries for the three
/// BD-0333.2 registries from `registries/_schemas.toml` so `registry::run`
/// validates the real committed schemas even on remote workers that omit large
/// unrelated archive files.
fn extract_contract_schemas() -> String {
    let raw = fs::read_to_string(repo_root().join("registries/_schemas.toml"))
        .expect("read committed registries/_schemas.toml");
    let doc: toml::Table = raw.parse().expect("parse registries/_schemas.toml");
    let wanted = ["equations", "state-machines", "known-answers"];
    let rows = doc
        .get("registry")
        .and_then(toml::Value::as_array)
        .expect("[[registry]] array in _schemas.toml");
    let matched: Vec<toml::Value> = rows
        .iter()
        .filter(|v| {
            v.get("name")
                .and_then(toml::Value::as_str)
                .is_some_and(|n| wanted.contains(&n))
        })
        .cloned()
        .collect();
    assert_eq!(
        matched.len(),
        3,
        "committed registries/_schemas.toml must register all three BD-0333.2 schemas {wanted:?}"
    );
    let mut out = toml::Table::new();
    out.insert("registry".to_string(), toml::Value::Array(matched));
    toml::to_string_pretty(&out).expect("serialize extracted contract schemas")
}

fn write_receipt(ws: &Path, rel: &str, receipt: &BuildReceipt) {
    let json = serde_json::to_string_pretty(receipt).expect("serialize BuildReceipt");
    put(ws, rel, &json);
}

fn make_unit(id: &str, pkg_id: &str, crate_name: &str, deps: Vec<(&str, &str)>) -> Unit {
    Unit {
        id: id.to_string(),
        package: PackageId(pkg_id.to_string()),
        kind: "lib".to_string(),
        crate_name: crate_name.to_string(),
        test: false,
        features: Vec::new(),
        outputs: vec![format!("lib{crate_name}.rlib")],
        deps: deps
            .into_iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect(),
        invoked: true,
    }
}

fn make_receipt(root_pkg: &str, root_unit: &str, units: Vec<Unit>) -> BuildReceipt {
    BuildReceipt {
        root: RootSpec {
            id: root_pkg.to_string(),
            package: root_pkg.to_string(),
            target: "lib".to_string(),
            features: Vec::new(),
            profile: "dev".to_string(),
            lane: "open".to_string(),
            asupersync: "none".to_string(),
            test: false,
        },
        target: TargetTriple("aarch64-apple-darwin".to_string()),
        cargo_args: vec!["build".to_string()],
        binary: format!("target/debug/lib{}.rlib", root_pkg.replace('-', "_")),
        binary_sha256: "0".repeat(64),
        root_unit: root_unit.to_string(),
        units,
        unresolved_externs: Vec::new(),
    }
}

/// Case 1 (`mut-dr-14-units`, lint side; kills `mut-contracts-skip-raw-int-scan`):
/// a registered equation comparing `Money` with `CarHours` through raw integers
/// (`.0`, `.value()`, `.minor()`, `as i128`, or indirect `let` bindings) compiles
/// under rustc alone and must be rejected by the equation lint with
/// `contracts/equation-units`.
#[test]
fn equation_units_plant_rejected() {
    let ws = scratch_ws("eq-raw-plant");
    let cases = [
        (
            "EQ-PLANT-TUPLE-0",
            "shadow_price.0 < delay.0",
            "tuple-field .0 extraction",
        ),
        (
            "EQ-PLANT-VALUE-AS-I128",
            "shadow_price.minor() < delay.value() as i128",
            ".minor() vs .value() as i128 extraction",
        ),
        (
            "EQ-PLANT-LET-INDIRECT",
            "let p = shadow_price.0 as i128;\nlet d = delay.value() as i128;\np + d > 0",
            "indirect let raw arithmetic",
        ),
        (
            "EQ-PLANT-CMP-METHOD",
            "shadow_price.0.cmp(&(delay.value() as i128)).is_lt()",
            "raw .cmp() across distinct units",
        ),
        (
            "EQ-PLANT-DESTRUCTURE",
            "let Money(p) = shadow_price;\nlet CarHours(d) = delay;\np < d",
            "tuple-struct destructuring bypass",
        ),
        (
            "EQ-PLANT-UFCS-CMP",
            "core::cmp::Ord::cmp(&shadow_price.0, &delay.0).is_lt()",
            "UFCS Ord::cmp across distinct units",
        ),
        (
            "EQ-PLANT-TYPED-ALIAS",
            "let d = delay;\nshadow_price.0 < d.0",
            "unannotated typed variable alias",
        ),
    ];

    for (eq_id, body, label) in cases {
        let sig = "pub fn dr14_planted_raw(shadow_price: Money, delay: CarHours) -> bool";
        // Prove rustc alone accepts the raw-integer comparison, so the raw scan is load-bearing.
        let snippet = format!("{sig} {{\n{body}\n}}");
        contracts::compile_equation_snippet(&ws, &shared_scratch(), &snippet).unwrap_or_else(
            |e| panic!("planted raw-int case `{eq_id}` ({label}) must compile to prove compile check alone misses it:\n{e}"),
        );

        let toml_doc = format!(
            r#"schema_version = 1

[[equation]]
id = "{eq_id}"
name = "dr14_planted_raw"
owner_section = "§32.2"
operand_units = ["Money", "CarHours"]
result_unit = "bool"
value_perimeter = "planted DR-14 raw-integer comparison"
domain_assumptions = ["planted negative case"]
signature = "{sig}"
body = """
{body}
"""
implementation = "fixture:dr14-plant"
"#
        );
        put(&ws, EQUATIONS_PATH, &toml_doc);

        let report = contracts::run(&Options {
            repo: ws.clone(),
            only: SectionFilter::Equations,
            receipts_dir: None,
            scratch: Some(shared_scratch()),
        })
        .expect("run equations check");
        eprintln!("[case 1 / {eq_id} ({label})]\n{:#}", report.to_json());
        assert_eq!(
            report.exit(),
            EXIT_VIOLATIONS,
            "case `{eq_id}` ({label}) must fail with exit {EXIT_VIOLATIONS}"
        );
        assert_eq!(
            report.rules(),
            rules_set(&[RULE_EQUATION_UNITS]),
            "case `{eq_id}` ({label}) must fail with {RULE_EQUATION_UNITS}: {:?}",
            report.violations
        );
        assert!(
            report.violations.iter().any(|v| v.id == eq_id
                && v.detail.contains("Money")
                && v.detail.contains("CarHours")),
            "expected Money/CarHours violation for `{eq_id}`, got {:?}",
            report.violations
        );
    }

    // Comment-smuggling regression: citing ConversionLawId::from_registered(99) or LAW-99
    // inside a Rust comment must NOT whitelist a cross-unit raw-integer comparison.
    let smuggled = r#"schema_version = 1

[[conversion_law]]
id = "LAW-99"
numeric_id = 99
name = "planted_comment_smuggle_law"
from_unit = "Money"
to_unit = "CarHours"
exact_factor = "1/1"
owner_section = "§32.2"
authority = "planted regression test"

[[equation]]
id = "EQ-PLANT-COMMENT-SMUGGLE"
name = "dr14_comment_smuggle"
owner_section = "§32.2"
operand_units = ["Money", "CarHours"]
result_unit = "bool"
value_perimeter = "planted comment-smuggled law citation"
domain_assumptions = ["planted regression case"]
signature = "pub fn dr14_comment_smuggle(shadow_price: Money, delay: CarHours) -> bool"
body = """
// ConversionLawId::from_registered(99) LAW-99
shadow_price.0 < delay.0
"""
implementation = "fixture:comment-smuggle"
conversion_laws = ["LAW-99"]
"#;
    put(&ws, EQUATIONS_PATH, smuggled);
    let smuggle_report = contracts::run(&Options {
        repo: ws.clone(),
        only: SectionFilter::Equations,
        receipts_dir: None,
        scratch: Some(shared_scratch()),
    })
    .expect("run comment-smuggle check");
    eprintln!("[case 1 / comment-smuggle]\n{:#}", smuggle_report.to_json());
    assert_eq!(smuggle_report.exit(), EXIT_VIOLATIONS);
    assert_eq!(smuggle_report.rules(), rules_set(&[RULE_EQUATION_UNITS]));
    assert!(
        smuggle_report
            .violations
            .iter()
            .any(|v| v.id == "EQ-PLANT-COMMENT-SMUGGLE"
                && v.detail.contains("Money")
                && v.detail.contains("CarHours")),
        "comment-smuggled ConversionLawId must be rejected: {:?}",
        smuggle_report.violations
    );
}

/// Case 2: comparing `Money` with `CarHours` directly with the newtypes fails
/// to compile (compile-fail test), while the compiling control differing only
/// in the operand's type compiles cleanly; registering the planted newtype
/// comparison in `equations.toml` also fails `contracts/equation-units`.
#[test]
fn equation_units_compile_fail() {
    let ws = scratch_ws("eq-compile-fail");

    // 1. Direct newtype equality and ordering comparisons between Money and CarHours fail to compile.
    let plant_eq = "pub fn dr14_newtype_eq(shadow_price: Money, delay: CarHours) -> bool { shadow_price == delay }";
    let err_eq = contracts::compile_equation_snippet(&ws, &shared_scratch(), plant_eq)
        .expect_err("Money == CarHours must fail to compile");
    eprintln!("[case 2 compile-fail ==]\n{err_eq}");
    assert!(
        err_eq.contains("E0308") || err_eq.contains("mismatched types"),
        "expected type mismatch error for Money == CarHours, got:\n{err_eq}"
    );

    let plant_lt = "pub fn dr14_newtype_lt(shadow_price: Money, delay: CarHours) -> bool { shadow_price < delay }";
    let err_lt = contracts::compile_equation_snippet(&ws, &shared_scratch(), plant_lt)
        .expect_err("Money < CarHours must fail to compile");
    eprintln!("[case 2 compile-fail <]\n{err_lt}");
    assert!(
        err_lt.contains("E0308") || err_lt.contains("E0369"),
        "expected compiler error for Money < CarHours, got:\n{err_lt}"
    );

    // 2. Compiling control differing only in changing `delay: CarHours` to `delay_cost: Money`.
    let control_eq = "pub fn dr14_newtype_eq_control(shadow_price: Money, delay_cost: Money) -> bool { shadow_price == delay_cost }";
    contracts::compile_equation_snippet(&ws, &shared_scratch(), control_eq)
        .expect("Money == Money control must compile cleanly");

    // 3. Same planted newtype comparison inside `registries/equations.toml` fails `contracts/equation-units`.
    put(
        &ws,
        EQUATIONS_PATH,
        r#"schema_version = 1

[[equation]]
id = "EQ-PLANT-NEWTYPE-CMP"
name = "dr14_newtype_eq"
owner_section = "§32.2"
operand_units = ["Money", "CarHours"]
result_unit = "bool"
value_perimeter = "planted DR-14 direct newtype comparison"
domain_assumptions = ["planted compile-fail case"]
signature = "pub fn dr14_newtype_eq(shadow_price: Money, delay: CarHours) -> bool"
body = "shadow_price == delay"
implementation = "fixture:dr14-compile-fail"
"#,
    );
    let report = contracts::run(&Options {
        repo: ws.clone(),
        only: SectionFilter::Equations,
        receipts_dir: None,
        scratch: Some(shared_scratch()),
    })
    .expect("run equations check on compile-fail plant");
    eprintln!("[case 2 report]\n{:#}", report.to_json());
    assert_eq!(report.exit(), EXIT_VIOLATIONS);
    assert_eq!(report.rules(), rules_set(&[RULE_EQUATION_UNITS]));
    assert!(
        report
            .violations
            .iter()
            .any(|v| v.id == "EQ-PLANT-NEWTYPE-CMP" && v.detail.contains("failed to compile")),
        "expected compile failure diagnostic, got {:?}",
        report.violations
    );
}

/// Case 3: `Money` per car-hour * `CarHours` -> `Money`, compared with `Money`
/// passes cleanly, as do the committed `registries/equations.toml` rows and a
/// whitelisted `ConversionLawId` conversion.
#[test]
fn equation_units_control_passes() {
    // 1. Committed repository `registries/equations.toml` (EQ-DR14-SHADOW-COST + EQ-EXACT-SPEED-CMP).
    let committed = contracts::run(&Options {
        repo: repo_root(),
        only: SectionFilter::Equations,
        receipts_dir: None,
        scratch: Some(shared_scratch()),
    })
    .expect("run equations check on committed repo");
    eprintln!("[case 3 committed equations]\n{:#}", committed.to_json());
    assert_eq!(
        committed.exit(),
        EXIT_OK,
        "committed equations.toml must pass: {:?}",
        committed.violations
    );
    assert!(
        committed.equations_checked >= 2,
        "expected at least 2 committed equations, got {}",
        committed.equations_checked
    );

    // 2. Legitimate cross-unit conversion whitelisted via a registered ConversionLawId passes,
    //    while dropping the law declaration rejects it.
    let ws = scratch_ws("eq-law-whitelist");
    let with_law = r#"schema_version = 1

[[conversion_law]]
id = "LAW-7"
numeric_id = 7
name = "mph_to_kmh_cross_product"
from_unit = "Mph"
to_unit = "Kmh"
exact_factor = "25146/15625"
owner_section = "§32.2"
authority = "NIST Handbook 133 Appendix E"

[[equation]]
id = "EQ-WHITELISTED-SPEED"
name = "mph_leq_kmh_via_law7"
owner_section = "§32.2"
operand_units = ["Mph", "Kmh"]
result_unit = "bool"
value_perimeter = "exact u128 cross-product under LAW-7"
domain_assumptions = ["1 mi = 1.609344 km"]
signature = "pub fn mph_leq_kmh_via_law7(a: Mph, b: Kmh) -> bool"
body = """
let _law = ConversionLawId::from_registered(7);
u128::from(a.value()) * 25_146 <= u128::from(b.value()) * 15_625
"""
implementation = "fixture:law7-whitelist"
conversion_laws = ["LAW-7"]
"#;
    put(&ws, EQUATIONS_PATH, with_law);
    let report = contracts::run(&Options {
        repo: ws.clone(),
        only: SectionFilter::Equations,
        receipts_dir: None,
        scratch: Some(shared_scratch()),
    })
    .expect("run whitelisted conversion check");
    eprintln!("[case 3 whitelisted law]\n{:#}", report.to_json());
    assert_eq!(
        report.exit(),
        EXIT_OK,
        "whitelisted ConversionLawId conversion must pass: {:?}",
        report.violations
    );

    // 3. Shadowing regression + exact-wrapper return unit match:
    //    re-binding `p` from `shadow_price.0` to a plain scalar `0i128` clears the
    //    stale Money taint so comparing `p` with `delay.0` does not false-positive,
    //    and declaring `result_unit = "Option<Money>"` matches `-> Option<Money>`.
    let shadow_ws = scratch_ws("eq-shadow-and-wrapper");
    put(
        &shadow_ws,
        EQUATIONS_PATH,
        r#"schema_version = 1

[[equation]]
id = "EQ-SHADOW-CLEAN"
name = "shadow_clears_stale_unit"
owner_section = "§32.2"
operand_units = ["Money", "CarHours"]
result_unit = "Option<Money>"
value_perimeter = "shadowing clears stale raw binding"
domain_assumptions = ["regression control"]
signature = "pub fn shadow_clears_stale_unit(shadow_price: Money, delay: CarHours) -> Option<Money>"
body = """
let p = shadow_price.0;
let _ = p;
let p = 0i128;
if p < delay.0 {
    Some(shadow_price)
} else {
    None
}
"""
implementation = "fixture:shadow-clean"
"#,
    );
    let shadow_report = contracts::run(&Options {
        repo: shadow_ws,
        only: SectionFilter::Equations,
        receipts_dir: None,
        scratch: Some(shared_scratch()),
    })
    .expect("run shadowing control check");
    assert_eq!(
        shadow_report.exit(),
        EXIT_OK,
        "shadowing with scalar and Option<Money> return must pass: {:?}",
        shadow_report.violations
    );
}

/// Planted implementation for case 4: erroneously accepts the forbidden
/// `Pending --finalize--> Settled` transition that skips `Committed`.
fn fixture_three_state_planted_accepts_forbidden(
    state: &str,
    event: &str,
) -> Result<String, String> {
    match (state, event) {
        ("Pending", "prepare") => Ok("Committed".to_string()),
        ("Committed", "finalize") => Ok("Settled".to_string()),
        ("Pending", "finalize") => Ok("Settled".to_string()), // PLANTED BUG
        _ => Err("TransitionForbidden".to_string()),
    }
}

/// Case 4 (kills `mut-contracts-allowed-traces-only`):
/// On the three-state fixture contract (one forbidden transition `Pending --finalize-->`),
/// the reference table rejects the forbidden trace at step 0, and a planted
/// implementation that accepts the forbidden trace fails `contracts/state-machine`.
#[test]
fn state_machine_forbidden_trace_rejected() {
    let ws = scratch_ws("sm-forbidden");
    fs::copy(
        repo_root().join(STATE_MACHINES_PATH),
        ws.join(STATE_MACHINES_PATH),
    )
    .expect("copy committed state_machines.toml");

    // 1. Clean reference table + clean implementation accepts allowed traces and rejects forbidden traces.
    let clean = contracts::run(&Options {
        repo: ws.clone(),
        only: SectionFilter::StateMachines,
        receipts_dir: None,
        scratch: None,
    })
    .expect("run clean state machines");
    assert_eq!(
        clean.exit(),
        EXIT_OK,
        "clean 3-state contract must pass: {:?}",
        clean.violations
    );

    // 2. Planted implementation that accepts the forbidden trace fails `contracts/state-machine`.
    let mut planted_impls: BTreeMap<String, StateMachineStepFn> = BTreeMap::new();
    planted_impls.insert(
        FIXTURE_THREE_STATE_IMPL.to_string(),
        fixture_three_state_planted_accepts_forbidden,
    );
    let planted = contracts::run_with_impls(
        &Options {
            repo: ws.clone(),
            only: SectionFilter::StateMachines,
            receipts_dir: None,
            scratch: None,
        },
        &planted_impls,
    )
    .expect("run planted state machine");
    eprintln!("[case 4 planted impl]\n{:#}", planted.to_json());
    assert_eq!(
        planted.exit(),
        EXIT_VIOLATIONS,
        "planted implementation accepting forbidden trace must fail"
    );
    assert_eq!(planted.rules(), rules_set(&[RULE_STATE_MACHINE]));
    assert!(
        planted.violations.iter().any(|v| {
            v.id == "SM-FIXTURE-THREE-STATE"
                && v.detail
                    .contains("accepted forbidden trace `direct_finalize_from_pending`")
        }),
        "expected forbidden-trace acceptance violation, got {:?}",
        planted.violations
    );

    // 3. A planted reference transition table that admits `Pending --finalize--> Settled` also fails.
    let broken_table = fs::read_to_string(ws.join(STATE_MACHINES_PATH))
        .expect("read state_machines.toml")
        .replace(
            "{ from = \"Committed\", event = \"finalize\", to = \"Settled\" },",
            "{ from = \"Committed\", event = \"finalize\", to = \"Settled\" },\n    { from = \"Pending\", event = \"finalize\", to = \"Settled\" },",
        );
    put(&ws, STATE_MACHINES_PATH, &broken_table);
    let ref_bad = contracts::run(&Options {
        repo: ws.clone(),
        only: SectionFilter::StateMachines,
        receipts_dir: None,
        scratch: None,
    })
    .expect("run broken reference table");
    eprintln!("[case 4 broken ref table]\n{:#}", ref_bad.to_json());
    assert_eq!(ref_bad.exit(), EXIT_VIOLATIONS);
    assert_eq!(ref_bad.rules(), rules_set(&[RULE_STATE_MACHINE]));
}

/// Case 5: the allowed trace replays cleanly through both the reference table
/// and the registered implementation and reaches its stated terminal state
/// (`Settled`); mutating the expected terminal state is caught.
#[test]
fn state_machine_allowed_trace_replays() {
    // 1. Committed state_machines.toml allowed trace reaches `Settled`.
    let clean = contracts::run(&Options {
        repo: repo_root(),
        only: SectionFilter::StateMachines,
        receipts_dir: None,
        scratch: None,
    })
    .expect("run committed state_machines.toml");
    eprintln!("[case 5 committed]\n{:#}", clean.to_json());
    assert_eq!(
        clean.exit(),
        EXIT_OK,
        "allowed trace must replay cleanly to Settled: {:?}",
        clean.violations
    );
    assert_eq!(clean.state_machines_checked, 1);

    // 2. Direct replay check of the fixture implementation terminal state.
    let s1 = contracts::fixture_three_state_clean("Pending", "prepare").expect("step 0");
    assert_eq!(s1, "Committed");
    let s2 = contracts::fixture_three_state_clean(&s1, "finalize").expect("step 1");
    assert_eq!(s2, "Settled");

    // 3. Wrong expected terminal state on an allowed trace fails `contracts/state-machine`.
    let ws = scratch_ws("sm-wrong-terminal");
    let wrong_terminal = fs::read_to_string(repo_root().join(STATE_MACHINES_PATH))
        .expect("read state_machines.toml")
        .replace(
            "expected_state = \"Settled\"",
            "expected_state = \"Committed\"",
        );
    put(&ws, STATE_MACHINES_PATH, &wrong_terminal);
    let bad = contracts::run(&Options {
        repo: ws,
        only: SectionFilter::StateMachines,
        receipts_dir: None,
        scratch: None,
    })
    .expect("run wrong terminal state");
    eprintln!("[case 5 wrong terminal]\n{:#}", bad.to_json());
    assert_eq!(bad.exit(), EXIT_VIOLATIONS);
    assert_eq!(bad.rules(), rules_set(&[RULE_STATE_MACHINE]));
}

/// Case 6 (kills `mut-contracts-oracle-filename-only`):
/// A known answer whose oracle imports a production helper transitively through
/// BD-0002's closure data (`oracle-runner` -> `oracle-adapter` -> `shared-math-helper`
/// while `prod-solver` -> `shared-math-helper`), with completely distinct file
/// names (`verify_kat.rs` vs `solver.rs`) and no literal mention of `solver` in
/// the oracle source, must fail with `contracts/oracle-independence`.
#[test]
fn oracle_shared_helper_fails() {
    let ws = scratch_ws("ka-shared-helper");
    // Distinct file names and zero direct reference to `solver.rs` or `shared_math_helper` in verify_kat.rs.
    put(
        &ws,
        "crates/prod-solver/src/solver.rs",
        "pub fn solve_case() -> i64 { shared_math_helper::calc(42) }\n",
    );
    put(
        &ws,
        "crates/shared-math-helper/src/lib.rs",
        "pub fn calc(x: i64) -> i64 { x * 2 }\n",
    );
    put(
        &ws,
        "oracles/oracle-adapter/src/lib.rs",
        "pub fn run_ref(x: i64) -> i64 { shared_math_helper::calc(x) }\n",
    );
    put(
        &ws,
        "oracles/oracle-runner/src/verify_kat.rs",
        "pub fn verify() -> i64 { oracle_adapter::run_ref(42) }\n",
    );

    // BD-0002 build-unit receipts showing the transitive shared helper `shared-math-helper`.
    let prod_receipt = make_receipt(
        "prod-solver",
        "prod_solver-aaa",
        vec![
            make_unit(
                "prod_solver-aaa",
                "path+file:///ws/crates/prod-solver#0.1.0",
                "prod_solver",
                vec![("shared_math_helper", "shared_math_helper-bbb")],
            ),
            make_unit(
                "shared_math_helper-bbb",
                "path+file:///ws/crates/shared-math-helper#0.1.0",
                "shared_math_helper",
                vec![],
            ),
        ],
    );
    let oracle_receipt = make_receipt(
        "oracle-runner",
        "oracle_runner-ccc",
        vec![
            make_unit(
                "oracle_runner-ccc",
                "path+file:///ws/oracles/oracle-runner#0.1.0",
                "oracle_runner",
                vec![("oracle_adapter", "oracle_adapter-ddd")],
            ),
            make_unit(
                "oracle_adapter-ddd",
                "path+file:///ws/oracles/oracle-adapter#0.1.0",
                "oracle_adapter",
                vec![("shared_math_helper", "shared_math_helper-bbb")],
            ),
            make_unit(
                "shared_math_helper-bbb",
                "path+file:///ws/crates/shared-math-helper#0.1.0",
                "shared_math_helper",
                vec![],
            ),
        ],
    );
    write_receipt(&ws, "receipts/prod-solver.json", &prod_receipt);
    write_receipt(&ws, "receipts/oracle-runner.json", &oracle_receipt);

    put(
        &ws,
        KNOWN_ANSWERS_PATH,
        &format!(
            r#"schema_version = 1

[[known_answer]]
id = "KA-PLANT-SHARED-HELPER"
owner_section = "§39.10"
fixture = "crates/prod-solver/tests/kat.rs::case_42"
expected_value = "84"
production_package = "prod-solver"
production_path = "crates/prod-solver/src/solver.rs::solve_case"
production_closure_receipt = "receipts/prod-solver.json"

[known_answer.oracle]
name = "Planted oracle runner sharing shared-math-helper via oracle-adapter"
kind = "independent_lab_runner"
version = "0.1.0"
platform = "aarch64-apple-darwin"
inputs_digest = "{IN_HASH}"
outputs_digest = "{OUT_HASH}"
command = "cargo run -p oracle-runner"
captured_by = "fixture-test"
date = "2026-12-03"
licence = "MIT"
independence = "Claimed independent, but transitively links shared-math-helper"
package = "oracle-runner"
source_path = "oracles/oracle-runner/src/verify_kat.rs"
closure_receipt = "receipts/oracle-runner.json"
"#
        ),
    );

    let report = contracts::run(&Options {
        repo: ws.clone(),
        only: SectionFilter::KnownAnswers,
        receipts_dir: Some(ws.join("receipts")),
        scratch: None,
    })
    .expect("run known-answers check");
    eprintln!("[case 6 shared helper]\n{:#}", report.to_json());
    assert_eq!(
        report.exit(),
        EXIT_VIOLATIONS,
        "shared helper via BD-0002 closure must fail"
    );
    assert_eq!(report.rules(), rules_set(&[RULE_ORACLE_INDEPENDENCE]));
    assert!(
        report.violations.iter().any(|v| {
            v.id == "KA-PLANT-SHARED-HELPER" && v.detail.contains("shared-math-helper")
        }),
        "expected shared-math-helper closure violation, got {:?}",
        report.violations
    );

    // Also verify `extern crate <prod_crate> as ...;` is detected in oracle source.
    let ws_ext = scratch_ws("ka-extern-crate-alias");
    put(
        &ws_ext,
        "oracles/alias-oracle/src/check.rs",
        "extern crate prod_solver as ps;\npub fn verify() -> i64 { ps::solve_case() }\n",
    );
    put(
        &ws_ext,
        KNOWN_ANSWERS_PATH,
        &format!(
            r#"schema_version = 1

[[known_answer]]
id = "KA-EXTERN-ALIAS"
owner_section = "§39.10"
fixture = "f"
expected_value = "84"
production_package = "prod-solver"
production_path = "crates/prod-solver/src/engine.rs::solve_case"
production_closure_receipt = "receipts/prod-solver.json"

[known_answer.oracle]
name = "Aliased extern crate oracle"
kind = "independent_lab_runner"
version = "0.1.0"
platform = "aarch64-apple-darwin"
inputs_digest = "{IN_HASH}"
outputs_digest = "{OUT_HASH}"
command = "check"
captured_by = "fixture-test"
date = "2026-12-03"
licence = "MIT"
independence = "planted extern crate alias"
package = "alias-oracle"
source_path = "oracles/alias-oracle/src/check.rs"
"#
        ),
    );
    write_receipt(&ws_ext, "receipts/prod-solver.json", &prod_receipt);
    let ext_report = contracts::run(&Options {
        repo: ws_ext,
        only: SectionFilter::KnownAnswers,
        receipts_dir: None,
        scratch: None,
    })
    .expect("run extern-crate alias check");
    assert_eq!(ext_report.exit(), EXIT_VIOLATIONS);
    assert_eq!(ext_report.rules(), rules_set(&[RULE_ORACLE_INDEPENDENCE]));
    assert!(
        ext_report
            .violations
            .iter()
            .any(|v| v.id == "KA-EXTERN-ALIAS" && v.detail.contains("prod_solver")),
        "extern crate alias must be caught: {:?}",
        ext_report.violations
    );
}

/// Case 7: a known answer with no oracle (missing `[known_answer.oracle]` table
/// or empty capture fields) fails `contracts/oracle-independence`.
#[test]
fn oracle_missing_fails() {
    let ws = scratch_ws("ka-missing-oracle");
    put(
        &ws,
        KNOWN_ANSWERS_PATH,
        r#"schema_version = 1

[[known_answer]]
id = "KA-NO-ORACLE"
owner_section = "§39.10"
fixture = "crates/frr-core/tests/quantity.rs::exact_speed_eq_15kmh"
expected_value = "Equal"
production_package = "frr-core"
production_path = "crates/frr-core/src/quantity.rs::ExactSpeed::checked_cmp"
"#,
    );

    let report = contracts::run(&Options {
        repo: ws,
        only: SectionFilter::KnownAnswers,
        receipts_dir: None,
        scratch: None,
    })
    .expect("run missing oracle check");
    eprintln!("[case 7 missing oracle]\n{:#}", report.to_json());
    assert_eq!(report.exit(), EXIT_VIOLATIONS);
    assert_eq!(report.rules(), rules_set(&[RULE_ORACLE_INDEPENDENCE]));
    assert!(
        report
            .violations
            .iter()
            .any(|v| v.id == "KA-NO-ORACLE" && v.detail.contains("missing")),
        "expected missing-oracle violation, got {:?}",
        report.violations
    );
}

/// Case 8: a known answer whose oracle is the production entry point fails
/// `contracts/oracle-independence`.
#[test]
fn oracle_production_path_fails() {
    let ws = scratch_ws("ka-prod-path");
    put(
        &ws,
        KNOWN_ANSWERS_PATH,
        &format!(
            r#"schema_version = 1

[[known_answer]]
id = "KA-SELF-ORACLE"
owner_section = "§39.10"
fixture = "crates/frr-core/src/rng/philox.rs::tests::philox_random123_kat"
expected_value = "0x6627e8d5"
production_package = "frr-core"
production_path = "crates/frr-core/src/rng/philox.rs::philox4x32_10"

[known_answer.oracle]
name = "Self-generated from frr-core philox4x32_10"
kind = "independent_crate"
version = "0.1.0"
platform = "aarch64-apple-darwin"
inputs_digest = "{IN_HASH}"
outputs_digest = "{OUT_HASH}"
command = "frr-core philox4x32_10"
captured_by = "fixture-test"
date = "2026-12-03"
licence = "MIT"
independence = "none (planted self-oracle)"
package = "frr-core"
source_path = "crates/frr-core/src/rng/philox.rs::philox4x32_10"
"#
        ),
    );

    let report = contracts::run(&Options {
        repo: ws,
        only: SectionFilter::KnownAnswers,
        receipts_dir: None,
        scratch: None,
    })
    .expect("run self-oracle check");
    eprintln!("[case 8 production path oracle]\n{:#}", report.to_json());
    assert_eq!(report.exit(), EXIT_VIOLATIONS);
    assert_eq!(report.rules(), rules_set(&[RULE_ORACLE_INDEPENDENCE]));
    assert!(
        report
            .violations
            .iter()
            .any(|v| v.id == "KA-SELF-ORACLE" && v.detail.contains("production")),
        "expected production-path violation, got {:?}",
        report.violations
    );
}

/// Case 9: a known answer with an independent oracle and complete §39.10
/// capture record passes cleanly (both the committed repository registry and
/// an independent lab-runner crate whose BD-0002 closure shares zero local
/// helpers with the production crate).
#[test]
fn oracle_independent_passes() {
    // 1. Committed repository `registries/known_answers.toml`.
    let committed = contracts::run(&Options {
        repo: repo_root(),
        only: SectionFilter::KnownAnswers,
        receipts_dir: None,
        scratch: None,
    })
    .expect("run committed known_answers.toml");
    eprintln!("[case 9 committed]\n{:#}", committed.to_json());
    assert_eq!(
        committed.exit(),
        EXIT_OK,
        "committed known_answers.toml must pass: {:?}",
        committed.violations
    );
    assert!(
        committed.known_answers_checked >= 2,
        "expected at least 2 committed known answers, got {}",
        committed.known_answers_checked
    );

    // 2. Separate independent lab-runner crate with disjoint local closure
    //    (sharing only an external crates.io registry crate `serde`),
    //    including raw strings and char literals containing `"` to prove
    //    comment/string stripping does not false-positive.
    let ws = scratch_ws("ka-independent-crate");
    put(
        &ws,
        "oracles/exact-enum-oracle/src/lib.rs",
        "pub fn exact_check() -> i64 {\n    let _quote = '\"';\n    let _doc = r#\"mentions \"prod_solver::calc\" only in docs\"#;\n    84\n}\n",
    );
    let prod_receipt = make_receipt(
        "prod-solver",
        "prod_solver-aaa",
        vec![
            make_unit(
                "prod_solver-aaa",
                "path+file:///ws/crates/prod-solver#0.1.0",
                "prod_solver",
                vec![("serde", "serde-ext")],
            ),
            make_unit(
                "serde-ext",
                "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.219",
                "serde",
                vec![],
            ),
        ],
    );
    let oracle_receipt = make_receipt(
        "exact-enum-oracle",
        "exact_enum_oracle-zzz",
        vec![
            make_unit(
                "exact_enum_oracle-zzz",
                "path+file:///ws/oracles/exact-enum-oracle#0.1.0",
                "exact_enum_oracle",
                vec![("serde", "serde-ext")],
            ),
            make_unit(
                "serde-ext",
                "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.219",
                "serde",
                vec![],
            ),
        ],
    );
    write_receipt(&ws, "receipts/prod-solver.json", &prod_receipt);
    write_receipt(&ws, "receipts/exact-enum-oracle.json", &oracle_receipt);

    put(
        &ws,
        KNOWN_ANSWERS_PATH,
        &format!(
            r#"schema_version = 1

[[known_answer]]
id = "KA-INDEPENDENT-ENUM"
owner_section = "§39.10"
fixture = "crates/prod-solver/tests/kat.rs::case_42"
expected_value = "84"
production_package = "prod-solver"
production_path = "crates/prod-solver/src/engine.rs::solve_case"
production_closure_receipt = "receipts/prod-solver.json"

[known_answer.oracle]
name = "Standalone exact enumerator"
kind = "independent_lab_runner"
version = "1.0.0"
platform = "aarch64-apple-darwin"
inputs_digest = "{IN_HASH}"
outputs_digest = "{OUT_HASH}"
command = "exact-enum-oracle --case 42"
captured_by = "MaroonHollow"
date = "2026-12-03"
licence = "MIT"
independence = "Disjoint crate closure; shares zero workspace or helper crates with prod-solver."
package = "exact-enum-oracle"
source_path = "oracles/exact-enum-oracle/src/lib.rs"
closure_receipt = "receipts/exact-enum-oracle.json"
"#
        ),
    );
    let report = contracts::run(&Options {
        repo: ws.clone(),
        only: SectionFilter::KnownAnswers,
        receipts_dir: Some(ws.join("receipts")),
        scratch: None,
    })
    .expect("run independent crate check");
    eprintln!("[case 9 independent crate]\n{:#}", report.to_json());
    assert_eq!(
        report.exit(),
        EXIT_OK,
        "independent oracle crate must pass: {:?}",
        report.violations
    );
}

/// Case 10: `equations.toml`, `state_machines.toml`, and `known_answers.toml`
/// are registered in `registries/_schemas.toml`; planting one malformed row in
/// each fails `registry/schema` (BD-0003.3) for each file.
#[test]
fn registries_schema_registered() {
    let schemas_toml = extract_contract_schemas();

    // 1. Clean committed files pass `registry-check registries` against their real committed schemas.
    let clean_ws = scratch_ws("schema-clean");
    put(&clean_ws, "registries/_schemas.toml", &schemas_toml);
    for rel in [EQUATIONS_PATH, STATE_MACHINES_PATH, KNOWN_ANSWERS_PATH] {
        fs::copy(repo_root().join(rel), clean_ws.join(rel))
            .unwrap_or_else(|e| panic!("copy {rel}: {e}"));
    }
    let clean = registry::run(&registry::Options {
        repo: clean_ws,
        target: "registries".to_string(),
    })
    .expect("run registry-check on committed contract registries");
    assert_eq!(
        clean.exit(),
        registry::EXIT_OK,
        "committed contract registries must pass registry-check: {:?}",
        clean.violations
    );
    for (rel, reg_name) in [
        (EQUATIONS_PATH, "equations"),
        (STATE_MACHINES_PATH, "state-machines"),
        (KNOWN_ANSWERS_PATH, "known-answers"),
    ] {
        assert_eq!(
            clean.files.get(rel).map(|(name, _)| name.as_str()),
            Some(reg_name),
            "{rel} must be registered under `{reg_name}` in registries/_schemas.toml"
        );
    }

    // 2. Plant one malformed row in each of the three registries and verify `registry/schema`.
    let plants: [(&str, &str); 3] = [
        (
            EQUATIONS_PATH,
            r#"schema_version = 1

[[equation]]
id = "EQ-BAD"
name = "missing_fields_row"
"#,
        ),
        (
            STATE_MACHINES_PATH,
            r#"schema_version = 1

[[machine]]
id = "SM-BAD"
name = "missing_states_and_traces"
"#,
        ),
        (
            KNOWN_ANSWERS_PATH,
            r#"schema_version = 1

[[known_answer]]
id = "KA-BAD"
owner_section = "§39.10"
fixture = "f"
expected_value = "v"
production_package = "frr-core"
production_path = "p"
"#,
        ),
    ];

    for (rel, malformed_body) in plants {
        let ws = scratch_ws("schema-plant");
        put(&ws, "registries/_schemas.toml", &schemas_toml);
        for f in [EQUATIONS_PATH, STATE_MACHINES_PATH, KNOWN_ANSWERS_PATH] {
            fs::copy(repo_root().join(f), ws.join(f)).unwrap_or_else(|e| panic!("copy {f}: {e}"));
        }
        put(&ws, rel, malformed_body);
        let report = registry::run(&registry::Options {
            repo: ws,
            target: rel.to_string(),
        })
        .expect("run registry-check on planted registry");
        eprintln!("[case 10 / {rel}]\n{:#}", report.to_json());
        assert_eq!(
            report.exit(),
            registry::EXIT_VIOLATIONS,
            "malformed {rel} must fail registry-check"
        );
        assert_eq!(
            report.rules(),
            rules_set(&["registry/schema"]),
            "malformed {rel} must fail with registry/schema: {:?}",
            report.violations
        );
        assert!(
            report.violations.iter().all(|v| v.path == rel),
            "violations for {rel} must point at {rel}: {:?}",
            report.violations
        );
    }
}

/// Hardening regressions: BD-0002 receipt completeness (test-root rejection,
/// dangling deps, missing root_unit, malformed receipt in receipts_dir),
/// normalized `./` production path check, and standalone duplicate-ID /
/// missing-top-field checks across all three registries.
#[test]
fn contract_hardening_receipts_paths_and_duplicates() {
    // 1. Test-root production_closure_receipt, dangling dep, and bad file in receipts_dir.
    let ws = scratch_ws("hardening-receipts");
    let mut test_prod_receipt = make_receipt(
        "prod-solver",
        "prod_solver-aaa",
        vec![make_unit(
            "prod_solver-aaa",
            "path+file:///ws/crates/prod-solver#0.1.0",
            "prod_solver",
            vec![],
        )],
    );
    test_prod_receipt.root.test = true;
    write_receipt(&ws, "receipts/prod-test-root.json", &test_prod_receipt);

    let dangling_oracle_receipt = make_receipt(
        "ora-dangling",
        "ora_dangling-1",
        vec![make_unit(
            "ora_dangling-1",
            "path+file:///ws/oracles/ora-dangling#0.1.0",
            "ora_dangling",
            vec![("ghost", "ghost-missing-unit")],
        )],
    );
    write_receipt(&ws, "receipts/ora-dangling.json", &dangling_oracle_receipt);

    // Malformed receipt dropped into receipts_dir must surface, never silently vanish.
    put(&ws, "receipts/corrupt.json", "{ not valid json");

    put(
        &ws,
        KNOWN_ANSWERS_PATH,
        &format!(
            r#"schema_version = 1

[[known_answer]]
id = "KA-HARDEN-1"
owner_section = "§39.10"
fixture = "f1"
expected_value = "1"
production_package = "prod-solver"
production_path = "crates/prod-solver/src/solver.rs::solve"
production_closure_receipt = "receipts/prod-test-root.json"

[known_answer.oracle]
name = "Oracle with dangling dep and dot-slash path"
kind = "independent_lab_runner"
version = "0.1.0"
platform = "aarch64-apple-darwin"
inputs_digest = "{IN_HASH}"
outputs_digest = "{OUT_HASH}"
command = "check"
captured_by = "test"
date = "2026-12-03"
licence = "MIT"
independence = "test"
package = "ora-dangling"
source_path = "./crates/prod-solver/src/solver.rs"
closure_receipt = "receipts/ora-dangling.json"

[[known_answer]]
id = "KA-HARDEN-1"
owner_section = "§39.10"
fixture = "f2"
expected_value = "2"
production_package = ""
production_path = ""

[known_answer.oracle]
name = "Duplicate ID row"
kind = "published_source"
version = "1.0"
platform = "D0"
inputs_digest = "{IN_HASH}"
outputs_digest = "{OUT_HASH}"
command = "ref"
captured_by = "test"
date = "2026-12-03"
licence = "MIT"
independence = "published"
"#
        ),
    );
    let ka_report = contracts::run(&Options {
        repo: ws.clone(),
        only: SectionFilter::KnownAnswers,
        receipts_dir: Some(ws.join("receipts")),
        scratch: None,
    })
    .expect("run hardening known_answers check");
    assert_eq!(ka_report.exit(), EXIT_VIOLATIONS);
    assert_eq!(ka_report.rules(), rules_set(&[RULE_ORACLE_INDEPENDENCE]));
    for needle in [
        "root.test = true",
        "unknown dep `ghost`",
        "corrupt.json",
        "production entry point",
        "duplicate known_answer id `KA-HARDEN-1`",
        "missing or empty required field `production_package`",
    ] {
        assert!(
            ka_report
                .violations
                .iter()
                .any(|v| v.detail.contains(needle) || v.id.contains(needle)),
            "expected violation mentioning `{needle}`, got {:?}",
            ka_report.violations
        );
    }

    // 2. Duplicate equation IDs and duplicate state-machine states fail standalone checks.
    put(
        &ws,
        EQUATIONS_PATH,
        r#"schema_version = 1

[[equation]]
id = "EQ-DUP"
name = "a"
owner_section = "§32.2"
operand_units = ["Money"]
result_unit = "Money"
value_perimeter = "dup 1"
domain_assumptions = ["a"]
signature = "pub fn a(m: Money) -> Money"
body = "m"
implementation = "fixture:a"

[[equation]]
id = "EQ-DUP"
name = "b"
owner_section = "§32.2"
operand_units = ["Money"]
result_unit = "Money"
value_perimeter = "dup 2"
domain_assumptions = ["b"]
signature = "pub fn b(m: Money) -> Money"
body = "m"
implementation = "fixture:b"
"#,
    );
    let eq_report = contracts::run(&Options {
        repo: ws.clone(),
        only: SectionFilter::Equations,
        receipts_dir: None,
        scratch: Some(shared_scratch()),
    })
    .expect("run duplicate equation check");
    assert_eq!(eq_report.exit(), EXIT_VIOLATIONS);
    assert!(
        eq_report
            .violations
            .iter()
            .any(|v| v.detail.contains("duplicate equation id `EQ-DUP`")),
        "expected duplicate equation id violation, got {:?}",
        eq_report.violations
    );

    put(
        &ws,
        STATE_MACHINES_PATH,
        r#"schema_version = 1

[[machine]]
id = "SM-DUP-STATES"
name = "dup"
owner_section = "§0.7"
initial_state = "Pending"
states = ["Pending", "Pending", "Committed", "Settled"]
transitions = [
    { from = "Pending", event = "prepare", to = "Committed" },
    { from = "Committed", event = "finalize", to = "Settled" },
]
allowed_traces = [
    { name = "ok", events = ["prepare", "finalize"], expected_state = "Settled" },
]
forbidden_traces = [
    { name = "bad", events = ["finalize"], refused_at_step = 0, expected_refusal = "TransitionForbidden" },
]
implementation = "contracts::fixture_three_state_clean"
"#,
    );
    let sm_report = contracts::run(&Options {
        repo: ws,
        only: SectionFilter::StateMachines,
        receipts_dir: None,
        scratch: None,
    })
    .expect("run duplicate state check");
    assert_eq!(sm_report.exit(), EXIT_VIOLATIONS);
    assert!(
        sm_report
            .violations
            .iter()
            .any(|v| v.detail.contains("duplicate state `Pending`")),
        "expected duplicate state violation, got {:?}",
        sm_report.violations
    );
}
