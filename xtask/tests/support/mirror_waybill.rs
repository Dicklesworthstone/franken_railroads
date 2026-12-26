// The same admission controls for fixture captures in the disclosure
// boundary tests and the complete Shortline integration. These snapshots
// are not source-parity evidence or measurements of actual reporting lag.
struct Captured(Vec<u8>);
impl BlobStore for Captured {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        (*blob == BlobRef::for_bytes(&self.0)).then(|| self.0.clone())
    }
}

fn dated_acquisition(bytes: &[u8], schema: SchemaVersion, data_period: DataPeriod) -> Snapshot {
    let day = CivilDate::new(2026, 12, 1).unwrap();
    Snapshot::seal(AcquisitionManifest {
        source: schema.source.clone(),
        entry_version: 1,
        schema,
        retrieved_at: UtcMillis::new(1_796_464_800_000),
        retrieval: Retrieval::Archive {
            origin: "known-answer fixture".into(),
        },
        raw: vec![BlobRef::for_bytes(bytes)],
        upstream: UpstreamMeta::Absent,
        published: Some(day),
        data_period,
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    })
}

fn parts(interp: &Interpretation) -> AdmissionParts {
    let stat = DriftStat {
        value: DriftValue::Count(0),
        threshold: DriftValue::Count(1),
        reference: None,
    };
    AdmissionParts {
        interpretation: interp.id(),
        drift: DriftVerdict {
            checks: DriftKind::ALL
                .iter()
                .map(|k| (*k, DriftCheck::Clear { stat: stat.clone() }))
                .collect(),
            detectors: DetectorSetVersion(d(65)),
            semantic_mode: SemanticMonitorMode::Heuristic {
                sensitivity_label: "fixture".into(),
            },
        },
        completeness: CompletenessVerdict {
            expected: ExtentDigest(d(66)),
            observed: ExtentDigest(d(66)),
            disposition: Completeness::Complete,
        },
        frozen_readers: vec![],
        roster: Roster::default().version(),
        read_policy: ReadPolicyRef(d(67)),
        anchor: RecordStamp::new_checked(
            UtcMillis::new(1_796_464_800_000),
            AnchorRef::from_digest(d(68)),
        ),
        // Deliberately claim a real origin. Only the scoped importer
        // sets this field on a synthetic admission.
        origin: OriginBinding::Real {
            custody: interp.snapshot,
        },
        prev: None,
        uses: ["calibrate", "validate", "monitor"]
            .into_iter()
            .map(String::from)
            .collect(),
    }
}
