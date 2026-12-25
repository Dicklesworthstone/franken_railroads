//! BD-0058. Real Cargo graphs and compiler diagnostics. All planted crates
//! are local, built offline and never linked into the shipped workspace.
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
use xtask::{
    deps::{self, RootSpec},
    kernel_closure as purity,
};

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn write(root: &Path, rel: &str, body: &str) {
    let file = root.join(rel);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, body).unwrap();
}

/// Keep the benchmark's legitimate sibling runtime in *every* control.
/// The same package reached through the kernel is forbidden.
fn planted(leaf: &str, body: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "kernel-closure-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    write(
        &dir,
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    let kernel = include_str!("../../crates/frr-kernel/src/lib.rs");
    let attrs = kernel.split_once("pub mod ").unwrap().0;
    let declarations = format!("{attrs}\n{body}\n");
    for (name, extra) in [
        (
            "frr-bench",
            r#"
[dependencies]
frr-kernel = { path = "../frr-kernel" }
asupersync = { path = "../asupersync" }
[features]
leak = ["frr-kernel/leak"]
"#,
        ),
        (
            "frr-kernel",
            r#"
[package.metadata.frr]
determinism = "D0"
[dependencies]
leaf = { path = "../leaf" }
[features]
leak = ["leaf/leak"]
"#,
        ),
        ("leaf", leaf),
        ("asupersync", ""),
        ("rand", ""),
        ("frr-plan-solve", ""),
        ("fsci-opt", ""),
    ] {
        let manifest = format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{extra}"
        );
        write(&dir, &format!("crates/{name}/Cargo.toml"), &manifest);
        let source = if name == "frr-kernel" {
            &declarations[..]
        } else {
            "pub struct Local;"
        };
        write(&dir, &format!("crates/{name}/src/lib.rs"), source);
    }
    write(
        &dir,
        "crates/frr-kernel/clippy.toml",
        include_str!("../../crates/frr-kernel/clippy.toml"),
    );
    let lock = Command::new("cargo")
        .current_dir(&dir)
        .args(["generate-lockfile", "--offline"])
        .output()
        .unwrap();
    assert!(
        lock.status.success(),
        "fixture lock: {}",
        String::from_utf8_lossy(&lock.stderr)
    );
    dir
}

fn root(feature: bool) -> RootSpec {
    RootSpec {
        id: if feature { "spike-feature" } else { "spike" }.into(),
        package: "frr-bench".into(),
        target: "lib".into(),
        features: if feature { vec!["leak".into()] } else { vec![] },
        profile: "dev".into(),
        lane: "open".into(),
        asupersync: "0.1.0".into(),
        test: false,
    }
}

const CLEAN: &str = "[features]\nleak = []\n";

#[test]
fn closure_clean_all_features() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(repo())
        .args(["check-kernel-closure", "--locked"])
        .output()
        .unwrap();
    eprintln!(
        "native closure: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(output.status.success(), "{:?}", report["details"]);
    assert_eq!(report["violations"], 0);
    assert!(report["details"].as_array().unwrap().is_empty());
    assert!(report["sources"].as_u64().unwrap() > 2);
    let rows = report["selections"].as_array().unwrap();
    let expected = deps::load_topology(&repo().join("registries/topology.toml"))
        .unwrap()
        .root
        .into_iter()
        .filter(|r| !r.test)
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), expected.len());
    let mut covered = BTreeSet::new();
    for (selection, row) in expected.iter().zip(rows) {
        assert_eq!(row["root"], serde_json::to_value(selection).unwrap());
        let digest = row["closure_sha256"]
            .as_str()
            .unwrap()
            .strip_prefix("sha256:")
            .unwrap();
        assert!(digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit()));
        let packages = row["packages"].as_array().unwrap();
        if !packages.is_empty() {
            covered.insert(selection.package.as_str());
            assert!(
                packages
                    .iter()
                    .any(|p| p.as_str().unwrap().starts_with("frr-core v"))
            );
            assert!(row["edges"].as_u64().unwrap() > 0);
        }
        eprintln!(
            "{} {:?}, {} kernel packages, sha256:{digest}",
            selection.id,
            selection.features,
            packages.len()
        );
    }
    assert!(
        covered.contains("frr-kernel") && covered.contains("frr-bench"),
        "{covered:?}"
    );
}

#[test]
fn planted_rand_dep_fails() {
    let ws = planted(
        &format!(
            r#"{CLEAN}
[dependencies]
draws = {{ package = "rand", path = "../rand" }}
"#
        ),
        "",
    );
    let (_, hits) = purity::selection(&ws, &root(false)).unwrap();
    eprintln!("renamed transitive randomness {hits:?}");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].rule, "kernel/random");
    assert_eq!(hits[0].detail, "frr-kernel -> leaf -> rand");
}

#[test]
fn planted_asupersync_dev_feature_fails() {
    let ws = planted(
        r#"
[features]
leak = ["dep:hidden"]
[target.'cfg(target_os = "none")'.dependencies]
hidden = { package = "asupersync", path = "../asupersync", optional = true }
"#,
        "",
    );
    let (base, clean) = purity::selection(&ws, &root(false)).unwrap();
    assert!(
        clean.is_empty(),
        "a runtime outside the kernel is permitted: {clean:?}"
    );
    let (with_feature, hits) = purity::selection(&ws, &root(true)).unwrap();
    eprintln!("foreign-target edge activated by application feature {hits:?}");
    assert_eq!(
        hits.len(),
        1,
        "the closure walk skipped a target-specific dependency"
    );
    assert_eq!(hits[0].rule, "kernel/runtime");
    assert_eq!(hits[0].detail, "frr-kernel -> leaf -> asupersync");
    assert_ne!(base.closure_sha256, with_feature.closure_sha256);
}

// Every fixture intentionally has the same package names and versions.
// In a shared Cargo target a dependency from a previous plant can otherwise
// satisfy the next build, even though its leaf source has changed.
fn isolated_command(ws: &Path, check: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
    command
        .current_dir(ws)
        .args([check, "--locked"])
        .env("CARGO_TARGET_DIR", ws.join("target"))
        .env("CARGO_BUILD_BUILD_DIR", ws.join("build"));
    command
}

fn fixture_report(ws: &Path) -> serde_json::Value {
    let out = isolated_command(ws, "check-kernel-closure")
        .output()
        .unwrap();
    eprintln!("{}", String::from_utf8_lossy(&out.stderr));
    assert!(
        matches!(out.status.code(), Some(0 | 3)),
        "checker failed: {}",
        out.status
    );
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let findings = report["details"].as_array().unwrap();
    assert_eq!(report["violations"], findings.len());
    assert_eq!(out.status.success(), findings.is_empty());
    report
}

fn diagnostics(body: &str) -> BTreeSet<String> {
    let ws = planted(CLEAN, body);
    spike_workspace(&ws, "struct State(u64);");
    let report = fixture_report(&ws);
    let hits = report["details"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["rule"].as_str().unwrap().to_owned())
        .collect();
    eprintln!("Clippy on {body}: {hits:?}");
    hits
}

#[test]
fn planted_hashmap_iteration_fails_clippy() {
    let handler = |kind: &str, iter: &str| {
        format!(
            "pub fn handler(items: std::collections::{kind}) -> u64 {{
            let mut state = 0u64;
            for byte in {iter} {{ state = state.rotate_left(11) ^ u64::from(byte); }}
            state
        }}"
        )
    };
    assert!(diagnostics(&handler("BTreeMap<u8, u8>", "items.into_keys()")).is_empty());
    for (name, iter) in [
        ("HashMap<u8, u8>", "items.into_keys()"),
        ("HashSet<u8>", "items"),
    ] {
        let got = diagnostics(&handler(name, iter));
        assert!(
            got.contains("clippy::disallowed_types"),
            "missing {name} iteration denial"
        );
    }
}

#[test]
fn planted_std_time_fails() {
    for clock in ["Instant", "SystemTime"] {
        let source =
            format!("use std::time::{clock} as Clock; pub fn now() -> Clock {{ Clock::now() }}");
        assert!(
            diagnostics(&source).contains("clippy::disallowed_types"),
            "accepted {clock}"
        );
    }
}

#[test]
fn planted_float_state_field_fails() {
    assert!(
        purity::float_state("struct World { bits: Vec<u64> } // f64")
            .unwrap()
            .is_empty()
    );
    let direct = purity::float_state("struct World { elapsed: f64 }").unwrap();
    assert_eq!(direct, ["elapsed"]);
    let nested = purity::float_state(
        "struct World { cars: Vec<Car> } struct Car { position: Option<Vec<f64>> }",
    )
    .unwrap();
    eprintln!("inspected nested world, vehicle and generic arguments: {nested:?}");
    assert_eq!(nested, ["position"], "nested state escaped the float scan");
    assert_eq!(
        purity::float_state("type Sample = Vec<f32>; enum Cell { Some(Sample) }").unwrap(),
        ["Sample"]
    );
    assert_eq!(
        purity::float_state("use std::primitive::f64 as Rate; struct Car(Rate);").unwrap(),
        ["Rate"]
    );
    assert_eq!(
        purity::float_state("impl Time for Car { type Tick = f32; }").unwrap(),
        ["Tick"]
    );
}

#[test]
fn planted_f64_exp_fails() {
    for expr in ["x.exp()", "f64::exp(x)", "x.atan2(x)"] {
        let source = format!("pub fn step(x: f64) -> f64 {{ {expr} }}");
        assert!(
            diagnostics(&source).contains("clippy::disallowed_methods"),
            "accepted {expr}"
        );
    }
    assert!(
        diagnostics("pub fn step(x: f32) -> f32 { x + x }").contains("clippy::float_arithmetic")
    );
}

#[test]
fn planted_solver_dep_fails() {
    for solver in ["frr-plan-solve", "fsci-opt"] {
        let ws = planted(
            &format!("{CLEAN}\n[dependencies]\n{solver} = {{ path = \"../{solver}\" }}\n"),
            "",
        );
        let (_, hits) = purity::selection(&ws, &root(false)).unwrap();
        eprintln!("solver boundary: {hits:?}");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].rule, "kernel/solver");
        assert_eq!(hits[0].detail, format!("frr-kernel -> leaf -> {solver}"));
    }
}

fn spike_workspace(ws: &Path, handler: &str) {
    write(
        ws,
        "registries/topology.toml",
        r#"
[[root]]
id = "kernel"
package = "frr-kernel"
target = "lib"
lane = "open"
[[root]]
id = "spike"
package = "frr-bench"
target = "lib"
lane = "open"
"#,
    );
    write(
        ws,
        "crates/frr-bench/src/workloads/mod.rs",
        "pub struct Day(u64);",
    );
    write(ws, "crates/frr-bench/src/workloads/variants.rs", handler);
}

#[test]
fn transitive_clock_fails_both_checks() {
    let ws = planted(CLEAN, "pub fn step() { leaf::observe(); }");
    write(
        &ws,
        "crates/leaf/src/lib.rs",
        "pub fn observe() { let _ = std::time::Instant::now(); }",
    );
    write(
        &ws,
        "registries/determinism.toml",
        r#"
[strict]
crates = ["frr-kernel"]
[t2]
crates = []
"#,
    );
    spike_workspace(&ws, "struct State(u64);");
    for check in ["check-kernel-closure", "check-det"] {
        let mut command = isolated_command(&ws, check);
        if check == "check-det" {
            // A runtime CARGO value cannot replace the worker's graph producer.
            command.env("CARGO", ws.join("nonexistent-cargo"));
        } else {
            command.args(["--out", "closure.json"]);
        }
        let output = command.output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        eprintln!(
            "{check} transitive clock: {stdout}, {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.status.code(), Some(3));
        assert!(stdout.contains("det/ambient-time") && stdout.contains("crates/leaf/src/lib.rs"));
        if check == "check-kernel-closure" {
            assert_eq!(fs::read_to_string(ws.join("closure.json")).unwrap(), stdout);
            let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
            assert_eq!(
                report["violations"], 1,
                "clock alone disqualifies the spike"
            );
            assert_eq!(report["details"][0]["rule"], "det/ambient-time");
        }
    }
}

#[test]
fn workload_handler_cannot_reintroduce_hash_order() {
    let ws = planted(CLEAN, "");
    spike_workspace(
        &ws,
        r#"
struct State(u64);
impl State {
    fn apply(&mut self, values: &std::collections::HashSet<u64>) {
        for x in values {
            self.0 = self.0.rotate_left(1) ^ *x;
        }
    }
}
"#,
    );
    let report = fixture_report(&ws);
    eprintln!("workload hash-order result: {}", report["details"]);
    assert_eq!(report["violations"], 1);
    assert_eq!(report["details"][0]["rule"], "det/output-order");
    assert_eq!(
        report["details"][0]["source"],
        "crates/frr-bench/src/workloads/variants.rs"
    );
}
