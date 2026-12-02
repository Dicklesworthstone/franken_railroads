//! BD-0006 (PO-SUITE-1) dependency-gate potency suite (plan §35.2, §35.4).
//!
//! Exercises `xtask/fixtures/po-suite-1/<variant>` through `cargo xtask check-deps
//! --fixture po-suite-1 --variant <name>` (offline, locked local workspaces) so
//! every planted failure is proved on real emitted binaries' `BuildClosure.unit_evidence`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::deps::{
    self, BuildClosure, BuildReceipt, CargoEnv, CheckMutant, FixtureRun, PackageId, Report,
};

static RUN_SEQ: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits directly under repo root")
        .to_path_buf()
}

fn fresh_out(label: &str) -> PathBuf {
    let n = RUN_SEQ.fetch_add(1, Ordering::SeqCst);
    Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("po-suite-1-{label}-{}-{n}", std::process::id()))
}

fn locked_offline_cargo() -> CargoEnv {
    CargoEnv {
        locked: true,
        online: false,
        cargo_home: None,
    }
}

fn run_variant(variant: &str) -> Report {
    run_variant_with_mutant(variant, CheckMutant::None)
}

fn run_variant_with_mutant(variant: &str, mutant: CheckMutant) -> Report {
    let root = repo_root();
    let out = fresh_out(variant);
    let cargo = locked_offline_cargo();
    let empty_receipts = BTreeMap::new();
    let r = deps::run_fixture_variant(&FixtureRun {
        base_dir: &root,
        fixture: "po-suite-1",
        variant,
        out_dir: &out,
        roots: &[],
        cargo: &cargo,
        receipts_in: &empty_receipts,
        mutant,
    })
    .unwrap_or_else(|(code, err)| panic!("variant `{variant}` failed with exit {code}: {err}"));
    eprintln!(
        "[po-suite-1/{variant} mutant={mutant:?}] exit={} closures={} ineligible={} rules_hit={:?}",
        r.exit(),
        r.closures_raw.len(),
        r.ineligible,
        r.rules_hit()
    );
    r
}

fn run_cli_variant(variant: &str) -> (i32, String, serde_json::Value) {
    let root = repo_root();
    let out = fresh_out(&format!("cli-{variant}"));
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(&root)
        .args([
            "check-deps",
            "--fixture",
            "po-suite-1",
            "--variant",
            variant,
            "--locked",
            "--out",
        ])
        .arg(&out)
        .output()
        .expect("spawn xtask check-deps");
    let code = output.status.code().expect("xtask exited with signal");
    let stdout = String::from_utf8(output.stdout).expect("utf8 stdout");
    let stderr = String::from_utf8(output.stderr).expect("utf8 stderr");
    eprintln!(
        "[cli po-suite-1/{variant}] exit={code} stderr={}",
        stderr.trim()
    );
    let report_text = fs::read_to_string(out.join("report.json"))
        .unwrap_or_else(|e| panic!("report.json missing for {variant}: {e}"));
    let report_json: serde_json::Value =
        serde_json::from_str(&report_text).expect("valid report.json");
    (code, stdout, report_json)
}

fn hits(r: &Report) -> BTreeSet<String> {
    r.rules_hit().into_iter().map(str::to_string).collect()
}

fn set(rules: &[&str]) -> BTreeSet<String> {
    rules.iter().map(|s| (*s).to_string()).collect()
}

fn closure<'a>(r: &'a Report, root_id: &str) -> &'a BuildClosure {
    r.closures_raw
        .iter()
        .find(|c| c.root_id == root_id)
        .unwrap_or_else(|| panic!("missing closure for root `{root_id}`"))
}

fn receipt<'a>(r: &'a Report, root_id: &str) -> &'a BuildReceipt {
    r.receipts
        .iter()
        .find(|(id, _)| id == root_id)
        .map(|(_, rc)| rc)
        .unwrap_or_else(|| panic!("missing receipt for root `{root_id}`"))
}

fn pkg_names(c: &BuildClosure, ids: &[PackageId]) -> BTreeSet<String> {
    ids.iter().map(|id| c.name(id).to_string()).collect()
}

fn edge_names(c: &BuildClosure) -> BTreeSet<(String, String)> {
    c.resolved_edges
        .iter()
        .map(|e| (c.name(&e.from).to_string(), c.name(&e.to).to_string()))
        .collect()
}

/// Walk `--extern` edges inside `rc.units` starting at every unit whose
/// `crate_name == start_crate` (target units only, skipping proc macros) and
/// return all reached crate names.
fn unit_closure_crates(rc: &BuildReceipt, start_crate: &str) -> BTreeSet<String> {
    let by_id: BTreeMap<&str, &deps::Unit> = rc.units.iter().map(|u| (u.id.as_str(), u)).collect();
    let mut visited = BTreeSet::new();
    let mut q = VecDeque::new();
    for u in &rc.units {
        if u.crate_name == start_crate && u.kind == "lib" {
            visited.insert(u.id.as_str());
            q.push_back(u);
        }
    }
    let mut out = BTreeSet::new();
    while let Some(u) = q.pop_front() {
        out.insert(u.crate_name.clone());
        for (_, dep_id) in &u.deps {
            if let Some(&du) = by_id.get(dep_id.as_str()) {
                if du.kind == "proc-macro" {
                    continue;
                }
                if visited.insert(du.id.as_str()) {
                    q.push_back(du);
                }
            }
        }
    }
    out
}

/// Case 1: `fx-claim` (pure) -> `fx-helper` -> `asupersync` counts 1 asupersync
/// package ID in the pure closure and fails `asup/count`.
#[test]
fn po_suite_1_transitive_runtime_in_pure() {
    let claim_manifest =
        fs::read_to_string(repo_root().join(
            "xtask/fixtures/po-suite-1/transitive-runtime-in-pure/crates/fx-claim/Cargo.toml",
        ))
        .expect("read fx-claim manifest");
    assert!(
        !claim_manifest.contains("asupersync"),
        "fx-claim manifest itself must stay clean of asupersync so the plant is genuinely transitive"
    );

    let r = run_variant("transitive-runtime-in-pure");
    assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
    assert_eq!(hits(&r), set(&["asup/count"]));
    let c = closure(&r, "claim");
    assert!(c.eligible && !c.unit_evidence.binary_sha256.is_empty());
    let asup_count = c
        .resolved_packages
        .iter()
        .filter(|p| c.name(p) == "asupersync")
        .count();
    assert_eq!(
        asup_count, 1,
        "pure closure must count 1 transitive asupersync package ID"
    );
    let edges = edge_names(c);
    assert!(edges.contains(&("fx-claim".into(), "fx-helper".into())));
    assert!(edges.contains(&("fx-helper".into(), "asupersync".into())));

    // Also verify the CLI `--fixture po-suite-1 --variant transitive-runtime-in-pure` entry point.
    let (code, stdout, report_json) = run_cli_variant("transitive-runtime-in-pure");
    assert_eq!(code, i32::from(deps::EXIT_VIOLATIONS));
    assert!(
        stdout
            .lines()
            .any(|l| l.contains("\"rule\":\"asup/count\"")),
        "CLI stdout JSONL must name asup/count: {stdout}"
    );
    assert_eq!(
        report_json["fixture"],
        "po-suite-1/transitive-runtime-in-pure"
    );
}

/// Case 2: binary co-selecting `fx-claim` and `fx-rt-user` (enabling `fx-helper/rt`)
/// unifies `rt` into `fx-claim`'s dependency; `BuildClosure.unit_evidence` shows
/// `asupersync` in `fx-claim`'s target closure and fails `asup/count`.
#[test]
fn po_suite_1_feature_resolved_runtime() {
    let base = repo_root().join("xtask/fixtures/po-suite-1/feature-resolved-runtime");
    let claim_manifest = fs::read_to_string(base.join("crates/fx-claim/Cargo.toml")).unwrap();
    let combined_manifest = fs::read_to_string(base.join("crates/fx-combined/Cargo.toml")).unwrap();
    assert!(
        !claim_manifest.contains("asupersync") && !combined_manifest.contains("asupersync"),
        "neither fx-claim nor fx-combined may declare asupersync directly"
    );

    let r = run_variant("feature-resolved-runtime");
    assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
    assert_eq!(hits(&r), set(&["asup/count"]));
    let c = closure(&r, "combined");
    assert!(c.eligible && !c.unit_evidence.binary_sha256.is_empty());
    assert!(pkg_names(c, &c.resolved_packages).contains("asupersync"));

    // Verify directly on the emitted binary's BuildReceipt unit graph that feature
    // unification compiled `fx_helper` with `rt` and linked `asupersync` into `fx_claim`.
    let rc = receipt(&r, "combined");
    let helper_units: Vec<_> = rc
        .units
        .iter()
        .filter(|u| u.crate_name == "fx_helper" && u.kind == "lib")
        .collect();
    assert_eq!(helper_units.len(), 1, "expected unified fx_helper lib unit");
    assert_eq!(
        helper_units[0].features,
        vec!["rt".to_string()],
        "feature unification must compile fx_helper with `rt`"
    );
    let claim_target_crates = unit_closure_crates(rc, "fx_claim");
    assert!(
        claim_target_crates.contains("asupersync"),
        "BuildClosure.unit_evidence must show asupersync in fx_claim's target closure: {claim_target_crates:?}"
    );
}

/// Case 3: the same `fx-helper/rt` -> `asupersync` dependency used only in a
/// build script (`[build-dependencies]`) stays in the host closure; target closure is clean.
#[test]
fn po_suite_1_host_only_not_counted() {
    let r = run_variant("host-only-not-counted");
    assert_eq!(r.exit(), deps::EXIT_OK, "{:#}", r.to_json());
    assert!(r.findings.is_empty(), "{:#}", r.to_json());
    assert_eq!(r.ineligible, 0);

    for root_id in ["claim", "combined"] {
        let c = closure(&r, root_id);
        assert!(c.eligible && !c.unit_evidence.binary_sha256.is_empty());
        let target = pkg_names(c, &c.resolved_packages);
        let host = pkg_names(c, &c.host_packages);
        assert!(
            !target.contains("asupersync"),
            "{root_id} target closure must not include build-script asupersync: {target:?}"
        );
        assert!(
            host.contains("asupersync"),
            "{root_id} host closure must record build-script asupersync: {host:?}"
        );
        let rc = receipt(&r, root_id);
        assert!(
            rc.units.iter().any(|u| u.crate_name == "asupersync"),
            "{root_id} receipt must prove asupersync was compiled for host build script"
        );
    }
}

/// Case 4: `asupersync` 0.7.0 from a second local source (offline local directory
/// source alongside `crates/asupersync`) is counted as a second package identity
/// and fails both `source/identity` and `asup/count`.
#[test]
fn po_suite_1_foreign_source_same_version() {
    let r = run_variant("foreign-source-same-version");
    assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
    assert_eq!(hits(&r), set(&["asup/count", "source/identity"]));

    let c = closure(&r, "cli");
    assert!(c.eligible && !c.unit_evidence.binary_sha256.is_empty());
    let asup_ids: Vec<&PackageId> = c
        .resolved_packages
        .iter()
        .filter(|p| c.name(p) == "asupersync")
        .collect();
    assert_eq!(
        asup_ids.len(),
        2,
        "must link two distinct asupersync IDs: {asup_ids:?}"
    );
    assert_ne!(asup_ids[0], asup_ids[1]);
    assert!(
        asup_ids.iter().all(|id| c.packages[*id].version == "0.7.0"),
        "both asupersync copies must be version 0.7.0"
    );
    let sources: BTreeSet<&str> = asup_ids
        .iter()
        .map(|id| c.packages[*id].source.as_str())
        .collect();
    assert_eq!(
        sources.len(),
        2,
        "two asupersync 0.7.0 packages must have two distinct sources: {sources:?}"
    );
}

/// Case 5: Open-profile `fx-cli` -> `fx-net-sa` fails `ban/open-sharealike`,
/// while the ShareAlike root `net-sa` stays clean.
#[test]
fn po_suite_1_open_to_sharealike() {
    let r = run_variant("open-to-sharealike");
    assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
    assert_eq!(hits(&r), set(&["ban/open-sharealike"]));
    let open_roots: BTreeSet<Option<String>> = r
        .findings
        .iter()
        .filter(|f| f.rule == "ban/open-sharealike")
        .map(|f| f.root.clone())
        .collect();
    assert_eq!(open_roots, BTreeSet::from([Some("cli".to_string())]));
    assert!(
        pkg_names(closure(&r, "cli"), &closure(&r, "cli").resolved_packages).contains("fx-net-sa")
    );
    assert!(
        pkg_names(
            closure(&r, "net-sa"),
            &closure(&r, "net-sa").resolved_packages
        )
        .contains("fx-net-sa")
    );
}

/// Case 6: `fx-cli` -> `fx-release` fails `ban/release-inbound`.
#[test]
fn po_suite_1_inbound_release() {
    let r = run_variant("inbound-release");
    assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
    assert_eq!(hits(&r), set(&["ban/release-inbound"]));
    let roots_flagged: BTreeSet<Option<String>> = r
        .findings
        .iter()
        .filter(|f| f.rule == "ban/release-inbound")
        .map(|f| f.root.clone())
        .collect();
    assert_eq!(
        roots_flagged,
        BTreeSet::from([None, Some("cli".to_string())]),
        "both declared and linked inbound edges to fx-release must fail"
    );
    assert!(edge_names(closure(&r, "cli")).contains(&("fx-cli".into(), "fx-release".into())));
}

/// Case 7: a test-root receipt offered for case 1's production root is ineligible
/// and fails `units/test-root-for-production`.
#[test]
fn po_suite_1_test_root_receipt() {
    let r = run_variant("test-root-receipt");
    assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
    assert_eq!(hits(&r), set(&["units/test-root-for-production"]));
    assert_eq!(r.ineligible, 1);
    assert!(!closure(&r, "claim").eligible);
    assert!(receipt(&r, "claim").root.test);

    // Confirm CLI `--fixture po-suite-1 --variant test-root-receipt` reports the same failure.
    let (code, stdout, _) = run_cli_variant("test-root-receipt");
    assert_eq!(code, i32::from(deps::EXIT_VIOLATIONS));
    assert!(
        stdout
            .lines()
            .any(|l| l.contains("\"rule\":\"units/test-root-for-production\"")),
        "CLI output must name units/test-root-for-production: {stdout}"
    );
}

/// Case 8: a production-root receipt with one compilation unit removed is ineligible
/// and fails `units/incomplete-evidence`.
#[test]
fn po_suite_1_incomplete_evidence() {
    let r = run_variant("incomplete-evidence");
    assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
    assert_eq!(hits(&r), set(&["units/incomplete-evidence"]));
    assert_eq!(r.ineligible, 1);
    assert!(!closure(&r, "claim").eligible);
    assert!(
        r.findings
            .iter()
            .any(|f| f.detail.contains("--extern fx_helper")),
        "incomplete-evidence finding must name the missing unit dependency: {:#}",
        r.to_json()
    );
}

/// Case 9: the clean baseline workspace passes all production roots with eligible,
/// real-binary receipts.
#[test]
fn po_suite_1_clean_control() {
    let r = run_variant("clean");
    assert_eq!(r.exit(), deps::EXIT_OK, "{:#}", r.to_json());
    assert!(r.findings.is_empty(), "{:#}", r.to_json());
    assert_eq!(r.ineligible, 0);
    assert_eq!(r.closures_raw.len(), 5);
    for c in &r.closures_raw {
        assert!(
            c.eligible && !c.unit_evidence.binary_sha256.is_empty(),
            "clean root `{}` must have eligible real-binary evidence",
            c.root_id
        );
    }

    // Also verify CLI `--fixture po-suite-1 --variant clean --locked` exits 0 cleanly.
    let (code, stdout, report_json) = run_cli_variant("clean");
    assert_eq!(code, i32::from(deps::EXIT_OK));
    assert!(
        stdout.trim().is_empty(),
        "clean CLI run emits no violation lines: {stdout}"
    );
    assert_eq!(report_json["violations"], 0);
    assert_eq!(report_json["ineligible"], 0);
    assert_eq!(report_json["fixture"], "po-suite-1/clean");
}

/// Case 10: PO-SUITE-1 entry in `registries/obligations.toml` registers all tests
/// and all plant + check-deps mutations; baseline is green; each plant (cases 1, 2,
/// 4, 5, 6) is `Killed` with real activation evidence in unit evidence; and each
/// extra checker mutant (cases 2, 4, 7) activates and breaks its named case (§39.6).
#[test]
fn po_suite_1_mutations_registered() {
    // 1. Inspect registries/obligations.toml for PO-SUITE-1.
    let obl_text = fs::read_to_string(repo_root().join("registries/obligations.toml"))
        .expect("read registries/obligations.toml");
    let doc: toml::Value = toml::from_str(&obl_text).expect("parse registries/obligations.toml");
    let row = doc["obligation"]
        .as_array()
        .expect("[[obligation]] array")
        .iter()
        .find(|o| o.get("id").and_then(toml::Value::as_str) == Some("PO-SUITE-1"))
        .expect("PO-SUITE-1 row must exist in registries/obligations.toml");

    let registered_tests: BTreeSet<&str> = row["tests"]
        .as_array()
        .expect("PO-SUITE-1 tests array")
        .iter()
        .filter_map(toml::Value::as_str)
        .collect();
    let expected_tests = [
        "po_suite_1_transitive_runtime_in_pure",
        "po_suite_1_feature_resolved_runtime",
        "po_suite_1_host_only_not_counted",
        "po_suite_1_foreign_source_same_version",
        "po_suite_1_open_to_sharealike",
        "po_suite_1_inbound_release",
        "po_suite_1_test_root_receipt",
        "po_suite_1_incomplete_evidence",
        "po_suite_1_clean_control",
        "po_suite_1_mutations_registered",
    ];
    for t in expected_tests {
        assert!(
            registered_tests.contains(t),
            "PO-SUITE-1 obligation entry must register test `{t}`"
        );
    }

    let registered_mutations: BTreeSet<&str> = row["mutations"]
        .as_array()
        .expect("PO-SUITE-1 mutations array")
        .iter()
        .filter_map(toml::Value::as_str)
        .collect();
    let plant_specs: [(&str, &str, &str, &[&str]); 5] = [
        (
            "mut-po-suite-1-transitive-runtime",
            "transitive-runtime-in-pure",
            "claim",
            &["asup/count"],
        ),
        (
            "mut-po-suite-1-feature-resolved-runtime",
            "feature-resolved-runtime",
            "combined",
            &["asup/count"],
        ),
        (
            "mut-po-suite-1-foreign-source-same-version",
            "foreign-source-same-version",
            "cli",
            &["asup/count", "source/identity"],
        ),
        (
            "mut-po-suite-1-open-to-sharealike",
            "open-to-sharealike",
            "cli",
            &["ban/open-sharealike"],
        ),
        (
            "mut-po-suite-1-inbound-release",
            "inbound-release",
            "cli",
            &["ban/release-inbound"],
        ),
    ];
    let extra_mutant_ids = [
        "mut-po-suite-1-deps-manifest-only",
        "mut-po-suite-1-deps-asup-version-only",
        "mut-po-suite-1-deps-accept-any-receipt",
    ];
    for (mut_id, _, _, _) in &plant_specs {
        assert!(
            registered_mutations.contains(mut_id),
            "PO-SUITE-1 must register plant MutationId `{mut_id}`"
        );
    }
    for mut_id in &extra_mutant_ids {
        assert!(
            registered_mutations.contains(mut_id),
            "PO-SUITE-1 must register extra MutationId `{mut_id}`"
        );
    }

    // 2. Green baseline (case 9).
    let baseline = run_variant("clean");
    assert_eq!(
        baseline.exit(),
        deps::EXIT_OK,
        "mutation proof requires green baseline (case 9)"
    );

    // 3. Verify each of the 5 plant MutationIds is Killed with activation evidence in unit_evidence.
    for (mut_id, variant, root_id, expected_rules) in plant_specs {
        let r = run_variant(variant);
        assert_eq!(
            r.exit(),
            deps::EXIT_VIOLATIONS,
            "{mut_id}: expected Killed (exit 3), got {}",
            r.exit()
        );
        assert_eq!(
            hits(&r),
            set(expected_rules),
            "{mut_id}: expected exact rule(s) {expected_rules:?}"
        );
        let c = closure(&r, root_id);
        let edges = edge_names(c);
        let activated = match variant {
            "transitive-runtime-in-pure" => {
                edges.contains(&("fx-claim".into(), "fx-helper".into()))
                    && edges.contains(&("fx-helper".into(), "asupersync".into()))
            }
            "feature-resolved-runtime" => {
                unit_closure_crates(receipt(&r, root_id), "fx_claim").contains("asupersync")
            }
            "foreign-source-same-version" => {
                c.resolved_packages
                    .iter()
                    .filter(|p| c.name(p) == "asupersync")
                    .count()
                    == 2
            }
            "open-to-sharealike" => edges.contains(&("fx-cli".into(), "fx-net-sa".into())),
            "inbound-release" => edges.contains(&("fx-cli".into(), "fx-release".into())),
            _ => unreachable!(),
        };
        assert!(
            activated,
            "{mut_id}: plant failed to produce activation evidence in `{root_id}` unit_evidence"
        );
        eprintln!(
            "[mutation] {mut_id}: baseline=green outcome=Killed activation=verified rules={:?}",
            expected_rules
        );
    }

    // 4. Verify each of the 3 extra check-deps mutants activates and breaks its named case.
    let m1_before = deps::mutant_activations(CheckMutant::ManifestOnly);
    let m1_report = run_variant_with_mutant("feature-resolved-runtime", CheckMutant::ManifestOnly);
    assert!(
        deps::mutant_activations(CheckMutant::ManifestOnly) > m1_before,
        "mut-po-suite-1-deps-manifest-only must activate"
    );
    assert!(
        !hits(&m1_report).contains("asup/count"),
        "manifest-only mutant must miss case 2's asup/count (proving case 2 kills it): {:?}",
        m1_report.findings
    );

    let m2_before = deps::mutant_activations(CheckMutant::AsupVersionOnly);
    let m2_report =
        run_variant_with_mutant("foreign-source-same-version", CheckMutant::AsupVersionOnly);
    assert!(
        deps::mutant_activations(CheckMutant::AsupVersionOnly) > m2_before,
        "mut-po-suite-1-deps-asup-version-only must activate"
    );
    assert!(
        hits(&m2_report).is_empty(),
        "version-only asupersync mutant must miss case 4's source/identity & asup/count (proving case 4 kills it): {:?}",
        m2_report.findings
    );

    let m3_before = deps::mutant_activations(CheckMutant::AcceptAnyReceipt);
    let m3_report = run_variant_with_mutant("test-root-receipt", CheckMutant::AcceptAnyReceipt);
    assert!(
        deps::mutant_activations(CheckMutant::AcceptAnyReceipt) > m3_before,
        "mut-po-suite-1-deps-accept-any-receipt must activate"
    );
    assert!(
        !hits(&m3_report).contains("units/test-root-for-production") && m3_report.ineligible == 0,
        "accept-any-receipt mutant must miss case 7's units/test-root-for-production (proving case 7 kills it): {:?}",
        m3_report.findings
    );
}
