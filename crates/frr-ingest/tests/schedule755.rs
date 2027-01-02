//! BD-0290.2. Independent sheet 48 oracle uses original XML addresses,
//! Fraction on original decimal lexemes, and b3sum over sorted keys.
#[path = "support/r1.rs"]
mod source;

use frr_core::{lane::LicenceLane, quantity::Rational as Q};
use frr_ingest::{
    CanonicalTable, Parser, Snapshot,
    golden::Golden,
    r1::{
        OperatingClass, R1Schedule755Interpreter, operating::Amount, schedule720 as track,
        schedule755::*,
    },
};
use source::{EXCEL, Raw, filing};

#[test]
fn stb_copy_golden_755() {
    let input = filing();
    let table = R1Schedule755Interpreter.parse(&input, &Raw(EXCEL)).unwrap();
    Golden::load(
        include_str!("../../../fixtures/ingest/SRC-US-032/1.0/schedule755.digest"),
        include_str!("../../../fixtures/ingest/SRC-US-032/1.0/schedule755_rows.jsonl"),
    )
    .unwrap()
    .check(&table)
    .unwrap();
    assert_eq!(table.rows.len(), 252);
    assert!(
        table
            .rows
            .iter()
            .all(|c| c.stamp.instructions_snapshot == input.id()
                && c.scope == Population::RespondentIncludingNonUs
                && !(90..=97).contains(&c.line))
    );
    let at = |line, column| {
        table
            .rows
            .iter()
            .find(|c| (c.line, c.column) == (line, column))
            .unwrap()
    };
    assert_eq!(at(2, 'c').amount, Amount::NotApplicable);
    assert_eq!(at(102, 'b').amount, Amount::Blank);
    assert_eq!(at(7, 'b').rule, DisplayRule::WholeMilesHalfUp);
    assert_eq!(at(104, 'b').unit, Unit::ThousandGrossTonMiles);
    assert_eq!(at(114, 'b').unit, Unit::ThousandFreightTonMiles);
    let totals = filed(&table).unwrap();
    assert_eq!(
        totals.running_train_miles,
        Amount::Number(Q::from_integer(139_287_785))
    );
    assert_eq!(
        totals.locomotive_unit_miles,
        Amount::Number(Q::from_integer(470_666_315))
    );
    assert_eq!(totals.thousand_gtm.passenger, None);
    assert_eq!(
        totals.thousand_gtm.trailing,
        Some(Q::from_integer(1_015_901_482))
    );
    assert_eq!(
        totals.thousand_gtm.nonrevenue,
        Some(Q::new(10_067_473_999_999_996, 1_000_000_000).unwrap())
    );
    assert_eq!(
        totals.line104_million_gtm.exact,
        Q::new(1_119_892_875, 1000).unwrap()
    );
    assert_eq!(totals.line104_million_gtm.rounded, 1_119_892_875);
    assert_eq!(totals.populated_million_gtm.rounded, 1_119_892_875);
    assert_eq!(
        totals.filed_minus_populated_million_gtm,
        Q::new(1, 250_000_000_000).unwrap()
    );
    eprintln!(
        "755 STB root {}, 252 cells, 90-97 absent, exact difference from cached F226 retained {totals:?}",
        table.digest.0
    );
}

#[test]
fn line104_is_filed_and_only_resolves_on_a_complete_single_table() {
    let input = filing();
    let reader = R1Schedule755Interpreter;
    assert!(reader.parse(&input, &Raw(b"different revision")).is_err());
    let mut m = input.manifest().clone();
    m.lane = LicenceLane::Private;
    assert!(reader.parse(&Snapshot::seal(m), &Raw(EXCEL)).is_err());
    let mut table = reader.parse(&input, &Raw(EXCEL)).unwrap();
    table.rows.reverse();
    assert_eq!(
        filed(&table).unwrap().line104_million_gtm.rounded,
        1_119_892_875
    );
    let change = |n, col, f: fn(&mut Cell)| {
        let mut cells = table.rows.clone();
        f(cells
            .iter_mut()
            .find(|c| (c.line, c.column) == (n, col))
            .unwrap());
        CanonicalTable::new(cells)
    };
    for bad in [
        change(104, 'b', |c| c.amount = Amount::Blank),
        change(104, 'b', |c| c.unit = Unit::ThousandFreightTonMiles),
        change(104, 'b', |c| c.line = 103),
        change(89, 'b', |c| c.line = 90),
        change(2, 'c', |c| c.amount = Amount::Blank),
        change(98, 'c', |c| c.amount = Amount::NotApplicable),
        change(117, 'b', |c| {
            c.stamp.filing.revision = frr_core::ContentHash::hash(b"other")
        }),
        change(134, 'b', |c| c.stamp.instructions_snapshot.0.0[0] ^= 1),
        change(1, 'b', |c| c.stamp.filing.respondent = "other".into()),
    ] {
        assert!(filed(&bad).is_err());
    }
    let partial = filed(&change(99, 'b', |c| c.amount = Amount::Blank)).unwrap();
    assert_eq!(partial.thousand_gtm.trailing, None);
    assert_eq!(partial.line104_million_gtm.rounded, 1_119_892_875);
    assert_ne!(
        partial.line104_million_gtm.rounded,
        partial.populated_million_gtm.rounded
    );
    table.rows[0].amount = Amount::Blank;
    assert!(filed(&table).is_err());
    table.rows.pop();
    assert!(filed(&CanonicalTable::new(table.rows)).is_err());
    eprintln!(
        "wrong lane, stale root, mixed filings, units, duplicate, missing, misplaced blocks refused. Missing component leaves filed 104 unchanged"
    );
}

fn run(miles: Q, tons: i128) -> Movement {
    Movement {
        operation: Operation::Respondent,
        train_miles: miles,
        short_tons: ByType {
            locomotive: Some(Q::from_integer(tons)),
            trailing: None,
            passenger: None,
            nonrevenue: None,
        },
    }
}

#[test]
fn rounding_after_exact_755() {
    let row = run(Q::new(1, 4).unwrap(), 1600);
    let once = movements([row]).unwrap();
    let both = movements([row, row]).unwrap();
    assert_eq!(once.million_gtm.rounded, 0);
    assert_eq!(both.million_gtm.rounded, 1);
    assert_eq!(both.million_gtm.exact, Q::new(1, 1250).unwrap());
    assert_eq!(once.train_miles.locomotive.whole_miles, 0);
    assert_eq!(both.train_miles.locomotive.exact, Q::new(1, 2).unwrap());
    assert_eq!(both.train_miles.locomotive.whole_miles, 1);
    for invalid in [
        run(Q::from_integer(i128::MAX), 2),
        run(Q::from_integer(-1), 50),
        run(Q::from_integer(1), -1),
    ] {
        assert!(movements([invalid]).is_err());
    }
    eprintln!(
        "400 + 400 GTM -> 1 thousand, 1/4 + 1/4 mile -> 1 per B. Negatives and overflow refused"
    );
}

#[test]
fn train_mile_types_distinct() {
    let mut runs = [1, 2, 4, 8].map(|n| run(Q::from_integer(n), 200));
    runs[1].short_tons.trailing = Some(Q::from_integer(1000));
    runs[2].short_tons.passenger = Some(Q::from_integer(500));
    runs[3].short_tons.nonrevenue = Some(Q::from_integer(100));
    let result = movements(runs).unwrap();
    let d = |n| Distance {
        exact: Q::from_integer(n),
        whole_miles: n,
    };
    assert_eq!(
        result.train_miles,
        ByType {
            locomotive: d(15),
            trailing: d(2),
            passenger: d(4),
            nonrevenue: d(8)
        }
    );
    assert_eq!(result.million_gtm.exact, Q::new(7800, 1_000_000).unwrap());
    runs.reverse();
    assert_eq!(movements(runs).unwrap(), result);
    eprintln!(
        "four overlapping K groups, one locomotive distance per train, exact 7800 GTM in either order"
    );
}

#[test]
fn schedule_755_trackage_rights_move() {
    let own = run(Q::from_integer(10), 200);
    let guest = Movement {
        operation: Operation::RespondentOverHostRights,
        ..run(Q::from_integer(15), 200)
    };
    let other = Movement {
        operation: Operation::OtherCarrier,
        ..guest
    };
    let before = movements([own]).unwrap();
    assert_eq!(movements([own, other]).unwrap(), before);
    let after = movements([own, guest, other]).unwrap();
    assert_eq!(before.million_gtm.rounded, 2);
    assert_eq!(after.million_gtm.rounded, 5);
    assert_eq!(after.train_miles.locomotive.whole_miles, 25);

    // Exercise 720's actual enrollment on both segments. The same
    // additional 3,000 GTM leave the maintained-track subtotal unchanged.
    let segment = |class, maintained_by_respondent, miles, gtm| {
        let current = track::AnnualTraffic {
            year: 2025,
            route_miles: Q::from_integer(miles),
            track_miles: Q::from_integer(miles),
            freight_million_gtm: Q::new(gtm, 1_000_000).unwrap(),
            passenger_million_gtm: Q::ZERO,
            passenger_service: false,
        };
        track::Segment {
            class,
            maintained_by_respondent,
            use_kind: track::Use::Freight,
            current,
            previous: Some(track::Prior {
                category: track::Category::D,
                years: 2,
                traffic: track::AnnualTraffic {
                    year: 2024,
                    ..current
                },
            }),
        }
    };
    let base = segment(OperatingClass::Owned, true, 10, 2000);
    let rights = segment(OperatingClass::Trackage, false, 15, 3000);
    assert_eq!(rights.assign().unwrap(), track::Assignment::OutsideScope);
    let enrolled = |segments: &[track::Segment]| {
        track::products(segments.iter().filter_map(|s| {
            match s.assign().unwrap() {
                track::Assignment::Included {
                    primary: Some(c), ..
                } if c.is_freight() => Some((
                    s.current.track_miles,
                    s.current
                        .freight_million_gtm
                        .checked_div(s.current.track_miles)
                        .unwrap(),
                )),
                _ => None,
            }
        }))
        .unwrap()
    };
    assert_eq!(enrolled(&[base]).exact, before.million_gtm.exact);
    assert_eq!(enrolled(&[base, rights]), enrolled(&[base]));
    eprintln!(
        "respondent over host rights adds 3000 GTM only to 755, other carrier excluded, 720 stays at 2000 GTM before rounding"
    );
}
