//! BD-0061 (`frr-vw6.2`): the frankensim firewall. KILL-KERN-FSDEP is enforced by `check-deps` rule
//! `fsim-dep-ban` and `check-lifts` rule `lifts/lift-no-fsim-use`; KILL-MAT-2 by `plan-check` rule
//! `no-upstream-critpath` and `check-lifts` rule `lifts/no-runtime-validator`. The fourteen tests of the bead,
//! over scratch copies of `xtask/fixtures/check-deps/clean` and `xtask/fixtures/lifts/clean` with the planted
//! inputs of `xtask/fixtures/fsim/`, plus the real workspace and tracker. Mutants: `mut-fw-normal-deps-only`
//! (dev and build edges ignored) and `mut-fw-name-match-only` (sources ignored).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;
use xtask::deps::{self, CargoEnv, Options, Report};
use xtask::lifts;

static N: AtomicU64 = AtomicU64::new(0);

const RULE: &str = "fsim-dep-ban";
const KILL: &str = "KILL-KERN-FSDEP";
const NU: &str = "plan-check/no-upstream-critpath";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        if e.file_name() == "target" {
            continue;
        }
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

fn scratch(name: &str) -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("fsim-{name}-{}-{n}", std::process::id()))
}

fn edit(ws: &Path, rel: &str, f: impl FnOnce(String) -> String) {
    let p = ws.join(rel);
    let s = fs::read_to_string(&p).unwrap();
    fs::write(&p, f(s)).unwrap();
}

/// A scratch copy of the clean check-deps workspace carrying the real `fsim-dep-ban` row (lift records read
/// from `gates/GATE-FSIM-RECONV`), and the stub crates beside it, outside the workspace.
fn fsim_ws(name: &str) -> (PathBuf, PathBuf) {
    let ws = scratch(name);
    copy_dir(&repo().join("xtask/fixtures/check-deps/clean"), &ws);
    let stubs = ws.with_file_name(format!(
        "{}-stubs",
        ws.file_name().unwrap().to_string_lossy()
    ));
    copy_dir(&repo().join("xtask/fixtures/fsim/stubs"), &stubs);
    let real = fs::read_to_string(repo().join("registries/closure_rules.toml")).unwrap();
    let at = real
        .find("name = \"fsim-dep-ban\"")
        .expect("the real fsim-dep-ban row");
    let row = &real[real[..at].rfind("[[rule]]").unwrap()..];
    let row = row.replace(
        "docs/delivery/gates/GATE-FSIM-RECONV",
        "gates/GATE-FSIM-RECONV",
    );
    edit(&ws, "closure_rules.toml", |s| format!("{s}\n{row}"));
    (ws, stubs)
}

/// `[section] key = <spec>` in a fixture crate's manifest.
fn add_to_section(ws: &Path, krate: &str, section: &str, line: &str) {
    edit(ws, &format!("crates/{krate}/Cargo.toml"), |s| {
        if s.contains(&format!("\n[{section}]\n")) {
            s.replacen(
                &format!("\n[{section}]\n"),
                &format!("\n[{section}]\n{line}\n"),
                1,
            )
        } else {
            format!("{s}\n[{section}]\n{line}\n")
        }
    });
}

fn use_in_lib(ws: &Path, krate: &str, ident: &str) {
    edit(ws, &format!("crates/{krate}/src/lib.rs"), |s| {
        format!("{s}\npub fn planted_{ident}() -> u32 {{\n    {ident}::ID\n}}\n")
    });
}

fn opts(ws: &Path, roots: &[&str]) -> Options {
    let n = N.fetch_add(1, Ordering::SeqCst);
    Options {
        workspace: ws.to_path_buf(),
        topology: ws.join("topology.toml"),
        rules: ws.join("closure_rules.toml"),
        out: ws.join(format!("check-out-{n}")),
        roots: roots.iter().map(|r| r.to_string()).collect(),
        fixture: ws.file_name().map(|f| f.to_string_lossy().into_owned()),
        cargo: CargoEnv::default(),
        receipts_in: Default::default(),
    }
}

fn run_with(o: &Options) -> Report {
    let r = deps::run(o).unwrap_or_else(|(code, e)| panic!("check-deps exit {code}: {e}"));
    eprintln!("[{}] {:#}", o.workspace.display(), r.to_json());
    for f in r.findings.iter().filter(|f| f.rule == RULE) {
        eprintln!("[{}] {:?}: {}", o.workspace.display(), f.root, f.detail);
    }
    r
}

fn fsim(r: &Report) -> Vec<&deps::Finding> {
    r.findings.iter().filter(|f| f.rule == RULE).collect()
}

fn roots_hit(r: &Report) -> BTreeSet<Option<String>> {
    fsim(r).iter().map(|f| f.root.clone()).collect()
}

fn assert_named(r: &Report, pkg: &str, path: &str) {
    assert!(
        fsim(r).iter().any(|f| f.detail.starts_with(KILL)
            && f.detail.contains(&format!("`{pkg}`"))
            && f.detail.contains(path)),
        "no {RULE} finding naming {KILL}, `{pkg}` and `{path}`"
    );
}

/// Test 1.
#[test]
fn planted_fs_ports_edge_fails() {
    let (ws, stubs) = fsim_ws("ports");
    add_to_section(
        &ws,
        "frr-kernel",
        "dependencies",
        &format!("fs-ports = {{ path = {:?} }}", stubs.join("fs-ports")),
    );
    use_in_lib(&ws, "frr-kernel", "fs_ports");
    let r = run_with(&opts(&ws, &["kernel"]));
    assert_eq!(
        roots_hit(&r),
        BTreeSet::from([None, Some("kernel".to_string())])
    );
    assert_named(&r, "fs-ports", "frr-kernel -> fs-ports");
}

/// Test 2.
#[test]
fn planted_fs_system_dev_edge_fails() {
    let (ws, stubs) = fsim_ws("dev");
    add_to_section(
        &ws,
        "frr-kernel",
        "dev-dependencies",
        &format!("fs-system = {{ path = {:?} }}", stubs.join("fs-system")),
    );
    let r = run_with(&opts(&ws, &["kernel"]));
    assert_eq!(
        roots_hit(&r),
        BTreeSet::from([None]),
        "a dev edge is in no linked closure, only the resolve"
    );
    assert_named(&r, "fs-system", "frr-kernel -[dev]-> fs-system");
}

/// Test 3.
#[test]
fn planted_build_dep_fails() {
    let (ws, stubs) = fsim_ws("build");
    add_to_section(
        &ws,
        "frr-kernel",
        "build-dependencies",
        &format!("fs-material = {{ path = {:?} }}", stubs.join("fs-material")),
    );
    fs::write(
        ws.join("crates/frr-kernel/build.rs"),
        "fn main() {\n    let _ = fs_material::ID;\n}\n",
    )
    .unwrap();
    let r = run_with(&opts(&ws, &["kernel"]));
    assert_eq!(
        roots_hit(&r),
        BTreeSet::from([None, Some("kernel".to_string())])
    );
    assert_named(&r, "fs-material", "frr-kernel -[build]-> fs-material");
    assert!(
        fsim(&r)
            .iter()
            .any(|f| f.root.as_deref() == Some("kernel") && f.detail.contains("host closure"))
    );
}

/// Test 4: `allowed-lib` pulls `fs-material` only under its `mats` feature, enabled on one root.
#[test]
fn planted_transitive_fsim_edge_fails() {
    let (ws, stubs) = fsim_ws("transitive");
    add_to_section(
        &ws,
        "frr-sim",
        "dependencies",
        &format!("allowed-lib = {{ path = {:?} }}", stubs.join("allowed-lib")),
    );
    edit(&ws, "crates/frr-sim/Cargo.toml", |s| {
        s.replacen(
            "\n[features]\n",
            "\n[features]\nmats = [\"allowed-lib/mats\"]\n",
            1,
        )
    });
    edit(&ws, "crates/frr-sim/src/main.rs", |s| {
        format!(
            "{s}\n#[allow(dead_code)]\nfn planted_allowed() -> u32 {{\n    allowed_lib::ID\n}}\n"
        )
    });
    edit(&ws, "topology.toml", |s| {
        format!(
            "{s}\n[[root]]\nid = \"sim-mats\"\npackage = \"frr-sim\"\ntarget = \"bin:frr-sim\"\nfeatures = [\"mats\"]\nlane = \"open\"\n"
        )
    });
    let r = run_with(&opts(&ws, &["sim", "sim-mats"]));
    let roots = roots_hit(&r);
    assert!(roots.contains(&Some("sim-mats".to_string())), "{roots:?}");
    assert!(
        !roots.contains(&Some("sim".to_string())),
        "the root without the feature links no frankensim crate: {roots:?}"
    );
    assert_named(&r, "fs-material", "allowed-lib -> fs-material");
}

/// Test 5: a git dependency on a repository named `frankensim`, renamed `matlib`, publishing a non-`fs-` crate.
#[test]
fn planted_renamed_git_source_fails() {
    let (ws, stubs) = fsim_ws("git");
    let repo_dir = ws
        .with_file_name(format!("{}-git", ws.file_name().unwrap().to_string_lossy()))
        .join("frankensim");
    copy_dir(&stubs.join("rail-mats"), &repo_dir);
    let git = |args: &[&str]| {
        let st = Command::new("git")
            .current_dir(&repo_dir)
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
            st.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&st.stderr)
        );
    };
    git(&["init", "-q"]);
    git(&["add", "Cargo.toml", "src/lib.rs"]);
    git(&["commit", "-q", "-m", "frankensim"]);
    let url = format!("file://{}", repo_dir.canonicalize().unwrap().display());
    add_to_section(
        &ws,
        "frr-kernel",
        "dependencies",
        &format!("matlib = {{ package = \"rail-mats\", git = \"{url}\" }}"),
    );
    use_in_lib(&ws, "frr-kernel", "matlib");
    let mut o = opts(&ws, &["kernel"]);
    o.cargo.online = true; // a file:// git source; no network
    o.cargo.cargo_home = Some(ws.join("cargo-home"));
    let r = run_with(&o);
    assert_eq!(
        roots_hit(&r),
        BTreeSet::from([None, Some("kernel".to_string())])
    );
    assert!(
        fsim(&r)
            .iter()
            .all(|f| f.detail.contains("source matches `frankensim`")),
        "caught by source, not name"
    );
    assert_named(&r, "rail-mats", "frr-kernel -> rail-mats");
}

fn plant_gates(ws: &Path, which: &str) {
    copy_dir(
        &repo().join("xtask/fixtures/fsim/gates").join(which),
        &ws.join("gates"),
    );
}

/// Test 6: a `Fail` record and a superseded `Pass` lift nothing; a `Pass` lifts its named package only.
#[test]
fn fail_record_does_not_lift_ban() {
    let edges = |ws: &Path, stubs: &Path| {
        for c in ["fs-material", "fs-ports"] {
            add_to_section(
                ws,
                "frr-kernel",
                "dependencies",
                &format!("{c} = {{ path = {:?} }}", stubs.join(c)),
            );
            use_in_lib(ws, "frr-kernel", &c.replace('-', "_"));
        }
    };
    for (which, material_lifted) in [("fail", false), ("superseded", false), ("pass", true)] {
        let (ws, stubs) = fsim_ws(which);
        plant_gates(&ws, which);
        edges(&ws, &stubs);
        let r = run_with(&opts(&ws, &["kernel"]));
        let named = |pkg: &str| {
            fsim(&r)
                .iter()
                .any(|f| f.detail.contains(&format!("`{pkg}`")))
        };
        eprintln!(
            "{which}: fs-material flagged {}, fs-ports flagged {}",
            named("fs-material"),
            named("fs-ports")
        );
        assert_eq!(named("fs-material"), !material_lifted, "{which} record");
        assert!(
            named("fs-ports"),
            "{which}: a record naming fs-material never lifts fs-ports"
        );
    }
}

fn lifts_ws(name: &str) -> PathBuf {
    let ws = scratch(name);
    copy_dir(&repo().join("xtask/fixtures/lifts/clean"), &ws);
    ws
}

fn lifts_run(ws: &Path) -> lifts::Report {
    let r = lifts::run(&lifts::Options {
        repo: ws.to_path_buf(),
        lifts: PathBuf::from("registries/lifts.toml"),
    })
    .unwrap_or_else(|(c, e)| panic!("check-lifts exit {c}: {e}"));
    eprintln!("{:#}", r.to_json());
    r
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}

/// Test 7.
#[test]
fn lifted_file_with_fsim_use_fails() {
    let ws = lifts_ws("lift-use");
    let local = "crates/alpha/src/lifted/philox.rs";
    let plant =
        fs::read_to_string(repo().join("xtask/fixtures/fsim/plants/lifted_fsim_use.rs")).unwrap();
    edit(&ws, local, |s| s + &plant);
    let have = format!("sha256:{}", sha256_hex(&fs::read(ws.join(local)).unwrap()));
    edit(&ws, "registries/lifts.toml", |s| {
        let at = s.find(&format!("local_path = \"{local}\"")).unwrap();
        let start = at + s[at..].find("local_sha256 = \"").unwrap() + "local_sha256 = \"".len();
        let end = start + s[start..].find('"').unwrap();
        format!("{}{have}{}", &s[..start], &s[end..])
    });
    let r = lifts_run(&ws);
    assert_eq!(r.rules(), BTreeSet::from(["lifts/lift-no-fsim-use"]));
    let v = &r.violations[0];
    assert!(
        v.path == local && v.detail.starts_with(KILL) && v.detail.contains("fs_material::"),
        "{v:?}"
    );
}

/// Test 8: the one M0 lift (BD-0015's Philox core) passes.
#[test]
fn lifted_philox_passes() {
    let r = lifts_run(&repo());
    let philox: Vec<_> = r
        .violations
        .iter()
        .filter(|v| v.path.ends_with("rng/philox.rs"))
        .collect();
    assert!(philox.is_empty(), "{philox:?}");
    assert!(r.lifted_files >= 1 && !r.rules().contains("lifts/lift-no-fsim-use"));
    assert_eq!(
        lifts::fsim_path("let _ = philox::Philox4x32::new(key); // fs_rand::philox upstream"),
        None,
        "comments are not code"
    );
}

fn run_plan_check(args: &[&str]) -> (Option<i32>, Vec<Value>) {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("plan-check")
        .arg("--repo")
        .arg(repo())
        .args(args)
        .output()
        .expect("plan-check");
    let lines = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("bad json {l:?}: {e}")))
        .collect();
    (out.status.code(), lines)
}

fn selftest(plant: &str) -> Value {
    let (_, lines) = run_plan_check(&["--selftest", plant]);
    let line = lines
        .into_iter()
        .find(|l| l["plant"] == plant)
        .unwrap_or_else(|| panic!("no selftest line for {plant}"));
    eprintln!("{plant}: {line}");
    line
}

/// Test 9.
#[test]
fn m1_bead_depending_on_fd_ask_fails() {
    let l = selftest("no_upstream_m1_fd_ask");
    assert_eq!(
        (l["verdict"].as_str(), l["failed"].clone()),
        (Some("pass"), serde_json::json!([NU]))
    );
    assert!(
        l["violations"]
            .to_string()
            .contains("FD-FSIM-RAIL-01 to land")
    );
}

/// Test 10: filing an ask is not waiting on its landing; BD-0239's real row (M3) is not flagged.
#[test]
fn fd_ask_filing_passes() {
    let l = selftest("no_upstream_fd_filing_allowed");
    assert_eq!(
        (l["verdict"].as_str(), l["failed"].clone()),
        (Some("pass"), serde_json::json!([]))
    );
    let (_, lines) = run_plan_check(&[
        "--rule",
        "no-upstream-critpath",
        "--tracker",
        "/nonexistent/issues.jsonl",
    ]);
    assert!(
        lines.iter().all(|l| l["subject"] != "BD-0239"),
        "BD-0239 files asks at M3"
    );
}

/// A copy of the tracker export with one planted blocking edge between two plan references.
fn planted_tracker(child: &str, blocker: &str) -> PathBuf {
    let text = fs::read_to_string(repo().join(".beads/issues.jsonl")).expect("the tracker export");
    let mut issues: Vec<Value> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let id = |r: &str| {
        issues
            .iter()
            .find(|i| i["external_ref"] == format!("frr:{r}"))
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let (c, b) = (id(child), id(blocker));
    let issue = issues.iter_mut().find(|i| i["id"] == c).unwrap();
    issue["dependencies"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"issue_id": c, "depends_on_id": b, "type": "blocks"}));
    let out = scratch("tracker").with_extension("jsonl");
    fs::write(
        &out,
        issues
            .iter()
            .map(|i| i.to_string() + "\n")
            .collect::<String>(),
    )
    .unwrap();
    out
}

/// Test 11: a planted tracker edge BD-0176 ← BD-0181 (a Rail Mill gate) into the M1 exit review.
#[test]
fn exit_review_with_rail_mill_ancestor_fails() {
    let t = planted_tracker("BD-0176", "BD-0181");
    let (code, lines) = run_plan_check(&[
        "--rule",
        "no-upstream-critpath",
        "--tracker",
        t.to_str().unwrap(),
    ]);
    let hit = lines
        .iter()
        .find(|l| l["rule"] == NU && l["path"] == serde_json::json!(["BD-0176", "BD-0181"]));
    eprintln!("{hit:?}");
    assert_eq!(code, Some(3));
    let hit = hit.expect("a violation naming the path BD-0176 ← BD-0181");
    assert_eq!(hit["kill"], "KILL-MAT-2");
}

/// Test 12.
#[test]
fn spike_requiring_tool_success_fails() {
    let l = selftest("no_upstream_spike_tool_success");
    assert_eq!(
        (l["verdict"].as_str(), l["failed"].clone()),
        (Some("pass"), serde_json::json!([NU]))
    );
    assert!(l["violations"].to_string().contains("BD-0060"));
}

/// Test 13.
#[test]
fn build_script_invoking_matdb_pack_fails() {
    let ws = lifts_ws("matdb");
    fs::create_dir_all(ws.join("crates/frr-tool")).unwrap();
    fs::copy(
        repo().join("xtask/fixtures/fsim/plants/build_matdb_pack.rs"),
        ws.join("crates/frr-tool/build.rs"),
    )
    .unwrap();
    let r = lifts_run(&ws);
    assert_eq!(r.rules(), BTreeSet::from(["lifts/no-runtime-validator"]));
    let v = &r.violations[0];
    assert!(
        v.path == "crates/frr-tool/build.rs"
            && v.detail.starts_with("KILL-MAT-2")
            && v.detail.contains("matdb-pack"),
        "{v:?}"
    );
}

/// Test 14: the real workspace and tracker pass all four rules (`fsim-dep-ban` over the full resolve here; the
/// per-root closures are the lane's `check-deps`).
#[test]
fn clean_workspace_passes() {
    let w = deps::metadata(
        &repo(),
        &CargoEnv {
            locked: true,
            ..CargoEnv::default()
        },
    )
    .expect("cargo metadata");
    let rules =
        deps::rules(&deps::load_rules(&repo().join("registries/closure_rules.toml")).unwrap())
            .unwrap();
    let ban = rules
        .iter()
        .find(|r| r.rule.name() == RULE)
        .expect("fsim-dep-ban registered");
    let found = ban.rule.check_workspace(&w);
    eprintln!(
        "fsim-dep-ban over {} resolved edges: {found:?}",
        w.resolve.len()
    );
    assert!(found.is_empty() && w.resolve.len() > 100);
    let r = lifts_run(&repo());
    assert!(
        !r.rules().contains("lifts/lift-no-fsim-use")
            && !r.rules().contains("lifts/no-runtime-validator")
    );
    let (code, lines) = run_plan_check(&["--rule", "no-upstream-critpath"]);
    let viol: Vec<_> = lines.iter().filter(|l| l["rule"] == NU).collect();
    for v in &viol {
        eprintln!("{} {}", v["subject"], v["detail"]);
    }
    assert!(
        viol.is_empty(),
        "no-upstream-critpath on the real plan and tracker"
    );
    assert_eq!(code, Some(0));
}
