//! FRA Form 71 crossing inventory, current records (SRC-US-021, BD-0032.5.1),
//! read from the Socrata CSV export of `m2f8-22s6` captured at Week 0. Schema
//! 1.0 is that export's 263-column header, committed byte for byte as
//! `form71_header_1_0.csv`; any other header is refused (CV-6). The history
//! (SRC-US-022), raw-value (SRC-US-023) and field-reference (SRC-US-024)
//! parsers are not here yet.
//!
//! - **Observation key.** The crossing number, the report scope, the
//!   submitting agency (Box B type and reporting agency code), the record's
//!   occurrence among records with that crossing, scope and submitter, and the
//!   export cut (Socrata `rowsUpdatedAt`). The Week-0 export holds 11 crossings
//!   with two records each, from different agencies or with different update
//!   reasons; deduplicating on the crossing number would drop a filing, so
//!   nothing is deduplicated.
//! - **Report scope** (plan §11.4 step 4, 49 CFR §§234.401 and 234.405; the
//!   discriminator is this parser's DESIGN). Item I.7 (separate track) or I.8
//!   (same track) answered Yes: the counts cover several operating railroads,
//!   `Combined`. Both answered No: one railroad operates through the crossing
//!   and the counts are its own, `Reporter`. Otherwise `Unknown`. A combined
//!   count is never assigned to the primary railroad's track or carrier.
//! - **Counts.** Through day (II.1.A), through night (II.1.B), switching
//!   (II.1.C), urban transit (II.1.D), the weekly count for fewer than one
//!   movement a day (II.1.E), the count year (II.2) and the passenger count
//!   (I.22) stay separate fields. A blank is `Blank`, never zero. A negative
//!   or non-integer count is kept as filed and flagged `Inconsistent`.
//! - **Speeds** (FRA Crossing Inventory Guide 2016 Part II; GCIS v3.2.0). Item
//!   3.A and both ends of the typical range 3.B are kept as filed and flagged
//!   per field: 0 is valid only when the update reason is "No Train Traffic",
//!   any other 0 is `SuspectZero`; 1 mph is `SuspectLow`; a value outside
//!   0–150 mph, a non-integer, or a 3.B end above 3.A is `Inconsistent`. A flag
//!   never drops the record or its other fields.
//! - **Freshness.** Box A (`Revision Date`) is kept as filed and is never read
//!   as the date of the data: 28,525 Week-0 records were re-stamped with
//!   "Date Change Only".
//! - **Place.** Codes and text as filed. Latitude and longitude stay decimal
//!   text in the export's undeclared frame; a coordinate that is not a decimal
//!   number flags `Location` as `Suspect`.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{digest::ContentHash, time::UtcMillis};
use frr_src::custody::UpstreamMeta;
use serde::Serialize;

use crate::{
    BlobRef, BlobStore, CanonicalRow, CanonicalTable, ParseRefusal, Parser, ParserVersion,
    SchemaVersion, Snapshot, SrcId, refusal,
    schema::{FieldFlag, FieldFlags},
};

/// The Week-0 export header (schema 1.0), without its line break.
pub const HEADER_1_0: &str = include_str!("form71_header_1_0.csv");

/// The current-records schema the parser reads: SRC-US-021 1.0.
pub fn form71_schema() -> SchemaVersion {
    SchemaVersion {
        source: SrcId::new("SRC-US-021").expect("static source id"),
        major: 1,
        minor: 0,
    }
}

/// What a record's counts cover (plan §11.4 step 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// Several operating railroads (I.7 or I.8 answered Yes).
    Combined,
    /// The one railroad operating through the crossing (I.7 and I.8 No).
    Reporter,
    /// I.7 or I.8 left blank.
    Unknown,
}

/// Box B, the reporting agency type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Agency {
    Railroad,
    State,
    Fra,
}

/// The agency that submitted a record.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Submitter {
    pub agency: Agency,
    /// The reporting agency code as filed (a railroad mark, a state, `FRA`).
    pub code: String,
}

/// The observation key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Form71Key {
    /// The U.S. DOT crossing number: six digits and a check letter.
    pub crossing: String,
    pub scope: Scope,
    pub submitter: Submitter,
    /// 1 for the export's first record with this crossing, scope and
    /// submitter, 2 for the next.
    pub occurrence: u16,
    /// The export's Socrata `rowsUpdatedAt`, when the snapshot records one.
    pub cut: Option<UtcMillis>,
}

/// A numeric field as filed. A blank and a zero are different observations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Filed {
    Blank,
    Number(i64),
    /// Anything else, verbatim.
    Text(String),
}

/// A yes/no item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Yes,
    No,
    Blank,
}

/// Item I.7 or I.8: whether other railroads operate at the crossing, and which.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Shared {
    pub stated: Answer,
    /// The railroad codes filed, in column order, blanks left out.
    pub railroads: Vec<String>,
}

/// Item II.1.E's check box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Frequency {
    OneOrMore,
    LessThanOne,
    Blank,
}

/// The movement counts, each with its own support.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Movements {
    /// II.1.A, through trains 6 AM to 6 PM, local, passenger and commuter
    /// movements included.
    pub day_through: Filed,
    /// II.1.B, through trains 6 PM to 6 AM.
    pub night_through: Filed,
    /// II.1.C.
    pub switching: Filed,
    /// II.1.D, urban transit.
    pub transit: Filed,
    /// II.1.E.
    pub frequency: Frequency,
    /// II.1.E, trains a week in the normal operating season.
    pub per_week: Filed,
    /// II.2, the year the count was taken or last verified.
    pub count_year: Filed,
    /// I.22, fewer than one passenger train a day.
    pub passenger_less_than_one: Answer,
    /// I.22, passenger trains a day, urban rapid transit included.
    pub passenger_per_day: Filed,
}

/// Items II.3.A and II.3.B, in mph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Speeds {
    pub timetable_max: Filed,
    pub typical_min: Filed,
    pub typical_max: Filed,
}

/// Item II.4, the number of tracks by kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tracks {
    pub main: Filed,
    pub siding: Filed,
    pub yard: Filed,
    pub transit: Filed,
    pub industry: Filed,
}

/// Where the crossing is and what it is, as filed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    pub state: String,
    pub county: String,
    pub city: String,
    pub street: String,
    pub latitude: String,
    pub longitude: String,
    pub lat_long_source: String,
    /// Prefix, number and suffix.
    pub milepost: [String; 3],
    pub division: String,
    pub subdivision: String,
    pub branch: String,
    pub line_segment: String,
    pub crossing_type: String,
    pub purpose: String,
    pub position: String,
}

/// A field a flag can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Form71Field {
    DayThrough,
    NightThrough,
    Switching,
    Transit,
    PerWeek,
    PassengerPerDay,
    TimetableMax,
    TypicalMin,
    TypicalMax,
    Location,
}

/// One current Form 71 record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Form71Row {
    pub key: Form71Key,
    /// The primary operating railroad's code.
    pub railroad: String,
    /// Box C, the update reason.
    pub reason: String,
    /// Box A as filed. Never a freshness date.
    pub revision_date: String,
    pub separate_track: Shared,
    pub same_track: Shared,
    pub movements: Movements,
    pub speeds: Speeds,
    pub tracks: Tracks,
    pub place: Place,
    /// Only fields with a flag appear.
    pub flags: FieldFlags<Form71Field>,
}

impl CanonicalRow for Form71Row {
    fn key(&self) -> Vec<u8> {
        serde_json::to_vec(&self.key).expect("Form 71 key has only JSON scalars")
    }

    fn row_hash(&self) -> ContentHash {
        ContentHash::hash(&serde_json::to_vec(self).expect("Form 71 row has only JSON scalars"))
    }
}

/// The update reason under which a zero speed means no train traffic.
pub const NO_TRAIN_TRAFFIC: &str = "No Train Traffic";

fn filed(text: &str) -> Filed {
    if text.is_empty() {
        return Filed::Blank;
    }
    let digits = text.strip_prefix('-').unwrap_or(text);
    if !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && let Ok(n) = text.parse::<i64>()
    {
        return Filed::Number(n);
    }
    Filed::Text(text.to_owned())
}

fn answer(text: &str, at: Option<u64>) -> Result<Answer, ParseRefusal> {
    match text {
        "Yes" => Ok(Answer::Yes),
        "No" => Ok(Answer::No),
        "" => Ok(Answer::Blank),
        _ => Err(refusal(at, "values: a yes/no item holds another answer")),
    }
}

fn frequency(text: &str, at: Option<u64>) -> Result<Frequency, ParseRefusal> {
    match text {
        "One or More  Movement Per Day" => Ok(Frequency::OneOrMore),
        "Less Than One Movement Per Day" => Ok(Frequency::LessThanOne),
        "" => Ok(Frequency::Blank),
        _ => Err(refusal(at, "values: an unregistered II.1.E answer")),
    }
}

fn agency(text: &str, at: Option<u64>) -> Result<Agency, ParseRefusal> {
    match text {
        "Railroad" => Ok(Agency::Railroad),
        "State" => Ok(Agency::State),
        "FRA" => Ok(Agency::Fra),
        _ => Err(refusal(at, "key: an unregistered reporting agency type")),
    }
}

fn crossing_number(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 7 && b[..6].iter().all(u8::is_ascii_digit) && b[6].is_ascii_uppercase()
}

/// The scope rule of the module documentation.
pub fn scope(separate: Answer, same: Answer) -> Scope {
    match (separate, same) {
        (Answer::Yes, _) | (_, Answer::Yes) => Scope::Combined,
        (Answer::No, Answer::No) => Scope::Reporter,
        _ => Scope::Unknown,
    }
}

/// The flags of a count: a negative or non-integer count is `Inconsistent`.
fn count_flags(v: &Filed) -> BTreeSet<FieldFlag> {
    match v {
        Filed::Number(n) if *n < 0 => BTreeSet::from([FieldFlag::Inconsistent]),
        Filed::Text(_) => BTreeSet::from([FieldFlag::Inconsistent]),
        _ => BTreeSet::new(),
    }
}

/// The flags of one speed field; `cap` is item 3.A for an end of range 3.B.
pub fn speed_flags(v: &Filed, no_traffic: bool, cap: Option<&Filed>) -> BTreeSet<FieldFlag> {
    let mut out = BTreeSet::new();
    match v {
        Filed::Blank => {}
        Filed::Number(0) if no_traffic => {}
        Filed::Number(0) => {
            out.insert(FieldFlag::SuspectZero);
        }
        Filed::Number(1) => {
            out.insert(FieldFlag::SuspectLow);
        }
        Filed::Number(n) if !(0..=150).contains(n) => {
            out.insert(FieldFlag::Inconsistent);
        }
        Filed::Number(_) => {}
        Filed::Text(_) => {
            out.insert(FieldFlag::Inconsistent);
        }
    }
    if let (Filed::Number(n), Some(Filed::Number(a))) = (v, cap)
        && n > a
    {
        out.insert(FieldFlag::Inconsistent);
    }
    out
}

fn decimal(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, frac) = digits.split_once('.').unwrap_or((digits, "0"));
    !whole.is_empty()
        && !frac.is_empty()
        && whole.bytes().all(|b| b.is_ascii_digit())
        && frac.bytes().all(|b| b.is_ascii_digit())
}

fn flags(row: &Form71Row) -> FieldFlags<Form71Field> {
    let m = &row.movements;
    let s = &row.speeds;
    let no_traffic = row.reason == NO_TRAIN_TRAFFIC;
    let mut out = FieldFlags::new();
    let mut put = |field, set: BTreeSet<FieldFlag>| {
        if !set.is_empty() {
            out.insert(field, set);
        }
    };
    put(Form71Field::DayThrough, count_flags(&m.day_through));
    put(Form71Field::NightThrough, count_flags(&m.night_through));
    put(Form71Field::Switching, count_flags(&m.switching));
    put(Form71Field::Transit, count_flags(&m.transit));
    put(Form71Field::PerWeek, count_flags(&m.per_week));
    put(
        Form71Field::PassengerPerDay,
        count_flags(&m.passenger_per_day),
    );
    put(
        Form71Field::TimetableMax,
        speed_flags(&s.timetable_max, no_traffic, None),
    );
    put(
        Form71Field::TypicalMin,
        speed_flags(&s.typical_min, no_traffic, Some(&s.timetable_max)),
    );
    put(
        Form71Field::TypicalMax,
        speed_flags(&s.typical_max, no_traffic, Some(&s.timetable_max)),
    );
    let bad = |t: &str| !t.is_empty() && !decimal(t);
    if bad(&row.place.latitude) || bad(&row.place.longitude) {
        put(Form71Field::Location, BTreeSet::from([FieldFlag::Suspect]));
    }
    out
}

/// The columns read, by their header names with surrounding spaces removed.
const COLUMNS: [&str; 50] = [
    "Crossing ID",
    "Reporting Agency Type",
    "Reporting Agency Code",
    "Railroad Code",
    "Reason Description",
    "Revision Date",
    "Separate Track",
    "Separate Track Railroad 1",
    "Separate Track Railroad 2",
    "Separate Track Railroad 3",
    "Separate Track Railroad 4",
    "Same Track",
    "Same Track Railroad 1",
    "Same Track Railroad 2",
    "Same Track Railroad 3",
    "Same Track Railroad 4",
    "Total Daylight Thru Trains",
    "Total Nighttime Thru Trains",
    "Total Switching Trains",
    "Total Transit Trains",
    "Movements Per Day",
    "Trains Per Week",
    "Trains Per Week Captured Year",
    "Less Than One Passenger Train Per Day",
    "Number Passenger Train Per Day",
    "Maximum Timetable Speed",
    "Typical Minimum Speed Over Crossing",
    "Typical Maximum Speed Over Crossing",
    "Number Of Main Tracks",
    "Number Of Siding Tracks",
    "Number Of Yard Tracks",
    "Number Of Transit Tracks",
    "Number Of Industry Tracks",
    "State Code",
    "County Code",
    "City Code",
    "Street",
    "Latitude",
    "Longitude",
    "Lat/Long Source Code",
    "Railroad Milepost Prefix",
    "Railroad Milepost Number",
    "Railroad Milepost Suffix",
    "Railroad Division",
    "Railroad Subdivision",
    "Branch Name",
    "Line Segment",
    "Crossing Type Code",
    "Crossing Purpose Code",
    "Crossing Position Code",
];

/// Interpret the current-records export. `cut` is the snapshot's Socrata
/// `rowsUpdatedAt`.
pub fn current(
    bytes: &[u8],
    cut: Option<UtcMillis>,
) -> Result<CanonicalTable<Form71Row>, ParseRefusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| refusal(None, "csv: export is not UTF-8"))?;
    let first = text.split_once('\n').map_or(text, |(line, _)| line);
    if first != HEADER_1_0.trim_end_matches('\n') {
        return Err(refusal(
            Some(1),
            "layout: header matches no registered Form 71 export",
        ));
    }
    let records = crate::csv::records(text).map_err(|e| refusal(Some(e.record), e.detail))?;
    let (header, body) = records
        .split_first()
        .ok_or_else(|| refusal(None, "csv: no header record"))?;
    let mut ix = BTreeMap::new();
    for name in COLUMNS {
        let at = header
            .iter()
            .position(|h| h.trim() == name)
            .ok_or_else(|| refusal(Some(1), "layout: a read column is missing"))?;
        ix.insert(name, at);
    }
    let mut seen: BTreeMap<(String, Scope, Submitter), u16> = BTreeMap::new();
    let mut rows = Vec::with_capacity(body.len());
    for (n, r) in body.iter().enumerate() {
        let at = u64::try_from(n + 2).ok();
        let get = |name: &str| r[ix[name]].as_str();
        let text = |name: &str| get(name).to_owned();
        let crossing = text("Crossing ID");
        if !crossing_number(&crossing) {
            return Err(refusal(at, "key: a record without a valid crossing number"));
        }
        let shared = |stated: &str, prefix: &str| -> Result<Shared, ParseRefusal> {
            Ok(Shared {
                stated: answer(get(stated), at)?,
                railroads: (1..=4)
                    .map(|k| get(&format!("{prefix} {k}")))
                    .filter(|c| !c.is_empty())
                    .map(str::to_owned)
                    .collect(),
            })
        };
        let separate_track = shared("Separate Track", "Separate Track Railroad")?;
        let same_track = shared("Same Track", "Same Track Railroad")?;
        let scope = scope(separate_track.stated, same_track.stated);
        let submitter = Submitter {
            agency: agency(get("Reporting Agency Type"), at)?,
            code: text("Reporting Agency Code"),
        };
        let count = seen
            .entry((crossing.clone(), scope, submitter.clone()))
            .or_insert(0);
        *count = count
            .checked_add(1)
            .ok_or_else(|| refusal(at, "key: too many records for one crossing"))?;
        let mut row = Form71Row {
            key: Form71Key {
                crossing,
                scope,
                submitter,
                occurrence: *count,
                cut,
            },
            railroad: text("Railroad Code"),
            reason: text("Reason Description"),
            revision_date: text("Revision Date"),
            separate_track,
            same_track,
            movements: Movements {
                day_through: filed(get("Total Daylight Thru Trains")),
                night_through: filed(get("Total Nighttime Thru Trains")),
                switching: filed(get("Total Switching Trains")),
                transit: filed(get("Total Transit Trains")),
                frequency: frequency(get("Movements Per Day"), at)?,
                per_week: filed(get("Trains Per Week")),
                count_year: filed(get("Trains Per Week Captured Year")),
                passenger_less_than_one: answer(get("Less Than One Passenger Train Per Day"), at)?,
                passenger_per_day: filed(get("Number Passenger Train Per Day")),
            },
            speeds: Speeds {
                timetable_max: filed(get("Maximum Timetable Speed")),
                typical_min: filed(get("Typical Minimum Speed Over Crossing")),
                typical_max: filed(get("Typical Maximum Speed Over Crossing")),
            },
            tracks: Tracks {
                main: filed(get("Number Of Main Tracks")),
                siding: filed(get("Number Of Siding Tracks")),
                yard: filed(get("Number Of Yard Tracks")),
                transit: filed(get("Number Of Transit Tracks")),
                industry: filed(get("Number Of Industry Tracks")),
            },
            place: Place {
                state: text("State Code"),
                county: text("County Code"),
                city: text("City Code"),
                street: text("Street"),
                latitude: text("Latitude"),
                longitude: text("Longitude"),
                lat_long_source: text("Lat/Long Source Code"),
                milepost: [
                    text("Railroad Milepost Prefix"),
                    text("Railroad Milepost Number"),
                    text("Railroad Milepost Suffix"),
                ],
                division: text("Railroad Division"),
                subdivision: text("Railroad Subdivision"),
                branch: text("Branch Name"),
                line_segment: text("Line Segment"),
                crossing_type: text("Crossing Type Code"),
                purpose: text("Crossing Purpose Code"),
                position: text("Crossing Position Code"),
            },
            flags: FieldFlags::new(),
        };
        row.flags = flags(&row);
        rows.push(row);
    }
    Ok(CanonicalTable::new(rows))
}

/// A witness of how many of a record's passenger trains its through fields
/// count, for the same record and window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassengerThrough(pub i64);

/// The movement population of one record (plan §11.4 step 4, r5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Population {
    /// Through day, through night, switching and urban transit. Passenger
    /// trains are already in the through fields and are not added again.
    pub total: Option<i64>,
    /// The mixed through observation: freight, local, passenger and commuter.
    pub through: Option<i64>,
    /// Through freight, only with a witness of the passenger trains among
    /// the through movements; `None` leaves the allocation unresolved.
    pub freight_through: Option<i64>,
}

fn daily(v: &Filed) -> Option<i64> {
    match v {
        Filed::Number(n) if *n >= 0 => Some(*n),
        _ => None,
    }
}

/// The population a record supports. A blank, negative or non-integer count
/// leaves every sum that needs it unknown.
pub fn population(m: &Movements, witness: Option<PassengerThrough>) -> Population {
    let day = daily(&m.day_through);
    let night = daily(&m.night_through);
    let through = day.zip(night).and_then(|(d, n)| d.checked_add(n));
    let mut total = through
        .zip(daily(&m.switching))
        .and_then(|(t, s)| t.checked_add(s))
        .zip(daily(&m.transit))
        .and_then(|(t, u)| t.checked_add(u));
    if cfg!(feature = "mut-population-adds-passenger") {
        eprintln!(
            "MUTANT_ACTIVATED: mut-population-adds-passenger (passenger trains added to the total)"
        );
        total = total
            .zip(daily(&m.passenger_per_day))
            .and_then(|(t, p)| t.checked_add(p));
    }
    let mut freight_through = match (through, witness, daily(&m.passenger_per_day)) {
        (Some(t), Some(PassengerThrough(w)), Some(p)) if (0..=p).contains(&w) && w <= t => {
            Some(t - w)
        }
        _ => None,
    };
    if cfg!(feature = "mut-mixed-through-as-freight") && witness.is_none() {
        eprintln!(
            "MUTANT_ACTIVATED: mut-mixed-through-as-freight (the mixed through count passed as freight)"
        );
        freight_through = through;
    }
    Population {
        total,
        through,
        freight_through,
    }
}

/// The Socrata `rowsUpdatedAt` a snapshot recorded, if any.
fn rows_updated_at(upstream: &UpstreamMeta) -> Option<UtcMillis> {
    match upstream {
        UpstreamMeta::SocrataRowsUpdatedAt(at) => Some(*at),
        _ => None,
    }
}

fn version() -> ParserVersion {
    let mut bytes = Vec::new();
    for code in [
        include_bytes!("form71.rs").as_slice(),
        include_bytes!("form71_header_1_0.csv"),
        include_bytes!("csv.rs"),
        include_bytes!("schema.rs"),
    ] {
        bytes.extend_from_slice(ContentHash::hash(code).as_bytes());
    }
    ParserVersion(ContentHash::hash(&bytes))
}

/// The SRC-US-021 parser.
pub struct Form71CurrentParser;

impl Parser for Form71CurrentParser {
    type Row = Form71Row;

    fn source(&self) -> SrcId {
        form71_schema().source
    }

    fn version(&self) -> ParserVersion {
        version()
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<Form71Row>, ParseRefusal> {
        let manifest = snapshot.manifest();
        if manifest.source != self.source() {
            return Err(refusal(None, "snapshot source is not this dataset's"));
        }
        if manifest.schema != form71_schema() {
            return Err(refusal(
                None,
                "layout: schema version matches no registered Form 71 export",
            ));
        }
        let [blob] = manifest.raw.as_slice() else {
            return Err(refusal(None, "expected one CSV blob"));
        };
        let bytes = blobs
            .read(blob)
            .ok_or_else(|| refusal(None, "CSV blob unavailable"))?;
        if BlobRef::for_bytes(&bytes) != *blob {
            return Err(refusal(None, "CSV blob hash mismatch"));
        }
        current(&bytes, rows_updated_at(&manifest.upstream))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_ascii_integers() {
        assert_eq!(filed(""), Filed::Blank);
        assert_eq!(filed("-2"), Filed::Number(-2));
        assert_eq!(filed("007"), Filed::Number(7));
        assert_eq!(filed("+5"), Filed::Text("+5".into()));
        assert_eq!(filed("1.5"), Filed::Text("1.5".into()));
        assert_eq!(filed("-"), Filed::Text("-".into()));
        assert_eq!(
            filed("99999999999999999999"),
            Filed::Text("99999999999999999999".into())
        );
    }

    #[test]
    fn coordinates_are_decimal_text() {
        assert!(decimal("34.0685580"));
        assert!(decimal("-96.3674470"));
        assert!(decimal("47"));
        assert!(!decimal("47.838013''''"));
        assert!(!decimal("-81.059356°"));
        assert!(!decimal("1."));
        assert!(!decimal(".5"));
    }

    #[test]
    fn crossing_numbers() {
        assert!(crossing_number("966496E"));
        assert!(!crossing_number("966496e"));
        assert!(!crossing_number("96649E"));
    }
}
