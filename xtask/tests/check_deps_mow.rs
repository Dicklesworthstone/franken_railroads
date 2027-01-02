//! BD-0103. Run the same source rule as check-deps against the live
//! members and isolated extra source roots, without editing the checkout.
use std::{fs, path::Path};
use xtask::deps::{PackageId, PackageInfo, Workspace, check_mow_ids};

fn workspace() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned();
    let mut w = Workspace {
        root,
        ..Workspace::default()
    };
    let manifest =
        |path: &Path| toml::from_str::<toml::Value>(&fs::read_to_string(path).unwrap()).unwrap();
    let ws = manifest(&w.root.join("Cargo.toml"));
    for row in ws["workspace"]["members"].as_array().unwrap() {
        let path = row.as_str().unwrap();
        let package = manifest(&w.root.join(path).join("Cargo.toml"));
        let name = package["package"]["name"].as_str().unwrap().to_owned();
        let id = PackageId(name.clone());
        w.members.insert(name.clone(), id.clone());
        w.packages.insert(
            id,
            PackageInfo {
                name,
                version: "0.1.0".into(),
                source: format!("path:{path}"),
            },
        );
    }
    w
}

#[test]
fn restriction_and_window_types_single_home() {
    let live = workspace();
    let base = check_mow_ids(&live);
    assert!(base.is_empty(), "{base:?}");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("authority-plants-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for (index,(code,expected)) in [
        ("pub mod adapters { pub mod mow { use frr_mow::SlowOrderId; pub struct UnitRestriction {pub source:SlowOrderId} } }","UnitRestriction must be declared once"),
        ("use frr_mow::WindowId; type MowRef = WindowId;","MowRef aliases WindowId"),
        ("use frr_mow::{WindowId as Local};","aliases WindowId as Local"),
        ("pub type LocalWindow = frr_mow::WindowId;","LocalWindow aliases WindowId"),
    ].into_iter().enumerate(){
        let mut planted=live.clone();
        let file=dir.join(format!("item-{index}.rs"));
        fs::write(&file,code).unwrap();
        planted.source_roots.entry(live.members["frr-kernel"].clone()).or_default().insert(file);
        let hits=check_mow_ids(&planted);
        eprintln!("kernel plant {code} => {hits:?}");
        assert_eq!(hits.len(),1);
        assert!(hits[0].detail.contains(expected));
    }
}

#[test]
fn mow_ids_single_home() {
    let w = workspace();
    assert!(w.members.contains_key("frr-mow"));
    let base = check_mow_ids(&w);
    assert!(base.is_empty(), "{base:?}");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("mow-id-plants-{}", std::process::id()));
    fs::create_dir_all(&out).unwrap();
    for (n, (owner, code, needle)) in [
        ("frr-kernel", "pub struct WindowId(pub u64);", "WindowId"),
        (
            "frr-kernel",
            "pub mod adapters { pub mod mow { pub struct SlowOrderId(pub u64); }}",
            "SlowOrderId",
        ),
        (
            "frr-mow",
            "pub struct MowScheduleRef(pub [u8;32]);",
            "MowScheduleRef",
        ),
        (
            "frr-kernel",
            "use frr_mow::SlowOrderId; pub struct UnitWorkWindow { pub source: SlowOrderId }",
            "UnitWorkWindow.source",
        ),
        (
            "frr-kernel",
            "use frr_mow::WindowId as Alias; pub struct UnitRestriction { pub source: Alias }",
            "UnitRestriction.source",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut planted = w.clone();
        let file = out.join(format!("plant-{n}.rs"));
        fs::write(&file, code).unwrap();
        planted
            .source_roots
            .entry(w.members[owner].clone())
            .or_default()
            .insert(file);
        let hits = check_mow_ids(&planted);
        eprintln!("added {owner} item {code} => {hits:?}");
        // The two planted consumer structs also duplicate the real owner.
        let expected = if n == 4 {
            3
        } else if n == 3 {
            2
        } else {
            1
        };
        assert_eq!(hits.len(), expected, "{hits:?}");
        assert!(hits.iter().any(|h| h.detail.contains(needle)), "{hits:?}");
    }
}
