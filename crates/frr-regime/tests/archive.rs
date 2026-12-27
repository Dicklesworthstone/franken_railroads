//! Cab's archive transport is separate from Waybill's frozen v1 declarations.
use frr_core::{ContentHash, time::UtcMillis};
use frr_regime::{PinnedManifest, RegisterArchive, RegisterReadError};
use frr_src::custody::{
    AcquisitionDisposition as State, LicenceEvidenceRef, Retrieval, Snapshot, UpstreamMeta,
};
use serde_json::{Value, json};

const REGISTER: &[u8] = include_bytes!("../../../fixtures/regime/register.json");

#[test]
fn archive_transport_preserves_custody_identity() {
    let archive: RegisterArchive = serde_json::from_slice(REGISTER).unwrap();
    let input: Value = serde_json::from_slice(REGISTER).unwrap();
    let wire = serde_json::to_value(&archive).unwrap();
    assert_eq!(wire["snapshots"], input["snapshots"]);
    assert_eq!(archive.snapshots.len(), 2);
    for entry in &archive.snapshots {
        assert_eq!(Snapshot::seal(entry.manifest.clone()).id(), entry.id);
    }
    archive.clone().open().unwrap();
    let mut entry = archive.snapshots[0].clone();
    let t = UtcMillis::new(42);
    let sources = [
        Retrieval::Automated {
            client: "archive".into(),
            http_status: Some(200),
        },
        Retrieval::Manual {
            operator_role: "desk".into(),
            attestation: ContentHash::hash(b"review"),
        },
        Retrieval::Archive {
            origin: "fixture".into(),
        },
    ];
    let states = [
        State::Complete { pinned_cut: t },
        State::CompleteUnpinned,
        State::Partial {
            reason: "short".into(),
        },
        State::Failed {
            reason: "absent".into(),
        },
    ];
    let upstream = [
        UpstreamMeta::ArcGisEditDate(t),
        UpstreamMeta::SocrataRowsUpdatedAt(t),
        UpstreamMeta::WdsReleaseTime(t),
        UpstreamMeta::LastModified("v2".into()),
        UpstreamMeta::Absent,
    ];
    let mut count = 0;
    for source in &sources {
        for metadata in &upstream {
            for state in &states {
                let m = &mut entry.manifest;
                m.retrieval = source.clone();
                m.upstream = metadata.clone();
                m.acquisition = state.clone();
                m.licence_evidence = LicenceEvidenceRef::Captured(archive.snapshots[1].id);
                m.published = Some(m.data_period.to);
                let raw = m.canonical_bytes();
                entry.id = Snapshot::seal(m.clone()).id();
                let decoded: PinnedManifest =
                    serde_json::from_slice(&serde_json::to_vec(&entry).unwrap()).unwrap();
                assert_eq!(decoded.manifest, entry.manifest);
                assert_eq!(decoded.manifest.canonical_bytes(), raw);
                assert_eq!(Snapshot::seal(decoded.manifest).id(), entry.id);
                count += 1;
            }
        }
    }
    assert_eq!(count, 60);
    eprintln!(
        "unchanged Cab fixture, two custody ids, {count} transport variants preserve canonical bytes"
    );
}

#[test]
fn archive_reader_rejects_substitution_and_unknown_fields() {
    let original: Value = serde_json::from_slice(REGISTER).unwrap();
    for path in [
        "/snapshots/0",
        "/snapshots/0/manifest",
        "/snapshots/0/manifest/retrieval/Archive",
        "/snapshots/0/manifest/data_period",
    ] {
        let mut changed = original.clone();
        changed.pointer_mut(path).unwrap()["unchecked"] = json!(true);
        assert!(
            serde_json::from_value::<RegisterArchive>(changed).is_err(),
            "accepted extra field at {path}"
        );
    }
    let mut changed = original;
    changed["snapshots"][0]["manifest"]["retrieved_at"] = json!(0);
    let parsed: RegisterArchive = serde_json::from_value(changed).unwrap();
    assert!(matches!(
        parsed.open(),
        Err(RegisterReadError::InvalidArchive)
    ));
    eprintln!(
        "unknown nested fields fail at decode and a well-formed substituted acquisition fails resealing"
    );
}
