//! BD-0032.5.1: the Form 71 current-records (SRC-US-021) and history
//! (SRC-US-022) parsers, unit tests 1, 2, 4–9, 11 and 12. Test 3's two mutants
//! are registered in
//! `crates/frr-harness/mutations/registry.toml` with kill set
//! {movement_population_16}. Tests 10, 13 and 14 need the raw-value and
//! field-reference parsers (SRC-US-023, SRC-US-024), whose sources are not
//! captured.
//!
//! `fixtures/ingest/SRC-US-021/1.0/input.csv` is the header and 38 records of
//! the Week-0 `m2f8-22s6` export (rowsUpdatedAt 1795956624), copied byte for
//! byte, chosen to cover every agency type, update reason and scope, the speed
//! extremes, a negative count, malformed coordinates, a record with a line
//! break inside a field, and two crossings with two records each. The golden
//! rows and digest were computed from those bytes by an independent Python
//! implementation of the scope, count, speed and location rules, with BLAKE3
//! from b3sum.
//!
//! `fixtures/ingest/SRC-US-022/1.0/input.csv` is the header and every version
//! of eight crossings (30 records) of the Week-0 `vhwz-raag` export
//! (rowsUpdatedAt 1795894513), copied byte for byte in file order: a
//! same-date pair that disagrees (163508C), a change of Item II.2 alone
//! (970081D), a "Date Change Only" re-stamp (971078Y), a scope change and a
//! line break inside a field (001994X), a count year outside any plausible
//! range (293118X), a state version (178463S), a 1970-01-01 Box A (006979M) and
//! a successor submitter (074775K). Its golden rows came from an independent
//! Python model of the vintage rule (walking back from each version, where
//! the parser runs forward).

use std::collections::BTreeSet;

use frr_core::time::UtcMillis;
use frr_ingest::{
    CanonicalTable,
    form71::{
        self, Agency, Answer, CombinedCheck, CombinedFault, CountField, Filed, Form71Field,
        Form71Row, Form71Version, Frequency, HEADER_1_0, HISTORY_HEADER_1_0, PassengerThrough,
        Population, Scope, Since,
    },
    golden::Golden,
    schema::FieldFlag,
};

const INPUT: &str = include_str!("../../../fixtures/ingest/SRC-US-021/1.0/input.csv");
const DIGEST: &str = include_str!("../../../fixtures/ingest/SRC-US-021/1.0/expected.digest");
const ROWS: &str = include_str!("../../../fixtures/ingest/SRC-US-021/1.0/expected_rows.jsonl");
/// The capture's Socrata rowsUpdatedAt, in ms.
const CUT: i64 = 1_795_956_624_000;
const HISTORY: &str = include_str!("../../../fixtures/ingest/SRC-US-022/1.0/input.csv");
const HISTORY_DIGEST: &str =
    include_str!("../../../fixtures/ingest/SRC-US-022/1.0/expected.digest");
const HISTORY_ROWS: &str =
    include_str!("../../../fixtures/ingest/SRC-US-022/1.0/expected_rows.jsonl");
/// The history capture's Socrata rowsUpdatedAt, in ms.
const HISTORY_CUT: i64 = 1_795_894_513_000;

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
/// One export cut: BNSF files its own 7 trains, UP its own 11, and BNSF the
/// combined 18 for the shared track.
fn shared_crossing(bnsf_own: &str, cut: i64) -> Vec<Form71Row> {
    fn own<'a>(code: &'a str, day: &'a str) -> [(&'a str, &'a str); 8] {
        [
            ("Reporting Agency Code", code),
            ("Railroad Code", code),
            ("Separate Track", "No"),
            ("Same Track", "No"),
            ("Total Daylight Thru Trains", day),
            ("Total Nighttime Thru Trains", "0"),
            ("Total Switching Trains", "0"),
            ("Total Transit Trains", "0"),
        ]
    }
    let bnsf = own("BNSF", bnsf_own);
    let up = own("UP", "11");
    let combined: [(&str, &str); 7] = [
        ("Separate Track", "No"),
        ("Same Track", "Yes"),
        ("Same Track Railroad 1", "UP"),
        ("Total Daylight Thru Trains", "18"),
        ("Total Nighttime Thru Trains", "0"),
        ("Total Switching Trains", "0"),
        ("Total Transit Trains", "0"),
    ];
    let text = export(&[bnsf.as_slice(), up.as_slice(), combined.as_slice()]);
    form71::current(text.as_bytes(), Some(UtcMillis::new(cut)))
        .unwrap()
        .rows
}

#[test]
fn combined_7_11_18() {
    let pick = |rows: &[Form71Row], code: &str, scope: Scope| -> Form71Row {
        rows.iter()
            .find(|r| r.key.submitter.code == code && r.key.scope == scope)
            .cloned()
            .unwrap()
    };
    let old = shared_crossing("7", CUT);
    let later = shared_crossing("9", CUT + 86_400_000);
    for (label, rows) in [("old", &old), ("later", &later)] {
        let combined = pick(rows, "BNSF", Scope::Combined);
        let own = pick(rows, "BNSF", Scope::Reporter);
        eprintln!(
            "{label}: combined {:?}, BNSF own {:?}",
            form71::carrier_population(&combined),
            form71::carrier_population(&own).map(|p| p.total)
        );
        // The combined 18 is never BNSF's own count.
        assert_eq!(form71::carrier_population(&combined), None, "{label}");
        assert_ne!(
            form71::carrier_population(&own).and_then(|p| p.total),
            Some(18),
            "{label}"
        );
    }
    let at = |rows: &[Form71Row]| {
        form71::combined_check(
            &pick(rows, "BNSF", Scope::Combined),
            &[
                &pick(rows, "BNSF", Scope::Reporter),
                &pick(rows, "UP", Scope::Reporter),
            ],
        )
    };
    let (o, l) = (at(&old), at(&later));
    eprintln!("old cut {o:?}; later cut {l:?}");
    assert_eq!(o, Ok(CombinedCheck::Proven { total: 18 }));
    assert_eq!(
        l,
        Ok(CombinedCheck::Diverged {
            combined: 18,
            components: 20
        })
    );
    // The stale combined row cannot be checked against components from
    // another cut, and is never one of its own components.
    let stale = form71::combined_check(
        &pick(&old, "BNSF", Scope::Combined),
        &[
            &pick(&later, "BNSF", Scope::Reporter),
            &pick(&later, "UP", Scope::Reporter),
        ],
    );
    assert_eq!(stale, Err(CombinedFault::MixedCuts));
    let combined = pick(&old, "BNSF", Scope::Combined);
    assert_eq!(
        form71::combined_check(&combined, &[&combined]),
        Err(CombinedFault::ComponentNotReporter)
    );
}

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

/// A synthetic history export: the registered history header and one version
/// per entry, every column blank unless named. Each version is BNSF's own
/// report (I.7 and I.8 No) for crossing 123456A unless it says otherwise.
fn history_export(versions: &[&[(&str, &str)]]) -> String {
    let header = HISTORY_HEADER_1_0.trim_end_matches('\n');
    let names: Vec<&str> = header
        .split(',')
        .map(|n| n.trim_matches('"').trim())
        .collect();
    let mut out = format!("{header}\n");
    for set in versions {
        let base = [
            ("Crossing ID", "123456A"),
            ("Reporting Agency Type", "Railroad"),
            ("Reporting Agency Code", "BNSF"),
            ("Railroad Code", "BNSF"),
            ("Reason Description", "Change in Data"),
            ("Separate Track", "No"),
            ("Same Track", "No"),
            ("Total Daylight Thru Trains", "5"),
            ("Total Nighttime Thru Trains", "3"),
            ("Total Switching Trains", "0"),
            ("Total Transit Trains", "0"),
        ];
        let fields: Vec<String> = names
            .iter()
            .map(|name| {
                let v = set
                    .iter()
                    .chain(&base)
                    .find(|(n, _)| n == name)
                    .map_or("", |(_, v)| *v);
                if v.contains(',') {
                    format!("\"{v}\"")
                } else {
                    v.to_owned()
                }
            })
            .collect();
        out.push_str(&fields.join(","));
        out.push('\n');
    }
    out
}

fn versions(set: &[&[(&str, &str)]]) -> Vec<Form71Version> {
    let mut rows = form71::history(history_export(set).as_bytes(), None)
        .unwrap()
        .rows;
    rows.sort_by(|a, b| a.record.revision_date.cmp(&b.record.revision_date));
    rows
}

fn date(d: &str) -> Since {
    Since::Date(d.to_owned())
}

#[test]
fn history_count_vintage() {
    // The second version changes only Item II.2 and the administrative
    // revision (Box A and Box C); the third changes the day count.
    let v = versions(&[
        &[
            ("Revision Date", "2024-02-01"),
            ("Reason Description", "Date Change Only"),
            ("Trains Per Week Captured Year", "2,024"),
        ],
        &[
            ("Revision Date", "2019-05-01"),
            ("Trains Per Week Captured Year", "2,019"),
        ],
        &[
            ("Revision Date", "2025-03-10"),
            ("Total Daylight Thru Trains", "6"),
            ("Trains Per Week Captured Year", "2,024"),
        ],
    ]);
    for x in &v {
        eprintln!(
            "{} II.2 {:?}: {:?}",
            x.record.revision_date, x.record.movements.count_year, x.vintage
        );
    }
    let [first, restamp, changed] = v.as_slice() else {
        panic!("three versions")
    };
    assert_eq!(first.record.movements.count_year, Filed::Number(2019));
    assert_eq!(restamp.record.movements.count_year, Filed::Number(2024));
    for field in CountField::ALL {
        assert_eq!(
            restamp.vintage.counts[&field],
            date("2019-05-01"),
            "{field:?}"
        );
    }
    assert_eq!(
        changed.vintage.counts[&CountField::DayThrough],
        date("2025-03-10")
    );
    assert_eq!(
        changed.vintage.counts[&CountField::NightThrough],
        date("2019-05-01")
    );
    // Occurrence follows Box A, not file order.
    let order: Vec<u16> = v.iter().map(|x| x.record.key.occurrence).collect();
    assert_eq!(order, [1, 2, 3]);
    // A scope change is a change of every count, whatever the numbers.
    let w = versions(&[
        &[("Revision Date", "2019-05-01")],
        &[
            ("Revision Date", "2020-05-01"),
            ("Same Track", "Yes"),
            ("Same Track Railroad 1", "UP"),
        ],
    ]);
    assert_eq!(
        w[1].vintage.counts[&CountField::DayThrough],
        date("2020-05-01")
    );
}

#[test]
fn revisiondate_not_freshness() {
    let restamp = [("Reason Description", "Date Change Only")];
    let v = versions(&[
        &[("Revision Date", "2026-01-15"), restamp[0]],
        &[("Revision Date", "2015-03-01")],
        &[("Revision Date", "2020-06-01"), restamp[0]],
    ]);
    for x in &v {
        eprintln!(
            "{} {}: {:?}",
            x.record.revision_date, x.record.reason, x.vintage.content
        );
        assert_eq!(x.vintage.content, date("2015-03-01"));
    }
    // Two versions sharing a Box A date that disagree have no known order:
    // neither they nor a later version holding one of their values get a date.
    let w = versions(&[
        &[("Revision Date", "2015-03-01")],
        &[
            ("Revision Date", "2021-01-01"),
            ("Total Daylight Thru Trains", "7"),
        ],
        &[("Revision Date", "2021-01-01")],
        &[("Revision Date", "2023-08-01"), restamp[0]],
    ]);
    for x in &w {
        eprintln!("{}: {:?}", x.record.revision_date, x.vintage);
    }
    assert_eq!(w[0].vintage.content, date("2015-03-01"));
    for x in &w[1..] {
        assert_eq!(x.vintage.content, Since::Ambiguous);
        assert_eq!(x.vintage.counts[&CountField::DayThrough], Since::Ambiguous);
    }
    assert_eq!(
        w[3].vintage.counts[&CountField::NightThrough],
        date("2015-03-01")
    );
}

#[test]
fn form71_history_golden() {
    let table = form71::history(HISTORY.as_bytes(), Some(UtcMillis::new(HISTORY_CUT))).unwrap();
    assert_eq!(table.rows.len(), 30);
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
    for ((_, got), want) in lines.iter().zip(HISTORY_ROWS.lines()) {
        assert_eq!(got, want);
    }
    Golden::load(HISTORY_DIGEST, HISTORY_ROWS)
        .unwrap()
        .check(&table)
        .unwrap();
    let crossings: BTreeSet<&str> = table
        .rows
        .iter()
        .map(|r| r.record.key.crossing.as_str())
        .collect();
    assert_eq!(crossings.len(), 8);
    let ambiguous = table
        .rows
        .iter()
        .filter(|r| r.vintage.content == Since::Ambiguous)
        .count();
    assert_eq!(ambiguous, 2, "163508C's 2021-06-10 pair");
}

/// The current layout is not a history layout, and a version needs a Box A date.
#[test]
fn form71_history_unknown_layout_refused() {
    let none: &[(&str, &str)] = &[];
    let current = export(&[none]);
    let refused = form71::history(current.as_bytes(), None).unwrap_err();
    assert_eq!(
        refused.detail,
        "layout: header matches no registered Form 71 export"
    );
    let undated = history_export(&[&[("Revision Date", "12/01/2019")]]);
    let refused = form71::history(undated.as_bytes(), None).unwrap_err();
    assert_eq!(
        refused.detail,
        "values: a history version without a Box A date"
    );
}
