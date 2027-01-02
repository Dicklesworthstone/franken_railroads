//! BD-0290.2. Schedule 755 reports respondent operations, including
//! detours on foreign roads (instruction B). Maintenance is irrelevant.
//! The BNSF 2025 table skips 90–97 and explicitly includes non-US activity.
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
    refusal,
};
use frr_core::{ContentHash, quantity::Rational};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Population {
    RespondentIncludingNonUs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Unit {
    RoadMiles,
    RunningTrainMiles,
    LocomotiveUnitMiles,
    ThousandCarMiles,
    ThousandGrossTonMiles,
    ThousandFreightTons,
    ThousandFreightTonMiles,
    TrainHours,
    YardSwitchingHours,
    WorkTrainMiles,
    LoadedFreightCars,
    TrailersAndContainersHandled,
    MotorVehiclesHandled,
    TrailersPickedUpAndDelivered,
    MarineRevenueTons,
    ForeignPerDiemCars,
    UnitsPerCar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum DisplayRule {
    /// Whole display units. Half-even is a hypothesis for unstated ties.
    Whole,
    /// Instruction B explicitly counts half a mile as one mile.
    WholeMilesHalfUp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cell {
    pub stamp: Stamp,
    pub line: u16,
    pub column: char,
    pub scope: Population,
    pub unit: Unit,
    pub rule: DisplayRule,
    pub amount: Amount,
}
impl CanonicalRow for Cell {
    fn key(&self) -> Vec<u8> {
        self.stamp.key(755, self.line, self.column)
    }
    fn row_hash(&self) -> ContentHash {
        ContentHash::hash(&serde_json::to_vec(self).expect("755 cell encodes"))
    }
}

fn lines() -> impl Iterator<Item = u16> {
    (1..=89).chain(98..=134)
}

// Printed numbers are stable across the four pages. Worksheet offsets
// move at every heading, repeated header and intervening blank page.
fn address(line: u16) -> Result<(u32, Unit), ParseRefusal> {
    use Unit::*;
    let (offset, unit) = match line {
        1 => (7, RoadMiles),
        2..=7 => (8, RunningTrainMiles),
        8..=14 => (10, LocomotiveUnitMiles),
        15..=30 => (12, ThousandCarMiles),
        31..=46 => (48, ThousandCarMiles),
        47..=64 => (49, ThousandCarMiles),
        65..=84 => (84, ThousandCarMiles),
        85..=89 => (85, ThousandCarMiles),
        98 => (122, ThousandGrossTonMiles),
        99..=104 => (123, ThousandGrossTonMiles),
        105..=107 => (124, ThousandFreightTons),
        108..=114 => (125, ThousandFreightTonMiles),
        115..=116 => (126, TrainHours),
        117 => (126, YardSwitchingHours),
        118..=119 => (127, WorkTrainMiles),
        120..=122 => (128, LoadedFreightCars),
        123 => (128, TrailersAndContainersHandled),
        124 => (128, MotorVehiclesHandled),
        125 => (128, TrailersPickedUpAndDelivered),
        126..=129 => (129, MarineRevenueTons),
        130..=133 => (130, ForeignPerDiemCars),
        134 => (130, UnitsPerCar),
        _ => return Err(at(line, "755: unregistered line")),
    };
    Ok((u32::from(line) + offset, unit))
}

fn cell(stamp: &Stamp, line: u16, column: char, amount: Amount) -> Result<Cell, ParseRefusal> {
    let (_, unit) = address(line)?;
    let blocked = match column {
        'b' => false,
        'c' => !matches!(line, 1|4..=7|10..=11|13..=14|98|102|104|117),
        _ => return Err(at(line, "755: unregistered column")),
    };
    if blocked != (amount == Amount::NotApplicable) {
        return Err(at(line, "755: misplaced blocked cell"));
    }
    if matches!(amount, Amount::Number(_)) || (line, column) == (104, 'b') {
        amount.required(line)?;
    }
    let rule = if matches!(unit, Unit::RunningTrainMiles | Unit::WorkTrainMiles) {
        DisplayRule::WholeMilesHalfUp
    } else {
        DisplayRule::Whole
    };
    Ok(Cell {
        stamp: stamp.clone(),
        line,
        column,
        scope: Population::RespondentIncludingNonUs,
        unit,
        rule,
        amount,
    })
}

pub struct R1Schedule755Interpreter;
impl Parser for R1Schedule755Interpreter {
    type Row = Cell;
    fn source(&self) -> SrcId {
        super::schema().source
    }
    fn version(&self) -> ParserVersion {
        operating::version(&[include_bytes!("schedule755.rs")])
    }
    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<Cell>, ParseRefusal> {
        operating::stb(snapshot, blobs, "755 Instr.!A1:B139", |book, stamp| {
            instruction_pin(
                &book.instructions_755()?,
                1..=139,
                &[1, 2],
                "064bc5ee27123b557fd11845c64f99651d98b7a571eac1e32232f3d516a40bfc",
            )?;
            let sheet = book.schedule(Tab::Statistics)?;
            // All section headings, item numbers, labels and footnotes,
            // excluding the submitted numeric columns F and G.
            instruction_pin(
                &sheet,
                1..=266,
                &[1, 2, 3, 4, 5],
                "ceb001bce834c47bfec71e3718a665e7a36fa7cd6c036f12cf7d39dc862bd38d",
            )?;
            for first in [5, 75, 145, 216] {
                for (idx, title, label) in [(6, "Freight", "(b)"), (7, "Passenger", "(c)")] {
                    expect(&sheet, first, idx, title)?;
                    expect(&sheet, first + 1, idx, "Train")?;
                    expect(&sheet, first + 2, idx, label)?;
                }
            }
            let mut cells = Vec::with_capacity(252);
            for line in lines() {
                let row = addressed(&sheet, address(line)?.0, [1, 8], line)?;
                for (col, idx) in [('b', 6), ('c', 7)] {
                    cells.push(cell(
                        &stamp,
                        line,
                        col,
                        Amount::parse(line, value(row, idx)?, "XXXXXX")?,
                    )?);
                }
            }
            Ok(CanonicalTable::new(cells))
        })
    }
}

/// Instruction K groups. Miles may overlap between groups on the same
/// train, so there is deliberately no operation to sum their distances.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ByType<T> {
    pub locomotive: T,
    pub trailing: T,
    pub passenger: T,
    pub nonrevenue: T,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct FiledTotals {
    pub running_train_miles: Amount,
    pub locomotive_unit_miles: Amount,
    pub thousand_gtm: ByType<Option<Rational>>,
    /// Line 104(b), distinct from the sum of the available components.
    pub line104_million_gtm: Reported,
    pub populated_million_gtm: Reported,
    pub filed_minus_populated_million_gtm: Rational,
}

fn million(thousands: Rational) -> Result<Reported, ParseRefusal> {
    let total = thousands
        .checked_div(Rational::from_integer(1_000))
        .map_err(|_| overflow())?;
    operating::report(total, 1_000)
}

/// Resolve the filed freight operand. Preserve cells with no report
/// instead of manufacturing a zero, including passenger line 102.
/// A partial trailing group does not establish that group's total.
pub fn filed(data: &CanonicalTable<Cell>) -> Result<FiledTotals, ParseRefusal> {
    let bad = || refusal(None, "755: expected all 252 cells of one filing");
    if data.rows.len() != 252 || !data.verify() {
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
    let b = |n| addresses[&(n, 'b')];
    let number = |n| match b(n) {
        Amount::Number(x) => Some(x),
        _ => None,
    };
    let mut subtotal = Rational::ZERO;
    let mut trailing = Some(Rational::ZERO);
    for line in 98..=103 {
        let amount = number(line);
        if let Some(value) = amount {
            subtotal = subtotal.checked_add(value).map_err(|_| overflow())?;
        }
        if (99..=101).contains(&line) {
            trailing = match (trailing, amount) {
                (Some(t), Some(x)) => Some(t.checked_add(x).map_err(|_| overflow())?),
                _ => None,
            };
        }
    }
    let total_line = if cfg!(feature = "mut-r1-755-line103") {
        eprintln!("MUTANT_ACTIVATED: mut-r1-755-line103 (read non-revenue for total)");
        103
    } else {
        104
    };
    let line104_million_gtm = million(b(total_line).required(total_line)?)?;
    let populated_million_gtm = million(subtotal)?;
    Ok(FiledTotals {
        running_train_miles: b(7),
        locomotive_unit_miles: b(14),
        thousand_gtm: ByType {
            locomotive: number(98),
            trailing,
            passenger: number(102),
            nonrevenue: number(103),
        },
        line104_million_gtm,
        populated_million_gtm,
        filed_minus_populated_million_gtm: line104_million_gtm
            .exact
            .checked_sub(populated_million_gtm.exact)
            .map_err(|_| overflow())?,
    })
}

/// Actual train miles over a road, independent of who maintains it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Respondent,
    RespondentOverHostRights,
    OtherCarrier,
}

/// One homogeneous stretch of a locomotive-hauled transportation train.
/// Use combined short tons per present K component. Exclude motorcars and
/// work trains. Non-revenue cars *on* this train do belong to line 103.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Movement {
    pub operation: Operation,
    pub train_miles: Rational,
    pub short_tons: ByType<Option<Rational>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Distance {
    pub exact: Rational,
    pub whole_miles: i128,
}
fn distance(exact: Rational) -> Result<Distance, ParseRefusal> {
    let n = u128::try_from(exact.num).map_err(|_| overflow())?;
    let d = exact.den.get();
    // Compare r to d-r, avoiding both 2*r and n+d/2 overflow.
    let r = n % d;
    let rounded = n / d + u128::from(r >= d - r);
    Ok(Distance {
        exact,
        whole_miles: i128::try_from(rounded).map_err(|_| overflow())?,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MovementTotals {
    pub train_miles: ByType<Distance>,
    pub million_gtm: Reported,
}

/// Accumulate unrounded miles and ton-miles. Distance for a component
/// is counted once per train, irrespective of the number of cars or engines.
pub fn movements(runs: impl IntoIterator<Item = Movement>) -> Result<MovementTotals, ParseRefusal> {
    let mut miles = [Rational::ZERO; 4];
    let mut gtm = Rational::ZERO;
    for run in runs {
        if run.operation == Operation::OtherCarrier {
            continue;
        }
        let weight = run.short_tons;
        let weights = [
            weight.locomotive,
            weight.trailing,
            weight.passenger,
            weight.nonrevenue,
        ];
        if run.train_miles.num < 0 || weights.iter().all(Option::is_none) {
            return Err(refusal(
                None,
                "755: negative distance or missing train components",
            ));
        }
        for (sum, tons) in miles.iter_mut().zip(weights) {
            let Some(tons) = tons else {
                continue;
            };
            if tons.num < 0 {
                return Err(refusal(None, "755: negative component weight"));
            }
            *sum = sum.checked_add(run.train_miles).map_err(|_| overflow())?;
            gtm = run
                .train_miles
                .checked_mul(tons)
                .and_then(|term| gtm.checked_add(term))
                .map_err(|_| overflow())?;
        }
    }
    let [locomotive, trailing, passenger, nonrevenue] = miles;
    Ok(MovementTotals {
        train_miles: ByType {
            locomotive: distance(locomotive)?,
            trailing: distance(trailing)?,
            passenger: distance(passenger)?,
            nonrevenue: distance(nonrevenue)?,
        },
        million_gtm: operating::report(
            gtm.checked_div(Rational::from_integer(1_000_000))
                .map_err(|_| overflow())?,
            1_000,
        )?,
    })
}
