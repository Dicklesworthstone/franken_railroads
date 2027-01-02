//! Transport Canada's 2023 Grade Crossings Inventory, BDX-0124.
//!
//! Only the eight columns in the documented point projection leave the CSV
//! decoder. The publisher's order stays in custody. Even a row number in
//! an error would reveal it. See the field anchors in the crate README.
use std::collections::BTreeMap;

use frr_core::{ContentHash, quantity::Rational};
use serde::Serialize;

use crate::{
    BlobRef, BlobStore, CanonicalRow, CanonicalTable, ParseRefusal, Parser, ParserRegistration,
    ParserVersion, SchemaVersion, Snapshot, SrcId, csv, refusal, units,
};

mod source;
#[cfg(test)]
mod tests;
mod yard;

/// The negative inputs live behind the fixture feature. No alternate
/// acquisition constructor, parser registration or data-bearing callback.
#[cfg(any(test, feature = "fixture-adapter"))]
mod controls {
    use super::*;
    pub(super) const HIDDEN: &str = "CONTROL-HIDDEN-723";

    pub(super) fn sample() -> String {
        let mut file = vec![HEADER.join(",")];
        for (key, access, regime, mile, name, daily, mph, tracks) in [
            (
                "103",
                "-",
                "-",
                "1.001",
                "\"Example \"\"B\"\"\"",
                "15.86",
                "50",
                "1",
            ),
            (
                "101",
                "Public",
                "F",
                "3.250",
                "\"Example, A\"",
                "0",
                "0",
                "1",
            ),
            (
                "102",
                "Private",
                "P",
                "3.25",
                "\"Example, A\"",
                "-",
                "-",
                "-",
            ),
        ] {
            let mut cells = [""; 26];
            for (i, s) in [
                (0, HIDDEN),
                (1, key),
                (5, access),
                (6, regime),
                (7, mile),
                (8, name),
                (11, "OTHER-HIDDEN-123"),
                (19, daily),
                (21, mph),
                (24, tracks),
            ] {
                cells[i] = s;
            }
            file.push(cells.join(","));
        }
        file.join("\r\n") + "\r\n"
    }
}

/// Report actual digests or sanitized, typed refusals for separate controls.
#[cfg(feature = "fixture-adapter")]
pub fn boundary_checks() -> BTreeMap<&'static str, String> {
    let sample = controls::sample();
    let alternate = sample
        .replace(controls::HIDDEN, "\"SECRET,UNPARSEABLE\"")
        .replace("OTHER-HIDDEN-123", "OTHER-HIDDEN-321");
    let mut lines: Vec<_> = alternate.lines().collect();
    lines[1..].reverse();
    [
        ("restricted", lines.join("\n")),
        ("schema", sample.replace("Trains Daily,", "")),
        ("duplicate", sample.replace(",102,", ",103,")),
        ("range", sample.replace(",50,", ",65536,")),
        ("permitted", sample),
    ]
    .into_iter()
    .map(|(name, document)| {
        let status = match decode(document.as_bytes()) {
            Ok(result) => result.table.digest.0.to_string(),
            Err(e) if e.row.is_none() => format!("RC-{} {}", e.code.raw(), e.detail),
            Err(_) => "unsafe diagnostic".to_owned(),
        };
        (name, status)
    })
    .collect()
}

pub use source::{Capture, RELEASE, SOURCE, TERMS, role_plan};
pub use yard::{Crossings, Intake, Observation, admit};

const HEADER: [&str; 26] = [
    "Rank",
    "TC Number",
    "Railway Company",
    "Region",
    "Province",
    "Access",
    "Jurisdiction",
    "Mile",
    "Subdivision",
    "Spur Mile Point",
    "Spur Name",
    "Location",
    "Latitude",
    "Longitude",
    "Road  Authority",
    "Protection",
    "Accidents",
    "Fatality",
    "Injury",
    "Trains Daily",
    "Vehicles Daily",
    "Train Max Speed (mph)",
    "Road Speed (km/h)",
    "Lanes",
    "Tracks",
    "IsUrban",
];

/// Sheet1 C24. Estimated movements per day, freight and passenger together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DailyMovements(pub Rational);

/// Sheet1 C26. An estimate of the maximum, never a realized velocity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct EstimatedMaxMph(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Tracks(pub u16);

/// Sheet1 C12. Miles from the start of this subdivision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SubdivisionMiles(pub Rational);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Access {
    Public,
    Private,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CrossingJurisdiction {
    Federal,
    Provincial,
}

/// The dictionary supplies no suppression or no-service codes. A dash is
/// opaque and never a zero. Other malformed tokens fail the entire input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Value<T> {
    Reported(T),
    Blank,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cell<T> {
    pub raw: String,
    pub value: Value<T>,
}

fn cell<T>(text: &str, convert: impl FnOnce(&str) -> Option<T>) -> Result<Cell<T>, ParseRefusal> {
    let value = match text {
        "" => Value::Blank,
        "-" => Value::Unknown,
        token => {
            Value::Reported(convert(token).ok_or_else(|| refusal(None, "invalid crossing field"))?)
        }
    };
    Ok(Cell {
        raw: text.to_owned(),
        value,
    })
}

/// The only analytical row type. No coordinates, full source records,
/// field bags, source line offsets or mapping to the network.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Point {
    pub tc_number: String,
    pub access: Cell<Access>,
    pub jurisdiction: Cell<CrossingJurisdiction>,
    pub mile: Cell<SubdivisionMiles>,
    pub subdivision: Cell<String>,
    pub trains_daily: Cell<DailyMovements>,
    pub train_max_mph: Cell<EstimatedMaxMph>,
    pub tracks: Cell<Tracks>,
    /// A potential copy or ambiguous alignment, never authority to merge.
    pub shared_address: bool,
}

impl CanonicalRow for Point {
    fn key(&self) -> Vec<u8> {
        self.tc_number.as_bytes().to_vec()
    }
    fn row_hash(&self) -> ContentHash {
        ContentHash::hash(&serde_json::to_vec(&(RELEASE, self)).expect("typed crossing projection"))
    }
}

fn natural<T: std::str::FromStr>(s: &str) -> Option<T> {
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn magnitude(s: &str) -> Option<Rational> {
    if s.starts_with('-') {
        return None;
    }
    units::decimal(s).ok()
}

impl Point {
    fn decode(record: &[String]) -> Result<Self, ParseRefusal> {
        let key = &record[1];
        // The observed external identifiers are positive, unpadded decimal
        // strings. Reject aliases rather than guessing an equivalence.
        if key.starts_with('0') || natural::<u32>(key).is_none() {
            return Err(refusal(None, "invalid crossing identifier"));
        }
        Ok(Self {
            tc_number: key.clone(),
            access: cell(&record[5], |s| match s {
                "Public" => Some(Access::Public),
                "Private" => Some(Access::Private),
                _ => None,
            })?,
            jurisdiction: cell(&record[6], |s| match s {
                "F" => Some(CrossingJurisdiction::Federal),
                "P" => Some(CrossingJurisdiction::Provincial),
                _ => None,
            })?,
            mile: cell(&record[7], |s| magnitude(s).map(SubdivisionMiles))?,
            subdivision: cell(&record[8], |s| {
                (!s.trim().is_empty() && !s.chars().any(char::is_control)).then(|| s.to_owned())
            })?,
            trains_daily: cell(&record[19], |s| magnitude(s).map(DailyMovements))?,
            train_max_mph: cell(&record[21], |s| natural(s).map(EstimatedMaxMph))?,
            tracks: cell(&record[24], |s| natural(s).map(Tracks))?,
            shared_address: false,
        })
    }

    fn address(&self) -> Option<(&str, Rational)> {
        if let (Value::Reported(name), Value::Reported(mile)) =
            (&self.subdivision.value, &self.mile.value)
        {
            Some((name, mile.0))
        } else {
            None
        }
    }

    pub fn ambiguous(&self) -> bool {
        self.shared_address
            || self.address().is_none()
            || !matches!(self.trains_daily.value, Value::Reported(_))
            || !matches!(self.train_max_mph.value, Value::Reported(_))
            || !matches!(self.tracks.value, Value::Reported(_))
            || !matches!(self.jurisdiction.value, Value::Reported(_))
            || !matches!(self.access.value, Value::Reported(_))
    }
}

/// Counts are mutually exclusive for the four dispositions. Other columns
/// are overlapping diagnostics. Structural failures produce no table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Accounting {
    pub physical_lines: usize,
    pub logical_records: usize,
    pub accepted: usize,
    pub ambiguous: usize,
    pub excluded: usize,
    pub refused: usize,
    pub duplicate_ids: usize,
    pub shared_address: usize,
    pub valid_counts: usize,
    pub explicit_zero: usize,
    pub unknown: usize,
    pub blank: usize,
    pub unverified_count_period: usize,
}

struct Decoded {
    table: CanonicalTable<Point>,
    counts: Accounting,
    // Private reversible provenance, exclusively for the custody side.
    // Logical ordinal includes the header. Never derive Debug or Serialize.
    source_rows: BTreeMap<String, usize>,
}

fn decode(bytes: &[u8]) -> Result<Decoded, ParseRefusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| refusal(None, "crossing encoding"))?;
    let mut reader = csv::iter(text);
    if !matches!(reader.next(),Some(Ok(header)) if header==HEADER) {
        return Err(refusal(None, "crossing schema"));
    }
    let mut source_rows = BTreeMap::new();
    let mut rows = Vec::new();
    for (i, row) in reader.enumerate() {
        let record = row.map_err(|_| refusal(None, "crossing record structure"))?;
        let point = Point::decode(&record)?;
        if source_rows.insert(point.tc_number.clone(), i + 2).is_some() {
            return Err(refusal(None, "duplicate crossing identifier"));
        }
        rows.push(point);
    }
    if rows.is_empty() {
        return Err(refusal(None, "empty crossing inventory"));
    }
    rows.sort_unstable_by(|a, b| a.tc_number.cmp(&b.tc_number));
    let mut addresses = BTreeMap::new();
    for (name, mile) in rows.iter().filter_map(Point::address) {
        *addresses.entry((name.to_owned(), mile)).or_insert(0usize) += 1;
    }
    for point in &mut rows {
        point.shared_address = point
            .address()
            .is_some_and(|(name, mile)| addresses[&(name.to_owned(), mile)] > 1);
    }
    let n = rows.len();
    let ambiguous = rows.iter().filter(|p| p.ambiguous()).count();
    let mut counts = Accounting {
        physical_lines: text.lines().count(),
        logical_records: n,
        accepted: n - ambiguous,
        ambiguous,
        excluded: 0,
        refused: 0,
        duplicate_ids: 0,
        shared_address: rows.iter().filter(|p| p.shared_address).count(),
        valid_counts: 0,
        explicit_zero: 0,
        unknown: 0,
        blank: 0,
        unverified_count_period: n,
    };
    for point in &rows {
        match point.trains_daily.value {
            Value::Blank => counts.blank += 1,
            Value::Unknown => counts.unknown += 1,
            Value::Reported(DailyMovements(x)) => {
                counts.valid_counts += 1;
                counts.explicit_zero += usize::from(x == Rational::ZERO);
            }
        }
    }
    Ok(Decoded {
        table: CanonicalTable::new(rows),
        counts,
        source_rows,
    })
}

fn schema() -> SchemaVersion {
    SchemaVersion {
        source: source::id(),
        major: 1,
        minor: 0,
    }
}

#[derive(Clone)]
struct InventoryParser {
    snapshot: Snapshot,
    version: ParserVersion,
}

impl InventoryParser {
    fn registration(&self) -> ParserRegistration {
        ParserRegistration {
            source: self.source(),
            schema: schema(),
            parser: self.version(),
        }
    }

    fn read(&self, snapshot: &Snapshot, blobs: &dyn BlobStore) -> Result<Decoded, ParseRefusal> {
        if snapshot != &self.snapshot
            || !snapshot.verify()
            || snapshot.manifest().schema != schema()
        {
            return Err(refusal(None, "crossing acquisition binding"));
        }
        // Reopen every input, including the independently captured terms.
        let mut inputs = snapshot.manifest().raw.iter().map(|r| {
            blobs
                .read(r)
                .filter(|bytes| BlobRef::for_bytes(bytes) == *r)
                .ok_or_else(|| refusal(None, "crossing custody"))
        });
        let data = inputs
            .next()
            .ok_or_else(|| refusal(None, "absent crossing inventory"))??;
        for result in inputs {
            result?;
        }
        decode(&data)
    }
}

impl Parser for InventoryParser {
    type Row = Point;
    fn source(&self) -> SrcId {
        source::id()
    }
    fn version(&self) -> ParserVersion {
        self.version
    }
    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<Point>, ParseRefusal> {
        self.read(snapshot, blobs).map(|decoded| decoded.table)
    }
}
