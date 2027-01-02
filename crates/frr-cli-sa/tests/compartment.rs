//! Native composition, including a genuine database close and reopen.
use asupersync::{
    Budget,
    runtime::{Runtime, RuntimeBuilder},
};
use frr_cli_sa::Session;
use frr_core::{
    Digest,
    crs::{GeoPoint, HorizontalFrame},
    key::{Sha256, SnapshotId},
    lane::{LicenceLane, SrcId},
};
use frr_net::schema::{NativeKey, ReleaseId, SourceKey};
use frr_net_sa::{CanonicalRow, CanonicalTable, DATABASE, Fault, Geometry, Physical};
use frr_runtime::region::DaemonRegion;
use frr_src::{
    Registry,
    taint::{InputManifest, Principal, Readable, Store},
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

fn root() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "net-sa-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&root).unwrap();
    root.canonicalize().unwrap()
}
fn runtime() -> (Runtime, DaemonRegion) {
    let rt = RuntimeBuilder::current_thread()
        .blocking_threads(1, 4)
        .build()
        .unwrap();
    let daemon = DaemonRegion::new(&rt.handle().request_cx_with_budget(Budget::INFINITE)).unwrap();
    (rt, daemon)
}
fn principal(lane: LicenceLane) -> Principal {
    Principal::Recipe {
        lane,
        manifest: InputManifest {
            inputs: vec![
                Readable::Store(Store::Open),
                Readable::Store(Store::ShareAlike),
            ],
        },
    }
}
fn page() -> CanonicalTable {
    let snapshot = SnapshotId(Sha256([46; 32]));
    let release = ReleaseId {
        source: SrcId::new("SRC-OSM-001").unwrap(),
        snapshot,
        published: None,
        data_edit: None,
    };
    let row = CanonicalRow {
        source: SourceKey {
            release,
            key: NativeKey::OsmNode { id: 9, ver: 4 },
        },
        geometry: Geometry::Node {
            position: GeoPoint::new(-92_000_000, 43_000_000, HorizontalFrame::Wgs84, None, None)
                .unwrap(),
            physical: Some(Physical::Switch),
        },
    };
    CanonicalTable {
        snapshot,
        manifest: Digest::hash(b"BD-0037 fixture split"),
        rows: vec![row],
    }
}

#[test]
fn caller_cannot_relabel_an_ordinary_native_driver() {
    use frr_net_sa::Recipe;
    use frr_runtime::native_store::NativeCompartment;
    use std::path::Path;
    let (rt, daemon) = runtime();
    let ordinary = root();
    let owner = rt
        .block_on(NativeCompartment::open(&daemon, ordinary.clone()))
        .unwrap();
    let recipe = Recipe::bind(&principal(LicenceLane::ShareAlike), &Registry::default()).unwrap();
    let (refused, _) = rt
        .block_on(owner.run(&daemon, move |store| {
            Ok(matches!(
                recipe.attach(Path::new(DATABASE), store),
                Err(Fault::WrongDatabase)
            ))
        }))
        .unwrap();
    assert!(
        refused,
        "a caller-supplied path cannot change the driver's binding"
    );
    assert!(ordinary.join("cells.db").is_file());
    assert!(!ordinary.join(DATABASE).exists());
    eprintln!("default database rejected despite an exact path and a valid ShareAlike grant");
}

#[test]
fn native_compartment_round_trip() {
    // An e2e runner may request this exact fixture in an unused directory.
    let root = std::env::var_os("FRR_SA_PROVISION_FIXTURE").map_or_else(root, |dest| {
        let path = PathBuf::from(dest);
        assert!(path.is_absolute());
        fs::create_dir(&path).unwrap();
        path
    });
    let (rt, d) = runtime();
    let registry = Registry::default();
    let allowed = principal(LicenceLane::ShareAlike);
    let denied = principal(LicenceLane::Open);
    assert!(matches!(
        rt.block_on(Session::open(&d, &root, &denied, &registry)),
        Err(Fault::Access)
    ));
    assert!(matches!(
        rt.block_on(Session::reopen(&d, &root, &allowed, &registry)),
        Err(Fault::WrongDatabase)
    ));
    assert!(
        !root.join("store").exists(),
        "refusal must precede filesystem writes"
    );
    let open = root.join("store/open.fsqlite");
    fs::create_dir(root.join("store")).unwrap();
    fs::write(&open, b"open sentinel").unwrap();
    let saved = {
        let writer = rt
            .block_on(Session::open(&d, &root, &allowed, &registry))
            .unwrap();
        assert!(writer.taint().share_alike());
        let receipt = rt
            .block_on(writer.run(&d, |s| s.insert_canonical(page())))
            .unwrap();
        assert!(receipt.artifact.taint.share_alike());
        assert!(
            rt.block_on(Session::reopen(&d, &root, &allowed, &registry))
                .is_err(),
            "active lease"
        );
        receipt
    };
    assert!(root.join(DATABASE).metadata().unwrap().len() > 0);
    assert!(!root.join("store/sharealike/cells.db").exists());
    let reader = rt
        .block_on(Session::reopen(&d, &root, &allowed, &registry))
        .unwrap();
    let read = rt
        .block_on(reader.run(&d, move |s| s.canonical(saved.head)))
        .unwrap();
    assert_eq!(read, page());
    assert_eq!(fs::read(open).unwrap(), b"open sentinel");
    eprintln!(
        "reopened {DATABASE}, canonical rows {}, pin {:?}",
        read.rows.len(),
        saved.head
    );
}

#[cfg(unix)]
#[test]
fn compartment_rejects_open_aliases() {
    use std::os::unix::fs::symlink;
    let (rt, d) = runtime();
    let principal = principal(LicenceLane::ShareAlike);
    for alias in ["store", "directory", "database", "lock", "hard-link"] {
        let root = root();
        let open = root.join("open");
        fs::create_dir(&open).unwrap();
        let file = open.join("open.fsqlite");
        fs::write(&file, b"open sentinel").unwrap();
        let db = root.join(DATABASE);
        let dir = db.parent().unwrap();
        match alias {
            "store" => symlink(&open, root.join("store")).unwrap(),
            "directory" => {
                fs::create_dir(root.join("store")).unwrap();
                symlink(&open, dir).unwrap();
            }
            _ => {
                fs::create_dir_all(dir).unwrap();
                match alias {
                    "database" => symlink(&file, &db).unwrap(),
                    "lock" => symlink(&file, dir.join("owner.lock")).unwrap(),
                    _ => fs::hard_link(&file, &db).unwrap(),
                }
            }
        }
        assert!(
            matches!(
                rt.block_on(Session::open(&d, &root, &principal, &Registry::default())),
                Err(Fault::WrongDatabase)
            ),
            "{alias}"
        );
        assert_eq!(fs::read(&file).unwrap(), b"open sentinel");
        assert_eq!(fs::read_dir(open).unwrap().count(), 1);
        eprintln!("rejected {alias} before an Open write");
    }
}

#[cfg(feature = "firewall-fixture")]
#[test]
fn bound_cab_requires_a_live_grant_and_honours_ceiling() {
    let root = root();
    let project = |args: &[&str], code: Option<&str>| {
        let result = std::process::Command::new(env!("CARGO_BIN_EXE_frr-sa"))
            .args(["--robot", "net"])
            .args(args)
            .env("FRR_SA_FIXTURE_ROOT", &root)
            .output()
            .unwrap();
        eprint!("{}", String::from_utf8_lossy(&result.stderr));
        let env: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(env["refusal"]["code"].as_str(), code, "{env}");
        assert_eq!(result.status.success(), code.is_none(), "{env}");
        assert_ne!(result.status.code(), Some(1));
        if code.is_some() {
            assert!(env["artifact_digest"].is_null());
        }
        env
    };
    let args = |lane| {
        [
            "project",
            "--release",
            "fixture:lic2-meso-v1",
            "--level",
            "meso",
            "--lane-ceiling",
            lane,
        ]
    };
    project(&args("share-alike"), Some("RC-302"));
    assert!(!root.join("store").exists());
    let (rt, d) = runtime();
    let s = rt
        .block_on(Session::open(
            &d,
            &root,
            &principal(LicenceLane::ShareAlike),
            &Registry::default(),
        ))
        .unwrap();
    project(&args("share-alike"), Some("RC-302"));
    drop(s);
    project(&args("open"), Some("RC-330"));
    project(&["coverage", "--countries", "US"], Some("RC-302"));
    project(
        &["project", "--mode", "narn-parity", "--release", "latest"],
        Some("RC-302"),
    );
    let env = project(&args("share-alike"), None);
    let receipt = &env["data"]["projection_receipt"];
    assert_eq!(receipt["share_alike"], true, "{env}");
    assert_eq!(receipt["publishable_open"], false);
    assert_eq!(env["artifact_digest"], receipt["merkle_root"]);
    eprintln!("empty store bound by the non-Open binary: {receipt}");
}
