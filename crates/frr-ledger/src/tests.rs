use super::*;
use Settlement::*;
use liquidity::FloorStatus;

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

#[test]
fn same_close_different_order_changes_the_floor_decision() {
    for (debit, credit, status, funding) in [
        (9, 11, FloorStatus::Breached, 1000),
        (11, 9, FloorStatus::Held, 0),
        (9, 9, FloorStatus::OrderUnresolved, 1000),
    ] {
        let input = scenario(vec![
            moved("a-receipt", credit, 4000),
            moved("z-payment", debit, -9000),
        ]);
        let book = project(&input, &[], 12).unwrap();
        let cash = book.liquidity(2000).unwrap();
        eprintln!(
            "debit {debit}, credit {credit}, close 5000, status {:?}",
            cash.status
        );
        assert_eq!(book.periods.last().unwrap().closing_cash_cents, 5000);
        assert_eq!(cash.status, status);
        assert_eq!(cash.payments_first.extra_opening_cents, funding);
        assert_eq!(
            cash.receipts_first.extra_opening_cents,
            if debit < credit { 1000 } else { 0 }
        );
        assert_eq!(
            cash.payments_first.first_recovery_ms,
            (debit <= credit).then_some(credit)
        );
    }
}

#[test]
fn tied_minima_match_all_twenty_four_transfer_orders() {
    // Enumerate individual prefixes independently of the grouped ledger scan.
    let amounts = [-7000, 5000, 1000, -6000];
    let mut lows = vec![];
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                if a == b || a == c || b == c {
                    continue;
                }
                let d = 6 - a - b - c;
                let (mut current, mut low) = (10_000_i64, 10_000_i64);
                for i in [a, b, c, d] {
                    current += amounts[i];
                    low = low.min(current);
                }
                lows.push(low);
            }
        }
    }
    assert_eq!(lows.len(), 24);
    let mut input = scenario(
        amounts
            .iter()
            .enumerate()
            .map(|(i, &v)| moved(&i.to_string(), 7, v))
            .collect(),
    );
    let book = project(&input, &[], 20).unwrap();
    input.settlements.reverse();
    let reversed = project(&input, &[], 20).unwrap();
    let cash = book.liquidity(1000).unwrap();
    assert_eq!(cash, reversed.liquidity(1000).unwrap());
    assert_eq!(
        cash.payments_first.minimum.cash_cents,
        i128::from(*lows.iter().min().unwrap())
    );
    assert_eq!(
        cash.receipts_first.minimum.cash_cents,
        i128::from(*lows.iter().max().unwrap())
    );
    for floor in [-3000, -2999, 1000, 3000, 3001] {
        let below = lows.iter().filter(|&&v| v < floor).count();
        let expected = match below {
            0 => FloorStatus::Held,
            24 => FloorStatus::Breached,
            _ => FloorStatus::OrderUnresolved,
        };
        eprintln!("{below}/24 orders breach floor {floor}");
        assert_eq!(book.liquidity(floor).unwrap().status, expected);
    }
}

#[test]
fn first_shortage_and_recovery_survive_a_deeper_later_dip() {
    let mut input = scenario(vec![
        moved("supplier", 3, -9000),
        moved("supplier", 3, -9000),
        moved("advance", 10, 1000),
        moved("wages", 14, -5000),
        moved("later", 24, 9000),
    ]);
    let split = project(&input, &[], 21).unwrap();
    input.close_ms.clear();
    let single = project(&input, &[], 21).unwrap();
    let cash = split.liquidity(2000).unwrap();
    assert_eq!(cash, single.liquidity(2000).unwrap());
    let bound = &cash.payments_first;
    let first = bound.first_breach.as_ref().unwrap();
    eprintln!("first breach {first:?}, worst {:?}", bound.minimum);
    assert_eq!((first.at_ms, first.cash_cents), (Some(3), 1000));
    assert_eq!(first.transfers, ["supplier"]);
    assert_eq!(bound.first_recovery_ms, Some(10));
    assert_eq!(bound.minimum.at_ms, Some(14));
    assert_eq!(bound.minimum.transfers, ["wages"]);
    assert_eq!(bound.extra_opening_cents, 5000);
    let partial = project(&input, &[], 9).unwrap();
    assert_eq!(
        partial
            .liquidity(2000)
            .unwrap()
            .payments_first
            .first_recovery_ms,
        None
    );
}

#[test]
fn opening_counts_once_and_allocations_do_not_replenish_it() {
    let no_moves = project(&scenario(vec![]), &[], 20).unwrap();
    assert_eq!(no_moves.liquidity(10000).unwrap().status, FloorStatus::Held);
    let shortage = no_moves.liquidity(10001).unwrap().payments_first;
    assert_eq!(shortage.first_breach.unwrap().at_ms, None);
    assert_eq!(shortage.extra_opening_cents, 1);
    let input = scenario(vec![
        moved("mill", 2, 3000),
        apply("a", "r", "mill", 3, 2500),
        write_off("w", "r", 5, 1000),
        correct("c", "a", "r", 6, 1000),
        moved("payroll", 7, -6000),
    ]);
    let book = project(&input, &[item("r", 5000)], 12).unwrap();
    let cash = book.liquidity(8000).unwrap();
    eprintln!("cash after allocation, write-off, reversal and payroll {cash:?}");
    assert_eq!(cash.receipts_first.minimum.cash_cents, 7000);
    assert_eq!(cash.receipts_first.extra_opening_cents, 1000);
    assert_eq!(cash.receipts_first.minimum.transfers, ["payroll"]);
}

#[test]
fn wide_intermediate_and_inconsistent_close() {
    let mut input = scenario(vec![
        moved("pay", 3, -i64::MAX),
        moved("collect", 3, i64::MAX),
    ]);
    input.opening_cash_cents = i64::MIN;
    let mut book = project(&input, &[], 10).unwrap();
    let view = serde_json::to_value(book.liquidity(0).unwrap()).unwrap();
    eprintln!("wide tie {view}");
    assert_eq!(
        view["payments_first"]["minimum"]["cash_cents"],
        "-18446744073709551615"
    );
    assert_eq!(
        view["payments_first"]["extra_opening_cents"],
        "18446744073709551615"
    );
    book.periods[0].closing_cash_cents += 1;
    assert!(
        book.liquidity(0)
            .unwrap_err()
            .contains("disagree with close")
    );
}
