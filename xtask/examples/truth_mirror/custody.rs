//! A real-default promotion and its byte-identical synthetic counterpart.
//! The separately authored Form 55 capture is a known-answer fixture. This
//! tests provenance and custody, not parser parity with a government filing.
use super::*;
use frr_core::{
    ids::{AnchorRef, IdemKey},
    lane::{LicenceLane, SchemaVersion},
    refusal::RefusalCode,
    time::{CivilDate, witness::RecordStamp},
};
use frr_src::{
    admission::*,
    check::*,
    custody::*,
    parse::{ParseRefusal, Parser},
    release::*,
};
use frr_store::{
    memory::MemoryStore,
    object::{BlobRef, BlobStore},
};

include!("../../tests/support/mirror_waybill.rs");

struct Month {
    system: u32,
    month: u32,
    digest: Digest,
}
impl CanonicalRow for Month {
    fn key(&self) -> Vec<u8> {
        [self.system.to_be_bytes(), self.month.to_be_bytes()].concat()
    }
    fn row_hash(&self) -> Digest {
        self.digest
    }
}

struct Form55(frr_src::SrcId);
impl Parser for Form55 {
    type Row = Month;

    fn source(&self) -> frr_src::SrcId {
        self.0.clone()
    }

    fn version(&self) -> ParserVersion {
        ParserVersion(Digest::hash(b"frr.fixture.form55.jsonlines/v1"))
    }
    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<Month>, ParseRefusal> {
        let bad = || ParseRefusal {
            code: RefusalCode::from_registered(201).unwrap(),
            row: None,
            detail: "invalid or repeated system-month".into(),
        };
        let [blob] = snapshot.manifest().raw.as_slice() else {
            return Err(bad());
        };
        let bytes = blobs.read(blob).ok_or_else(bad)?;
        let body = bytes.strip_suffix(b"\n").ok_or_else(bad)?;
        let period = &snapshot.manifest().data_period;
        let month = |day: CivilDate| i64::from(day.year()) * 100 + i64::from(day.month());
        let months = month(period.from)..=month(period.to);
        let mut keys = BTreeSet::new();
        let mut rows = Vec::new();
        for line in body.split(|b| *b == b'\n') {
            let item: SystemMonth = serde_json::from_slice(line).map_err(|_| bad())?;
            if !(1..=12).contains(&(item.month % 100))
                || !months.contains(&i64::from(item.month))
                || !keys.insert((item.system, item.month))
            {
                return Err(bad());
            }
            rows.push(Month {
                system: item.system,
                month: item.month,
                digest: Digest::hash(&serde_json::to_vec(&item).map_err(|_| bad())?),
            });
        }
        Ok(CanonicalTable::new(rows))
    }
}

impl Shortline {
    pub(super) fn admit(&self) -> Probe<Value> {
        let rendered = self.system_report()?;
        let schema = rendered.rule().schema.clone();
        let expected = sample(Series::TrainMiles);
        let mut bytes = Vec::new();
        for row in expected["expected"]
            .as_array()
            .ok_or("missing monthly control")?
        {
            checked("control bytes", serde_json::to_writer(&mut bytes, row))?;
            bytes.push(b'\n');
        }
        let captured = Captured(bytes);
        let snap = dated_acquisition(
            &captured.0,
            schema.clone(),
            DataPeriod {
                from: CivilDate::new(2026, 3, 1).unwrap(),
                to: CivilDate::new(2026, 3, 31).unwrap(),
            },
        );
        let parser = Form55(schema.source.clone());
        let parsed = checked("Form 55 control", parser.parse(&snap, &captured))?;
        let interp = Interpretation {
            snapshot: snap.id(),
            parser: parser.version(),
            schema: schema.clone(),
            canonical: parsed.digest,
        };
        let real = checked("control admission", AdmissionReceipt::admit(parts(&interp)))?;
        let importer = SyntheticImport::new(self.origin(), schema);
        let (synth, actual) = checked(
            "synthetic import",
            importer.admit(&rendered, &snap, &parser, parts(&interp)),
        )?;
        let mut store = MemoryStore::new();
        let scope = DefaultScope("form55/system-month".into());
        let roster = Roster::default().version();
        let promote = |store: &mut MemoryStore, receipt: &AdmissionReceipt, predecessor, key| {
            let manifest = ReleaseSetManifest {
                contract: ReleaseSetContractRef(d(82)),
                members: BTreeMap::from([(MemberRole::Form55TrainMiles, receipt.id())]),
                coherence: CoherenceReceiptRef(d(83)),
                expected_predecessor: predecessor,
                expected_roster: roster,
            };
            advance_head(
                store,
                &scope,
                EligibleRelease::for_default(&manifest, &[receipt])?,
                predecessor,
                roster,
                &[],
                IdemKey::from_digest(d(key)),
            )
        };
        let first = checked("positive promotion", promote(&mut store, &real, None, 84))?;
        let before = checked("initial head", read_head(&store, &scope))?;
        // A distinct idempotency key and the actual predecessor prevent
        // replay or a stale CAS from explaining this refusal.
        let result = promote(&mut store, &synth, Some(first.head), 85);
        let after = checked("final head", read_head(&store, &scope))?;
        let code = RefusalCode::from_registered(254).ok_or("missing RC-254")?;
        let refused = result
            == Err(ReleaseFault::Ineligible(
                EligibilityError::SyntheticOfferedAsReal { code: Some(code) },
            ));
        Ok(
            json!({"source":"known-answer fixture","control_advanced":before.state.head==Some(first.head),
            "same_bytes":captured.0==rendered.payload(),"same_table":actual.canonical==interp.canonical,
            "same_interpretation":actual==interp,"table":parsed.digest.0,
            "distinct_admissions":synth.id()!=real.id(),
            "origin_retained":synth.origin()==OriginBinding::Synthetic(self.origin()),
            "rc254":refused,"head_unchanged":before==after}),
        )
    }
}

#[test]
fn canonical_month_needs_a_unique_key_and_the_captured_period() {
    let form = bind(Series::TrainMiles, &[CUT]);
    let parse = |bytes: Vec<u8>, month| {
        let date = CivilDate::new(2026, month, 1).unwrap();
        let snapshot = dated_acquisition(
            &bytes,
            form.contract().schema.clone(),
            DataPeriod {
                from: date,
                to: date,
            },
        );
        Form55(form.contract().schema.source.clone()).parse(&snapshot, &Captured(bytes))
    };
    let line = format!("{}\n", sample(Series::TrainMiles)["expected"][0]);
    let bytes = line.as_bytes();
    assert_eq!(parse(bytes.to_vec(), 3).unwrap().rows.len(), 1);
    assert!(parse([bytes, bytes].concat(), 3).is_err());
    assert!(parse(bytes.to_vec(), 4).is_err());
    assert!(parse(bytes[..bytes.len() - 1].to_vec(), 3).is_err());
    eprintln!("Form 55 control parsed once, duplicate, wrong month and unterminated row refused");
}
