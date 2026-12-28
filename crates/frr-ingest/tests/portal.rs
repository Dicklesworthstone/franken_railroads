//! BD-0032.3.2: the STB Open Data Portal EP 724 parser (SRC-US-042), tests 1–5
//! and the receipt.
//!
//! `fixtures/ingest/SRC-US-042/1.0/input.csv` is the header and 29 records of
//! the Week-0 `ep724-public-data` capture, and `2.0/input.csv` the header and 16
//! records of `ctco_data`, copied byte for byte (CRLF line ends kept). The
//! golden rows and digests were computed from those bytes by an independent
//! Python implementation of the layout, period, value, segment and gap rules,
//! with BLAKE3 from b3sum.

use std::collections::BTreeSet;

use frr_core::time::{CivilDate, UtcMillis};
use frr_ingest::{
    BlobRef, BlobStore, CommittedSnapshots, Parser, ParserRegistration, ParserRegistry,
    ep724::{Days, PeriodBasis, ReportKind, Revision, ValueCounts, ValueState},
    golden::Golden,
    portal::{self, Corrections, Ep724PortalParser, Layout, PortalInterpreted, PortalRow},
};
use frr_src::{
    LicenceLane,
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        Snapshot, UpstreamMeta,
    },
};

const RAILROAD: &str = include_str!("../../../fixtures/ingest/SRC-US-042/1.0/input.csv");
const RAILROAD_DIGEST: &str =
    include_str!("../../../fixtures/ingest/SRC-US-042/1.0/expected.digest");
const RAILROAD_ROWS: &str =
    include_str!("../../../fixtures/ingest/SRC-US-042/1.0/expected_rows.jsonl");
const CHICAGO: &str = include_str!("../../../fixtures/ingest/SRC-US-042/2.0/input.csv");
const CHICAGO_DIGEST: &str =
    include_str!("../../../fixtures/ingest/SRC-US-042/2.0/expected.digest");
const CHICAGO_ROWS: &str =
    include_str!("../../../fixtures/ingest/SRC-US-042/2.0/expected_rows.jsonl");
/// The archive's pinned cuts of the two captures.
const RAILROAD_CUT: &str = "data_processed=2026-11-20T01:12:54+00:00";
const CHICAGO_CUT: &str = "data_processed=2026-11-20T01:00:29+00:00";

/// Three records of the Week-0 `ep724-element-10` capture, verbatim.
const GRAIN_SHUTTLE: &str = "railroad_mark,railroad_name,measure_name_analytics,sub_measure,sub_measure_analytics,fact_value,fact_value_analytics,report_period_start_date_analytics,report_period_end_date_analytics,railroad_name_submitted,agency_name,omb_control_number,report_regulation,report_name_abbreviation,report_name_full,report_collection_frequency,report_year,report_year_analytics,report_period_start_date,report_period_end_date,data_element_num,measure_name_full,measure_confidentiality,measure_scale,measure_units\r
BNSF,BNSF RAILWAY COMPANY,grain_shuttle_turns_actual,System,System,2.29,2.29,2025-12-27,2026-01-02,BNSF,STB,2140-0033,49_CFR_1250,monthly_report_rail_performance_grain_shuttle,RAIL PERFORMANCE DATA REPORTING MONTHLY GRAIN SHUTTLE,monthly,2026,2026,2025-12-27,2026-01-02,10,Average Grain Shuttle Turns,Public,1,turns\r
BNSF,BNSF RAILWAY COMPANY,grain_shuttle_turns_actual,Mexico,Mexico,1.66,1.66,2025-12-27,2026-01-02,BNSF,STB,2140-0033,49_CFR_1250,monthly_report_rail_performance_grain_shuttle,RAIL PERFORMANCE DATA REPORTING MONTHLY GRAIN SHUTTLE,monthly,2026,2026,2025-12-27,2026-01-02,10,Average Grain Shuttle Turns,Public,1,turns\r
BNSF,BNSF RAILWAY COMPANY,grain_shuttle_turns_planned,System,System,2.6,2.6,2025-12-27,2026-01-02,BNSF,STB,2140-0033,49_CFR_1250,monthly_report_rail_performance_grain_shuttle,RAIL PERFORMANCE DATA REPORTING MONTHLY GRAIN SHUTTLE,monthly,2026,2026,2025-12-27,2026-01-02,10,Average Grain Shuttle Turns Planned,Public,1,turns\r
";

fn day(y: i32, m: u8, d: u8) -> CivilDate {
    CivilDate::new(y, m, d).unwrap()
}

fn cut(text: &str) -> UtcMillis {
    portal::processed(&UpstreamMeta::LastModified(text.into())).unwrap()
}

fn railroad() -> PortalInterpreted {
    portal::portal(RAILROAD.as_bytes(), cut(RAILROAD_CUT)).unwrap()
}

fn chicago() -> PortalInterpreted {
    portal::portal(CHICAGO.as_bytes(), cut(CHICAGO_CUT)).unwrap()
}

fn find<'a>(
    rows: &'a [PortalRow],
    reporter: &str,
    item: u8,
    series: &str,
    start: CivilDate,
) -> Vec<&'a PortalRow> {
    rows.iter()
        .filter(|r| {
            r.key.reporter == reporter
                && r.key.item == item
                && r.key.series[1] == series
                && r.key.period.days.start == start
        })
        .collect()
}

fn one<'a>(
    rows: &'a [PortalRow],
    reporter: &str,
    item: u8,
    series: &str,
    start: CivilDate,
) -> &'a PortalRow {
    let found = find(rows, reporter, item, series, start);
    assert_eq!(found.len(), 1, "{reporter} {item} {series}");
    found[0]
}

/// The header and the records of `csv` for which `keep` holds.
fn records_where(csv: &str, keep: impl Fn(&str) -> bool) -> String {
    let mut lines = csv.split_inclusive("\r\n");
    let mut out = lines.next().unwrap().to_owned();
    out.extend(lines.filter(|l| keep(l)));
    out
}

/// Test 1: each Week-0 layout reaches its golden digest.
#[test]
fn portal_golden() {
    Golden::load(RAILROAD_DIGEST, RAILROAD_ROWS)
        .unwrap()
        .check(&railroad().table)
        .unwrap();
    Golden::load(CHICAGO_DIGEST, CHICAGO_ROWS)
        .unwrap()
        .check(&chicago().table)
        .unwrap();
    // Scope 3: each receipt names its input and the field map its header matched.
    for (read, csv) in [(railroad(), RAILROAD), (chicago(), CHICAGO)] {
        assert_eq!(read.receipt.input, BlobRef::for_bytes(csv.as_bytes()));
        let header = csv.lines().next().unwrap().split(',');
        assert!(header.eq(read.receipt.columns.iter().map(String::as_str)));
    }
    assert_eq!(
        (
            railroad().receipt.columns.len(),
            chicago().receipt.columns.len()
        ),
        (25, 23)
    );
}

/// Test 2: item 6 changes definition at Sub-No. 5. CN's cars-held rows enter
/// segment 2 in its first week with a chemicals category, and without that
/// evidence the same row stays in segment 1.
#[test]
fn portal_definition_segment() {
    let read = railroad();
    let rows = &read.table.rows;
    let before = one(rows, "CN", 6, "OTHER", day(2020, 7, 4));
    let after = one(rows, "CN", 6, "OTHER", day(2020, 7, 11));
    let chemicals = one(rows, "CN", 6, "CHEMICAL OR PLASTICS", day(2020, 7, 11));
    assert_eq!(
        (before.key.segment, after.key.segment, chemicals.key.segment),
        (1, 2, 2)
    );
    assert_eq!(
        read.receipt.segment_starts.get("CN"),
        Some(&day(2020, 7, 11))
    );
    assert_eq!(read.receipt.segment_starts.len(), 1);
    // Other items stay in segment 1 in the same week.
    assert!(rows.iter().all(|r| r.key.item == 6 || r.key.segment == 1));

    let unwitnessed = records_where(RAILROAD, |l| !l.contains("CHEMICAL OR PLASTICS"));
    let read = portal::portal(unwitnessed.as_bytes(), cut(RAILROAD_CUT)).unwrap();
    let after = one(&read.table.rows, "CN", 6, "OTHER", day(2020, 7, 11));
    assert_eq!(after.key.segment, 1);
    assert!(read.receipt.segment_starts.is_empty());
}

/// Test 3: the EP 724 layouts expose no correction marker, so no row is
/// marked and a later processing time changes only the revision, never a value.
#[test]
fn portal_first_release_marker() {
    let first = railroad();
    assert_eq!(first.receipt.corrections, Corrections::NotExposed);
    let later = portal::portal(
        RAILROAD.as_bytes(),
        cut("data_processed=2026-12-04T01:12:54+00:00"),
    )
    .unwrap();
    assert_eq!(first.table.rows.len(), later.table.rows.len());
    for (a, b) in first.table.rows.iter().zip(&later.table.rows) {
        assert_eq!(a.value, b.value);
        assert_eq!(a.filed, b.filed);
        let (ka, mut kb) = (a.key.clone(), b.key.clone());
        assert_eq!(
            ka.revision,
            Revision::Portal {
                processed: cut(RAILROAD_CUT)
            }
        );
        assert_ne!(ka.revision, kb.revision);
        kb.revision = ka.revision;
        assert_eq!(ka, kb);
    }
}

/// Test 4: blank, zero and missing stay distinct; `nan` is missing, never the
/// zero the portal's analytics column writes for it.
#[test]
fn portal_blank_zero_missing() {
    let read = railroad();
    let rows = &read.table.rows;
    let missing = |marker: Option<&str>| ValueState::Missing {
        marker: marker.map(str::to_owned),
    };
    let cases = [
        (one(rows, "NS", 8, "AL", day(2025, 12, 27)), missing(None)),
        (
            one(rows, "BNSF", 7, "CA", day(2017, 5, 6)),
            ValueState::Blank,
        ),
        (
            one(rows, "BNSF", 7, "AZ", day(2025, 12, 27)),
            ValueState::Zero,
        ),
        (
            one(rows, "CP", 4, "Crude Oil unit", day(2021, 7, 11)),
            missing(Some("-")),
        ),
        (
            one(rows, "UP", 9, "Other", day(2026, 3, 21)),
            missing(Some("NR")),
        ),
        (
            one(rows, "BNSF", 3, "Box", day(2017, 10, 28)),
            missing(Some("11,392")),
        ),
        (
            one(rows, "UP", 11, "Coal", day(2025, 5, 3)),
            ValueState::Value("-129".into()),
        ),
    ];
    for (row, state) in cases {
        assert_eq!(row.value, state, "{:?}", row.key);
    }
    assert_eq!(
        read.receipt.counts,
        ValueCounts {
            value: 20,
            zero: 3,
            blank: 1,
            missing: 5
        }
    );
    assert_eq!(read.receipt.analytics_zero_fill, 3);
    let chicago = chicago();
    assert_eq!(
        chicago.receipt.counts,
        ValueCounts {
            value: 10,
            zero: 1,
            blank: 1,
            missing: 4
        }
    );
    assert_eq!(chicago.receipt.analytics_zero_fill, 1);
}

/// Test 5: an unregistered layout, report, item, measure, frequency or week is
/// refused, never guessed.
#[test]
fn portal_unknown_layout_refused() {
    let detail = |csv: &str| {
        portal::portal(csv.as_bytes(), cut(RAILROAD_CUT))
            .err()
            .map(|e| e.detail)
            .unwrap_or_default()
    };
    let ep787 = "railroad_aar_reporting_mark,railroad_name,measure_name_full,sub_measure,fact_value,report_period_start_date,report_period_end_date,pk_compilation_line_number,report_line_number,agency_name_abbreviation,omb_control_number,report_office_abbreviation,report_name_full,report_name_abbreviation,report_collection_frequency,measure_name_abbreviation,measure_confidentiality,measure_scale,measure_units,measure_data_type,report_amended_boolean\r\nBNSF,BNSF RAILWAY,x,System,0.75174,2026-06-27,2026-07-03,1,1,STB,2140-0046,OE,x,x,weekly,x,Public,1,,x,0\r\n";
    assert_eq!(
        detail(ep787),
        "layout: column map matches no registered portal layout"
    );
    let renamed = RAILROAD.replacen("measure_units\r\n", "measure_unit\r\n", 1);
    assert_eq!(
        detail(&renamed),
        "layout: column map matches no registered portal layout"
    );
    let first = records_where(GRAIN_SHUTTLE, |l| l.contains(",Mexico,"));
    assert!(portal::portal(first.as_bytes(), cut(RAILROAD_CUT)).is_ok());
    for (from, to, refusal) in [
        (
            ",2140-0033,",
            ",2140-0046,",
            "report: not an EP 724 row (STB, OMB 2140-0033, 49 CFR 1250)",
        ),
        (
            ",10,Average",
            ",12,Average",
            "item: unregistered EP 724 item",
        ),
        (
            "grain_shuttle_turns_actual",
            "grain_shuttle_turns_forecast",
            "measure: unregistered portal measure for its item",
        ),
        (
            ",monthly,",
            ",weekly,",
            "frequency: an item reported at an unregistered frequency",
        ),
        (
            ",2025-12-27,2026-01-02,BNSF",
            ",2025-12-31,2026-01-06,BNSF",
            "period: a published week starting on a day no registered week starts on",
        ),
        (
            ",2025-12-27,2026-01-02,BNSF",
            ",2025-12-27,2026-01-03,BNSF",
            "period: a published week that is not seven days",
        ),
    ] {
        assert_eq!(detail(&first.replacen(from, to, 1)), refusal, "{to}");
    }
}

/// A monthly item is keyed by the week the portal publishes it against, with
/// kind `Monthly`; actual and planned turns are separate measures.
#[test]
fn portal_monthly_item_as_stated() {
    let read = portal::portal(GRAIN_SHUTTLE.as_bytes(), cut(RAILROAD_CUT)).unwrap();
    let rows = &read.table.rows;
    assert_eq!(rows.len(), 3);
    for row in rows {
        assert_eq!(row.key.item, 10);
        assert_eq!(row.key.kind, ReportKind::Monthly);
        assert_eq!(row.key.period.basis, PeriodBasis::SaturdayFriday);
        assert_eq!(
            row.key.period.days,
            Days {
                start: day(2025, 12, 27),
                end: day(2026, 1, 3)
            }
        );
    }
    let measures: BTreeSet<_> = rows.iter().map(|r| r.key.measure.as_str()).collect();
    assert_eq!(
        measures,
        BTreeSet::from([
            "Average Grain Shuttle Turns",
            "Average Grain Shuttle Turns Planned"
        ])
    );
}

/// Scope 3: the receipt states what was read, period bases as published, and
/// typed periods the portal restated.
#[test]
fn portal_receipt() {
    let read = railroad();
    let r = &read.receipt;
    assert_eq!(
        (r.layout, r.schema, r.records),
        (Layout::Railroad, (1, 0), 29)
    );
    assert_eq!(r.processed, cut(RAILROAD_CUT));
    assert_eq!(
        r.reporters,
        BTreeSet::from(["BNSF", "CN", "CP", "CPKC", "CSXT", "KCS", "NS", "UP"].map(String::from))
    );
    assert_eq!(
        (r.first_week, r.last_week),
        (day(2017, 5, 6), day(2026, 10, 24))
    );
    assert_eq!((r.restated_periods, r.repeated_labels), (3, 0));
    let both = BTreeSet::from([PeriodBasis::SaturdayFriday, PeriodBasis::SundaySaturday]);
    assert_eq!(r.items[&1], both);
    assert_eq!(r.items[&11], both);
    assert_eq!(r.items[&3], BTreeSet::from([PeriodBasis::SaturdayFriday]));
    assert!(!r.items.contains_key(&10));

    // KCS typed 2017 for the week the portal publishes in 2018.
    let kcs = one(&read.table.rows, "KCS", 1, "Grain unit", day(2018, 1, 6));
    let typed = kcs.filed.unwrap();
    assert_eq!(
        (typed.first, typed.last),
        (day(2017, 1, 6), day(2017, 1, 12))
    );
    // NS typed an end a year before its start; the published week is kept.
    let ns = one(&read.table.rows, "NS", 1, "Intermodal", day(2018, 2, 17));
    assert_eq!(ns.filed.unwrap().last, day(2017, 2, 23));
    // CP reports Sunday to Saturday.
    let cp = one(&read.table.rows, "CP", 11, "Chemicals", day(2021, 7, 11));
    assert_eq!(cp.key.period.basis, PeriodBasis::SundaySaturday);
    // CSXT's partial week ending 2026-10-30 is a coverage gap.
    let csxt = one(&read.table.rows, "CSXT", 2, "Toledo, OH", day(2026, 10, 24));
    assert_eq!(
        csxt.gap,
        Some(Days {
            start: day(2026, 10, 27),
            end: day(2026, 10, 30)
        })
    );
    assert!(r.gaps.iter().any(|g| g.reporter == "CSXT"));

    let c = chicago();
    let r = &c.receipt;
    assert_eq!(
        (r.layout, r.schema, r.records),
        (Layout::Chicago, (2, 0), 16)
    );
    assert_eq!(r.reporters, BTreeSet::from(["Chicago".to_owned()]));
    assert_eq!((r.restated_periods, r.repeated_labels), (2, 1));
    assert!(
        r.items
            .values()
            .all(|b| *b == BTreeSet::from([PeriodBasis::SundaySaturday]))
    );
    // Markham's car count was filed twice for one week; both are kept.
    let markham = find(&c.table.rows, "Chicago", 1, "Markham", day(2026, 5, 3));
    let kept: Vec<_> = markham
        .iter()
        .map(|r| (r.key.occurrence, r.value.clone()))
        .collect();
    assert_eq!(
        kept,
        [
            (1, ValueState::Value("556".into())),
            (2, ValueState::Value("456".into()))
        ]
    );
}

struct Raw(Vec<u8>);

impl BlobStore for Raw {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        (*blob == BlobRef::for_bytes(&self.0)).then(|| self.0.clone())
    }
}

fn snapshot(layout: Layout, bytes: &[u8], upstream: UpstreamMeta) -> Snapshot {
    Snapshot::seal(AcquisitionManifest {
        source: portal::source(),
        entry_version: 1,
        schema: layout.schema(),
        retrieved_at: UtcMillis::new(1_796_017_250_489),
        retrieval: Retrieval::Archive {
            origin: "fixtures/ingest".into(),
        },
        raw: vec![BlobRef::for_bytes(bytes)],
        upstream,
        published: None,
        data_period: DataPeriod {
            from: day(2017, 1, 6),
            to: day(2026, 11, 13),
        },
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    })
}

/// Both layouts interpret through the registry to the direct digest; a
/// snapshot without a processing time, or with another layout's bytes, is refused.
#[test]
fn portal_through_the_registry() {
    let mut registry = ParserRegistry::default();
    let mut snapshots = CommittedSnapshots::default();
    for (layout, csv, cut_text, direct) in [
        (Layout::Railroad, RAILROAD, RAILROAD_CUT, railroad()),
        (Layout::Chicago, CHICAGO, CHICAGO_CUT, chicago()),
    ] {
        let parser = Ep724PortalParser(layout);
        let key = ParserRegistration {
            source: portal::source(),
            schema: layout.schema(),
            parser: parser.version(),
        };
        registry.register(key.clone(), parser).unwrap();
        let sealed = snapshot(
            layout,
            csv.as_bytes(),
            UpstreamMeta::LastModified(cut_text.into()),
        );
        let id = snapshots
            .commit(sealed, &Raw(csv.as_bytes().to_vec()))
            .unwrap();
        let got = registry.interpret(&snapshots, id, &key).unwrap().canonical;
        assert_eq!(got, direct.table.digest);
    }

    let raw = Raw(RAILROAD.as_bytes().to_vec());
    let uncut = snapshot(Layout::Railroad, RAILROAD.as_bytes(), UpstreamMeta::Absent);
    let refused = Ep724PortalParser(Layout::Railroad)
        .parse(&uncut, &raw)
        .err()
        .expect("a snapshot without a processing time is refused");
    assert_eq!(
        refused.detail,
        "revision: snapshot records no portal data_processed time"
    );

    let raw = Raw(CHICAGO.as_bytes().to_vec());
    let mislabeled = snapshot(
        Layout::Railroad,
        CHICAGO.as_bytes(),
        UpstreamMeta::LastModified(CHICAGO_CUT.into()),
    );
    let refused = Ep724PortalParser(Layout::Railroad)
        .parse(&mislabeled, &raw)
        .err()
        .expect("another layout's bytes are refused");
    assert_eq!(
        refused.detail,
        "layout: column map is not this registration's layout"
    );
}
