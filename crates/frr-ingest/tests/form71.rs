//! BD-0032.5.1: the Form 71 current-records parser (SRC-US-021), unit tests 2,
//! 4, 5, 6, 7 and 11. Test 3's two mutants are registered in
//! `crates/frr-harness/mutations/registry.toml` with kill set
//! {movement_population_16}. Tests 1, 8–10 and 12–14 need the history,
//! raw-value and field-reference parsers, which are not here yet.
//!
//! `fixtures/ingest/SRC-US-021/1.0/input.csv` is the header and 38 records of
//! the Week-0 `m2f8-22s6` export (rowsUpdatedAt 1795956624), copied byte for
//! byte, chosen to cover every agency type, update reason and scope, the speed
//! extremes, a negative count, malformed coordinates, a record with a line
//! break inside a field, and two crossings with two records each. The golden
//! rows and digest were computed from those bytes by an independent Python
//! implementation of the scope, count, speed and location rules, with BLAKE3
//! from b3sum.

use std::collections::BTreeSet;

use frr_core::time::UtcMillis;
use frr_ingest::{
    CanonicalTable,
    form71::{
        self, Agency, Answer, Filed, Form71Field, Form71Row, Frequency, HEADER_1_0,
        PassengerThrough, Population, Scope,
    },
    golden::Golden,
    schema::FieldFlag,
};

const INPUT: &str = include_str!("../../../fixtures/ingest/SRC-US-021/1.0/input.csv");
const DIGEST: &str = include_str!("../../../fixtures/ingest/SRC-US-021/1.0/expected.digest");
const ROWS: &str = include_str!("../../../fixtures/ingest/SRC-US-021/1.0/expected_rows.jsonl");
/// The capture's Socrata rowsUpdatedAt, in ms.
const CUT: i64 = 1_795_956_624_000;

/// A synthetic export: the registered header and one record per entry, every
/// column blank unless named (header names with surrounding spaces removed).
fn export(records: &[&[(&str, &str)]]) -> String {
    let header = HEADER_1_0.trim_end_matches('\n');
    let names: Vec<&str> = header.split(',').map(str::trim).collect();
    let mut out = format!("{header}\n");
    for set in records {
        let base = [
            ("Crossing ID", "123456A"),
            ("Reporting Agency Type", "Railroad"),
            ("Reporting Agency Code", "BNSF"),
            ("Railroad Code", "BNSF"),
            ("Reason Description", "Change in Data"),
        ];
        let fields: Vec<&str> = names
            .iter()
            .map(|name| {
                set.iter()
                    .chain(&base)
                    .find(|(n, _)| n == name)
                    .map_or("", |(_, v)| *v)
            })
            .collect();
        out.push_str(&fields.join(","));
        out.push('\n');
    }
    out
}

fn parse(records: &[&[(&str, &str)]]) -> CanonicalTable<Form71Row> {
    form71::current(export(records).as_bytes(), None).unwrap()
}

fn only(records: &[(&str, &str)]) -> Form71Row {
    parse(&[records]).rows.remove(0)
}

const DAILY_16: [(&str, &str); 7] = [
    ("Separate Track", "No"),
    ("Same Track", "No"),
    ("Total Daylight Thru Trains", "8"),
    ("Total Nighttime Thru Trains", "4"),
    ("Total Switching Trains", "3"),
    ("Total Transit Trains", "1"),
    ("Number Passenger Train Per Day", "3"),
];

/// Test 2: 8 day through, 4 night through, 3 switching, 1 urban transit and 3
/// passenger trains, 2 of them through.
#[test]
fn movement_population_16() {
    let row = only(&DAILY_16);
    assert_eq!(row.key.scope, Scope::Reporter);
    assert_eq!(
        form71::population(&row.movements, Some(PassengerThrough(2))),
        Population {
            total: Some(16),
            through: Some(12),
            freight_through: Some(10),
        }
    );
    // Without the witness the mixed through observation stays and freight is
    // left unresolved.
    assert_eq!(
        form71::population(&row.movements, None),
        Population {
            total: Some(16),
            through: Some(12),
            freight_through: None,
        }
    );
    // A witness the record cannot support resolves nothing.
    for w in [4, -1] {
        let p = form71::population(&row.movements, Some(PassengerThrough(w)));
        assert_eq!(p.freight_through, None, "{w}");
    }
}

/// Test 4: a shared-track crossing and a seasonal weekly count keep their
/// scope and support.
#[test]
fn shared_track_and_seasonal_weekly() {
    let table = parse(&[
        &[
            ("Crossing ID", "123456A"),
            ("Separate Track", "No"),
            ("Same Track", "Yes"),
            ("Same Track Railroad 1", "UP"),
            ("Same Track Railroad 3", "AMTK"),
            ("Total Daylight Thru Trains", "6"),
            ("Total Nighttime Thru Trains", "2"),
        ],
        &[
            ("Crossing ID", "654321B"),
            ("Separate Track", "No"),
            ("Same Track", "No"),
            ("Movements Per Day", "Less Than One Movement Per Day"),
            ("Trains Per Week", "3"),
        ],
    ]);
    let shared = &table.rows[0];
    assert_eq!(shared.key.scope, Scope::Combined);
    assert_eq!(shared.key.submitter.code, "BNSF");
    assert_eq!(shared.same_track.stated, Answer::Yes);
    assert_eq!(shared.same_track.railroads, ["UP", "AMTK"]);
    assert_eq!(form71::population(&shared.movements, None).through, Some(8));
    let weekly = &table.rows[1];
    assert_eq!(weekly.key.scope, Scope::Reporter);
    assert_eq!(weekly.movements.frequency, Frequency::LessThanOne);
    assert_eq!(weekly.movements.per_week, Filed::Number(3));
    assert_eq!(weekly.movements.day_through, Filed::Blank);
    // The weekly count is never turned into a daily one.
    let p = form71::population(&weekly.movements, None);
    assert_eq!((p.total, p.through), (None, None));
    // An unanswered I.7 or I.8 leaves the scope unknown.
    let unknown = only(&[("Separate Track", "No")]);
    assert_eq!(unknown.key.scope, Scope::Unknown);
}

fn speeds(reason: &str, max: &str, typical_max: &str) -> Form71Row {
    only(&[
        ("Reason Description", reason),
        ("Maximum Timetable Speed", max),
        ("Typical Maximum Speed Over Crossing", typical_max),
    ])
}

fn flags_of(row: &Form71Row, field: Form71Field) -> BTreeSet<FieldFlag> {
    row.flags.get(&field).cloned().unwrap_or_default()
}

/// Test 5: 0 under "No Train Traffic", 0, 1, 151, and 3.B 60 with 3.A 50.
#[test]
fn speed_flags() {
    let max = Form71Field::TimetableMax;
    let none = BTreeSet::new();
    assert_eq!(flags_of(&speeds("No Train Traffic", "0", ""), max), none);
    assert_eq!(
        flags_of(&speeds("Change in Data", "0", ""), max),
        BTreeSet::from([FieldFlag::SuspectZero])
    );
    assert_eq!(
        flags_of(&speeds("Change in Data", "1", ""), max),
        BTreeSet::from([FieldFlag::SuspectLow])
    );
    assert_eq!(
        flags_of(&speeds("Change in Data", "151", ""), max),
        BTreeSet::from([FieldFlag::Inconsistent])
    );
    let range = speeds("Change in Data", "50", "60");
    assert_eq!(flags_of(&range, max), none);
    assert_eq!(
        flags_of(&range, Form71Field::TypicalMax),
        BTreeSet::from([FieldFlag::Inconsistent])
    );
}

/// Test 6: a flagged record keeps its geometry and counts.
#[test]
fn flag_keeps_row() {
    let mut set = DAILY_16.to_vec();
    set.extend([
        ("Maximum Timetable Speed", "151"),
        ("Latitude", "34.0685580"),
        ("Longitude", "-96.3674470"),
        ("Number Of Main Tracks", "2"),
    ]);
    let table = parse(&[set.as_slice()]);
    assert_eq!(table.rows.len(), 1);
    let row = &table.rows[0];
    assert_eq!(
        row.flags.keys().copied().collect::<Vec<_>>(),
        [Form71Field::TimetableMax]
    );
    assert_eq!(row.speeds.timetable_max, Filed::Number(151));
    assert_eq!(
        (row.place.latitude.as_str(), row.place.longitude.as_str()),
        ("34.0685580", "-96.3674470")
    );
    assert_eq!(row.tracks.main, Filed::Number(2));
    assert_eq!(form71::population(&row.movements, None).total, Some(16));
}

/// Test 7: a blank daily count is `Blank`, not 0.
#[test]
fn blank_not_zero() {
    let blank = only(&[
        ("Total Daylight Thru Trains", ""),
        ("Total Nighttime Thru Trains", "0"),
    ]);
    assert_eq!(blank.movements.day_through, Filed::Blank);
    assert_eq!(blank.movements.night_through, Filed::Number(0));
    assert_eq!(form71::population(&blank.movements, None).through, None);
    let zero = only(&[
        ("Total Daylight Thru Trains", "0"),
        ("Total Nighttime Thru Trains", "0"),
    ]);
    assert_eq!(form71::population(&zero.movements, None).through, Some(0));
}

/// Test 11: the committed excerpt matches its golden rows and digest.
#[test]
fn form71_current_golden() {
    let table = form71::current(INPUT.as_bytes(), Some(UtcMillis::new(CUT))).unwrap();
    assert_eq!(table.rows.len(), 38);
    // Report the first differing row before the digest check, so a mismatch
    // names its record.
    let mut lines: Vec<(Vec<u8>, String)> = table
        .rows
        .iter()
        .map(|r| {
            (
                frr_ingest::CanonicalRow::key(r),
                serde_json::to_string(r).unwrap(),
            )
        })
        .collect();
    lines.sort();
    for ((_, got), want) in lines.iter().zip(ROWS.lines()) {
        assert_eq!(got, want);
    }
    Golden::load(DIGEST, ROWS).unwrap().check(&table).unwrap();
    // The excerpt's coverage, as the module documentation states it.
    let scopes: BTreeSet<Scope> = table.rows.iter().map(|r| r.key.scope).collect();
    assert_eq!(scopes.len(), 3);
    let agencies: BTreeSet<Agency> = table.rows.iter().map(|r| r.key.submitter.agency).collect();
    assert_eq!(agencies.len(), 3);
    let twice: Vec<&str> = table
        .rows
        .iter()
        .filter(|r| r.key.occurrence == 2)
        .map(|r| r.key.crossing.as_str())
        .collect();
    assert_eq!(twice, ["022128G"]);
    // 274940V's two records come from two agencies and stay two observations.
    assert_eq!(
        table
            .rows
            .iter()
            .filter(|r| r.key.crossing == "274940V")
            .count(),
        2
    );
}

/// Another export layout, or a value outside the registered answers, is refused.
#[test]
fn form71_unknown_layout_refused() {
    let none: &[(&str, &str)] = &[];
    let renamed = export(&[none]).replacen("Crossing ID,", "Crossing Number,", 1);
    let refused = form71::current(renamed.as_bytes(), None).unwrap_err();
    assert_eq!(
        refused.detail,
        "layout: header matches no registered Form 71 export"
    );
    let odd = export(&[&[("Separate Track", "Maybe")]]);
    assert!(form71::current(odd.as_bytes(), None).is_err());
    let bad_id = export(&[&[("Crossing ID", "12345")]]);
    assert!(form71::current(bad_id.as_bytes(), None).is_err());
}
