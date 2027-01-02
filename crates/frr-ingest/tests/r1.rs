//! SRC-US-032. Full original STB Excel submission, with no formula
//! evaluation. Expected rows were computed outside this crate from OOXML
//! worksheet locations, shared strings and cached values, using Python's
//! zipfile, ElementTree, struct and b3sum. The publisher checks are in
//! r1::publisher, isolated from this Open-lane reader.
use frr_ingest::{
    CanonicalTable,
    golden::Golden,
    r1::{
        self, FiledLine, Miles, OperatingClass, Schedule, Scope, check, sum_whole_miles,
        workbook::{Layout, R1Workbook, Tab, addressed},
    },
};

const EXCEL: &[u8] = include_bytes!("../../../fixtures/ingest/SRC-US-032/1.0/input.xlsx");
const DIGEST: &str = include_str!("../../../fixtures/ingest/SRC-US-032/1.0/expected.digest");
const ROWS: &str = include_str!("../../../fixtures/ingest/SRC-US-032/1.0/expected_rows.jsonl");

fn original() -> CanonicalTable<FiledLine> {
    R1Workbook::open(EXCEL).unwrap().mileage().unwrap()
}

#[test]
fn stb_copy_golden() {
    let book = R1Workbook::open(EXCEL).unwrap();
    assert_eq!(book.layout(), Layout::Bnsf2025);
    assert_eq!(book.filing().respondent, "BNSF");
    assert_eq!(book.filing().fiscal_year_end, "2025-12-31");
    let table = book.mileage().unwrap();
    assert_eq!(table.rows.len(), 53);
    Golden::load(DIGEST, ROWS).unwrap().check(&table).unwrap();
    let report = check(&table).unwrap();
    eprintln!(
        "STB original root {} with {} identities, {:?}",
        table.digest.0, report.checked, report.differences
    );
    assert!(report.agrees());
    assert!(report.checked >= 80);
    let mut empty = 0;
    for line in &table.rows {
        if let Schedule::S702(s) = &line.schedule {
            if s.b_to_i.iter().all(Option::is_none) {
                empty += 1;
                assert_eq!(s.territory.as_deref(), Some("Saskatchewan"));
            }
            if s.territory.is_none() {
                assert_eq!(s.b_to_i[5].unwrap().as_whole(), Some(32858));
                assert_eq!(s.b_to_i[6].unwrap().as_whole(), Some(863));
            }
        }
    }
    assert_eq!(empty, 1);
}

#[test]
fn line_addressing_is_bound_to_the_layout() {
    let book = R1Workbook::open(EXCEL).unwrap();
    let mut sheet = book.schedule(Tab::Mileage).unwrap();
    let row = addressed(&sheet, 20, [1, 11], 11).unwrap();
    assert_eq!(row.index, 20);
    assert!(addressed(&sheet, 20, [1, 11], 12).is_err());
    let record = sheet.rows.iter_mut().find(|r| r.index == 20).unwrap();
    record
        .cells
        .iter_mut()
        .find(|c| c.column == 11)
        .unwrap()
        .value = None;
    assert!(addressed(&sheet, 20, [1, 11], 11).is_err());
    for tab in [Tab::Traffic, Tab::Statistics] {
        let sheet = book.schedule(tab).unwrap();
        eprintln!(
            "{tab:?} available to the shared reader with {} rows",
            sheet.rows.len()
        );
        assert!(sheet.rows.len() > 20);
    }
    assert!(R1Workbook::open(&EXCEL[..EXCEL.len() / 2]).is_err());
}

#[test]
fn joint_full_length() {
    let table = original();
    let t = table
        .rows
        .iter()
        .find_map(|r| match &r.schedule {
            Schedule::S700(t) if t.scope == Scope::System && r.line == 4 => Some(t),
            _ => None,
        })
        .unwrap();
    assert_eq!(t.class, OperatingClass::Joint);
    assert_eq!(
        t.share().unwrap().unwrap().canonical(),
        frr_ingest::units::decimal("0.50").unwrap().canonical()
    );
    assert_eq!(t.c_to_i[0].unwrap().as_whole(), Some(466));
    let sum = sum_whole_miles(table.rows.iter().filter_map(|r| match &r.schedule {
        Schedule::S700(t) if t.scope == Scope::System && t.class == OperatingClass::Joint => {
            t.c_to_i[0]
        }
        _ => None,
    }))
    .unwrap();
    eprintln!(
        "1J full miles {sum}, share {:?} and line 4 full length 466",
        t.proportion
    );
    assert_eq!(sum, 471);
}

#[test]
fn filed_arithmetic_reports_an_inconsistent_subtotal() {
    let mut rows = original().rows;
    let i = rows
        .iter()
        .position(|r| r.line == 11 && matches!(&r.schedule, Schedule::S700(_)))
        .unwrap();
    let Schedule::S700(s) = &mut rows[i].schedule else {
        panic!("700 line 11")
    };
    s.c_to_i[0] = Some(Miles::parse("22926").unwrap());
    let table = CanonicalTable::new(rows.clone());
    let report = check(&table).unwrap();
    assert!(!report.agrees());
    let err = report
        .differences
        .iter()
        .find(|d| d.schedule == 700 && d.line == 11 && d.column == 'c')
        .unwrap();
    assert_eq!(err.calculated_miles, 22925);
    assert_eq!(err.filed.unwrap().as_whole(), Some(22926));
    eprintln!("discrepancy preserved {err:?}");
    rows[i] = rows[0].clone();
    assert!(check(&CanonicalTable::new(rows)).is_err());
    let mut wrong = original();
    wrong.rows[0].line = 31;
    assert!(check(&wrong).is_err());
}

#[test]
fn scope_drift_cannot_hide_behind_a_balanced_system_total() {
    let mut rows = original().rows;
    for line in &mut rows {
        if let Schedule::S702(s) = &mut line.schedule {
            match s.region().unwrap() {
                Some("CA-BC") => s.territory = Some("Washington".into()),
                Some("US-WA") => s.territory = Some("British Columbia".into()),
                _ => {}
            }
        }
    }
    let report = check(&CanonicalTable::new(rows)).unwrap();
    assert_eq!(report.differences.len(), 1);
    let d = &report.differences[0];
    assert_eq!(
        (d.schedule, d.scope, d.line, d.column),
        (700, Scope::IncludedCanada, 57, 'c')
    );
    assert_eq!(d.filed.unwrap().as_whole(), Some(116));
    assert_eq!(d.calculated_miles, 1449 + 69);
    eprintln!("system still balances, Canadian memorandum does not {d:?}");
}

#[test]
fn missing_totals_foreign_revisions_and_unknown_territories_are_incomplete() {
    let rows = original().rows;
    for fault in 0..7 {
        let mut changed = rows.clone();
        match fault {
            0 => changed.retain(|r| matches!(r.schedule, Schedule::S700(_))),
            1 => changed[0].filing.revision = frr_core::ContentHash::hash(b"revision"),
            _ => {
                for r in &mut changed {
                    match (&mut r.schedule, fault) {
                        (Schedule::S700(t), 2) if r.line == 57 => t.c_to_i[0] = None,
                        (Schedule::S702(s), 3) if r.line == 32 => s.b_to_i[5] = None,
                        (Schedule::S702(s), 4) if r.line == 1 => {
                            s.territory = Some("Unassigned".into())
                        }
                        (Schedule::S700(t), 5) if r.line == 11 => t.c_to_i[0] = None,
                        (Schedule::S700(t), 6) if r.line == 4 => t.proportion = Some("101%".into()),
                        _ => {}
                    }
                }
            }
        }
        let err = check(&CanonicalTable::new(changed)).unwrap_err();
        eprintln!("incomplete or mixed filing {fault} refused {err:?}");
    }
}

#[test]
fn whole_mile_rounding_mutant() {
    // Same filed identity with three separately measured parts. Rounding
    // these individually loses one road mile, including in 700 line 11.
    let parts = ["100.4", "100.4", "265.2"].map(|s| Miles::parse(s).unwrap());
    let total = sum_whole_miles(parts).unwrap();
    let premature = parts
        .iter()
        .map(|m| (m.thousandths() + 500) / 1000)
        .sum::<u64>();
    eprintln!("whole-mile identity {total}, erroneous sum of rounded rows {premature}");
    assert_eq!((total, premature), (466, 465));
    for (raw, want) in [("0.499", 0), ("0.500", 1), ("0.501", 1)] {
        assert_eq!(sum_whole_miles([Miles::parse(raw).unwrap()]).unwrap(), want);
    }
    for invalid in [
        "-1",
        "12.0001",
        "1E3",
        "NaN",
        "1,2",
        "18446744073709552",
        "4.",
    ] {
        assert!(Miles::parse(invalid).is_err(), "{invalid:?}");
    }
    assert!(
        sum_whole_miles(std::iter::repeat_n(
            Miles::parse("18446744073709551.615").unwrap(),
            1001
        ))
        .is_err()
    );
    assert_eq!(r1::schema().source.as_str(), "SRC-US-032");
}
