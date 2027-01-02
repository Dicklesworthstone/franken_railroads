//! BD-0032.3. Re-read the independently pinned goldens, then align a
//! single actual CPKC filing week across three different publication clocks.

use std::fs;
use std::path::Path;

use frr_core::time::{CivilDate, UtcMillis};
use frr_ingest::{
    BlobRef, CanonicalRow, CanonicalTable,
    agtransport::{self, MirrorInterpreted, Role},
    carrier::{self, CarrierInterpreted},
    dwell::{self, Cut, Fault, Key, Series},
    ep724::{Days, Period, PeriodBasis, ReportKind, Revision, ValueState},
    golden::Golden,
    portal::{self, PortalInterpreted, TypedDates},
};
use serde::Serialize;

const CARRIER: &[u8] = include_bytes!("../../../fixtures/ingest/SRC-US-041/2.0/input.xlsx");

// Week-0 SHA-256 addresses of the two unmodified exports. dwell.csv
// retains the header and all eleven CPKC item 2 records for the week
// ending 2025-05-09, in input order, with LF record terminators.
// STB average-terminal-dwell-time, processed 2026-11-20T01:00:38Z
// c4368b6526209d3429d8b74fadedfc2e445a05cbe31563b2d5ef5b57b571fb79
const PORTAL: &str = include_str!("../../../fixtures/ingest/SRC-US-042/1.0/dwell.csv");
const PROCESSED: i64 = 1_795_136_438_000;
// USDA 9z94-b4fw, rowsUpdatedAt 1795098168
// f8fa88635a357aa92c1cfd731277bc64b12ccb3c607c4be57a94da7bff6c75d8
const USDA: &str = include_str!("../../../fixtures/ingest/SRC-US-043/1.0/dwell.csv");
const UPDATED: i64 = 1_795_098_168_000;

fn golden<R: CanonicalRow + Serialize>(dir: &str, table: &CanonicalTable<R>) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/ingest")
        .join(dir);
    let digest = fs::read_to_string(path.join("expected.digest")).unwrap();
    let rows = fs::read_to_string(path.join("expected_rows.jsonl")).unwrap();
    assert!(!table.rows.is_empty(), "{dir}");
    Golden::load(&digest, &rows)
        .unwrap()
        .check(table)
        .unwrap_or_else(|e| panic!("{dir} {e:?}"));
    println!(
        "{dir} checked {} rows against {}",
        table.rows.len(),
        digest.trim()
    );
}

#[test]
fn golden_per_source() {
    golden("SRC-US-041/2.0", &carrier::carrier(CARRIER).unwrap().table);
    let csv = |dir: &str| {
        fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/ingest")
                .join(dir)
                .join("input.csv"),
        )
        .unwrap()
    };
    for (dir, cut) in [
        ("SRC-US-042/1.0", 1_795_137_174_000),
        ("SRC-US-042/2.0", 1_795_136_429_000),
    ] {
        golden(
            dir,
            &portal::portal(&csv(dir), UtcMillis::new(cut))
                .unwrap()
                .table,
        );
    }
    for d in &agtransport::DATASETS {
        let dir = format!("{}/1.0", d.src);
        let bytes = csv(&dir);
        match d.src {
            "SRC-US-050" => golden(&dir, &agtransport::auction_bids(&bytes).unwrap()),
            "SRC-US-051" => golden(&dir, &agtransport::fuel_surcharges(&bytes).unwrap()),
            _ => golden(&dir, &agtransport::mirror(d, &bytes, None).unwrap().table),
        }
    }
}

#[test]
fn overlap_roles() {
    let mirrors = agtransport::mirrors()
        .map(|d| (d.src, d.role))
        .collect::<Vec<_>>();
    let expected = [
        ("SRC-US-043", 2),
        ("SRC-US-044", 1),
        ("SRC-US-045", 5),
        ("SRC-US-046", 3),
        ("SRC-US-047", 10),
        ("SRC-US-048", 9),
        ("SRC-US-049", 11),
    ];
    assert_eq!(
        mirrors,
        expected.map(|(src, item)| (src, Role::Mirror { item }))
    );
    for src in ["SRC-US-050", "SRC-US-051"] {
        let d = agtransport::dataset(src).unwrap();
        assert_eq!(d.role, Role::Calibrate);
        assert!(agtransport::mirror(d, USDA.as_bytes(), None).is_err());
    }
    println!("Checked seven EP 724 series and two Calibrate exclusions {mirrors:?}");
}

fn may(day: u8) -> CivilDate {
    CivilDate::new(2025, 5, day).unwrap()
}

fn portal_at(bytes: &str, cut: i64) -> PortalInterpreted {
    portal::portal(bytes.as_bytes(), UtcMillis::new(cut)).unwrap()
}

fn mirror(bytes: &str) -> MirrorInterpreted {
    agtransport::mirror(
        agtransport::dataset("SRC-US-043").unwrap(),
        bytes.as_bytes(),
        Some(UtcMillis::new(UPDATED)),
    )
    .unwrap()
}

fn week() -> (CarrierInterpreted, PortalInterpreted, MirrorInterpreted) {
    (
        carrier::carrier(CARRIER).unwrap(),
        portal_at(PORTAL, PROCESSED),
        mirror(USDA),
    )
}

#[test]
fn shared_cell_key() {
    let (c, p, m) = week();
    for (input, digest) in [
        (
            PORTAL,
            "f05caa2c8a40c51b3731f0f01ff4a730312d9da696d085dfa029515d1f2147bf",
        ),
        (
            USDA,
            "adca3dff0cd17e0b375398d4487de0ffda43fd00e70e2417dfa26c7e3fd924e7",
        ),
    ] {
        assert_eq!(
            BlobRef::for_bytes(input.as_bytes())
                .content_hash()
                .to_string(),
            digest
        );
    }
    let rows = dwell::index(&c, &p, &m, may(14)).unwrap();
    let key = Key {
        cut: Cut {
            workbook: BlobRef::for_bytes(CARRIER),
            portal_input: BlobRef::for_bytes(PORTAL.as_bytes()),
            processed: UtcMillis::new(PROCESSED),
            mirror_table: m.table.digest,
            updated_at_ms: UPDATED,
            submitted: may(14),
        },
        reporter: "CPKC".into(),
        series: Series::Terminal("BENSENVILLE".into()),
        occurrence: 1,
        segment: 1,
        period: Period {
            basis: PeriodBasis::SaturdayFriday,
            days: Days {
                start: may(3),
                end: may(10),
            },
        },
        filed: None,
        gap: None,
    };
    let cell = &rows[&key];
    let legacy = cell.carrier.unwrap();
    let portal = cell.portal.unwrap();
    let usda = cell.mirror.unwrap();
    assert_eq!(legacy.value, ValueState::Value("22.951946".into()));
    assert_eq!(legacy.value, portal.value);
    assert_eq!(usda.value, ValueState::Value("22.95".into()));
    assert_eq!(
        legacy.key.revision,
        Revision::Carrier {
            workbook: key.cut.workbook
        }
    );
    assert_eq!(
        portal.key.revision,
        Revision::Portal {
            processed: key.cut.processed
        }
    );
    assert_eq!(usda.key.revision, Revision::Mirror { submitted: may(14) });
    for raw in [&legacy.key, &portal.key, &usda.key] {
        assert_eq!(raw.period, key.period);
        assert_eq!(raw.reporter, key.reporter);
        assert_eq!(raw.kind, ReportKind::Weekly);
        assert_eq!(raw.item, 2);
        assert_eq!(raw.series[1].to_ascii_uppercase(), "BENSENVILLE");
    }
    assert_eq!(rows.len(), 13);
    let mut complete = 0;
    for (k, r) in &rows {
        let presence = (r.carrier.is_some(), r.portal.is_some(), r.mirror.is_some());
        match &k.series {
            Series::Terminal(t) if matches!(t.as_str(), "LAREDO" | "SHREVEPORT") => {
                assert_eq!(presence, (false, false, true))
            }
            Series::Terminal(t) if matches!(t.as_str(), "LAREDO YARD" | "SHREVEPORT YARD") => {
                assert_eq!(presence, (true, true, false))
            }
            _ => {
                assert_eq!(presence, (true, true, true), "{k:?}");
                complete += 1;
            }
        }
    }
    assert_eq!(complete, 9);
    assert!(rows.keys().any(|k| k.series == Series::System));
    println!(
        "Three native revisions share {key:?}. Eight terminal candidates and system, four unmatched labels."
    );
}

#[test]
fn period_basis_typed_dates_perimeter_segment_gap_and_ordinal_do_not_disappear() {
    let (c, p, m) = week();
    let split = |changed: &PortalInterpreted| {
        let rows = dwell::index(&c, changed, &m, may(14)).unwrap();
        let mut separate = 0;
        for (k, r) in rows
            .iter()
            .filter(|(k, _)| k.series == Series::Terminal("BENSENVILLE".into()))
        {
            assert_eq!(r.carrier.is_some(), r.mirror.is_some());
            assert_ne!(r.carrier.is_some(), r.portal.is_some(), "{k:?}");
            separate += 1;
        }
        assert_eq!(separate, 2);
    };
    let shifted = portal_at(
        &PORTAL.replace("2025-05-03,2025-05-09", "2025-05-04,2025-05-10"),
        PROCESSED,
    );
    assert!(
        shifted
            .table
            .rows
            .iter()
            .all(|r| r.filed.is_none() && r.key.period.basis == PeriodBasis::SundaySaturday)
    );
    split(&shifted);
    let restated = portal_at(
        &PORTAL.replace("2025-05-03,2025-05-09,2,", "2025-05-04,2025-05-10,2,"),
        PROCESSED,
    );
    assert!(restated.table.rows.iter().all(|r| r.filed
        == Some(TypedDates {
            first: may(4),
            last: may(10)
        })));
    split(&restated);
    split(&portal_at(&PORTAL.replace("\nCPKC,", "\nCP,"), PROCESSED));
    for change in 0..4 {
        let mut altered = portal_at(PORTAL, PROCESSED);
        let row = altered
            .table
            .rows
            .iter_mut()
            .find(|r| r.key.series[1] == "BENSENVILLE")
            .unwrap();
        match change {
            0 => row.key.segment += 1,
            1 => row.key.occurrence += 1,
            2 => {
                row.gap = Some(Days {
                    start: may(5),
                    end: may(8),
                })
            }
            _ => row.key.period.days.end = may(9),
        }
        altered.table = CanonicalTable::new(altered.table.rows);
        split(&altered);
    }
    assert_eq!(p.receipt.restated_periods, 0);
    println!(
        "Isolated changed period, filing, reporter, definition segment, occurrence, coverage and end day"
    );
}

#[test]
fn value_states_and_absent_revisions_remain_distinct() {
    let (c, p, m) = week();
    for (field, state) in [
        ("", ValueState::Blank),
        ("0", ValueState::Zero),
        (
            "N/A",
            ValueState::Missing {
                marker: Some("N/A".into()),
            },
        ),
    ] {
        let altered = mirror(&USDA.replace(",22.95,", &format!(",{field},")));
        let rows = dwell::index(&c, &p, &altered, may(14)).unwrap();
        let (key, cell) = rows
            .iter()
            .find(|(k, _)| k.series == Series::Terminal("BENSENVILLE".into()))
            .unwrap();
        assert_eq!(cell.mirror.unwrap().value, state);
        assert_ne!(key.cut.mirror_table, m.table.digest);
        assert!(cell.carrier.is_some() && cell.portal.is_some());
    }
    let later = dwell::index(&c, &p, &m, may(21)).unwrap();
    assert_eq!(later.len(), 11);
    assert!(later.values().all(|row| row.mirror.is_none()));
    let before = dwell::index(&c, &p, &m, may(14)).unwrap();
    let revised = portal_at(PORTAL, PROCESSED + 1);
    let after = dwell::index(&c, &revised, &m, may(14)).unwrap();
    assert!(before.keys().all(|k| !after.contains_key(k)));
    println!("Blank, zero, N/A, absent submission and changed processing cut were distinguishable");
}

#[test]
fn ambiguous_labels_unbound_tables_and_wrong_datasets_are_refused() {
    let (mut c, mut p, mut m) = week();
    fn fault(c: &CarrierInterpreted, p: &PortalInterpreted, m: &MirrorInterpreted) -> Fault {
        dwell::index(c, p, m, may(14)).unwrap_err()
    }
    let repeated = mirror(&USDA.replace(",Harvey,", ",BENSENVILLE,"));
    assert_eq!(fault(&c, &p, &repeated), Fault::AmbiguousLabel);
    let minutes = portal_at(&PORTAL.replace(",hours", ",minutes"), PROCESSED);
    assert_eq!(fault(&c, &minutes, &m), Fault::Definition);
    let speeds = agtransport::mirror(
        agtransport::dataset("SRC-US-044").unwrap(),
        include_bytes!("../../../fixtures/ingest/SRC-US-044/1.0/input.csv"),
        Some(UtcMillis::new(UPDATED)),
    )
    .unwrap();
    assert_eq!(fault(&c, &p, &speeds), Fault::Dataset);
    let original = p.receipt.processed;
    p.receipt.processed = UtcMillis::new(PROCESSED + 1);
    assert_eq!(fault(&c, &p, &m), Fault::Revision);
    p.receipt.processed = original;
    m.receipt.rows_updated_at = None;
    assert_eq!(fault(&c, &p, &m), Fault::Revision);
    m.receipt.rows_updated_at = Some(UPDATED);
    c.receipt.workbook = BlobRef::for_bytes(b"another filing");
    assert_eq!(fault(&c, &p, &m), Fault::Revision);
    c.receipt.workbook = BlobRef::for_bytes(CARRIER);
    m.table.rows[0].value = ValueState::Blank;
    assert_eq!(fault(&c, &p, &m), Fault::Table);
    println!("Refused label collision, wrong dimension/feed, unbound clocks and stale table");
}
