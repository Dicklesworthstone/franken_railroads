//! BD-0344 (frr-877.8) tests 1–9: `AmountResult<T>` and the §32.2 paired-
//! difference rules (PO-DET-8, DR suite case 13). Money values are USD minor
//! units. Mutant `mut-dr-13-midpoint` (test 2) is the registry row killed by
//! `case13_control` and `case13_bounded_never_point`.

use frr_core::Blake3;
use frr_core::money::{Currency, Money};
use frr_core::quantity::{
    AmountFault, AmountResult, CarHours, PairingWitness, Rational, Sign, SignQuery,
    UnresolvedReason,
};
use frr_core::refusal::RefusalCode;

type A = AmountResult<Money>;

fn usd(minor: i128) -> Money {
    Money::new(minor, Currency::Usd)
}
fn witness() -> PairingWitness {
    PairingWitness {
        scenario_set: Blake3::from_bytes([1; 32]),
        draws: Blake3::from_bytes([2; 32]),
        support: Blake3::from_bytes([3; 32]),
    }
}
fn bounded(lo: i128, hi: i128) -> A {
    A::bounded(usd(lo), usd(hi)).unwrap()
}
fn point(v: i128, b: Option<(i128, i128)>) -> A {
    A::point(usd(v), b.map(|(l, h)| (usd(l), usd(h)))).unwrap()
}
fn sub(a: &A, b: &A, paired: bool) -> A {
    let w = witness();
    let r = A::sub(a, b, paired.then_some(&w)).unwrap();
    eprintln!("[sub] {a:?} - {b:?} (paired={paired}) = {r:?}");
    r
}
/// The §32.2 worked arms: `Point{100, (90, 110)}` and `Point{95, (85, 105)}`.
fn arms() -> (A, A) {
    (point(100, Some((90, 110))), point(95, Some((85, 105))))
}

/// Test 1 (case 13 control): `Bounded{0,10} − Point{3, None}` under one witness
/// is `Bounded{−3, 7}`.
#[test]
fn case13_control() {
    let r = sub(&bounded(0, 10), &point(3, None), true);
    assert_eq!(r, bounded(-3, 7));
    assert!(
        !matches!(r, AmountResult::Point { .. }),
        "a bounded operand never yields a point"
    );
}

/// Test 2's in-target companion: no `Bounded` operand, for any `T`, paired or
/// not, under `sub` or `add`, ever yields a `Point` (no midpoint is taken).
#[test]
fn case13_bounded_never_point() {
    let w = witness();
    let money = [bounded(0, 10), point(3, None), point(3, Some((2, 4)))];
    for (i, x) in money.iter().enumerate() {
        for (j, y) in money.iter().enumerate() {
            if !matches!(x, AmountResult::Bounded { .. })
                && !matches!(y, AmountResult::Bounded { .. })
            {
                continue;
            }
            for wit in [None, Some(&w)] {
                for r in [A::sub(x, y, wit).unwrap(), A::add(x, y, wit).unwrap()] {
                    eprintln!(
                        "[never_point] money {i},{j} paired={} -> {r:?}",
                        wit.is_some()
                    );
                    assert!(
                        !matches!(r, AmountResult::Point { .. }),
                        "{x:?} op {y:?} gave {r:?}"
                    );
                }
            }
        }
    }
    let q = |n: i128| Rational::new(n, 4).unwrap();
    let rb = AmountResult::bounded(q(0), q(10)).unwrap();
    let rp = AmountResult::point(q(3), None).unwrap();
    let r = AmountResult::sub(&rb, &rp, Some(&w)).unwrap();
    eprintln!("[never_point] rational -> {r:?}");
    assert_eq!(r, AmountResult::bounded(q(-3), q(7)).unwrap());
    let hb = AmountResult::bounded(CarHours::new(0), CarHours::new(10)).unwrap();
    let hp = AmountResult::point(CarHours::new(3), None).unwrap();
    let r = AmountResult::sub(&hb, &hp, Some(&w)).unwrap();
    eprintln!("[never_point] car-hours -> {r:?}");
    assert_eq!(
        r,
        AmountResult::bounded(CarHours::new(-3), CarHours::new(7)).unwrap()
    );
}

/// Test 3: unpaired arms give `Bounded{90 − 105, 110 − 85}`.
#[test]
fn unpaired_bounded() {
    let (a, b) = arms();
    assert_eq!(sub(&a, &b, false), bounded(-15, 25));
}

/// Test 4: the same arms under one witness give `Point{5, ..}` whose bounds are
/// the paired-difference enclosure over the keyed draws.
#[test]
fn paired_point() {
    let (a, b) = arms();
    let w = witness();
    assert_eq!(
        sub(&a, &b, true),
        point(5, None),
        "paired sub has no marginal bounds"
    );
    // Per-draw paired differences 2, 5 and 7: the enclosure is [2, 7].
    let draws = [
        (usd(90), usd(88)),
        (usd(100), usd(95)),
        (usd(110), usd(103)),
    ];
    let r = A::paired_difference(&a, &b, &w, &draws).unwrap();
    eprintln!("[paired_point] {r:?}");
    assert_eq!(r, point(5, Some((2, 7))));
    let tight = [
        (usd(90), usd(85)),
        (usd(100), usd(95)),
        (usd(110), usd(105)),
    ];
    assert_eq!(
        A::paired_difference(&a, &b, &w, &tight).unwrap(),
        point(5, Some((5, 5)))
    );
    assert_eq!(
        A::paired_difference(&a, &b, &w, &[]),
        Err(AmountFault::NoPairedDraws)
    );
}

/// Test 5 plants: the unpaired `[−15, 25]` labelled as the paired result, and
/// the paired `Point` reported with marginal bounds. Both are constructible
/// values; the API never produces either.
#[test]
fn pairing_label_plants() {
    let (a, b) = arms();
    let w = witness();
    let draws = [
        (usd(90), usd(88)),
        (usd(100), usd(95)),
        (usd(110), usd(103)),
    ];
    let paired = A::paired_difference(&a, &b, &w, &draws).unwrap();
    let unpaired = sub(&a, &b, false);
    let plant_unpaired_as_paired = bounded(-15, 25);
    let plant_marginal_point = point(5, Some((-15, 25)));
    for (name, plant) in [
        ("unpaired-as-paired", plant_unpaired_as_paired),
        ("marginal-point", plant_marginal_point),
    ] {
        eprintln!("[plants] {name}: {plant:?} vs paired {paired:?}");
        assert_ne!(paired, plant, "plant {name} must not be the paired result");
    }
    assert_ne!(
        unpaired, plant_marginal_point,
        "an unpaired difference is never a point"
    );
    assert!(matches!(unpaired, AmountResult::Bounded { .. }));
    assert!(
        matches!(paired, AmountResult::Point { bounds: Some((lo, hi)), .. } if lo == usd(2) && hi == usd(7))
    );
}

/// Test 6: a sign-crossing enclosure answers `Unresolved`; one strictly on one
/// side of zero answers its sign.
#[test]
fn sign_crossing() {
    let cases = [
        (bounded(-15, 25), SignQuery::Unresolved),
        (bounded(1, 3), SignQuery::Established(Sign::Positive)),
        (bounded(-3, -1), SignQuery::Established(Sign::Negative)),
        (bounded(0, 0), SignQuery::Established(Sign::Zero)),
        (bounded(0, 3), SignQuery::Unresolved),
        (
            point(-2, Some((-3, 1))),
            SignQuery::Established(Sign::Negative),
        ),
        (
            A::unresolved(Some((usd(1), usd(3))), UnresolvedReason::OutsideSupport).unwrap(),
            SignQuery::Unresolved,
        ),
    ];
    for (amount, want) in cases {
        eprintln!("[sign] {amount:?} -> {:?}", amount.sign());
        assert_eq!(amount.sign(), want, "{amount:?}");
    }
}

/// Test 7: overflow at a bound gives `Unresolved{Overflow}`, never a wrapped value.
#[test]
fn overflow_bound() {
    let overflow = A::Unresolved {
        bounds: None,
        reason: UnresolvedReason::Overflow,
    };
    let r = sub(&bounded(i128::MIN + 1, 0), &bounded(0, 2), false);
    assert_eq!(r, overflow);
    let w = witness();
    assert_eq!(
        A::add(&bounded(0, i128::MAX), &bounded(0, 1), None).unwrap(),
        overflow
    );
    assert_eq!(
        A::sub(&point(i128::MIN, None), &point(1, None), Some(&w)).unwrap(),
        overflow
    );
    let draws = [(usd(i128::MIN), usd(1))];
    assert_eq!(
        A::paired_difference(&point(0, None), &point(0, None), &w, &draws).unwrap(),
        overflow
    );
}

/// Test 8: unpaired points without enclosures, and any `Unresolved` operand,
/// give `Unresolved` (PO-DET-8).
#[test]
fn unsupported_point_unresolved() {
    let unpaired = A::Unresolved {
        bounds: None,
        reason: UnresolvedReason::Unpaired,
    };
    assert_eq!(sub(&point(100, None), &point(95, None), false), unpaired);
    assert_eq!(
        sub(&bounded(0, 10), &point(3, None), false),
        unpaired,
        "a bare point needs the witness"
    );
    let missing = UnresolvedReason::MissingEvidence(RefusalCode::RC_608);
    let partial = A::unresolved(Some((usd(1), usd(2))), missing).unwrap();
    assert_eq!(
        sub(&partial, &bounded(0, 1), false),
        A::Unresolved {
            bounds: Some((usd(0), usd(2))),
            reason: missing
        },
        "proved partial bounds survive rule (1)"
    );
    let outside = A::unresolved(None, UnresolvedReason::OutsideSupport).unwrap();
    for (x, y) in [(&outside, &point(3, None)), (&point(3, None), &outside)] {
        assert_eq!(
            sub(x, y, true),
            A::Unresolved {
                bounds: None,
                reason: UnresolvedReason::OutsideSupport
            }
        );
    }
}

/// Test 9: inverted enclosures and out-of-enclosure points are refused, at
/// construction and when a directly built operand reaches an operation.
#[test]
fn constructor_checks() {
    assert_eq!(A::bounded(usd(5), usd(4)), Err(AmountFault::Inverted));
    assert_eq!(
        A::point(usd(11), Some((usd(0), usd(10)))),
        Err(AmountFault::OutsideEnclosure)
    );
    assert_eq!(
        A::point(usd(5), Some((usd(10), usd(0)))),
        Err(AmountFault::Inverted)
    );
    assert_eq!(
        A::unresolved(Some((usd(2), usd(1))), UnresolvedReason::Unpaired),
        Err(AmountFault::Inverted)
    );
    let cad = Money::new(1, Currency::Cad);
    assert_eq!(A::bounded(usd(0), cad), Err(AmountFault::Incommensurable));
    let raw = A::Bounded {
        lo: usd(5),
        hi: usd(4),
    };
    assert_eq!(
        A::sub(&raw, &bounded(0, 1), None),
        Err(AmountFault::Inverted)
    );
    let w = witness();
    let cad_point = A::point(cad, None).unwrap();
    assert_eq!(
        A::sub(&point(1, None), &cad_point, Some(&w)),
        Err(AmountFault::Incommensurable)
    );
    eprintln!("[constructor_checks] inverted, out-of-enclosure, mixed-currency all refused");
}
