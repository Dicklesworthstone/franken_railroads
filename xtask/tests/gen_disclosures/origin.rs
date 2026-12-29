//! The control is a separately authored Form 55 fixture. "Real" denotes
//! its custody path in the test, never a claim of publisher provenance.
use super::*;
use frr_core::refusal::RefusalCode;
use frr_src::{
    SnapshotId, SrcId,
    parse::{CanonicalDecoder, JsonRow, ParseRefusal},
};
use std::cell::{Cell, OnceCell};

// Rule 34 keeps the WP-07 query service out of this test. Cache only the
// decoded table by immutable snapshot and parser. Every hit still goes
// through the production scoped importer, admission and consumer read gate.
struct Warm {
    decoder: CanonicalDecoder,
    cached: OnceCell<(SnapshotId, CanonicalTable<JsonRow>)>,
    hits: Cell<usize>,
}

impl Parser for Warm {
    type Row = JsonRow;

    fn source(&self) -> SrcId {
        self.decoder.source()
    }
    fn version(&self) -> ParserVersion {
        self.decoder.version()
    }

    fn parse(
        &self,
        snap: &Snapshot,
        store: &dyn BlobStore,
    ) -> Result<CanonicalTable<JsonRow>, ParseRefusal> {
        if let Some((id, table)) = self.cached.get()
            && *id == snap.id()
            && snap.verify()
            && let [blob] = snap.manifest().raw.as_slice()
            && store
                .read(blob)
                .is_some_and(|b| BlobRef::for_bytes(&b) == *blob)
            && table.verify()
        {
            self.hits.set(self.hits.get() + 1);
            return Ok(table.clone());
        }
        let table = self.decoder.parse(snap, store)?;
        self.cached.get_or_init(|| (snap.id(), table.clone()));
        Ok(table)
    }
}

fn importer(r: &Reading) -> SyntheticImport {
    let OriginBinding::Synthetic(expected) = r.admission.origin() else {
        panic!("lost origin at first import")
    };
    SyntheticImport::new(expected, r.interpretation.schema.clone())
}

fn denied(receipt: &AdmissionReceipt, target: ReadTarget) {
    let code = RefusalCode::from_registered(254).unwrap();
    assert_eq!(
        eligible(receipt, target),
        Err(EligibilityError::SyntheticOfferedAsReal { code: Some(code) })
    );
}

#[test]
fn byte_identical_real_synthetic_eligibility() {
    let s = Series::TrainMiles;
    let r = known(s);
    let bytes = format!("{}\n", sample(s)["expected"][0]).into_bytes();
    assert_eq!(bytes, r.batch.payload());
    let snap = acquisition(&bytes, r.interpretation.schema.clone());
    assert_eq!(snap.id(), r.interpretation.snapshot);
    let captured = Captured(bytes);
    let mut controls = Vec::new();
    for synthetic_first in [false, true] {
        let parser = Warm {
            decoder: decoder::registered(s, r.batch.rule()),
            cached: OnceCell::new(),
            hits: Cell::new(0),
        };
        let mut gate = ReadGate::default();
        let mut receipts = Vec::new();
        for synthetic in [synthetic_first, !synthetic_first] {
            let (receipt, interp) = if synthetic {
                importer(&r)
                    .admit(&r.batch, &snap, &parser, parts(&r.interpretation))
                    .unwrap()
            } else {
                let table = parser.parse(&snap, &captured).unwrap();
                let interp = Interpretation {
                    snapshot: snap.id(),
                    parser: parser.version(),
                    schema: r.batch.rule().schema.clone(),
                    canonical: table.digest,
                };
                (AdmissionReceipt::admit(parts(&interp)).unwrap(), interp)
            };
            assert_eq!(interp, r.interpretation);
            assert_eq!(
                parser.hits.get(),
                receipts.len(),
                "second origin must reuse the decoded table"
            );
            if synthetic {
                assert_eq!(receipt, r.admission);
                denied(&receipt, ReadTarget::RealDefaultHead);
                denied(&receipt, ReadTarget::RealCut(frr_src::Role::Validate));
                denied(&receipt, ReadTarget::RealMonitor);
            } else {
                assert_ne!(receipt.id(), r.admission.id());
                eligible(&receipt, ReadTarget::RealDefaultHead).unwrap();
                eligible(&receipt, ReadTarget::RealCut(frr_src::Role::Validate)).unwrap();
                eligible(&receipt, ReadTarget::RealMonitor).unwrap();
            }
            receipts.push(receipt.id().0);
            gate.add(receipt, interp);
        }
        let path = "store/open/raw/month";
        let real = gate
            .read_for(path, snap.id(), "monitor", ReadTarget::RealMonitor)
            .unwrap();
        let synthetic = gate
            .read_for(
                path,
                snap.id(),
                "monitor",
                ReadTarget::Synthetic(r.batch.origin().run_namespace),
            )
            .unwrap();
        assert_eq!(synthetic, &r.admission);
        assert_eq!(real.origin(), OriginBinding::Real { custody: snap.id() });
        assert_eq!(synthetic.interpretation(), real.interpretation());
        controls.push(
            json!({"synthetic_first":synthetic_first,"hits":parser.hits.get(),"order":receipts}),
        );
    }
    record(
        "byte_identical_real_synthetic_eligibility",
        &[r],
        json!({"cache":controls,"rc":254}),
        &["cache_grants_origin"],
    );
}

#[test]
fn rewrap_monitor_outcome_fails() {
    let r = known(Series::Service);
    let raw = r.batch.payload();
    let snap = acquisition(&raw, r.batch.rule().schema.clone());
    let decoder = decoder::registered(Series::Service, r.batch.rule());
    let mut relabeled = parts(&r.interpretation);
    relabeled.uses = ["monitor".to_string()].into_iter().collect();
    assert_eq!(relabeled.origin, OriginBinding::Real { custody: snap.id() });
    let (attempt, interp) = importer(&r)
        .admit(&r.batch, &snap, &decoder, relabeled)
        .unwrap();
    assert!(attempt.admits_use("monitor"));
    assert_eq!(attempt.origin(), r.admission.origin());
    denied(&attempt, ReadTarget::RealMonitor);
    let mut gate = ReadGate::default();
    gate.add(attempt, interp);
    let path = "store/open/raw/outcome";
    assert!(
        gate.read_for(path, snap.id(), "monitor", ReadTarget::RealMonitor)
            .is_err()
    );
    assert!(
        gate.read_for(
            path,
            snap.id(),
            "monitor",
            ReadTarget::Synthetic(r.batch.origin().run_namespace)
        )
        .is_ok()
    );
    record(
        "rewrap_monitor_outcome_fails",
        &[r],
        json!({"real_monitor_refusal":254}),
        &["real_origin_rewrap"],
    );
}
