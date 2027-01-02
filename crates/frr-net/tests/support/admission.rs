//! Shared identity, completeness and drift checks for fixture admissions.
use std::collections::BTreeSet;

use frr_core::digest::{ContentHash, Digest};
use frr_core::ids::AnchorRef;
use frr_core::key::SnapshotId;
use frr_core::time::UtcMillis;
use frr_core::time::witness::RecordStamp;
use frr_src::admission::*;
use frr_src::check::*;
use frr_src::custody::InterpretationId;

fn h(label: &str) -> ContentHash {
    Digest::hash(label.as_bytes())
}

pub const ADMITTED_AT: i64 = 1_796_464_800_000;

pub fn real(
    interpretation: InterpretationId,
    custody: SnapshotId,
    scope: &str,
) -> AdmissionReceipt {
    scoped(interpretation, custody, &[scope])
}

pub fn scoped(
    interpretation: InterpretationId,
    custody: SnapshotId,
    scopes: &[&str],
) -> AdmissionReceipt {
    scoped_at(interpretation, custody, scopes, UtcMillis::new(ADMITTED_AT))
}

pub fn scoped_at(
    interpretation: InterpretationId,
    custody: SnapshotId,
    scopes: &[&str],
    known: UtcMillis,
) -> AdmissionReceipt {
    let stat = DriftStat {
        value: DriftValue::Count(0),
        threshold: DriftValue::Count(1),
        reference: None,
    };
    AdmissionReceipt::admit(AdmissionParts {
        interpretation,
        drift: DriftVerdict {
            checks: DriftKind::ALL
                .iter()
                .map(|k| (*k, DriftCheck::Clear { stat: stat.clone() }))
                .collect(),
            detectors: DetectorSetVersion(h("detectors")),
            semantic_mode: SemanticMonitorMode::Heuristic {
                sensitivity_label: "default".into(),
            },
        },
        completeness: CompletenessVerdict {
            expected: ExtentDigest(h("extent")),
            observed: ExtentDigest(h("extent")),
            disposition: Completeness::Complete,
        },
        frozen_readers: vec![],
        roster: ReaderRosterVersion(h("roster")),
        read_policy: ReadPolicyRef(h("policy")),
        anchor: RecordStamp::new_checked(known, AnchorRef::from_digest(h("anchor"))),
        origin: OriginBinding::Real { custody },
        prev: None,
        uses: scopes
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<BTreeSet<_>>(),
    })
    .expect("all eight drift kinds")
}
