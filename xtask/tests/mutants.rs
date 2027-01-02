//! BD-0047 §39.6 mutation lane tests (`xtask mutants` and `crates/frr-harness/mutations/registry.toml`).
//!
//! Note on proof scope: the `mutants_verdict_*` cases below are unit-level parser
//! tests over real captured libtest `--nocapture` outputs; the live potency proof
//! across all registered mutants on both reference ISAs is the nightly CI jobs
//! (`mutation-x86_64-linux` and `mutation-aarch64-macos` in `.github/workflows/lanes.yml`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::mutants::{
    self, DEFAULT_REGISTRY, EXIT_OK, EXIT_USAGE_OR_REGISTRY, MutationReport, Options,
    REPORT_SCHEMA, Verdict, classify_mutant_run, validate_registry,
};

static SEQ: AtomicU64 = AtomicU64::new(0);
const REGISTERED_MUTANTS: usize = 358;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .expect("canonicalize repo root")
}

fn scratch_dir(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("bd0047_mutants_tests")
        .join(format!("{label}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).expect("create unique scratch dir");
    dir
}

/// Real captured libtest `--nocapture` output from `frr-harness --test runner --features mut-run-exit1-ok`,
/// with interleaved stderr splitting a `test ... FAILED` line to prove the parser relies only on
/// libtest's final `failures:` block (never per-test `... FAILED` lines).
const CAPTURED_KILLED_INTERLEAVED_STDOUT: &str = "\
running 12 tests
test runner_missing_executable_fails ... ok
test runner_artifact_step_digest ... ok
test runner_exit_one_rejected ... MUTANT_ACTIVATED: mut-run-exit1-ok (accepting Cab exit_code=1 as pass on step `cab_exit_one`)

thread 'runner_exit_one_rejected' (1307503260) panicked at crates/frr-harness/tests/runner.rs:817:5:
assertion `left == right` failed: Cab exit 1 must be rejected with exit 3: [e2e] finish `test_exit_one`: Valid (met=true, faults=false, exit=0)

  left: 0
 right: 3
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
FAILED
test runner_summary_not_script_writable ... ok
test runner_expected_refusal_passes ... ok
test runner_producer_child_faults ... ok
test runner_failing_step_stops ... ok
test runner_failed_assertion_fails ... ok
test runner_wrong_refusal_fails ... ok
test runner_byte_cap_keeps_summary ... ok
test runner_plant_recorded ... ok
test runner_interruption_recorded ... ok

failures:

failures:
    runner_exit_one_rejected

test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.12s
";

/// Real captured libtest `--nocapture` output where stderr arrived on its own pipe (separate from stdout).
const CAPTURED_KILLED_SEPARATE_STDOUT: &str = "\
running 9 tests
test admission_complete_record_passes ... ok
test admission_empty_fixtures_fails ... ok
test admission_fmine_lp_as_milp_fails ... ok
test admission_missing_field_fails ... ok
test admission_registry_deterministic ... ok
test admission_unregistered_class_fails ... ok
test admission_wrong_package_fails ... ok
test problem_classes_unique_ids ... ok
test admission_linprog_as_highs_fails ... FAILED

failures:

failures:
    admission_linprog_as_highs_fails

test result: FAILED. 8 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s
";

const CAPTURED_KILLED_SEPARATE_STDERR: &str = "\
   Compiling xtask v0.1.0 (xtask)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.42s
     Running tests/consumer_admissions.rs
MUTANT_ACTIVATED: mut-adm-prefix-capability (matched `fsci_opt::linprog::Highs` by path prefix against [\"fsci_opt::linprog\"])
";

/// Committed `crates/frr-harness/mutations/registry.toml` validates cleanly against the real
/// workspace with the full pinned count, zero unregistered `mut-*` features, and every kill function present.
#[test]
fn mutants_registry_complete() {
    let repo = repo_root();
    let reg = validate_registry(&repo, Path::new(DEFAULT_REGISTRY))
        .unwrap_or_else(|errs| panic!("committed mutation registry failed validation: {errs:#?}"));
    assert_eq!(
        reg.mutant.len(),
        REGISTERED_MUTANTS,
        "committed mutation inventory changed"
    );
    // Ballast exercises the sweep tests through the normal registry resolver.
    // A test helper made visible to the battery must leave these paths intact.
    for id in [
        "mut-rt1-per-slice-cap-reset",
        "mut-sweep-publish-partial",
        "mut-sweep-inline-on-deny",
        "mut-sweep-finalizer-shares-workers",
    ] {
        let row = reg.mutant.iter().find(|m| m.id == id).expect(id);
        assert_eq!(row.package, "frr-runtime", "{id}");
        assert_eq!(row.test, "lib:sweep::tests", "{id}");
    }
    // The timing mutations target public boundary assertions. A passing
    // discriminator that describes the same defect is not a kill.
    for (id, killer) in [
        (
            "mut-nearest-rounding-on-bounds",
            "quantization_property_fractional_quantum",
        ),
        (
            "mut-expected-arrival-substitution",
            "delayed_entry_bound_moves",
        ),
        ("mut-grant-as-origin", "delayed_entry_bound_moves"),
        (
            "mut-release-at-predicted-clearance",
            "delayed_entry_bound_moves",
        ),
    ] {
        let row = reg.mutant.iter().find(|m| m.id == id).expect(id);
        assert_eq!(row.package, "frr-micro", "{id}");
        assert_eq!(row.test, "quantization", "{id}");
        assert_eq!(row.bead, "BD-0086", "{id}");
        assert_eq!(row.kills, [killer], "{id}");
        eprintln!("{id} requires quantization::{killer}");
    }
    // A replay intervention must reach both the producer's assertion
    // and the corresponding M0 consumer. The runner compares every
    // failure in the unfiltered target, including the other callers.
    for (id, producer, consumer) in [
        (
            "mut-replay-one-sided",
            "a2_reciprocal_rekey",
            "m0::one_sided_rekey",
        ),
        (
            "mut-replay-old-offsets",
            "a2_realign_new_geometry_version",
            "m0::reuse_offsets_changed_geometry",
        ),
        (
            "mut-replay-first-candidate",
            "a2_competing_assignments_unresolved",
            "m0::order_dependent_accept",
        ),
        (
            "mut-replay-combined-rate",
            "metrics_three_numbers",
            "m0::po_net14_three_numbers",
        ),
    ] {
        let row = reg.mutant.iter().find(|m| m.id == id).expect(id);
        assert_eq!(row.package, "frr-net", "{id}");
        assert_eq!(row.test, "replay", "{id}");
        assert_eq!(row.bead, "BD-0038", "{id}");
        for case in [producer, consumer] {
            assert!(
                row.kills.iter().any(|k| k == case),
                "{id} must break {case}"
            );
        }
        eprintln!("{id} requires replay::{producer} and replay::{consumer}");
    }
    for (id, case) in [
        ("mut-country-sum-footprints", "union_not_sum_mutant"),
        ("mut-country-raw-rows", "parity_passes_coverage_fails"),
        ("mut-country-us-fallback", "us_fail_blocks"),
    ] {
        let row = reg.mutant.iter().find(|m| m.id == id).expect(id);
        assert_eq!(row.package, "frr-net", "{id}");
        assert_eq!(row.test, "country", "{id}");
        assert_eq!(row.bead, "BD-0039", "{id}");
        assert!(
            row.kills.iter().any(|k| k == case),
            "{id} must break {case}"
        );
    }
    eprintln!(
        "mutants_registry_complete: validated {} registered mutants across workspace",
        reg.mutant.len()
    );
}

/// BD-0087.2. Both reference runs on 339bc6b1 found the interim order,
/// a hypothetical restoration, and the still-effective date before a stay.
/// These small parser inputs check the registry contract. Live activation
/// and the baseline are checked by the mutation lane.
#[test]
fn bundle_requires_all_three_operative_cases() {
    let registry: mutants::Registry =
        toml::from_str(&fs::read_to_string(repo_root().join(DEFAULT_REGISTRY)).unwrap()).unwrap();
    let id = "mut-bare-inforce-check";
    let row = registry.mutant.iter().find(|m| m.id == id).unwrap();
    assert_eq!(row.package, "frr-regime");
    assert_eq!(row.test, "bundle");
    let failures = [
        "bundle_interim_plus_rule",
        "hypothetical_branch_only",
        "preflight_stale",
    ];
    let verdict = |names: &[&str]| {
        let output = format!(
            "failures:\n    {}\n\ntest result: FAILED. 0 passed; {} failed; 0 ignored; 0 measured; 0 filtered out\n",
            names.join("\n    "),
            names.len()
        );
        classify_mutant_run(
            id,
            &row.kills,
            Some(101),
            &output,
            &format!("MUTANT_ACTIVATED: {id}"),
        )
        .verdict
    };
    assert_eq!(verdict(&failures), Verdict::Killed);
    for omitted in 0..failures.len() {
        let mut subset = failures.to_vec();
        let missing = subset.remove(omitted);
        assert_eq!(verdict(&subset), Verdict::InvalidRun, "missing {missing}");
    }
    let mut extra = failures.to_vec();
    extra.push("historical_cut_frozen");
    assert_eq!(verdict(&extra), Verdict::InvalidRun);
    eprintln!("Checked all three operative cases, each one omitted, and an unrelated failure");
}

/// A red baseline names its failing tests and echoes each panic message to the lane log; a build
/// failure echoes stderr without the `Compiling` noise. Nightly 9861135 had five red baselines on
/// both ISAs whose cause was never printed.
#[test]
fn mutants_baseline_failure_lines_show_the_panic() {
    let stdout = "\nrunning 2 tests\ntest a_ok ... ok\ntest b_red ... FAILED\n\nfailures:\n\n\
---- b_red stdout ----\nchecking b against the committed plan\n\n\
thread 'b_red' panicked at crates/x/tests/y.rs:9:5:\nassertion `left == right` failed: plan-check exit\n  \
left: Some(1)\n right: Some(0)\n\n\nfailures:\n    b_red\n\n\
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n\n";
    let failed = vec!["b_red".to_owned()];
    let lines = mutants::baseline_failure_lines(
        "frr-x",
        "y",
        "baseline exited Some(101)",
        &failed,
        stdout,
        "   Compiling frr-x v0.1.0\nerror: test failed, to rerun pass `-p frr-x --test y`\n",
    );
    eprintln!("red-test baseline lines: {lines:#?}");
    assert_eq!(
        lines[0],
        "[mutants] baseline frr-x/y not green: baseline exited Some(101)"
    );
    assert_eq!(lines[1], "[mutants]   failed: b_red");
    assert!(lines.contains(&"[mutants]   | ---- b_red stdout ----".to_owned()));
    assert!(
        lines
            .iter()
            .any(|l| l.ends_with("panicked at crates/x/tests/y.rs:9:5:"))
    );
    assert!(lines.contains(&"[mutants]   |   left: Some(1)".to_owned()));
    assert!(
        !lines.iter().any(|l| l.contains("test result:")),
        "the closing summary is not part of any failure block"
    );

    let build = mutants::baseline_failure_lines(
        "frr-x",
        "y",
        "no test result",
        &[],
        "",
        "   Compiling frr-x v0.1.0\nerror[E0425]: cannot find value `z` in this scope\nerror: could not compile `frr-x`\n",
    );
    eprintln!("build-failure baseline lines: {build:#?}");
    assert!(
        build.contains(
            &"[mutants]   | error[E0425]: cannot find value `z` in this scope".to_owned()
        )
    );
    assert!(!build.iter().any(|l| l.contains("Compiling")));
}

#[test]
fn library_suite_requires_a_positive_test_arm_and_a_real_test() {
    // r1::schedule755::publisher supplies both an adapter and actual
    // library tests. Shared modules still require a positive test arm.
    for (label, declaration, function, error) in [
        (
            "any-test",
            "#[cfg(any(feature = \"reader\", test))] mod publisher;",
            "#[test] fn total() {}",
            None,
        ),
        (
            "not-test",
            "#[cfg(not(test))] mod publisher;",
            "#[test] fn total() {}",
            Some("not wired"),
        ),
        (
            "feature-test",
            "#[cfg(feature = \"test\")] mod publisher;",
            "#[test] fn total() {}",
            Some("not wired"),
        ),
        (
            "in-comment",
            "/* #[cfg(test)]\nmod publisher; */",
            "#[test] fn total() {}",
            Some("not wired"),
        ),
        (
            "just-helper",
            "#[cfg(test)] mod publisher;",
            "fn total() {}",
            Some("kill test"),
        ),
        (
            "sibling-test",
            "#[cfg(test)] mod publisher;",
            "mod other { #[test] fn total() {} }",
            Some("kill test"),
        ),
    ] {
        let root = scratch_dir(label);
        let pkg = root.join("reader");
        let src = pkg.join("src");
        fs::create_dir_all(src.join("schedule")).unwrap();
        fs::write(root.join("Cargo.toml"), "[workspace]\nmembers=['reader']\n").unwrap();
        fs::write(
            pkg.join("Cargo.toml"),
            "[package]\nname='reader'\n[features]\nmut-line=[]\n",
        )
        .unwrap();
        fs::write(src.join("lib.rs"), "pub mod schedule;").unwrap();
        fs::write(src.join("schedule.rs"), declaration).unwrap();
        fs::write(src.join("schedule/publisher.rs"), function).unwrap();
        fs::write(
            root.join("registry.toml"),
            r#"[[mutant]]
id = "mut-line"
package = "reader"
test = "lib:schedule::publisher"
kills = ["schedule::publisher::total"]
bead = "BD-0290.2"
"#,
        )
        .unwrap();
        let result = validate_registry(&root, Path::new("registry.toml"));
        eprintln!("{label} library suite {result:?}");
        match error {
            None => assert_eq!(result.unwrap().mutant.len(), 1),
            Some(want) => assert!(
                result.unwrap_err().iter().any(|p| p.contains(want)),
                "{label}"
            ),
        }
    }
}

#[test]
fn library_mutants_validate_wiring_and_qualified_kills() {
    let repo = repo_root();
    let raw = fs::read_to_string(repo.join(DEFAULT_REGISTRY)).unwrap();
    for (label, original, replacement, expected) in [
        (
            "traversal",
            "lib:sweep::tests",
            "../src/sweep_tests",
            "invalid integration test name",
        ),
        (
            "unwired",
            "lib:sweep::tests",
            "lib:unknown::tests",
            "not wired",
        ),
        (
            "wrong-suite",
            "sweep::tests::no_inline_on_cap_denial",
            "job::tests::no_inline_on_cap_denial",
            "outside sweep::tests",
        ),
        (
            "missing-unit",
            "sweep::tests::cancel_partial_not_published",
            "sweep::tests::missing_partial_case",
            "src/sweep_tests.rs",
        ),
        (
            "nested-traversal",
            "lib:forecast::close::tests",
            "lib:forecast::../close::tests",
            "invalid library test suite",
        ),
        (
            "empty-component",
            "lib:forecast::close::tests",
            "lib:forecast::::tests",
            "invalid library test suite",
        ),
        (
            "unwired-child",
            "lib:forecast::close::tests",
            "lib:forecast::absent::tests",
            "not wired",
        ),
        (
            "nested-wrong-suite",
            "forecast::close::tests::pair_late_comparator",
            "forecast::tests::pair_late_comparator",
            "outside forecast::close::tests",
        ),
        (
            "non-test-publisher-helper",
            "r1::schedule755::publisher::bnsf755_line104",
            "r1::schedule755::publisher::read",
            "src/r1/schedule755/publisher.rs",
        ),
        (
            "other-publisher",
            "r1::schedule755::publisher::bnsf755_line104",
            "r1::publisher::tests::bnsf700_totals",
            "outside r1::schedule755::publisher",
        ),
        (
            "traversal-leaf",
            "lib:r1::schedule755::publisher",
            "lib:r1::schedule755::../publisher",
            "invalid library test suite",
        ),
        (
            "missing-nested-unit",
            "forecast::close::tests::pair_late_comparator",
            "forecast::close::tests::absent_kill",
            "src/forecast/close/tests.rs",
        ),
    ] {
        let path = scratch_dir(label).join("registry.toml");
        let changed = raw.replacen(original, replacement, 1);
        assert_ne!(raw, changed);
        fs::write(&path, changed).unwrap();
        let errors = validate_registry(&repo, &path).unwrap_err();
        eprintln!("{label}: {errors:?}");
        assert!(errors.iter().any(|e| e.contains(expected)));
    }
}

/// Removing any row from the registry must fail validation with exit 2 naming the unregistered feature.
#[test]
fn mutants_registry_rejects_unregistered_feature() {
    let repo = repo_root();
    let raw = fs::read_to_string(repo.join(DEFAULT_REGISTRY)).expect("read committed registry");
    let marker = "\n[[mutant]]\nid = \"mut-run-exit1-ok\"";
    let start = raw
        .find(marker)
        .expect("committed registry must contain mut-run-exit1-ok");
    let rest = &raw[start + marker.len()..];
    let next_rel = rest
        .find("\n[[mutant]]")
        .expect("mut-run-exit1-ok is followed by another mutant");
    let trimmed = format!("{}{}", &raw[..start], &rest[next_rel..]);

    let scratch = scratch_dir("unregistered");
    let bad_reg = scratch.join("registry.toml");
    fs::write(&bad_reg, trimmed).expect("write trimmed registry");

    let errs = validate_registry(&repo, &bad_reg)
        .expect_err("removing mut-run-exit1-ok must fail registry validation");
    assert!(
        errs.iter()
            .any(|e| e.contains("unregistered mutant feature") && e.contains("mut-run-exit1-ok")),
        "expected unregistered feature error naming mut-run-exit1-ok, got: {errs:#?}"
    );

    // Also verify CLI exit code 2.
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["mutants", "--repo"])
        .arg(&repo)
        .arg("--registry")
        .arg(&bad_reg)
        .output()
        .expect("invoke xtask mutants");
    assert_eq!(
        out.status.code(),
        Some(i32::from(EXIT_USAGE_OR_REGISTRY)),
        "expected exit 2 on unregistered feature; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("mut-run-exit1-ok"),
        "CLI stderr must name unregistered feature mut-run-exit1-ok: {stderr}"
    );
}

/// A registry row whose `kills` names a nonexistent test function must fail validation with exit 2.
#[test]
fn mutants_registry_rejects_missing_kill_test() {
    let repo = repo_root();
    let raw = fs::read_to_string(repo.join(DEFAULT_REGISTRY)).expect("read committed registry");
    let mutated = raw.replacen(
        "kills = [\"runner_exit_one_rejected\"]",
        "kills = [\"nonexistent_kill_test_bd0047\"]",
        1,
    );
    assert_ne!(raw, mutated, "replacement must modify registry");

    let scratch = scratch_dir("missing-kill");
    let bad_reg = scratch.join("registry.toml");
    fs::write(&bad_reg, mutated).expect("write bad-kill registry");

    let errs = validate_registry(&repo, &bad_reg)
        .expect_err("missing kill function must fail registry validation");
    assert!(
        errs.iter().any(
            |e| e.contains("fn nonexistent_kill_test_bd0047(") && e.contains("tests/runner.rs")
        ),
        "expected missing kill test error, got: {errs:#?}"
    );

    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["mutants", "--repo"])
        .arg(&repo)
        .arg("--registry")
        .arg(&bad_reg)
        .output()
        .expect("invoke xtask mutants");
    assert_eq!(
        out.status.code(),
        Some(i32::from(EXIT_USAGE_OR_REGISTRY)),
        "expected exit 2 on missing kill test; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Module-qualified kills (`fx::late_leg_refused`, BD-0012.3) validate only when every module
/// segment and the function exist in the test target: a wrong module or a wrong function name each
/// fail registry validation, naming the missing piece.
#[test]
fn mutants_registry_checks_module_qualified_kills() {
    let repo = repo_root();
    let raw = fs::read_to_string(repo.join(DEFAULT_REGISTRY)).expect("read committed registry");
    assert!(
        raw.contains("\"fx::late_leg_refused\""),
        "the committed registry carries a module-qualified kill"
    );
    validate_registry(&repo, Path::new(DEFAULT_REGISTRY))
        .expect("committed module-qualified kills validate");
    for (tag, bad, want) in [
        (
            "kill-mod",
            "\"nomod_bd0012_3::late_leg_refused\"",
            "mod nomod_bd0012_3",
        ),
        (
            "kill-fn",
            "\"fx::no_such_fn_bd0012_3\"",
            "fn no_such_fn_bd0012_3(",
        ),
        (
            "kill-sibling",
            "\"money::late_leg_refused\"",
            "fn late_leg_refused(",
        ),
    ] {
        let mutated = raw.replacen("\"fx::late_leg_refused\"", bad, 1);
        assert_ne!(raw, mutated, "{tag}: replacement must modify registry");
        let scratch = scratch_dir(tag);
        let bad_reg = scratch.join("registry.toml");
        fs::write(&bad_reg, mutated).expect("write bad-kill registry");
        let errs = validate_registry(&repo, &bad_reg)
            .expect_err("a missing module or function must fail registry validation");
        assert!(
            errs.iter()
                .any(|e| e.contains(want) && e.contains("tests/money.rs")),
            "{tag}: expected an error naming `{want}`, got: {errs:#?}"
        );
    }
}

#[test]
fn mutants_registry_checks_file_backed_module_scope() {
    let repo = repo_root();
    let raw = fs::read_to_string(repo.join(DEFAULT_REGISTRY)).unwrap();
    let good = "limits::round_cap_default_64";
    assert!(raw.contains(good));
    validate_registry(&repo, Path::new(DEFAULT_REGISTRY)).expect("file-backed kernel kills");
    for (tag, bad) in [
        ("wrong-file", "derive::round_cap_default_64"),
        ("wrong-scope", "round_cap_default_64"),
        ("helper", "limits::round_stop"),
        ("wrong-parent", "limits::registry_matches_handlers"),
    ] {
        let path = scratch_dir(tag).join("registry.toml");
        fs::write(&path, raw.replacen(good, bad, 1)).unwrap();
        let errors = validate_registry(&repo, &path).expect_err("only the precise test qualifies");
        eprintln!("zero_delay_registry: rejected {bad} in place of {good}");
        assert!(
            errors
                .iter()
                .any(|e| e.contains(bad) && e.contains("tests/zero_delay_registry.rs")),
            "{tag} {errors:?}"
        );
    }
}

/// Unit-level parser test: real captured outputs (both stderr-interleaved split `... FAILED` line
/// and separated stdout/stderr pipes) classify as `Killed`.
#[test]
fn mutants_verdict_killed() {
    let cls_interleaved = classify_mutant_run(
        "mut-run-exit1-ok",
        &["runner_exit_one_rejected".to_owned()],
        Some(101),
        CAPTURED_KILLED_INTERLEAVED_STDOUT,
        "",
    );
    assert_eq!(cls_interleaved.verdict, Verdict::Killed);
    assert_eq!(cls_interleaved.reason, None);
    assert_eq!(cls_interleaved.activation, 1);
    assert_eq!(
        cls_interleaved.failed,
        vec!["runner_exit_one_rejected".to_owned()]
    );

    let cls_separate = classify_mutant_run(
        "mut-adm-prefix-capability",
        &["admission_linprog_as_highs_fails".to_owned()],
        Some(101),
        CAPTURED_KILLED_SEPARATE_STDOUT,
        CAPTURED_KILLED_SEPARATE_STDERR,
    );
    assert_eq!(cls_separate.verdict, Verdict::Killed);
    assert_eq!(cls_separate.reason, None);
    assert_eq!(cls_separate.activation, 1);
    assert_eq!(
        cls_separate.failed,
        vec!["admission_linprog_as_highs_fails".to_owned()]
    );
}

/// Unit-level parser test: exit 0 with activation > 0 classifies as `Survived`.
#[test]
fn mutants_verdict_survived() {
    let stdout = "\
running 12 tests
test runner_missing_executable_fails ... ok
test runner_exit_one_rejected ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.05s
";
    let stderr = "MUTANT_ACTIVATED: mut-run-exit1-ok (accepting Cab exit_code=1 as pass on step `cab_exit_one`)\n";

    let cls = classify_mutant_run(
        "mut-run-exit1-ok",
        &["runner_exit_one_rejected".to_owned()],
        Some(0),
        stdout,
        stderr,
    );
    assert_eq!(cls.verdict, Verdict::Survived);
    assert_eq!(cls.reason, None);
    assert_eq!(cls.activation, 1);
    assert!(cls.failed.is_empty());
}

/// Unit-level parser test: registered test failed but target mutant produced 0 activation lines
/// (even if a different mutant id appeared) -> `InvalidRun { reason: "no activation" }`.
#[test]
fn mutants_verdict_no_activation() {
    let stdout = "\
running 12 tests
test runner_exit_one_rejected ... FAILED

failures:

failures:
    runner_exit_one_rejected

test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.12s
";
    let stderr = "MUTANT_ACTIVATED: mut-run-exit1-ok-other (different mutant id must not match)\n";

    let cls = classify_mutant_run(
        "mut-run-exit1-ok",
        &["runner_exit_one_rejected".to_owned()],
        Some(101),
        stdout,
        stderr,
    );
    assert_eq!(cls.verdict, Verdict::InvalidRun);
    assert_eq!(cls.reason.as_deref(), Some("no activation"));
    assert_eq!(cls.activation, 0);
}

/// Unit-level parser test: activation > 0 and nonzero exit, but a different or extra test failed
/// -> `InvalidRun { reason: "wrong failure: ..." }`.
#[test]
fn mutants_verdict_wrong_failure() {
    let wrong_only_stdout = "\
running 12 tests
test runner_failing_step_stops ... FAILED

failures:

failures:
    runner_failing_step_stops

test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.10s
";
    let stderr = "MUTANT_ACTIVATED: mut-run-exit1-ok (accepting Cab exit_code=1)\n";

    let cls_wrong = classify_mutant_run(
        "mut-run-exit1-ok",
        &["runner_exit_one_rejected".to_owned()],
        Some(101),
        wrong_only_stdout,
        stderr,
    );
    assert_eq!(cls_wrong.verdict, Verdict::InvalidRun);
    assert_eq!(
        cls_wrong.reason.as_deref(),
        Some("wrong failure: [runner_failing_step_stops]")
    );

    // Extra unrelated failure alongside the registered kill test is also InvalidRun.
    let extra_fail_stdout = "\
running 12 tests
test runner_exit_one_rejected ... FAILED
test runner_failing_step_stops ... FAILED

failures:

failures:
    runner_exit_one_rejected
    runner_failing_step_stops

test result: FAILED. 10 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.15s
";
    let cls_extra = classify_mutant_run(
        "mut-run-exit1-ok",
        &["runner_exit_one_rejected".to_owned()],
        Some(101),
        extra_fail_stdout,
        stderr,
    );
    assert_eq!(cls_extra.verdict, Verdict::InvalidRun);
    assert!(
        cls_extra
            .reason
            .as_deref()
            .is_some_and(|r| r.starts_with("wrong failure:")),
        "expected wrong failure reason, got: {:?}",
        cls_extra.reason
    );
}

/// Unit-level parser test: missing `test result:` line (e.g. build error or early abort)
/// -> `InvalidRun { reason: "no test result" }`.
#[test]
fn mutants_verdict_no_test_result() {
    let stderr = "\
error[E0425]: cannot find value `broken` in this scope
error: could not compile `frr-harness` (lib) due to 1 previous error
";
    let cls = classify_mutant_run(
        "mut-run-exit1-ok",
        &["runner_exit_one_rejected".to_owned()],
        Some(101),
        "",
        stderr,
    );
    assert_eq!(cls.verdict, Verdict::InvalidRun);
    assert_eq!(cls.reason.as_deref(), Some("no test result"));
}

/// Live end-to-end execution of `xtask mutants --only mut-run-exit1-ok` against the real workspace.
#[test]
fn mutants_live_one() {
    let repo = repo_root();
    let scratch = scratch_dir("live-one");
    let report_path = scratch.join("report.json");

    let (code, report) = mutants::run(&Options {
        repo: repo.clone(),
        registry: PathBuf::from(DEFAULT_REGISTRY),
        only: vec!["mut-run-exit1-ok".to_owned()],
        report: report_path.clone(),
    })
    .unwrap_or_else(|(c, errs)| panic!("xtask mutants returned error ({c}): {errs:#?}"));

    assert_eq!(
        code, EXIT_OK,
        "mut-run-exit1-ok must be Killed (exit 0); report={report:#?}"
    );
    assert_eq!(report.schema, REPORT_SCHEMA);
    assert_eq!(report.baselines.len(), 1);
    assert!(report.baselines[0].ok, "baseline must be green");
    assert_eq!(report.mutants.len(), 1);
    assert_eq!(report.mutants[0].id, "mut-run-exit1-ok");
    assert_eq!(report.mutants[0].verdict, Verdict::Killed);
    assert!(report.mutants[0].activation >= 1);
    assert_eq!(
        report.mutants[0].failed,
        vec!["runner_exit_one_rejected".to_owned()]
    );
    assert_eq!(report.summary.registered, REGISTERED_MUTANTS);
    assert_eq!(report.summary.killed, 1);
    assert_eq!(report.summary.survived, 0);
    assert_eq!(report.summary.invalid_run, 0);

    // Verify the serialized report JSON parses cleanly and contains no absolute host paths.
    let raw_json = fs::read_to_string(&report_path).expect("read written mutation report");
    let parsed: MutationReport =
        serde_json::from_str(&raw_json).expect("deserialize written mutation report");
    assert_eq!(parsed, report);
    let repo_str = repo.to_string_lossy();
    assert!(
        !raw_json.contains(repo_str.as_ref()),
        "mutation report JSON must not contain absolute host repo path `{repo_str}`:\n{raw_json}"
    );
    assert!(
        !raw_json.contains("/Users/") && !raw_json.contains("/home/"),
        "mutation report JSON must contain no absolute host paths:\n{raw_json}"
    );
}
