//! BD-0333.1 (`frr-6sf.7.1`): Standalone shared-vocabulary contracts crate
//! (`tools/plan-check/contracts/`) with exhaustive, wildcard-free projections,
//! `plan-check contracts gen`, and `plan-check/rule-36`.
//!
//! Covers all 8 unit test cases from BD-0333.1's test table and kills all 3
//! listed mutants:
//! 1. `contracts_crate_builds`
//! 2. `contracts_erased_variant_fails`
//! 3. `contracts_ordinals_stable`
//! 4. `contracts_no_wildcard_arm` (kills emit-wildcard-arm mutant)
//! 5. `rule36_second_guarantee_kind` (kills case-insensitive type-name mutant)
//! 6. `rule36_missing_home`
//! 7. `rule36_expected_red_retired` (kills leave-expected-red-marker mutant)
//! 8. `rule36_clean_r7`

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

const PLAN: &str = "COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md";
const MANIFEST: &str = "tools/plan-check/fixtures/corpus.toml";
const SHARED_VOCAB: &str = "tools/plan-check/shared_vocabulary.toml";
const CONTRACTS_DIR: &str = "tools/plan-check/contracts";
const MARKER: &str = "marker = \"implemented by BD-0333\"\n";

static SEQ: AtomicU64 = AtomicU64::new(0);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fresh(tag: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("plan-check-r36-{tag}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn s(p: &Path) -> &str {
    p.to_str().expect("utf-8 path")
}

fn run_plan_check(args: &[&str]) -> (Option<i32>, String, Vec<Value>) {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("plan-check")
        .arg("--repo")
        .arg(root())
        .args(args)
        .output()
        .expect("spawn xtask plan-check");
    let stdout = String::from_utf8(o.stdout).expect("utf-8 stdout");
    let stderr = String::from_utf8_lossy(&o.stderr);
    if !stderr.is_empty() {
        eprintln!("[plan-check {args:?}] stderr:\n{stderr}");
    }
    let lines: Vec<Value> = stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("bad json line {l:?}: {e}")))
        .collect();
    (o.status.code(), stdout, lines)
}

fn run_rustc(args: &[&str]) -> Output {
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    Command::new(rustc)
        .args(args)
        .output()
        .expect("spawn rustc")
}

fn copy_contracts_crate(tag: &str) -> PathBuf {
    let dir = fresh(tag);
    let src_dir = dir.join("src");
    fs::create_dir_all(&src_dir).unwrap();
    let origin = root().join(CONTRACTS_DIR);
    for rel in [
        "Cargo.toml",
        "src/lib.rs",
        "src/generated.rs",
        "src/projections.rs",
    ] {
        fs::copy(origin.join(rel), dir.join(rel)).unwrap_or_else(|e| panic!("copy {rel}: {e}"));
    }
    dir
}

fn plan_text() -> String {
    fs::read_to_string(root().join(PLAN)).expect("read committed plan")
}

fn replace_once(text: &str, old: &str, new: &str) -> String {
    let n = text.matches(old).count();
    assert_eq!(n, 1, "expected 1 occurrence of {old:?}, found {n}");
    text.replacen(old, new, 1)
}

fn violations_of<'a>(lines: &'a [Value], rule: &str) -> Vec<&'a Value> {
    lines
        .iter()
        .filter(|l| l.get("rule").and_then(Value::as_str) == Some(rule))
        .collect()
}

fn summary(lines: &[Value]) -> &Value {
    lines.last().expect("plan-check summary line")
}

/// Case 1: generating the contracts crate from the committed round-7 plan
/// matches the checked-in `generated.rs`, passes wildcard checking on
/// `projections.rs`, and compiles cleanly with `#![deny(unreachable_patterns)]`
/// and `-D warnings`.
#[test]
fn contracts_crate_builds() {
    let out_dir = fresh("gen-build");
    let src_dir = out_dir.join("src");
    fs::create_dir_all(&src_dir).unwrap();
    fs::copy(
        root().join(CONTRACTS_DIR).join("src/projections.rs"),
        src_dir.join("projections.rs"),
    )
    .unwrap();

    let (code, _, lines) = run_plan_check(&["contracts", "gen", "--out", s(&out_dir)]);
    let rep = summary(&lines);
    eprintln!("contracts_crate_builds (gen): exit={code:?}, report={rep}");
    assert_eq!(code, Some(0), "contracts gen must succeed: {rep}");
    assert_eq!(rep["types"], 53);
    assert_eq!(rep["wire_commented"], 2);
    assert_eq!(rep["enums"], 31);
    assert_eq!(rep["projections_checked"], true);
    assert_eq!(rep["wildcard_violations"], serde_json::json!([]));

    let committed_gen =
        fs::read_to_string(root().join(CONTRACTS_DIR).join("src/generated.rs")).unwrap();
    let fresh_gen = fs::read_to_string(src_dir.join("generated.rs")).unwrap();
    assert_eq!(
        committed_gen, fresh_gen,
        "committed tools/plan-check/contracts/src/generated.rs drifted from plan-check contracts gen"
    );

    let compile_out = out_dir.join("out");
    fs::create_dir_all(&compile_out).unwrap();
    let o = run_rustc(&[
        "--edition",
        "2024",
        "--crate-type",
        "lib",
        "--crate-name",
        "frr_plan_contracts",
        "-D",
        "warnings",
        "-D",
        "unreachable_patterns",
        "--out-dir",
        s(&compile_out),
        s(&src_dir.join("lib.rs")),
    ]);
    let stderr = String::from_utf8_lossy(&o.stderr);
    eprintln!(
        "contracts_crate_builds (rustc): status={:?}, stderr={stderr}",
        o.status.code()
    );
    assert!(
        o.status.success(),
        "contracts crate failed to compile:\n{stderr}"
    );
}

/// Case 2: mapping `ClaimValue::Projected` to `ValueTag::Exact`'s ordinal fails
/// to compile (const ordinal-uniqueness assertion); separately deleting
/// `IntervalKind::FeasibleSet` from the projection fails to compile
/// (exhaustiveness).
#[test]
fn contracts_erased_variant_fails() {
    // 2a. Erased variant: Projected mapped to ValueTag::Exact's ordinal.
    let dir_a = copy_contracts_crate("erased-ordinal");
    let proj_a = dir_a.join("src/projections.rs");
    let orig = fs::read_to_string(&proj_a).unwrap();
    let mutated_a = replace_once(
        &orig,
        "ClaimValue::Projected { .. } => ValueTag::Projected,",
        "ClaimValue::Projected { .. } => ValueTag::Exact,",
    );
    fs::write(&proj_a, mutated_a).unwrap();
    let out_a = dir_a.join("out");
    fs::create_dir_all(&out_a).unwrap();
    let oa = run_rustc(&[
        "--edition",
        "2024",
        "--crate-type",
        "lib",
        "--crate-name",
        "frr_plan_contracts",
        "--out-dir",
        s(&out_a),
        s(&dir_a.join("src/lib.rs")),
    ]);
    let stderr_a = String::from_utf8_lossy(&oa.stderr);
    eprintln!(
        "contracts_erased_variant_fails (duplicate ordinal): status={:?}\n{stderr_a}",
        oa.status.code()
    );
    assert!(
        !oa.status.success(),
        "mapping Projected to Exact's ordinal must fail to compile"
    );
    assert!(
        stderr_a.contains("duplicate projection ordinal"),
        "expected const ordinal-uniqueness compile error, got:\n{stderr_a}"
    );

    // 2b. Omitted variant: IntervalKind::FeasibleSet deleted from interval_kind_tag.
    let dir_b = copy_contracts_crate("omitted-variant");
    let proj_b = dir_b.join("src/projections.rs");
    let mutated_b = replace_once(
        &orig,
        "        IntervalKind::FeasibleSet { .. } => IntervalTag::FeasibleSet,\n",
        "",
    );
    fs::write(&proj_b, mutated_b).unwrap();
    let out_b = dir_b.join("out");
    fs::create_dir_all(&out_b).unwrap();
    let ob = run_rustc(&[
        "--edition",
        "2024",
        "--crate-type",
        "lib",
        "--crate-name",
        "frr_plan_contracts",
        "--out-dir",
        s(&out_b),
        s(&dir_b.join("src/lib.rs")),
    ]);
    let stderr_b = String::from_utf8_lossy(&ob.stderr);
    eprintln!(
        "contracts_erased_variant_fails (omitted FeasibleSet): status={:?}\n{stderr_b}",
        ob.status.code()
    );
    assert!(
        !ob.status.success(),
        "deleting IntervalKind::FeasibleSet arm must fail to compile"
    );
    assert!(
        stderr_b.contains("non-exhaustive") && stderr_b.contains("FeasibleSet"),
        "expected non-exhaustive pattern compile error naming FeasibleSet, got:\n{stderr_b}"
    );
}

/// Case 3: the generated projections preserve all fixed-shape tag ordinals and
/// §8.2 slot-presence rules (`Exact(0)` distinct from absent, `Interval` ends
/// only, `Quantiles` as-issued, `Refused` carries refusal code).
#[test]
fn contracts_ordinals_stable() {
    let work = fresh("ordinals-stable");
    let bin = work.join("contracts_tests");
    let compile = run_rustc(&[
        "--edition",
        "2024",
        "--test",
        "--crate-name",
        "frr_plan_contracts",
        "-D",
        "warnings",
        "-o",
        s(&bin),
        s(&root().join(CONTRACTS_DIR).join("src/lib.rs")),
    ]);
    let compile_err = String::from_utf8_lossy(&compile.stderr);
    assert!(
        compile.status.success(),
        "failed to compile contracts unit tests:\n{compile_err}"
    );
    let run = Command::new(&bin)
        .arg("--nocapture")
        .output()
        .expect("run contracts unit tests");
    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    eprintln!(
        "contracts_ordinals_stable: status={:?}\n{stdout}\n{stderr}",
        run.status.code()
    );
    assert!(
        run.status.success(),
        "contracts unit tests failed:\n{stdout}\n{stderr}"
    );
    assert!(stdout.contains("fixed_shape_tag_ordinals_match_plan_spec ... ok"));
    assert!(stdout.contains("claim_value_slot_presence_rules_hold ... ok"));
}

/// Case 4: any projection `match` with a `_` wildcard arm is refused by the
/// generator (`plan-check contracts gen`), killing the emit-wildcard-arm mutant.
#[test]
fn contracts_no_wildcard_arm() {
    let dir = copy_contracts_crate("wildcard-plant");
    let proj = dir.join("src/projections.rs");
    let orig = fs::read_to_string(&proj).unwrap();

    // Plant 1: expression-arm wildcard `_ => 5,` replacing GuaranteeKind::PolicyBound.
    let bad_expr = replace_once(&orig, "GuaranteeKind::PolicyBound => 5,", "_ => 5,");
    fs::write(&proj, bad_expr).unwrap();
    let (code, _, lines) = run_plan_check(&[
        "contracts",
        "gen",
        "--out",
        s(&dir),
        "--check-projections",
        s(&proj),
    ]);
    let rep = summary(&lines);
    eprintln!("contracts_no_wildcard_arm (expr arm): exit={code:?}, report={rep}");
    assert_eq!(
        code,
        Some(3),
        "wildcard arm must be refused with exit 3: {rep}"
    );
    let v = rep["wildcard_violations"].as_array().unwrap();
    assert!(!v.is_empty(), "expected wildcard violation: {rep}");
    assert!(
        v[0].as_str().unwrap().contains("wildcard `_` arm"),
        "expected clear wildcard diagnostic: {rep}"
    );

    // Plant 2: block-body arm without comma followed by `_ => { 1 }` (ensures parser
    // does not skip past block-terminated match arms).
    let bad_block = replace_once(
        &orig,
        "pub const fn public_leg_ordinal(leg: &PublicLeg) -> u8 {\n    match leg {\n        PublicLeg::Holdout => 0,\n        PublicLeg::Prospective => 1,\n    }\n}",
        "pub const fn public_leg_ordinal(leg: &PublicLeg) -> u8 {\n    match leg {\n        PublicLeg::Holdout => { 0 }\n        _ => { 1 }\n    }\n}",
    );
    fs::write(&proj, bad_block).unwrap();
    let (code2, _, lines2) = run_plan_check(&[
        "contracts",
        "gen",
        "--out",
        s(&dir),
        "--check-projections",
        s(&proj),
    ]);
    let rep2 = summary(&lines2);
    eprintln!("contracts_no_wildcard_arm (block arm): exit={code2:?}, report={rep2}");
    assert_eq!(
        code2,
        Some(3),
        "block-arm wildcard must also be refused: {rep2}"
    );
    assert!(!rep2["wildcard_violations"].as_array().unwrap().is_empty());
}

/// Case 5: a second `enum GuaranteeKind` in a D8 Rust block trips
/// `plan-check/rule-36`; a differently-cased control `enum Guaranteekind` does
/// not trip rule 36 (and a case-insensitive mutant fails on that control).
#[test]
fn rule36_second_guarantee_kind() {
    let text = plan_text();
    let anchor = "enum InterventionMode {";

    // 5a. Planted duplicate `enum GuaranteeKind` in D8.
    let dup_plan = replace_once(
        &text,
        anchor,
        "enum GuaranteeKind { ExactIdentity }\n\nenum InterventionMode {",
    );
    let dup_path = fresh("r36-dup-gk").join("plan.md");
    fs::write(&dup_path, dup_plan).unwrap();
    let (code, _, lines) = run_plan_check(&["--plan", s(&dup_path)]);
    let v36 = violations_of(&lines, "plan-check/rule-36");
    eprintln!("rule36_second_guarantee_kind (dup): exit={code:?}, v36={v36:?}");
    assert_eq!(code, Some(3));
    assert_eq!(
        v36.len(),
        1,
        "expected exactly 1 rule-36 violation: {v36:?}"
    );
    assert_eq!(v36[0]["subject"], "GuaranteeKind");
    assert!(
        v36[0]["detail"]
            .as_str()
            .unwrap()
            .contains("defined 2 times"),
        "{:?}",
        v36[0]
    );

    // 5b. Case-sensitivity control: `enum Guaranteekind` (different case) must NOT
    // collide with `GuaranteeKind` under exact case-sensitive matching.
    let ctrl_plan = replace_once(
        &text,
        anchor,
        "enum Guaranteekind { Other }\n\nenum InterventionMode {",
    );
    let ctrl_path = fresh("r36-case-ctrl").join("plan.md");
    fs::write(&ctrl_path, ctrl_plan).unwrap();
    let (ccode, _, clines) = run_plan_check(&["--plan", s(&ctrl_path)]);
    let cv36 = violations_of(&clines, "plan-check/rule-36");
    eprintln!("rule36_second_guarantee_kind (case control): exit={ccode:?}, v36={cv36:?}");
    assert_eq!(
        ccode,
        Some(0),
        "case-distinct Guaranteekind must not trip rule 36: {cv36:?}"
    );
    assert!(cv36.is_empty());

    // 5c. Mutant kill proof: a case-insensitive plan_check.py mutant falsely flags
    // the case-sensitivity control above.
    let py_orig = fs::read_to_string(root().join("tools/plan-check/plan_check.py")).unwrap();
    let py_mut = replace_once(
        &py_orig,
        "            found[m.group(2)].append((base_line + start, part, m.group(1), snip))",
        "            found[m.group(2).lower()].append((base_line + start, part, m.group(1), snip))",
    );
    let py_mut = replace_once(
        &py_mut,
        "        hits = defs.get(name, [])",
        "        hits = defs.get(name.lower(), [])",
    );
    let mut_py_path = fresh("r36-ci-mutant").join("plan_check_mut.py");
    fs::write(&mut_py_path, py_mut).unwrap();
    let python = std::env::var_os("PYTHON").unwrap_or_else(|| "python3".into());
    let pc_dir = root().join("tools/plan-check");
    let mo = Command::new(python)
        .arg("-I")
        .arg(&mut_py_path)
        .arg("--plan")
        .arg(&ctrl_path)
        .arg("--exemptions")
        .arg(pc_dir.join("exemptions.json"))
        .arg("--rule34-crates")
        .arg(pc_dir.join("rule34_crates.toml"))
        .arg("--retired-phrases")
        .arg(pc_dir.join("retired_phrases.toml"))
        .arg("--shared-vocabulary")
        .arg(pc_dir.join("shared_vocabulary.toml"))
        .current_dir(root())
        .output()
        .expect("run case-insensitive mutant");
    eprintln!(
        "rule36_second_guarantee_kind (case-insensitive mutant): exit={:?}",
        mo.status.code()
    );
    assert_eq!(
        mo.status.code(),
        Some(3),
        "case-insensitive mutant must fail the Guaranteekind control"
    );
    let mstdout = String::from_utf8(mo.stdout).unwrap();
    assert!(
        mstdout.contains("plan-check/rule-36") && mstdout.contains("GuaranteeKind"),
        "expected mutant to falsely flag GuaranteeKind: {mstdout}"
    );
}

/// Case 6: removing a shared-vocabulary type from D9 §35.1, or listing a type
/// whose home crate is missing from §35.1, fails with `plan-check/rule-36`.
#[test]
fn rule36_missing_home() {
    // 6a. Remove `CounterexampleRef` from §35.1.
    let text = plan_text();
    let patched = replace_once(
        &text,
        "`frr-harness` holds §39.3's `CounterexampleRef` [DR EX-04]",
        "`frr-harness` holds §39.3's `CounterexampleRefRemoved` [DR EX-04]",
    );
    let p_path = fresh("r36-missing-home").join("plan.md");
    fs::write(&p_path, patched).unwrap();
    let (code, _, lines) = run_plan_check(&["--plan", s(&p_path)]);
    let v36 = violations_of(&lines, "plan-check/rule-36");
    eprintln!("rule36_missing_home (removed from 35.1): exit={code:?}, v36={v36:?}");
    assert_eq!(code, Some(3));
    assert_eq!(v36.len(), 1, "expected 1 rule-36 violation: {v36:?}");
    assert_eq!(v36[0]["subject"], "CounterexampleRef");
    assert!(
        v36[0]["detail"]
            .as_str()
            .unwrap()
            .contains("missing from D9 §35.1"),
        "{:?}",
        v36[0]
    );

    // 6b. List a shared-vocabulary type whose declared home crate is absent from §35.1.
    let vocab_orig = fs::read_to_string(root().join(SHARED_VOCAB)).unwrap();
    let vocab_bad = format!(
        "{vocab_orig}\n[[type]]\nname = \"GuaranteeKindGhost\"\nowner = \"§8.3\"\nhome = \"frr-nowhere\"\nkind = \"enum\"\n"
    );
    let v_path = fresh("r36-bad-vocab").join("shared_vocabulary.toml");
    fs::write(&v_path, vocab_bad).unwrap();
    let (vcode, _, vlines) = run_plan_check(&["--shared-vocabulary", s(&v_path)]);
    let vv36 = violations_of(&vlines, "plan-check/rule-36");
    eprintln!("rule36_missing_home (bad home crate): exit={vcode:?}, v36={vv36:?}");
    assert_eq!(vcode, Some(3));
    assert!(
        vv36.iter().any(|v| v["subject"] == "GuaranteeKindGhost"
            && v["detail"].as_str().unwrap().contains("missing from §35.1")),
        "expected missing-crate rule-36 violation: {vv36:?}"
    );
}

/// Case 7: BD-0003.11's corpus retires rule 36's expected-red marker so
/// `r7-rule36-second-guaranteekind` passes by tripping `plan-check/rule-36`,
/// and restoring the marker fails the corpus run (kills leave-marker mutant).
#[test]
fn rule36_expected_red_retired() {
    let manifest_path = root().join(MANIFEST);
    let (code, _, lines) = run_plan_check(&[
        "--corpus",
        s(&manifest_path),
        "--only",
        "r7-rule36-second-guaranteekind",
    ]);
    let sm = summary(&lines);
    eprintln!("rule36_expected_red_retired: exit={code:?}, summary={sm}");
    assert_eq!(code, Some(0));
    assert_eq!(sm["failed"], 0);
    assert_eq!(sm["expected_red"], 0);

    let r36 = lines
        .iter()
        .find(|l| l.get("id").and_then(Value::as_str) == Some("r7-rule36-second-guaranteekind"))
        .expect("r7-rule36-second-guaranteekind row present");
    assert_eq!(r36["verdict"], "pass", "{r36}");
    assert_eq!(r36["observed"], serde_json::json!(["plan-check/rule-36"]));
    assert!(r36.get("marker").is_none(), "marker must be retired: {r36}");

    // Mutant kill: leaving the marker in place must fail corpus validation.
    let manifest_text = fs::read_to_string(&manifest_path).unwrap();
    let stale_path = fresh("r36-stale-marker").join("corpus.toml");
    let patch = "patch = [\"selftest:rule36_second_guaranteekind\"]\n";
    fs::write(
        &stale_path,
        replace_once(&manifest_text, patch, &format!("{patch}{MARKER}")),
    )
    .unwrap();
    let (mcode, _, mlines) = run_plan_check(&[
        "--corpus",
        s(&stale_path),
        "--only",
        "r7-rule36-second-guaranteekind",
    ]);
    eprintln!("rule36_expected_red_retired (stale marker): exit={mcode:?}, lines={mlines:?}");
    assert_eq!(mcode, Some(3));
    let row = mlines
        .iter()
        .find(|l| l.get("id").and_then(Value::as_str) == Some("r7-rule36-second-guaranteekind"))
        .unwrap();
    assert_eq!(row["verdict"], "fail", "{row}");
    assert!(
        row["why"]
            .as_str()
            .unwrap()
            .contains("rule 36 is implemented"),
        "{row}"
    );
}

/// Case 8: the committed round-7 plan passes rule 36 cleanly over all 53
/// shared-vocabulary types, and `shared_vocabulary.toml` is structured data
/// naming owner and §35.1 home per row.
#[test]
fn rule36_clean_r7() {
    let vocab_raw = fs::read_to_string(root().join(SHARED_VOCAB)).unwrap();
    let vocab: toml::Table = vocab_raw.parse().expect("parse shared_vocabulary.toml");
    let rows = vocab["type"].as_array().expect("[[type]] array");
    assert_eq!(rows.len(), 53, "shared_vocabulary.toml must list 53 types");
    for row in rows {
        assert!(!row["name"].as_str().unwrap().is_empty());
        assert!(!row["owner"].as_str().unwrap().is_empty());
        assert!(!row["home"].as_str().unwrap().is_empty());
        assert!(!row["kind"].as_str().unwrap().is_empty());
    }

    let (code, _, lines) = run_plan_check(&["--workspace", s(&root())]);
    let sm = summary(&lines);
    let r36 = &sm["facts"]["r7"]["rule36"];
    eprintln!(
        "rule36_clean_r7: exit={code:?}, violations={}, r36={r36}",
        sm["violations"]
    );
    assert_eq!(code, Some(0), "committed plan must pass clean: {lines:?}");
    assert_eq!(sm["violations"], 0);
    assert_eq!(r36["types"], 53);
    assert_eq!(r36["enums"], 29);
    assert_eq!(r36["structs"], 24);
    assert_eq!(r36["wire_commented"], 2);
}
