//! Regional extracts of the Week-0 captures, admitted only for these
//! tests. The ID roster and the selected unmodified NARN features sit
//! on separate JSONL lines. See fixtures/net/linkage/iowa.py.
use std::{collections::BTreeMap, io::Read, sync::OnceLock};

use flate2::read::GzDecoder;
use frr_core::ContentHash;
use frr_ingest::{
    SchemaVersion,
    narn::{self, NarnArc, NarnLinesParser, NarnNode, NarnNodesParser},
};
use frr_net::{linkage::LinkedRecord, schema::ReleaseId};

use super::{
    ADMITTED_AT, AcquisitionDisposition, AcquisitionManifest, BlobRef, BlobStore, CanonicalTable,
    Cell, CivilDate, CommittedSnapshots, DataPeriod, Grant, Inventory, LicenceEvidenceRef,
    LicenceLane, NarnSet, Parser, READ_SCOPE, Retrieval, Snapshot, UpstreamMeta, UtcMillis,
    interpreted, ledger, record,
};

#[path = "iowa/roadbed.rs"]
mod roadbed;

const LINES: &[u8] = include_bytes!("../../../../../fixtures/ingest/SRC-NA-001/1.0/layer.json");
const NODES: &[u8] = include_bytes!("../../../../../fixtures/ingest/SRC-NA-002/1.0/layer.json");

fn inflate(compressed: &[u8], len: usize, hash: &str) -> Vec<u8> {
    let mut out = Vec::new();
    GzDecoder::new(compressed)
        .take(len as u64 + 1)
        .read_to_end(&mut out)
        .unwrap();
    assert_eq!(out.len(), len);
    assert_eq!(ContentHash::hash(&out).to_string(), hash);
    out
}

fn lines_capture() -> Vec<u8> {
    inflate(
        include_bytes!("../../../../../fixtures/net/linkage/iowa-lines.jsonl.gz"),
        5_340_359,
        "981bcd8a36aef3bd81db3335ce89de1ba76a2195d4f15f3bca01895a93118481",
    )
}

fn nodes_capture() -> Vec<u8> {
    inflate(
        include_bytes!("../../../../../fixtures/net/linkage/iowa-nodes.jsonl.gz"),
        987_786,
        "30b1f4dd521d29e411919be71281937ae98c773be54a37df0304a64c2fd768e6",
    )
}

fn crossings_capture() -> Vec<u8> {
    inflate(
        include_bytes!("../../../../../fixtures/net/linkage/iowa-crossings.csv.gz"),
        4_981_331,
        "d3eb97182aeb00397fde2187b1c6cc154eac550dd5475f109db4cb86b3b28e86",
    )
}

struct Raw<'a>([&'a [u8]; 3]);
impl BlobStore for Raw<'_> {
    fn read(&self, k: &BlobRef) -> Option<Vec<u8>> {
        self.0
            .iter()
            .find(|b| BlobRef::for_bytes(b) == *k)
            .map(|b| b.to_vec())
    }
}

fn parse<P: Parser>(
    parser: P,
    schema: SchemaVersion,
    layer: &[u8],
    data: &[u8],
    edit: i64,
    retrieved: i64,
) -> (ReleaseId, CanonicalTable<P::Row>, i64) {
    let split = data.iter().position(|b| *b == b'\n').unwrap();
    let raw = Raw([layer, &data[..split], &data[split + 1..]]);
    let date = CivilDate::new(2026, 10, 20).unwrap();
    let source = schema.source.clone();
    let edit = UtcMillis::new(edit);
    let snapshot = Snapshot::seal(AcquisitionManifest {
        source: source.clone(),
        entry_version: 1,
        schema,
        retrieved_at: UtcMillis::new(retrieved),
        retrieval: Retrieval::Archive {
            origin: "BD-0041.6 Iowa regional extract, fixture only".into(),
        },
        raw: raw.0.map(BlobRef::for_bytes).into(),
        upstream: UpstreamMeta::ArcGisEditDate(edit),
        published: None,
        data_period: DataPeriod {
            from: date,
            to: date,
        },
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    });
    let mut store = CommittedSnapshots::default();
    let id = store.commit(snapshot, &raw).unwrap();
    let rows = parser.parse(store.snapshot(id).unwrap(), &raw).unwrap();
    (
        ReleaseId {
            source,
            snapshot: id,
            published: None,
            data_edit: Some(edit),
        },
        rows,
        retrieved,
    )
}

fn original_census(lines: &[NarnArc]) {
    let csv = include_str!("../../../../../fixtures/net/A-NET-1/iowa.csv");
    assert_eq!(
        ContentHash::hash(csv.as_bytes()).to_string(),
        "85e1b59301b041453100bc0e365dd00f2f0d815bd01992268c3c8ba090e4d210"
    );
    let by_key = lines.iter().map(|a| (a.arc, a)).collect::<BTreeMap<_, _>>();
    assert_eq!(by_key.len(), 4797);
    for line in csv.lines().skip(1) {
        let arc = line.split_once(',').unwrap().0.parse::<i64>().unwrap();
        let a = by_key[&arc];
        assert_eq!(
            line,
            format!(
                "{},{},{},{},{},{}",
                arc,
                a.from_node,
                a.to_node,
                a.length_mm.unwrap(),
                a.country,
                a.net.as_deref().unwrap()
            )
        );
        assert_eq!(a.state.as_deref(), Some("IA"));
    }
}

struct Iowa {
    record: LinkedRecord,
    creston: NarnArc,
    ends: [NarnNode; 2],
}

fn state() -> &'static Iowa {
    static CASE: OnceLock<Iowa> = OnceLock::new();
    CASE.get_or_init(|| {
        let lines = parse(
            NarnLinesParser,
            narn::lines_schema(),
            LINES,
            &lines_capture(),
            1_792_540_079_731,
            1_796_017_834_944,
        );
        let nodes = parse(
            NarnNodesParser,
            narn::nodes_schema(),
            NODES,
            &nodes_capture(),
            1_792_540_624_611,
            1_796_018_230_215,
        );
        original_census(&lines.1.rows);
        assert_eq!(nodes.1.rows.len(), 3868);
        assert_eq!(narn::integrity(&lines.1.rows, &nodes.1.rows).resolved, 4797);
        let creston = lines
            .1
            .rows
            .iter()
            .find(|r| r.arc == 346283)
            .unwrap()
            .clone();
        assert_eq!(creston.yard.as_deref(), Some("CRESTON"));
        let ends = [creston.from_node, creston.to_node]
            .map(|id| nodes.1.rows.iter().find(|n| n.node == id).unwrap().clone());
        let inventory = Inventory::read(&crossings_capture(), 1_796_017_863_564);
        let set = NarnSet::with_members(lines, nodes, false, &[READ_SCOPE]);
        let grant = Grant(Cell::new(true));
        let mut req = record(ADMITTED_AT);
        req.region.0 = "US".into();
        let record = interpreted(&set, &grant)
            .linkage(&ledger(vec![]), &req, Some(inventory.pin()))
            .unwrap();
        Iowa {
            record,
            creston,
            ends,
        }
    })
}

pub(super) fn baseline() -> &'static LinkedRecord {
    &state().record
}

pub(super) fn creston() -> (NarnArc, [NarnNode; 2]) {
    let iowa = state();
    (iowa.creston.clone(), iowa.ends.clone())
}
