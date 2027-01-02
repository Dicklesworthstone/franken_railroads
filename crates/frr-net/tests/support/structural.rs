//! Reuse the same test-only admissions at the Roadbed and Cab boundaries.
//! The full excerpt is mixed. Its resolving subset is structural only.
use super::{
    admission::ADMITTED_AT,
    narn_fixture::{NarnSet, resolving},
};
use frr_core::{
    lane::LicenceLane,
    time::{CivilDate, UtcMillis},
};
use frr_ingest::{
    BlobRef, BlobStore, CanonicalTable, CommittedSnapshots, Snapshot, excerpts::Excerpts, narn,
    narn_replay::NarnMirror, narn_set::Coherence,
};
use frr_net::schema::ReleaseId;
use frr_src::custody::{
    AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
    UpstreamMeta,
};

const PAGE: &str = include_str!("../../../../fixtures/ingest/SRC-NA-001/1.0/page-1.json");
const LAYER: &[u8] = include_bytes!("../../../../fixtures/ingest/SRC-NA-001/1.0/layer.json");
pub(super) const NODES: [&[u8]; 3] = [
    include_bytes!("../../../../fixtures/ingest/SRC-NA-002/1.0/layer.json"),
    include_bytes!("../../../../fixtures/ingest/SRC-NA-002/1.0/ids.json"),
    include_bytes!("../../../../fixtures/ingest/SRC-NA-002/1.0/page-1.json"),
];

struct Blobs<'a>(&'a [&'a [u8]]);
impl BlobStore for Blobs<'_> {
    fn read(&self, key: &BlobRef) -> Option<Vec<u8>> {
        self.0
            .iter()
            .find(|bytes| BlobRef::for_bytes(bytes) == *key)
            .map(|b| b.to_vec())
    }
}

pub(super) fn structural_for(scopes: &[&str]) -> (NarnSet, CommittedSnapshots) {
    let excerpt = Excerpts::load().unwrap();
    let mirror = excerpt.narn_mirror().unwrap();
    let (lines, nodes) = excerpt.narn().unwrap();
    let sub = resolving(lines.table);
    let mut keys = sub.rows.iter().map(|r| r.object_id).collect::<Vec<_>>();
    keys.sort_unstable();
    let ids = format!(r#"{{"objectIdFieldName":"OBJECTID","objectIds":{keys:?}}}"#);
    let items = mirror
        .features()
        .filter(|(k, _)| sub.rows.iter().any(|r| r.arc == *k))
        .map(|(_, bytes)| std::str::from_utf8(bytes).unwrap())
        .collect::<Vec<_>>()
        .join(",");
    let (head, _) = PAGE.split_once("\"features\":[").unwrap();
    let page = format!("{head}\"features\":[{items}]}}");
    let parsed = narn::lines(LAYER, ids.as_bytes(), &[page.as_bytes().to_vec()]).unwrap();
    assert_eq!(parsed.digest, sub.digest);
    let mut committed = CommittedSnapshots::default();
    let retrieved = ADMITTED_AT - 10;
    let mut layer = |schema: frr_ingest::SchemaVersion, edit: Option<UtcMillis>, raw: &[&[u8]]| {
        let date = CivilDate::new(2026, 12, 1).unwrap();
        let source = schema.source.clone();
        let snapshot = Snapshot::seal(AcquisitionManifest {
            source: source.clone(),
            entry_version: 1,
            schema,
            retrieved_at: UtcMillis::new(retrieved),
            retrieval: Retrieval::Archive {
                origin: "BD-0036 test-only structural slice".into(),
            },
            raw: raw.iter().map(|b| BlobRef::for_bytes(b)).collect(),
            upstream: UpstreamMeta::ArcGisEditDate(edit.unwrap()),
            published: None,
            data_period: DataPeriod {
                from: date,
                to: date,
            },
            licence_evidence: LicenceEvidenceRef::IsEvidence,
            lane: LicenceLane::Open,
            acquisition: AcquisitionDisposition::CompleteUnpinned,
        });
        let id = committed.commit(snapshot, &Blobs(raw)).unwrap();
        ReleaseId {
            source,
            snapshot: id,
            published: None,
            data_edit: edit,
        }
    };
    let lines_id = layer(
        narn::lines_schema(),
        lines.edit,
        &[LAYER, ids.as_bytes(), page.as_bytes()],
    );
    let nodes_id = layer(narn::nodes_schema(), nodes.edit, &NODES);
    let set = NarnSet::with_members(
        (lines_id, parsed, retrieved),
        (nodes_id, nodes.table, retrieved),
        false,
        scopes,
    );
    assert_eq!(set.narn.coherence, Coherence::StructuralOnly);
    (set, committed)
}

pub(super) fn fixture(scopes: &[&str], alter: bool) -> (NarnSet, NarnMirror) {
    let excerpts = Excerpts::load().unwrap();
    let mirror = excerpts.narn_mirror().unwrap();
    let (mut lines, nodes) = excerpts.narn().unwrap();
    if alter {
        // A freshly hashed different interpretation with unchanged geometry,
        // endpoints, NET, country and length would give the same carrier.
        lines.table.rows[0].division = Some("altered".to_string());
        lines.table = CanonicalTable::new(lines.table.rows);
    }
    let l = ReleaseId {
        source: frr_ingest::narn::lines_schema().source,
        snapshot: lines.snapshot,
        published: None,
        data_edit: lines.edit,
    };
    let n = ReleaseId {
        source: frr_ingest::narn::nodes_schema().source,
        snapshot: nodes.snapshot,
        published: None,
        data_edit: nodes.edit,
    };
    let set = NarnSet::with_members(
        (l, lines.table, mirror.manifest().retrieved_at.get()),
        (n, nodes.table, 1_796_018_230_215),
        false,
        scopes,
    );
    (set, mirror)
}
