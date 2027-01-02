//! BD-0034 cases 7–9 and 12. Test the same checked scope and files that
//! the sandbox uses. DNS and network namespace checks run only in e2e.
#![cfg(unix)]

use frr_cli::{
    rebuild::{Fault, rebuild},
    registry,
};
use frr_verbs::grammar::Input;
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

fn store() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "src-{}-{}",
            std::process::id(),
            std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos()
        ));
        let stage = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../e2e/lib/fetch_split.py");
        let status = Command::new("python3")
            .arg("-IB")
            .arg(stage)
            .arg("stage")
            .arg(&path)
            .status()
            .unwrap();
        assert!(status.success());
        path
    })
}

fn run(path: &Path, scope: &str, region: Option<&str>) -> Result<Value, Fault> {
    let entry = registry().lookup("src.interpret").unwrap();
    let mut args = vec![
        (3, "--rebuild", None),
        (4, "--offline", None),
        (5, "--scope", Some(scope)),
    ];
    if region.is_some() {
        args.push((7, "--region", region))
    }
    let input = Input::parse(entry, [], args).unwrap();
    rebuild(&input, path).unwrap()
}

#[test]
fn checked_scope_requires_an_exact_region_and_an_offline_request() {
    let root = store();
    for (name, region) in [
        ("unknown", None),
        ("golden", Some("IA")),
        ("roadbed-s1", None),
        ("roadbed-s1", Some("US")),
    ] {
        assert_eq!(run(root, name, region), Err(Fault::Usage));
    }
    let entry = registry().lookup("src.interpret").unwrap();
    for flags in [
        vec![(3, "--rebuild", None)],
        vec![(3, "--offline", None)],
        vec![
            (3, "--offline", None),
            (4, "--rebuild", None),
            (5, "--scope", Some("golden")),
            (7, "--snapshot", Some("other")),
        ],
    ] {
        let input = Input::parse(entry, [], flags).unwrap();
        assert_eq!(rebuild(&input, root), Some(Err(Fault::Usage)));
    }
    let draft = Input::parse(entry, [], [(3, "--offline", Some("request"))]).unwrap();
    assert!(rebuild(&draft, root).is_none());
    println!("Exact scope, region and switches, no partial rebuild or second selector");
}

#[test]
fn rebuilt_artifacts_are_measured_and_unadmitted() {
    let golden = run(store(), "golden", None).unwrap();
    let items = golden["artifacts"].as_array().unwrap();
    assert_eq!(items.len(), 23);
    assert_eq!(golden["snapshot_set"].as_array().unwrap().len(), 23);
    assert_eq!(golden["admitted"], false);
    for row in items {
        assert_eq!(row["equal"], true);
        assert_eq!(row["expected"], row["digest"]);
        assert!(row["detail"]["interpretation_id"].is_string());
    }
    assert_eq!(
        items
            .iter()
            .filter(|r| r["detail"]["synthetic"] == true)
            .count(),
        2
    );
    assert_eq!(
        items
            .iter()
            .filter(|r| r["detail"]["quarantined_test_only"] == true)
            .count(),
        1
    );
    let ia = run(store(), "roadbed-s1", Some("IA")).unwrap();
    let carrier = &ia["artifacts"][0];
    assert_eq!(ia["snapshot_set"].as_array().unwrap().len(), 2);
    assert_eq!(ia["region"], "IA");
    assert_eq!(ia["admitted"], false);
    assert_eq!(carrier["digest"], carrier["expected"]);
    assert_eq!(carrier["detail"]["links"], 4042);
    assert_eq!(carrier["detail"]["covered_mm"], json!(8_321_359_325u64));
    assert!(carrier["detail"]["coherence"].is_null());
    assert_ne!(ia["snapshot_digest"], golden["snapshot_digest"]);
    assert_eq!(
        run(&store().join("absent"), "golden", None),
        Err(Fault::Input)
    );
    println!(
        "23 table pins, S1 {} and two distinct snapshot sets",
        carrier["digest"]
    );
}

fn cab(cwd: &Path, args: &[&str]) -> (i32, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_frr"))
        .args(["--robot", "src", "interpret"])
        .args(args)
        .current_dir(cwd)
        // A missing store in cwd cannot be filled by following the
        // environment or reading input bytes embedded for ordinary parses.
        .env("FRR_REBUILD_ROOT", store())
        .env("E2E_REPO", concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    eprint!("{stderr}");
    assert_eq!(stdout.lines().count(), 1);
    for hidden in ["www.stb.gov", "url-cache", "r1.xlsx", "store/open/raw"] {
        assert!(!stdout.contains(hidden) && !stderr.contains(hidden));
    }
    let reply: Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(reply["reality"], "no-claim");
    assert_eq!(reply["data_digest"], frr_cli::data_digest(&reply["data"]));
    (out.status.code().unwrap(), reply)
}

#[test]
fn cab_rebuilds_only_complete_offline_scopes_in_the_staged_store() {
    let golden = ["--rebuild", "--offline", "--scope", "golden"];
    let iowa = [
        "--rebuild",
        "--offline",
        "--scope",
        "roadbed-s1",
        "--region",
        "IA",
    ];
    let (exit, answer) = cab(store(), &golden);
    assert_eq!(exit, 0);
    assert_eq!(answer["event"], "frr.src.interpret/1");
    assert_eq!(answer["data"], run(store(), "golden", None).unwrap());
    let ia = run(store(), "roadbed-s1", Some("IA")).unwrap();
    for root in [
        store().to_owned(),
        store().join("refusal.live_fetch"),
        store().join("refusal.second_registry"),
    ] {
        // Even the two redirected stores must contain all unaffected
        // inputs. In particular both can rebuild the complete Iowa carrier.
        let (exit, answer) = cab(&root, &iowa);
        assert_eq!(exit, 0, "{root:?}");
        assert_eq!(answer["data"], ia);
    }
    for name in ["refusal.live_fetch", "refusal.second_registry", "store"] {
        let (exit, blocked) = cab(&store().join(name), &golden);
        assert_ne!(exit, 0);
        assert!(blocked["refusal"].is_object());
        assert!(blocked["data"].get("artifacts").is_none());
    }
    for args in [
        &["--rebuild"][..],
        &["--offline", "--scope", "golden"],
        &["--rebuild", "--offline", "--scope", "roadbed-s1"],
        &[
            "--rebuild",
            "--offline",
            "--scope",
            "golden",
            "--region",
            "IA",
        ],
    ] {
        let (exit, usage) = cab(store(), args);
        assert_eq!(exit, 2, "{args:?}");
        assert_eq!(usage["event"], "frr.usage/1");
    }
    eprintln!(
        "Cab reconstructed both pinned scopes from cwd and refused partial inputs and redirected stores"
    );
}

#[test]
fn rebuild_catches_live_fetch() {
    let result = run(&store().join("refusal.live_fetch"), "golden", None);
    assert_eq!(result, Err(Fault::LiveFetch));
    println!("A live HTTPS redirect failed before any network access");
}

#[test]
fn rebuild_catches_second_registry() {
    let path = store().join("refusal.second_registry");
    let bytes = std::fs::read(path.join("url-cache/www.stb.gov/r1.xlsx")).unwrap();
    assert_eq!(
        bytes,
        include_bytes!("../../../fixtures/ingest/SRC-US-032/1.0/input.xlsx").as_slice()
    );
    assert_eq!(run(&path, "golden", None), Err(Fault::SecondRegistry));
    println!("An alternate URL cache with byte-identical data was refused");
}
