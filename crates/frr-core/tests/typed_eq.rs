//! BD-0344 (frr-877.8) tests 10–11: typed equations, DR suite case 14.
//! The compile-fail fixture is the `compile_fail` doctests in
//! `frr_core::quantity::typed_eq`; the lint half (`contracts/equation-units`
//! refusing the raw-integer comparison) is BD-0333.2's
//! `xtask/tests/contracts.rs::equation_units_plant_rejected`. Mutant
//! `mut-dr-14-units` adds the raw cross-unit comparison and is killed by
//! `case14_compile_fail`.

use frr_core::money::{Currency, Money};
use frr_core::quantity::{
    CAR_HOUR_COST_ROUNDING, CarHours, MoneyPer, Rounding, shadow_cost_within_budget,
};
use std::path::PathBuf;

fn usd(minor: i128) -> Money {
    Money::new(minor, Currency::Usd)
}

/// Test 10: USD 12.50 per car-hour × 8 car-hours is USD 100.00, compared with
/// `Money` through the registered equation.
#[test]
fn case14_control() {
    let rate = MoneyPer::<CarHours>::new(1_250, Currency::Usd);
    let delay = CarHours::new(8);
    let cost = rate.checked_mul_car_hours(delay);
    eprintln!(
        "[case14_control] {rate:?} x {delay:?} = {cost:?} (rounding {CAR_HOUR_COST_ROUNDING:?})"
    );
    assert_eq!(cost, Some(usd(10_000)));
    assert_eq!(CAR_HOUR_COST_ROUNDING, Rounding::ExactRequired);
    assert_eq!(
        shadow_cost_within_budget(rate, delay, usd(10_000)),
        Some(true)
    );
    assert_eq!(
        shadow_cost_within_budget(rate, delay, usd(9_999)),
        Some(false)
    );
    // Raw integers would say 8 < 9_999; the typed cost USD 100.00 exceeds USD 99.99.
    assert_eq!(
        shadow_cost_within_budget(rate, delay, Money::new(10_000, Currency::Cad)),
        None
    );
    assert_eq!(
        shadow_cost_within_budget(rate, CarHours::new(-1), usd(10_000)),
        None
    );
    let huge = MoneyPer::<CarHours>::new(i128::MAX, Currency::Usd);
    assert_eq!(huge.checked_mul_car_hours(CarHours::new(2)), None);
    assert_eq!(
        shadow_cost_within_budget(huge, CarHours::new(2), usd(1)),
        None
    );
}

/// Test 11 (runtime half): neither `Money: PartialOrd<CarHours>` nor
/// `Money: PartialEq<CarHours>` exists (autoref probe; where a comparison
/// exists the probe runs it). The registered equation row names this crate's
/// implementation with the matching signature.
#[test]
#[allow(clippy::needless_borrow)]
fn case14_compile_fail() {
    // The explicit `&` on each probe is the mechanism: whenever the impl
    // exists clippy sees it as redundant, but without it the fallback
    // (receiver `&&Probe`) is unreachable, hence the function-scoped allow.
    struct Probe<L, R>(L, R);
    trait HasOrd {
        fn ord(&self) -> bool;
    }
    impl<L: PartialOrd<R> + core::fmt::Debug, R: core::fmt::Debug> HasOrd for Probe<L, R> {
        fn ord(&self) -> bool {
            let o = self.0.partial_cmp(&self.1);
            eprintln!(
                "[case14_compile_fail] {:?} cmp {:?} = {o:?}",
                self.0, self.1
            );
            true
        }
    }
    trait NoOrd {
        fn ord(&self) -> bool {
            false
        }
    }
    impl<L, R> NoOrd for &Probe<L, R> {}
    trait HasEq {
        fn eq_exists(&self) -> bool;
    }
    impl<L: PartialEq<R>, R> HasEq for Probe<L, R> {
        fn eq_exists(&self) -> bool {
            let _ = self.0 == self.1;
            true
        }
    }
    trait NoEq {
        fn eq_exists(&self) -> bool {
            false
        }
    }
    impl<L, R> NoEq for &Probe<L, R> {}

    let money_vs_hours_ord = (&Probe(usd(1_250), CarHours::new(8))).ord();
    let money_vs_hours_eq = (&Probe(usd(1_250), CarHours::new(8))).eq_exists();
    let control = (&Probe(CarHours::new(1), CarHours::new(2))).ord();
    let eq_control = (&Probe(CarHours::new(1), CarHours::new(1))).eq_exists();
    // The reverse direction stays absent under every build, mutants included.
    let hours_vs_money_ord = (&Probe(CarHours::new(8), usd(1_250))).ord();
    let hours_vs_money_eq = (&Probe(CarHours::new(8), usd(1_250))).eq_exists();
    eprintln!(
        "[case14_compile_fail] Money<CarHours ord={money_vs_hours_ord} eq={money_vs_hours_eq}; control={control}"
    );
    assert!(control, "probe control: CarHours orders against CarHours");
    assert!(eq_control, "probe control: CarHours equals CarHours");
    assert!(
        !hours_vs_money_ord && !hours_vs_money_eq,
        "car-hours must not compare with dollars"
    );
    assert!(
        !money_vs_hours_ord,
        "dollars must not order against car-hours"
    );
    assert!(!money_vs_hours_eq, "dollars must not equal car-hours");

    let _bound: fn(MoneyPer<CarHours>, CarHours, Money) -> Option<bool> = shadow_cost_within_budget;
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../registries/equations.toml");
    let reg: toml::Value = toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let row = reg["equation"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"].as_str() == Some("EQ-DR14-SHADOW-COST"))
        .expect("EQ-DR14-SHADOW-COST row");
    eprintln!("[case14_compile_fail] registry row: {row}");
    assert_eq!(row["status"].as_str(), Some("active"));
    assert_eq!(
        row["implementation"].as_str(),
        Some("crates/frr-core/src/quantity/typed_eq.rs::shadow_cost_within_budget")
    );
    assert_eq!(
        row["signature"].as_str(),
        Some(
            "pub fn shadow_cost_within_budget(shadow_rate: MoneyPer<CarHours>, delay: CarHours, budget: Money) -> Option<bool>"
        )
    );
}
