//! BD-0293 (`frr-rlt.6`) test 7 (`harn1_record_path_and_key`), exercising the real
//! BD-0005.1 `xtask::ledger` checker against the committed GATE-HARN-1 record and
//! planted lower-case / undeclared-key copies.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::ledger::{self, Options};

static SEQ: AtomicU64 = AtomicU64::new(0);

const RECORD_REL: &str = "docs/delivery/gates/GATE-HARN-1/2026-12-02-week1-harness.md";
const KEY_FILE_REL: &str = "registries/gate_keys/GATE-HARN-1.toml";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .expect("canonicalize repo root")
}

fn copy_dir_filtered(src: &Path, dst: &Path, skip_dir_name: Option<&str>) {
    fs::create_dir_all(dst).expect("create target dir");
    for entry in fs::read_dir(src).expect("read source dir") {
        let entry = entry.expect("dir entry");
        let ty = entry.file_type().expect("file type");
        if ty.is_dir() && skip_dir_name.is_some_and(|s| entry.file_name() == s) {
            continue;
        }
        let dst_path = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_filtered(&entry.path(), &dst_path, skip_dir_name);
        } else {
            fs::copy(entry.path(), dst_path).expect("copy file");
        }
    }
}

fn scratch_ledger_copy(repo: &Path, label: &str, skip_harn1_gate_dir: bool) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dst = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("bd0293_harn1_ledger")
        .join(format!("{label}-{}-{n}", std::process::id()));
    let skip = skip_harn1_gate_dir.then_some("GATE-HARN-1");
    copy_dir_filtered(
        &repo.join("docs/delivery"),
        &dst.join("docs/delivery"),
        skip,
    );
    copy_dir_filtered(
        &repo.join("registries/gate_keys"),
        &dst.join("registries/gate_keys"),
        None,
    );
    for extra in [
        "crates/frr-harness/data/criteria.toml",
        "registries/obligations.toml",
        "fixtures/permanent/MANIFEST.toml",
    ] {
        let target = dst.join(extra);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("create linked file parent");
        }
        fs::copy(repo.join(extra), target).expect("copy evidence-linked file");
    }
    dst
}

/// Test 7: the record's path matches CV-1 and its `check` is `week1-harness`, declared in
/// `registries/gate_keys/GATE-HARN-1.toml`; a copy under lower-case `docs/delivery/gates/gate-harn-1/`
/// fails BD-0005.1's `ledger/path-shape`, and a copy whose key is undeclared fails
/// `ledger/undeclared-key`.
#[test]
fn harn1_record_path_and_key() {
    let repo = repo_root();
    assert!(
        repo.join(KEY_FILE_REL).is_file(),
        "key declaration `{KEY_FILE_REL}` must exist"
    );
    assert!(
        repo.join(RECORD_REL).is_file(),
        "filed record `{RECORD_REL}` must exist"
    );

    let key_text = fs::read_to_string(repo.join(KEY_FILE_REL)).expect("read GATE-HARN-1.toml");
    assert!(
        ledger::key_file_problems("GATE-HARN-1", &key_text).is_empty(),
        "GATE-HARN-1.toml failed ledger key schema check"
    );
    let rec_text = fs::read_to_string(repo.join(RECORD_REL)).expect("read filed record");
    let fm = ledger::front_matter(&rec_text).expect("parse filed record front matter");
    assert_eq!(
        fm.get("check").and_then(toml::Value::as_str),
        Some("week1-harness")
    );

    // Real committed ledger must validate cleanly with 0 violations.
    let clean = ledger::run(&Options {
        repo: repo.clone(),
        base: None,
    })
    .expect("run ledger check on committed repo");
    assert!(
        clean.violations.is_empty(),
        "committed repo ledger must have 0 violations: {:#?}",
        clean.violations
    );
    assert!(clean.records >= 1 && clean.uses >= 1);

    // Negative 1: copy under lower-case folder `docs/delivery/gates/gate-harn-1/` fails `ledger/path-shape`.
    // Omit `GATE-HARN-1/` in the scratch tree so case-insensitive filesystems (macOS APFS)
    // preserve the lower-case `gate-harn-1` directory name.
    let lc_tree = scratch_ledger_copy(&repo, "lowercase-folder", true);
    let lc_rel = "docs/delivery/gates/gate-harn-1/2026-12-02-week1-harness.md";
    let lc_path = lc_tree.join(lc_rel);
    fs::create_dir_all(lc_path.parent().expect("parent")).expect("create lowercase gate dir");
    fs::write(&lc_path, &rec_text).expect("write lowercase copy");

    let lc_report = ledger::run(&Options {
        repo: lc_tree,
        base: None,
    })
    .expect("run ledger check on lowercase copy");
    assert!(
        lc_report
            .violations
            .iter()
            .any(|v| v.rule == "ledger/path-shape" && v.path == lc_rel),
        "lower-case folder `{lc_rel}` must trigger ledger/path-shape, got: {:#?}",
        lc_report.violations
    );

    // Negative 2: copy under undeclared key `week1-acceptance` fails `ledger/undeclared-key`.
    let uk_tree = scratch_ledger_copy(&repo, "undeclared-key", false);
    let uk_rel = "docs/delivery/gates/GATE-HARN-1/2026-12-02-week1-acceptance.md";
    let uk_path = uk_tree.join(uk_rel);
    let uk_text = rec_text.replacen(
        "check = \"week1-harness\"",
        "check = \"week1-acceptance\"",
        1,
    );
    assert_ne!(uk_text, rec_text);
    fs::write(&uk_path, uk_text).expect("write undeclared-key copy");
    ledger::append_index(&uk_tree, &uk_path, None, &ledger::utc_now())
        .expect("index undeclared-key copy");

    let uk_report = ledger::run(&Options {
        repo: uk_tree,
        base: None,
    })
    .expect("run ledger check on undeclared-key copy");
    assert_eq!(
        uk_report.count("ledger/undeclared-key"),
        1,
        "undeclared key copy must trigger exactly 1 ledger/undeclared-key, got: {:#?}",
        uk_report.violations
    );
    assert!(
        uk_report
            .violations
            .iter()
            .any(|v| v.rule == "ledger/undeclared-key" && v.path == uk_rel),
        "expected ledger/undeclared-key on `{uk_rel}`, got: {:#?}",
        uk_report.violations
    );

    eprintln!(
        "harn1_record_path_and_key: real xtask::ledger clean (0 violations), lowercase->{lc_rel} (ledger/path-shape), undeclared->{uk_rel} (ledger/undeclared-key)"
    );
}
