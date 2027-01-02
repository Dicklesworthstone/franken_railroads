//! BD-0290.1. Respondent-maintained track, Schedule 720.
//! Treat the reported A–D products separately from the displayed all-track
//! total and from Schedule 755. A filed category gives no segment history.
mod history;
#[cfg(any(test, feature = "fixture-adapter"))]
mod publisher;
#[cfg(feature = "fixture-adapter")]
pub(crate) use publisher::adapter;

use super::{
    at,
    operating::{self, Amount, Reported, Stamp, overflow},
    workbook::{Tab, addressed, expect, instruction_pin, value},
};
use crate::{
    BlobStore, CanonicalRow, CanonicalTable, ParseRefusal, Parser, ParserVersion, Snapshot, SrcId,
    refusal, xlsx::Sheet,
};
use frr_core::{ContentHash, quantity::Rational};
pub use history::{AnnualTraffic, Assignment, History, Prior, Segment, Use};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Category {
    A,
    B,
    C,
    D,
    E,
    Total,
    F,
    PotentialAbandonments,
}
impl Category {
    pub fn is_freight(self) -> bool {
        matches!(self, Self::A | Self::B | Self::C | Self::D)
    }
    fn line(line: u16) -> Result<Self, ParseRefusal> {
        use Category::*;
        [A, B, C, D, E, Total, F, PotentialAbandonments]
            .get(usize::from(line.wrapping_sub(1)))
            .copied()
            .ok_or_else(|| at(line, "720: unregistered line"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Population {
    RespondentMaintainedClasses1To4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Unit {
    TrackMiles,
    MillionGtmPerTrackMile,
    MilesPerHour,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum DisplayRule {
    Whole,
    TwoDecimals,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cell {
    pub stamp: Stamp,
    pub line: u16,
    pub column: char,
    pub category: Category,
    pub history: History,
    pub scope: Population,
    pub unit: Unit,
    pub rule: DisplayRule,
    pub amount: Amount,
}

impl CanonicalRow for Cell {
    fn key(&self) -> Vec<u8> {
        self.stamp.key(720, self.line, self.column)
    }
    fn row_hash(&self) -> ContentHash {
        ContentHash::hash(&serde_json::to_vec(self).expect("720 cell encodes"))
    }
}

const LABELS: [&str; 8] = [
    "A",
    "B",
    "C",
    "D",
    "E",
    "TOTAL",
    "F",
    "Potential abandonments",
];

fn cell(stamp: &Stamp, line: u16, column: char, amount: Amount) -> Result<Cell, ParseRefusal> {
    let category = Category::line(line)?;
    let (unit, rule) = match column {
        'b' | 'e' => (Unit::TrackMiles, DisplayRule::Whole),
        'c' => (Unit::MillionGtmPerTrackMile, DisplayRule::TwoDecimals),
        'd' => (Unit::MilesPerHour, DisplayRule::TwoDecimals),
        _ => return Err(at(line, "720: unregistered column")),
    };
    if let Amount::Number(x) = amount
        && (x.num < 0 || (rule == DisplayRule::Whole && x.den.get() != 1))
    {
        return Err(at(line, "720: negative or fractional whole-mile cell"));
    }
    match (category, column) {
        (Category::PotentialAbandonments, _) | (Category::F, 'e') => {}
        (Category::E | Category::F, 'c' | 'd') | (Category::E, 'e') => {
            if amount != Amount::NotApplicable {
                return Err(at(line, "720: displaced N/A cell"));
            }
        }
        _ => {
            amount.required(line)?;
        }
    }
    Ok(Cell {
        stamp: stamp.clone(),
        line,
        column,
        category,
        history: if category.is_freight() {
            History::UnsupportedField
        } else {
            History::NotApplicable
        },
        scope: Population::RespondentMaintainedClasses1To4,
        unit,
        rule,
        amount,
    })
}

fn read_sheet(stamp: &Stamp, sheet: &Sheet) -> Result<CanonicalTable<Cell>, ParseRefusal> {
    instruction_pin(
        sheet,
        (3..=15).chain([33]),
        &[2, 3],
        "3dadc20ce42634e70f69ef737eaa7919dd0aa893572b07824716b937569835b5",
    )?;
    for (i, j, header) in [
        (21, 4, "Mileage of tracks"),
        (22, 5, "millions of gross ton-miles per track-mile*"),
        (23, 4, "(whole numbers)"),
        (23, 5, "(use two decimal places)"),
        (23, 6, "(use two decimal places)"),
        (21, 7, "Track miles under"),
        (22, 7, "slow orders"),
    ] {
        expect(sheet, i, j, header)?;
    }
    for (n, col) in ["(a)", "(b)", "(c)", "(d)", "(e)"].into_iter().enumerate() {
        expect(sheet, 24, 3 + n as u32, col)?;
    }
    let mut cells = Vec::with_capacity(32);
    for (i, label) in LABELS.iter().enumerate() {
        let line = i as u16 + 1;
        let row = addressed(sheet, 25 + i as u32, [2, 8], line)?;
        expect(sheet, row.index, 3, label)?;
        for (col, idx) in [('b', 4), ('c', 5), ('d', 6), ('e', 7)] {
            cells.push(cell(
                stamp,
                line,
                col,
                Amount::parse(line, value(row, idx)?, "N/A")?,
            )?);
        }
    }
    Ok(CanonicalTable::new(cells))
}

pub struct R1Schedule720Interpreter;
impl Parser for R1Schedule720Interpreter {
    type Row = Cell;
    fn source(&self) -> SrcId {
        super::schema().source
    }
    fn version(&self) -> ParserVersion {
        operating::version(&[
            include_bytes!("schedule720.rs"),
            include_bytes!("schedule720/history.rs"),
        ])
    }
    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<Cell>, ParseRefusal> {
        operating::stb(snapshot, blobs, "720!B3:C15+B33:C33", |book, stamp| {
            read_sheet(&stamp, &book.schedule(Tab::Traffic)?)
        })
    }
}

/// Aggregate exact track-mile × million-GTM/track-mile products. The
/// reported integer counts hundredths of a million gross ton-miles.
pub fn products(
    terms: impl IntoIterator<Item = (Rational, Rational)>,
) -> Result<Reported, ParseRefusal> {
    let mut total = Rational::ZERO;
    for (track_miles, density) in terms {
        if track_miles.num < 0 || density.num < 0 {
            return Err(refusal(None, "720: negative category operand"));
        }
        total = track_miles
            .checked_mul(density)
            .and_then(|p| total.checked_add(p))
            .map_err(|_| overflow())?;
    }
    operating::report(total, 100)
}

/// Require a complete, internally consistent filing. Neither the passenger
/// overlay nor line 6's displayed total is an operand.
pub fn ad_products(data: &CanonicalTable<Cell>) -> Result<Reported, ParseRefusal> {
    let bad = || refusal(None, "720: expected all 32 cells of one filing");
    if data.rows.len() != 32 || !data.verify() {
        return Err(bad());
    }
    let stamp = &data.rows[0].stamp;
    let mut addresses = BTreeMap::new();
    for c in &data.rows {
        if *c != cell(stamp, c.line, c.column, c.amount)?
            || addresses.insert((c.line, c.column), c.amount).is_some()
        {
            return Err(bad());
        }
    }
    let mut terms = Vec::with_capacity(4);
    for line in 1..=4 {
        terms.push((
            addresses[&(line, 'b')].required(line)?,
            addresses[&(line, 'c')].required(line)?,
        ));
    }
    products(terms)
}
