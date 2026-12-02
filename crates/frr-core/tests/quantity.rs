//! BD-0012.2 (and BD-0012 parent acceptance tests 2–5) through the public
//! `frr_core::quantity` API, and the kill targets of the §39.6 mutants
//! `mut-input-rounding`, `mut-cap-round-up`, `mut-leg-rounding` and
//! `mut-weakest-min` (crates/frr-harness/mutations/registry.toml).
//!
//! Every expected rational is a literal pinned by hand from the stated law
//! (km/h = mph × 25146/15625; 1 km/h = 2500/9 mm/s; 1 mph = 11176/25 mm/s;
//! short-ton-mile = 4,562,413,494,408/3,125 kg·mm), never computed by the
//! conversion code under test (BD-0012 test 6).

use std::cmp::Ordering;

use frr_core::quantity::{
    ConversionLawId, Determinism, ExactSpeed, Kg, KgMm, Mm, Rational, Rounding, SpeedUnit,
};

fn mph(num: u128, den: u128) -> ExactSpeed {
    ExactSpeed::new(num, den, SpeedUnit::Mph).unwrap()
}

fn kmh(num: u128, den: u128) -> ExactSpeed {
    ExactSpeed::new(num, den, SpeedUnit::Kmh).unwrap()
}

fn q(num: i128, den: u128) -> Rational {
    Rational::new(num, den).unwrap()
}

const LAW: ConversionLawId = ConversionLawId::from_registered(7);

/// BD-0012 test 2 (`exact_speed::eq_15kmh`): 78125/8382 mph equals 15 km/h;
/// both cross products are 1,964,531,250, and 234375/25146 constructs as
/// 78125/8382.
#[test]
fn exact_speed_eq_15kmh() {
    let threshold = mph(234_375, 25_146);
    assert_eq!(
        (threshold.numerator(), threshold.denominator().get()),
        (78_125, 8_382)
    );
    let limit = kmh(15, 1);
    assert_eq!(threshold.checked_cmp(limit), Ok(Ordering::Equal));
    assert_eq!(limit.checked_cmp(threshold), Ok(Ordering::Equal));
    assert_eq!(threshold, limit);
    eprintln!("exact_speed_eq_15kmh: 78125*25146*1 = 15*15625*8382 = 1964531250");
}

/// BD-0012 test 3 (`exact_speed::neighbours_1e5`): 15.00001 km/h is above
/// the 15 km/h threshold stated in mph, and 14.99999 km/h is below it.
#[test]
fn exact_speed_neighbours_1e5() {
    let threshold = mph(78_125, 8_382);
    let above = kmh(1_500_001, 100_000);
    let below = kmh(1_499_999, 100_000);
    // 1500001*15625*8382 = 196,453,255,968,750 > 78125*25146*100000 = 196,453,125,000,000.
    assert_eq!(above.checked_cmp(threshold), Ok(Ordering::Greater));
    assert_eq!(threshold.checked_cmp(above), Ok(Ordering::Less));
    // 1499999*15625*8382 = 196,452,994,031,250 < 196,453,125,000,000.
    assert_eq!(below.checked_cmp(threshold), Ok(Ordering::Less));
    assert_eq!(threshold.checked_cmp(below), Ok(Ordering::Greater));
    assert!(below < threshold && threshold < above);
}

/// BD-0012 test 4 (`exact_speed::mph_60_12345_controls`): 60.12345 mph
/// against same-unit and mixed-unit controls. Its exact km/h equivalent,
/// 15118642737/156250000, has a numerator above `u32::MAX`, so it exists only
/// as a widened rational, never as a narrowed `ExactSpeed`.
#[test]
fn exact_speed_mph_60_12345_controls() {
    let speed = mph(6_012_345, 100_000);
    assert_eq!(
        (speed.numerator(), speed.denominator().get()),
        (1_202_469, 20_000)
    );
    assert_eq!(speed.checked_cmp(speed), Ok(Ordering::Equal));
    assert_eq!(
        speed.checked_cmp(mph(6_012_346, 100_000)),
        Ok(Ordering::Less)
    );
    assert_eq!(
        speed.checked_cmp(mph(6_012_344, 100_000)),
        Ok(Ordering::Greater)
    );
    assert_eq!(speed.checked_cmp(kmh(9_676, 100)), Ok(Ordering::Less));
    assert_eq!(speed.checked_cmp(kmh(9_675, 100)), Ok(Ordering::Greater));
    let equivalent = speed.native_value().checked_mul(q(25_146, 15_625)).unwrap();
    assert_eq!(equivalent, q(15_118_642_737, 156_250_000));
    assert!(15_118_642_737_u128 > u128::from(u32::MAX));
    assert!(ExactSpeed::new(15_118_642_737, 156_250_000, SpeedUnit::Kmh).is_err());
    assert_eq!(speed.millimeters_per_second(), Ok(q(1_679_849_193, 62_500)));
}

/// BD-0012 test 5 / BD-0012.2 test 9 (`cap-round-up`): an executable cap
/// floors. 15 km/h = 12500/3 mm/s gives 4166 with residual 2/3; 60.12345 mph
/// = 1679849193/62500 mm/s gives 26877 with residual 36693/62500.
#[test]
fn executable_cap_floors_15kmh() {
    let cap = kmh(15, 1).executable_cap(LAW).unwrap();
    assert_eq!(cap.mm_per_second(), 4_166);
    assert_eq!(cap.rounding(), Rounding::Floor);
    assert_eq!(cap.residual().value(), q(2, 3));
    assert_eq!(cap.residual().law(), LAW);
    let cap = mph(6_012_345, 100_000).executable_cap(LAW).unwrap();
    assert_eq!(cap.mm_per_second(), 26_877);
    assert_eq!(cap.residual().value(), q(36_693, 62_500));
}

/// BD-0012.2 test 3 (`leg-rounding`): legs of 1, 2 and 3 km at 1000 kg sum
/// to the single 6 km leg in exact kg·mm, and the short-ton-miles of the
/// total equal the sum of the per-leg rationals.
#[test]
fn conservation_legs_exact_total() {
    let mass = Kg::new(1_000);
    let legs = [Mm::new(1_000_000), Mm::new(2_000_000), Mm::new(3_000_000)];
    let mut total = KgMm::ZERO;
    let mut per_leg = Rational::ZERO;
    for leg in legs {
        let leg = mass.checked_mul_mm(leg).unwrap();
        total = total.checked_add(leg).unwrap();
        per_leg = per_leg.checked_add(leg.short_ton_miles().unwrap()).unwrap();
    }
    assert_eq!(total, mass.checked_mul_mm(Mm::new(6_000_000)).unwrap());
    assert_eq!(total.get(), 6_000_000_000);
    // 6e9 × 3125 / 4,562,413,494,408, reduced.
    let exact = q(781_250_000_000, 190_100_562_267);
    assert_eq!(total.short_ton_miles(), Ok(exact));
    assert_eq!(per_leg, exact);
    // 1e9 × 3125 / 4,562,413,494,408, reduced: under one short-ton-mile.
    assert_eq!(
        mass.checked_mul_mm(Mm::new(1_000_000))
            .unwrap()
            .short_ton_miles(),
        Ok(q(390_625_000_000, 570_301_686_801))
    );
}

/// BD-0012.2 test 10: the weakest participating class is the maximum in
/// enum order (D4 weakest); a single class is itself.
#[test]
fn determinism_weakest_is_maximum() {
    use Determinism::{D0, D1, D2, D3, D4};
    assert_eq!(Determinism::weakest([D0, D4, D2]), D4);
    assert_eq!(Determinism::weakest([D0]), D0);
    assert_eq!(Determinism::weakest([D3, D1, D2]), D3);
}
