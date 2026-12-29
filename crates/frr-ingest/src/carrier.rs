//! The EP 724 per-carrier weekly workbook (SRC-US-041 schema 2.0, BD-0032.3.1).
//!
//! Each Class I carrier files one workbook a week on the STB template: the
//! sheets of [`SHEETS`] in that order, then at most one helper sheet
//! ([`HELPER_SHEETS`]: a Chicago metrics, lookup or metadata sheet, which is
//! not interpreted and is named in the receipt). Sub-No. 4 and Sub-No. 5 share
//! this map. As in the consolidated layout, Sub-No. 5's chemicals category
//! starts definition segment 2 of item (a)(6).
//!
//! Unlike the consolidated workbook, a carrier workbook prints its reporting
//! week. Rows 3 and 4 of sheets 1, 2, 4 and 5 carry "Railroad:", "Year:",
//! "Date Week Began:" and "Date Week Ended:", and a row is keyed on the week
//! its sheet states. The two workbooks filed under "Railroad: CPKC" for 2025
//! week 19 (CP's, Sunday 2025-05-04, and CPKC's, Saturday 2025-05-03) therefore
//! stay two keys. Sheet 3 prints no labelled week, and a sheet that leaves both
//! dates blank takes sheet 1's; the receipt says which. A week is refused if it
//! is not seven days, does not start on Saturday or Sunday, or lies outside the
//! stated year. A workbook is refused if it names no railroad, a railroad
//! outside [`ALIASES`], or two different railroads. Filers' typos are not
//! repaired.
//!
//! Items are read by registered caption and column map. A block runs from its
//! caption (item number, a dot, the registered caption text) through its
//! registered header rows to the next caption on the sheet. Blank rows inside
//! it are template rows nobody filled. Item 9 ends at the template's note
//! asking for an explanation, and the explanations after it are notes. Outside
//! any block, a text-only row is a note and a figure is a refusal. Item 10 may
//! be absent (NS reports no shuttle turns); any other missing item is refused.
//! The carloads table's own railroad column is reported in the receipt, never
//! keyed: CP's last Sunday-week workbook, filed under "Railroad: CPKC", still
//! labels those rows CPRS.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::time::CivilDate;
use serde::Serialize;

use crate::{
    BlobRef, CanonicalTable, ParseRefusal, SchemaVersion,
    ep724::{
        self, CellKey, Days, Ep724Row, KnownGap, Period, PeriodBasis, ReportKind, Revision,
        ValueCounts, ValueState, clean, gap_in, known_gaps, value_state, weekday, xlsx_refusal,
    },
    refusal,
    xlsx::{self, Workbook},
};

/// The five item sheets of the carrier template, in order.
pub const SHEETS: [&str; 5] = [
    "Rail Service (Item Nos. 1-6)",
    "Grain Loadings (Item No. 7)",
    "Grain Car Order (Item No. 8)",
    "Coal & Grain Plans (Items 9-10)",
    "Carloadings (Item 11)",
];

/// Helper sheets a carrier workbook may add after the five. None is interpreted.
pub const HELPER_SHEETS: [&str; 4] = [
    "Chicago Metrics",
    "Item 11 - lookup",
    "XDO_METADATA",
    "ESRI_MAPINFO_SHEET",
];

/// A railroad as a sheet names it after "Railroad:", and the reporter of the
/// consolidated workbook it is. The KCS spellings are the filers' own.
pub const ALIASES: [(&str, &str); 12] = [
    ("BNSF", "BNSF"),
    ("CSX", "CSX"),
    ("NS", "NS"),
    ("UP", "UP"),
    ("CPKC", "CPKC"),
    ("CPRS", "CP"),
    ("KCSR", "KCS"),
    ("Kansas City Southern", "KCS"),
    ("Kansas City Southern Railroad", "KCS"),
    ("Kansas City Southern Railway", "KCS"),
    ("Kansas City Souther Railroad", "KCS"),
    ("Kcansas City Southern Railway", "KCS"),
];

pub fn carrier_schema() -> SchemaVersion {
    SchemaVersion {
        source: ep724::source(),
        major: 2,
        minor: 0,
    }
}

const A: u32 = 1;
const B: u32 = 2;
const C: u32 = 3;
const D: u32 = 4;
const E: u32 = 5;

type HeaderRow = &'static [(u32, &'static str)];
type Values = &'static [(u32, &'static str)];

/// One item block of the template: the sheet it is on (1-based), its item
/// number and table, caption text, header rows and value columns. A value
/// column's label is the series' last part.
struct Item {
    sheet: usize,
    item: u8,
    table: &'static str,
    caption: &'static str,
    headers: &'static [HeaderRow],
    values: Values,
}

const GRAIN_STATES: HeaderRow = &[
    (A, "State"),
    (
        B,
        "Total Grain Cars Loaded and Billed For All Ordering Systems",
    ),
    (
        C,
        "Total Grain Cars Loaded and Billed For Shuttle / Dedicated Train Service Ordering Systems",
    ),
    (
        D,
        "Total Grain Cars Loaded and Billed For Ordering Systems Other Than Shuttle / Dedicated Train Service",
    ),
];
const CARLOADS: HeaderRow = &[
    (A, "Railroad"),
    (B, "Commodity Group"),
    (C, "Commodity Group Code"),
    (D, "Originated"),
    (E, "Received"),
];

static ITEMS: [Item; 12] = [
    Item {
        sheet: 1,
        item: 1,
        table: "",
        caption: "Average Train Speed by Train Type",
        headers: &[],
        values: &[(B, "")],
    },
    Item {
        sheet: 1,
        item: 2,
        table: "",
        caption: "Weekly Average Terminal Dwell Time",
        headers: &[&[(A, "Terminal"), (B, "Terminal Dwell Time")]],
        values: &[(B, "")],
    },
    Item {
        sheet: 1,
        item: 3,
        table: "",
        caption: "Weekly Average Cars On Line by Car Type",
        headers: &[],
        values: &[(B, "")],
    },
    Item {
        sheet: 1,
        item: 4,
        table: "",
        caption: "Weekly Average Dwell Time at Origin",
        headers: &[],
        values: &[(B, "")],
    },
    Item {
        sheet: 1,
        item: 5,
        table: "",
        caption: "Weekly Average Number of Trains Holding",
        headers: &[
            &[(A, "Train Type"), (B, "Cause"), (E, "Total")],
            &[(B, "Crew"), (C, "Locomotive power"), (D, "Other")],
        ],
        values: &[
            (B, "Crew"),
            (C, "Locomotive power"),
            (D, "Other"),
            (E, "Total"),
        ],
    },
    Item {
        sheet: 1,
        item: 6,
        table: "",
        caption: "Weekly Average Number of Loaded and Empty Cars",
        headers: &[&[(B, "Loaded"), (C, "Empty")]],
        values: &[(B, "Loaded"), (C, "Empty")],
    },
    Item {
        sheet: 2,
        item: 7,
        table: "",
        caption: "Weekly total grain cars loaded and billed",
        headers: &[GRAIN_STATES],
        values: &[
            (B, "All Ordering Systems"),
            (C, "Shuttle / Dedicated Train Service"),
            (D, "Other Ordering Systems"),
        ],
    },
    Item {
        sheet: 3,
        item: 8,
        table: "",
        caption: "For the aggregated STCCs in Request No. 7",
        headers: &[
            &[
                (A, "State"),
                (B, "a. Running Total Number of Orders Placed"),
                (C, "b. Running Total of Orders Filled"),
                (D, "c. Unfilled Orders"),
            ],
            &[
                (D, "Number of Orders That Are 1-10 Days Past Due"),
                (E, "Number of Orders That Are 11+ Days Past Due"),
            ],
        ],
        values: &[
            (B, "Orders Placed"),
            (C, "Orders Filled"),
            (D, "Unfilled 1-10 Days Past Due"),
            (E, "Unfilled 11+ Days Past Due"),
        ],
    },
    Item {
        sheet: 4,
        item: 9,
        table: "",
        caption: "Weekly Average Coal Unit Train Loadings",
        headers: &[&[(A, "Region"), (B, "Loadings Plan"), (C, "Loadings Average")]],
        values: &[(B, "Loadings Plan"), (C, "Loadings Average")],
    },
    Item {
        sheet: 4,
        item: 10,
        table: "",
        caption: "Average Grain Shuttle Turns per Month",
        headers: &[&[
            (A, "Region (Please Specify Destination Region)"),
            (B, "Average Turns"),
            (C, "Planned Turns"),
        ]],
        values: &[(B, "Average Turns"), (C, "Planned Turns")],
    },
    Item {
        sheet: 5,
        item: 11,
        table: "i",
        caption: "i. Weekly Originated and Received Carloads by 22 Commodity",
        headers: &[CARLOADS],
        values: &[(D, "Originated"), (E, "Received")],
    },
    Item {
        sheet: 5,
        item: 11,
        table: "ii",
        caption: "ii. Weekly Originated and Received Carloads of Fertilizer",
        headers: &[CARLOADS],
        values: &[(D, "Originated"), (E, "Received")],
    },
];

/// CP files item 10 as trip plan and trip performance: another definition,
/// with its own column map.
const TRIP_HEADER: HeaderRow = &[
    (A, "Region (Please Specify Destination Region)"),
    (B, "Trip Plan"),
    (C, "Trip Performance"),
];
const TRIP_VALUES: Values = &[(B, "Trip Plan"), (C, "Trip Performance")];

/// The template note that closes item 9's rows.
const ITEM9_NOTE: &str = "If \"Loadings Plan\" data is not being reported";

/// Where a sheet's reporting week was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeekSource {
    /// The sheet's own "Date Week Began" and "Date Week Ended".
    Stated,
    /// Sheet 1's week: the sheet prints no labelled week, or leaves it blank.
    SheetOne,
}

/// One item block's registered columns, by column number (A = 1): its header
/// rows and its value columns with their series labels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Columns {
    pub headers: Vec<Vec<(u32, String)>>,
    pub values: Vec<(u32, String)>,
}

/// Item 2's system-average row label; it names no terminal.
const SYSTEM_ROW: &str = "System";

fn owned(row: &[(u32, &str)]) -> Vec<(u32, String)> {
    row.iter().map(|&(c, l)| (c, l.to_owned())).collect()
}

/// The interpretation receipt of one carrier workbook (BD-0032.3.1 scope 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CarrierReceipt {
    pub schema: (u16, u16),
    /// The workbook's blob address, which every key's revision names.
    pub workbook: BlobRef,
    pub sheets: Vec<String>,
    /// The registered column map of each item present.
    pub columns: BTreeMap<u8, Vec<Columns>>,
    /// The helper sheet after the five, if any; it is not interpreted.
    pub helper_sheet: Option<String>,
    /// 4 or 5, as sheet 1's title names it.
    pub sub_no: u8,
    /// The railroad as the sheets name it, and the reporter that is.
    pub named: BTreeSet<String>,
    pub reporter: String,
    pub year: i32,
    /// Each item sheet's reporting week, sheet 1 first, and where it was read.
    pub weeks: Vec<(Period, WeekSource)>,
    /// The period basis of each item present.
    pub items: BTreeMap<u8, PeriodBasis>,
    /// Registered items the workbook leaves out (only item 10 may be).
    pub absent_items: Vec<u8>,
    /// The caption of each item block as filed: the metric definitions read with the bytes.
    pub measures: BTreeMap<u8, BTreeSet<String>>,
    pub counts: ValueCounts,
    pub repeated_labels: u64,
    /// Text rows that are notes, not data rows.
    pub notes: u64,
    /// Whether item (a)(6) carries a chemicals figure, putting it in segment 2.
    pub chemicals_segment: bool,
    /// The carloads table's railroad column, as filed.
    pub carload_railroads: BTreeSet<String>,
    /// Terminals named under item (a)(2), without the system-average row.
    pub terminals: BTreeSet<String>,
    pub gaps: Vec<KnownGap>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarrierInterpreted {
    pub table: CanonicalTable<Ep724Row>,
    pub receipt: CarrierReceipt,
}

fn at(row: &xlsx::Row) -> Option<u64> {
    Some(u64::from(row.index))
}

/// A cell's text as a label: text, a number's lexeme or an error code, whitespace-normalized.
fn text(row: &xlsx::Row, column: u32) -> String {
    match row.get(column).and_then(|c| c.value.as_ref()) {
        Some(xlsx::Value::Text(t) | xlsx::Value::Number(t) | xlsx::Value::Error(t)) => clean(t),
        _ => String::new(),
    }
}

fn fold(s: &str) -> String {
    clean(s).to_lowercase()
}

/// No cell holds anything but whitespace.
fn blank(row: &xlsx::Row) -> bool {
    row.cells.iter().all(|c| match &c.value {
        None => true,
        Some(xlsx::Value::Text(t)) => t.trim().is_empty(),
        Some(_) => false,
    })
}

/// `-?\d+(\.\d+)?([eE][-+]?\d+)?`
fn figure_text(s: &str) -> bool {
    let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    let s = s.strip_prefix('-').unwrap_or(s);
    let n = digits(s);
    if n == 0 {
        return false;
    }
    let mut rest = &s[n..];
    if let Some(r) = rest.strip_prefix('.') {
        let m = digits(r);
        if m == 0 {
            return false;
        }
        rest = &r[m..];
    }
    if let Some(r) = rest.strip_prefix(['e', 'E']) {
        let r = r.strip_prefix(['+', '-']).unwrap_or(r);
        let m = digits(r);
        if m == 0 {
            return false;
        }
        rest = &r[m..];
    }
    rest.is_empty()
}

/// Some cell holds a figure.
fn figure(row: &xlsx::Row) -> bool {
    row.cells.iter().any(|c| match &c.value {
        Some(xlsx::Value::Number(_) | xlsx::Value::Bool(_) | xlsx::Value::Date(_)) => true,
        Some(xlsx::Value::Text(t)) => figure_text(t.trim()),
        _ => false,
    })
}

/// The caption text after "N." when `row` opens item `number` with `prefix`.
fn caption(row: &xlsx::Row, number: u8, prefix: &str) -> Option<String> {
    let a = text(row, A);
    let n = a.bytes().take_while(u8::is_ascii_digit).count();
    if !(1..=2).contains(&n) || a[..n].parse::<u8>().ok()? != number {
        return None;
    }
    let rest = a[n..].strip_prefix('.')?.trim_start();
    fold(rest)
        .starts_with(&fold(prefix))
        .then(|| rest.to_owned())
}

fn header_matches(row: &xlsx::Row, header: HeaderRow) -> bool {
    header
        .iter()
        .all(|&(column, label)| fold(&text(row, column)) == fold(label))
}

fn row_at(sheet: &xlsx::Sheet, index: u32) -> Option<&xlsx::Row> {
    sheet.rows.iter().find(|r| r.index == index)
}

/// A week date in column E: a whole serial or "M/D/YYYY" text; `None` when blank.
fn week_date(row: &xlsx::Row, date1904: bool) -> Result<Option<CivilDate>, ParseRefusal> {
    let bad = || refusal(at(row), "header: week date is not a date");
    let Some(value) = row.get(E).and_then(|c| c.value.as_ref()) else {
        return Ok(None);
    };
    match value {
        xlsx::Value::Text(t) if t.trim().is_empty() => Ok(None),
        xlsx::Value::Number(n) => {
            let (whole, ok) = match n.split_once('.') {
                None => (n.as_str(), true),
                Some((w, f)) => (w, !f.is_empty() && f.bytes().all(|b| b == b'0')),
            };
            if !ok || whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
                return Err(bad());
            }
            let serial: i64 = whole.parse().map_err(|_| bad())?;
            xlsx::serial_date(serial, date1904)
                .map(Some)
                .ok_or_else(bad)
        }
        xlsx::Value::Text(t) => {
            let parts: Vec<&str> = t.trim().split('/').collect();
            let &[m, d, y] = parts.as_slice() else {
                return Err(bad());
            };
            let digits = |s: &str, lens: std::ops::RangeInclusive<usize>| {
                lens.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
            };
            if !digits(m, 1..=2) || !digits(d, 1..=2) || !digits(y, 4..=4) {
                return Err(bad());
            }
            let y: i32 = y.parse().map_err(|_| bad())?;
            let m: u8 = m.parse().map_err(|_| bad())?;
            let d: u8 = d.parse().map_err(|_| bad())?;
            CivilDate::new(y, m, d).map(Some).map_err(|_| bad())
        }
        _ => Err(bad()),
    }
}

fn add_days(d: CivilDate, days: i64) -> Result<CivilDate, ParseRefusal> {
    d.checked_add_days(days)
        .map_err(|_| refusal(None, "period: date out of range"))
}

/// The calendar month before the one holding the week's last day.
fn previous_month(week: Days) -> Result<Period, ParseRefusal> {
    let last = add_days(week.end, -1)?;
    let first =
        |y, m| CivilDate::new(y, m, 1).map_err(|_| refusal(None, "period: month out of range"));
    let (year, month) = if last.month() == 1 {
        (last.year() - 1, 12)
    } else {
        (last.year(), last.month() - 1)
    };
    Ok(Period {
        basis: PeriodBasis::PreviousMonth,
        days: Days {
            start: first(year, month)?,
            end: first(last.year(), last.month())?,
        },
    })
}

/// One item block as read: the header rows and value columns it matched,
/// which for CP's item 10 may be the trip map rather than the item's own.
struct Block<'a> {
    sheet: usize,
    spec: &'static Item,
    headers: Vec<HeaderRow>,
    values: Values,
    measure: String,
    rows: Vec<&'a xlsx::Row>,
}

/// Interpret one carrier workbook. Every key's revision names the workbook's
/// own blob address, hashed here from `bytes`, so no caller can attribute a
/// workbook's cells to another workbook.
pub fn carrier(bytes: &[u8]) -> Result<CarrierInterpreted, ParseRefusal> {
    let workbook = BlobRef::for_bytes(bytes);
    let book = Workbook::open(bytes).map_err(xlsx_refusal)?;
    let names: Vec<String> = book.sheet_names().into_iter().map(str::to_owned).collect();
    let (five, helper) = names.split_at(names.len().min(SHEETS.len()));
    let helper_sheet = match helper {
        [] => None,
        [h] if HELPER_SHEETS.contains(&h.as_str()) => Some(h.clone()),
        _ => None,
    };
    if five != SHEETS || helper.len() != usize::from(helper_sheet.is_some()) {
        return Err(refusal(
            None,
            "layout: sheet map matches no registered EP 724 layout",
        ));
    }
    let sheets = SHEETS
        .iter()
        .map(|name| book.sheet(name).map_err(xlsx_refusal))
        .collect::<Result<Vec<_>, _>>()?;
    let empty = xlsx::Row {
        index: 0,
        cells: Vec::new(),
    };
    let sub_no = row_at(&sheets[0], 1)
        .map(|r| text(r, A))
        .and_then(|t| match t.strip_prefix("EP 724 (Sub-No. ")?.as_bytes() {
            [b'4', b')', ..] => Some(4),
            [b'5', b')', ..] => Some(5),
            _ => None,
        })
        .ok_or_else(|| refusal(Some(1), "layout: sheet 1 names no EP 724 sub-number"))?;

    // Headers.
    let mut named = BTreeSet::new();
    let mut year: Option<i32> = None;
    let mut stated: [Option<(CivilDate, CivilDate)>; 5] = [None; 5];
    for (s, sheet) in sheets.iter().enumerate() {
        let r3 = row_at(sheet, 3).unwrap_or(&empty);
        let r4 = row_at(sheet, 4).unwrap_or(&empty);
        if let Some(name) = text(r3, A).strip_prefix("Railroad:") {
            let name = clean(name);
            if !name.is_empty() {
                named.insert(name);
            }
        }
        if let Some(y) = text(r3, B).strip_prefix("Year:") {
            let y = clean(y);
            if !y.is_empty() {
                if y.len() != 4 || !y.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(refusal(at(r3), "header: year is not a year"));
                }
                let y: i32 = y
                    .parse()
                    .map_err(|_| refusal(at(r3), "header: year is not a year"))?;
                if year.is_some_and(|seen| seen != y) {
                    return Err(refusal(at(r3), "header: sheets state different years"));
                }
                year = Some(y);
            }
        }
        if s == 2 {
            continue;
        }
        if !fold(&text(r3, D)).starts_with("date week began")
            || !fold(&text(r4, D)).starts_with("date week ended")
        {
            return Err(refusal(at(r3), "header: no labelled reporting week"));
        }
        let began = week_date(r3, book.date1904())?;
        let ended = week_date(r4, book.date1904())?;
        match (began, ended) {
            (None, None) if s == 0 => {
                return Err(refusal(at(r3), "header: sheet 1 states no reporting week"));
            }
            (None, None) => {}
            (Some(b), Some(e)) => stated[s] = Some((b, e)),
            _ => return Err(refusal(at(r3), "header: half a reporting week")),
        }
    }
    if named.is_empty() {
        return Err(refusal(None, "header: workbook names no railroad"));
    }
    let mut reporters = BTreeSet::new();
    for name in &named {
        let reporter = ALIASES
            .iter()
            .find(|(alias, _)| alias == name)
            .map(|&(_, reporter)| reporter)
            .ok_or_else(|| {
                refusal(
                    Some(3),
                    "header: railroad matches no registered EP 724 reporter",
                )
            })?;
        reporters.insert(reporter);
    }
    let reporter = match reporters.into_iter().collect::<Vec<_>>().as_slice() {
        [one] => (*one).to_owned(),
        _ => return Err(refusal(Some(3), "header: sheets name different railroads")),
    };
    let year = year.ok_or_else(|| refusal(Some(3), "header: workbook states no year"))?;
    let Some(first_week) = stated[0] else {
        return Err(refusal(Some(3), "header: sheet 1 states no reporting week"));
    };
    let mut weeks = Vec::with_capacity(5);
    for week in stated {
        let ((began, ended), source) = match week {
            Some(w) => (w, WeekSource::Stated),
            None => (first_week, WeekSource::SheetOne),
        };
        if ended.days_since_unix_epoch() - began.days_since_unix_epoch() != 6 {
            return Err(refusal(Some(3), "header: reporting week is not seven days"));
        }
        let basis = match weekday(began) {
            6 => PeriodBasis::SaturdayFriday,
            0 => PeriodBasis::SundaySaturday,
            _ => {
                return Err(refusal(
                    Some(3),
                    "header: reporting week starts on neither Saturday nor Sunday",
                ));
            }
        };
        if year != began.year() && year != ended.year() {
            return Err(refusal(
                Some(3),
                "header: reporting week is outside the stated year",
            ));
        }
        let days = Days {
            start: began,
            end: add_days(ended, 1)?,
        };
        weeks.push((Period { basis, days }, source));
    }

    // Item blocks.
    let mut notes = 0_u64;
    let mut blocks = Vec::new();
    let mut absent_items = Vec::new();
    for (s, sheet) in sheets.iter().enumerate() {
        let wanted: Vec<&'static Item> = ITEMS.iter().filter(|i| i.sheet == s + 1).collect();
        let rows: Vec<&xlsx::Row> = sheet.rows.iter().filter(|r| r.index > 4).collect();
        let (mut i, mut k) = (0, 0);
        while let Some(&row) = rows.get(i) {
            let opened = wanted
                .get(k)
                .and_then(|&spec| caption(row, spec.item, spec.caption).map(|c| (spec, c)));
            let Some((spec, measure)) = opened else {
                i += 1;
                if blank(row) {
                    continue;
                }
                if figure(row) {
                    return Err(refusal(at(row), "layout: figures outside any item block"));
                }
                notes += 1;
                continue;
            };
            i += 1;
            let mut values = spec.values;
            let mut headers: Vec<HeaderRow> = spec.headers.to_vec();
            for (h, &header) in spec.headers.iter().enumerate() {
                while rows.get(i).is_some_and(|&r| blank(r)) {
                    i += 1;
                }
                let unmatched = |row: Option<u64>| {
                    refusal(
                        row,
                        "layout: an item's header matches no registered column map",
                    )
                };
                let Some(&row) = rows.get(i) else {
                    return Err(unmatched(None));
                };
                if !header_matches(row, header) {
                    if spec.item == 10 && h == 0 && header_matches(row, TRIP_HEADER) {
                        headers[h] = TRIP_HEADER;
                        values = TRIP_VALUES;
                    } else {
                        return Err(unmatched(at(row)));
                    }
                }
                i += 1;
            }
            let later = &wanted[k + 1..];
            let mut explained = false;
            let mut data = Vec::new();
            while let Some(&row) = rows.get(i) {
                if later
                    .iter()
                    .any(|n| caption(row, n.item, n.caption).is_some())
                {
                    break;
                }
                i += 1;
                if blank(row) {
                    continue;
                }
                let label = text(row, if spec.item == 11 { B } else { A });
                if spec.item == 9 && fold(&label).starts_with(&fold(ITEM9_NOTE)) {
                    explained = true;
                }
                if spec.item == 9 && explained {
                    if figure(row) {
                        return Err(refusal(at(row), "layout: figures after item 9's note"));
                    }
                    notes += 1;
                    continue;
                }
                data.push(row);
            }
            blocks.push(Block {
                sheet: s + 1,
                spec,
                headers,
                values,
                measure,
                rows: data,
            });
            k += 1;
        }
        if let Some(missing) = wanted.get(k) {
            if missing.item != 10 || k + 1 != wanted.len() {
                return Err(refusal(
                    None,
                    "layout: a sheet lacks one of its registered items",
                ));
            }
            absent_items.push(missing.item);
        }
    }

    // Rows.
    let chemicals_segment = blocks.iter().filter(|b| b.spec.item == 6).any(|b| {
        b.rows.iter().any(|row| {
            fold(&text(row, A)).starts_with("chemical")
                && b.values.iter().any(|&(column, _)| {
                    matches!(
                        value_state(row.get(column)),
                        Ok(ValueState::Zero | ValueState::Value(_))
                    )
                })
        })
    });
    let gaps = known_gaps();
    let mut occurrences: BTreeMap<(u8, String, [String; 3]), u16> = BTreeMap::new();
    let mut counts = ValueCounts::default();
    let mut repeated_labels = 0_u64;
    let mut carload_railroads = BTreeSet::new();
    let mut items = BTreeMap::new();
    let mut measures: BTreeMap<u8, BTreeSet<String>> = BTreeMap::new();
    let mut table_rows = Vec::new();
    for b in &blocks {
        let week = weeks[b.sheet - 1].0;
        let (period, kind) = if b.spec.item == 10 {
            (previous_month(week.days)?, ReportKind::Monthly)
        } else {
            (week, ReportKind::Weekly)
        };
        items.insert(b.spec.item, period.basis);
        measures
            .entry(b.spec.item)
            .or_default()
            .insert(b.measure.clone());
        let segment = if b.spec.item == 6 && chemicals_segment {
            2
        } else {
            1
        };
        for &row in &b.rows {
            let label = if b.spec.item == 11 {
                let railroad = text(row, A);
                if !railroad.is_empty() {
                    carload_railroads.insert(railroad);
                }
                text(row, B)
            } else {
                text(row, A)
            };
            if label.is_empty() {
                if figure(row) {
                    return Err(refusal(at(row), "labels: a data row without its label"));
                }
                continue;
            }
            for &(column, column_label) in b.values {
                let series = [
                    b.spec.table.to_owned(),
                    label.clone(),
                    column_label.to_owned(),
                ];
                let occurrence = occurrences
                    .entry((b.spec.item, b.measure.clone(), series.clone()))
                    .or_insert(0);
                *occurrence = occurrence
                    .checked_add(1)
                    .ok_or_else(|| refusal(at(row), "labels: too many repeated label rows"))?;
                let occurrence = *occurrence;
                if occurrence > 1 {
                    repeated_labels += 1;
                }
                let value = value_state(row.get(column)).map_err(|why| refusal(at(row), why))?;
                counts.add(&value);
                table_rows.push(Ep724Row {
                    gap: gap_in(&gaps, &reporter, period.days),
                    key: CellKey {
                        reporter: reporter.clone(),
                        item: b.spec.item,
                        measure: b.measure.clone(),
                        series,
                        occurrence,
                        segment,
                        period,
                        kind,
                        revision: Revision::Carrier { workbook },
                    },
                    value,
                });
            }
        }
    }
    if table_rows.is_empty() {
        return Err(refusal(None, "layout: no filing rows"));
    }
    // The columns each block matched, in sheet and template order (the
    // order of `ITEMS`), so the receipt names the map its keys were read by.
    let mut columns: BTreeMap<u8, Vec<Columns>> = BTreeMap::new();
    for b in &blocks {
        columns.entry(b.spec.item).or_default().push(Columns {
            headers: b.headers.iter().copied().map(owned).collect(),
            values: owned(b.values),
        });
    }
    let terminals = table_rows
        .iter()
        .filter(|r| r.key.item == 2)
        .filter_map(|r| r.key.series.iter().find(|s| !s.is_empty()))
        .filter(|name| name.as_str() != SYSTEM_ROW)
        .cloned()
        .collect();
    let receipt = CarrierReceipt {
        schema: (2, 0),
        workbook,
        sheets: names,
        columns,
        helper_sheet,
        sub_no,
        named,
        reporter,
        year,
        weeks,
        items,
        absent_items,
        measures,
        counts,
        repeated_labels,
        notes,
        chemicals_segment,
        carload_railroads,
        terminals,
        gaps,
    };
    Ok(CarrierInterpreted {
        table: CanonicalTable::new(table_rows),
        receipt,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_are_decimal_lexemes() {
        for yes in ["0", "12", "-3", "4.5", "1E5", "2.5e-3", "7e+2"] {
            assert!(figure_text(yes), "{yes}");
        }
        for no in [
            "",
            "-",
            "5.",
            ".5",
            "1e",
            "N/A",
            "11,392",
            "24.0 Days",
            "#N/A",
        ] {
            assert!(!figure_text(no), "{no}");
        }
    }

    #[test]
    fn caption_needs_number_and_text() {
        let row = |a: &str| xlsx::Row {
            index: 9,
            cells: vec![xlsx::Cell {
                column: A,
                value: Some(xlsx::Value::Text(a.to_owned())),
            }],
        };
        let item3 = "Weekly Average Cars On Line by Car Type";
        assert_eq!(
            caption(&row("3. Weekly Average Cars On Line by Car Type"), 3, item3).as_deref(),
            Some("Weekly Average Cars On Line by Car Type")
        );
        // A KCS terminal numbered like a caption is a data row.
        assert_eq!(caption(&row("3.  LAREDO"), 3, item3), None);
        assert_eq!(caption(&row("13. Weekly Average Cars"), 3, item3), None);
        assert_eq!(
            caption(
                &row("11.\u{a0}ii. Weekly Originated and Received Carloads of Fertilizer"),
                11,
                ITEMS[11].caption
            )
            .as_deref(),
            Some("ii. Weekly Originated and Received Carloads of Fertilizer")
        );
        assert_eq!(
            caption(
                &row("11. ii. Weekly Originated and Received Carloads of Fertilizer"),
                11,
                ITEMS[10].caption
            ),
            None
        );
    }

    #[test]
    fn month_before_the_weeks_last_day() {
        let day = |y, m, d| CivilDate::new(y, m, d).unwrap();
        let january = Days {
            start: day(2025, 12, 27),
            end: day(2026, 1, 3),
        };
        assert_eq!(
            previous_month(january).unwrap().days,
            Days {
                start: day(2025, 12, 1),
                end: day(2026, 1, 1)
            }
        );
        let may = Days {
            start: day(2025, 5, 3),
            end: day(2025, 5, 10),
        };
        assert_eq!(
            previous_month(may).unwrap().days,
            Days {
                start: day(2025, 4, 1),
                end: day(2025, 5, 1)
            }
        );
    }
}
