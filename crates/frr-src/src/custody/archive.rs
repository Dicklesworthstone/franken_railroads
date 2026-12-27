//! Cab's transport for a Waybill acquisition manifest (BD-0087.3).
//!
//! Keep this separate from both the v1 custody declarations and the
//! canonical manifest bytes. The archive carries a claimed snapshot id
//! alongside this data. Readers must reseal it and compare the two.
use super::{
    AcquisitionDisposition, AcquisitionManifest, BlobRef, CivilDate, ContentHash, DataPeriod,
    LicenceEvidenceRef, LicenceLane, Retrieval, SchemaVersion, SnapshotId, SrcId, UpstreamMeta,
    UtcMillis,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Serialize, Deserialize)]
#[serde(remote = "Retrieval", deny_unknown_fields)]
enum RetrievalWire {
    Automated {
        client: String,
        http_status: Option<u16>,
    },
    Manual {
        operator_role: String,
        attestation: ContentHash,
    },
    Archive {
        origin: String,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "UpstreamMeta", deny_unknown_fields)]
enum UpstreamWire {
    ArcGisEditDate(UtcMillis),
    SocrataRowsUpdatedAt(UtcMillis),
    WdsReleaseTime(UtcMillis),
    LastModified(String),
    Absent,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "AcquisitionDisposition", deny_unknown_fields)]
enum DispositionWire {
    Complete { pinned_cut: UtcMillis },
    CompleteUnpinned,
    Partial { reason: String },
    Failed { reason: String },
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "LicenceEvidenceRef", deny_unknown_fields)]
enum LicenceWire {
    Captured(SnapshotId),
    IsEvidence,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "DataPeriod", deny_unknown_fields)]
struct PeriodWire {
    from: CivilDate,
    to: CivilDate,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "AcquisitionManifest", deny_unknown_fields)]
struct ManifestWire {
    source: SrcId,
    entry_version: u32,
    schema: SchemaVersion,
    retrieved_at: UtcMillis,
    #[serde(with = "RetrievalWire")]
    retrieval: Retrieval,
    raw: Vec<BlobRef>,
    #[serde(with = "UpstreamWire")]
    upstream: UpstreamMeta,
    published: Option<CivilDate>,
    #[serde(with = "PeriodWire")]
    data_period: DataPeriod,
    #[serde(with = "LicenceWire")]
    licence_evidence: LicenceEvidenceRef,
    lane: LicenceLane,
    #[serde(with = "DispositionWire")]
    acquisition: AcquisitionDisposition,
}

pub fn serialize<S: Serializer>(
    manifest: &AcquisitionManifest,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    ManifestWire::serialize(manifest, serializer)
}

pub fn deserialize<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<AcquisitionManifest, D::Error> {
    ManifestWire::deserialize(deserializer)
}
