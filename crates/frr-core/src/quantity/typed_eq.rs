//! Typed equations for DR suite case 14 (BD-0344; plan §32.2, §39.5, r7 EX-04).
//!
//! A registered equation compiles only when its operand and result units
//! agree. Dollars and car-hours have no common comparison, so the planted
//! dollars-versus-car-hours comparison is a compile error:
//!
//! ```compile_fail,E0369
//! use frr_core::money::{Currency, Money};
//! use frr_core::quantity::CarHours;
//! let shadow_price = Money::new(1_250, Currency::Usd);
//! let delay = CarHours::new(8);
//! let _ = shadow_price < delay;
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::money::{Currency, Money};
//! use frr_core::quantity::CarHours;
//! let _ = Money::new(1_250, Currency::Usd) == CarHours::new(8);
//! ```
//!
//! Extracting raw integers (`.minor()`, `.get()`) compiles; the registered
//! equation lint (`xtask check-contracts`, rule `contracts/equation-units`,
//! BD-0333.2) refuses such a comparison across distinct unit newtypes. The
//! correctly typed control, `MoneyPer<CarHours> × CarHours → Money` compared
//! with `Money`, is [`shadow_cost_within_budget`], the implementation of the
//! registered equation `EQ-DR14-SHADOW-COST` in `registries/equations.toml`.

use super::Rounding;
use crate::money::{Currency, Money};
use core::cmp::Ordering;
use core::marker::PhantomData;
use serde::{Deserialize, Serialize};

/// Car-hours of delay, a whole count (HYPOTHESIS shape: the plan uses the
/// name without defining it). Signed so differences of car-hours stay typed.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CarHours(i128);

impl CarHours {
    pub const fn new(car_hours: i128) -> Self {
        Self(car_hours)
    }
    pub const fn get(self) -> i128 {
        self.0
    }
}

/// A money rate per unit `U`, in minor units of one currency (HYPOTHESIS
/// shape: the plan uses `MoneyPer<CarHours>` without defining it).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct MoneyPer<U> {
    minor_per_unit: i128,
    currency: Currency,
    _unit: PhantomData<fn() -> U>,
}

impl<U> MoneyPer<U> {
    pub const fn new(minor_per_unit: i128, currency: Currency) -> Self {
        Self {
            minor_per_unit,
            currency,
            _unit: PhantomData,
        }
    }
    pub const fn minor_per_unit(self) -> i128 {
        self.minor_per_unit
    }
    pub const fn currency(self) -> Currency {
        self.currency
    }
}

/// The rounding law of `MoneyPer<CarHours> × CarHours → Money`: whole minor
/// units per whole car-hour multiply exactly, so no rounding is admitted.
pub const CAR_HOUR_COST_ROUNDING: Rounding = Rounding::ExactRequired;

impl MoneyPer<CarHours> {
    /// `rate × hours` in the rate's currency under [`CAR_HOUR_COST_ROUNDING`];
    /// `None` on overflow.
    pub fn checked_mul_car_hours(self, hours: CarHours) -> Option<Money> {
        self.minor_per_unit
            .checked_mul(hours.0)
            .map(|minor| Money::new(minor, self.currency))
    }
}

/// `EQ-DR14-SHADOW-COST` (`registries/equations.toml`): whether the delay cost
/// `shadow_rate × delay` stays within `budget`. `None` when the equation's
/// domain assumptions fail: a negative delay, a rate and budget in different
/// currencies, or an overflowing product (`UnresolvedReason::Overflow` when
/// lifted into an `AmountResult<Money>`).
pub fn shadow_cost_within_budget(
    shadow_rate: MoneyPer<CarHours>,
    delay: CarHours,
    budget: Money,
) -> Option<bool> {
    if delay.0 < 0 || shadow_rate.currency != budget.currency() {
        return None;
    }
    let delay_cost: Money = shadow_rate.checked_mul_car_hours(delay)?;
    Some(delay_cost.minor().cmp(&budget.minor()) != Ordering::Greater)
}

// §39.6 planted potency mutant (BD-0344 test 11, DR suite case 14): a
// cross-unit comparison of dollars with car-hours through their raw integers.
#[cfg(feature = "mut-dr-14-units")]
impl PartialEq<CarHours> for Money {
    fn eq(&self, other: &CarHours) -> bool {
        self.partial_cmp(other) == Some(Ordering::Equal)
    }
}
#[cfg(feature = "mut-dr-14-units")]
impl PartialOrd<CarHours> for Money {
    fn partial_cmp(&self, other: &CarHours) -> Option<Ordering> {
        eprintln!(
            "MUTANT_ACTIVATED: mut-dr-14-units (raw {} minor vs {} car-hours)",
            self.minor(),
            other.0
        );
        Some(self.minor().cmp(&other.0))
    }
}
