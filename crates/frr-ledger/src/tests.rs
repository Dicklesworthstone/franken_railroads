use super::*;
use Settlement::*;

fn item(leg: &str, cents: i64) -> Recognition {
    Recognition {
        leg: leg.into(),
        party: "mill".into(),
        family: "linehaul".into(),
        at_ms: 1,
        cents,
    }
}

fn moved(id: &str, at_ms: i64, cents: i64) -> Settlement {
    CashMoved {
        transfer: id.into(),
        party: "mill".into(),
        at_ms,
        cents,
    }
}

fn apply(id: &str, leg: &str, transfer: &str, at_ms: i64, cents: i64) -> Settlement {
    CashApplied {
        id: id.into(),
        transfer: transfer.into(),
        leg: leg.into(),
        at_ms,
        cents,
    }
}

fn write_off(id: &str, leg: &str, at_ms: i64, cents: i64) -> Settlement {
    WriteOff {
        id: id.into(),
        leg: leg.into(),
        approval: "collections-2026-07".into(),
        at_ms,
        cents,
    }
}

fn correct(id: &str, reverses: &str, leg: &str, at_ms: i64, cents: i64) -> Settlement {
    Correction {
        id: id.into(),
        reverses: reverses.into(),
        leg: leg.into(),
        at_ms,
        cents,
    }
}

fn scenario(settlements: Vec<Settlement>) -> Management {
    Management {
        opening_cash_cents: 10000,
        close_ms: vec![10, 20],
        settlements,
    }
}

#[test]
fn gate_fa_7_known_answer() {
    let input: Management = serde_json::from_str(
        r#"{
        "opening_cash_cents":10000, "close_ms":[10,20],
        "settlements":[
            {"kind":"cash_moved","transfer":"p","party":"mill","at_ms":5,"cents":4000},
            {"kind":"cash_applied","id":"a","transfer":"p","leg":"l","at_ms":6,"cents":3000},
            {"kind":"cash_applied","id":"b","transfer":"p","leg":"l","at_ms":11,"cents":1000},
            {"kind":"write_off","id":"w","leg":"l","at_ms":20,"cents":2000,"approval":"policy-4"}
        ]
    }"#,
    )
    .unwrap();
    let report = project(&input, &[item("l", 6000)], 20).unwrap();
    assert_eq!(
        (report.basis, report.currency, report.authority),
        ("management", "USD", "non_authoritative")
    );
    let [a, b] = report.periods.as_slice() else {
        panic!("expected two closes")
    };
    assert!(a.scheduled_close && b.scheduled_close);
    assert_eq!(
        (
            a.receipts_cents,
            a.closing_cash_cents,
            a.open_items[0].closing_cents
        ),
        (4000, 14000, 3000)
    );
    assert_eq!(a.unapplied[0].remaining_cents, 1000);
    assert_eq!(
        (
            b.opening_cash_cents,
            b.receipts_cents,
            b.payments_cents,
            b.closing_cash_cents
        ),
        (14000, 0, 0, 14000)
    );
    let row = &b.open_items[0];
    assert_eq!(
        (
            row.opening_cents,
            row.cash_applied_cents,
            row.written_off_cents,
            row.closing_cents
        ),
        (3000, 1000, 2000, 0)
    );
    assert!(b.unapplied.is_empty());
    let before = project(&input, &[item("l", 6000)], 4).unwrap();
    let partial = &before.periods[0];
    assert!(!partial.scheduled_close);
    assert_eq!(
        partial.closing_cash_cents, 10000,
        "earned revenue is not cash"
    );
    assert!(partial.settlements.is_empty());
}

#[test]
fn project_pure() {
    let mut input = scenario(vec![
        moved("p", 1, 1100),
        apply("a", "linehaul", "p", 1, 800),
        apply("b", "fuel", "p", 1, 200),
        moved("q", 10, 100),
        apply("c", "linehaul", "q", 10, 100),
    ]);
    let mut items = vec![item("fuel", 200), item("linehaul", 900)];
    items[0].family = "surcharge".into();
    let expected = project(&input, &items, 10).unwrap();
    let period = &expected.periods[0];
    assert_eq!(period.receipts_cents, 1200);
    assert_eq!(period.unapplied[0].remaining_cents, 100);
    assert!(period.open_items.iter().all(|r| r.closing_cents == 0));
    items.reverse();
    items.extend(items.clone());
    input.settlements.reverse();
    input.settlements.extend(input.settlements.clone());
    assert_eq!(
        serde_json::to_vec(&project(&input, &items, 10).unwrap()).unwrap(),
        serde_json::to_vec(&expected).unwrap()
    );
}

#[test]
fn conflicts_rejected_only_in_visible_prefix() {
    let r = item("l", 100);
    let run = |events| project(&scenario(events), std::slice::from_ref(&r), 10);
    assert!(project(&scenario(vec![]), &[r.clone(), item("l", 101)], 10).is_err());
    assert!(run(vec![moved("p", 5, 100), moved("p", 5, 101)]).is_err());
    assert!(
        run(vec![
            moved("p", 5, 100),
            apply("a", "l", "p", 5, 40),
            write_off("a", "l", 5, 20)
        ])
        .is_err()
    );
    let later = scenario(vec![moved("p", 5, 100), moved("p", 11, 100)]);
    assert_eq!(
        project(&later, std::slice::from_ref(&r), 10),
        run(vec![moved("p", 5, 100)])
    );
    assert!(project(&later, &[r], 11).is_err());
}

#[test]
fn allocation_must_conserve_both_sides_and_match_party() {
    let mut other = item("other", 100);
    other.party = "steel".into();
    let items = [item("r", 100), item("s", 100), item("d", -100), other];
    for attempted in [
        apply("a", "other", "p", 2, 20),
        apply("a", "d", "p", 2, 20),
        apply("a", "r", "p", 1, 20),
        apply("a", "missing", "p", 2, 20),
        apply("a", "r", "p", 2, 0),
        apply("a", "r", "p", 2, -1),
        write_off("a", "d", 2, 20),
        write_off("a", "r", 2, 101),
    ] {
        assert!(
            project(
                &scenario(vec![moved("p", 2, 100), attempted.clone()]),
                &items,
                10
            )
            .is_err(),
            "accepted {attempted:?}"
        );
    }
    for (leg, transfer) in [("s", "p"), ("r", "q")] {
        let s = scenario(vec![
            moved("p", 1, 100),
            moved("q", 1, 100),
            apply("a", "r", "p", 2, 80),
            apply("b", leg, transfer, 2, 21),
        ]);
        assert!(
            project(&s, &items, 10).is_err(),
            "overspent {leg}/{transfer}"
        );
    }
}

#[test]
fn original_cash_date_kept() {
    let s = scenario(vec![
        moved("p", 1, -600),
        moved("q", 1, 600),
        apply("a", "cost", "p", 4, 600),
        correct("b", "a", "cost", 11, 300),
    ]);
    let report = project(&s, &[item("cost", -600)], 20).unwrap();
    let a = &report.periods[0];
    assert_eq!(
        (a.receipts_cents, a.payments_cents, a.closing_cash_cents),
        (600, 600, 10000)
    );
    assert_eq!(a.unapplied.len(), 1);
    let b = &report.periods[1];
    assert_eq!(
        (b.receipts_cents, b.payments_cents, b.closing_cash_cents),
        (0, 0, 10000)
    );
    assert_eq!(b.unapplied.len(), 2, "never net parties' advances together");
    assert_eq!(
        (b.unapplied[0].moved_at_ms, b.unapplied[0].remaining_cents),
        (1, -300)
    );
    assert_eq!(
        (
            b.open_items[0].cash_applied_cents,
            b.open_items[0].closing_cents
        ),
        (300, -300)
    );
}

#[test]
fn recovery_requires_bounded_correction_on_original_leg() {
    let items = [item("r", 2000), item("s", 2000)];
    let mut s = scenario(vec![
        write_off("w", "r", 1, 2000),
        moved("p", 11, 800),
        apply("a", "r", "p", 11, 800),
    ]);
    assert!(project(&s, &items, 20).is_err());
    s.settlements.push(correct("undo", "w", "r", 11, 800));
    s.settlements.extend(s.settlements.clone());
    let report = project(&s, &items, 20).unwrap();
    let b = &report.periods[1];
    assert_eq!(b.receipts_cents, 800);
    let row = &b.open_items[0];
    assert_eq!(
        (
            row.written_off_cents,
            row.cash_applied_cents,
            row.closing_cents
        ),
        (-800, 800, 0)
    );
    for invalid in [
        correct("x", "w", "s", 12, 100),
        correct("x", "w", "r", 12, 1201),
        correct("x", "w", "r", 1, 100),
        correct("x", "undo", "r", 12, 100),
    ] {
        let mut bad = s.clone();
        bad.settlements.push(invalid);
        assert!(project(&bad, &items, 20).is_err());
    }
}

#[test]
fn rollforward_identity() {
    for i in 1..=500 {
        let earned = i * 101;
        let received = (i * 37) % earned + 1;
        let applied = (i * 29) % received + 1;
        let written = (i * 11) % (earned - applied) + 1;
        let s = scenario(vec![
            moved("p", 2, received),
            apply("a", "r", "p", 3, applied),
            write_off("w", "r", 12, written),
            correct("u", "a", "r", 23, applied),
        ]);
        let report = project(&s, &[item("r", earned)], 30).unwrap();
        let mut opening = 0;
        for period in report.periods {
            let row = &period.open_items[0];
            assert_eq!(row.opening_cents, opening);
            assert_eq!(
                row.opening_cents + row.recognized_cents
                    - row.cash_applied_cents
                    - row.written_off_cents,
                row.closing_cents,
                "case {i} at {}",
                period.through_ms
            );
            assert_eq!(period.closing_cash_cents, 10000 + received);
            opening = row.closing_cents;
        }
        assert_eq!(opening, earned - written);
    }
}

#[test]
fn overflow_and_bad_calendar_fail_closed() {
    for events in [
        vec![moved("p", 1, i64::MAX)],
        vec![moved("p", 1, i64::MIN)],
        vec![moved("p", 1, i64::MAX), moved("q", 1, 1)],
    ] {
        assert!(project(&scenario(events), &[], 1).is_err());
    }
    let mut bad = scenario(vec![]);
    bad.close_ms = vec![1, 1];
    assert!(project(&bad, &[], 1).is_err());
    assert!(project(&scenario(vec![]), &[item("r", i64::MIN)], 1).is_err());
    assert!(
        serde_json::from_str::<Management>(r#"{"opening_cash_cents":0,"currency":"CAD"}"#).is_err()
    );
}
