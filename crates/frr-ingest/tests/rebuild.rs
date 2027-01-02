//! BD-0034 case 7. Walk the original golden files independently so an
//! omitted registration cannot disappear from both sides of the test.
#![cfg(feature = "fixture-adapter")]

use frr_ingest::{
    BlobRef, SnapshotId,
    excerpts::{
        self,
        offline::{self, Address},
    },
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

#[derive(Default)]
struct Archive {
    raw: BTreeMap<Address, Vec<u8>>,
    answers: BTreeMap<SnapshotId, String>,
}

impl Archive {
    fn read(&mut self, dir: &Path) {
        if dir.join("expected.digest").is_file() {
            let pin: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join("snapshots.json")).unwrap()).unwrap();
            let snapshot: SnapshotId =
                serde_json::from_value(pin["input"]["snapshot"].clone()).unwrap();
            let quarantine = pin["source"] == "SRC-US-094";
            let expected = fs::read_to_string(dir.join("expected.digest")).unwrap();
            assert!(
                self.answers
                    .insert(snapshot, expected.trim().to_owned())
                    .is_none()
            );
            let files: &[&str] = if quarantine {
                &["quarantine/700-702.txt"]
            } else if dir.join("layer.json").is_file() {
                &["layer.json", "ids.json", "page-1.json"]
            } else if dir.join("input.xlsx").is_file() {
                &["input.xlsx"]
            } else {
                &["input.csv"]
            };
            for name in files {
                let data = fs::read(dir.join(name)).unwrap();
                let key = Address {
                    snapshot,
                    blob: BlobRef::for_bytes(&data),
                    quarantine,
                };
                assert!(self.raw.insert(key, data).is_none());
            }
        }
        for file in fs::read_dir(dir).unwrap() {
            let f = file.unwrap();
            if f.file_type().unwrap().is_dir() {
                self.read(&f.path())
            }
        }
    }
    fn load() -> Self {
        let mut store = Self::default();
        store.read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/ingest"));
        store
    }
}

#[test]
fn rebuild_offline_equal() {
    let mut archive = Archive::load();
    let observed = RefCell::new(BTreeSet::new());
    let answer = offline::golden(&|key| {
        assert!(
            observed.borrow_mut().insert(key),
            "duplicate fetch of {key:?}"
        );
        archive.raw.get(&key).cloned()
    })
    .unwrap();
    assert_eq!(answer.len(), 23);
    assert_eq!(answer.len(), archive.answers.len());
    assert_eq!(observed.into_inner(), archive.raw.keys().copied().collect());
    assert_eq!(answer.iter().filter(|r| r.synthetic).count(), 2);
    assert_eq!(answer.iter().filter(|r| r.quarantined_test_only).count(), 1);
    let mut parsers = BTreeSet::new();
    for row in &answer {
        assert!(parsers.insert(row.parser));
        assert!(row.equal(), "{} {:?}", row.parser, row.result.snapshot);
        let expected = archive.answers.remove(&row.result.snapshot).unwrap();
        assert_eq!(row.expected.0.to_string(), expected);
        assert_eq!(row.result.canonical.0.to_string(), expected);
        assert_eq!(
            row.quarantined_test_only,
            row.parser == excerpts::BNSF_KNOWN_ANSWER
        );
        println!(
            "{} snapshot={} canonical={} id={}",
            row.parser,
            row.result.snapshot.0,
            expected,
            row.result.id().0
        );
    }
    assert!(archive.answers.is_empty());
    assert!(parsers.contains(excerpts::FORM71));
    assert!(parsers.contains(excerpts::FORM71_HISTORY));
    assert!(!parsers.contains(excerpts::R1_720));
    assert!(!parsers.contains(excerpts::R1_755));
    let mut wrong = answer[0].clone();
    wrong.expected = answer[1].expected;
    assert!(!wrong.equal());
}

#[test]
fn rebuild_does_not_repair_inputs_from_bundled_bytes() {
    let archive = Archive::load();
    let private = *archive.raw.keys().find(|x| x.quarantine).unwrap();
    let missing = offline::golden(&|key| {
        archive
            .raw
            .get(&Address {
                quarantine: false,
                ..key
            })
            .cloned()
    })
    .unwrap_err();
    assert_eq!(missing.detail, "snapshot blob unavailable");
    let damaged = offline::golden(&|key| {
        let mut raw = archive.raw.get(&key)?.clone();
        if key == private {
            raw[0] ^= 1
        }
        Some(raw)
    })
    .unwrap_err();
    assert_eq!(damaged.detail, "snapshot blob hash mismatch");
    let empty = offline::golden(&|_| None).unwrap_err();
    assert_eq!(empty.detail, missing.detail);
    println!("Empty store, misrouted publisher pin and corrupt bytes all refused");
}
