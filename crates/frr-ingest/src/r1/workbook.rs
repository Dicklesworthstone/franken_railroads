//! Workbook addressing shared with Schedules 720 and 755. Each registered
//! layout binds the cover, fiscal close, schedule titles, row addresses
//! and both printed line numbers. Never follow workbook links or run Excel.

use super::{Cell, FiledLine, Filing, Scope, at, mileage, road, tracks};
use crate::{
    CanonicalTable, ParseRefusal, refusal,
    xlsx::{Row, Sheet, Value, Workbook, XlsxError},
};
use frr_core::ContentHash;

const INITIALS: &str = "Road Initials: BNSF Year: 2025";
const COLUMNS: [&str; 9] = [
    "(a)", "(b)", "(c)", "(d)", "(e)", "(f)", "(g)", "(h)", "(i)",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Bnsf2025,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Mileage,
    States,
    Traffic,
    Statistics,
}

pub struct R1Workbook<'a> {
    book: Workbook<'a>,
    layout: Layout,
    filing: Filing,
}

fn xlsx(error: XlsxError) -> ParseRefusal {
    refusal(None, error.detail())
}

pub(super) fn value(row: &Row, column: u32) -> Result<&str, ParseRefusal> {
    match row.get(column).and_then(|cell| cell.value.as_ref()) {
        None => Ok(""),
        Some(Value::Number(s) | Value::Text(s)) => Ok(s.trim()),
        Some(_) => Err(refusal(
            Some(row.index.into()),
            "R-1: unexpected Excel cell type",
        )),
    }
}

fn compact(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn row(sheet: &Sheet, index: u32) -> Result<&Row, ParseRefusal> {
    sheet
        .rows
        .binary_search_by_key(&index, |r| r.index)
        .map(|i| &sheet.rows[i])
        .map_err(|_| refusal(Some(index.into()), "R-1: missing registered row"))
}

pub(super) fn expect(
    sheet: &Sheet,
    index: u32,
    column: u32,
    text: &str,
) -> Result<(), ParseRefusal> {
    if compact(value(row(sheet, index)?, column)?) != text {
        return Err(refusal(
            Some(index.into()),
            "R-1: unexpected respondent, year or layout",
        ));
    }
    Ok(())
}

fn columns(sheet: &Sheet, index: u32, first: u32) -> Result<(), ParseRefusal> {
    for (i, name) in COLUMNS.iter().enumerate() {
        expect(sheet, index, first + i as u32, name)?;
    }
    Ok(())
}

fn instructions(sheet: &Sheet, registered: &[(u32, u32, &str)]) -> Result<(), ParseRefusal> {
    for &(i, j, phrase) in registered {
        if !compact(value(row(sheet, i)?, j)?).contains(phrase) {
            return Err(refusal(
                Some(i.into()),
                "R-1: unrecognized schedule instruction",
            ));
        }
    }
    Ok(())
}

/// Bind complete instruction cells, in spreadsheet order. Whitespace
/// wrapping may vary. Changing a threshold or moving a note may not.
pub(super) fn instruction_pin(
    sheet: &Sheet,
    rows: impl IntoIterator<Item = u32>,
    columns: &[u32],
    pin: &str,
) -> Result<(), ParseRefusal> {
    let mut bytes = Vec::new();
    for i in rows {
        let r = sheet
            .rows
            .binary_search_by_key(&i, |r| r.index)
            .ok()
            .map(|j| &sheet.rows[j]);
        for &c in columns {
            let s = compact(r.map(|r| value(r, c)).transpose()?.unwrap_or_default());
            bytes.extend((s.len() as u64).to_be_bytes());
            bytes.extend(s.as_bytes());
        }
    }
    if ContentHash::hash(&bytes).to_string() != pin {
        return Err(refusal(
            None,
            "R-1: instructions differ from the registered layout",
        ));
    }
    Ok(())
}

/// A pair of printed line numbers at the left and right of one table.
/// Row indexes in the .xlsx file are independent of these numbers.
pub fn addressed(
    sheet: &Sheet,
    index: u32,
    bookends: [u32; 2],
    line: u16,
) -> Result<&Row, ParseRefusal> {
    let record = row(sheet, index)?;
    let name = line.to_string();
    for column in bookends {
        if value(record, column)? != name {
            return Err(at(line, "R-1: printed line numbers disagree with layout"));
        }
    }
    Ok(record)
}

fn mile_cells<const N: usize>(
    record: &Row,
    start: u32,
    line: u16,
) -> Result<[Cell; N], ParseRefusal> {
    let mut cells = [None; N];
    for (offset, slot) in cells.iter_mut().enumerate() {
        let col = start + offset as u32;
        if let Some(v) = record.get(col).and_then(|c| c.value.as_ref()) {
            let Value::Number(s) = v else {
                return Err(at(line, "R-1: expected a numeric quantity cell"));
            };
            *slot = mileage(s, line)?;
        }
    }
    Ok(cells)
}

fn sheet(book: &Workbook<'_>, name: &str) -> Result<Sheet, ParseRefusal> {
    if book.sheet_names().iter().filter(|s| **s == name).count() != 1 {
        return Err(refusal(None, "R-1: ambiguous or missing worksheet"));
    }
    book.sheet(name).map_err(xlsx)
}

impl<'a> R1Workbook<'a> {
    pub fn open(bytes: &'a [u8]) -> Result<Self, ParseRefusal> {
        let book = Workbook::open(bytes).map_err(xlsx)?;
        let cover = sheet(&book, "Cover")?;
        expect(&cover, 11, 1, "ANNUAL REPORT")?;
        expect(&cover, 14, 1, "BNSF RAILWAY COMPANY")?;
        expect(&cover, 29, 1, "YEAR ENDED DECEMBER 31, 2025")?;
        let filing = Filing {
            source: "SRC-US-032",
            respondent: "BNSF".into(),
            fiscal_year_end: "2025-12-31".into(),
            revision: ContentHash::hash(bytes),
            instructions: "700 Instr + 702!B3:C7",
        };
        Ok(Self {
            book,
            layout: Layout::Bnsf2025,
            filing,
        })
    }

    pub fn filing(&self) -> &Filing {
        &self.filing
    }
    pub fn layout(&self) -> Layout {
        self.layout
    }

    pub(super) fn instructions_755(&self) -> Result<Sheet, ParseRefusal> {
        match self.layout {
            Layout::Bnsf2025 => sheet(&self.book, "755 Instr."),
        }
    }

    pub fn schedule(&self, tab: Tab) -> Result<Sheet, ParseRefusal> {
        let (name, header, title) = match (self.layout, tab) {
            (Layout::Bnsf2025, Tab::Mileage) => (
                "700",
                (1, 1),
                (2, 1, "700. MILEAGE OPERATED AT CLOSE OF YEAR"),
            ),
            (Layout::Bnsf2025, Tab::States) => (
                "702",
                (31, 14),
                (
                    1,
                    2,
                    "702. MILES OF ROAD AT CLOSE OF YEAR - BY STATES AND TERRITORIES (SINGLE TRACK)",
                ),
            ),
            (Layout::Bnsf2025, Tab::Traffic) => {
                ("720", (1, 9), (17, 2, "720. TRACK AND TRAFFIC CONDITIONS"))
            }
            (Layout::Bnsf2025, Tab::Statistics) => {
                ("755", (1, 1), (3, 1, "755. RAILROAD OPERATING STATISTICS"))
            }
        };
        let result = sheet(&self.book, name)?;
        expect(&result, header.0, header.1, INITIALS)?;
        expect(&result, title.0, title.1, title.2)?;
        Ok(result)
    }

    /// Read the submitted figures even when the cached subtotals do not
    /// foot. Report such defects with [super::check] before any comparison.
    pub fn mileage(&self) -> Result<CanonicalTable<FiledLine>, ParseRefusal> {
        let instructions700 = sheet(&self.book, "700 Instr")?;
        expect(&instructions700, 1, 7, INITIALS)?;
        instructions(
            &instructions700,
            &[
                (6, 3, "Line owned by respondent."),
                (7, 3, "Line owned by proprietary companies."),
                (8, 3, "under lease"),
                (10, 3, "contingent rent"),
                (12, 3, "trackage rights"),
                (14, 2, "nearest WHOLE mile"),
                (15, 1, "disregarding any fraction less than one-half mile"),
                (46, 1, "entire length of the portion jointly held"),
            ],
        )?;
        let system = self.schedule(Tab::Mileage)?;
        expect(
            &system,
            32,
            1,
            "700. CANADIAN MILEAGE OPERATED AT THE CLOSE OF YEAR (INCLUDED IN SCHEDULE 700 ABOVE)",
        )?;
        columns(&system, 9, 2)?;
        columns(&system, 39, 2)?;
        let states = self.schedule(Tab::States)?;
        columns(&states, 13, 4)?;
        instructions(
            &states,
            &[
                (3, 3, "proportion of operated road"),
                (
                    4,
                    2,
                    "remainder of jointly operated mileage should be shown in column (f)",
                ),
                (
                    5,
                    2,
                    "jointly owned but not operated should be shown in column (h)",
                ),
                (7, 2, "nearest WHOLE mile"),
            ],
        )?;
        let mut rows = Vec::new();
        let mut push = |line, schedule| {
            rows.push(FiledLine {
                filing: self.filing.clone(),
                line,
                schedule,
            })
        };
        for (scope, offset, lines) in [(Scope::System, 9, 17u16), (Scope::IncludedCanada, 39, 5)] {
            for n in 1..=lines + 1 {
                let line = if n > lines { 57 } else { n };
                let record = addressed(&system, offset + u32::from(n), [1, 11], line)?;
                let a = compact(value(record, 2)?);
                let b = compact(value(record, 3)?);
                let cells = mile_cells(record, 4, line)?;
                if scope == Scope::System && matches!(line, 10 | 12 | 17) {
                    if !a.is_empty()
                        || !b.is_empty()
                        || cells.iter().flatten().any(|v| v.thousandths() != 0)
                    {
                        return Err(at(line, "R-1: unexpected class on a spacer line"));
                    }
                    continue;
                }
                let (label, share) = if a.is_empty() {
                    (b.as_str(), "")
                } else {
                    (a.as_str(), b.as_str())
                };
                let decoded = tracks(scope, line, label, share, cells)?;
                push(line, decoded);
            }
        }
        let mut names = std::collections::BTreeSet::new();
        for line in 1..=32u16 {
            let record = addressed(&states, 13 + u32::from(line), [2, 13], line)?;
            let name = if line == 32 {
                if !value(record, 4)?.is_empty() {
                    return Err(at(line, "R-1: territory on total row"));
                }
                compact(value(record, 3)?)
            } else {
                compact(value(record, 4)?)
            };
            if !names.insert(name.clone()) {
                return Err(at(line, "R-1: repeated territory"));
            }
            push(line, road(line, &name, mile_cells(record, 5, line)?)?);
        }
        for (tab, end, first, last) in [(&system, 45, 1, 11), (&states, 45, 2, 13)] {
            for r in tab.rows.iter().filter(|r| r.index > end) {
                if r.cells.iter().any(|c| {
                    (first..=last).contains(&c.column) && matches!(c.value, Some(Value::Number(_)))
                }) {
                    return Err(refusal(
                        Some(r.index.into()),
                        "R-1: additional numeric rows outside layout",
                    ));
                }
            }
        }
        Ok(CanonicalTable::new(rows))
    }
}
