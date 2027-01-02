//! The checked workbook and fixture-only gate shared by both Cab test hosts.
#[path = "../../../frr-ingest/tests/support/r1.rs"]
pub(super) mod source;
use super::{
    admission,
    cases::{self, hash},
};
use frr_claim::{AsOf, InformationCut};
use frr_core::time::{CivilDate, UtcMillis};
use frr_ingest::{CommittedSnapshots, Interpretation, Parser, TableDigest, r1};
use frr_net::{
    coverage,
    parity::READ_SCOPE,
    rights::parity::{self, Binding, FilingPin, Roster},
    schema::{ClaimId, ProjectionRequest},
};
use frr_src::admission::{AdmissionId, ReadGate};
use serde_json::Value;

pub(super) const USES: &[&str] = &[READ_SCOPE, coverage::READ_SCOPE, parity::READ_SCOPE];

pub(super) struct Book {
    store: CommittedSnapshots,
    pub(super) reading: Interpretation,
    gate: ReadGate,
    pub(super) id: AdmissionId,
    pub(super) known: UtcMillis,
    pub(super) roster: Roster,
}

impl Book {
    pub(super) fn new() -> Self {
        let mut store = CommittedSnapshots::default();
        let workbook = source::filing();
        // The workbook arrived after both fixture layers. An earlier
        // network read must not have access to this comparison.
        let known = UtcMillis::new(workbook.manifest().retrieved_at.get() + 1);
        let snapshot = store.commit(workbook, &source::Raw(source::EXCEL)).unwrap();
        let reading = Interpretation {
            snapshot,
            parser: r1::StbParser.version(),
            schema: r1::schema(),
            canonical: TableDigest(
                include_str!("../../../../fixtures/ingest/SRC-US-032/1.0/expected.digest")
                    .trim()
                    .parse()
                    .unwrap(),
            ),
        };
        let mut gate = ReadGate::default();
        let id = register(&mut gate, reading.clone(), &[parity::READ_SCOPE], known);
        let bytes = include_bytes!("../../../../fixtures/net/rights/bnsf-2025.json");
        let doc: Value = serde_json::from_slice(bytes).unwrap();
        assert_eq!(doc["snapshot"], snapshot.0.to_string());
        let roster = Roster {
            respondent: "BNSF".into(),
            year_end: CivilDate::new(2025, 12, 31).unwrap(),
            revision: doc["revision"].as_str().unwrap().parse().unwrap(),
            authority: ClaimId::from_digest(hash(bytes)),
            bindings: vec![Binding {
                mark: "BNSF".into(),
                respondent: "BNSF".into(),
                from: CivilDate::new(2025, 1, 1).unwrap(),
                until: CivilDate::new(2026, 1, 1).unwrap(),
                arcs: Default::default(),
                evidence: ClaimId::from_digest(hash(doc["bindings"][0].to_string().as_bytes())),
            }],
        };
        Self {
            store,
            reading,
            gate,
            id,
            known,
            roster,
        }
    }
    pub(super) fn at(&self, offset: i64) -> ProjectionRequest {
        let mut req = cases::request();
        req.as_of = AsOf::new(
            req.as_of.anchor(),
            UtcMillis::new(self.known.get() + offset),
            InformationCut::TwinRecord,
            None,
        );
        req
    }
    pub(super) fn pin(&self) -> FilingPin<'_> {
        FilingPin {
            store: &self.store,
            gate: &self.gate,
            path: "open/r1",
            snapshot: self.reading.snapshot,
            admission: self.id,
        }
    }
}

pub(super) fn register(
    gate: &mut ReadGate,
    reading: Interpretation,
    uses: &[&str],
    known: UtcMillis,
) -> AdmissionId {
    let receipt = admission::scoped_at(reading.id(), reading.snapshot, uses, known);
    let id = receipt.id();
    gate.add(receipt, reading);
    id
}
