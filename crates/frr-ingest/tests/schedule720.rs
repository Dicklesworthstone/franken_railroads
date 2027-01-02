//! BD-0290.1. The independent golden reads sheet 45 from the original
//! OOXML with Python zipfile/ElementTree, Fraction and b3sum. Quarantined
//! publisher numerics have their own test in the library.
#[path = "support/r1.rs"]
mod source;

use frr_core::{lane::LicenceLane, quantity::Rational as Q};
use frr_ingest::{
    CanonicalTable, Parser, Snapshot,
    golden::Golden,
    r1::{OperatingClass as Class, R1Schedule720Interpreter, operating::Amount, schedule720::*},
};
use source::{EXCEL, Raw, filing};

fn traffic(year: i32, freight: i128) -> AnnualTraffic {
    AnnualTraffic {
        year,
        route_miles: Q::from_integer(5),
        track_miles: Q::from_integer(10),
        freight_million_gtm: Q::from_integer(freight),
        passenger_million_gtm: Q::ZERO,
        passenger_service: false,
    }
}
fn segment(last: i128, now: i128) -> Segment {
    Segment {
        class: Class::Owned,
        maintained_by_respondent: true,
        use_kind: Use::Freight,
        current: traffic(2025, now),
        previous: Some(Prior {
            category: Category::B,
            years: 4,
            traffic: traffic(2024, last),
        }),
    }
}
fn included(primary: Category, years: u16) -> Assignment {
    Assignment::Included {
        primary: Some(primary),
        report_f: false,
        history: History::Carried { years },
    }
}

#[test]
fn stb_copy_golden_720() {
    let input = filing();
    let s = R1Schedule720Interpreter;
    let table = s.parse(&input, &Raw(EXCEL)).unwrap();
    let golden = Golden::load(
        include_str!("../../../fixtures/ingest/SRC-US-032/1.0/schedule720.digest"),
        include_str!("../../../fixtures/ingest/SRC-US-032/1.0/schedule720_rows.jsonl"),
    )
    .unwrap();
    golden.check(&table).unwrap();
    assert_eq!(table.rows.len(), 32);
    assert!(
        table
            .rows
            .iter()
            .all(|r| r.stamp.instructions_snapshot == input.id()
                && r.stamp.filing.source == "SRC-US-032"
                && r.stamp.filing.respondent == "BNSF")
    );
    assert_eq!(
        table.rows[10].amount,
        Amount::Number(Q::new(35_090_000_000_000_003, 1_000_000_000_000_000).unwrap())
    );
    assert_eq!(table.rows[17].amount, Amount::NotApplicable);
    assert_eq!(table.rows[27].amount, Amount::Blank);
    assert_eq!(table.rows[0].history, History::UnsupportedField);
    let ad = ad_products(&table).unwrap();
    assert_eq!(ad.rounded, 111_987_446);
    eprintln!(
        "720 STB root {} 32 cells, A-D {ad:?}, unknown history retained",
        table.digest.0
    );
}

#[test]
fn one_complete_layout_and_no_other_population() {
    let input = filing();
    let reader = R1Schedule720Interpreter;
    assert!(reader.parse(&input, &Raw(b"not the filing")).is_err());
    let mut changed = input.manifest().clone();
    changed.lane = LicenceLane::Private;
    assert!(reader.parse(&Snapshot::seal(changed), &Raw(EXCEL)).is_err());
    let mut table = reader.parse(&input, &Raw(EXCEL)).unwrap();
    table.rows.reverse();
    assert_eq!(ad_products(&table).unwrap().rounded, 111_987_446);
    let reject = |i: usize, f: fn(&mut Cell)| {
        let mut rows = table.rows.clone();
        f(&mut rows[i]);
        assert!(ad_products(&CanonicalTable::new(rows)).is_err());
    };
    reject(0, |r| r.stamp.filing.respondent = "other".into());
    reject(0, |r| r.stamp.instructions_snapshot.0.0[0] ^= 1);
    reject(31, |r| r.unit = Unit::MilesPerHour);
    reject(31, |r| r.amount = Amount::Blank);
    reject(31, |r| r.line = 2);
    let mut rows = table.rows;
    rows.pop();
    assert!(ad_products(&CanonicalTable::new(rows)).is_err());
    eprintln!(
        "720 refused wrong input, foreign lane, mixed filings, instruction drift, wrong unit, missing and duplicate cells"
    );
}

#[test]
fn two_year_reclass() {
    // B -> A requires two consecutive years in A. A C year followed
    // by an A year is not two years qualifying for the same band.
    assert_eq!(
        segment(199, 200).assign().unwrap(),
        included(Category::B, 5)
    );
    assert_eq!(segment(49, 201).assign().unwrap(), included(Category::B, 5));
    for (last, now, band) in [
        (200, 204, Category::A),
        (10, 49, Category::C),
        (9, 0, Category::D),
    ] {
        assert_eq!(
            segment(last, now).assign().unwrap(),
            Assignment::Included {
                primary: Some(band),
                report_f: false,
                history: History::Reclassified { as_of: 2025 }
            }
        );
    }
    eprintln!("one year or two distinct new bands retained, A/C/D entered at start of second year");
}

#[test]
fn passenger_density_excluded() {
    let mut s = segment(100, 100);
    assert_eq!(s.assign().unwrap(), included(Category::B, 5));
    s.current.passenger_service = true;
    s.current.passenger_million_gtm = Q::from_integer(1000);
    s.previous.as_mut().unwrap().traffic = AnnualTraffic {
        year: 2024,
        ..s.current
    };
    assert_eq!(
        s.assign().unwrap(),
        Assignment::Included {
            primary: Some(Category::B),
            report_f: true,
            history: History::Carried { years: 5 }
        }
    );
    s.use_kind = Use::WayOrYardSwitching;
    assert!(matches!(
        s.assign().unwrap(),
        Assignment::Included {
            primary: Some(Category::E),
            report_f: true,
            ..
        }
    ));
    s.use_kind = Use::PassengerOnly;
    assert!(s.assign().is_err());
    s.current.freight_million_gtm = Q::ZERO;
    assert!(matches!(
        s.assign().unwrap(),
        Assignment::Included {
            primary: Some(Category::F),
            report_f: true,
            ..
        }
    ));
    eprintln!(
        "F overlays B and E without binning passenger tonnage, passenger-only is separately F"
    );
}

#[test]
fn maintenance_scope() {
    let mut s = segment(65, 65);
    for c in [
        Class::Owned,
        Class::Joint,
        Class::Proprietary,
        Class::Lease,
        Class::ContingentRent,
    ] {
        s.class = c;
        s.maintained_by_respondent = true;
        assert_eq!(s.assign().unwrap(), included(Category::B, 5));
        s.maintained_by_respondent = false;
        assert_eq!(s.assign().unwrap(), Assignment::OutsideScope);
    }
    s.class = Class::JointSubtotal;
    assert!(s.assign().is_err());
    eprintln!(
        "respondent maintenance required for classes 1 through 4 including joint mileage, subtotal refused"
    );
}

#[test]
fn class5_excluded() {
    let mut s = segment(210, 210);
    s.class = Class::Trackage;
    for maintained in [true, false] {
        s.maintained_by_respondent = maintained;
        assert_eq!(s.assign().unwrap(), Assignment::OutsideScope);
    }
    eprintln!("class 5 always outside 720, including a contradictory maintenance flag");
}

#[test]
fn unknown_history_disposition() {
    let mut s = segment(200, 200);
    let missing = Assignment::Included {
        primary: None,
        report_f: false,
        history: History::UnsupportedField,
    };
    s.previous.as_mut().unwrap().traffic.year = 2023;
    assert_eq!(s.assign().unwrap(), missing);
    s.previous = None;
    assert_eq!(s.assign().unwrap(), missing);
    eprintln!("missing and gapped histories remain unsupported despite 20 million GTM/track-mile");
}

#[test]
fn track_mile_basis() {
    for (n, c) in [
        (0, Category::D),
        (9, Category::D),
        (10, Category::C),
        (49, Category::C),
        (50, Category::B),
        (100, Category::B),
        (199, Category::B),
        (200, Category::A),
    ] {
        assert_eq!(traffic(2025, n).density_band().unwrap(), c);
    }
    let mut t = traffic(2025, 100);
    t.track_miles = Q::ZERO;
    assert!(t.density_band().is_err());
    eprintln!(
        "100/10 is B despite 100/5 route density, exact boundaries 1/5/20 and zero denominator checked"
    );
}

#[test]
fn rounding_after_exact_720() {
    let term = (Q::new(1, 10).unwrap(), Q::new(1, 25).unwrap());
    let one = products([term]).unwrap();
    let both = products([term, term]).unwrap();
    assert_eq!(one.rounded, 0);
    assert_eq!(both.exact, Q::new(1, 125).unwrap());
    assert_eq!(both.rounded, 1);
    assert!(products([(Q::from_integer(i128::MAX), Q::from_integer(2))]).is_err());
    eprintln!("two 0.004 products report 0.01 once, overflow refused");
}
