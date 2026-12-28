//! BD-0025.3 tests 7, 9 and 10: the LIC-2 Open-schema check, the LIC-1…LIC-11 enforcement map,
//! and frr-claim reading the lane types without frr-src.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::lic::{LIC_IDS, check_map, scan_lic2, scan_schema};

const MAP: &str = "registries/lic_enforcement.toml";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn committed() -> String {
    fs::read_to_string(root().join(MAP)).expect("read the enforcement map")
}

fn restricted() -> BTreeSet<String> {
    ["PartnerId", "PrivateScope"].map(String::from).into()
}

fn rules(findings: &[(&str, String)]) -> Vec<String> {
    findings.iter().map(|(r, d)| format!("{r}: {d}")).collect()
}

#[test]
fn lic2_one_way_refs() {
    // The committed tree passes, and the scan is not vacuous: it sees the one reviewed exception.
    let f = check_map(&root(), &committed());
    assert!(f.is_empty(), "committed map: {:#?}", rules(&f));
    let identity =
        fs::read_to_string(root().join("crates/frr-net-schema/src/identity.rs")).unwrap();
    let seen = scan_lic2("identity.rs", &identity, &restricted());
    assert_eq!(
        seen.iter()
            .map(|f| (f.item.as_str(), f.ty.as_str()))
            .collect::<Vec<_>>(),
        [("BirthEvidence", "PrivateScope")]
    );
    // A planted Open schema with a Private ID field fails, in a struct, an enum variant and a
    // tuple struct; comments, strings, function signatures and test code do not count.
    let planted = r#"
        use frr_core::lane::{PartnerId, PrivateScope};
        /// Mentions PartnerId in a doc comment only.
        pub struct Clean { pub link: u64, pub note: u32 }
        pub struct OpenRow { pub link: u64, pub partner: Option<PartnerId> }
        pub enum OpenEvent { Seen { scope: Vec<PrivateScope> }, Gone }
        pub struct Wrapped(pub PartnerId);
        pub fn takes(_p: PartnerId) {}
        const S: &str = "PrivateScope";
        #[cfg(test)]
        mod tests { struct Fixture { p: super::PartnerId } }
    "#;
    let got: Vec<(String, String)> = scan_lic2("planted.rs", planted, &restricted())
        .into_iter()
        .map(|f| (f.item, f.ty))
        .collect();
    assert_eq!(
        got,
        [
            ("OpenEvent".to_string(), "PrivateScope".to_string()),
            ("OpenRow".to_string(), "PartnerId".to_string()),
            ("Wrapped".to_string(), "PartnerId".to_string()),
        ]
    );
    // Dropping the reviewed allow row turns the real exception into a violation.
    let text = committed();
    let start = text.find("[[lic2.allow]]").unwrap();
    let end = start + text[start..].find("\n\n").unwrap();
    let f = check_map(&root(), &format!("{}{}", &text[..start], &text[end..]));
    assert_eq!(f.len(), 1, "{:#?}", rules(&f));
    assert_eq!(f[0].0, "lic2_open_schema");
    assert!(f[0].1.contains("identity.rs") && f[0].1.contains("BirthEvidence"));
    // An allow row that matches nothing fails too.
    let stale = text.replace("item = \"BirthEvidence\"", "item = \"GoneEvidence\"");
    let f = rules(&check_map(&root(), &stale));
    assert_eq!(f.len(), 2, "{f:#?}");
    assert!(f.iter().any(|d| d.contains("matches nothing")), "{f:#?}");

    for alias in [
        "type Scope = frr_core::lane::PrivateScope;",
        "use frr_core::lane::PrivateScope as Scope;",
        "use frr_core::{lane::{PrivateScope as Scope, SrcId}};",
        "type Scope = (u8, Nested); type Nested = Box<frr_core::lane::PrivateScope>;",
    ] {
        let src = format!("{alias}\npub struct OpenRow {{\n    pub hidden: Option<Scope>,\n}}");
        let found = scan_lic2("planted.rs", &src, &restricted());
        assert_eq!(found.len(), 1, "{alias} yielded {found:?}");
        let f = &found[0];
        assert_eq!(
            (f.item.as_str(), f.ty.as_str(), f.line),
            ("OpenRow", "PrivateScope", 3)
        );
        eprintln!("{alias} reported at {}:{} as {}", f.file, f.line, f.ty);
    }
}

#[test]
fn lic2_follows_schema_reexports_without_tainting_unrelated_names() {
    let sources = BTreeMap::from([
        (
            "crates/schema/src/ids.rs".to_owned(),
            r#"
            pub type Key = (super::Partner, Option<Scope>);
            pub use frr_core::lane::PrivateScope as Scope;
            #[cfg(test)] type OnlyInTests = Key;
        "#
            .to_owned(),
        ),
        (
            "crates/schema/src/lib.rs".to_owned(),
            r#"
            pub mod ids;
            pub use ids::Key as Link;
            use frr_core::lane::PartnerId as Partner;
            mod open {
                use super::ids as named;
                pub enum Event { Seen { key: Vec<named::Key> }, Gone }
                pub union Marker { key: std::mem::ManuallyDrop<super::Link>, raw: u128 }
                pub struct Unrelated<Scope> { pub value: Scope }
                pub struct Local(pub Key);
                type Key = u64;
                fn reads(_: super::Link) {}
            }
            mod filtered {
                use super::ids::*;
                pub struct Row(pub Scope);
                #[cfg(test)] pub struct Hidden(pub Key);
            }
            mod clean {
                pub type Scope = u64;
                pub struct Clean { pub note: Scope }
                #[cfg(test)] use super::Link as TestKey;
                #[cfg(not(test))] type TestKey = u32;
                pub struct CleanToo(pub TestKey);
            }
        "#
            .to_owned(),
        ),
        (
            "crates/consumer/src/lib.rs".to_owned(),
            r#"
            use schema::Link as Indirect;
            pub struct ReExported(pub Indirect);
            pub struct Distinct(pub u32);
        "#
            .to_owned(),
        ),
    ]);
    let seen = scan_schema(&sources, &restricted()).unwrap();
    eprintln!("multi-file LIC-2 findings {seen:#?}");
    assert_eq!(
        seen.iter()
            .map(|f| (f.item.as_str(), f.ty.as_str()))
            .collect::<Vec<_>>(),
        [
            ("ReExported", "PartnerId"),
            ("ReExported", "PrivateScope"),
            ("Event", "PartnerId"),
            ("Event", "PrivateScope"),
            ("Marker", "PartnerId"),
            ("Marker", "PrivateScope"),
            ("Row", "PrivateScope"),
        ]
    );
    assert!(seen.iter().all(|f| f.line > 1));
    let bad = BTreeMap::from([("bad.rs".into(), "struct Lost {".into())]);
    let error = scan_schema(&bad, &restricted()).unwrap_err();
    assert!(error.contains("bad.rs"), "{error}");
}

#[test]
fn lic2_resolves_forward_and_cyclic_imports_once_per_type() {
    let planted = r#"
        mod left {
            pub use super::right::*;
            pub struct Open(pub Key, pub Option<Key>);
        }
        mod right {
            pub use super::left::*;
            pub type Key = frr_core::lane::PartnerId;
        }
    "#;
    let seen = scan_lic2("forward.rs", planted, &restricted());
    eprintln!("cyclic import findings {seen:?}");
    assert_eq!(seen.len(), 1);
    assert_eq!(
        (seen[0].item.as_str(), seen[0].ty.as_str()),
        ("Open", "PartnerId")
    );
}

#[test]
fn lic_enforcement_map_complete() {
    let text = committed();
    let map: toml::Value = toml::from_str(&text).unwrap();
    let ids: Vec<&str> = map["rule"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, LIC_IDS, "one entry per rule, in order");
    // Removing LIC-8's entry fails the check.
    let start = text.find("[[rule]]\nid = \"LIC-8\"").unwrap();
    let end = start + text[start..].find("\n\n").unwrap() + 2;
    let f = check_map(&root(), &format!("{}{}", &text[..start], &text[end..]));
    assert_eq!(
        rules(&f),
        ["lic_enforcement_complete: LIC-8 has no entry".to_string()]
    );
    // Pointing an entry at a deleted symbol, or a deleted file, fails it.
    let gone = text.replace("item = \"for_principal\"", "item = \"read_capability_v0\"");
    assert_eq!(
        rules(&check_map(&root(), &gone)),
        ["lic_enforcement_target: LIC-8: `read_capability_v0` is not defined in crates/frr-src/src/taint.rs".to_string()]
    );
    let moved = text.replace(
        "{ file = \"crates/frr-core/src/lane.rs\", item = \"internal_only\" }",
        "{ file = \"crates/frr-core/src/licence.rs\", item = \"internal_only\" }",
    );
    assert_eq!(
        rules(&check_map(&root(), &moved)),
        [
            "lic_enforcement_target: LIC-6: crates/frr-core/src/licence.rs does not exist"
                .to_string()
        ]
    );
    // A duplicate entry and a rule naming neither code nor pending work fail.
    let dup = format!("{text}\n[[rule]]\nid = \"LIC-7\"\nenforced_by = \"again\"\n");
    let f = rules(&check_map(&root(), &dup));
    assert!(
        f.contains(&"lic_enforcement_complete: LIC-7 is listed 2 times".to_string()),
        "{f:#?}"
    );
    assert!(
        f.iter()
            .any(|d| d.contains("LIC-7: names neither points nor pending")),
        "{f:#?}"
    );
}

#[test]
fn claim_reads_lane_without_src() {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .args([
            "tree",
            "-p",
            "frr-claim",
            "-e",
            "normal,build",
            "--offline",
            "--locked",
        ])
        .args(["--prefix", "none"])
        .current_dir(root())
        .output()
        .expect("run cargo tree -p frr-claim");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let tree = String::from_utf8(out.stdout).unwrap();
    let names: BTreeSet<&str> = tree
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    assert!(
        names.contains("frr-core"),
        "frr-claim reads Taint from frr-core:\n{tree}"
    );
    assert!(
        !names.contains("frr-src"),
        "frr-claim must not depend on frr-src:\n{tree}"
    );
    // And it really reads the lane types from frr-core.
    let all: String = fs::read_dir(root().join("crates/frr-claim/src"))
        .unwrap()
        .filter_map(Result::ok)
        .filter_map(|e| fs::read_to_string(e.path()).ok())
        .collect();
    assert!(
        all.contains("lane::"),
        "frr-claim does not use frr_core::lane"
    );
}
