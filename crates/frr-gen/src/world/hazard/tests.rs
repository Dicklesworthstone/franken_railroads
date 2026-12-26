//! Independent fixtures for the deterministic evaluator. Reference integer
//! values were fixed before measurement with Python Decimal.exp at both
//! 90 and 133 digits, ROUND_HALF_EVEN on the final tick only.
use super::{FixedPointRate, rate::compile_rate};

#[test]
fn exponential_enclosures() {
    let zero = FixedPointRate::new(0, 0);
    // Each row contains the signed numerator (denominator 1000), then
    // round(3e9 * f * exp(f * x)), f in {1, 1/2, 2}.
    let cases: [(i128, [u64; 3]); 7] = [
        (-4000, [54946917, 203002925, 2012776]),
        (-1000, [1103638324, 909795990, 812011699]),
        (-500, [1819591979, 1168201175, 2207276647]),
        (0, [3000000000, 1500000000, 6000000000]),
        (500, [4946163812, 1926038125, 16309690971]),
        (1000, [8154845485, 2473081906, 44334336594]),
        (4000, [163794450099, 11083584148, 17885747922250]),
    ];
    for (i, (dot, expected)) in cases.iter().enumerate() {
        for (variant, &reference) in (0u16..=2).zip(expected) {
            let rate = compile_rate(FixedPointRate::new(3, 3), *dot, 1, variant, zero).unwrap();
            assert!(
                rate.parts() == (reference, 12),
                "independent rate mismatch at case {i}/{variant}"
            );
        }
    }
    eprintln!("hazard v2 reference rates: 21 enrolled, 21 bounded matches including both extremes");
}

#[test]
fn single_rounding_and_unresolved_bounds() {
    let rate = |ticks| FixedPointRate::new(ticks, 12);
    let half = |ticks| compile_rate(rate(ticks), 0, 1000, 1, rate(0)).unwrap();
    assert!(half(1) == rate(0));
    assert!(half(3) == rate(2));
    assert!(half(5) == rate(2));
    assert!(half(7) == rate(4));
    // One unit in the standardized exponent on either side of ln(1/2).
    for (i, (dot, expected)) in [(-693148, 0), (-693147, 1)].into_iter().enumerate() {
        let q = compile_rate(rate(1), dot, 1000, 0, rate(0)).unwrap();
        assert!(q == rate(expected), "nearest rounding case {i}");
    }
    // This result is within u64 but the certified interval straddles
    // several output ticks. Guessing a midpoint would be inadmissible.
    let ambiguous = compile_rate(rate(1_000_000_000_000_000_000), 1, 1, 0, rate(0));
    assert!(ambiguous.is_err());
    for (base, dot, scale, variant, extra) in [
        (rate(1), 0, 0, 0, rate(0)),
        (rate(1), 4001, 1, 2, rate(0)),
        (rate(1), -4001, 1, 2, rate(0)),
        (rate(1), i128::MIN, 1, 2, rate(0)),
        (rate(u64::MAX), 0, 1, 2, rate(0)),
        (rate(u64::MAX), 0, 1, 3, rate(1)),
        (FixedPointRate::new(1, 13), 0, 1, 0, rate(0)),
        (rate(1), 0, 1, 4, rate(0)),
    ] {
        assert!(compile_rate(base, dot, scale, variant, extra).is_err());
    }
    eprintln!(
        "hazard v2 rounding: 6 boundaries matched, 9 out-of-domain or unresolved rates refused"
    );
}
