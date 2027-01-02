//! Reconstruct the pinned STB snapshot from the original OOXML filing.
use frr_core::{
    lane::LicenceLane,
    time::{CivilDate, UtcMillis},
};
use frr_ingest::{BlobRef, BlobStore, CommittedSnapshots, Snapshot, r1};
use frr_src::custody::{
    AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
    UpstreamMeta,
};

pub const EXCEL: &[u8] = include_bytes!("../../../../fixtures/ingest/SRC-US-032/1.0/input.xlsx");
pub struct Raw(pub &'static [u8]);
impl BlobStore for Raw {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        (BlobRef::for_bytes(self.0) == *blob).then(|| self.0.to_vec())
    }
}
pub fn filing() -> Snapshot {
    let p: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/ingest/SRC-US-032/1.0/snapshots.json"
    ))
    .unwrap();
    let schema = r1::schema();
    assert_eq!(schema.source.as_str(), p["source"].as_str().unwrap());
    let input = Snapshot::seal(AcquisitionManifest {
        source: schema.source.clone(),
        schema,
        entry_version: 1,
        retrieved_at: UtcMillis::new(p["retrieved_at_ms"].as_i64().unwrap()),
        retrieval: Retrieval::Archive {
            origin: p["origin"].as_str().unwrap().into(),
        },
        raw: vec![serde_json::from_value(p["input"]["blob"].clone()).unwrap()],
        upstream: UpstreamMeta::LastModified(p["last_modified"].as_str().unwrap().into()),
        published: None,
        data_period: DataPeriod {
            from: CivilDate::new(2025, 1, 1).unwrap(),
            to: CivilDate::new(2025, 12, 31).unwrap(),
        },
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    });
    let mut store = CommittedSnapshots::default();
    let id = store.commit(input, &Raw(EXCEL)).unwrap();
    assert_eq!(id.0.to_string(), p["input"]["snapshot"].as_str().unwrap());
    store.snapshot(id).unwrap().clone()
}
