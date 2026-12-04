//! BD-0019 (`frr-lye.1`) parent-level acceptance checks:
//! - `frr_claim_closure_only_core` (§35.2 layer rule: `frr-claim` depends only on `frr-core`
//!   among workspace crates).
//! - `frr_claim_forbids_unsafe_and_ambient_time` (crate-root `#![forbid(unsafe_code)]`, zero
//!   ambient time, I/O, network, or `asupersync` imports).
//! - `gauge_type_index_single_definitions` (§8.6 single-definition lint via `xtask plan-check`;
//!   kills `mut-claim-dup-claimtype`).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

const RULE: &str = "plan-check/shared-reference-single-home";

static N: AtomicU64 = AtomicU64::new(0);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .expect("canonical repo root")
}

fn cargo_bin() -> std::ffi::OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}

fn plan_check(args: &[&str]) -> (Option<i32>, Vec<Value>) {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("plan-check")
        .arg("--repo")
        .arg(root())
        .args(args)
        .output()
        .expect("spawn xtask plan-check");
    let stderr = String::from_utf8_lossy(&o.stderr);
    if !stderr.is_empty() {
        eprintln!("[plan-check {args:?}] stderr:\n{stderr}");
    }
    let lines = String::from_utf8(o.stdout)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("bad JSON line {l:?}: {e}")))
        .collect();
    (o.status.code(), lines)
}

fn summary(lines: &[Value]) -> &Value {
    lines
        .iter()
        .rfind(|v| v["check"] == "plan-check")
        .expect("plan-check summary line")
}

/// Strip `//` line comments, `/* */` block comments, and string/char literals while preserving
/// line count so static purity checks inspect code tokens only.
fn strip_comments_and_strings(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < b.len() {
        if i + 1 < b.len() && b[i] == b'/' && b[i + 1] == b'/' {
            while i < b.len() && b[i] != b'\n' {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        if i + 1 < b.len() && b[i] == b'/' && b[i + 1] == b'*' {
            let mut depth = 1usize;
            out.push_str("  ");
            i += 2;
            while i < b.len() && depth > 0 {
                if i + 1 < b.len() && b[i] == b'/' && b[i + 1] == b'*' {
                    depth += 1;
                    out.push_str("  ");
                    i += 2;
                } else if i + 1 < b.len() && b[i] == b'*' && b[i + 1] == b'/' {
                    depth -= 1;
                    out.push_str("  ");
                    i += 2;
                } else {
                    out.push(if b[i] == b'\n' { '\n' } else { ' ' });
                    i += 1;
                }
            }
            continue;
        }
        // Raw strings: r"...", r#"..."#, br#"..."#
        if (b[i] == b'r' || (b[i] == b'b' && i + 1 < b.len() && b[i + 1] == b'r'))
            && i.checked_sub(1)
                .is_none_or(|p| !(b[p].is_ascii_alphanumeric() || b[p] == b'_'))
        {
            let start = i;
            let mut j = if b[i] == b'b' { i + 2 } else { i + 1 };
            let mut hashes = 0usize;
            while j < b.len() && b[j] == b'#' {
                hashes += 1;
                j += 1;
            }
            if j < b.len() && b[j] == b'"' {
                j += 1;
                while j < b.len() {
                    if b[j] == b'"'
                        && j + 1 + hashes <= b.len()
                        && b[j + 1..j + 1 + hashes].iter().all(|&c| c == b'#')
                    {
                        j += 1 + hashes;
                        break;
                    }
                    j += 1;
                }
                for &byte in &b[start..j] {
                    out.push(if byte == b'\n' { '\n' } else { ' ' });
                }
                i = j;
                continue;
            }
        }
        // Char literals like `'"'` or `'\''` (do not confuse lifetimes `'a` with char literals).
        if b[i] == b'\'' {
            if i + 2 < b.len() && b[i + 1] == b'\\' {
                let mut j = i + 3;
                while j < b.len() && b[j] != b'\'' && b[j] != b'\n' {
                    j += 1;
                }
                if j < b.len() && b[j] == b'\'' {
                    for _ in i..=j {
                        out.push(' ');
                    }
                    i = j + 1;
                    continue;
                }
            } else if i + 2 < b.len() && b[i + 2] == b'\'' && b[i + 1] != b'\n' {
                out.push_str("   ");
                i += 3;
                continue;
            }
        }
        if b[i] == b'"' {
            out.push(' ');
            i += 1;
            while i < b.len() {
                if b[i] == b'\\' && i + 1 < b.len() {
                    out.push_str("  ");
                    i += 2;
                } else if b[i] == b'"' {
                    out.push(' ');
                    i += 1;
                    break;
                } else {
                    out.push(if b[i] == b'\n' { '\n' } else { ' ' });
                    i += 1;
                }
            }
            continue;
        }
        let ch = src[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// BD-0019 parent check 1: `cargo tree -p frr-claim -e normal,build,features` lists only
/// `frr-core` among workspace crates (§35.2 layer rule).
#[test]
fn frr_claim_closure_only_core() {
    let repo = root();
    let out = Command::new(cargo_bin())
        .args([
            "tree",
            "-p",
            "frr-claim",
            "-e",
            "normal,build,features",
            "--offline",
            "--locked",
            "--prefix",
            "none",
        ])
        .current_dir(&repo)
        .output()
        .expect("run cargo tree -p frr-claim");
    assert!(
        out.status.success(),
        "cargo tree failed (exit {:?}):\n{}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).expect("utf8 cargo tree output");
    let crates_dir = repo.join("crates").to_string_lossy().into_owned();
    let mut workspace_crates = BTreeSet::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.contains(&crates_dir)
            && let Some(pkg_name) = trimmed.split_whitespace().next()
        {
            workspace_crates.insert(pkg_name.to_owned());
        }
    }
    let expected = BTreeSet::from(["frr-claim".to_owned(), "frr-core".to_owned()]);
    assert_eq!(
        workspace_crates, expected,
        "frr-claim normal/build/feature closure must contain ONLY frr-core among workspace crates; saw {workspace_crates:?}"
    );
    eprintln!(
        "frr_claim_closure_only_core: verified cargo tree workspace closure = {workspace_crates:?}"
    );
}

/// BD-0019 parent check 2: `frr-claim` crate root has `#![forbid(unsafe_code)]`, and no source
/// file imports `std::time::SystemTime::now`, `Instant::now`, `std::fs`, `std::net`, or
/// `asupersync`.
#[test]
fn frr_claim_forbids_unsafe_and_ambient_time() {
    let repo = root();
    let claim_src = repo.join("crates/frr-claim/src");
    let lib_rs = fs::read_to_string(claim_src.join("lib.rs")).expect("read frr-claim/src/lib.rs");
    assert!(
        lib_rs.contains("#![forbid(unsafe_code)]"),
        "crates/frr-claim/src/lib.rs must declare crate-root `#![forbid(unsafe_code)]`"
    );

    let mut files = Vec::new();
    collect_rs_files(&claim_src, &mut files);
    assert!(
        !files.is_empty(),
        "expected source files in {}",
        claim_src.display()
    );

    let banned = [
        "SystemTime::now",
        "Instant::now",
        "std::time",
        "std::fs",
        "std::net",
        "asupersync",
    ];
    for file in &files {
        let raw = fs::read_to_string(file).unwrap();
        let code = strip_comments_and_strings(&raw);
        for needle in banned {
            assert!(
                !code.contains(needle),
                "purity violation in {}: found `{needle}`",
                file.display()
            );
        }
        // Only `#![forbid(unsafe_code)]` may mention `unsafe`.
        for (idx, line) in code.lines().enumerate() {
            if line.contains("unsafe") && !line.contains("forbid(unsafe_code)") {
                panic!(
                    "unsafe token in {}:{}: {}",
                    file.display(),
                    idx + 1,
                    line.trim()
                );
            }
        }
    }

    // Confirm workspace-level determinism and capability checks also pass cleanly.
    for check in ["check-det", "check-caps"] {
        let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg(check)
            .current_dir(&repo)
            .output()
            .unwrap_or_else(|e| panic!("spawn xtask {check}: {e}"));
        assert!(
            o.status.success(),
            "xtask {check} failed:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
    }

    eprintln!(
        "frr_claim_forbids_unsafe_and_ambient_time: verified #![forbid(unsafe_code)] and purity across {} frr-claim source files",
        files.len()
    );
}

/// BD-0019 parent check 3: `xtask plan-check` reports every Gauge type name defined once
/// (§8.6), kills `mut-claim-dup-claimtype` (a second `ClaimType` declared in `frr-claim`),
/// and rejects a planted duplicate `ClaimType` in a scratch workspace.
#[test]
fn gauge_type_index_single_definitions() {
    // 1. Committed workspace check (kills `mut-claim-dup-claimtype` when feature is active).
    let (code, lines) = plan_check(&[]);
    let s = summary(&lines);
    let gw = &s["facts"]["single_home"]["gauge_wire"];
    eprintln!("gauge_type_index_single_definitions committed gauge_wire: {gw}");
    assert_eq!(
        code,
        Some(0),
        "xtask plan-check must exit 0 on committed workspace (fails under mut-claim-dup-claimtype): {lines:?}"
    );
    assert_eq!(gw["checked"], true);
    assert_eq!(gw["names"], 12);
    assert_eq!(gw["declared_once_at_home"], 12);
    assert!(
        !lines.iter().any(|v| v["rule"] == RULE),
        "no {RULE} violation may appear on clean workspace: {lines:?}"
    );

    // 2. Planted scratch workspace: second `ClaimType` declared in `frr-claim` must fail `RULE`.
    let repo = root();
    let ws = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "claim-dup-claimtype-plant-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    fs::create_dir_all(ws.join("crates/frr-core/src/time")).unwrap();
    fs::create_dir_all(ws.join("crates/frr-claim/src")).unwrap();
    fs::write(
        ws.join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/frr-core\", \"crates/frr-claim\"]\n",
    )
    .unwrap();
    for name in ["frr-core", "frr-claim"] {
        fs::write(
            ws.join("crates").join(name).join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n"),
        )
        .unwrap();
    }
    let core_files = [
        "src/lib.rs",
        "src/key.rs",
        "src/ids.rs",
        "src/gauge_wire.rs",
        "src/time.rs",
        "src/time/calendar.rs",
        "src/lane.rs",
        "src/service.rs",
        "src/decision.rs",
        "src/exposure.rs",
    ];
    for rel in core_files {
        let src = repo.join("crates/frr-core").join(rel);
        let dst = ws.join("crates/frr-core").join(rel);
        fs::copy(&src, &dst).unwrap_or_else(|e| panic!("copy {}: {e}", src.display()));
    }
    fs::write(
        ws.join("crates/frr-claim/src/lib.rs"),
        "pub enum ClaimType {\n    DuplicateInFrrClaim,\n}\n",
    )
    .unwrap();

    let (plant_code, plant_lines) = plan_check(&["--workspace", ws.to_str().unwrap()]);
    assert_eq!(
        plant_code,
        Some(3),
        "planted duplicate ClaimType in frr-claim must fail plan-check with exit 3"
    );
    let viol: Vec<&Value> = plant_lines
        .iter()
        .filter(|v| v["rule"] == RULE && v["subject"] == "ClaimType")
        .collect();
    assert_eq!(
        viol.len(),
        1,
        "expected exactly one {RULE} violation for ClaimType: {plant_lines:?}"
    );
    let detail = viol[0]["detail"].as_str().unwrap_or("");
    assert!(
        detail.contains("crates/frr-core/src/gauge_wire.rs")
            && detail.contains("crates/frr-claim/src/lib.rs:1"),
        "violation detail must cite both frr-core/src/gauge_wire.rs and frr-claim/src/lib.rs:1: {detail}"
    );

    eprintln!(
        "gauge_type_index_single_definitions: verified 12/12 gauge_wire at home and planted duplicate ClaimType in frr-claim caught by {RULE}"
    );
}
