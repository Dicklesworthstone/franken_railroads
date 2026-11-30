//! Shared helpers for the ledger tests (BD-0005, BD-0005.1): a scratch copy
//! of the committed clean fixture ledger `xtask/fixtures/ledger/clean/` plus
//! the real `docs/delivery/_template/`, planted files, and the checker run
//! through the library. Scratch trees are kept for inspection.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::ledger::{self, Options, Report};

static N: AtomicU64 = AtomicU64::new(0);

pub const LINK: &str = r#"["docs/delivery/receipts/BD-0010/2026-12-30-week0_archive_verify.json"]"#;

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

pub fn read(rel: &str) -> String {
    fs::read_to_string(repo_root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// A scratch repo: the clean fixture ledger with the real templates.
pub fn fixture(name: &str) -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("ledger-{name}-{}-{n}", std::process::id()));
    copy_dir(&repo_root().join("xtask/fixtures/ledger/clean"), &d);
    copy_dir(
        &repo_root().join("docs/delivery/_template"),
        &d.join("docs/delivery/_template"),
    );
    d
}

pub fn run(repo: &Path) -> Report {
    report(repo, None)
}

pub fn report(repo: &Path, base: Option<&Path>) -> Report {
    let r = ledger::run(&Options {
        repo: repo.to_path_buf(),
        base: base.map(Path::to_path_buf),
    })
    .unwrap();
    eprintln!("[{}] {:#}", repo.display(), r.to_json());
    r
}

pub fn put(repo: &Path, rel: &str, text: &str) {
    let p = repo.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// File a planted file: write it and append its index row.
pub fn file(repo: &Path, rel: &str, text: &str) {
    put(repo, rel, text);
    ledger::append_index(repo, &repo.join(rel), None, "2026-12-01T00:00:00Z").unwrap();
}

/// A complete gate record; `verdict` and `links` are raw TOML.
pub fn record(
    gate: &str,
    check: &str,
    date: &str,
    filer: Option<&str>,
    verdict: &str,
    links: &str,
) -> String {
    let filer = filer.map_or(String::new(), |f| format!("filer = \"{f}\"\n"));
    format!(
        r#"+++
gate = "{gate}"
spec = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
check = "{check}"
kind = "Integrity"
commit = "889398b"
inputs = []
measured = []
measured_by = "fixture"
date = "{date}"
verdict = {verdict}
{filer}reviewer = "fixture reviewer"
owner_row = "§0 {gate}"
evidence_links = {links}

[scope]
Profile = "core/reference"

[execution]
tool = "fixture"
config = ""
fixture = ""
result = "exit 0"

[evidence]
path = "docs/delivery/receipts/BD-0010/2026-12-30-week0_archive_verify.json"
sha256 = "sha256:3333333333333333333333333333333333333333333333333333333333333333"

[denominator]
unit = "targets"
count = 1
dependence_unit = "target"
+++

planted record
"#
    )
}

pub fn key_file(gate: &str, tables: &[(&str, &str)]) -> String {
    let mut s = format!("gate = \"{gate}\"\nowner_row = \"§0 {gate}\"\n");
    for (key, filer) in tables {
        s.push_str(&format!(
            "\n[keys.{key}]\nfiler = \"{filer}\"\nkind = \"Integrity\"\ncriterion = \"fixture criterion {key}\"\nsince = \"2026-12-01\"\n"
        ));
    }
    s
}

pub fn rules(r: &Report) -> Vec<(&'static str, String)> {
    r.violations
        .iter()
        .map(|v| (v.rule, v.path.clone()))
        .collect()
}
