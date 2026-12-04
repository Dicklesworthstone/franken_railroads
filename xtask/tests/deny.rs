//! BD-0003.5 cases 1–10: `cargo xtask deny` with the committed `deny.toml`
//! over scratch copies of `xtask/fixtures/deny/clean/`. Each copy gets the
//! committed policy with only its advisory database pointed at a fixture
//! snapshot (a git repository built here, never fetched). Needs `cargo-deny`
//! on PATH (or `CARGO_DENY`); its absence fails the suite.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::deny::{self, Options, Report};

static N: AtomicU64 = AtomicU64::new(0);

/// The fixture database URL and cargo-deny 0.20's directory name for it.
const DB_URL: &str = "https://fixture.invalid/frr/advisory-db";
const DB_DIR: &str = "advisory-db-772d7cbaaadc5dd7";
const TODAY: &str = "2026-11-30";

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

fn git(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .expect("git");
    assert!(
        o.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn policy_text() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../deny.toml")).unwrap()
}

/// The committed policy with the advisory database moved to the fixture
/// snapshot at `rev`; every other line is the committed one.
fn write_policy(ws: &Path, rev: &str, extra: impl FnOnce(String) -> String) {
    let committed = policy_text();
    let mut out = Vec::new();
    for line in committed.lines() {
        if line.trim_start().starts_with("# frr-advisory-snapshot:") {
            out.push(format!(
                "# frr-advisory-snapshot: url={DB_URL} rev={rev} dir={DB_DIR} date={TODAY}"
            ));
        } else if line.starts_with("db-path = ") {
            out.push(format!("db-path = \"{}\"", ws.join("dbs").display()));
        } else if line.starts_with("db-urls = ") {
            out.push(format!("db-urls = [\"{DB_URL}\"]"));
        } else {
            out.push(line.to_string());
        }
    }
    let text = extra(out.join("\n") + "\n");
    assert!(text.contains(&format!("rev={rev}")) && text.contains(DB_URL));
    fs::write(ws.join("deny.toml"), text).unwrap();
}

/// Commit the database and return its head.
fn commit_db(ws: &Path) -> String {
    let db = ws.join("dbs").join(DB_DIR);
    git(&db, &["add", "-A"]);
    git(&db, &["commit", "-q", "-m", "fixture advisories"]);
    git(&db, &["rev-parse", "HEAD"])
}

const PLANTED: &str = "```toml\n[advisory]\nid = \"RUSTSEC-2099-0001\"\npackage = \"cfg-if\"\ndate = \"2099-01-01\"\nurl = \"https://fixture.invalid/advisories/RUSTSEC-2099-0001\"\n\n[versions]\npatched = [\">= 9.0.0\"]\n```\n\n# Planted fixture advisory\n\nEvery cfg-if below 9.0.0 (fixture).\n";

/// A scratch copy with its snapshot committed and the policy written.
fn fixture(name: &str) -> (PathBuf, String) {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let ws = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("deny-{name}-{}-{n}", std::process::id()));
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/deny/clean"),
        &ws,
    );
    let db = ws.join("dbs").join(DB_DIR);
    copy_dir(&ws.join("advisory-db"), &db);
    git(&db, &["init", "-q"]);
    let rev = commit_db(&ws);
    write_policy(&ws, &rev, |s| s);
    (ws, rev)
}

fn opts(ws: &Path) -> Options {
    Options {
        repo: ws.to_path_buf(),
        config: ws.join("deny.toml"),
        today: TODAY.into(),
        cargo_deny: PathBuf::from(
            std::env::var("CARGO_DENY").unwrap_or_else(|_| "cargo-deny".into()),
        ),
    }
}

fn run(ws: &Path) -> Report {
    let r = deny::run(&opts(ws)).unwrap_or_else(|(code, e)| panic!("deny exit {code}: {e}"));
    eprintln!("[{}] {:#}", ws.display(), r.to_json());
    r
}

fn failed(r: &Report) -> BTreeSet<String> {
    r.failed().into_iter().map(str::to_string).collect()
}

fn set(v: &[&str]) -> BTreeSet<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn edit(ws: &Path, rel: &str, f: impl FnOnce(String) -> String) {
    let p = ws.join(rel);
    let s = fs::read_to_string(&p).unwrap();
    let t = f(s.clone());
    assert_ne!(s, t, "edit of {rel} changed nothing");
    fs::write(&p, t).unwrap();
}

fn add_dep(ws: &Path, member: &str, line: &str) {
    edit(ws, &format!("crates/{member}/Cargo.toml"), |s| {
        s + line + "\n"
    });
}

fn names(r: &Report, check: &str) -> BTreeSet<String> {
    r.findings
        .iter()
        .filter(|f| f.check == check)
        .flat_map(|f| f.crates.clone())
        .collect()
}

/// Case 1.
#[test]
fn deny_disallowed_licence() {
    let (ws, _) = fixture("licence");
    add_dep(
        &ws,
        "frr-core",
        "gpl-dep = { path = \"../../vendor/gpl-dep\" }",
    );
    let r = run(&ws);
    assert_eq!(failed(&r), set(&["licenses"]));
    assert!(
        names(&r, "licenses").contains("gpl-dep@0.1.0"),
        "{:?}",
        r.findings
    );
    assert!(
        r.findings
            .iter()
            .any(|f| f.check == "licenses" && f.message.contains("GPL-3.0")),
        "{:?}",
        r.findings
    );
}

/// Case 2: the rider exception is for asupersync =0.7.0 only.
#[test]
fn deny_rider_exception_scoped() {
    let (ws, _) = fixture("rider");
    assert_eq!(run(&ws).exit(), deny::EXIT_OK, "the listed version passes");
    edit(&ws, "crates/frr-core/Cargo.toml", |s| {
        s.replacen("vendor/asupersync-0.7.0", "vendor/asupersync-0.8.0", 1)
    });
    let r = run(&ws);
    assert!(failed(&r).contains("licenses"), "{:?}", r.findings);
    assert!(
        names(&r, "licenses").contains("asupersync@0.8.0"),
        "{:?}",
        r.findings
    );
}

/// Case 3: a git dependency, pinned by rev, that is not on the allow-list.
#[test]
fn deny_unlisted_git_source() {
    let (ws, _) = fixture("git");
    let repo = ws.with_file_name(format!(
        "{}-gitdep",
        ws.file_name().unwrap().to_string_lossy()
    ));
    copy_dir(&ws.join("vendor/gitdep"), &repo);
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "gitdep"]);
    let rev = git(&repo, &["rev-parse", "HEAD"]);
    // No registry dependency in this copy, so resolving the file:// git
    // source with an isolated CARGO_HOME touches no network.
    edit(&ws, "crates/frr-core/Cargo.toml", |s| {
        s.replacen("cfg-if = \"=1.0.5\"\n", "", 1)
    });
    add_dep(
        &ws,
        "frr-core",
        &format!(
            "gitdep = {{ git = \"file://{}\", rev = \"{rev}\" }}",
            repo.display()
        ),
    );
    let home = ws.join("cargo-home");
    let st = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .current_dir(&ws)
        .env("CARGO_HOME", &home)
        .arg("generate-lockfile")
        .output()
        .unwrap();
    assert!(
        st.status.success(),
        "{}",
        String::from_utf8_lossy(&st.stderr)
    );
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .env("CARGO_HOME", &home)
        .args(["deny", "--today", TODAY, "--repo"])
        .arg(&ws)
        .arg("--config")
        .arg(ws.join("deny.toml"))
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&o.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stderr)));
    assert_eq!(o.status.code(), Some(3), "{v:#}");
    assert_eq!(v["failed"], serde_json::json!(["sources"]), "{v:#}");
    assert!(
        v["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["code"] == "source-not-allowed"),
        "{v:#}"
    );
}

/// Case 4.
#[test]
fn deny_unwaived_duplicate() {
    let (ws, _) = fixture("dup");
    add_dep(
        &ws,
        "frr-core",
        "dupx1 = { package = \"dupx\", path = \"../../vendor/dupx-1\" }",
    );
    add_dep(
        &ws,
        "frr-core",
        "dupx2 = { package = \"dupx\", path = \"../../vendor/dupx-2\" }",
    );
    let r = run(&ws);
    assert_eq!(failed(&r), set(&["bans"]));
    assert!(
        r.findings
            .iter()
            .any(|f| f.code == "duplicate" && f.message.contains("dupx")),
        "{:?}",
        r.findings
    );
}

/// Case 5: asupersync 0.6.2 from a non-frr-mcp root; the clean fixture's
/// frr-mcp -> fastmcp-core -> asupersync 0.6.2 is the control.
#[test]
fn deny_asup_062_outside_mcp() {
    let (ws, _) = fixture("asup");
    let r = run(&ws);
    assert_eq!(r.exit(), deny::EXIT_OK, "0.6.2 under frr-mcp passes");
    add_dep(
        &ws,
        "frr-kernel",
        "asup062 = { package = \"asupersync\", path = \"../../vendor/asupersync-0.6.2\" }",
    );
    let r = run(&ws);
    assert_eq!(failed(&r), set(&["bans"]));
    assert!(
        names(&r, "bans").contains("asupersync@0.6.2"),
        "{:?}",
        r.findings
    );
}

/// Case 6: KILL-KERN-FSDEP.
#[test]
fn deny_fs_ports_banned() {
    for krate in ["fs-ports", "fs-system"] {
        let (ws, _) = fixture(krate);
        add_dep(
            &ws,
            "frr-kernel",
            &format!("{krate} = {{ path = \"../../vendor/{krate}\" }}"),
        );
        let r = run(&ws);
        assert_eq!(failed(&r), set(&["bans"]), "{krate}");
        assert!(
            r.findings
                .iter()
                .any(|f| f.code == "banned" && f.crates.contains(&format!("{krate}@0.1.0"))),
            "{:?}",
            r.findings
        );
    }
}

/// Plant the cfg-if advisory in the copy's snapshot and re-pin the policy.
fn plant_advisory(ws: &Path, extra: impl FnOnce(String) -> String) {
    let p = ws
        .join("dbs")
        .join(DB_DIR)
        .join("crates/cfg-if/RUSTSEC-2099-0001.md");
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, PLANTED).unwrap();
    let rev = commit_db(ws);
    write_policy(ws, &rev, extra);
}

/// Case 7.
#[test]
fn deny_advisory_unignored() {
    let (ws, _) = fixture("advisory");
    plant_advisory(&ws, |s| s);
    let r = run(&ws);
    assert_eq!(failed(&r), set(&["advisories"]));
    assert!(
        r.findings
            .iter()
            .any(|f| f.code == "vulnerability" && f.crates.contains(&"cfg-if@1.0.5".to_string())),
        "{:?}",
        r.findings
    );
}

fn ignore(date: &str) -> impl FnOnce(String) -> String {
    let item = format!(
        "    {{ id = \"RUSTSEC-2099-0001\", reason = \"review-by {date}: fixture waiver\" }},"
    );
    move |s: String| {
        if s.contains("\nignore = []\n") {
            s.replacen("\nignore = []\n", &format!("\nignore = [\n{item}\n]\n"), 1)
        } else {
            assert!(
                s.contains("\nignore = [\n"),
                "deny.toml must declare an advisories ignore list"
            );
            s.replacen("\nignore = [\n", &format!("\nignore = [\n{item}\n"), 1)
        }
    }
}

/// Case 8: cargo-deny honours the ignore; the review date decides.
#[test]
fn deny_ignore_expired() {
    let (ws, _) = fixture("expired");
    plant_advisory(&ws, ignore("2026-01-01"));
    let r = run(&ws);
    assert_eq!(failed(&r), set(&["advisories"]));
    assert_eq!(r.codes("advisories"), ["ignore-expired"].into());
    assert_eq!(
        r.checks["advisories"].errors, 0,
        "cargo-deny itself applied the ignore"
    );

    let (ws, _) = fixture("current");
    plant_advisory(&ws, ignore("2999-12-31"));
    assert_eq!(
        run(&ws).exit(),
        deny::EXIT_OK,
        "a waiver inside its review date passes"
    );
}

/// Case 9: the offline run reads the pinned snapshot; without it, or at
/// another revision, `advisories` fails instead of being skipped.
#[test]
fn deny_offline_snapshot() {
    let (ws, rev) = fixture("offline");
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .env("HTTPS_PROXY", "http://127.0.0.1:9")
        .env("HTTP_PROXY", "http://127.0.0.1:9")
        .env("CARGO_NET_OFFLINE", "true")
        .args(["deny", "--today", TODAY, "--repo"])
        .arg(&ws)
        .arg("--config")
        .arg(ws.join("deny.toml"))
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(o.status.code(), Some(0), "{v:#}");
    assert_eq!(v["checks"]["advisories"]["ran"], true, "{v:#}");
    assert_eq!(v["snapshot"]["rev"], rev.as_str());

    write_policy(&ws, &"0".repeat(40), |s| s);
    let r = run(&ws);
    assert_eq!(
        (failed(&r), r.codes("advisories")),
        (set(&["advisories"]), ["snapshot-revision"].into())
    );
    assert!(
        !r.checks["advisories"].ran && r.checks["bans"].ran,
        "the other checks still run"
    );

    let (ws, rev) = fixture("no-snapshot");
    fs::rename(ws.join("dbs"), ws.join("dbs-elsewhere")).unwrap();
    write_policy(&ws, &rev, |s| s);
    let r = run(&ws);
    assert_eq!(r.codes("advisories"), ["snapshot-missing"].into());
    assert_eq!(r.exit(), deny::EXIT_VIOLATIONS);
}

/// Case 10.
#[test]
fn deny_clean_control() {
    let (ws, _) = fixture("clean");
    let r = run(&ws);
    assert_eq!(r.exit(), deny::EXIT_OK, "{:#}", r.to_json());
    assert!(r.findings.is_empty());
    for c in deny::CHECKS {
        assert!(r.checks[c].ran && r.checks[c].errors == 0, "{c}");
    }
}
