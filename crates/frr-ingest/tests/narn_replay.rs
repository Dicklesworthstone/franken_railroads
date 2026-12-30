//! BD-0036 case 13. Repartition real line features across two pages and
//! change a numeric spelling without changing the parser's interpretation.

use frr_core::time::{CivilDate, UtcMillis};
use frr_ingest::{
    BlobRef, BlobStore, CommittedSnapshots, Snapshot, SnapshotId, narn::lines_schema,
    narn_replay::NarnMirror,
};
use frr_src::{
    LicenceLane,
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        UpstreamMeta,
    },
};

macro_rules! input {
    ($name:literal) => {
        include_str!(concat!("../../../fixtures/ingest/SRC-NA-001/1.0/", $name))
    };
}

const PAGE: &str = input!("page-1.json");

struct Capture(Vec<String>);

impl BlobStore for Capture {
    fn read(&self, reference: &BlobRef) -> Option<Vec<u8>> {
        self.0
            .iter()
            .find(|s| BlobRef::for_bytes(s.as_bytes()) == *reference)
            .map(|s| s.as_bytes().to_vec())
    }
}

fn commit(store: &mut CommittedSnapshots, pages: &[&str], lane: LicenceLane) -> SnapshotId {
    let mut raw = Capture(vec![input!("layer.json").into(), input!("ids.json").into()]);
    raw.0.extend(pages.iter().map(|s| s.to_string()));
    let date = CivilDate::new(2026, 10, 20).unwrap();
    let manifest = AcquisitionManifest {
        source: lines_schema().source,
        entry_version: 1,
        schema: lines_schema(),
        retrieved_at: UtcMillis::new(1_796_017_834_944),
        retrieval: Retrieval::Archive {
            origin: "BD-0036 replay fixture".into(),
        },
        raw: raw
            .0
            .iter()
            .map(|s| BlobRef::for_bytes(s.as_bytes()))
            .collect(),
        upstream: UpstreamMeta::ArcGisEditDate(UtcMillis::new(1_792_540_079_731)),
        published: None,
        data_period: DataPeriod {
            from: date,
            to: date,
        },
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    };
    store.commit(Snapshot::seal(manifest), &raw).unwrap()
}

#[test]
fn raw_tokens_survive_page_boundaries_and_numeric_spelling() {
    let mut store = CommittedSnapshots::default();
    let original = commit(&mut store, &[PAGE], LicenceLane::Open);
    let (head, body) = PAGE
        .trim_end()
        .strip_suffix("]}")
        .unwrap()
        .split_once("\"features\":[")
        .unwrap();
    let split = body.find(",{\"attributes\":").unwrap();
    let first = format!("{head}\"features\":[{}]}}", &body[..split]);
    let rest = format!("{head}\"features\":[{}]}}", &body[split + 1..]);
    let two = commit(&mut store, &[&first, &rest], LicenceLane::Open);
    let rescaled = first
        .replace("\"TRACKS\":1", "\"TRACKS\" : 1")
        .replace("0.013609895767597217", "0.0136098957675972170");
    let edited = commit(&mut store, &[&rescaled, &rest], LicenceLane::Open);
    let a = NarnMirror::read(&store, original).unwrap();
    let b = NarnMirror::read(&store, two).unwrap();
    let c = NarnMirror::read(&store, edited).unwrap();
    assert_ne!(a.snapshot(), b.snapshot());
    assert_ne!(b.snapshot(), c.snapshot());
    assert_eq!(a.table(), b.table());
    assert_eq!(b.table(), c.table());
    assert_eq!(a.digest(), b.digest());
    assert_ne!(b.digest(), c.digest());
    assert_eq!(a.features().len(), 20);
    assert!(a.features().eq(b.features()));
    assert_eq!(
        a.features().next(),
        Some((300006, &body.as_bytes()[..split]))
    );
    assert!(b.features().skip(1).eq(c.features().skip(1)));
    let raw = std::str::from_utf8(c.features().next().unwrap().1).unwrap();
    assert!(raw.contains("\"TRACKS\" : 1"));
    assert!(raw.contains("0.0136098957675972170"));
    eprintln!(
        "20 original features, same root across pages, different root for parser-equivalent tokens"
    );
}

#[test]
fn no_replay_from_unchecked_or_non_open_capture() {
    let mut store = CommittedSnapshots::default();
    let repeated = commit(&mut store, &[PAGE, PAGE], LicenceLane::Open);
    let restricted = commit(&mut store, &[PAGE], LicenceLane::ShareAlike);
    for (id, detail) in [(repeated, "two pages"), (restricted, "Open NARN")] {
        let fault = NarnMirror::read(&store, id).err().unwrap();
        assert_eq!(fault.code.raw(), 275);
        assert!(fault.detail.contains(detail), "{}", fault.detail);
        eprintln!("replay refused at source: {}", fault.detail);
    }
}
