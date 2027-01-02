//! BD-0032.3.1: the legacy EP 724 parser, layout 1.0 (the consolidated
//! workbook), over a small workbook built here. Tests 1-4 and 6-8 of the
//! bead; test 5 (CPKC's restated weeks) needs the carrier-workbook layout.
//!
//! The golden rows in fixtures/ingest/SRC-US-041/1.0 were computed from the
//! same fixture by an independent Python implementation of the period, value,
//! segment and gap rules, with BLAKE3 from b3sum; FIXTURE below must stay in
//! step with it.

use std::{
    collections::{BTreeMap, BTreeSet},
    io::Write as _,
};

use frr_core::time::CivilDate;
use frr_ingest::{
    BlobRef, CanonicalTable, ParseRefusal,
    carrier::{self, CarrierInterpreted, Columns, SHEETS, WeekSource},
    ep724::{
        self, CellKey, Days, Ep724Row, Period, PeriodBasis, ReportKind, Revision, ValueCounts,
        ValueState,
    },
    golden::Golden,
    xlsx::{self, Workbook, XlsxError},
};

const GOLDEN_DIGEST: &str = include_str!("../../../fixtures/ingest/SRC-US-041/1.0/expected.digest");
const GOLDEN_ROWS: &str =
    include_str!("../../../fixtures/ingest/SRC-US-041/1.0/expected_rows.jsonl");

/// Carrier workbooks as the STB published them under
/// `https://www.stb.gov/wp-content/uploads/files/rsir/<carrier>/` (Week-0 archive, sha256):
/// - `2.0/input.xlsx`: CPKC/CPKC Data 2025-05-14.xlsx (86f6d9c2…);
/// - `cp-2025-05-14`: CP/CP Data 2025-05-14.xlsx (ebd5cb06…);
/// - `ns-2026-11-18`: NS/NS Data 2026-11-18.xlsx (d8445cd3…);
/// - `bnsf-2026-11-18`: BNSF/BNSF Data 2026-11-18.xlsx (d082d31a…).
///
/// The goldens are computed by an independent Python model of the layout.
macro_rules! carrier_fixture {
    ($dir:literal) => {
        (
            include_bytes!(concat!(
                "../../../fixtures/ingest/SRC-US-041/2.0/",
                $dir,
                "input.xlsx"
            ))
            .as_slice(),
            include_str!(concat!(
                "../../../fixtures/ingest/SRC-US-041/2.0/",
                $dir,
                "expected.digest"
            )),
            include_str!(concat!(
                "../../../fixtures/ingest/SRC-US-041/2.0/",
                $dir,
                "expected_rows.jsonl"
            )),
        )
    };
}
const CPKC_2025_05_14: (&[u8], &str, &str) = carrier_fixture!("");
const CP_2025_05_14: (&[u8], &str, &str) = carrier_fixture!("cp-2025-05-14/");
const NS_2026_11_18: (&[u8], &str, &str) = carrier_fixture!("ns-2026-11-18/");
const BNSF_2026_11_18: &[u8] =
    include_bytes!("../../../fixtures/ingest/SRC-US-041/2.0/bnsf-2026-11-18/input.xlsx");
/// A synthetic fault fixture, not a filing: `cp-2025-05-14/input.xlsx` with
/// shared strings 135 and 136 ("Average Turns", "Planned Turns"), used only
/// at sheet 4 B20 and C20, changed to "Trip Plan" and "Trip Performance".
/// Every other member and string is the original's. No stored workbook files
/// item 10 by the trip map, so this only checks how that map is read.
const CP_TRIP_SYNTHETIC: &[u8] =
    include_bytes!("../../../fixtures/ingest/SRC-US-041/2.0/synthetic-cp-item10-trip/input.xlsx");

fn day(y: i32, m: u8, d: u8) -> CivilDate {
    CivilDate::new(y, m, d).unwrap()
}

fn filings() -> [CivilDate; 3] {
    [day(2026, 10, 28), day(2026, 11, 4), day(2026, 11, 11)]
}

#[derive(Clone, Copy)]
enum F {
    N(&'static str),
    S(&'static str),
    Blank,
    Absent,
}

#[derive(Clone)]
struct R {
    reporter: &'static str,
    item: u8,
    measure: &'static str,
    var: &'static str,
    subvar: &'static str,
    filings: [F; 3],
}

const SPEED: &str = "Average Train Speed  (MPH)";
const HELD: &str = "Weekly Average Number of Loaded and Empty Cars in Revenue Service That Have Not Moved 48 Hours Or Greater";
const COAL: &str = "Coal Unit Train Loadings or Carloadings by Coal Production Region (Count)";

fn r(
    reporter: &'static str,
    item: u8,
    measure: &'static str,
    var: &'static str,
    subvar: &'static str,
    filings: [F; 3],
) -> R {
    R {
        reporter,
        item,
        measure,
        var,
        subvar,
        filings,
    }
}

fn fixture() -> Vec<R> {
    use F::{Absent, Blank, N, S};
    vec![
        r(
            "BNSF",
            1,
            SPEED,
            "Intermodal",
            "",
            [N("32.700000000000003"), N("31.6"), N("0")],
        ),
        r(
            "BNSF",
            11,
            "Weekly Carloads By 22 Commodity Categories",
            "Chemicals",
            "Originated",
            [N("100"), N("101"), N("102")],
        ),
        r(
            "BNSF",
            10,
            "Average Grain Shuttle Turns per Month By Region",
            "Average Turns",
            "",
            [N("0"), N("0"), N("2.29")],
        ),
        r(
            "CSX",
            1,
            SPEED,
            "Intermodal",
            "",
            [N("30.2"), N("29"), N("31.1")],
        ),
        r(
            "CSX",
            6,
            HELD,
            "All Other",
            "Loaded",
            [N("1600"), N("1610"), N("1620")],
        ),
        r(
            "CSX",
            6,
            HELD,
            "Chemical or Allied Products",
            "Loaded",
            [Blank, N("490"), N("495")],
        ),
        r(
            "CSX",
            4,
            "Average Dwell Time at Origin for Unit Train Shipments (Hours)",
            "Automotive unit",
            "",
            [S("N/A"), S(" "), N("13.84")],
        ),
        r(
            "NS",
            3,
            "Cars On Line (Count)",
            "Box",
            "",
            [Blank, N("0"), Absent],
        ),
        r("UP", 9, COAL, "", "Loadings Plan", [N("1"), N("2"), N("3")]),
        r("UP", 9, COAL, "", "Loadings Plan", [N("4"), N("5"), N("6")]),
        r(
            "UP",
            11,
            "Weekly Carloads By 22 Commodity Categories",
            "Chemicals",
            "Originated",
            [N("200"), N("201"), N("202")],
        ),
        r(
            "CP",
            1,
            SPEED,
            "Intermodal",
            "",
            [N("25.1"), N("25.2"), N("25.3")],
        ),
        r(
            "Chicago",
            1,
            "Average Daily Car Counts By Terminal Yard For The Reporting Week",
            "Barr",
            "",
            [N("100"), N("110"), N("120")],
        ),
    ]
}

fn col(c: u32) -> char {
    char::from(b'A' + u8::try_from(c - 1).unwrap())
}

fn text(at: &str, s: &str) -> String {
    format!(
        r#"<c r="{at}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,
        s.replace('&', "&amp;").replace('<', "&lt;")
    )
}

fn serial(d: CivilDate) -> i64 {
    d.days_since_unix_epoch() + 25_569
}

fn sheet_xml(measure_label: &str, rows: &[R]) -> String {
    let mut x = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c>"#,
    );
    for (c, label) in (2..).zip([
        "Category No.",
        "Sub-Category",
        measure_label,
        "Variable",
        "Sub-Variable",
    ]) {
        x += &text(&format!("{}1", col(c)), label);
    }
    for (c, d) in (7..).zip(filings()) {
        x += &format!(r#"<c r="{}1"><v>{}</v></c>"#, col(c), serial(d));
    }
    x += "</row>";
    for (idx, row) in (2..).zip(rows) {
        x += &format!(r#"<row r="{idx}">"#);
        x += &text(&format!("A{idx}"), row.reporter);
        x += &format!(r#"<c r="B{idx}"><v>{}</v></c>"#, row.item);
        for (c, s) in [(4, row.measure), (5, row.var), (6, row.subvar)] {
            if !s.is_empty() {
                x += &text(&format!("{}{idx}", col(c)), s);
            }
        }
        for (c, f) in (7..).zip(row.filings) {
            let at = format!("{}{idx}", col(c));
            match f {
                F::N(n) => x += &format!(r#"<c r="{at}"><v>{n}</v></c>"#),
                F::S(s) => x += &text(&at, s),
                F::Blank => x += &format!(r#"<c r="{at}" s="3"/>"#),
                F::Absent => {}
            }
        }
        x += "</row>";
    }
    x + "</sheetData></worksheet>"
}

/// A zip of stored (`false`) or deflated (`true`) members.
fn zip(members: &[(&str, &[u8], bool)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for &(name, data, deflate) in members {
        let mut crc = flate2::Crc::new();
        crc.update(data);
        let body = if deflate {
            let mut e =
                flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            e.write_all(data).unwrap();
            e.finish().unwrap()
        } else {
            data.to_vec()
        };
        let method: u16 = if deflate { 8 } else { 0 };
        let offset = u32::try_from(out.len()).unwrap();
        let sizes = [
            crc.sum().to_le_bytes(),
            u32::try_from(body.len()).unwrap().to_le_bytes(),
            u32::try_from(data.len()).unwrap().to_le_bytes(),
        ]
        .concat();
        let name_len = u16::try_from(name.len()).unwrap().to_le_bytes();
        out.extend_from_slice(b"PK\x03\x04\x14\x00\x00\x00");
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&sizes);
        out.extend_from_slice(&name_len);
        out.extend_from_slice(&[0; 2]);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&body);
        central.extend_from_slice(b"PK\x01\x02\x14\x00\x14\x00\x00\x00");
        central.extend_from_slice(&method.to_le_bytes());
        central.extend_from_slice(&[0; 4]);
        central.extend_from_slice(&sizes);
        central.extend_from_slice(&name_len);
        central.extend_from_slice(&[0; 12]);
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let count = u16::try_from(members.len()).unwrap().to_le_bytes();
    let cd_offset = u32::try_from(out.len()).unwrap().to_le_bytes();
    let cd_size = u32::try_from(central.len()).unwrap().to_le_bytes();
    out.extend_from_slice(&central);
    out.extend_from_slice(b"PK\x05\x06\x00\x00\x00\x00");
    out.extend_from_slice(&count);
    out.extend_from_slice(&count);
    out.extend_from_slice(&cd_size);
    out.extend_from_slice(&cd_offset);
    out.extend_from_slice(&[0; 2]);
    out
}

const NS_MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const NS_REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

fn workbook(sheet: &str, extra_sheet: bool) -> Vec<u8> {
    let extra = if extra_sheet {
        r#"<sheet name="Notes" sheetId="2" r:id="rId3"/>"#
    } else {
        ""
    };
    let book = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_REL}"><workbookPr/><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/>{extra}</sheets></workbook>"#
    );
    let rels = format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{NS_REL}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="{NS_REL}/sharedStrings" Target="sharedStrings.xml"/><Relationship Id="rId3" Type="{NS_REL}/worksheet" Target="/xl/worksheets/sheet2.xml"/></Relationships>"#
    );
    let shared = format!(
        r#"<sst xmlns="{NS_MAIN}" count="1" uniqueCount="1"><si><t>Railroad/_x000D_&#10;Region</t></si></sst>"#
    );
    let notes = format!(r#"<worksheet xmlns="{NS_MAIN}"><sheetData/></worksheet>"#);
    zip(&[
        ("xl/workbook.xml", book.as_bytes(), false),
        ("xl/_rels/workbook.xml.rels", rels.as_bytes(), false),
        ("xl/sharedStrings.xml", shared.as_bytes(), true),
        ("xl/worksheets/sheet1.xml", sheet.as_bytes(), true),
        ("xl/worksheets/sheet2.xml", notes.as_bytes(), false),
    ])
}

fn interpreted() -> ep724::Interpreted {
    ep724::consolidated(&workbook(&sheet_xml("Measure", &fixture()), false)).unwrap()
}

fn filed(row: &Ep724Row) -> CivilDate {
    let Revision::Consolidated { filed, .. } = row.key.revision else {
        panic!("a consolidated row");
    };
    filed
}

/// The first-occurrence row of `reporter`'s `item` with variable `var`, filed on `on`.
fn cell<'a>(
    rows: &'a [Ep724Row],
    reporter: &str,
    item: u8,
    var: &str,
    on: CivilDate,
) -> &'a Ep724Row {
    let mut found = rows.iter().filter(|row| {
        row.key.reporter == reporter
            && row.key.item == item
            && row.key.series[1] == var
            && row.key.occurrence == 1
            && filed(row) == on
    });
    let row = found.next().expect("fixture row");
    assert!(found.next().is_none(), "one row per key");
    row
}

fn days(start: CivilDate, end: CivilDate) -> Days {
    Days { start, end }
}

#[test]
fn xlsx_reads_shared_inline_and_deflated_parts() {
    let bytes = workbook(&sheet_xml("Measure", &fixture()), false);
    let book = Workbook::open(&bytes).unwrap();
    assert_eq!(book.sheet_names(), ["Sheet1"]);
    assert!(!book.date1904());
    let sheet = book.sheet("Sheet1").unwrap();
    let header = &sheet.rows[0];
    assert_eq!(
        header.get(1).unwrap().value,
        Some(xlsx::Value::Text("Railroad/\r\nRegion".into()))
    );
    assert_eq!(
        header.get(7).unwrap().value,
        Some(xlsx::Value::Number("46323".into()))
    );
    // NS's third filing is absent; its first is a cell written with no value.
    let ns = &sheet.rows[8];
    assert_eq!(ns.get(9), None);
    assert_eq!(ns.get(7).unwrap().value, None);
    assert_eq!(book.sheet("Missing").unwrap_err(), XlsxError::NoSheet);
}

#[test]
fn xlsx_rejects_a_corrupt_member() {
    let mut bytes = workbook(&sheet_xml("Measure", &fixture()), false);
    let at = bytes.windows(6).position(|w| w == b"Sheet1").unwrap();
    bytes[at] = b'X';
    assert_eq!(Workbook::open(&bytes).err(), Some(XlsxError::Corrupt));
    assert_eq!(
        Workbook::open(b"not a workbook").err(),
        Some(XlsxError::NotZip)
    );
}

/// Test 1: each item keeps the week its reporter files. By the rule, speed is a
/// Saturday-Friday week and carloads a Sunday-Saturday week; BNSF files its
/// carloads on its Saturday-Friday week, and CP and the Chicago gateway file
/// every item on a Sunday-Saturday week.
#[test]
fn ep724_week_basis() {
    let t = interpreted().table;
    let [_, _, w3] = filings();
    let speed = cell(&t.rows, "BNSF", 1, "Intermodal", w3);
    assert_eq!(speed.key.period.basis, PeriodBasis::SaturdayFriday);
    assert_eq!(
        speed.key.period.days,
        days(day(2026, 10, 31), day(2026, 11, 7))
    );
    assert_eq!(speed.key.kind, ReportKind::Weekly);
    let carloads = cell(&t.rows, "UP", 11, "Chemicals", w3);
    assert_eq!(carloads.key.period.basis, PeriodBasis::SundaySaturday);
    assert_eq!(
        carloads.key.period.days,
        days(day(2026, 11, 1), day(2026, 11, 8))
    );
    let bnsf_carloads = cell(&t.rows, "BNSF", 11, "Chemicals", w3);
    assert_eq!(bnsf_carloads.key.period, speed.key.period);
    let cp = cell(&t.rows, "CP", 1, "Intermodal", w3);
    assert_eq!(cp.key.period, carloads.key.period);
    let chicago = cell(&t.rows, ep724::CHICAGO, 1, "Barr", w3);
    assert_eq!(chicago.key.period, carloads.key.period);
}

/// Test 2: grain shuttle turns cover the previous calendar month.
#[test]
fn ep724_grain_monthly() {
    let t = interpreted().table;
    let [_, w2, w3] = filings();
    let october = cell(&t.rows, "BNSF", 10, "Average Turns", w3);
    assert_eq!(october.key.kind, ReportKind::Monthly);
    assert_eq!(october.key.period.basis, PeriodBasis::PreviousMonth);
    assert_eq!(
        october.key.period.days,
        days(day(2026, 10, 1), day(2026, 11, 1))
    );
    assert_eq!(october.value, ValueState::Value("2.29".into()));
    // Filed 2026-11-04, its week ends 2026-10-30: September, reported as zero.
    let september = cell(&t.rows, "BNSF", 10, "Average Turns", w2);
    assert_eq!(
        september.key.period.days,
        days(day(2026, 9, 1), day(2026, 10, 1))
    );
    assert_eq!(september.value, ValueState::Zero);
}

/// Test 3: CSXT's week ending 2026-10-30 excludes 2026-10-27..2026-10-29.
#[test]
fn csxt_partial_week() {
    let i = interpreted();
    let [w1, w2, w3] = filings();
    let partial = cell(&i.table.rows, "CSX", 1, "Intermodal", w2);
    assert_eq!(
        partial.key.period.days,
        days(day(2026, 10, 24), day(2026, 10, 31))
    );
    assert_eq!(
        partial.gap,
        Some(days(day(2026, 10, 27), day(2026, 10, 30)))
    );
    for on in [w1, w3] {
        assert_eq!(cell(&i.table.rows, "CSX", 1, "Intermodal", on).gap, None);
    }
    assert_eq!(cell(&i.table.rows, "NS", 3, "Box", w2).gap, None);
    assert!(i.receipt.gaps.iter().any(|g| g.reporter == "CSX"));
}

/// Test 4: a blank cell, a zero and a missing value stay distinct.
#[test]
fn blank_zero_missing() {
    let i = interpreted();
    let [w1, w2, w3] = filings();
    let rows = &i.table.rows;
    assert_eq!(cell(rows, "NS", 3, "Box", w1).value, ValueState::Blank);
    assert_eq!(cell(rows, "NS", 3, "Box", w2).value, ValueState::Zero);
    assert_eq!(
        cell(rows, "NS", 3, "Box", w3).value,
        ValueState::Missing { marker: None }
    );
    assert_eq!(
        cell(rows, "CSX", 4, "Automotive unit", w1).value,
        ValueState::Missing {
            marker: Some("N/A".into())
        }
    );
    assert_eq!(
        cell(rows, "CSX", 4, "Automotive unit", w2).value,
        ValueState::Blank
    );
    assert_eq!(
        i.receipt.counts,
        ValueCounts {
            value: 30,
            zero: 4,
            blank: 3,
            missing: 2
        }
    );
}

/// Test 6: Sub-No. 5's chemical category starts a new segment of the cars-held metric.
#[test]
fn subno5_new_segment() {
    let i = interpreted();
    let [w1, w2, w3] = filings();
    let rows = &i.table.rows;
    assert_eq!(cell(rows, "CSX", 6, "All Other", w1).key.segment, 1);
    assert_eq!(cell(rows, "CSX", 6, "All Other", w2).key.segment, 2);
    assert_eq!(
        cell(rows, "CSX", 6, "Chemical or Allied Products", w3)
            .key
            .segment,
        2
    );
    assert_eq!(cell(rows, "NS", 3, "Box", w3).key.segment, 1);
    assert_eq!(i.receipt.segment_starts.get("CSX"), Some(&w2));
}

/// Test 7: a workbook whose column or sheet map, or item, is unregistered is refused.
#[test]
fn unknown_layout_refused() {
    let detail = |bytes: Vec<u8>| ep724::consolidated(&bytes).unwrap_err().detail;
    assert!(
        detail(workbook(&sheet_xml("Metric", &fixture()), false)).starts_with("layout: column map")
    );
    assert!(
        detail(workbook(&sheet_xml("Measure", &fixture()), true)).starts_with("layout: sheet map")
    );
    let mut rows = fixture();
    rows[0].item = 12;
    assert!(
        detail(workbook(&sheet_xml("Measure", &rows), false)).starts_with("labels: item number")
    );
    assert!(detail(b"PK not a zip".to_vec()).starts_with("xlsx:"));
}

/// Test 8: the parsed table matches the golden digest and rows.
#[test]
fn legacy_golden() {
    let i = interpreted();
    Golden::load(GOLDEN_DIGEST, GOLDEN_ROWS)
        .unwrap()
        .check(&i.table)
        .unwrap();
    assert_eq!(i.table.rows.len(), 39);
    let bytes = workbook(&sheet_xml("Measure", &fixture()), false);
    assert_eq!(i.receipt.workbook, BlobRef::for_bytes(&bytes));
    // The archived rebuild input uses a different ZIP encoding of the
    // same synthetic worksheet. All 39 rows must still match exactly.
    let staged = ep724::consolidated(include_bytes!(
        "../../../fixtures/ingest/SRC-US-041/1.0/input.xlsx"
    ))
    .unwrap();
    assert_eq!(staged.table.rows, i.table.rows);
    assert_eq!(i.receipt.filings, 3);
    assert_eq!(i.receipt.through, day(2026, 11, 11));
    assert_eq!(i.receipt.repeated_labels, 1);
    assert_eq!(
        i.table
            .rows
            .iter()
            .filter(|r| r.key.occurrence == 2)
            .count(),
        3
    );
}

fn carrier_book_of(bytes: &[u8]) -> Result<CarrierInterpreted, ParseRefusal> {
    carrier::carrier(bytes)
}

/// Test 5: CP's last Sunday-week workbook and CPKC's first Saturday-week
/// workbook both state "Railroad: CPKC", year 2025. Each weekly cell keeps the
/// week its workbook states, so no weekly cell of one takes the key of a cell
/// of the other. Item 10 is the month before each week's last day, April 2025
/// in both, and the two filings disagree on it; only the workbook revision
/// keeps them apart, so the revision stays in the key.
#[test]
fn cpkc_same_key_distinct() {
    let cp = carrier_book_of(CP_2025_05_14.0).unwrap();
    let cpkc = carrier_book_of(CPKC_2025_05_14.0).unwrap();
    for i in [&cp, &cpkc] {
        assert_eq!(
            (i.receipt.reporter.as_str(), i.receipt.year),
            ("CPKC", 2025)
        );
    }
    let week = |basis, start, end| Period {
        basis,
        days: days(start, end),
    };
    assert_eq!(
        cp.receipt.weeks[0],
        (
            week(
                PeriodBasis::SundaySaturday,
                day(2025, 5, 4),
                day(2025, 5, 11)
            ),
            WeekSource::Stated
        )
    );
    assert_eq!(
        cpkc.receipt.weeks[0],
        (
            week(
                PeriodBasis::SaturdayFriday,
                day(2025, 5, 3),
                day(2025, 5, 10)
            ),
            WeekSource::Stated
        )
    );
    // CP's carloads table still names CPRS; the key takes the sheets' railroad.
    assert_eq!(
        cp.receipt.carload_railroads,
        BTreeSet::from(["CPRS".to_owned()])
    );
    let speed = |t: &CanonicalTable<Ep724Row>| {
        t.rows
            .iter()
            .find(|r| r.key.item == 1 && r.key.series[1] == "Intermodal")
            .unwrap()
            .key
            .clone()
    };
    let (a, b) = (speed(&cp.table), speed(&cpkc.table));
    assert_eq!(
        (&a.reporter, &a.measure, &a.series, a.occurrence),
        (&b.reporter, &b.measure, &b.series, b.occurrence)
    );
    assert_ne!(a.period, b.period);
    let count = |i: &CarrierInterpreted, kind: ReportKind| {
        i.table.rows.iter().filter(|r| r.key.kind == kind).count()
    };
    let (weekly_cp, weekly_cpkc) = (
        unrevised(&cp, ReportKind::Weekly),
        unrevised(&cpkc, ReportKind::Weekly),
    );
    assert_eq!(weekly_cp.len(), count(&cp, ReportKind::Weekly));
    assert_eq!(weekly_cpkc.len(), count(&cpkc, ReportKind::Weekly));
    assert!(weekly_cp.keys().all(|k| !weekly_cpkc.contains_key(k)));
    let (monthly_cp, monthly_cpkc) = (
        unrevised(&cp, ReportKind::Monthly),
        unrevised(&cpkc, ReportKind::Monthly),
    );
    assert_eq!(monthly_cp.len(), 6);
    assert!(monthly_cp.keys().eq(monthly_cpkc.keys()));
    assert!(monthly_cp.iter().all(|(k, r)| r.key != monthly_cpkc[k].key));
    let system_turns = |m: &BTreeMap<String, &Ep724Row>| {
        m.values()
            .find(|r| r.key.series[1] == "System" && r.key.series[2] == "Average Turns")
            .unwrap()
            .value
            .clone()
    };
    assert_eq!(system_turns(&monthly_cp), ValueState::Value("2.1".into()));
    assert_eq!(
        system_turns(&monthly_cpkc),
        ValueState::Value("1.1000000000000001".into())
    );
}

/// The `kind` rows of `i`, keyed with the workbook revision masked.
fn unrevised(i: &CarrierInterpreted, kind: ReportKind) -> BTreeMap<String, &Ep724Row> {
    i.table
        .rows
        .iter()
        .filter(|r| r.key.kind == kind)
        .map(|r| {
            let mut k: CellKey = r.key.clone();
            k.revision = Revision::Carrier {
                workbook: BlobRef::for_bytes(b""),
            };
            (serde_json::to_string(&k).unwrap(), r)
        })
        .collect()
}

/// Test 8, per-carrier half: three real carrier workbooks match their goldens.
#[test]
fn carrier_golden() {
    for ((bytes, digest, rows), n) in [
        (CPKC_2025_05_14, 502),
        (CP_2025_05_14, 498),
        (NS_2026_11_18, 485),
    ] {
        let i = carrier_book_of(bytes).unwrap();
        Golden::load(digest, rows).unwrap().check(&i.table).unwrap();
        assert_eq!(i.table.rows.len(), n);
        let revision = Revision::Carrier {
            workbook: BlobRef::for_bytes(bytes),
        };
        assert!(i.table.rows.iter().all(|r| r.key.revision == revision));
    }
    // NS states a Sunday week on its carloads sheet only, and files no item 10.
    let ns = carrier_book_of(NS_2026_11_18.0).unwrap().receipt;
    assert_eq!(ns.reporter, "NS");
    // The receipt names its workbook, item 2's registered columns and the
    // terminals filed there (the independent golden's ten, without "System").
    assert_eq!(ns.workbook, BlobRef::for_bytes(NS_2026_11_18.0));
    assert_eq!(
        ns.columns[&2],
        [Columns {
            headers: vec![vec![
                (1, "Terminal".to_owned()),
                (2, "Terminal Dwell Time".to_owned()),
            ]],
            values: vec![(2, String::new())],
        }]
    );
    assert!(!ns.columns.contains_key(&10));
    assert_eq!(
        ns.terminals.iter().map(String::as_str).collect::<Vec<_>>(),
        [
            "ATLANTA",
            "BELLEVUE",
            "BIRMINGHAM",
            "CHATTANOOGA",
            "CONWAY",
            "DECATUR",
            "ELKHART",
            "HARRISBURG",
            "MACON",
            "ROANOKE"
        ]
    );
    assert_eq!((ns.sub_no, ns.chemicals_segment), (5, true));
    assert_eq!(ns.items[&1], PeriodBasis::SaturdayFriday);
    assert_eq!(ns.items[&11], PeriodBasis::SundaySaturday);
    assert_eq!(ns.absent_items, vec![10]);
    assert_eq!(ns.weeks[2].1, WeekSource::SheetOne);
    assert_eq!(
        ns.weeks[4].0.days,
        days(day(2026, 11, 8), day(2026, 11, 15))
    );
    // Its "N/A" cells stay missing, never zero.
    assert_eq!(
        (
            ns.counts.value,
            ns.counts.zero,
            ns.counts.blank,
            ns.counts.missing
        ),
        (150, 24, 0, 311)
    );
    let cpkc = carrier_book_of(CPKC_2025_05_14.0).unwrap();
    let turns: Vec<&Ep724Row> = cpkc
        .table
        .rows
        .iter()
        .filter(|r| r.key.item == 10)
        .collect();
    assert!(!turns.is_empty());
    assert!(turns.iter().all(|r| r.key.kind == ReportKind::Monthly
        && r.key.period
            == Period {
                basis: PeriodBasis::PreviousMonth,
                days: days(day(2025, 4, 1), day(2025, 5, 1)),
            }));
}

/// Item 10 read by CP's trip map: the receipt names the header and value
/// columns the block matched, not item 10's own, and the keys carry the same
/// labels. Every other item's columns, and every value, match the original.
#[test]
fn carrier_trip_columns_follow_matched_block() {
    let cp = carrier_book_of(CP_2025_05_14.0).unwrap();
    let trip = carrier_book_of(CP_TRIP_SYNTHETIC).unwrap();
    let map = |b: &str, c: &str| Columns {
        headers: vec![vec![
            (1, "Region (Please Specify Destination Region)".to_owned()),
            (2, b.to_owned()),
            (3, c.to_owned()),
        ]],
        values: vec![(2, b.to_owned()), (3, c.to_owned())],
    };
    assert_eq!(
        cp.receipt.columns[&10],
        [map("Average Turns", "Planned Turns")]
    );
    assert_eq!(
        trip.receipt.columns[&10],
        [map("Trip Plan", "Trip Performance")]
    );
    let others = |i: &CarrierInterpreted| {
        let mut columns = i.receipt.columns.clone();
        columns.remove(&10);
        columns
    };
    assert_eq!(others(&trip), others(&cp));
    assert_eq!(trip.table.rows.len(), cp.table.rows.len());
    let mut item10 = 0;
    for (a, b) in cp.table.rows.iter().zip(&trip.table.rows) {
        let mut series = a.key.series.clone();
        if a.key.item == 10 {
            item10 += 1;
            series[2] = match series[2].as_str() {
                "Average Turns" => "Trip Plan",
                "Planned Turns" => "Trip Performance",
                other => panic!("item 10 column {other:?} outside its map"),
            }
            .to_owned();
        }
        assert_eq!(
            (b.key.item, &b.key.series, &b.value),
            (a.key.item, &series, &a.value)
        );
    }
    assert!(item10 > 0);
    eprintln!(
        "item 10: {item10} cells relabelled; {} rows and {} other items' columns equal",
        cp.table.rows.len(),
        others(&cp).len()
    );
}

/// A five-sheet carrier workbook: sheet 1 states NS's week of 2026-11-07 and
/// carries items 1 and 2, item 2's header reading `dwell`.
fn carrier_book(dwell: &str) -> Vec<u8> {
    let row = |r: u32, cells: &[(&str, &str)]| {
        let mut x = format!(r#"<row r="{r}">"#);
        for &(c, v) in cells {
            let at = format!("{c}{r}");
            x += &match v.parse::<f64>() {
                Ok(_) => format!(r#"<c r="{at}"><v>{v}</v></c>"#),
                Err(_) => text(&at, v),
            };
        }
        x + "</row>"
    };
    let sheet = |rows: &[String]| {
        format!(
            r#"<worksheet xmlns="{NS_MAIN}"><sheetData>{}</sheetData></worksheet>"#,
            rows.concat()
        )
    };
    let began = serial(day(2026, 11, 7)).to_string();
    let ended = serial(day(2026, 11, 13)).to_string();
    let first = sheet(&[
        row(1, &[("A", "EP 724 (Sub-No. 5) Rail Service Metrics")]),
        row(
            3,
            &[
                ("A", "Railroad: NS"),
                ("B", "Year: 2026"),
                ("D", "Date Week Began:"),
                ("E", &began),
            ],
        ),
        row(4, &[("D", "Date Week Ended:"), ("E", &ended)]),
        row(6, &[("A", "1. Average Train Speed by Train Type")]),
        row(7, &[("A", "Intermodal"), ("B", "25.1")]),
        row(9, &[("A", "2. Weekly Average Terminal Dwell Time")]),
        row(10, &[("A", "Terminal"), ("B", dwell)]),
        row(11, &[("A", "Atlanta"), ("B", "24.2")]),
    ]);
    let labelled = sheet(&[
        row(3, &[("D", "Date Week Began:")]),
        row(4, &[("D", "Date Week Ended:")]),
    ]);
    let empty = sheet(&[]);
    let sheets = [&first, &labelled, &empty, &labelled, &labelled];
    let mut entries = String::new();
    let mut rels = String::new();
    for (i, name) in (1..).zip(SHEETS) {
        let name = name.replace('&', "&amp;");
        entries += &format!(r#"<sheet name="{name}" sheetId="{i}" r:id="rId{i}"/>"#);
        rels += &format!(
            r#"<Relationship Id="rId{i}" Type="{NS_REL}/worksheet" Target="worksheets/sheet{i}.xml"/>"#
        );
    }
    let book = format!(
        r#"<workbook xmlns="{NS_MAIN}" xmlns:r="{NS_REL}"><sheets>{entries}</sheets></workbook>"#
    );
    let rels = format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#
    );
    let names: Vec<String> = (1..=5)
        .map(|i| format!("xl/worksheets/sheet{i}.xml"))
        .collect();
    let mut members = vec![
        ("xl/workbook.xml", book.as_bytes(), false),
        ("xl/_rels/workbook.xml.rels", rels.as_bytes(), false),
    ];
    for (name, xml) in names.iter().zip(sheets) {
        members.push((name.as_str(), xml.as_bytes(), true));
    }
    zip(&members)
}

/// Test 7, per-carrier half: layouts outside the registered maps are refused.
#[test]
fn carrier_unknown_layout_refused() {
    let detail = |bytes: &[u8]| carrier_book_of(bytes).unwrap_err().detail;
    assert_eq!(
        detail(&carrier_book("Yard Dwell")),
        "layout: an item's header matches no registered column map"
    );
    // The registered header reads on, to the items sheet 1 lacks.
    assert_eq!(
        detail(&carrier_book("Terminal Dwell Time")),
        "layout: a sheet lacks one of its registered items"
    );
    assert!(
        detail(&workbook(&sheet_xml("Measure", &fixture()), false))
            .starts_with("layout: sheet map")
    );
    // BNSF's filings name no railroad on any sheet; the reporter is not guessed.
    assert_eq!(
        detail(BNSF_2026_11_18),
        "header: workbook names no railroad"
    );
}
