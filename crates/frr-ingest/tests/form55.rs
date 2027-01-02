//! BD-0032.4 cases 7–9. The 29 original data records of 8wvp-gjhh cover
//! every observed reporting class, affiliates, missing identifiers and
//! repeated reporters across years. Expected rows and Merkle root were
//! calculated separately with Python csv, named columns and b3sum.
use frr_core::{
    lane::LicenceLane,
    time::{CivilDate, UtcMillis},
};
use frr_ingest::{
    BlobRef, BlobStore, Parser, Snapshot,
    form55::{self, Class, Form55Parser, RequestedSupport},
    golden::Golden,
};
use frr_src::custody::{
    AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
    UpstreamMeta,
};

const INPUT: &str = include_str!("../../../fixtures/ingest/SRC-US-028/1.0/input.csv");
const ROWS: &str = include_str!("../../../fixtures/ingest/SRC-US-028/1.0/expected_rows.jsonl");
const DIGEST: &str = include_str!("../../../fixtures/ingest/SRC-US-028/1.0/expected.digest");

#[test]
fn form55_support_typed() {
    let table = form55::interpret(INPUT.as_bytes()).unwrap();
    for row in &table.rows {
        let request = RequestedSupport::ReportingSystemMonth(&row.support);
        assert_eq!(row.at_support(request).unwrap().total_minus_parts(), 0);
        for scope in [
            RequestedSupport::County,
            RequestedSupport::State,
            RequestedSupport::Corridor,
        ] {
            assert!(row.at_support(scope).is_err());
        }
    }
    let month = |code| {
        table
            .rows
            .iter()
            .find(|r| r.support.railroad == code && r.support.year == 2025 && r.support.month == 12)
            .unwrap()
    };
    let (bnsf, laj) = (month("BNSF"), month("LAJ"));
    assert_eq!(laj.parent_code.as_deref(), Some("BNSF"));
    assert_eq!(laj.individual_class, Some(Class::III));
    assert_eq!(laj.reporting_class, Some(Class::I));
    let request = RequestedSupport::ReportingSystemMonth(&bnsf.support);
    assert!(laj.at_support(request).is_err());
    let m = bnsf.at_support(request).unwrap();
    assert_eq!(
        (
            m.freight_train_miles,
            m.yard_switching_miles,
            m.employee_hours
        ),
        (11_531_314, 1_027_229, 4_880_596)
    );
    let mut other = bnsf.support.clone();
    other.month -= 1;
    assert!(
        bnsf.at_support(RequestedSupport::ReportingSystemMonth(&other))
            .is_err()
    );
    eprintln!(
        "{} reporting system-months, all spatial queries refused. BNSF {m:?}",
        table.rows.len()
    );
}

#[test]
fn form55_county_provenance() {
    use frr_ingest::CanonicalRow;
    let table = form55::interpret(INPUT.as_bytes()).unwrap();
    let mut altered = INPUT.to_string();
    let n = altered.matches("TARRANT").count();
    assert!(n > 0);
    altered = altered.replace("TARRANT", "OTHER COUNTY");
    let changed = form55::interpret(altered.as_bytes()).unwrap();
    assert_ne!(table.digest, changed.digest);
    let mut differences = 0;
    for (before, after) in table.rows.iter().zip(&changed.rows) {
        assert_eq!(before.key(), after.key());
        let req = RequestedSupport::ReportingSystemMonth(&before.support);
        assert_eq!(before.at_support(req), after.at_support(req));
        if before.provenance != after.provenance {
            assert_eq!(before.provenance.county, "TARRANT");
            differences += 1;
        }
    }
    assert_eq!(differences, n);
    assert!(
        table
            .rows
            .iter()
            .any(|r| r.provenance.county_code.is_none())
    );
    let missing = table
        .rows
        .iter()
        .find(|r| r.support.railroad == "NATL")
        .unwrap();
    assert_eq!(missing.railroad_name, None);
    assert_eq!(missing.parent_code, None);
    assert_eq!(missing.reporting_class, None);
    eprintln!("{n} changed county labels, no key or measure changed");
}

#[test]
fn form55_golden() {
    let golden = Golden::load(DIGEST, ROWS).unwrap();
    let mut lines = INPUT.lines();
    let head = lines.next().unwrap();
    let reversed = format!(
        "{head}\r\n{}\r\n",
        lines.rev().collect::<Vec<_>>().join("\r\n")
    );
    for bytes in [INPUT, &reversed] {
        let table = form55::interpret(bytes.as_bytes()).unwrap();
        assert_eq!(table.rows.len(), 29);
        golden.check(&table).unwrap();
        eprintln!(
            "{} original rows, typed root {}",
            table.rows.len(),
            table.digest.0
        );
    }
}

#[test]
fn no_numeric_repair_or_duplicate_month_and_no_diagnostic_echo() {
    let header = form55::HEADER.join(",");
    let mut row = INPUT
        .lines()
        .nth(1)
        .unwrap()
        .split(',')
        .map(str::to_owned)
        .collect::<Vec<_>>();
    assert_eq!(row.len(), 34);
    let parse = |fields: &[String]| {
        form55::interpret(format!("{header}\n{}\n", fields.join(",")).as_bytes())
    };
    for (i, value) in [
        (0, ""),
        (2, "13"),
        (3, "0099"),
        (8, "-1"),
        (10, "12.50"),
        (12, ""),
        (13, "18446744073709551616"),
        (22, "untrusted class"),
    ] {
        let mut dirty = row.clone();
        dirty[i] = value.into();
        let err = parse(&dirty).unwrap_err();
        assert_eq!(err.row, Some(2));
        assert_eq!(err.detail, form55::HEADER[i]);
    }
    assert!(form55::interpret(INPUT.replacen("Total Miles", "Miles", 1).as_bytes()).is_err());
    let twice = format!("{INPUT}{}\n", row.join(","));
    assert_eq!(
        form55::interpret(twice.as_bytes()).unwrap_err().row,
        Some(31)
    );
    row[20] = "\"two,\nlines\"".into();
    row[12] = "529".into();
    let table = parse(&row).unwrap();
    let kept = &table.rows[0];
    let measures = kept
        .at_support(RequestedSupport::ReportingSystemMonth(&kept.support))
        .unwrap();
    assert_eq!(measures.total_minus_parts(), 1);
    eprintln!("schema, lengths, duplicated month and raw discrepancy checked");
}

struct Input(Vec<Vec<u8>>);
impl BlobStore for Input {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        self.0
            .iter()
            .find(|bytes| BlobRef::for_bytes(bytes) == *blob)
            .cloned()
    }
}

#[test]
fn full_capture_requires_matching_dataset_metadata_and_cut() {
    let metadata = serde_json::json!({
        "id":"8wvp-gjhh", "rowsUpdatedAt":1_795_936_108_i64,
        "columns":form55::HEADER.iter().map(|name| serde_json::json!({"name":name})).collect::<Vec<_>>(),
    });
    let parts = Input(vec![
        metadata.to_string().into_bytes(),
        INPUT.as_bytes().to_vec(),
    ]);
    let mut manifest = AcquisitionManifest {
        source: Form55Parser.source(),
        entry_version: 1,
        schema: form55::schema(),
        retrieved_at: UtcMillis::new(1_796_017_504_172),
        retrieval: Retrieval::Archive {
            origin: "test, metadata reconstructed".into(),
        },
        raw: parts.0.iter().map(|b| BlobRef::for_bytes(b)).collect(),
        upstream: UpstreamMeta::SocrataRowsUpdatedAt(UtcMillis::new(1_795_936_108_000)),
        published: None,
        data_period: DataPeriod {
            from: CivilDate::new(2021, 8, 1).unwrap(),
            to: CivilDate::new(2026, 8, 31).unwrap(),
        },
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::Complete {
            pinned_cut: UtcMillis::new(1_795_936_108_000),
        },
    };
    let parse = |m| Form55Parser.parse(&Snapshot::seal(m), &parts);
    Golden::load(DIGEST, ROWS)
        .unwrap()
        .check(&parse(manifest.clone()).unwrap())
        .unwrap();
    manifest.upstream = UpstreamMeta::WdsReleaseTime(UtcMillis::new(1_795_936_108_000));
    assert!(parse(manifest.clone()).is_err());
    manifest.upstream = UpstreamMeta::SocrataRowsUpdatedAt(UtcMillis::new(1_795_936_108_001));
    assert!(parse(manifest.clone()).is_err());
    manifest.upstream = UpstreamMeta::SocrataRowsUpdatedAt(UtcMillis::new(1_795_936_108_000));
    manifest.raw.reverse();
    assert!(parse(manifest).is_err());
    eprintln!("metadata cut in seconds bound to manifest in milliseconds and CSV column order");
}
