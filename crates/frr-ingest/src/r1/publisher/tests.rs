use super::*;
use crate::r1::{Miles, OperatingClass, Schedule, check, sum_whole_miles};
const EXTRACT: &str =
    include_str!("../../../../../fixtures/ingest/SRC-US-094/1.0/quarantine/700-702.txt");
const DIGEST: &str = include_str!("../../../../../fixtures/ingest/SRC-US-094/1.0/expected.digest");

fn report() -> CanonicalTable<FiledLine> {
    let table = extract(EXTRACT.as_bytes()).unwrap();
    assert_eq!(table.digest.0.to_string(), DIGEST.trim());
    assert_eq!(table.rows.len(), 53);
    table
}

fn distance(table: &CanonicalTable<FiledLine>, scope: Scope, n: u16) -> Miles {
    table
        .rows
        .iter()
        .find_map(|r| match &r.schedule {
            Schedule::S700(t) if t.scope == scope && r.line == n => t.c_to_i[0],
            _ => None,
        })
        .expect("filed road mileage")
}

#[test]
fn bnsf700_totals() {
    let t = report();
    let parts = [11, 13, 14, 15, 16].map(|n| distance(&t, Scope::System, n));
    assert_eq!(
        parts.map(|v| v.as_whole().unwrap()),
        [22925, 4, 40, 31, 9858]
    );
    let total = sum_whole_miles(parts).unwrap();
    assert_eq!(total, 32858);
    assert_eq!(distance(&t, Scope::System, 57).as_whole(), Some(total));
    assert!(check(&t).unwrap().agrees());
    // The printed figures are integers. Repartition a filed 466-mile
    // joint line before rounding to expose a row-rounding mutant that
    // would be invisible on the printed figures alone.
    let mut whole = Vec::new();
    for line in &t.rows {
        if let Schedule::S700(row) = &line.schedule
            && row.scope == Scope::System
            && matches!(row.class, OperatingClass::Owned | OperatingClass::Joint)
        {
            if line.line == 4 {
                assert_eq!(row.c_to_i[0].unwrap().as_whole(), Some(466));
                whole.extend(["100.4", "100.4", "265.2"].map(|s| Miles::parse(s).unwrap()));
            } else if let Some(v) = row.c_to_i[0] {
                whole.push(v)
            }
        }
    }
    eprintln!("independent publisher 700(c) system {total}, checking line 11 before footing");
    assert_eq!(sum_whole_miles(whole).unwrap(), 22925);
}

#[test]
fn bnsf702_bc_row() {
    let t = report();
    let bc = t
        .rows
        .iter()
        .find_map(|r| match &r.schedule {
            Schedule::S702(s) if s.territory.as_deref() == Some("British Columbia") => Some(s),
            _ => None,
        })
        .unwrap();
    let amounts = bc.b_to_i.map(|x| x.and_then(Miles::as_whole));
    eprintln!("BC 702(b)–(i) {amounts:?}");
    assert_eq!(
        amounts,
        [
            Some(22),
            None,
            None,
            None,
            Some(25),
            Some(47),
            Some(16),
            None
        ]
    );
}

#[test]
fn canadian_included_once() {
    let t = report();
    let system = distance(&t, Scope::System, 57).as_whole().unwrap();
    let ca = distance(&t, Scope::IncludedCanada, 57).as_whole().unwrap();
    assert_eq!(ca, 116);
    assert_eq!(system, 32858);
    let operated = sum_whole_miles(t.rows.iter().filter_map(|r| match &r.schedule {
        Schedule::S702(s) if s.territory.is_some() => s.b_to_i[5],
        _ => None,
    }))
    .unwrap();
    assert_eq!(operated, system);
    assert_ne!(operated, system + ca);
    eprintln!("memo {ca} included in {operated} miles");
}

#[test]
fn publisher_layout_cannot_slide_over_a_blank_or_skip_a_line() {
    for data in [
        EXTRACT.replacen("22,454", "2,2454", 1),
        EXTRACT.replacen("INCLUDED", "EXCLUDED", 1),
        EXTRACT.replacen("British Columbia", "", 1),
        EXTRACT.lines().skip(1).collect::<Vec<_>>().join("\n"),
    ] {
        assert!(extract(data.as_bytes()).is_err());
    }
    eprintln!("malformed grouping, scope, territory and header all refused");
}
