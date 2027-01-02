//! The Open profile never accepts a grant via a lane flag or a store path.
use serde_json::Value;
#[cfg(feature = "firewall-fixture")]
use std::fs;
use std::{path::Path, process::Command};

fn run(root: &Path, ceiling: &str, mode: &str) -> (Option<i32>, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_frr"))
        .current_dir(root)
        .env("FRR_SA_FIXTURE_ROOT", root)
        .args([
            "--robot",
            "net",
            "project",
            "--release",
            "fixture:lic2-meso-v1",
            "--level",
            "meso",
            "--lane-ceiling",
            ceiling,
            "--mode",
            mode,
        ])
        .output()
        .unwrap();
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    let env: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(env["event"], "frr.net.project/1", "{env}");
    assert_eq!(env["data_digest"], frr_cli::data_digest(&env["data"]));
    (out.status.code(), env)
}
#[cfg(not(feature = "firewall-fixture"))]
#[test]
fn ordinary_cab_has_no_fixture_release() {
    let (exit, env) = run(Path::new(env!("CARGO_TARGET_TMPDIR")), "open", "record");
    assert_eq!(exit, Some(0));
    assert_eq!(env["data"]["served"], false);
    assert!(env["artifact_digest"].is_null());
    eprintln!("default build has no licence fixture");
}

#[cfg(feature = "firewall-fixture")]
#[test]
fn open_root_ignores_unreadable_store_and_rejects_elevation() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("open-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let (exit, absent) = run(&root, "open", "record");
    assert_eq!(exit, Some(0), "{absent}");
    let file = root.join("store/sharealike/odbl.fsqlite");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, b"poison, not a readable database").unwrap();
    let (exit, present) = run(&root, "open", "record");
    assert_eq!(exit, Some(0));
    assert_eq!(present, absent);
    assert_eq!(fs::read(&file).unwrap(), b"poison, not a readable database");
    let data = &absent["data"];
    assert_eq!(data["admitted"], false);
    assert_eq!(data["links"], 4);
    assert_eq!(data["anchors"], 5);
    assert_eq!(absent["reality"], "no-claim");
    assert_eq!(absent["read_scope"], "record");
    let receipt = &data["projection_receipt"];
    assert_eq!(receipt["share_alike"], false);
    assert_eq!(receipt["publishable_open"], true);
    assert_eq!(absent["artifact_digest"], receipt["merkle_root"]);
    assert_ne!(
        absent["artifact_digest"],
        format!("blake3:{}", frr_cli::data_digest(data))
    );
    assert_eq!(receipt["merkle_root"].as_str().unwrap().len(), 71);
    for (lane, mode, code) in [
        ("share-alike", "record", "RC-302"),
        ("open", "narn-parity", "RC-620"),
    ] {
        let (exit, err) = run(&root, lane, mode);
        assert_ne!(exit, Some(0), "{err}");
        assert_ne!(exit, Some(1));
        assert_eq!(err["refusal"]["code"], code, "{err}");
        assert!(err["artifact_digest"].is_null());
    }
    eprintln!("identical four-link Open projection before and after store corruption: {receipt}");
}
