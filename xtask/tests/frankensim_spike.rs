//! BD-0060 (`frr-vw6.1`) unit tests: all 11 named tests covering
//! `lifts/manifest.toml`, `xtask check-lifts`, Tool-run receipt and posture
//! evaluation, `GATE-FSIM-RECONV` lock measurement, ADR week-4 deadline check,
//! and workspace manifest scan (`KILL-KERN-FSDEP`, `KILL-MAT-2`).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::frankensim_spike::{
    self, ADR_REL_PATH, MANIFEST_REL_PATH, REQUIRED_CANDIDATES, ReconvVerdict, TOOL_RUN_REL_PATH,
    ToolPhase, ToolPosture, ToolRunReceipt, ToolStageFailure,
};
use xtask::lifts;

static SEQ: AtomicU64 = AtomicU64::new(0);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn scratch(name: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd0060-{name}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

fn copy_file(src: &Path, dst: &Path) {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::copy(src, dst)
        .unwrap_or_else(|e| panic!("copy {} -> {}: {e}", src.display(), dst.display()));
}

/// Stage a minimal workspace copy that `xtask check-lifts` can validate
/// (registries/lifts.toml, the landed Philox lift, and lifts/manifest.toml).
fn stage_lifts_workspace(name: &str) -> PathBuf {
    let ws = scratch(name);
    let r = root();
    for rel in [
        "registries/lifts.toml",
        "crates/frr-core/src/rng/philox.rs",
        MANIFEST_REL_PATH,
    ] {
        copy_file(&r.join(rel), &ws.join(rel));
    }
    ws
}

fn load_committed_receipt() -> ToolRunReceipt {
    let path = root().join(TOOL_RUN_REL_PATH);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).expect("parse committed lifts/matdb_tool_run.json")
}

/// Test 1: committed `lifts/manifest.toml` satisfies the schema, provenance,
/// licence, Lift-specific fields, and cross-checks against `registries/lifts.toml`.
#[test]
fn lifts_manifest_schema_valid() {
    let rep = lifts::run(&lifts::Options {
        repo: root(),
        lifts: PathBuf::from("registries/lifts.toml"),
    })
    .unwrap_or_else(|(c, e)| panic!("check-lifts failed exit {c}: {e}"));
    eprintln!(
        "lifts_manifest_schema_valid: rows={} lifted_files={} violations={:?}",
        rep.rows, rep.lifted_files, rep.violations
    );
    assert_eq!(
        rep.exit(),
        lifts::EXIT_OK,
        "committed lifts/manifest.toml and registries/lifts.toml must pass check-lifts: {:?}",
        rep.violations
    );
    assert!(
        rep.violations.is_empty(),
        "unexpected violations: {:?}",
        rep.violations
    );

    let mrep = frankensim_spike::validate_lifts_manifest(
        &root(),
        &root().join(MANIFEST_REL_PATH),
        Some(&root().join("registries/lifts.toml")),
    )
    .expect("manifest validates");
    assert_eq!(
        mrep.candidates,
        REQUIRED_CANDIDATES.len(),
        "expected {} candidates in lifts/manifest.toml",
        REQUIRED_CANDIDATES.len()
    );
    assert!(mrep.violations.is_empty(), "{:?}", mrep.violations);
}

/// Test 2 (mutant): removing one `Lift` row's `licence` fails `check-lifts` and
/// names both the row and the `licence` field.
#[test]
fn lift_row_missing_licence_fails() {
    let ws = stage_lifts_workspace("missing-licence");
    let mpath = ws.join(MANIFEST_REL_PATH);
    let text = fs::read_to_string(&mpath).unwrap();
    let needle = "id = \"FSIM-EPROC-PAIRWISE-RACE\"\ncandidate = \"fs-eproc::PairwiseRace\"\nposture = \"Lift\"\nstatus = \"planned\"\nsource_path = \"crates/fs-eproc/src/lib.rs\"\nrevision = \"fa79f7eb0550e5c0a3af63df5df5819113806056\"\nlicence = \"LICENSE (MIT with OpenAI/Anthropic Rider)\"\n";
    let replacement = "id = \"FSIM-EPROC-PAIRWISE-RACE\"\ncandidate = \"fs-eproc::PairwiseRace\"\nposture = \"Lift\"\nstatus = \"planned\"\nsource_path = \"crates/fs-eproc/src/lib.rs\"\nrevision = \"fa79f7eb0550e5c0a3af63df5df5819113806056\"\n";
    assert!(
        text.contains(needle),
        "expected FSIM-EPROC-PAIRWISE-RACE block in lifts/manifest.toml"
    );
    fs::write(&mpath, text.replacen(needle, replacement, 1)).unwrap();

    let rep = lifts::run(&lifts::Options {
        repo: ws,
        lifts: PathBuf::from("registries/lifts.toml"),
    })
    .expect("check-lifts runs on mutated manifest");
    eprintln!(
        "lift_row_missing_licence_fails: violations={:?}",
        rep.violations
    );
    assert_eq!(rep.exit(), lifts::EXIT_VIOLATIONS);
    assert!(
        rep.violations.iter().any(|v| {
            v.rule == "lifts/licence-missing"
                && v.detail.contains("FSIM-EPROC-PAIRWISE-RACE")
                && v.detail.contains("licence")
        }),
        "expected lifts/licence-missing naming row and licence field, got {:?}",
        rep.violations
    );
}

/// Test 3 (mutant): setting a row's posture to `Link` fails `check-lifts` and
/// names the closed posture set `{Lift, Pattern, Oracle, Tool, Bridge, Defer}`.
#[test]
fn unknown_posture_fails() {
    let ws = stage_lifts_workspace("unknown-posture");
    let mpath = ws.join(MANIFEST_REL_PATH);
    let text = fs::read_to_string(&mpath).unwrap();
    let mutated = text.replacen("posture = \"Defer\"", "posture = \"Link\"", 1);
    assert_ne!(text, mutated, "mutation must change a posture field");
    fs::write(&mpath, mutated).unwrap();

    let rep = lifts::run(&lifts::Options {
        repo: ws,
        lifts: PathBuf::from("registries/lifts.toml"),
    })
    .expect("check-lifts runs on mutated manifest");
    eprintln!("unknown_posture_fails: violations={:?}", rep.violations);
    assert_eq!(rep.exit(), lifts::EXIT_VIOLATIONS);
    assert!(
        rep.violations.iter().any(|v| {
            v.rule == "lifts/unknown-posture"
                && v.detail.contains("Link")
                && v.detail
                    .contains("Lift, Pattern, Oracle, Tool, Bridge, Defer")
        }),
        "expected lifts/unknown-posture naming closed posture set, got {:?}",
        rep.violations
    );
}

/// Test 4: the manifest covers every Scope item 2 named candidate (including
/// all six expanded Rail Mill leaf-law entries) exactly once with its posture.
#[test]
fn inventory_covers_named_candidates() {
    let mpath = root().join(MANIFEST_REL_PATH);
    let errs = frankensim_spike::check_named_candidates_coverage(&mpath)
        .expect("check_named_candidates_coverage");
    eprintln!(
        "inventory_covers_named_candidates: checked {} candidates, errors={:?}",
        REQUIRED_CANDIDATES.len(),
        errs
    );
    assert!(
        errs.is_empty(),
        "missing or mismatched candidates: {errs:?}"
    );

    // Paired negative control: dropping one candidate must fail coverage.
    let ws = scratch("drop-candidate");
    let copy_path = ws.join("manifest.toml");
    let text = fs::read_to_string(&mpath).unwrap();
    let dropped = text.replace(
        "candidate = \"fs-material::stress_life_walker_resolver\"",
        "candidate = \"fs-material::dropped\"",
    );
    fs::write(&copy_path, dropped).unwrap();
    let bad = frankensim_spike::check_named_candidates_coverage(&copy_path).unwrap();
    assert!(
        bad.iter()
            .any(|e| e.contains("fs-material::stress_life_walker_resolver")),
        "dropping a named candidate must be detected: {bad:?}"
    );
}

/// Test 5: the committed tool-run receipt carries revision, toolchain, binary,
/// manifest, and output digests, exit status for all four invocations, and a
/// typed refusal (not a value) on the out-of-support query.
#[test]
fn tool_run_receipt_complete() {
    let receipt = load_committed_receipt();
    let errs = frankensim_spike::validate_tool_run_receipt(&receipt);
    let posture = frankensim_spike::evaluate_tool_posture(&receipt);
    let digest = frankensim_spike::steps_receipt_digest(&receipt);
    eprintln!("tool_run_receipt_complete: posture={posture:?} steps_digest={digest} errs={errs:?}");
    assert!(errs.is_empty(), "tool-run receipt incomplete: {errs:?}");
    assert_eq!(posture, ToolPosture::Usable);
    let inv = receipt.invocations.expect("invocations present");
    assert_eq!(inv.pack.exit_code, 0);
    assert_eq!(inv.pack.run1_output_digest, inv.pack.run2_output_digest);
    assert_eq!(inv.catalog_discovery.exit_code, 0);
    assert!(inv.catalog_discovery.seed_source_listed);
    assert_eq!(inv.in_support_query.exit_code, 0);
    assert_eq!(inv.in_support_query.outcome, "value");
    assert!(inv.in_support_query.value_si.is_some());
    assert_ne!(inv.out_of_support_query.exit_code, 0);
    assert_eq!(inv.out_of_support_query.outcome, "refusal");
    assert!(inv.out_of_support_query.value_si.is_none());
    assert!(
        inv.out_of_support_query
            .refusal_message
            .as_deref()
            .is_some_and(|m| m.contains("extrapolation refused"))
    );
}

/// Test 6 (mutant): a receipt whose out-of-support query returns a number must
/// evaluate to `Unproven { phase: Query, .. }`.
#[test]
fn out_of_support_value_is_failure() {
    let mut receipt = load_committed_receipt();
    let inv = receipt.invocations.as_mut().expect("invocations");
    inv.out_of_support_query.exit_code = 0;
    inv.out_of_support_query.outcome = "value".into();
    inv.out_of_support_query.value_si = Some(68_000_000_000.0);
    inv.out_of_support_query.refusal_message = None;

    let posture = frankensim_spike::evaluate_tool_posture(&receipt);
    eprintln!("out_of_support_value_is_failure: posture={posture:?}");
    assert!(
        matches!(
            posture,
            ToolPosture::Unproven {
                phase: ToolPhase::Query,
                ..
            }
        ),
        "silent extrapolation on out-of-support query must compute Unproven {{ phase: Query }}, got {posture:?}"
    );
}

/// Test 7: a receipt whose `matdb-pack` build fails at phase `build` emits
/// `Unproven { cause, phase: Build }` in the ADR generator, and ADR validation
/// still passes (M0 does not wait on frankensim per §43.13, KILL-MAT-2).
#[test]
fn tool_failure_recorded_not_blocking() {
    let mut receipt = load_committed_receipt();
    receipt.invocations = None;
    receipt.stage_failure = Some(ToolStageFailure {
        phase: ToolPhase::Build,
        cause: "upstream nightly-2026-07-06 toolchain unavailable on validator host".into(),
        exit_code: Some(101),
    });
    let posture = frankensim_spike::evaluate_tool_posture(&receipt);
    receipt.tool_posture = posture.clone();

    assert!(
        matches!(
            posture,
            ToolPosture::Unproven {
                phase: ToolPhase::Build,
                ..
            }
        ),
        "build failure must produce Unproven {{ phase: Build }}, got {posture:?}"
    );

    let lock_062 = b"version = 4\n[[package]]\nname = \"asupersync\"\nversion = \"0.6.2\"\n";
    let lock_070 = b"version = 4\n[[package]]\nname = \"asupersync\"\nversion = \"0.7.0\"\n";
    let committed = frankensim_spike::measure_lock("committed", lock_062).unwrap();
    let working = frankensim_spike::measure_lock("working", lock_070).unwrap();
    let reconv = frankensim_spike::evaluate_reconv(
        committed,
        working,
        "nightly-2026-07-06",
        "1.100.0",
        "0.7.0",
    );

    let front_matter = frankensim_spike::render_adr_front_matter(
        "2026-12-04",
        &receipt,
        &reconv,
        &["fs-ports", "fs-system"],
    );
    let ws = scratch("unproven-adr");
    let adr_path = ws.join(ADR_REL_PATH);
    fs::create_dir_all(adr_path.parent().unwrap()).unwrap();
    fs::write(&adr_path, format!("{front_matter}\n# Generated ADR\n")).unwrap();

    let expected_digest = frankensim_spike::steps_receipt_digest(&receipt);
    let check = frankensim_spike::validate_adr(&ws, &adr_path, Some(&expected_digest))
        .expect("validate generated Unproven ADR");
    eprintln!("tool_failure_recorded_not_blocking: check={check:?}");
    assert_eq!(check.tool_posture, "Unproven");
    assert!(
        check.violations.is_empty(),
        "Unproven tool posture must not block ADR checks (KILL-MAT-2): {:?}",
        check.violations
    );
}

/// Test 8: re-measuring committed and working locks gives the identical
/// asupersync package-ID list, count, digest, and verdict twice.
#[test]
fn reconv_measurement_reproducible() {
    // Representative committed survey lock (asupersync 0.6.2 path/local) and
    // working lock (asupersync 0.7.0 path/local) matching the measured frankensim
    // checkout locks.
    let committed_bytes = concat!(
        "version = 4\n\n",
        "[[package]]\nname = \"asupersync\"\nversion = \"0.6.2\"\n\n",
        "[[package]]\nname = \"fs-exec\"\nversion = \"0.0.1\"\n",
    )
    .as_bytes();
    let working_bytes = concat!(
        "version = 4\n\n",
        "[[package]]\nname = \"asupersync\"\nversion = \"0.7.0\"\n\n",
        "[[package]]\nname = \"fs-exec\"\nversion = \"0.0.1\"\n",
    )
    .as_bytes();

    let run_once = || {
        let c = frankensim_spike::measure_lock("committed", committed_bytes).unwrap();
        let w = frankensim_spike::measure_lock("working", working_bytes).unwrap();
        frankensim_spike::evaluate_reconv(c, w, "nightly-2026-07-06", "1.100.0", "0.7.0")
    };

    let r1 = run_once();
    let r2 = run_once();
    eprintln!("reconv_measurement_reproducible: verdict={:?}", r1.verdict);
    assert_eq!(r1, r2, "reconv measurement must be deterministic");
    assert!(matches!(r1.verdict, ReconvVerdict::Fail { .. }));
    assert_eq!(r1.committed.count, 1);
    assert_eq!(r1.working.count, 1);
    assert_eq!(r1.committed.asupersync_ids[0].version, "0.6.2");
    assert_eq!(r1.working.asupersync_ids[0].version, "0.7.0");
}

/// Test 9 (known answer):
/// - Fixture 1: lock resolving asupersync 0.6.2 and 0.7.0 -> count 2, FAIL
///   naming the one-identity clause.
/// - Fixture 2: lock resolving one 0.7.0 identity with nightly toolchain pin ->
///   count 1, toolchain clause failing, verdict FAIL.
/// - Control: one 0.7.0 identity with matching 1.100.0 toolchain -> PASS.
#[test]
fn reconv_two_identities_is_fail() {
    let two_ids_lock = concat!(
        "version = 4\n\n",
        "[[package]]\nname = \"asupersync\"\nversion = \"0.6.2\"\n",
        "source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n",
        "[[package]]\nname = \"asupersync\"\nversion = \"0.7.0\"\n",
    )
    .as_bytes();
    let m_two = frankensim_spike::measure_lock("fixture-two-ids", two_ids_lock).unwrap();
    assert_eq!(
        m_two.count, 2,
        "expected 2 asupersync identities: {m_two:?}"
    );
    let rep_two =
        frankensim_spike::evaluate_reconv(m_two.clone(), m_two, "1.100.0", "1.100.0", "0.7.0");
    eprintln!("reconv_two_identities_is_fail (fixture 1): {rep_two:?}");
    match &rep_two.verdict {
        ReconvVerdict::Fail { failing_clauses } => {
            assert!(
                failing_clauses
                    .iter()
                    .any(|c| c == "one-asupersync-identity"),
                "expected one-asupersync-identity clause, got {failing_clauses:?}"
            );
        }
        ReconvVerdict::Pass => panic!("two asupersync identities must FAIL"),
    }

    let one_070_lock = concat!(
        "version = 4\n\n",
        "[[package]]\nname = \"asupersync\"\nversion = \"0.7.0\"\n",
        "source = \"git+https://github.com/Dicklesworthstone/asupersync?tag=v0.7.0#d4e24e82e22d0d87efab0534d2de9dc39d4cb282\"\n",
    )
    .as_bytes();
    let m_one = frankensim_spike::measure_lock("fixture-one-070", one_070_lock).unwrap();
    assert_eq!(m_one.count, 1);
    let rep_nightly = frankensim_spike::evaluate_reconv(
        m_one.clone(),
        m_one.clone(),
        "nightly-2026-07-06",
        "1.100.0",
        "0.7.0",
    );
    eprintln!("reconv_two_identities_is_fail (fixture 2): {rep_nightly:?}");
    assert!(!rep_nightly.toolchains_match);
    match &rep_nightly.verdict {
        ReconvVerdict::Fail { failing_clauses } => {
            assert_eq!(failing_clauses, &["matching-toolchain"]);
        }
        ReconvVerdict::Pass => panic!("nightly toolchain mismatch must FAIL"),
    }

    // Positive control: exact one 0.7.0 identity + matching toolchain -> PASS.
    let rep_pass =
        frankensim_spike::evaluate_reconv(m_one.clone(), m_one, "1.100.0", "1.100.0", "0.7.0");
    assert_eq!(rep_pass.verdict, ReconvVerdict::Pass);
}

/// Test 10: committed ADR is dated `<= 2026-12-28` and matches the steps-2-5
/// receipt digest; a planted date of `2027-01-04` fails and requires a
/// missed-date event file (`§43.14`).
#[test]
fn adr_dated_by_week4() {
    let receipt = load_committed_receipt();
    let expected_digest = frankensim_spike::steps_receipt_digest(&receipt);
    let adr_path = root().join(ADR_REL_PATH);
    let rep = frankensim_spike::validate_adr(&root(), &adr_path, Some(&expected_digest))
        .expect("validate committed ADR");
    eprintln!("adr_dated_by_week4 (committed): {rep:?}");
    assert!(
        rep.date_le_week4,
        "ADR date {} must be <= 2026-12-28",
        rep.date
    );
    assert!(rep.receipt_digest_matches);
    assert!(
        rep.violations.is_empty(),
        "ADR violations: {:?}",
        rep.violations
    );

    // Planted negative: date moved past M0 week 4 to 2027-01-04 without event file.
    let ws = scratch("adr-late");
    let copy_adr = ws.join(ADR_REL_PATH);
    fs::create_dir_all(copy_adr.parent().unwrap()).unwrap();
    let text = fs::read_to_string(&adr_path).unwrap();
    let late = text.replacen(
        &format!("date = \"{}\"", rep.date),
        "date = \"2027-01-04\"",
        1,
    );
    assert_ne!(text, late, "date replacement must apply");
    fs::write(&copy_adr, &late).unwrap();

    let late_rep = frankensim_spike::validate_adr(&ws, &copy_adr, Some(&expected_digest))
        .expect("validate late ADR");
    eprintln!("adr_dated_by_week4 (planted 2027-01-04): {late_rep:?}");
    assert!(!late_rep.date_le_week4);
    assert!(
        late_rep.violations.iter().any(|v| {
            v.contains("2027-01-04")
                && v.contains("docs/delivery/events/2027-01-04-frankensim-verdict-missed.md")
        }),
        "late ADR without missed-date event must fail: {:?}",
        late_rep.violations
    );

    // Filing the missed-date event resolves the deadline violation.
    let ev = ws.join("docs/delivery/events/2027-01-04-frankensim-verdict-missed.md");
    fs::create_dir_all(ev.parent().unwrap()).unwrap();
    fs::write(&ev, "+++\nevent = \"MissedDate\"\n+++\n").unwrap();
    let with_event = frankensim_spike::validate_adr(&ws, &copy_adr, Some(&expected_digest))
        .expect("validate late ADR with event");
    assert!(with_event.missed_date_event_present);
    assert!(
        with_event.violations.is_empty(),
        "late ADR with missed-date event should have no violations: {:?}",
        with_event.violations
    );
}

/// Test 11 (mutant): the real workspace has zero frankensim manifest edges, and
/// a planted `frr-*` `Cargo.toml` referencing `../frankensim/crates/fs-material`
/// fails naming the crate and path.
#[test]
fn no_frr_manifest_references_checkout() {
    let real_hits =
        frankensim_spike::scan_frr_manifests_for_frankensim(&root()).expect("scan real workspace");
    eprintln!("no_frr_manifest_references_checkout (real): hits={real_hits:?}");
    assert!(
        real_hits.is_empty(),
        "real workspace must not reference frankensim: {real_hits:?}"
    );

    let ws = scratch("planted-fsim-edge");
    copy_file(&root().join("Cargo.toml"), &ws.join("Cargo.toml"));
    let planted_manifest = ws.join("crates/frr-planted/Cargo.toml");
    fs::create_dir_all(planted_manifest.parent().unwrap()).unwrap();
    fs::write(
        &planted_manifest,
        concat!(
            "[package]\n",
            "name = \"frr-planted\"\n",
            "version = \"0.1.0\"\n",
            "edition = \"2024\"\n\n",
            "[dependencies]\n",
            "fs-material = { path = \"../frankensim/crates/fs-material\" }\n",
        ),
    )
    .unwrap();

    let hits =
        frankensim_spike::scan_frr_manifests_for_frankensim(&ws).expect("scan planted workspace");
    eprintln!("no_frr_manifest_references_checkout (planted): hits={hits:?}");
    assert!(
        hits.iter().any(|h| {
            h.crate_name == "frr-planted"
                && h.reference.contains("../frankensim/crates/fs-material")
        }),
        "planted frankensim path edge must fail naming crate and path, got {hits:?}"
    );
}
