//! BD-0083.1. Canonical JSON fixtures only, no real-source adapter.
use frr_core::{
    lane::LicenceLane,
    refusal::RefusalCode,
    time::{CivilDate, UtcMillis},
};
use frr_src::{
    ColumnSpec, KeySpec, SchemaContract, SchemaVersion, SrcId,
    custody::*,
    parse::{CanonicalDecoder, Parser},
};
use frr_store::object::{BlobRef, BlobStore};

// Deliberately willing to return bytes under the wrong address. The
// interpreter must independently check the binding to the acquisition.
struct Bytes<'a>(&'a [u8]);
impl BlobStore for Bytes<'_> {
    fn read(&self, _: &BlobRef) -> Option<Vec<u8>> {
        Some(self.0.to_vec())
    }
}

fn version() -> SchemaVersion {
    SchemaVersion {
        source: SrcId::new("SRC-US-041").unwrap(),
        major: 1,
        minor: 0,
    }
}

fn snapshot(bytes: &[u8]) -> Snapshot {
    let day = CivilDate::new(2026, 12, 1).unwrap();
    Snapshot::seal(AcquisitionManifest {
        source: version().source,
        entry_version: 1,
        schema: version(),
        retrieved_at: UtcMillis::new(1_796_464_800_000),
        retrieval: Retrieval::Archive {
            origin: "canonical test fixture".into(),
        },
        raw: vec![BlobRef::for_bytes(bytes)],
        upstream: UpstreamMeta::Absent,
        published: Some(day),
        data_period: DataPeriod { from: day, to: day },
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    })
}

fn layout() -> SchemaContract {
    SchemaContract {
        columns: ["id", "ms"]
            .map(|name| ColumnSpec {
                name: name.into(),
                ty: "u64".into(),
                unit: (name == "ms").then(|| "ms".into()),
                nullable: name == "ms",
                null_tokens: vec![],
            })
            .to_vec(),
        keys: vec![KeySpec {
            fields: vec!["id".into()],
            unique_within: "snapshot".into(),
        }],
        ..SchemaContract::default()
    }
}

#[test]
fn parser_binds_units_keys_and_missing_values() {
    let p = CanonicalDecoder::register(version(), vec![layout()]).unwrap();
    let mut changed = layout();
    changed.columns[1].unit = Some("s".into());
    let seconds = CanonicalDecoder::register(version(), vec![changed]).unwrap();
    assert_ne!(seconds.version(), p.version());
    let a = b"{\"id\":1,\"ms\":null}\n";
    let b = b"{\"id\":2,\"ms\":0}\n";
    let read = |bytes: &[u8]| p.parse(&snapshot(bytes), &Bytes(bytes)).unwrap();
    let forward = read(&[a.as_slice(), b].concat());
    let backward = read(&[b.as_slice(), a].concat());
    assert!(forward.verify() && backward.verify());
    assert_eq!(forward.digest, backward.digest);
    assert!(forward.rows[0].value()["ms"].is_null());
    assert_eq!(forward.rows[1].value()["ms"], 0);
    assert_ne!(read(a).digest, read(b"{\"id\":1,\"ms\":0}\n").digest);
    eprintln!(
        "unit-specific parser versions, null vs zero and row order checked {:?}",
        forward.digest
    );
}

#[test]
fn ambiguity_extra_columns_and_unbound_bytes_refused() {
    assert!(CanonicalDecoder::register(version(), vec![layout(), layout()]).is_err());
    let mut unknown = layout();
    unknown.keys[0].fields = vec!["absent".into()];
    assert!(CanonicalDecoder::register(version(), vec![unknown]).is_err());
    let p = CanonicalDecoder::register(version(), vec![layout()]).unwrap();
    let good = b"{\"id\":1,\"ms\":2}\n";
    for bad in [
        r#"{"id":1,"ms":4}"#,
        r#"{"id":2,"ms":1.25}"#,
        r#"{"id":2,"ms":-1}"#,
        r#"{"id":2,"ms":2,"private_price":9000}"#,
        r#"{"id":2,"ms":1,"ms":2}"#,
        r#"{"id":2}"#,
        r#"{"id":null,"ms":2}"#,
        r#"{"id":2,"ms":"2"}"#,
    ] {
        let bytes = [good.as_slice(), bad.as_bytes(), b"\n"].concat();
        let refusal = p.parse(&snapshot(&bytes), &Bytes(&bytes)).unwrap_err();
        assert_eq!(refusal.row, Some(2));
        assert_eq!(refusal.code, RefusalCode::from_registered(275).unwrap());
        assert!(!refusal.detail.contains("9000"));
    }
    let snap = snapshot(good);
    assert!(p.parse(&snap, &Bytes(b"{\"id\":2,\"ms\":2}\n")).is_err());
    let other = SchemaVersion {
        minor: 1,
        ..version()
    };
    assert!(
        CanonicalDecoder::register(other, vec![layout()])
            .unwrap()
            .parse(&snap, &Bytes(good))
            .is_err()
    );
    let truncated = &good[..good.len() - 1];
    assert!(p.parse(&snapshot(truncated), &Bytes(truncated)).is_err());
    eprintln!("second-row RC-275, schema, final newline and raw byte substitutions refused");
}
