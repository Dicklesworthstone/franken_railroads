//! BD-0003.3 cases 1–13: `cargo xtask check-lifts` over copies of
//! `xtask/fixtures/lifts/clean/`, `cargo xtask registry-check registries`
//! over copies of `xtask/fixtures/registry/clean/` (and, for case 11, of
//! the real `registries/`), and the ledger mode against the reports the
//! pre-bead binary wrote (`xtask/fixtures/registry/ledger_before/`).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::ledger::sha256_hex;
use xtask::{lifts, registry};

static N: AtomicU64 = AtomicU64::new(0);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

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

fn scratch(name: &str, from: &Path) -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("lr-{name}-{}-{n}", std::process::id()));
    copy_dir(from, &d);
    d
}

fn edit(ws: &Path, rel: &str, f: impl FnOnce(String) -> String) {
    let p = ws.join(rel);
    let s = fs::read_to_string(&p).unwrap();
    let t = f(s.clone());
    assert_ne!(s, t, "edit of {rel} changed nothing");
    fs::write(&p, t).unwrap();
}

fn put(ws: &Path, rel: &str, text: &str) {
    let p = ws.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn set(v: &[&'static str]) -> BTreeSet<&'static str> {
    v.iter().copied().collect()
}

// ------------------------------------------------------------- lifts

fn lifts_ws(name: &str) -> PathBuf {
    scratch(name, &root().join("xtask/fixtures/lifts/clean"))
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

const PHILOX: &str = "crates/alpha/src/lifted/philox.rs";

/// Rewrite a row's `local_sha256` to the file's current hash.
fn rehash(ws: &Path, local: &str) {
    let have = format!("sha256:{}", sha256_hex(&fs::read(ws.join(local)).unwrap()));
    let lifts = fs::read_to_string(ws.join("registries/lifts.toml")).unwrap();
    let at = lifts.find(&format!("local_path = \"{local}\"")).unwrap();
    let start = at + lifts[at..].find("local_sha256 = \"").unwrap() + "local_sha256 = \"".len();
    let end = start + lifts[start..].find('"').unwrap();
    let new = format!("{}{have}{}", &lifts[..start], &lifts[end..]);
    fs::write(ws.join("registries/lifts.toml"), new).unwrap();
}

/// Case 1.
#[test]
fn lifts_hash_mismatch() {
    let ws = lifts_ws("hash");
    edit(&ws, PHILOX, |s| s.replace("0xD251_1F53", "0xD251_1F54"));
    let r = lifts_run(&ws);
    assert_eq!(r.rules(), set(&["lifts/hash-mismatch"]));
    assert_eq!(r.violations[0].path, PHILOX);
}

/// Case 2.
#[test]
fn lifts_header_missing() {
    let ws = lifts_ws("header");
    edit(&ws, PHILOX, |s| {
        s[s.find("\n\n").unwrap() + 2..].to_string()
    });
    rehash(&ws, PHILOX);
    let r = lifts_run(&ws);
    assert_eq!(r.rules(), set(&["lifts/header-missing"]));
    assert_eq!(r.violations[0].path, PHILOX);

    // A header that names another commit is not this lift's provenance.
    let ws = lifts_ws("header-commit");
    edit(&ws, PHILOX, |s| {
        s.replacen(&"a".repeat(40), &"c".repeat(40), 1)
    });
    rehash(&ws, PHILOX);
    let r = lifts_run(&ws);
    assert_eq!(r.rules(), set(&["lifts/header-missing"]));
    assert!(
        r.violations[0].detail.contains("upstream-commit"),
        "{:?}",
        r.violations
    );
}

/// Case 3.
#[test]
fn lifts_licence_missing() {
    let ws = lifts_ws("licence");
    edit(&ws, "registries/lifts.toml", |s| {
        s.replacen("licence = \"MIT\"\n", "", 1)
    });
    let r = lifts_run(&ws);
    assert_eq!(r.rules(), set(&["lifts/licence-missing"]));
    assert!(r.violations[0].detail.starts_with("LIFT-FX-1"));
}

/// Case 4.
#[test]
fn lifts_orphan_row() {
    let ws = lifts_ws("orphan");
    edit(&ws, "registries/lifts.toml", |s| {
        let i = s.find("[[lift]]").unwrap();
        let j = i + s[i + 1..].find("[[lift]]").unwrap() + 1;
        let row = s[i..j]
            .replace("LIFT-FX-1", "LIFT-FX-9")
            .replace("lifted/philox.rs", "lifted/gone.rs");
        s + "\n" + &row
    });
    let r = lifts_run(&ws);
    assert_eq!(r.rules(), set(&["lifts/orphan-row"]));
    assert_eq!(r.violations[0].path, "crates/alpha/src/lifted/gone.rs");
}

/// Case 5: a file in a lift directory, and a marked file outside one.
#[test]
fn lifts_unregistered_file() {
    let ws = lifts_ws("unregistered");
    put(
        &ws,
        "crates/beta/src/lifted/extra.rs",
        "pub fn extra() {}\n",
    );
    put(
        &ws,
        "crates/beta/src/sneaky.rs",
        "// frr-lift: LIFT-NONE\npub fn s() {}\n",
    );
    let r = lifts_run(&ws);
    assert_eq!(r.rules(), set(&["lifts/unregistered-file"]));
    let paths: BTreeSet<&str> = r.violations.iter().map(|v| v.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "crates/beta/src/lifted/extra.rs",
            "crates/beta/src/sneaky.rs"
        ]
        .into()
    );
}

// ---------------------------------------------------------- registries

fn reg_ws(name: &str) -> PathBuf {
    scratch(name, &root().join("xtask/fixtures/registry/clean"))
}

fn reg_run(ws: &Path) -> registry::Report {
    let r = registry::run(&registry::Options {
        repo: ws.to_path_buf(),
        target: "registries".into(),
    })
    .unwrap_or_else(|(c, e)| panic!("registry-check exit {c}: {e}"));
    eprintln!("{:#}", r.to_json());
    r
}

/// The real licence registry validates source definitions outside registries/.
/// Adding those sources also activates refusal-artifact parity checks, so copy
/// their committed inputs together with the complete Open-schema scan roots.
/// A planted gate defect must not be mixed with missing-fixture violations.
fn copy_registry_source_inputs(ws: &Path) {
    let map: xtask::lic::LicMap =
        toml::from_str(&fs::read_to_string(ws.join("registries/lic_enforcement.toml")).unwrap())
            .unwrap();
    let sources: BTreeSet<_> = map
        .lic2
        .open_schema
        .into_iter()
        .chain(
            map.rule
                .into_iter()
                .flat_map(|rule| rule.points.into_iter().map(|point| point.file)),
        )
        .chain(
            [
                xtask::refusals::CATALOGUE_GEN_REL,
                xtask::refusals::EXIT_TABLE_REL,
                xtask::refusals::FAMILY_TABLE_REL,
                xtask::refusals::DOC_PAGE_REL,
                xtask::refusals::SURFACES_REL,
                "crates/frr-gen/cards/profile-sl1-v1.toml",
                "fixtures/yard/fx-flat-1.toml",
                "fixtures/shortline/tyc5/fresh-counts.toml",
                "fixtures/shortline/tyc5/stale-batch.toml",
            ]
            .into_iter()
            .map(str::to_owned),
        )
        .collect();
    for rel in sources {
        let from = root().join(&rel);
        let to = ws.join(&rel);
        if from.is_dir() {
            copy_dir(&from, &to);
        } else {
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(&from, &to).unwrap();
        }
    }
}

const REFUSALS: &str = "registries/refusals.toml";

/// Regenerate the fixture's three artifacts from its refusal registry, so a
/// planted registry change shows only its own rule.
fn regenerate(ws: &Path) {
    let doc: toml::Table = fs::read_to_string(ws.join(REFUSALS))
        .unwrap()
        .parse()
        .unwrap();
    let rows: Vec<&toml::Table> = doc["code"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_table())
        .collect();
    let cols: Vec<String> = ["id", "name", "exit"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    put(
        ws,
        "generated/refusals.tsv",
        &registry::render_tsv(&rows, &cols),
    );
    let ids: Vec<&str> = rows.iter().map(|r| r["id"].as_str().unwrap()).collect();
    put(
        ws,
        "docs/generated/refusals.md",
        &ids.iter().map(|i| format!("## {i}\n")).collect::<String>(),
    );
    put(
        ws,
        "src/refusal_dispatch.rs",
        &ids.iter()
            .map(|i| format!("\"{i}\" => Some(1),\n"))
            .collect::<String>(),
    );
}

fn add_code(ws: &Path, id: &str, name: &str) {
    edit(ws, REFUSALS, |s| {
        let at = s.find("\n[[tombstone]]").unwrap();
        format!(
            "{}\n[[code]]\nid = \"{id}\"\nname = \"{name}\"\nexit = 3\nfamily = \"planted\"\n{}",
            &s[..at],
            &s[at..]
        )
    });
}

/// Case 6.
#[test]
fn registry_schema_violation() {
    let ws = reg_ws("schema-row");
    edit(&ws, REFUSALS, |s| s.replacen("family = \"crew\"\n", "", 1));
    let r = reg_run(&ws);
    assert_eq!(r.rules(), set(&["registry/schema"]));
    assert_eq!(r.violations.len(), 1);
    assert_eq!(r.violations[0].path, REFUSALS);
    assert!(
        r.violations[0]
            .detail
            .contains("missing required field `family`"),
        "{:?}",
        r.violations
    );

    let ws = reg_ws("schema-unregistered");
    put(&ws, "registries/stray.toml", "x = 1\n");
    let r = reg_run(&ws);
    assert_eq!(r.rules(), set(&["registry/schema"]));
    assert_eq!(r.violations.len(), 1);
    assert_eq!(r.violations[0].path, "registries/stray.toml");
    assert!(r.violations[0].detail.contains("no registered schema"));
}

/// Case 7.
#[test]
fn registry_duplicate_id() {
    let ws = reg_ws("dup");
    add_code(&ws, "RC-101", "unknown-verb-again");
    regenerate(&ws);
    let r = reg_run(&ws);
    assert_eq!(r.rules(), set(&["registry/duplicate-id"]));
    assert!(
        r.violations[0].detail.contains("id = RC-101"),
        "{:?}",
        r.violations
    );
}

/// Case 8: App. B.6's three tombstones and a fixture-only one, each read
/// from the registry's tombstone table.
#[test]
fn registry_tombstone_reuse() {
    let ws = reg_ws("tomb");
    for (id, name) in [
        ("RC-706", "a"),
        ("RC-521", "b"),
        ("RC-140", "c"),
        ("RC-901", "d"),
    ] {
        add_code(&ws, id, name);
    }
    regenerate(&ws);
    let r = reg_run(&ws);
    assert_eq!(r.rules(), set(&["registry/tombstone-reuse"]));
    let hit: BTreeSet<String> = r
        .violations
        .iter()
        .map(|v| v.detail.split_whitespace().nth(2).unwrap().to_string())
        .collect();
    assert_eq!(
        hit,
        ["RC-140", "RC-521", "RC-706", "RC-901"]
            .iter()
            .map(|s| s.to_string())
            .collect()
    );
    assert!(
        r.violations
            .iter()
            .any(|v| v.detail.contains("RC-706") && v.detail.contains("retired to RC-720"))
    );
}

/// Case 9.
#[test]
fn registry_coverage_missing_doc() {
    let ws = reg_ws("coverage");
    edit(&ws, "docs/generated/refusals.md", |s| {
        s.replacen("## RC-402 actor-safety\n", "", 1)
    });
    edit(&ws, "src/refusal_dispatch.rs", |s| {
        s.replacen(
            "        _ => None,",
            "        \"RC-999\" => Some(9),\n        _ => None,",
            1,
        )
    });
    let r = reg_run(&ws);
    assert_eq!(r.rules(), set(&["registry/coverage"]));
    let d: Vec<(&str, &str)> = r
        .violations
        .iter()
        .map(|v| (v.path.as_str(), v.detail.as_str()))
        .collect();
    assert_eq!(d.len(), 2, "{d:?}");
    assert!(
        d.iter()
            .any(|(p, x)| *p == "docs/generated/refusals.md" && x.starts_with("RC-402"))
    );
    assert!(
        d.iter()
            .any(|(p, x)| *p == "src/refusal_dispatch.rs" && x.contains("RC-999"))
    );
}

/// Case 10.
#[test]
fn registry_parity_mismatch() {
    let ws = reg_ws("parity");
    edit(&ws, "generated/refusals.tsv", |s| {
        s.replacen("RC-720\tcrew-deadline\t7", "RC-720\tcrew-deadline\t8", 1)
    });
    let r = reg_run(&ws);
    assert_eq!(r.rules(), set(&["registry/parity"]));
    assert!(
        r.violations[0].detail.contains("line 5"),
        "{:?}",
        r.violations
    );
}

/// Case 11: the real schema list over a copy of the real registries/, with
/// one malformed gate key file planted.
#[test]
fn registry_w0_files_checked() {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let ws =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("lr-w0-{}-{n}", std::process::id()));
    copy_dir(&root().join("registries"), &ws.join("registries"));
    copy_registry_source_inputs(&ws);
    let clean = reg_run(&ws);
    assert_eq!(clean.exit(), registry::EXIT_OK, "{:?}", clean.violations);
    put(
        &ws,
        "registries/gate_keys/GATE-HARN-1.toml",
        "gate = \"GATE-HARN-1\"\nowner_row = \"\"\n",
    );
    let r = reg_run(&ws);
    assert_eq!(r.rules(), set(&["registry/schema"]));
    assert!(
        r.violations
            .iter()
            .all(|v| v.path == "registries/gate_keys/GATE-HARN-1.toml"),
        "{:?}",
        r.violations
    );
    let inv = &r.files["registries/archive/week0_inventory.toml"];
    assert_eq!(inv.0, "week0-inventory");
    assert!(inv.1 > 6000, "{inv:?}");

    // A valid solver feature list passed above. A scalar must still fail
    // registry-check, independently of check-deps' own deserializer.
    let rules = "registries/closure_rules.toml";
    edit(&ws, rules, |s| {
        s.lines()
            .map(|line| {
                if line.starts_with("solver_features = ") {
                    r#"solver_features = "solve""#
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    });
    let bad = reg_run(&ws);
    assert!(
        bad.violations
            .iter()
            .any(|v| v.path == rules && v.detail.contains("solver_features")),
        "{:?}",
        bad.violations
    );
}

/// Case 12: `registry-check docs/delivery` writes the bytes the pre-bead
/// binary wrote on the same clean and planted ledgers.
#[test]
fn ledger_mode_untouched() {
    let before = root().join("xtask/fixtures/registry/ledger_before");
    for (name, exit) in [("clean", 0), ("planted", 3)] {
        let d = scratch(name, &root().join("xtask/fixtures/ledger/clean"));
        copy_dir(
            &root().join("docs/delivery/_template"),
            &d.join("docs/delivery/_template"),
        );
        if name == "planted" {
            let r = d.join("docs/delivery/receipts/BD-0005");
            fs::copy(
                r.join("2026-11-30-unit_tests.json"),
                r.join("2026-12-01-unit_tests.json"),
            )
            .unwrap();
        }
        let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["registry-check", "docs/delivery", "--repo"])
            .arg(&d)
            .arg("--out")
            .arg(d.join("report.json"))
            .output()
            .unwrap();
        assert_eq!(
            o.status.code(),
            Some(exit),
            "{name}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(
            fs::read_to_string(d.join("report.json")).unwrap(),
            fs::read_to_string(before.join(format!("{name}.report.json"))).unwrap(),
            "{name}: report.json changed"
        );
        assert_eq!(
            o.stdout,
            fs::read(before.join(format!("{name}.stdout"))).unwrap(),
            "{name}: stdout changed"
        );
    }
}

/// Registration accepts the exact field types the dependency checker reads.
/// Keep schema errors distinct from well-typed but invalid rule semantics.
#[test]
fn closure_rule_schema_and_homes() {
    use xtask::deps;
    let path = root().join("registries/closure_rules.toml");
    let rules = deps::load_rules(&path).unwrap();
    assert!(deps::rules(&rules).is_ok());
    for bad in [
        "frr-core::service",
        "frr-yard::service",
        "service",
        "frr-core::",
    ] {
        let mut invalid = rules.clone();
        invalid
            .layer
            .iter_mut()
            .find(|l| l.name == "foundation")
            .unwrap()
            .modules
            .push(bad.into());
        assert!(
            matches!(deps::rules(&invalid), Err(msg) if msg.contains("module") && msg.contains(bad))
        );
    }
    let mut invalid = rules.clone();
    let purity = invalid
        .rule
        .iter_mut()
        .find(|r| r.kind == "kernel-closure")
        .unwrap();
    purity.solver_features.retain(|f| f != "suite-solvers");
    assert!(matches!(deps::rules(&invalid), Err(msg) if msg.contains("missing protected root")));
    let mut invalid = rules;
    invalid
        .rule
        .iter_mut()
        .find(|r| r.name == "ban/core-domain")
        .unwrap()
        .solver_features
        .push("solve".into());
    assert!(
        matches!(deps::rules(&invalid), Err(msg) if msg.contains("solver_features requires kernel-closure"))
    );
    eprintln!(
        "duplicate, misplaced and malformed module homes and invalid solver feature rules refused"
    );
}

/// Case 13.
#[test]
fn lifts_registry_clean_control() {
    let r = lifts_run(&lifts_ws("clean"));
    assert_eq!((r.exit(), r.rows, r.lifted_files), (lifts::EXIT_OK, 2, 2));
    let r = reg_run(&reg_ws("clean"));
    assert_eq!(r.exit(), registry::EXIT_OK);
    assert_eq!(
        r.files.keys().map(String::as_str).collect::<Vec<_>>(),
        [
            "registries/gate_keys/GATE-HARN-1.toml",
            "registries/kinds.toml",
            "registries/refusals.toml"
        ]
    );
    for (args, check) in [
        (
            vec!["check-lifts", "--repo", "xtask/fixtures/lifts/clean"],
            "check-lifts",
        ),
        (
            vec![
                "registry-check",
                "registries",
                "--repo",
                "xtask/fixtures/registry/clean",
            ],
            "registries",
        ),
    ] {
        let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(root())
            .args(&args)
            .output()
            .unwrap();
        assert_eq!(
            o.status.code(),
            Some(0),
            "{args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(
            (v["check"].as_str(), v["exit"].as_u64()),
            (Some(check), Some(0))
        );
    }
}
