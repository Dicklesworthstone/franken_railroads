use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use xtask::deps::{PackageId, PackageInfo, Workspace, check_draw_key};

fn generator(root: &Path) -> Workspace {
    let id = PackageId("frr-gen".into());
    Workspace {
        root: root.into(),
        members: [("frr-gen".into(), id.clone())].into(),
        packages: [(
            id,
            PackageInfo {
                name: "frr-gen".into(),
                version: "0.1.0".into(),
                source: "path:crates/frr-gen".into(),
            },
        )]
        .into(),
        ..Workspace::default()
    }
}

#[test]
fn cargo_override_cannot_replace_the_dependency_graph_producer() {
    let ws = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/check-deps/clean");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("draw-key-graph-{}", std::process::id()));
    let run = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .env("CARGO", out.join("nonexistent-cargo"))
        .arg("check-deps")
        .arg("--workspace")
        .arg(&ws)
        .arg("--topology")
        .arg(ws.join("topology.toml"))
        .arg("--rules")
        .arg(ws.join("closure_rules.toml"))
        .args(["--locked", "--root", "kernel", "--out"])
        .arg(&out)
        .output()
        .unwrap();
    eprintln!(
        "check-deps with a planted CARGO override: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
    let report: serde_json::Value =
        serde_json::from_slice(&fs::read(out.join("report.json")).unwrap()).unwrap();
    assert_eq!(report["closures"].as_array().unwrap().len(), 1);
    assert_eq!(report["violations"], 0);
    assert!(
        report["rules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|rule| rule == "gen/shared-draw-key")
    );
}

#[test]
fn drawkey_shared_type() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let live = check_draw_key(&generator(repo));
    assert!(live.is_empty(), "{live:?}");
    let root =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("draw-key-{}", std::process::id()));
    let dir = root.join("crates/frr-gen/src");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("lib.rs"),
        r##"pub use frr_core::rng::DrawKey;
// struct DrawKey;
const TEXT:&str=r#"struct DrawAddress;"#;
fn key(k:DrawKey)->DrawKey {k}
"##,
    )
    .unwrap();
    let w = generator(&root);
    assert!(check_draw_key(&w).is_empty());
    fs::write(dir.join("local.rs"),"struct DrawKey;\nstruct r#DrawAddress;\nstruct Local { stream:u32, ordinal:u64, world:u64, entity:u64 }").unwrap();
    let hits = check_draw_key(&w);
    eprintln!("expected three planted local declarations, got {hits:?}");
    assert_eq!(hits.len(), 3);
    for (i, h) in hits.iter().enumerate() {
        assert_eq!(h.rule.0, "gen/shared-draw-key");
        assert!(h.detail.contains(&format!("local.rs:{}:", i + 1)));
    }
}
