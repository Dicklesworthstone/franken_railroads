//! STB Annual Report R-1. Each schedule retains its filed population.
//!
//! Keep the two allocations separate. A 700 joint row gives the full road
//! length alongside a reported share. The state amounts in 702 are *already*
//! allocated by the filer. Neither the share nor the Canadian memorandum
//! schedule is a multiplier on system mileage. No NARN comparison is made here.

mod arithmetic;
pub mod compare;
pub mod operating;
#[cfg(any(test, feature = "fixture-adapter"))]
pub(crate) mod publisher;
pub mod schedule720;
pub mod schedule755;
pub mod workbook;

use frr_core::{ContentHash, quantity::Rational};
use serde::Serialize;

use crate::{
    BlobRef, BlobStore, CanonicalRow, CanonicalTable, ParseRefusal, Parser, ParserVersion,
    SchemaVersion, Snapshot, SrcId, refusal, units,
};

pub use arithmetic::{Arithmetic, Difference, check, sum_whole_miles};
pub use schedule720::R1Schedule720Interpreter;
pub use schedule755::R1Schedule755Interpreter;

pub fn schema() -> SchemaVersion {
    SchemaVersion {
        source: SrcId::new("SRC-US-032").expect("STB R-1"),
        major: 1,
        minor: 0,
    }
}

/// An original and a revised filing cannot share an identity merely
/// because the form prints the same respondent and year-end. The source
/// revision addresses the workbook or the independent test extract.
/// The instruction reference is resolved against its own pinned source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Filing {
    pub source: &'static str,
    pub respondent: String,
    pub fiscal_year_end: String,
    pub revision: ContentHash,
    pub instructions: &'static str,
}

/// The Canadian memorandum table on 700 repeats a subset of the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Scope {
    System,
    IncludedCanada,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum OperatingClass {
    Owned,
    Joint,
    JointSubtotal,
    OwnedSubtotal,
    Proprietary,
    Lease,
    ContingentRent,
    Trackage,
    GrandTotal,
}

/// Whole-mile reporting with up to three input decimal places for
/// pre-footing observations. Retain exact thousandths through aggregation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Miles(u64);

impl Miles {
    pub const fn thousandths(self) -> u64 {
        self.0
    }

    pub fn as_whole(self) -> Option<u64> {
        self.0.is_multiple_of(1000).then_some(self.0 / 1000)
    }

    pub fn parse(text: &str) -> Result<Self, ParseRefusal> {
        let bad = || refusal(None, "R-1: invalid or inexact mileage");
        let (whole, frac) = match text.split_once('.') {
            Some((_, "")) => return Err(bad()),
            Some((whole, frac)) => (whole, frac.trim_end_matches('0')),
            None => (text, ""),
        };
        if whole.is_empty()
            || frac.len() > 3
            || !whole
                .bytes()
                .chain(frac.bytes())
                .all(|c| c.is_ascii_digit())
        {
            return Err(bad());
        }
        let mut n = whole.parse::<u64>().map_err(|_| bad())?;
        for c in frac.bytes().chain(std::iter::repeat(b'0')).take(3) {
            n = n
                .checked_mul(10)
                .and_then(|a| a.checked_add(u64::from(c - b'0')))
                .ok_or_else(bad)?;
        }
        Ok(Self(n))
    }
}

/// A blank cell and a filed zero remain distinguishable.
pub type Cell = Option<Miles>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Track {
    pub scope: Scope,
    pub class: OperatingClass,
    /// Original filing lexeme. Excel fractions and printed percentages
    /// are retained independently, without a binary floating-point parse.
    pub proportion: Option<String>,
    /// (c) road, (d) second main, (e) other mains, (f) passing and
    /// crossovers, (g) way switching, (h) yard switching, (i) total.
    pub c_to_i: [Cell; 7],
}

impl Track {
    pub fn share(&self) -> Result<Option<Rational>, ParseRefusal> {
        let Some(text) = &self.proportion else {
            return Ok(None);
        };
        let bad = || refusal(None, "R-1 700(b): invalid reported share");
        let ratio = match text.strip_suffix('%') {
            Some(percent) => units::decimal(percent)?
                .checked_div(Rational::from_integer(100))
                .map_err(|_| bad())?,
            None => units::decimal(text)?,
        };
        if ratio
            .checked_cmp(Rational::ZERO)
            .map_err(|_| bad())?
            .is_lt()
            || ratio
                .checked_cmp(Rational::from_integer(1))
                .map_err(|_| bad())?
                .is_gt()
        {
            return Err(bad());
        }
        Ok(Some(ratio))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Road {
    /// None identifies the separately filed total, never an unnamed state.
    pub territory: Option<String>,
    /// (b) owned, (c) proprietary, (d) lease, (e) contract, (f) trackage,
    /// (g) total operated, (h) owned not operated, (i) newly constructed.
    pub b_to_i: [Cell; 8],
}

impl Road {
    /// Subdivisions in the registered Schedule 702 layout. A total has no
    /// subdivision. An unfamiliar label must not fall through as US mileage.
    pub fn region(&self) -> Result<Option<&'static str>, ParseRefusal> {
        let Some(name) = self.territory.as_deref() else {
            return Ok(None);
        };
        Ok(Some(match name {
            "Alabama" => "US-AL",
            "Arizona" => "US-AZ",
            "Arkansas" => "US-AR",
            "British Columbia" => "CA-BC",
            "California" => "US-CA",
            "Colorado" => "US-CO",
            "Idaho" => "US-ID",
            "Illinois" => "US-IL",
            "Iowa" => "US-IA",
            "Kansas" => "US-KS",
            "Kentucky" => "US-KY",
            "Louisiana" => "US-LA",
            "Manitoba" => "CA-MB",
            "Minnesota" => "US-MN",
            "Mississippi" => "US-MS",
            "Missouri" => "US-MO",
            "Montana" => "US-MT",
            "Nebraska" => "US-NE",
            "Nevada" => "US-NV",
            "New Mexico" => "US-NM",
            "North Dakota" => "US-ND",
            "Oklahoma" => "US-OK",
            "Oregon" => "US-OR",
            "Saskatchewan" => "CA-SK",
            "South Dakota" => "US-SD",
            "Tennessee" => "US-TN",
            "Texas" => "US-TX",
            "Utah" => "US-UT",
            "Washington" => "US-WA",
            "Wisconsin" => "US-WI",
            "Wyoming" => "US-WY",
            _ => return Err(refusal(None, "R-1: unregistered Schedule 702 territory")),
        }))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Schedule {
    S700(Track),
    S702(Road),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FiledLine {
    pub filing: Filing,
    pub line: u16,
    pub schedule: Schedule,
}

impl CanonicalRow for FiledLine {
    fn key(&self) -> Vec<u8> {
        let scope = match self.schedule {
            Schedule::S700(Track {
                scope: Scope::System,
                ..
            }) => 0,
            Schedule::S700(_) => 1,
            Schedule::S702(_) => 2,
        };
        let mut key = self.filing.revision.as_bytes().to_vec();
        key.push(scope);
        key.extend(self.line.to_be_bytes());
        key
    }
    fn row_hash(&self) -> ContentHash {
        ContentHash::hash(&serde_json::to_vec(self).expect("R-1 line serializes"))
    }
}

fn at(line: u16, detail: &'static str) -> ParseRefusal {
    refusal(Some(u64::from(line)), detail)
}

fn mileage(text: &str, line: u16) -> Result<Cell, ParseRefusal> {
    if text.is_empty() {
        return Ok(None);
    }
    Miles::parse(text)
        .map(Some)
        .map_err(|_| at(line, "R-1: invalid or inexact mileage"))
}

fn tracks(
    scope: Scope,
    line: u16,
    label: &str,
    proportion: &str,
    c_to_i: [Cell; 7],
) -> Result<Schedule, ParseRefusal> {
    use OperatingClass::*;
    let class = match (scope, line, label) {
        (_, 1, "1") => Owned,
        (Scope::System, 2..=8, "1J") | (Scope::IncludedCanada, 2, "1J") => Joint,
        (Scope::System, 9, "Total 1J") => JointSubtotal,
        (Scope::System, 11, "Total 1 and 1J") | (Scope::IncludedCanada, 3, "Total 1 and 1J") => {
            OwnedSubtotal
        }
        (Scope::System, 13, "2") | (Scope::IncludedCanada, 4, "2") => Proprietary,
        (Scope::System, 14, "3") => Lease,
        (Scope::System, 15, "4") => ContingentRent,
        (Scope::System, 16, "5") | (Scope::IncludedCanada, 5, "5") => Trackage,
        (Scope::System, 57, "Grand Total")
        | (Scope::IncludedCanada, 57, "Grand Total Canadian Miles") => GrandTotal,
        _ => return Err(at(line, "R-1: unregistered Schedule 700 class or subtotal")),
    };
    let track = Track {
        scope,
        class,
        proportion: (!proportion.is_empty()).then(|| proportion.to_owned()),
        c_to_i,
    };
    if track
        .share()
        .map_err(|_| at(line, "R-1: invalid joint proportion"))?
        .is_some()
        != matches!(class, Owned | Joint)
    {
        return Err(at(line, "R-1: unexpected or missing 700(b)"));
    }
    Ok(Schedule::S700(track))
}

fn road(line: u16, name: &str, b_to_i: [Cell; 8]) -> Result<Schedule, ParseRefusal> {
    let territory = match (line, name) {
        (32, "Total Mileage (Single Track)") => None,
        (1..=31, s) => Some(s.to_owned()),
        _ => return Err(at(line, "R-1: invalid territory or total")),
    };
    let row = Road { territory, b_to_i };
    row.region()
        .map_err(|_| at(line, "R-1: unregistered Schedule 702 territory"))?;
    Ok(Schedule::S702(row))
}

fn version(adapter: &[u8], reader: &[u8]) -> ParserVersion {
    let mut bytes = Vec::new();
    for code in [
        include_bytes!("r1.rs").as_slice(),
        include_bytes!("r1/arithmetic.rs"),
        include_bytes!("units.rs"),
        adapter,
        reader,
    ] {
        bytes.extend(ContentHash::hash(code).as_bytes());
    }
    ParserVersion(ContentHash::hash(&bytes))
}

fn input(
    snapshot: &Snapshot,
    blobs: &dyn BlobStore,
    schema: SchemaVersion,
) -> Result<Vec<u8>, ParseRefusal> {
    let m = snapshot.manifest();
    if m.source != schema.source || m.schema != schema {
        return Err(refusal(None, "R-1: unregistered source or layout"));
    }
    let [blob] = m.raw.as_slice() else {
        return Err(refusal(None, "R-1: expected one filing"));
    };
    blobs
        .read(blob)
        .filter(|b| BlobRef::for_bytes(b) == *blob)
        .ok_or_else(|| refusal(None, "R-1: unavailable filing or hash mismatch"))
}

pub struct StbParser;

impl Parser for StbParser {
    type Row = FiledLine;
    fn source(&self) -> SrcId {
        schema().source
    }
    fn version(&self) -> ParserVersion {
        version(include_bytes!("r1/workbook.rs"), include_bytes!("xlsx.rs"))
    }
    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<FiledLine>, ParseRefusal> {
        let bytes = input(snapshot, blobs, schema())?;
        workbook::R1Workbook::open(&bytes)?.mileage()
    }
}
