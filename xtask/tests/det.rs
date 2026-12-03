//! BD-0003.1 cases 1–10: `xtask check-det` over scratch copies of the
//! fixture workspace `xtask/fixtures/det/clean/`, one plant per case.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::det::{self, Finding, Options, Report};

static N: AtomicU64 = AtomicU64::new(0);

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

fn fixture(name: &str) -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("det-{name}-{}-{n}", std::process::id()));
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/det/clean"),
        &d,
    );
    d
}

fn opts(ws: &Path) -> Options {
    Options {
        repo: ws.to_path_buf(),
        registry: ws.join("registries/determinism.toml"),
        fixture: Some("clean".into()),
        locked: false,
        online: false,
    }
}

fn run(ws: &Path) -> Report {
    let r = det::run(&opts(ws)).unwrap_or_else(|(code, e)| panic!("check-det exit {code}: {e}"));
    eprintln!("[{}]\n{}", ws.display(), r.lines());
    r
}

fn hits(r: &Report) -> BTreeSet<String> {
    r.rules_hit().into_iter().map(str::to_string).collect()
}

fn set(rules: &[&str]) -> BTreeSet<String> {
    rules.iter().map(|s| s.to_string()).collect()
}

fn edit(ws: &Path, rel: &str, f: impl FnOnce(String) -> String) {
    let p = ws.join(rel);
    let s = fs::read_to_string(&p).unwrap();
    let t = f(s.clone());
    assert_ne!(s, t, "edit of {rel} changed nothing");
    fs::write(&p, t).unwrap();
}

fn append(ws: &Path, rel: &str, text: &str) {
    edit(ws, rel, |s| s + text);
}

fn put(ws: &Path, rel: &str, text: &str) {
    let p = ws.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// Lines of `rel` (1-based) that contain `needle`.
fn line_of(ws: &Path, rel: &str, needle: &str) -> usize {
    let s = fs::read_to_string(ws.join(rel)).unwrap();
    let lines: Vec<usize> = s
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains(needle))
        .map(|(i, _)| i + 1)
        .collect();
    assert_eq!(lines.len(), 1, "{needle} in {rel}: {lines:?}");
    lines[0]
}

const LIB: &str = "crates/pure/src/lib.rs";
const CLOCK: &str = "\npub fn stamp() -> u64 {\n    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)\n}\n";

fn only(r: &Report) -> &Finding {
    assert_eq!(r.findings.len(), 1, "{}", r.lines());
    &r.findings[0]
}

/// Case 1.
#[test]
fn det_ambient_time_planted() {
    let ws = fixture("time");
    append(&ws, LIB, CLOCK);
    let r = run(&ws);
    assert_eq!(r.exit(), det::EXIT_VIOLATIONS);
    let f = only(&r);
    assert_eq!(
        (f.rule.as_str(), f.krate.as_str(), f.path.as_str()),
        ("det/ambient-time", "pure", LIB)
    );
    assert_eq!(
        f.span,
        Some((line_of(&ws, LIB, "SystemTime::now().duration_since"), 5))
    );
}

/// Case 2: the clock read sits in `helper`, a normal dependency of `pure`.
#[test]
fn det_ambient_time_transitive() {
    let ws = fixture("transitive");
    append(
        &ws,
        "crates/helper/src/lib.rs",
        "\npub fn tick() -> u128 {\n    std::time::Instant::now().elapsed().as_nanos()\n}\n",
    );
    let r = run(&ws);
    let f = only(&r);
    assert_eq!(
        (f.rule.as_str(), f.krate.as_str(), f.path.as_str()),
        ("det/ambient-time", "pure", "crates/helper/src/lib.rs")
    );
    assert!(f.detail.contains("pure -> helper"), "{}", f.detail);
    // `clocky` (dev-only) and `shell` (a dependent) were never charged.
}

/// Case 3: `rand::thread_rng()`; separately `RandomState::new()`.
#[test]
fn det_entropy_planted() {
    let ws = fixture("rng");
    append(
        &ws,
        LIB,
        "\npub fn roll() -> u32 {\n    rand::thread_rng().next_u32()\n}\n",
    );
    assert_eq!(only(&run(&ws)).rule, "det/entropy");

    let ws = fixture("random-state");
    append(
        &ws,
        LIB,
        "\npub fn seed() -> u64 {\n    use std::hash::{BuildHasher, Hasher};\n    let s = std::collections::hash_map::RandomState::new();\n    s.build_hasher().finish()\n}\n",
    );
    let r = run(&ws);
    let f = only(&r);
    assert_eq!(f.rule, "det/entropy");
    assert_eq!(f.span.unwrap().0, line_of(&ws, LIB, "RandomState::new()"));
}

/// Case 4: the digest's `BTreeMap` swapped for a `HashMap`; the clean
/// fixture is the `BTreeMap` control.
#[test]
fn det_output_order_planted() {
    assert!(run(&fixture("order-control")).findings.is_empty());
    let ws = fixture("order");
    edit(&ws, LIB, |s| {
        s.replacen(
            "let mut m = BTreeMap::new();",
            "let mut m = std::collections::HashMap::new();",
            1,
        )
    });
    let r = run(&ws);
    let f = only(&r);
    assert_eq!(f.rule, "det/output-order");
    assert_eq!(f.span.unwrap().0, line_of(&ws, LIB, "m.iter()"));
}

/// Case 5: an `f64` money field in the D0 crate; the same in the T2 crate.
#[test]
fn det_float_money_planted() {
    let money = "\npub struct Money {\n    pub amount: f64,\n}\n";
    let ws = fixture("float");
    append(&ws, LIB, money);
    let r = run(&ws);
    let f = only(&r);
    assert_eq!(
        (f.rule.as_str(), f.krate.as_str()),
        ("det/float-path", "pure")
    );

    let ws = fixture("float-t2");
    append(&ws, "crates/offline/src/lib.rs", money);
    assert!(
        run(&ws).findings.is_empty(),
        "a T2 offline generator may carry floats"
    );
}

/// Case 6: no class, then an invalid class.
#[test]
fn det_undeclared_class() {
    let ws = fixture("class");
    edit(&ws, "crates/pure/Cargo.toml", |s| {
        s.replacen("\n[package.metadata.frr]\ndeterminism = \"D0\"\n", "", 1)
    });
    let r = run(&ws);
    let f = only(&r);
    assert_eq!(
        (f.rule.as_str(), f.krate.as_str(), f.path.as_str()),
        ("det/undeclared-class", "pure", "crates/pure/Cargo.toml")
    );

    let ws = fixture("class-bad");
    edit(&ws, "crates/pure/Cargo.toml", |s| {
        s.replacen("determinism = \"D0\"", "determinism = \"D9\"", 1)
    });
    assert_eq!(only(&run(&ws)).rule, "det/undeclared-class");
}

/// Case 7: an exception whose evidence does not resolve, then one that does.
#[test]
fn det_exception_without_evidence() {
    let ws = fixture("exception");
    append(&ws, LIB, CLOCK);
    append(
        &ws,
        "registries/determinism.toml",
        "\n[[exception]]\nid = \"DET-EX-1\"\ncrate = \"pure\"\nrule = \"det/ambient-time\"\npath = \"crates/pure/src/lib.rs\"\nreason = \"fixture: a stamp outside canonical output\"\nevidence = \"docs/evidence/stamp.md\"\n",
    );
    let r = run(&ws);
    assert_eq!(
        hits(&r),
        set(&["det/ambient-time", "det/exception-without-evidence"]),
        "a void exception suppresses nothing"
    );
    let f = r
        .findings
        .iter()
        .find(|f| f.rule == "det/exception-without-evidence")
        .unwrap();
    assert!(
        f.detail.contains("DET-EX-1") && f.path == "registries/determinism.toml",
        "{f:?}"
    );

    put(
        &ws,
        "docs/evidence/stamp.md",
        "The stamp never reaches canonical output (fixture).\n",
    );
    let r = run(&ws);
    assert_eq!(r.exit(), det::EXIT_OK, "{}", r.lines());
}

/// Case 8: a crate becomes strict by a registry edit alone.
#[test]
fn det_registry_not_hardcoded() {
    let ws = fixture("registry");
    put(
        &ws,
        "crates/late/Cargo.toml",
        "[package]\nname = \"late\"\nversion.workspace = true\nedition.workspace = true\n\n[package.metadata.frr]\ndeterminism = \"D0\"\n",
    );
    put(
        &ws,
        "crates/late/src/lib.rs",
        "pub fn t() -> std::time::Instant {\n    std::time::Instant::now()\n}\n",
    );
    assert!(run(&ws).findings.is_empty(), "not strict yet");
    edit(&ws, "registries/determinism.toml", |s| {
        s.replacen(
            "crates = [\"pure\", \"offline\", \"absent-crate\"]",
            "crates = [\"pure\", \"offline\", \"absent-crate\", \"late\"]",
            1,
        )
    });
    let r = run(&ws);
    assert_eq!(hits(&r), set(&["det/ambient-time"]));
    assert!(r.findings.iter().all(|f| f.krate == "late"));
    assert!(r.scanned.contains(&"late".to_string()));
}

/// Case 9.
#[test]
fn det_clean_control() {
    let r = run(&fixture("clean"));
    assert_eq!(r.exit(), det::EXIT_OK);
    assert!(r.findings.is_empty() && r.lines().is_empty());
    assert_eq!(r.scanned, ["pure", "offline"]);
    assert_eq!(r.absent, ["absent-crate"]);
    assert_eq!(
        r.dependencies, 1,
        "helper only: clocky is dev-only, shell a dependent"
    );
}

/// Case 10: two CLI runs give byte-identical JSON lines, with no host paths.
#[test]
fn det_output_stable() {
    let ws = fixture("stable");
    append(&ws, LIB, CLOCK);
    append(&ws, LIB, "\npub struct Money {\n    pub amount: f64,\n}\n");
    append(
        &ws,
        "crates/helper/src/lib.rs",
        "\npub fn tick() -> u128 {\n    std::time::Instant::now().elapsed().as_nanos()\n}\n",
    );
    let cli = || {
        let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["check-det", "--fixture", "stable", "--repo"])
            .arg(&ws)
            .arg("--registry")
            .arg(ws.join("registries/determinism.toml"))
            .output()
            .unwrap();
        assert_eq!(
            o.status.code(),
            Some(3),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        o.stdout
    };
    let (a, b) = (cli(), cli());
    assert_eq!(a, b);
    let text = String::from_utf8(a).unwrap();
    let rules: Vec<String> = text
        .lines()
        .map(|l| {
            serde_json::from_str::<serde_json::Value>(l).unwrap()["rule"]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(rules.len(), 3, "{text}");
    assert!(
        !text.contains(&ws.display().to_string()),
        "no scratch paths in the output"
    );
}

fn std_time_workspace(name: &str) -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let ws = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("det-std-time-{name}-{}-{n}", std::process::id()));
    put(
        &ws,
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n\n[workspace.package]\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n",
    );
    put(
        &ws,
        "registries/determinism.toml",
        "[strict]\ncrates = [\"frr-core\"]\n\n[t2]\ncrates = []\n",
    );
    put(
        &ws,
        "crates/pure-dep/Cargo.toml",
        "[package]\nname = \"pure-dep\"\nversion.workspace = true\nedition.workspace = true\npublish.workspace = true\n",
    );
    put(
        &ws,
        "crates/pure-dep/src/lib.rs",
        "pub const fn add_ticks(a: i64, b: i64) -> Option<i64> {\n    a.checked_add(b)\n}\n",
    );
    put(
        &ws,
        "crates/frr-core/Cargo.toml",
        "[package]\nname = \"frr-core\"\nversion.workspace = true\nedition.workspace = true\npublish.workspace = true\n\n[package.metadata.frr]\ndeterminism = \"D0\"\n\n[dependencies]\npure-dep = { path = \"../pure-dep\" }\n",
    );
    put(
        &ws,
        "crates/frr-core/src/lib.rs",
        "pub fn advance(tick: i64) -> Option<i64> {\n    pure_dep::add_ticks(tick, 1)\n}\n",
    );
    put(
        &ws,
        "crates/frr-bench/Cargo.toml",
        "[package]\nname = \"frr-bench\"\nversion.workspace = true\nedition.workspace = true\npublish.workspace = true\n\n[dependencies]\nfrr-core = { path = \"../frr-core\" }\n",
    );
    put(
        &ws,
        "crates/frr-bench/src/lib.rs",
        "pub fn wall_read() -> (u64, u128) {\n    let wall = std::time::SystemTime::now()\n        .duration_since(std::time::UNIX_EPOCH)\n        .map(|d| d.as_secs())\n        .unwrap_or(0);\n    let mono = std::time::Instant::now().elapsed().as_nanos();\n    let _ = frr_core::advance(0);\n    (wall, mono)\n}\n",
    );
    ws
}

/// BD-0013.1 test 6: `check-det` enforces no ambient `std::time` in `frr-core`
/// and its normal dependency closure, allows shell crates (`frr-bench`) to read
/// wall clocks, and names the pure-crate set in its CI receipt.
#[test]
fn check_det_std_time_plant() {
    eprintln!(
        "checking frr-core pure-set receipt, frr-bench shell control, and direct/transitive std::time plants"
    );
    let clean_ws = std_time_workspace("clean");
    let clean = run(&clean_ws);
    assert_eq!(clean.exit(), det::EXIT_OK, "{}", clean.lines());
    assert!(clean.findings.is_empty(), "{}", clean.lines());
    assert_eq!(clean.scanned, ["frr-core"]);
    assert_eq!(
        clean.dependencies, 1,
        "pure-dep only; frr-bench is a shell dependent and must not be charged"
    );
    assert_eq!(
        clean.to_json()["scanned"],
        serde_json::json!(["frr-core"]),
        "CI receipt must name the pure-crate set"
    );
    let cli = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["check-det", "--repo"])
        .arg(&clean_ws)
        .arg("--registry")
        .arg(clean_ws.join("registries/determinism.toml"))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&cli.stderr);
    assert_eq!(cli.status.code(), Some(0), "{stderr}");
    assert!(
        stderr.contains("[frr-core]"),
        "CI summary must name the scanned pure-crate set: {stderr}"
    );

    let direct_ws = std_time_workspace("direct");
    append(&direct_ws, "crates/frr-core/src/lib.rs", CLOCK);
    let direct = run(&direct_ws);
    assert_eq!(direct.exit(), det::EXIT_VIOLATIONS);
    let f = only(&direct);
    assert_eq!(
        (f.rule.as_str(), f.krate.as_str(), f.path.as_str()),
        ("det/ambient-time", "frr-core", "crates/frr-core/src/lib.rs")
    );
    assert_eq!(
        f.span,
        Some((
            line_of(
                &direct_ws,
                "crates/frr-core/src/lib.rs",
                "SystemTime::now().duration_since"
            ),
            5
        ))
    );

    let dep_ws = std_time_workspace("dep");
    append(
        &dep_ws,
        "crates/pure-dep/src/lib.rs",
        "\npub fn monotonic() -> u128 {\n    std::time::Instant::now().elapsed().as_nanos()\n}\n",
    );
    let dep = run(&dep_ws);
    assert_eq!(dep.exit(), det::EXIT_VIOLATIONS);
    let f = only(&dep);
    assert_eq!(
        (f.rule.as_str(), f.krate.as_str(), f.path.as_str()),
        ("det/ambient-time", "frr-core", "crates/pure-dep/src/lib.rs")
    );
    assert!(
        f.detail.contains("frr-core -> pure-dep"),
        "expected dependency chain in detail, got: {}",
        f.detail
    );
}
