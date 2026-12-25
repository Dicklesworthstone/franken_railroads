//! Atomicity here means value-state atomicity before the single writer
//! persists a send. No durable-transaction result is claimed.
use frr_authz::*;
use frr_core::money::Currency;
use std::collections::BTreeMap;

const EPOCH: DelegationEpoch = DelegationEpoch(3);
fn usd(n: i128) -> Money {
    Money::new(n, Currency::Usd)
}
fn effect(n: u64) -> EffectId {
    EffectId::new_checked(n)
}
fn scope() -> RateScopeRef {
    RateScopeRef::new_checked(Digest::hash(b"quote band A"))
}
fn at(n: i64) -> UtcMillis {
    UtcMillis::new(n)
}
fn officer() -> OfficerRef {
    OfficerRef::new_checked(Digest::hash(b"director"))
}

fn ledger(rows: &[(u32, i128)], limit: Option<u32>) -> ExposureLedger {
    let rows: BTreeMap<_, _> = rows
        .iter()
        .map(|&(id, cap)| {
            let windows = limit
                .map(|n| RateWindow::new(n, 10, scope()).unwrap())
                .into_iter()
                .collect();
            (CapRowId(id), CapRow::new(usd(cap), EPOCH, windows).unwrap())
        })
        .collect();
    ExposureLedger::new(CompanyId::new(2), rows).unwrap()
}

fn rejects(
    l: &mut ExposureLedger,
    code: u16,
    f: impl FnOnce(&mut ExposureLedger) -> Result<(), RcCode>,
) {
    let before = l.clone();
    let got = f(l).unwrap_err();
    eprintln!("RC-{} must leave all rows and entries unchanged", got.raw());
    assert_eq!(got.raw(), code);
    assert_eq!(l, &before);
}

#[test]
fn ledger_transitions_checked() {
    let mut l = ledger(&[(1, 10000)], None);
    let row = CapRowId(1);
    let rows = &[row];
    l.try_reserve(effect(1), usd(6000), rows, EPOCH).unwrap();
    assert_eq!(l.row(&row).unwrap().pending(), usd(6000));
    rejects(&mut l, 309, |l| {
        l.try_reserve(effect(2), usd(5000), rows, EPOCH)
    });
    rejects(&mut l, 309, |l| {
        l.try_reserve(effect(2), usd(-1), rows, EPOCH)
    });
    rejects(&mut l, 310, |l| {
        l.try_reserve(effect(2), usd(1), rows, DelegationEpoch(2))
    });
    l.set_cap(row, usd(4000), officer(), at(100)).unwrap();
    let r = l.row(&row).unwrap();
    assert_eq!(r.cap, usd(10000));
    assert_eq!(
        r.suspended(),
        Some(IntendedCap {
            cap: usd(4000),
            decided_by: officer(),
            at: at(100)
        })
    );
    rejects(&mut l, 309, |l| {
        l.try_reserve(effect(3), usd(100), rows, EPOCH)
    });
    rejects(&mut l, 309, |l| l.try_commit(effect(1), at(110), scope()));
    l.release_pending(effect(1)).unwrap();
    let r = l.row(&row).unwrap();
    assert_eq!(
        (r.cap, r.suspended(), r.pending()),
        (usd(4000), None, usd(0))
    );
    l.try_reserve(effect(2), usd(4000), rows, EPOCH).unwrap();
    eprintln!("lower cap installed at cancellation and accepts exact boundary");
    trybuild::TestCases::new().compile_fail("tests/ui/ledger.rs");
}

#[test]
fn shared_rows_currency_and_overflow_are_atomic() {
    let mut l = ledger(&[(2, 100), (1, i128::MAX)], None);
    let a = CapRowId(1);
    let b = CapRowId(2);
    for rows in [vec![], vec![a, a], vec![a, CapRowId(8)]] {
        rejects(&mut l, 309, |l| {
            l.try_reserve(effect(1), usd(1), &rows, EPOCH)
        });
    }
    rejects(&mut l, 309, |l| {
        l.try_reserve(effect(1), Money::new(10, Currency::Cad), &[b], EPOCH)
    });
    l.try_reserve(effect(1), usd(60), &[b, a], EPOCH).unwrap();
    rejects(&mut l, 309, |l| {
        l.try_reserve(effect(2), usd(50), &[a, b], EPOCH)
    });
    rejects(&mut l, 309, |l| {
        l.try_reserve(effect(2), usd(i128::MAX), &[a], EPOCH)
    });
    rejects(&mut l, 309, |l| {
        l.try_reserve(effect(1), usd(5), &[a], EPOCH)
    });
    l.release_pending(effect(1)).unwrap();
    l.try_reserve(effect(2), usd(50), &[a, b], EPOCH).unwrap();
    for row in [a, b] {
        assert_eq!(l.row(&row).unwrap().pending(), usd(50));
    }
}

#[test]
fn indeterminate_stays_charged_until_definitive_resolution() {
    use ExposureState::*;
    let mut l = ledger(&[(1, 100)], Some(1));
    let id = CapRowId(1);
    for n in 1..=2 {
        l.try_reserve(effect(n), usd(50), &[id], EPOCH).unwrap();
    }
    l.try_commit(effect(1), at(20), scope()).unwrap();
    l.set_entry_state(effect(1), Indeterminate).unwrap();
    rejects(&mut l, 309, |l| l.release_pending(effect(1)));
    rejects(&mut l, 309, |l| l.set_entry_state(effect(1), Expired));
    rejects(&mut l, 309, |l| {
        l.close_unapplied(effect(1), &SendOutcome::Unknown)
    });
    rejects(&mut l, 309, |l| l.try_commit(effect(2), at(10019), scope()));
    rejects(&mut l, 309, |l| {
        l.try_commit(
            effect(2),
            at(10020),
            RateScopeRef::new_checked(Digest::hash(b"unregistered")),
        )
    });
    assert_eq!(l.row(&id).unwrap().committed(), usd(50));
    l.try_commit(effect(2), at(10020), scope()).unwrap();
    assert_eq!(l.row(&id).unwrap().committed(), usd(100));
    assert_eq!(l.row(&id).unwrap().rate_windows()[0].admissions().len(), 1);
    l.set_entry_state(effect(1), Released).unwrap();
    l.set_entry_state(effect(1), Settled).unwrap();
    rejects(&mut l, 309, |l| l.set_entry_state(effect(1), Settled));
    l.close_unapplied(
        effect(2),
        &SendOutcome::NotApplied {
            evidence: Digest::hash(b"no application"),
        },
    )
    .unwrap();
    assert_eq!(l.row(&id).unwrap().committed(), usd(0));
    eprintln!("one admission per logical effect, exclusive lower edge, old unknown kept charged");
}
