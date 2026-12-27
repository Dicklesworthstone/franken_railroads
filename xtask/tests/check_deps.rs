//! BD-0002 cases 1–14: `xtask check-deps` over scratch copies of the fixture
//! workspace `xtask/fixtures/check-deps/clean/`, each with one plant. Every
//! case builds the selected roots for real (a fresh target directory per
//! run, under `CARGO_TARGET_TMPDIR`) and checks the closures reconstructed
//! from the captured compilation units. Scratch trees are kept for
//! inspection.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::deps::{self, BuildReceipt, CargoEnv, Options, Report};

static N: AtomicU64 = AtomicU64::new(0);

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

/// A scratch copy of the clean fixture workspace.
fn fixture(name: &str) -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("check-deps-{name}-{}-{n}", std::process::id()));
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/check-deps/clean"),
        &d,
    );
    d
}

/// Tests using the live layer rules need a core without domain dependencies.
/// The general closure fixture deliberately has a build edge to frr-buildtool.
fn isolated_workspace(label: &str, packages: &[&str]) -> PathBuf {
    let ws = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "{label}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    fs::create_dir_all(&ws).unwrap();
    fs::write(
        ws.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"3\"\n",
    )
    .unwrap();
    fs::write(ws.join("topology.toml"), "edge = [\n]\n").unwrap();
    for name in packages {
        let dir = ws.join("crates").join(name);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\n")
        ).unwrap();
        fs::write(
            dir.join("src/lib.rs"),
            format!("pub const ID: &str = \"{name}\";\n"),
        )
        .unwrap();
    }
    ws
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
        receipts_in: BTreeMap::new(),
    }
}

fn run_with(o: &Options) -> Report {
    let r = deps::run(o).unwrap_or_else(|(code, e)| panic!("check-deps exit {code}: {e}"));
    eprintln!("[{}] {:#}", o.workspace.display(), r.to_json());
    r
}

fn run(ws: &Path, roots: &[&str]) -> Report {
    run_with(&opts(ws, roots))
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
    fs::write(&p, f(s)).unwrap();
}

/// Add a Cargo edge `from -> to` (both fixture crates) and use it in source.
fn add_dep(ws: &Path, from: &str, to: &str) {
    edit(ws, &format!("crates/{from}/Cargo.toml"), |s| {
        assert!(
            s.contains("\n[dependencies]\n"),
            "{from}: no [dependencies]"
        );
        s.replacen(
            "\n[dependencies]\n",
            &format!("\n[dependencies]\n{to} = {{ path = \"../{to}\" }}\n"),
            1,
        )
    });
    let ident = to.replace('-', "_");
    let lib = ws.join(format!("crates/{from}/src/lib.rs"));
    let (rel, item) = if lib.exists() {
        (
            format!("crates/{from}/src/lib.rs"),
            format!("\npub fn planted_{ident}() {{\n    let _ = {ident}::ID;\n}}\n"),
        )
    } else {
        (
            format!("crates/{from}/src/main.rs"),
            format!(
                "\n#[allow(dead_code)]\nfn planted_{ident}() {{\n    let _ = {ident}::ID;\n}}\n"
            ),
        )
    };
    edit(ws, &rel, |s| s + &item);
}

/// Admit an edge in the fixture topology registry.
fn add_row(ws: &Path, from: &str, to: &str) {
    edit(ws, "topology.toml", |s| {
        s.replacen(
            "\n]\n",
            &format!("\n  {{ from = \"{from}\", to = \"{to}\" }},\n]\n"),
            1,
        )
    });
}

fn plant_edge(ws: &Path, from: &str, to: &str) {
    add_dep(ws, from, to);
    add_row(ws, from, to);
}

fn add_root(ws: &Path, toml_rows: &str) {
    edit(ws, "topology.toml", |s| s + "\n" + toml_rows);
}

fn closure<'a>(r: &'a Report, root: &str) -> &'a deps::BuildClosure {
    r.closures_raw
        .iter()
        .find(|c| c.root_id == root)
        .unwrap_or_else(|| panic!("no closure for {root}"))
}

fn names(c: &deps::BuildClosure, ids: &[deps::PackageId]) -> BTreeSet<String> {
    ids.iter().map(|p| c.name(p).to_string()).collect()
}

fn receipt(r: &Report, root: &str) -> BuildReceipt {
    r.receipts
        .iter()
        .find(|(id, _)| id == root)
        .map(|(_, x)| x.clone())
        .unwrap_or_else(|| panic!("no receipt for {root}"))
}

fn finding_roots(r: &Report, rule: &str) -> BTreeSet<Option<String>> {
    r.findings
        .iter()
        .filter(|f| f.rule == rule)
        .map(|f| f.root.clone())
        .collect()
}

/// BD-0044. Capture the two actual target closures once, even when both
/// assertions run in the same process. A package in Cargo.lock alone
/// is insufficient to show whether it linked into the selected root.
fn store_closures() -> &'static Report {
    static REPORT: std::sync::OnceLock<Report> = std::sync::OnceLock::new();
    REPORT.get_or_init(|| {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut config = opts(repo, &["frr-store", "frr-runtime-native-store"]);
        config.fixture = None;
        config.topology = repo.join("registries/topology.toml");
        config.rules = repo.join("registries/closure_rules.toml");
        config.cargo.locked = true;
        config.out =
            Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bd0044-{}", std::process::id()));
        run_with(&config)
    })
}

#[test]
fn one_asupersync_with_native_store() {
    let c = closure(store_closures(), "frr-runtime-native-store");
    assert!(c.eligible);
    // Only this root's feature links fsqlite and what it needs. The rules match
    // packages by name, so each of them has to have one.
    let unnamed: Vec<_> = c
        .resolved_packages
        .iter()
        .chain(&c.host_packages)
        .filter(|id| !c.packages.contains_key(id))
        .collect();
    assert!(unnamed.is_empty(), "no name for {unnamed:?}");
    let findings: Vec<_> = store_closures()
        .findings
        .iter()
        .filter(|f| f.root.as_deref() == Some("frr-runtime-native-store"))
        .collect();
    assert!(findings.is_empty(), "{findings:?}");
    for (name, version) in [("asupersync", "0.7.0"), ("fsqlite", "0.5.1")] {
        let ids: Vec<_> = c
            .resolved_packages
            .iter()
            .filter(|id| c.name(id) == name)
            .collect();
        assert_eq!(ids.len(), 1, "{name}: {ids:?}");
        let package = &c.packages[ids[0]];
        assert_eq!(package.version, version);
        if name == "fsqlite" {
            assert!(
                package
                    .source
                    .contains("b6586d7a50645dbda4e94afb06d4a3a2c789a2ab")
            );
        }
        eprintln!("native {package:?}");
    }
}

#[test]
fn store_closure_zero_asupersync() {
    let c = closure(store_closures(), "frr-store");
    assert!(c.eligible);
    for p in &c.resolved_packages {
        assert!(
            c.name(p) != "asupersync" && !c.name(p).starts_with("fsqlite"),
            "{p:?}"
        );
    }
    // The mutant alone uses a scratch workspace. Its deliberately misplaced
    // direct dependency also pulls the runtime into the pure closure.
    let ws = fixture("mut-store-links-fsqlite");
    for name in ["frr-store", "fsqlite"] {
        let dir = ws.join("crates").join(name);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("Cargo.toml"),format!("[package]\nname = \"{name}\"\nversion.workspace = true\nedition.workspace = true\n[dependencies]\n")).unwrap();
        fs::write(
            dir.join("src/lib.rs"),
            format!("pub const ID: &str = \"{name}\";\n"),
        )
        .unwrap();
    }
    plant_edge(&ws, "fsqlite", "asupersync");
    add_root(
        &ws,
        "[[root]]\nid = \"store\"\npackage = \"frr-store\"\ntarget = \"lib\"\nlane = \"open\"\nasupersync = \"none\"\n",
    );
    assert!(hits(&run(&ws, &["store"])).is_empty());
    add_dep(&ws, "frr-store", "fsqlite");
    let mutant = run(&ws, &["store"]);
    let failures = hits(&mutant);
    assert!(
        failures.contains("asup/count") && failures.contains("topology/undeclared-edge"),
        "{failures:?}"
    );
}

/// Case 1.
#[test]
fn planted_kernel_runtime_edge() {
    let ws = fixture("kernel-runtime");
    plant_edge(&ws, "frr-kernel", "frr-runtime");
    let r = run(&ws, &["kernel"]);
    // The kernel now links the runtime: the ban, the layer order and the
    // pure closure's zero-asupersync count each name it.
    assert_eq!(
        hits(&r),
        set(&["asup/count", "ban/kernel-runtime", "layer/world/shell"])
    );
    let f = r
        .findings
        .iter()
        .find(|f| f.rule == "ban/kernel-runtime")
        .unwrap();
    assert_eq!(f.root.as_deref(), Some("kernel"));
    assert!(
        f.detail.contains("frr-kernel -> frr-runtime"),
        "{}",
        f.detail
    );
    assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
}

/// Case 2 (ID-57).
#[test]
fn planted_kernel_plan_solve_edge() {
    let ws = fixture("kernel-plan-solve");
    plant_edge(&ws, "frr-kernel", "frr-plan-solve");
    let r = run(&ws, &["kernel"]);
    assert_eq!(hits(&r), set(&["ban/kernel-plan-solve"]));
    let f = &r.findings[0];
    assert!(
        f.detail.contains("frr-kernel -> frr-plan-solve"),
        "{}",
        f.detail
    );
    assert!(
        names(
            closure(&r, "kernel"),
            &closure(&r, "kernel").resolved_packages
        )
        .contains("fsci-opt")
    );
}

/// Case 3: the declared edge and the linked edge both fail.
#[test]
fn planted_release_inbound_edge() {
    let ws = fixture("release-inbound");
    plant_edge(&ws, "frr-cli", "frr-release");
    let r = run(&ws, &["cli"]);
    assert_eq!(hits(&r), set(&["ban/release-inbound"]));
    assert_eq!(
        finding_roots(&r, "ban/release-inbound"),
        BTreeSet::from([None, Some("cli".to_string())])
    );
}

/// Case 4: the Open root fails; the ShareAlike root linking the same crate
/// does not.
#[test]
fn planted_open_to_sharealike_edge() {
    let ws = fixture("open-sharealike");
    plant_edge(&ws, "frr-cli", "frr-net-sa");
    let r = run(&ws, &["cli", "net-sa"]);
    assert_eq!(hits(&r), set(&["ban/open-sharealike"]));
    assert_eq!(
        finding_roots(&r, "ban/open-sharealike"),
        BTreeSet::from([Some("cli".to_string())])
    );
    assert!(
        names(
            closure(&r, "net-sa"),
            &closure(&r, "net-sa").resolved_packages
        )
        .contains("frr-net-sa")
    );
}

/// Case 5: the build-script-only path to asupersync is host linkage, not
/// target linkage; a host-scope rule judges the host path.
#[test]
fn host_only_dependency_not_linked() {
    let ws = fixture("host-only");
    let r = run(&ws, &["sim"]);
    assert_eq!(r.exit(), deps::EXIT_OK, "{:#}", r.to_json());
    let c = closure(&r, "sim");
    let target = names(c, &c.resolved_packages);
    let host = names(c, &c.host_packages);
    assert!(
        !target.contains("asupersync") && !target.contains("frr-buildtool"),
        "{target:?}"
    );
    assert!(
        host.contains("asupersync") && host.contains("frr-buildtool"),
        "{host:?}"
    );
    let rc = receipt(&r, "sim");
    assert!(
        rc.units.iter().any(|u| u.crate_name == "asupersync"),
        "the host unit is in the receipt"
    );

    // The host path is checked under its own rule: an FA crate reached only
    // through the build script fails host/no-fa and nothing target-scoped.
    let ws = fixture("host-only-fa");
    plant_edge(&ws, "frr-buildtool", "fa-journal");
    let r = run(&ws, &["sim"]);
    assert_eq!(hits(&r), set(&["host/no-fa"]));
    let c = closure(&r, "sim");
    assert!(!names(c, &c.resolved_packages).contains("fa-journal"));
    assert!(names(c, &c.host_packages).contains("fa-journal"));
}

/// Case 6: `a` and `b` together pull asupersync into the target binary;
/// neither alone does. Cases 5 and 6 give distinct target closures and
/// distinct receipts for the same binary.
#[test]
fn co_selected_target_dependency_linked() {
    let ws = fixture("co-selected");
    add_root(
        &ws,
        r#"[[root]]
id = "sim-a"
package = "frr-sim"
target = "bin:frr-sim"
features = ["a"]
lane = "open"

[[root]]
id = "sim-b"
package = "frr-sim"
target = "bin:frr-sim"
features = ["b"]
lane = "open"

[[root]]
id = "sim-ab"
package = "frr-sim"
target = "bin:frr-sim"
features = ["a", "b"]
lane = "open"
asupersync = "0.7.0"

[[root]]
id = "sim-ab-pure"
package = "frr-sim"
target = "bin:frr-sim"
features = ["a", "b"]
lane = "open"
"#,
    );
    let r = run(&ws, &["sim", "sim-a", "sim-b", "sim-ab", "sim-ab-pure"]);
    for root in ["sim", "sim-a", "sim-b"] {
        let c = closure(&r, root);
        assert!(
            !names(c, &c.resolved_packages).contains("asupersync"),
            "{root}"
        );
    }
    for root in ["sim-ab", "sim-ab-pure"] {
        let c = closure(&r, root);
        assert!(
            names(c, &c.resolved_packages).contains("asupersync"),
            "{root} counts the co-selected runtime"
        );
    }
    // Declared pure, the co-selected closure fails the count; declared at
    // 0.7.0 it passes the count. Either way the unified frr-core[rt] puts a
    // runtime path under the kernel, which ban/kernel-runtime names.
    assert_eq!(
        finding_roots(&r, "asup/count"),
        BTreeSet::from([Some("sim-ab-pure".to_string())])
    );
    assert_eq!(
        finding_roots(&r, "ban/kernel-runtime"),
        BTreeSet::from([Some("sim-ab".to_string()), Some("sim-ab-pure".to_string())])
    );
    assert_eq!(hits(&r), set(&["asup/count", "ban/kernel-runtime"]));
    let (pure, co) = (receipt(&r, "sim"), receipt(&r, "sim-ab"));
    assert_ne!(pure.binary_sha256, co.binary_sha256);
    let core_features = |rc: &BuildReceipt| -> Vec<Vec<String>> {
        rc.units
            .iter()
            .filter(|u| u.crate_name == "frr_core" && u.kind == "lib")
            .map(|u| u.features.clone())
            .collect()
    };
    assert_eq!(core_features(&pure), vec![Vec::<String>::new()]);
    assert_eq!(core_features(&co), vec![vec!["rt".to_string()]]);
    assert_ne!(
        closure(&r, "sim").resolved_packages,
        closure(&r, "sim-ab").resolved_packages
    );
}

/// Case 7.
#[test]
fn test_root_receipt_rejected() {
    let ws = fixture("test-root");
    add_root(
        &ws,
        r#"[[root]]
id = "sim-test"
package = "frr-sim"
target = "bin:frr-sim"
lane = "open"
test = true
"#,
    );
    let first = opts(&ws, &["sim-test"]);
    let r = run_with(&first);
    assert_eq!(r.exit(), deps::EXIT_OK, "the test root qualifies itself");
    assert!(receipt(&r, "sim-test").units.iter().any(|u| u.test));
    let mut o = opts(&ws, &["sim"]);
    o.receipts_in
        .insert("sim".into(), first.out.join("receipts/sim-test.json"));
    let r = run_with(&o);
    assert_eq!(hits(&r), set(&["units/test-root-for-production"]));
    assert_eq!(r.ineligible, 1);
    assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
}

/// Case 8: one unit record dropped from a captured receipt.
#[test]
fn incomplete_unit_evidence_ineligible() {
    let ws = fixture("incomplete");
    let first = opts(&ws, &["sim"]);
    let r = run_with(&first);
    assert_eq!(r.exit(), deps::EXIT_OK);
    let mut rc = receipt(&r, "sim");
    let before = rc.units.len();
    rc.units.retain(|u| u.crate_name != "frr_kernel");
    assert_eq!(rc.units.len(), before - 1);
    let dropped = ws.join("sim-dropped-unit.json");
    fs::write(&dropped, serde_json::to_string_pretty(&rc).unwrap()).unwrap();
    let mut o = opts(&ws, &["sim"]);
    o.receipts_in.insert("sim".into(), dropped);
    let r = run_with(&o);
    assert_eq!(hits(&r), set(&["units/incomplete-evidence"]));
    assert!(
        r.findings
            .iter()
            .any(|f| f.detail.contains("--extern frr_kernel")),
        "{:#}",
        r.to_json()
    );
    assert_eq!(r.ineligible, 1);
    assert!(!closure(&r, "sim").eligible);
    assert_eq!(
        r.exit(),
        deps::EXIT_VIOLATIONS,
        "missing evidence is never a pass"
    );
}

/// Case 9.
#[test]
fn undeclared_edge_fails() {
    let ws = fixture("undeclared");
    add_dep(&ws, "frr-plan", "frr-net-schema");
    let r = run(&ws, &["kernel"]);
    assert_eq!(hits(&r), set(&["topology/undeclared-edge"]));
    let f = &r.findings[0];
    let (from, to, _) = f.edge.as_ref().unwrap();
    assert!(
        from.starts_with("frr-plan@") && to.starts_with("frr-net-schema@"),
        "{f:?}"
    );
    assert_eq!(f.root, None);
}

/// Case 10: asupersync 0.7.0 from a git fork next to the path package.
#[test]
fn same_version_other_source_distinct() {
    let ws = fixture("other-source");
    let fork = ws.with_file_name(format!(
        "{}-asup-fork",
        ws.file_name().unwrap().to_string_lossy()
    ));
    copy_dir(&ws.join("crates/asupersync"), &fork);
    // A fork is its own repository, so its manifest can't inherit from the
    // fixture's workspace. Cargo resolves that only when it reaches both by
    // the same path, which a symlinked checkout breaks.
    edit(&fork, "Cargo.toml", |s| {
        let s = s
            .replace("edition.workspace = true", "edition = \"2021\"")
            .replace("publish.workspace = true", "publish = false");
        assert!(!s.contains("workspace"), "the fork still inherits: {s}");
        s
    });
    let git = |args: &[&str]| {
        let st = Command::new("git")
            .current_dir(&fork)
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
    git(&["commit", "-q", "-m", "fork"]);
    let url = format!("file://{}", fork.canonicalize().unwrap().display());
    edit(&ws, "crates/frr-daemon/Cargo.toml", |s| {
        s.replacen(
            "\n[dependencies]\n",
            &format!(
                "\n[dependencies]\nasup-fork = {{ package = \"asupersync\", git = \"{url}\" }}\n"
            ),
            1,
        )
    });
    edit(&ws, "crates/frr-daemon/src/main.rs", |s| {
        s + "\n#[allow(dead_code)]\nfn fork() {\n    let _ = asup_fork::ID;\n}\n"
    });
    let mut o = opts(&ws, &["daemon"]);
    o.cargo.online = true; // a file:// git source; no network
    o.cargo.cargo_home = Some(ws.join("cargo-home"));
    let r = run_with(&o);
    let c = closure(&r, "daemon");
    let asup: Vec<_> = c
        .resolved_packages
        .iter()
        .filter(|p| c.name(p) == "asupersync")
        .collect();
    assert_eq!(asup.len(), 2, "{asup:?}");
    assert_ne!(asup[0], asup[1]);
    let sources: BTreeSet<_> = asup.iter().map(|p| c.packages[*p].source.clone()).collect();
    assert_eq!(sources.len(), 2, "{sources:?}");
    assert!(asup.iter().all(|p| c.packages[*p].version == "0.7.0"));
    assert_eq!(hits(&r), set(&["asup/count", "source/identity"]));
}

/// Case 11.
#[test]
fn planted_daemon_fa_edge() {
    let ws = fixture("daemon-fa");
    plant_edge(&ws, "frr-daemon", "fa-journal");
    let r = run(&ws, &["daemon"]);
    assert_eq!(hits(&r), set(&["ban/daemon-fa-fsim"]));
    assert_eq!(
        finding_roots(&r, "ban/daemon-fa-fsim"),
        BTreeSet::from([None, Some("daemon".to_string())])
    );
}

/// Case 12: a toy rule registered as data only (rule row + topology root).
#[test]
fn extension_rule_registers_as_data() {
    let register = |ws: &Path| {
        edit(ws, "closure_rules.toml", |s| {
            s + "\n[[rule]]\nname = \"ban/fixture-x\"\nkind = \"forbid-path\"\nfrom = [\"frr-plan\"]\nto = [\"frr-net-schema\"]\n"
        });
        add_root(
            ws,
            "[[root]]\nid = \"plan\"\npackage = \"frr-plan\"\ntarget = \"lib\"\nlane = \"open\"\n",
        );
    };
    let clean = fixture("extension-clean");
    register(&clean);
    let r = run(&clean, &["plan"]);
    assert!(r.rule_names.iter().any(|n| n == "ban/fixture-x"));
    assert_eq!(r.exit(), deps::EXIT_OK, "{:#}", r.to_json());

    let ws = fixture("extension-plant");
    register(&ws);
    plant_edge(&ws, "frr-plan", "frr-net-schema");
    let r = run(&ws, &["plan"]);
    assert_eq!(hits(&r), set(&["ban/fixture-x"]));
}

/// Case 13: every root of the clean fixture is eligible and clean.
#[test]
fn clean_control_passes() {
    let ws = fixture("clean");
    let r = run(&ws, &[]);
    assert_eq!(r.closures_raw.len(), 6);
    assert!(r.findings.is_empty(), "{:#}", r.to_json());
    assert_eq!(r.ineligible, 0);
    assert!(
        r.closures_raw
            .iter()
            .all(|c| c.eligible && !c.unit_evidence.binary_sha256.is_empty())
    );
    assert_eq!(r.exit(), deps::EXIT_OK);
}

/// The roots of a run share a target directory, where Cargo reuses what an
/// earlier root compiled. Each still has the units it has when built alone,
/// every one with the invocation that compiled it.
#[test]
fn shared_target_directory_keeps_unit_evidence() {
    let ws = fixture("shared");
    let o = opts(&ws, &[]);
    let together = run_with(&o);
    let dirs = fs::read_dir(o.out.join("build")).unwrap().count();
    assert_eq!(dirs, 1, "all roots build in one directory");
    for (root, shared) in &together.receipts {
        assert!(shared.units.iter().all(|u| u.invoked), "{root}");
        let alone = receipt(&run(&ws, &[root]), root);
        assert_eq!(shared.units, alone.units, "{root}");
        eprintln!("{root}: {} units, shared and alone", alone.units.len());
    }
    let old = o.out.join("build");
    let refusal = deps::BuildDir::new(old).expect_err("an existing directory");
    assert!(
        refusal.contains("needs a fresh target directory"),
        "{refusal}"
    );
}

/// Case 14: two CLI runs on the same lockfile, different output and build
/// directories, give byte-identical violation lines and report.
#[test]
fn output_deterministic() {
    let ws = fixture("deterministic");
    plant_edge(&ws, "frr-kernel", "frr-runtime");
    let cli = |out: &str| {
        let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg("check-deps")
            .arg("--workspace")
            .arg(&ws)
            .arg("--topology")
            .arg(ws.join("topology.toml"))
            .arg("--rules")
            .arg(ws.join("closure_rules.toml"))
            .arg("--out")
            .arg(ws.join(out))
            .args([
                "--root",
                "kernel",
                "--root",
                "sim",
                "--fixture",
                "deterministic",
                "--locked",
            ])
            .output()
            .unwrap();
        eprintln!("{}", String::from_utf8_lossy(&o.stderr));
        assert_eq!(o.status.code(), Some(3));
        (
            o.stdout,
            fs::read(ws.join(out).join("report.json")).unwrap(),
        )
    };
    // The first run settles the lockfile; --locked then pins both compared runs.
    let _ = run(&ws, &["kernel"]);
    let (a_out, a_rep) = cli("det-a");
    let (b_out, b_rep) = cli("det-b");
    assert!(!a_out.is_empty());
    assert_eq!(a_out, b_out);
    assert_eq!(a_rep, b_rep);
    let text = String::from_utf8(a_out).unwrap();
    let first: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    for k in [
        "check", "rule", "root", "target", "profile", "edge", "package", "fixture",
    ] {
        assert!(first.get(k).is_some(), "violation line lacks {k}: {first}");
    }
    assert!(
        !text.contains(&ws.display().to_string()),
        "no scratch paths in the output"
    );
}

/// BDX-0001 test 16 (`closure_rule_plants`): `ban/fa-outside-money-core` permits
/// clean minimal (`fa-money-core`) and alloc (`fa-money-alloc`) builds and rejects
/// all four plants (`plant-fa-money-substitute`, `plant-fa-journal-edge`,
/// `plant-fa-direct-edge`, `plant-alloc-leak`) naming `ban/fa-outside-money-core`.
#[test]
fn closure_rule_plants() {
    fn make_fa_workspace(
        label: &str,
        members: &[&str],
        crates: &[(&str, &str, &str)],
        topology_toml: &str,
    ) -> PathBuf {
        let n = N.fetch_add(1, Ordering::SeqCst);
        let ws = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("check-deps-fa-{label}-{}-{n}", std::process::id()));
        fs::create_dir_all(&ws).unwrap();
        let mem_list = members
            .iter()
            .map(|m| format!("\"crates/{m}\""))
            .collect::<Vec<_>>()
            .join(", ");
        fs::write(
            ws.join("Cargo.toml"),
            format!("[workspace]\nresolver = \"2\"\nmembers = [{mem_list}]\n"),
        )
        .unwrap();
        for (name, manifest, src) in crates {
            let dir = ws.join("crates").join(name).join("src");
            fs::create_dir_all(&dir).unwrap();
            fs::write(ws.join("crates").join(name).join("Cargo.toml"), manifest).unwrap();
            fs::write(dir.join("lib.rs"), src).unwrap();
        }
        fs::write(ws.join("topology.toml"), topology_toml).unwrap();
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../registries/closure_rules.toml"),
            ws.join("closure_rules.toml"),
        )
        .unwrap();
        ws
    }

    let fa_money_core_toml = r#"[package]
name = "fa-money-core"
version = "0.0.1"
edition = "2024"

[features]
default = []
alloc = []
"#;
    let fa_money_core_src = r#"pub fn convert_mark() -> i128 { 1350 }
#[cfg(feature = "alloc")]
pub fn alloc_mark() -> usize { 1 }
"#;

    // 1. Clean minimal build (`frr-core` with `fa-money-core` feature, no `alloc`) +
    //    clean alloc build (`frr-core` with `fa-money-alloc`).
    {
        let core_toml = r#"[package]
name = "frr-core"
version = "0.1.0"
edition = "2024"

[dependencies]
fa-money-core = { path = "../fa-money-core", default-features = false, optional = true }

[features]
fa-money-core = ["dep:fa-money-core"]
fa-money-alloc = ["fa-money-core", "fa-money-core/alloc"]
"#;
        let core_src = r#"#[cfg(feature = "fa-money-core")]
pub fn call_fa() -> i128 { fa_money_core::convert_mark() }
#[cfg(feature = "fa-money-alloc")]
pub fn call_fa_alloc() -> usize { fa_money_core::alloc_mark() }
"#;
        let topo = r#"edge = [
  { from = "frr-core", to = "fa-money-core", kind = "normal", feature = "fa-money-core" },
  { from = "frr-core", to = "fa-money-core", kind = "normal", feature = "fa-money-alloc" },
]

[[root]]
id = "core-fa-minimal"
package = "frr-core"
target = "lib"
features = ["fa-money-core"]
lane = "open"
asupersync = "none"

[[root]]
id = "core-fa-alloc"
package = "frr-core"
target = "lib"
features = ["fa-money-alloc"]
lane = "open"
asupersync = "none"
"#;
        let ws = make_fa_workspace(
            "clean",
            &["fa-money-core", "frr-core"],
            &[
                ("fa-money-core", fa_money_core_toml, fa_money_core_src),
                ("frr-core", core_toml, core_src),
            ],
            topo,
        );
        let r = run(&ws, &["core-fa-minimal", "core-fa-alloc"]);
        assert_eq!(
            r.exit(),
            deps::EXIT_OK,
            "clean minimal and alloc FA builds must pass: {:#}",
            r.to_json()
        );
        assert_eq!(r.ineligible, 0);
        assert!(r.findings.is_empty());
    }

    // 2. Plant 1 (`plant-fa-money-substitute`): `fa-money` declared in place of `fa-money-core`.
    {
        let fa_money_toml =
            "[package]\nname = \"fa-money\"\nversion = \"0.0.1\"\nedition = \"2024\"\n";
        let core_toml = r#"[package]
name = "frr-core"
version = "0.1.0"
edition = "2024"

[dependencies]
fa-money = { path = "../fa-money", optional = true }

[features]
fa-money-core = ["dep:fa-money"]
"#;
        let topo = r#"edge = [
  { from = "frr-core", to = "fa-money", kind = "normal", feature = "fa-money-core" },
]

[[root]]
id = "core-sub"
package = "frr-core"
target = "lib"
features = ["fa-money-core"]
lane = "open"
asupersync = "none"
"#;
        let ws = make_fa_workspace(
            "plant-fa-money-substitute",
            &["fa-money", "frr-core"],
            &[
                ("fa-money", fa_money_toml, "pub fn sub() -> i128 { 1 }\n"),
                (
                    "frr-core",
                    core_toml,
                    "pub fn call() -> i128 { fa_money::sub() }\n",
                ),
            ],
            topo,
        );
        let r = run(&ws, &["core-sub"]);
        assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
        assert_eq!(hits(&r), set(&["ban/fa-outside-money-core"]));
    }

    // 3. Plant 2 (`plant-fa-journal-edge`): `frr-ledger -> fa-journal` edge.
    {
        let fa_journal_toml =
            "[package]\nname = \"fa-journal\"\nversion = \"0.0.1\"\nedition = \"2024\"\n";
        let ledger_toml = r#"[package]
name = "frr-ledger"
version = "0.1.0"
edition = "2024"

[dependencies]
fa-journal = { path = "../fa-journal" }
"#;
        let topo = r#"edge = [
  { from = "frr-ledger", to = "fa-journal", kind = "normal", feature = "" },
]

[[root]]
id = "ledger-journal"
package = "frr-ledger"
target = "lib"
lane = "open"
asupersync = "none"
"#;
        let ws = make_fa_workspace(
            "plant-fa-journal-edge",
            &["fa-journal", "frr-ledger"],
            &[
                (
                    "fa-journal",
                    fa_journal_toml,
                    "pub fn post() -> u32 { 1 }\n",
                ),
                (
                    "frr-ledger",
                    ledger_toml,
                    "pub fn post() -> u32 { fa_journal::post() }\n",
                ),
            ],
            topo,
        );
        let r = run(&ws, &["ledger-journal"]);
        assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
        assert_eq!(hits(&r), set(&["ban/fa-outside-money-core"]));
    }

    // 4. Plant 3 (`plant-fa-direct-edge`): `frr-econ -> fa-money-core` edge bypassing `frr-core`.
    {
        let econ_toml = r#"[package]
name = "frr-econ"
version = "0.1.0"
edition = "2024"

[dependencies]
fa-money-core = { path = "../fa-money-core", default-features = false }
"#;
        let topo = r#"edge = [
  { from = "frr-econ", to = "fa-money-core", kind = "normal", feature = "" },
]

[[root]]
id = "econ-direct"
package = "frr-econ"
target = "lib"
lane = "open"
asupersync = "none"
"#;
        let ws = make_fa_workspace(
            "plant-fa-direct-edge",
            &["fa-money-core", "frr-econ"],
            &[
                ("fa-money-core", fa_money_core_toml, fa_money_core_src),
                (
                    "frr-econ",
                    econ_toml,
                    "pub fn direct() -> i128 { fa_money_core::convert_mark() }\n",
                ),
            ],
            topo,
        );
        let r = run(&ws, &["econ-direct"]);
        assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
        assert_eq!(hits(&r), set(&["ban/fa-outside-money-core"]));
    }

    // 5. Plant 4 (`plant-alloc-leak`): `fa-money-core/alloc` resolved in the no-alloc minimal build.
    {
        let core_toml = r#"[package]
name = "frr-core"
version = "0.1.0"
edition = "2024"

[dependencies]
fa-money-core = { path = "../fa-money-core", default-features = false, features = ["alloc"], optional = true }

[features]
fa-money-core = ["dep:fa-money-core"]
fa-money-alloc = ["fa-money-core", "fa-money-core/alloc"]
"#;
        let topo = r#"edge = [
  { from = "frr-core", to = "fa-money-core", kind = "normal", feature = "fa-money-core" },
  { from = "frr-core", to = "fa-money-core", kind = "normal", feature = "fa-money-alloc" },
]

[[root]]
id = "core-alloc-leak"
package = "frr-core"
target = "lib"
features = ["fa-money-core"]
lane = "open"
asupersync = "none"
"#;
        let ws = make_fa_workspace(
            "plant-alloc-leak",
            &["fa-money-core", "frr-core"],
            &[
                ("fa-money-core", fa_money_core_toml, fa_money_core_src),
                (
                    "frr-core",
                    core_toml,
                    "pub fn leak() -> i128 { fa_money_core::convert_mark() }\n",
                ),
            ],
            topo,
        );
        let r = run(&ws, &["core-alloc-leak"]);
        assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
        assert_eq!(hits(&r), set(&["ban/fa-outside-money-core"]));
    }

    eprintln!(
        "closure_rule_plants: verified clean minimal/alloc builds pass and all 4 FA confinement plants fail with ban/fa-outside-money-core"
    );
}

/// BD-0102. The registered edge ban applies even when the selected binary
/// does not build the leaf or the signature is behind an inactive feature.
#[test]
fn no_kernel_type_in_section_gang() {
    const RULE: &str = "ban/section-gang-kernel";
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let config = repo.join("registries/closure_rules.toml");
    let rules = deps::rules(&deps::load_rules(&config).unwrap()).unwrap();
    let registered = rules.iter().find(|r| r.rule.name() == RULE).unwrap();
    let live = deps::metadata(
        repo,
        &CargoEnv {
            locked: true,
            ..CargoEnv::default()
        },
    )
    .unwrap();
    assert!(live.members.contains_key("frr-assets"));
    for name in ["frr-assets", "frr-degrade"] {
        eprintln!("{RULE} live member {name}: {:?}", live.members.get(name));
    }
    let mut hits = registered
        .rule
        .check_declared(&live.declared, &live.packages);
    hits.extend(registered.rule.check_workspace(&live));
    assert!(hits.is_empty(), "{hits:?}");

    let ws = fixture("section-gang");
    for name in ["frr-assets", "frr-degrade"] {
        let dir = ws.join("crates").join(name);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("Cargo.toml"), format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\n"
        )).unwrap();
        fs::write(
            dir.join("src/lib.rs"),
            r##"
            //! use frr_kernel::ID;
            pub const NOTE: &str = r#"frr_kernel::not_an_import"#;
            /* nested /* use frr_kernel::ID; */ */
            pub fn frr_kernel() {}
        "##,
        )
        .unwrap();
    }
    let control = deps::metadata(&ws, &CargoEnv::default()).unwrap();
    assert!(registered.rule.check_workspace(&control).is_empty());
    edit(&ws, "crates/frr-assets/Cargo.toml", |s| {
        s + r#"
train = { package = "frr-kernel", path = "../frr-kernel", optional = true }
"#
    });
    edit(&ws, "crates/frr-assets/src/lib.rs", |s| {
        s + "\n#[cfg(any())]\nuse frr_kernel::{ID as Other};\n#[cfg(any())]\nuse {frr_kernel as train};\n"
    });
    edit(&ws, "crates/frr-degrade/src/lib.rs", |s| {
        s + "\n#[cfg(any())]\npub type Bad = Option<::frr_kernel::Event>;\n#[cfg(any())]\nextern crate frr_kernel as train;\n"
    });
    let mut options = opts(&ws, &["kernel"]);
    options.rules = config;
    let report = run_with(&options);
    assert_eq!(report.exit(), deps::EXIT_VIOLATIONS);
    let found = report
        .findings
        .iter()
        .filter(|f| f.rule == RULE)
        .collect::<Vec<_>>();
    eprintln!("{RULE} declarations and source locations {found:?}");
    assert!(
        found
            .iter()
            .any(|f| f.detail == "declared edge frr-assets -> frr-kernel")
    );
    for name in ["frr-assets", "frr-degrade"] {
        assert_eq!(
            found
                .iter()
                .filter(|f| f.detail.contains(&format!("{name}/src/lib.rs:"))
                    && f.detail.contains("forbidden Rust path frr_kernel"))
                .count(),
            2,
            "{name}: {found:?}"
        );
    }
}

/// BD-0095.1 case 5. Check declarations even when Cargo's selected graph
/// omits an optional edge, then walk resolved package IDs through aliases.
#[test]
fn no_domain_crate_edge() {
    use xtask::caps::core_frr_deps_via_metadata as reachable;

    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let config = deps::load_rules(&repo.join("registries/closure_rules.toml")).unwrap();
    let foundation = config
        .layer
        .iter()
        .find(|l| l.name == "foundation")
        .unwrap();
    for home in ["frr-core::key", "frr-core::service"] {
        assert!(
            foundation.modules.iter().any(|module| module == home),
            "{home}"
        );
    }
    let rules = deps::rules(&config).unwrap();
    let ban = &rules
        .iter()
        .find(|r| r.rule.name() == "ban/core-domain")
        .unwrap()
        .rule;
    let declared = |ws: &deps::Workspace| ban.check_declared(&ws.declared, &ws.packages);
    let live = deps::metadata(
        repo,
        &CargoEnv {
            locked: true,
            ..CargoEnv::default()
        },
    )
    .unwrap();
    assert!(live.members.contains_key("frr-core"));
    let findings = declared(&live);
    assert!(findings.is_empty(), "{findings:?}");
    for all in [false, true] {
        let linked = reachable(repo, all).unwrap();
        eprintln!(
            "foundation {:?}, all_features={all}, reachable={linked:?}",
            foundation.modules
        );
        assert!(linked.is_empty(), "upward dependency: {linked:?}");
    }

    let ws = isolated_workspace(
        "core-domain",
        &[
            "frr-core",
            "bridge",
            "frr-regime",
            "frr-yard",
            "frr-buildtool",
        ],
    );
    edit(&ws, "crates/frr-core/Cargo.toml", |s| {
        s + "bridge = { path = \"../bridge\" }\n"
    });
    assert!(declared(&deps::metadata(&ws, &CargoEnv::default()).unwrap()).is_empty());
    assert!(reachable(&ws, true).unwrap().is_empty());

    edit(&ws, "crates/frr-core/Cargo.toml", |s| {
        s + "law = { package = \"frr-regime\", path = \"../frr-regime\", optional = true }\n"
    });
    let planted = declared(&deps::metadata(&ws, &CargoEnv::default()).unwrap());
    assert_eq!(planted.len(), 1, "{planted:?}");
    assert_eq!(planted[0].detail, "declared edge frr-core -> frr-regime");
    assert!(reachable(&ws, false).unwrap().is_empty());
    edit(&ws, "crates/bridge/Cargo.toml", |s| {
        s + "shop = { package = \"frr-yard\", path = \"../frr-yard\" }\n"
    });
    assert_eq!(reachable(&ws, false).unwrap(), ["frr-yard"]);
    assert_eq!(reachable(&ws, true).unwrap(), ["frr-regime", "frr-yard"]);
    edit(&ws, "crates/frr-core/Cargo.toml", |s| {
        s + "\n[build-dependencies]\nfrr-buildtool = { path = \"../frr-buildtool\" }\n"
    });
    let blocked = declared(&deps::metadata(&ws, &CargoEnv::default()).unwrap());
    assert_eq!(
        blocked
            .iter()
            .map(|v| v.detail.as_str())
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([
            "declared edge frr-core -> frr-buildtool",
            "declared edge frr-core -> frr-regime"
        ])
    );
    eprintln!(
        "{} caught disabled law, metadata caught bridge -> shop",
        ban.name()
    );
}

/// BD-0124. Ask the same check that CI uses and require a clean, eligible
/// closure before and after planting. A build error cannot count as detection.
#[test]
fn check_deps_no_movement_conduit() {
    const RULE: &str = "authz/no-movement-conduit";
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let cargo = CargoEnv {
        locked: true,
        ..CargoEnv::default()
    };
    let workspace = deps::metadata(repo, &cargo).unwrap();
    assert!(workspace.members.contains_key("frr-authz"));
    assert_eq!(workspace.members.len(), workspace.source_roots.len());
    let live = deps::check_movement_conduit(&workspace);
    assert!(live.is_empty(), "{live:?}");
    eprintln!(
        "checked movement boundary across {} live members",
        workspace.members.len()
    );

    let ws = fixture("movement");
    let clean = run(&ws, &["release"]);
    assert_eq!(clean.exit(), deps::EXIT_OK);
    assert!(clean.rule_names.iter().any(|name| name == RULE));
    assert!(closure(&clean, "release").eligible);
    edit(&ws, "crates/frr-release/src/lib.rs", |source| {
        format!(
            "{source}\n{}",
            include_str!("../fixtures/check-deps/movement_conduit.rs")
        )
    });
    let report = run(&ws, &["release"]);
    assert_eq!(report.exit(), deps::EXIT_VIOLATIONS);
    assert!(closure(&report, "release").eligible);
    assert_eq!(hits(&report), set(&[RULE]));
    assert_eq!(report.findings.len(), 4);
    for name in ["release_movement", "renamed", "indexed", "via_method"] {
        assert!(
            report.findings.iter().any(|f| f
                .package
                .as_deref()
                .is_some_and(|p| p.starts_with("frr-release@"))
                && f.detail
                    .contains(&format!("crates/frr-release/src/lib.rs: {name} connects"))),
            "{name} not identified in {:?}",
            report.findings
        );
    }
}

/// BD-0358. The evaluator is callable from the planner without introducing
/// a reverse edge. Check Rust identifiers, excluding comments and strings.
#[test]
fn no_plan_type_in_assets() {
    use syn::visit::Visit;

    struct Boundary;
    impl<'ast> Visit<'ast> for Boundary {
        fn visit_ident(&mut self, ident: &'ast syn::Ident) {
            let name = ident.to_string();
            assert!(
                !matches!(
                    name.trim_start_matches("r#"),
                    "VehicleBasis" | "SpanVerdict" | "frr_plan"
                ),
                "D5 symbol {name} in the asset layer"
            );
            // Remove this M1-only assertion when BD-0366.1 lands.
            assert!(
                !matches!(
                    name.trim_start_matches("r#"),
                    "InfluenceCard" | "load_effect"
                ),
                "premature M2 symbol {name}"
            );
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let workspace = deps::metadata(
        root,
        &CargoEnv {
            locked: true,
            ..CargoEnv::default()
        },
    )
    .unwrap();
    let assets = &workspace.members["frr-assets"];
    let plan = &workspace.members["frr-plan"];
    assert!(workspace.declared.iter().any(|e| &e.from == plan
        && &e.to == assets
        && e.kind == deps::DependencyKind::Normal
        && e.feature.is_empty()));
    assert!(
        !workspace
            .declared
            .iter()
            .any(|e| &e.from == assets && &e.to == plan)
    );
    let mut files = workspace.source_roots[assets].clone();
    let mut dirs = vec![root.join("crates/frr-assets/src")];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|x| x == "rs") {
                files.insert(path);
            }
        }
    }
    assert!(files.iter().any(|p| p.ends_with("src/rating.rs")));
    for file in &files {
        Boundary.visit_file(&syn::parse_file(&fs::read_to_string(file).unwrap()).unwrap());
    }
    eprintln!(
        "M1 plan -> assets, {} production sources checked",
        files.len()
    );
}

/// BD-0122. Check the units actually linked in the production target.
#[test]
fn crate_closure() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut live = opts(repo, &["frr-authz"]);
    live.fixture = None;
    live.topology = repo.join("registries/topology.toml");
    live.rules = repo.join("registries/closure_rules.toml");
    live.cargo.locked = true;
    live.out =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bd0122-{}", std::process::id()));
    let verified = run_with(&live);
    let linked = closure(&verified, "frr-authz");
    assert!(linked.eligible, "{:?}", verified.findings);
    assert!(hits(&verified).is_empty(), "{:?}", verified.findings);
    let mut internal = names(linked, &linked.resolved_packages);
    assert!(!internal.contains("asupersync"));
    internal.retain(|pkg| pkg.starts_with("frr-"));
    eprintln!("BD-0122 linked rail packages {internal:?}");
    assert_eq!(internal, set(&["frr-authz", "frr-core", "frr-claim"]));

    // Plant in the isolated fixture only. Admit the edge in its topology
    // so an unrelated undeclared-edge failure cannot mask a broken layer rule.
    let ws = isolated_workspace("authz-gym", &["frr-core", "frr-authz", "frr-gym"]);
    add_root(
        &ws,
        "[[root]]\nid = \"authz\"\npackage = \"frr-authz\"\ntarget = \"lib\"\nlane = \"open\"\nasupersync = \"none\"\n",
    );
    plant_edge(&ws, "frr-authz", "frr-core");
    let mut sandbox = opts(&ws, &["authz"]);
    sandbox.rules = live.rules;
    let clean = run_with(&sandbox);
    assert_eq!(clean.exit(), deps::EXIT_OK, "{:?}", clean.findings);
    assert!(hits(&clean).is_empty());
    let allowed = closure(&clean, "authz");
    assert!(allowed.eligible);
    assert_eq!(
        names(allowed, &allowed.resolved_packages),
        set(&["frr-authz", "frr-core"])
    );
    plant_edge(&ws, "frr-authz", "frr-gym");
    let report = run_with(&sandbox);
    assert!(closure(&report, "authz").eligible, "{:?}", report.findings);
    assert_eq!(report.exit(), deps::EXIT_VIOLATIONS);
    assert_eq!(hits(&report), set(&["layer/foundation/agent"]));
    let violation = &report.findings[0];
    assert!(
        violation.detail.contains("frr-authz") && violation.detail.contains("frr-gym"),
        "{violation:?}"
    );
}

/// BD-0359. The public types are exercised by frr-plan/tests/brake.rs.
/// Confirm that neither a direct nor an indirect card dependency supplies them.
#[test]
fn types_live_in_frr_assets() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let ws = deps::metadata(
        root,
        &CargoEnv {
            locked: true,
            ..CargoEnv::default()
        },
    )
    .unwrap();
    let assets = &ws.members["frr-assets"];
    let writer = &ws.members["frr-degrade"];
    let reads_assets = |from: &deps::PackageId| {
        ws.declared.iter().any(|e| {
            &e.from == from
                && &e.to == assets
                && e.kind == deps::DependencyKind::Normal
                && e.feature.is_empty()
        })
    };
    assert!(reads_assets(writer), "mechanical card lost its asset store");
    let mut readers = vec!["frr-plan"];
    if ws.members.contains_key("frr-micro") {
        readers.push("frr-micro");
    } else {
        eprintln!("BD-0364 downstream frr-micro is absent from this workspace");
    }
    for name in readers {
        let member = &ws.members[name];
        assert!(
            reads_assets(member),
            "{name} cannot read frr-assets directly"
        );
        let mut pending = vec![member];
        let mut seen = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if seen.insert(id) {
                assert_ne!(id, writer, "{name} unexpectedly requires frr-degrade");
                pending.extend(
                    ws.declared
                        .iter()
                        .filter(|edge| {
                            &edge.from == id && edge.kind == deps::DependencyKind::Normal
                        })
                        .map(|edge| &edge.to),
                );
            }
        }
        eprintln!(
            "{name} reads frr-assets directly. Checked {} packages for an upward card dependency.",
            seen.len()
        );
    }
}
