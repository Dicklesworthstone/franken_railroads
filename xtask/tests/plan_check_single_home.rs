//! BD-0012.1 test 11 (`key::shared_reference_single_home`): `xtask
//! plan-check`'s single-definition check (`plan-check/shared-reference-
//! single-home`, CV-14) over the committed workspace finds each polish-round-4
//! shared reference declared exactly once, in `frr-core/src/key.rs`. Planted
//! in scratch workspaces that carry the committed `key.rs`: a `pub struct
//! InterchangeId(u32)` in a `frr-interchange` crate, a `pub struct
//! GateId(String)` in a `frr-harness` crate, and a home that drops `GateId`
//! from its macro list each fail by the rule name. Declarations inside
//! comments and string literals do not count.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

const RULE: &str = "plan-check/shared-reference-single-home";
const HOME: &str = "crates/frr-core/src/key.rs";

static N: AtomicU64 = AtomicU64::new(0);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// `xtask plan-check --repo <root> [args]`: exit code and JSON lines.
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
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("bad line {l:?}: {e}")))
        .collect();
    (o.status.code(), lines)
}

fn summary(lines: &[Value]) -> &Value {
    lines
        .iter()
        .rfind(|v| v["check"] == "plan-check")
        .expect("summary line")
}

/// One scratch member: `(name, lib.rs, extra files as (path, text))`.
type Member<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

/// A scratch workspace: one library crate per member.
fn workspace(tag: &str, members: &[Member]) -> PathBuf {
    let ws = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "single-home-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    let names: Vec<String> = members
        .iter()
        .map(|(n, ..)| format!("\"crates/{n}\""))
        .collect();
    fs::create_dir_all(&ws).unwrap();
    fs::write(
        ws.join("Cargo.toml"),
        format!(
            "[workspace]\nresolver = \"2\"\nmembers = [{}]\n",
            names.join(", ")
        ),
    )
    .unwrap();
    for (name, lib, extra) in members {
        let dir = ws.join("crates").join(name);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n"),
        )
        .unwrap();
        fs::write(dir.join("src/lib.rs"), lib).unwrap();
        for (rel, text) in *extra {
            fs::write(dir.join(rel), text).unwrap();
        }
    }
    ws
}

/// The single-home violations of one run (and no other rule's).
fn single_home(ws: &Path) -> (Option<i32>, Value, Vec<(String, String)>) {
    let (code, lines) = plan_check(&["--workspace", ws.to_str().unwrap()]);
    let s = summary(&lines).clone();
    let viol: Vec<&Value> = lines.iter().filter(|v| v.get("rule").is_some()).collect();
    assert!(
        viol.iter().all(|v| v["rule"] == RULE),
        "only {RULE} may fire here: {viol:?}"
    );
    let found = viol
        .iter()
        .map(|v| {
            (
                v["subject"].as_str().unwrap().to_string(),
                v["detail"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    (code, s, found)
}

#[test]
fn shared_reference_single_home() {
    // Clean: the committed workspace.
    let (code, lines) = plan_check(&[]);
    let s = summary(&lines);
    eprintln!("committed workspace: {}", s["facts"]["single_home"]);
    assert_eq!(code, Some(0), "{s}");
    assert!(s["rules"].as_array().unwrap().contains(&RULE.into()));
    let facts = &s["facts"]["single_home"];
    assert_eq!(facts["checked"], true);
    assert_eq!(facts["home"], HOME);
    assert_eq!(facts["names"], 21);
    assert_eq!(facts["declared_once_at_home"], 21);
    assert!(!lines.iter().any(|v| v["rule"] == RULE));

    let key = fs::read_to_string(root().join(HOME)).unwrap();
    let core = (
        "frr-core",
        "pub mod key;\n",
        &[("src/key.rs", key.as_str())][..],
    );

    // Control: the committed key.rs beside a crate that only mentions the
    // names in comments and strings.
    let decoy = "// pub struct InterchangeId(u32);\n/* pub struct FirmId(u32); */\npub const A: &str = \"pub struct GateId(String)\";\npub const B: &str = r#\"pub struct FallbackId(String) \"quoted\"\"#;\npub const C: char = '\"';\npub struct InterchangeIdTable;\n";
    let ws = workspace("control", &[core, ("frr-interchange", decoy, &[])]);
    let (code, s, found) = single_home(&ws);
    assert_eq!(found, [], "{s}");
    assert_eq!(code, Some(0));
    assert_eq!(s["facts"]["single_home"]["declared_once_at_home"], 21);

    // Plant: a second InterchangeId in frr-interchange.
    let ws = workspace(
        "interchange",
        &[
            core,
            ("frr-interchange", "pub struct InterchangeId(u32);\n", &[]),
        ],
    );
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "InterchangeId");
    assert!(
        found[0]
            .1
            .contains("declared 2 time(s), 1 in crates/frr-core/src/key.rs")
            && found[0].1.contains("crates/frr-interchange/src/lib.rs:1"),
        "{found:?}"
    );

    // Plant: a second GateId in frr-harness.
    let harness = "//! scratch frr-harness\n\n#[derive(Debug)]\npub struct GateId(String);\n";
    let ws = workspace("harness", &[core, ("frr-harness", harness, &[])]);
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "GateId");
    assert!(
        found[0].1.contains("crates/frr-harness/src/lib.rs:4"),
        "{found:?}"
    );

    // Plant: the home drops GateId from its macro list.
    let dropped = key.replacen("    GateId => valid_gate_id,\n", "", 1);
    assert_ne!(dropped, key);
    let ws = workspace(
        "dropped",
        &[(
            "frr-core",
            "pub mod key;\n",
            &[("src/key.rs", dropped.as_str())],
        )],
    );
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "GateId");
    assert!(found[0].1.contains("declared 0 time(s)"), "{found:?}");
    eprintln!(
        "shared_reference_single_home: committed clean (21/21 at home); control clean; 3 plants fail by {RULE}"
    );
}
