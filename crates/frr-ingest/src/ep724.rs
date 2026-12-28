//! The legacy EP 724 weekly filings (SRC-US-041, BD-0032.3.1), one schema
//! version per workbook layout. Layout 1.0 is the STB's consolidated "All
//! Class I Railroads" workbook: one sheet whose six label columns (railroad,
//! category number, sub-category, measure, variable, sub-variable) are followed
//! by one column per weekly filing, headed by the filing's date serial.
//! Layout 2.0 is one carrier's own weekly workbook ([`carrier`]). A workbook
//! whose sheet or column map differs is refused (CV-6), never guessed.
//!
//! Every filing cell becomes one row keyed by reporter, item, measure, series,
//! label occurrence, definition segment, actual reporting period, report kind
//! and source revision. Its value state keeps a blank cell, a zero and a
//! missing value apart; a numeric value keeps its source lexeme.
//!
//! Each item has its own legal reporting period (49 CFR §1250.1(a), read
//! 2026-12-27 in LII's e-CFR copy):
//! - items §1250.2(a)(1)–(9), and the Chicago gateway figures of §1250.3:
//!   12:01 a.m. Saturday to 11:59 p.m. Friday;
//! - item (a)(10), grain shuttle turns: the previous calendar month, "included
//!   in the first weekly report of each month";
//! - item (a)(11), carloads by commodity: 12:01 a.m. Sunday to 11:59 p.m. Saturday.
//!
//! Not every filer keeps those weeks, and a row carries the week its reporter
//! filed ([`basis`]). A consolidated column holds the carriers' own filings
//! of its date: in the Week-0 workbook through 2026-11-18, item 1 intermodal
//! speed equals the carrier workbook filed that day in 423 of 424 CP filings,
//! 80 of 80 CPKC, 504 of 504 BNSF and 502 of 502 NS. Each carrier workbook
//! prints its week ("Date Week Began", "Date Week Ended"). Against the week
//! derived from the filing date, CP's filings (CPRS, through its last
//! consolidated column of 2025-05-07) and the Chicago gateway's state a
//! Sunday–Saturday week for every item. BNSF, CSX and CPKC state their carloads
//! on the same Saturday–Friday week as their other items. CN, KCS, NS and UP
//! state carloads Sunday–Saturday, as the rule says.
//!
//! Reports are due on Wednesday (§1250.1(b)), and a consolidated column is
//! headed by that Wednesday. Its week is the last one on the reporter's basis
//! that ends before the filing: the carrier workbook CSX filed for 2026-11-18
//! prints "Date Week Began" 2026-11-07 and "Date Week Ended" 2026-11-13, and
//! the AgTransport carloads mirror (SRC-US-049) dates every Sunday–Saturday
//! week by a Saturday "Week Ending Date" four days before its Wednesday
//! "Submission Date". The month of
//! item (a)(10) is the one before the month in which the filing's
//! Saturday–Friday week ends. BNSF reports its turns in that filing only and
//! zero in the others; UP and CPKC repeat the month's figure every week. Both
//! are kept as filed, and the filing date in the key tells them apart.
//!
//! Sub-No. 5 split chemicals out of item (a)(6)'s "All Other" service type, so
//! a reporter's cars-held rows start definition segment 2 at its first filing
//! that carries the "Chemical or Allied Products" category. Every other row is
//! segment 1.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    digest::ContentHash,
    time::{CivilDate, UtcMillis},
};
use serde::Serialize;

use crate::{
    BlobRef, BlobStore, CanonicalRow, CanonicalTable, ParseRefusal, Parser, ParserVersion,
    SchemaVersion, Snapshot, SrcId, carrier, refusal,
    xlsx::{self, Workbook, XlsxError},
};

pub const SOURCE: &str = "SRC-US-041";
/// The consolidated workbook's reporter label for the Chicago gateway figures (§1250.3).
pub const CHICAGO: &str = "Chicago";
/// The six label columns of layout 1.0, whitespace-normalized.
pub const CONSOLIDATED_LABELS: [&str; 6] = [
    "Railroad/ Region",
    "Category No.",
    "Sub-Category",
    "Measure",
    "Variable",
    "Sub-Variable",
];

pub fn source() -> SrcId {
    SrcId::new(SOURCE).expect("static source id")
}

/// Layout 1.0: the consolidated "All Class I Railroads" workbook.
pub fn consolidated_schema() -> SchemaVersion {
    SchemaVersion {
        source: source(),
        major: 1,
        minor: 0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PeriodBasis {
    SaturdayFriday,
    SundaySaturday,
    PreviousMonth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportKind {
    Weekly,
    Monthly,
}

/// Civil days `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Days {
    pub start: CivilDate,
    pub end: CivilDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Period {
    pub basis: PeriodBasis,
    pub days: Days,
}

/// Which filing of which workbook a cell came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Revision {
    /// A consolidated workbook whose last filing is `through`; the cell is in
    /// the column filed on `filed`.
    Consolidated {
        through: CivilDate,
        filed: CivilDate,
    },
    /// A mirror row (an AgTransport dataset) with the submission date it states.
    Mirror { submitted: CivilDate },
    /// A row of an STB portal dataset processed at `processed` (`data_processed`).
    Portal { processed: UtcMillis },
    /// A carrier's own weekly workbook, by blob address: a resubmitted workbook
    /// is another revision of the same cells.
    Carrier { workbook: BlobRef },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueState {
    /// A nonzero number, as its source lexeme.
    Value(String),
    Zero,
    /// A cell written with no value, or only whitespace.
    Blank,
    /// No figure: the cell is absent, or holds a marker such as "N/A".
    Missing {
        marker: Option<String>,
    },
}

/// The shared cell key (BD-0032.3.1 scope 2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CellKey {
    pub reporter: String,
    pub item: u8,
    pub measure: String,
    /// Sub-category, variable and sub-variable; an empty label stays an empty string.
    pub series: [String; 3],
    /// 1 for the first row with these labels, 2 for its first repeat, and so on.
    pub occurrence: u16,
    pub segment: u16,
    pub period: Period,
    pub kind: ReportKind,
    pub revision: Revision,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ep724Row {
    pub key: CellKey,
    pub value: ValueState,
    /// Days inside the period that the reporter's figure does not cover.
    pub gap: Option<Days>,
}

impl CanonicalRow for Ep724Row {
    fn key(&self) -> Vec<u8> {
        serde_json::to_vec(&self.key).expect("an EP 724 key has only JSON scalars and named fields")
    }

    fn row_hash(&self) -> ContentHash {
        ContentHash::hash(
            &serde_json::to_vec(self)
                .expect("an EP 724 row has only JSON scalars and named fields"),
        )
    }
}

/// A coverage gap known from outside the workbook bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KnownGap {
    pub reporter: &'static str,
    pub days: Days,
    pub source: &'static str,
}

/// Known coverage gaps. CSXT's week ending 2026-10-30 excludes 2026-10-27..2026-10-29
/// (STB rail service data change log, as recorded in BD-0032.3.1). The filings
/// and mirrors name the reporter "CSX"; the STB portal names it by its mark "CSXT".
pub fn known_gaps() -> Vec<KnownGap> {
    let day = |y, m, d| CivilDate::new(y, m, d).expect("static date");
    ["CSX", "CSXT"]
        .into_iter()
        .map(|reporter| KnownGap {
            reporter,
            days: Days {
                start: day(2026, 10, 27),
                end: day(2026, 10, 30),
            },
            source: "STB rail service data change log: CSXT week ending 2026-10-30",
        })
        .collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ValueCounts {
    pub value: u64,
    pub zero: u64,
    pub blank: u64,
    pub missing: u64,
}

impl ValueCounts {
    pub fn add(&mut self, state: &ValueState) {
        match state {
            ValueState::Value(_) => self.value += 1,
            ValueState::Zero => self.zero += 1,
            ValueState::Blank => self.blank += 1,
            ValueState::Missing { .. } => self.missing += 1,
        }
    }
}

/// The interpretation receipt of one workbook (BD-0032.3.1 scope 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Receipt {
    pub schema: (u16, u16),
    /// The workbook's blob address.
    pub workbook: BlobRef,
    pub sheets: Vec<String>,
    pub columns: Vec<String>,
    pub filings: usize,
    pub first_filed: CivilDate,
    pub through: CivilDate,
    /// Period basis of each reporter's items, the Chicago gateway included.
    pub bases: BTreeMap<String, BTreeMap<u8, PeriodBasis>>,
    /// The measure wording of each item as filed: the metric definitions read with the bytes.
    pub measures: BTreeMap<u8, BTreeSet<String>>,
    pub reporters: BTreeSet<String>,
    /// Terminals named under item (a)(2), and Chicago yards under §1250.3(a)(1).
    pub terminals: BTreeSet<String>,
    pub counts: ValueCounts,
    /// Label rows that repeat an earlier row's labels, keyed by occurrence.
    pub repeated_labels: u64,
    /// Each reporter's first filing in definition segment 2 of item (a)(6).
    pub segment_starts: BTreeMap<String, CivilDate>,
    pub gaps: Vec<KnownGap>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interpreted {
    pub table: CanonicalTable<Ep724Row>,
    pub receipt: Receipt,
}

pub(crate) fn xlsx_refusal(e: XlsxError) -> ParseRefusal {
    refusal(None, e.detail())
}

/// Collapse whitespace runs (including no-break spaces and line breaks) to one space.
pub(crate) fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `Some(is_zero)` when `s` is a decimal number lexeme, optionally signed, with an optional exponent.
fn decimal(s: &str) -> Option<bool> {
    let s = s.strip_prefix(['+', '-']).unwrap_or(s);
    let (mantissa, exponent) = match s.find(['e', 'E']) {
        Some(i) => (&s[..i], Some(&s[i + 1..])),
        None => (s, None),
    };
    if let Some(e) = exponent {
        let e = e.strip_prefix(['+', '-']).unwrap_or(e);
        if e.is_empty() || !e.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
    }
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = || int.bytes().chain(frac.bytes());
    if (int.is_empty() && frac.is_empty()) || !digits().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(digits().all(|b| b == b'0'))
}

/// The value state of a cell's text: blank when only whitespace, a number as
/// its lexeme, any other text a missing-value marker.
pub fn text_state(text: &str) -> ValueState {
    let t = text.trim();
    match decimal(t) {
        _ if t.is_empty() => ValueState::Blank,
        Some(true) => ValueState::Zero,
        Some(false) => ValueState::Value(t.to_owned()),
        None => ValueState::Missing {
            marker: Some(clean(t)),
        },
    }
}

/// The value state of one filing cell.
pub fn value_state(cell: Option<&xlsx::Cell>) -> Result<ValueState, &'static str> {
    let Some(cell) = cell else {
        return Ok(ValueState::Missing { marker: None });
    };
    let number = |n: &str| match decimal(n) {
        Some(true) => Some(ValueState::Zero),
        Some(false) => Some(ValueState::Value(n.to_owned())),
        None => None,
    };
    Ok(match &cell.value {
        None => ValueState::Blank,
        Some(xlsx::Value::Number(n)) => {
            number(n.as_str()).ok_or("value: numeric cell is not a number")?
        }
        Some(xlsx::Value::Text(t)) => text_state(t),
        Some(xlsx::Value::Error(e)) => ValueState::Missing {
            marker: Some(e.clone()),
        },
        Some(xlsx::Value::Bool(_) | xlsx::Value::Date(_)) => {
            return Err("value: a filing cell holds a boolean or a date");
        }
    })
}

/// 0 = Sunday … 6 = Saturday.
pub(crate) fn weekday(d: CivilDate) -> i64 {
    (d.days_since_unix_epoch() + 4).rem_euclid(7)
}

fn shift(d: CivilDate, days: i64) -> Result<CivilDate, ParseRefusal> {
    d.checked_add_days(days)
        .map_err(|_| refusal(None, "period: date out of range"))
}

/// The last day strictly before `filed` that falls on `day` (0 = Sunday).
fn last_before(filed: CivilDate, day: i64) -> Result<CivilDate, ParseRefusal> {
    let back = (weekday(filed) - day).rem_euclid(7);
    shift(filed, if back == 0 { -7 } else { -back })
}

/// The reporting period of a cell filed on `filed`.
pub fn period(basis: PeriodBasis, filed: CivilDate) -> Result<Period, ParseRefusal> {
    let days = match basis {
        PeriodBasis::SaturdayFriday => {
            let friday = last_before(filed, 5)?;
            Days {
                start: shift(friday, -6)?,
                end: shift(friday, 1)?,
            }
        }
        PeriodBasis::SundaySaturday => {
            let saturday = last_before(filed, 6)?;
            Days {
                start: shift(saturday, -6)?,
                end: shift(saturday, 1)?,
            }
        }
        PeriodBasis::PreviousMonth => {
            let friday = last_before(filed, 5)?;
            let (year, month) = if friday.month() == 1 {
                (friday.year() - 1, 12)
            } else {
                (friday.year(), friday.month() - 1)
            };
            let first = |y, m| {
                CivilDate::new(y, m, 1).map_err(|_| refusal(None, "period: month out of range"))
            };
            Days {
                start: first(year, month)?,
                end: first(friday.year(), friday.month())?,
            }
        }
    };
    Ok(Period { basis, days })
}

/// The period basis and report kind of a reporter's item, as its filings state
/// it (module doc), or `None` for an unregistered item.
pub fn basis(reporter: &str, item: u8) -> Option<(PeriodBasis, ReportKind)> {
    let weekly = |sunday: bool| {
        let basis = if sunday {
            PeriodBasis::SundaySaturday
        } else {
            PeriodBasis::SaturdayFriday
        };
        Some((basis, ReportKind::Weekly))
    };
    if reporter == CHICAGO {
        return if (1..=8).contains(&item) {
            weekly(true)
        } else {
            None
        };
    }
    match item {
        1..=9 => weekly(reporter == "CP"),
        10 => Some((PeriodBasis::PreviousMonth, ReportKind::Monthly)),
        11 => weekly(!matches!(reporter, "BNSF" | "CSX" | "CPKC")),
        _ => None,
    }
}

/// The part of `days` a known gap of `reporter` removes.
pub fn gap_in(gaps: &[KnownGap], reporter: &str, days: Days) -> Option<Days> {
    gaps.iter()
        .filter(|g| g.reporter == reporter)
        .find_map(|g| {
            let start = g.days.start.max(days.start);
            let end = g.days.end.min(days.end);
            (start < end).then_some(Days { start, end })
        })
}

struct Labels {
    reporter: String,
    item: u8,
    measure: String,
    series: [String; 3],
}

fn labels(row: &xlsx::Row) -> Result<Option<Labels>, ParseRefusal> {
    let at = Some(u64::from(row.index));
    let text = |column: u32| -> String {
        match row.get(column).and_then(|c| c.value.as_ref()) {
            Some(xlsx::Value::Text(t)) => clean(t),
            Some(xlsx::Value::Number(n)) => n.clone(),
            _ => String::new(),
        }
    };
    let reporter = text(1);
    let item = text(2);
    let measure = text(4);
    if reporter.is_empty() && item.is_empty() && measure.is_empty() {
        return Ok(None);
    }
    if reporter.is_empty() || measure.is_empty() {
        return Err(refusal(at, "labels: a row without its railroad or measure"));
    }
    let item: u8 = item
        .parse()
        .map_err(|_| refusal(at, "labels: category is not an item number"))?;
    if basis(&reporter, item).is_none() {
        return Err(refusal(
            at,
            "labels: item number matches no registered EP 724 item",
        ));
    }
    Ok(Some(Labels {
        reporter,
        item,
        measure,
        series: [text(3), text(5), text(6)],
    }))
}

/// The filing columns of a consolidated header, in column order.
fn filings(header: &xlsx::Row, date1904: bool) -> Result<Vec<(u32, CivilDate)>, ParseRefusal> {
    let layout = || {
        refusal(
            Some(1),
            "layout: column map matches no registered EP 724 layout",
        )
    };
    for (column, want) in (1_u32..).zip(CONSOLIDATED_LABELS) {
        match header.get(column).and_then(|c| c.value.as_ref()) {
            Some(xlsx::Value::Text(t)) if clean(t) == want => {}
            _ => return Err(layout()),
        }
    }
    let mut out: Vec<(u32, CivilDate)> = Vec::new();
    for cell in header.cells.iter().filter(|c| c.column > 6) {
        let Some(xlsx::Value::Number(n)) = &cell.value else {
            return Err(layout());
        };
        let filed = n
            .parse::<i64>()
            .ok()
            .and_then(|serial| xlsx::serial_date(serial, date1904))
            .ok_or_else(layout)?;
        let expected = out.last().map_or(7, |&(c, _)| c + 1);
        if cell.column != expected || out.last().is_some_and(|&(_, d)| d >= filed) {
            return Err(layout());
        }
        out.push((cell.column, filed));
    }
    if out.is_empty() {
        return Err(layout());
    }
    Ok(out)
}

fn is_chemical(series: &[String; 3]) -> bool {
    series[1].starts_with("Chemical")
}

/// Interpret a consolidated workbook (layout 1.0) into rows and a receipt.
pub fn consolidated(bytes: &[u8]) -> Result<Interpreted, ParseRefusal> {
    let book = Workbook::open(bytes).map_err(xlsx_refusal)?;
    let sheets: Vec<String> = book.sheet_names().into_iter().map(str::to_owned).collect();
    if sheets != ["Sheet1"] {
        return Err(refusal(
            None,
            "layout: sheet map matches no registered EP 724 layout",
        ));
    }
    let sheet = book.sheet("Sheet1").map_err(xlsx_refusal)?;
    let (header, body) = sheet
        .rows
        .split_first()
        .filter(|(h, _)| h.index == 1)
        .ok_or_else(|| refusal(None, "layout: no header row"))?;
    let filings = filings(header, book.date1904())?;
    let through = filings[filings.len() - 1].1;

    let mut parsed = Vec::with_capacity(body.len());
    for row in body {
        if let Some(l) = labels(row)? {
            parsed.push((row, l));
        }
    }

    // A reporter enters item (a)(6)'s segment 2 at its first filing with a chemical figure.
    let mut segment_starts: BTreeMap<String, CivilDate> = BTreeMap::new();
    for (row, l) in &parsed {
        if l.item != 6 || l.reporter == CHICAGO || !is_chemical(&l.series) {
            continue;
        }
        for &(column, filed) in &filings {
            let state = value_state(row.get(column))
                .map_err(|why| refusal(Some(u64::from(row.index)), why))?;
            if matches!(state, ValueState::Value(_) | ValueState::Zero) {
                let start = segment_starts.entry(l.reporter.clone()).or_insert(filed);
                *start = (*start).min(filed);
                break;
            }
        }
    }

    let gaps = known_gaps();
    let mut occurrences: BTreeMap<(String, u8, String, [String; 3]), u16> = BTreeMap::new();
    let mut counts = ValueCounts::default();
    let mut receipt_measures: BTreeMap<u8, BTreeSet<String>> = BTreeMap::new();
    let mut bases: BTreeMap<String, BTreeMap<u8, PeriodBasis>> = BTreeMap::new();
    let mut reporters = BTreeSet::new();
    let mut terminals = BTreeSet::new();
    let mut repeated_labels = 0_u64;
    let mut rows = Vec::with_capacity(parsed.len() * filings.len());
    for (row, l) in parsed {
        let at = Some(u64::from(row.index));
        let (basis, kind) = basis(&l.reporter, l.item)
            .ok_or_else(|| refusal(at, "labels: item number matches no registered EP 724 item"))?;
        let occurrence = occurrences
            .entry((
                l.reporter.clone(),
                l.item,
                l.measure.clone(),
                l.series.clone(),
            ))
            .or_insert(0);
        *occurrence = occurrence
            .checked_add(1)
            .ok_or_else(|| refusal(at, "labels: too many repeated label rows"))?;
        let occurrence = *occurrence;
        if occurrence > 1 {
            repeated_labels += 1;
        }
        let chicago = l.reporter == CHICAGO;
        bases
            .entry(l.reporter.clone())
            .or_default()
            .insert(l.item, basis);
        receipt_measures
            .entry(l.item)
            .or_default()
            .insert(l.measure.clone());
        if (l.item == 2 && !chicago) || (l.item == 1 && chicago) {
            let name = l.series.iter().find(|s| !s.is_empty()).cloned();
            terminals.extend(name);
        }
        reporters.insert(l.reporter.clone());
        let segment_start = if l.item == 6 && !chicago {
            segment_starts.get(&l.reporter).copied()
        } else {
            None
        };
        for &(column, filed) in &filings {
            let value = value_state(row.get(column)).map_err(|why| refusal(at, why))?;
            counts.add(&value);
            let period = period(basis, filed)?;
            let segment = match segment_start {
                Some(start) if filed >= start => 2,
                _ => 1,
            };
            rows.push(Ep724Row {
                gap: gap_in(&gaps, &l.reporter, period.days),
                key: CellKey {
                    reporter: l.reporter.clone(),
                    item: l.item,
                    measure: l.measure.clone(),
                    series: l.series.clone(),
                    occurrence,
                    segment,
                    period,
                    kind,
                    revision: Revision::Consolidated { through, filed },
                },
                value,
            });
        }
    }
    if rows.is_empty() {
        return Err(refusal(None, "layout: no filing rows"));
    }
    let mut columns: Vec<String> = CONSOLIDATED_LABELS
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    columns.push("filing date serial (one column per weekly filing)".to_owned());
    let receipt = Receipt {
        schema: (1, 0),
        workbook: BlobRef::for_bytes(bytes),
        sheets,
        columns,
        filings: filings.len(),
        first_filed: filings[0].1,
        through,
        bases,
        measures: receipt_measures,
        reporters,
        terminals,
        counts,
        repeated_labels,
        segment_starts,
        gaps,
    };
    Ok(Interpreted {
        table: CanonicalTable::new(rows),
        receipt,
    })
}

/// The SRC-US-041 adapter. It interprets each registered layout and refuses any other.
pub struct Ep724LegacyParser;

impl Parser for Ep724LegacyParser {
    type Row = Ep724Row;

    fn source(&self) -> SrcId {
        source()
    }

    fn version(&self) -> ParserVersion {
        let mut bytes = Vec::new();
        for code in [
            include_bytes!("ep724.rs").as_slice(),
            include_bytes!("carrier.rs"),
            include_bytes!("xlsx.rs"),
        ] {
            bytes.extend_from_slice(ContentHash::hash(code).as_bytes());
        }
        ParserVersion(ContentHash::hash(&bytes))
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<Ep724Row>, ParseRefusal> {
        let manifest = snapshot.manifest();
        if manifest.source != self.source() {
            return Err(refusal(None, "expected an SRC-US-041 snapshot"));
        }
        let [blob] = manifest.raw.as_slice() else {
            return Err(refusal(None, "expected one workbook blob"));
        };
        let bytes = blobs
            .read(blob)
            .ok_or_else(|| refusal(None, "workbook blob unavailable"))?;
        if BlobRef::for_bytes(&bytes) != *blob {
            return Err(refusal(None, "workbook blob hash mismatch"));
        }
        if manifest.schema == consolidated_schema() {
            return consolidated(&bytes).map(|i| i.table);
        }
        if manifest.schema == carrier::carrier_schema() {
            return carrier::carrier(&bytes).map(|i| i.table);
        }
        Err(refusal(
            None,
            "layout: schema version matches no registered EP 724 layout",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u8, d: u8) -> CivilDate {
        CivilDate::new(y, m, d).unwrap()
    }

    #[test]
    fn decimal_lexemes() {
        assert_eq!(decimal("32.700000000000003"), Some(false));
        assert_eq!(decimal("0"), Some(true));
        assert_eq!(decimal("-0.0"), Some(true));
        assert_eq!(decimal("4.9999999999999E-2"), Some(false));
        assert_eq!(decimal("N/A"), None);
        assert_eq!(decimal("."), None);
        assert_eq!(decimal("1e"), None);
    }

    #[test]
    fn weeks_end_before_the_filing() {
        let filed = day(2026, 11, 18);
        let sat_fri = period(PeriodBasis::SaturdayFriday, filed).unwrap().days;
        assert_eq!(
            (sat_fri.start, sat_fri.end),
            (day(2026, 11, 7), day(2026, 11, 14))
        );
        let sun_sat = period(PeriodBasis::SundaySaturday, filed).unwrap().days;
        assert_eq!(
            (sun_sat.start, sun_sat.end),
            (day(2026, 11, 8), day(2026, 11, 15))
        );
        let month = period(PeriodBasis::PreviousMonth, day(2026, 11, 11))
            .unwrap()
            .days;
        assert_eq!(
            (month.start, month.end),
            (day(2026, 10, 1), day(2026, 11, 1))
        );
        let january = period(PeriodBasis::PreviousMonth, day(2026, 1, 7))
            .unwrap()
            .days;
        assert_eq!(
            (january.start, january.end),
            (day(2025, 12, 1), day(2026, 1, 1))
        );
    }

    #[test]
    fn gap_is_clipped_to_the_period() {
        let gaps = known_gaps();
        let week = period(PeriodBasis::SaturdayFriday, day(2026, 11, 4))
            .unwrap()
            .days;
        assert_eq!(
            gap_in(&gaps, "CSX", week),
            Some(Days {
                start: day(2026, 10, 27),
                end: day(2026, 10, 30)
            })
        );
        assert_eq!(gap_in(&gaps, "NS", week), None);
        let later = period(PeriodBasis::SaturdayFriday, day(2026, 11, 11))
            .unwrap()
            .days;
        assert_eq!(gap_in(&gaps, "CSX", later), None);
    }
}
