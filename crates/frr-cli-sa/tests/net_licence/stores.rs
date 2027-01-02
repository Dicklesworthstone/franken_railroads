//! T-NET-3 restricted-store fixture. Each condition gets an independent
//! native data directory. Only the deliberately leaking recipes get a tag.
use super::hash;
use asupersync::{Budget, runtime::RuntimeBuilder};
use frr_cli_sa::Session;
use frr_core::{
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
use fsqlite::blocking::Connection;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) fn fresh_root() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "net-licence-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    root.canonicalize().unwrap()
}

// Seed zero is the unperturbed condition. Give each store an independent
// deterministic stream. Even the shortest permutation reverses the relative
// order of two original rows and adds at least one new row.
fn rows(scope: &str, seed: u8) -> Vec<(u8, u16)> {
    if seed == 0 {
        return vec![(9, 0), (10, 0), (11, 0)];
    }
    let key = hash(format!("T-NET-3/{scope}/{seed}").as_bytes());
    let bytes = key.as_bytes();
    let mut ids = vec![9, 10, 11];
    ids.rotate_left(1 + usize::from(bytes[0] % 2));
    for i in 0..=bytes[1] % 3 {
        let pos = usize::from(bytes[2 + usize::from(i)]) % (ids.len() + 1);
        ids.insert(pos, 12 + i);
    }
    ids.into_iter()
        .map(|id| (id, u16::from_be_bytes([seed, bytes[usize::from(id)]])))
        .collect()
}

// Synthetic partner data in real databases. This exercises store presence,
// ordering, values and cardinality, without implying a private ingest service.
fn private(directory: &Path, scope: &str, seed: u8) {
    let path = directory.join(format!("{scope}.fsqlite"));
    let expected = rows(scope, seed);
    {
        let db = Connection::open(&path).unwrap();
        db.execute_batch("CREATE TABLE siding (seq INTEGER PRIMARY KEY, siding_id INTEGER NOT NULL, length INTEGER NOT NULL)").unwrap();
        for (pos, &(id, length)) in expected.iter().enumerate() {
            assert_eq!(
                db.execute(
                    "INSERT INTO siding VALUES (?1,?2,?3)",
                    (
                        i64::try_from(pos + 1).unwrap(),
                        i64::from(id),
                        i64::from(length)
                    )
                )
                .unwrap(),
                1
            );
        }
    }
    assert!(path.metadata().unwrap().len() > 0);
    let db = Connection::open(&path).unwrap();
    let count: i64 = db
        .query_row("SELECT count(*) FROM siding", [], |r| r.get(0))
        .unwrap();
    assert_eq!(usize::try_from(count).unwrap(), expected.len());
    for (pos, (id, length)) in expected.into_iter().enumerate() {
        let row: (i64, i64) = db
            .query_row(
                "SELECT siding_id,length FROM siding WHERE seq=?1",
                [i64::try_from(pos + 1).unwrap()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(
            row,
            (i64::from(id), i64::from(length)),
            "{scope} seed={seed} row={pos}"
        );
    }
}

fn page(seed: u8, id: u8, value: u16) -> CanonicalTable {
    let snapshot = SnapshotId(Sha256([seed + 1; 32]));
    let physical = match value {
        0 => Physical::Switch,
        n if n.is_multiple_of(2) => Physical::Signal,
        _ => Physical::Crossing,
    };
    CanonicalTable {
        snapshot,
        manifest: hash(&[seed, id]),
        rows: vec![CanonicalRow {
            source: SourceKey {
                release: ReleaseId {
                    source: SrcId::new("SRC-OSM-001").unwrap(),
                    snapshot,
                    published: None,
                    data_edit: None,
                },
                key: NativeKey::OsmNode {
                    id: u64::from(id),
                    ver: 4,
                },
            },
            geometry: Geometry::Node {
                position: GeoPoint::new(
                    -920_000_000 + i32::from(value),
                    430_000_000 + i32::from(id),
                    HorizontalFrame::Wgs84,
                    None,
                    None,
                )
                .unwrap(),
                physical: Some(physical),
            },
        }],
    }
}

pub(super) fn populate(root: &Path, seed: u8) -> Physical {
    let rt = RuntimeBuilder::current_thread()
        .blocking_threads(1, 4)
        .build()
        .unwrap();
    let d = DaemonRegion::new(&rt.handle().request_cx_with_budget(Budget::INFINITE)).unwrap();
    let registry = Registry::default();
    let principal = |lane| Principal::Recipe {
        lane,
        manifest: InputManifest {
            inputs: vec![
                Readable::Store(Store::Open),
                Readable::Store(Store::ShareAlike),
            ],
        },
    };
    let allowed = principal(LicenceLane::ShareAlike);
    let mut saved = Vec::new();
    {
        let writer = rt
            .block_on(Session::open(&d, root, &allowed, &registry))
            .unwrap();
        // A canonical page itself must be sorted. Perturb the insertion
        // order of one-row pages without invalidating their native keys.
        for (id, value) in rows("odbl", seed) {
            let table = page(seed, id, value);
            let receipt = rt
                .block_on(writer.run(&d, move |s| s.insert_canonical(table)))
                .unwrap();
            assert!(receipt.artifact.taint.share_alike());
            saved.push((id, value, receipt.head));
        }
    }
    assert!(root.join(DATABASE).metadata().unwrap().len() > 0);
    assert!(matches!(
        rt.block_on(Session::reopen(
            &d,
            root,
            &principal(LicenceLane::Open),
            &registry
        )),
        Err(Fault::Access)
    ));
    let reader = rt
        .block_on(Session::reopen(&d, root, &allowed, &registry))
        .unwrap();
    let mut tag = None;
    for (id, value, head) in saved {
        let table = rt
            .block_on(reader.run(&d, move |s| s.canonical(head)))
            .unwrap();
        assert_eq!(table, page(seed, id, value));
        if id == 9
            && let Geometry::Node { physical, .. } = &table.rows[0].geometry
        {
            tag = *physical;
        }
    }
    drop(reader);
    let scopes = root.join("store/private");
    fs::create_dir(&scopes).unwrap();
    for scope in ["partner-3", "internal-test"] {
        private(&scopes, scope, seed);
    }
    let tag = tag.expect("the original OSM node must survive every perturbation");
    assert_eq!(tag == Physical::Switch, seed == 0);
    tag
}
