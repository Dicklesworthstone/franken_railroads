//! Checked, dimensioned quantities and exact reporting conversions (BD-0012.2).
//!
//! Raw movement totals stay in integer kg·mm or car·mm. Rounding belongs at a
//! named reporting boundary, and every successful report retains its residual.
//! There is deliberately no cross-unit arithmetic through `Add` or `Sub`.
//!
//! ```compile_fail,E0369
//! use frr_core::quantity::{Kg, Mm};
//! let _ = Kg::new(1) + Mm::new(1);
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::quantity::{CarMm, KgMm};
//! fn car_distance(_: CarMm) {}
//! car_distance(KgMm::new(1));
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::quantity::{Gross, KgMm, MassDistance, Payload};
//! fn payload(_: MassDistance<Payload>) {}
//! payload(MassDistance::<Gross>::from_exact(KgMm::new(1)));
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::quantity::{Kg, Mm};
//! let _ = Kg::new(1).checked_add(Mm::new(1));
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::quantity::{CarMm, Mm};
//! fn car_distance(_: CarMm) {}
//! car_distance(Mm::new(1));
//! ```
//!
//! `Kg + Mm` fails because no quantity implements `Add`; its checked form is
//! the last case. Each E0308 case has a control below that differs only in
//! the operand's or argument's type and compiles, so the case fails on that
//! type and nothing else (stable rustdoc does not check a `compile_fail`
//! error code; BD-0012.2 test 1).
//!
//! ```
//! use frr_core::quantity::Kg;
//! let _ = Kg::new(1).checked_add(Kg::new(1));
//! ```
//!
//! ```
//! use frr_core::quantity::CarMm;
//! fn car_distance(_: CarMm) {}
//! car_distance(CarMm::new(1));
//! ```
//!
//! ```
//! use frr_core::quantity::{KgMm, MassDistance, Payload};
//! fn payload(_: MassDistance<Payload>) {}
//! payload(MassDistance::<Payload>::from_exact(KgMm::new(1)));
//! ```

use crate::digest::Digest;
use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use core::num::{NonZeroU32, NonZeroU128};
use serde::{Deserialize, Serialize};

mod amount;
#[cfg(feature = "fa-money-core")]
pub mod fa_money;
mod typed_eq;
pub use amount::{
    AmountFault, AmountOpFault, AmountResult, AmountValue, PairingWitness, Sign, SignQuery,
    UnresolvedReason,
};
pub use typed_eq::{CAR_HOUR_COST_ROUNDING, CarHours, MoneyPer, shadow_cost_within_budget};

/// A failed computation never produces a successful report or conversion receipt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuantityFault {
    Overflow,
    ZeroDenominator,
    DivisionByZero,
    NegativeQuantity,
    OutOfWireRange,
    Inexact,
    ScaleOutOfRange,
    EmptyAllocation,
    NegativeWeight,
    ZeroWeightTotal,
    DuplicateTieKey,
    InconsistentReceipt,
}

impl fmt::Display for QuantityFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Overflow => "quantity arithmetic overflow",
            Self::ZeroDenominator => "a rational denominator must be positive",
            Self::DivisionByZero => "cannot divide a rational by zero",
            Self::NegativeQuantity => "a physical quantity cannot be negative",
            Self::OutOfWireRange => "quantity is outside its wire representation",
            Self::Inexact => "the conversion requires rounding but its law requires exactness",
            Self::ScaleOutOfRange => "decimal scale exceeds the i128 reporting range",
            Self::EmptyAllocation => "residual allocation needs at least one share",
            Self::NegativeWeight => "residual allocation weights must be nonnegative",
            Self::ZeroWeightTotal => "residual allocation weights must have a positive total",
            Self::DuplicateTieKey => "residual allocation tie keys must be unique",
            Self::InconsistentReceipt => {
                "conversion receipt disagrees with its value or rounding law"
            }
        })
    }
}

impl std::error::Error for QuantityFault {}

macro_rules! physical_quantity {
    ($name:ident, $delta:ident, $unit:literal) => {
        #[doc = concat!("Nonnegative ", $unit, ". Signed differences use `", stringify!($delta), "`.")]
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(u64);

        impl $name {
            pub const ZERO: Self = Self(0);

            /// Every `u64` is a representable, nonnegative quantity.
            pub const fn new(value: u64) -> Self {
                Self(value)
            }

            pub const fn get(self) -> u64 {
                self.0
            }

            pub fn try_from_signed(value: i128) -> Result<Self, QuantityFault> {
                if value < 0 {
                    return Err(QuantityFault::NegativeQuantity);
                }
                u64::try_from(value)
                    .map(Self)
                    .map_err(|_| QuantityFault::OutOfWireRange)
            }

            pub fn checked_add(self, other: Self) -> Result<Self, QuantityFault> {
                self.0.checked_add(other.0).map(Self).ok_or(QuantityFault::Overflow)
            }

            /// A difference has its own signed type; it is not a physical quantity.
            pub fn checked_sub(self, other: Self) -> Result<$delta, QuantityFault> {
                let difference = i128::from(self.0) - i128::from(other.0);
                i64::try_from(difference)
                    .map($delta)
                    .map_err(|_| QuantityFault::Overflow)
            }

            pub fn checked_add_delta(self, delta: $delta) -> Result<Self, QuantityFault> {
                if delta.0 >= 0 {
                    self.0.checked_add(delta.0.unsigned_abs()).map(Self).ok_or(QuantityFault::Overflow)
                } else {
                    self.0.checked_sub(delta.0.unsigned_abs()).map(Self).ok_or(QuantityFault::NegativeQuantity)
                }
            }
        }

        impl TryFrom<i128> for $name {
            type Error = QuantityFault;

            fn try_from(value: i128) -> Result<Self, Self::Error> {
                Self::try_from_signed(value)
            }
        }

        #[doc = concat!("Signed difference or offset in ", $unit, "; never an unsigned physical quantity.")]
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $delta(i64);

        impl $delta {
            pub const fn new(value: i64) -> Self {
                Self(value)
            }

            pub const fn get(self) -> i64 {
                self.0
            }

            pub fn checked_add(self, other: Self) -> Result<Self, QuantityFault> {
                self.0.checked_add(other.0).map(Self).ok_or(QuantityFault::Overflow)
            }

            pub fn checked_sub(self, other: Self) -> Result<Self, QuantityFault> {
                self.0.checked_sub(other.0).map(Self).ok_or(QuantityFault::Overflow)
            }

            pub fn checked_neg(self) -> Result<Self, QuantityFault> {
                self.0.checked_neg().map(Self).ok_or(QuantityFault::Overflow)
            }
        }
    };
}

physical_quantity!(Kg, KgDelta, "kilograms");
physical_quantity!(Mm, MmDelta, "millimeters");
physical_quantity!(DurationMs, DurationMsDelta, "milliseconds");

/// An exact rational. Constructors and arithmetic reduce it and canonicalize zero.
///
/// The plan's public fields also permit a non-reduced value to be assembled by a
/// caller. Equality, hashing, arithmetic and serialization normalize such values;
/// noncanonical spelling can therefore never change a comparison or wire digest.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(from = "RationalWire", into = "RationalWire")]
pub struct Rational {
    pub num: i128,
    pub den: NonZeroU128,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RationalWire {
    num: i128,
    den: NonZeroU128,
}

impl From<RationalWire> for Rational {
    fn from(value: RationalWire) -> Self {
        Self {
            num: value.num,
            den: value.den,
        }
        .canonical()
    }
}

impl From<Rational> for RationalWire {
    fn from(value: Rational) -> Self {
        let value = value.canonical();
        Self {
            num: value.num,
            den: value.den,
        }
    }
}

impl Rational {
    pub const ZERO: Self = Self {
        num: 0,
        den: NonZeroU128::MIN,
    };
    pub const ONE: Self = Self {
        num: 1,
        den: NonZeroU128::MIN,
    };

    pub fn new(num: i128, den: u128) -> Result<Self, QuantityFault> {
        let den = NonZeroU128::new(den).ok_or(QuantityFault::ZeroDenominator)?;
        Ok(Self { num, den }.canonical())
    }

    pub const fn from_integer(value: i128) -> Self {
        Self {
            num: value,
            den: NonZeroU128::MIN,
        }
    }

    pub fn canonical(self) -> Self {
        if self.num == 0 {
            return Self::ZERO;
        }
        let divisor = gcd(self.num.unsigned_abs(), self.den.get());
        let magnitude = self.num.unsigned_abs() / divisor;
        // Reduction cannot increase the original representable magnitude. The
        // sole magnitude above i128::MAX is the retained negative i128::MIN.
        let num = if self.num < 0 {
            if magnitude == (1_u128 << 127) {
                i128::MIN
            } else {
                -(magnitude as i128)
            }
        } else {
            magnitude as i128
        };
        Self {
            num,
            den: NonZeroU128::new(self.den.get() / divisor)
                .expect("a positive denominator divided by its gcd stays positive"),
        }
    }

    pub fn checked_add(self, other: Self) -> Result<Self, QuantityFault> {
        self.add_signed(other, false)
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, QuantityFault> {
        self.add_signed(other, true)
    }

    fn add_signed(self, other: Self, subtract: bool) -> Result<Self, QuantityFault> {
        let a = self.canonical();
        let b = other.canonical();
        let common = gcd(a.den.get(), b.den.get());
        let left = Wide::product(a.num.unsigned_abs(), b.den.get() / common);
        let right = Wide::product(b.num.unsigned_abs(), a.den.get() / common);
        let left_negative = a.num < 0;
        let right_negative = (b.num < 0) ^ subtract;
        let (numerator, negative) = if left_negative == right_negative {
            (
                left.checked_add(right).ok_or(QuantityFault::Overflow)?,
                left_negative,
            )
        } else if left >= right {
            (left.subtract(right), left_negative)
        } else {
            (right.subtract(left), right_negative)
        };
        if numerator == Wide::ZERO {
            return Ok(Self::ZERO);
        }

        // For reduced inputs, the only remaining common factors are factors of
        // gcd(a.den, b.den). Reduce before narrowing either the numerator or the
        // denominator. Wide intermediates allow representable cancellations such
        // as MAX/2 - MAX/3, whose individual cross-products exceed u128.
        let factor = gcd(numerator.div_rem(common).1, common);
        let magnitude = numerator
            .div_rem(factor)
            .0
            .to_u128()
            .ok_or(QuantityFault::Overflow)?;
        let num = signed_magnitude(magnitude, negative)?;
        let den = (a.den.get() / factor)
            .checked_mul(b.den.get() / common)
            .ok_or(QuantityFault::Overflow)?;
        Self::new(num, den)
    }

    pub fn checked_mul(self, other: Self) -> Result<Self, QuantityFault> {
        let a = self.canonical();
        let b = other.canonical();
        if a.num == 0 || b.num == 0 {
            return Ok(Self::ZERO);
        }
        let cancel_left = gcd(a.num.unsigned_abs(), b.den.get());
        let cancel_right = gcd(b.num.unsigned_abs(), a.den.get());
        let magnitude = (a.num.unsigned_abs() / cancel_left)
            .checked_mul(b.num.unsigned_abs() / cancel_right)
            .ok_or(QuantityFault::Overflow)?;
        let den = (a.den.get() / cancel_right)
            .checked_mul(b.den.get() / cancel_left)
            .ok_or(QuantityFault::Overflow)?;
        Self::new(signed_magnitude(magnitude, (a.num < 0) ^ (b.num < 0))?, den)
    }

    pub fn checked_div(self, other: Self) -> Result<Self, QuantityFault> {
        let a = self.canonical();
        let b = other.canonical();
        if b.num == 0 {
            return Err(QuantityFault::DivisionByZero);
        }
        if a.num == 0 {
            return Ok(Self::ZERO);
        }
        let cancel_num = gcd(a.num.unsigned_abs(), b.num.unsigned_abs());
        let cancel_den = gcd(a.den.get(), b.den.get());
        let magnitude = (a.num.unsigned_abs() / cancel_num)
            .checked_mul(b.den.get() / cancel_den)
            .ok_or(QuantityFault::Overflow)?;
        let den = (a.den.get() / cancel_den)
            .checked_mul(b.num.unsigned_abs() / cancel_num)
            .ok_or(QuantityFault::Overflow)?;
        Self::new(signed_magnitude(magnitude, (a.num < 0) ^ (b.num < 0))?, den)
    }

    pub fn checked_neg(self) -> Result<Self, QuantityFault> {
        let value = self.canonical();
        Ok(Self {
            num: value.num.checked_neg().ok_or(QuantityFault::Overflow)?,
            den: value.den,
        })
    }

    /// Exact even when multiplying the denominators would exceed u128.
    pub fn checked_cmp(self, other: Self) -> Result<Ordering, QuantityFault> {
        Ok(self.cmp(&other))
    }

    /// Round to an integer and retain `self - integer` in the original unit.
    pub fn rounded(self, rounding: Rounding) -> Result<(i128, Self), QuantityFault> {
        let value = self.canonical();
        let magnitude = value.num.unsigned_abs();
        let den = value.den.get();
        let quotient = magnitude / den;
        let remainder = magnitude % den;
        let increment = match rounding {
            Rounding::ExactRequired if remainder != 0 => return Err(QuantityFault::Inexact),
            Rounding::ExactRequired | Rounding::TowardZero => false,
            Rounding::Floor => value.num < 0 && remainder != 0,
            Rounding::Ceiling => value.num > 0 && remainder != 0,
            Rounding::HalfEven => match remainder.cmp(&(den - remainder)) {
                Ordering::Greater => true,
                Ordering::Equal => !quotient.is_multiple_of(2),
                Ordering::Less => false,
            },
        };
        let rounded_magnitude = quotient
            .checked_add(u128::from(increment))
            .ok_or(QuantityFault::Overflow)?;
        let integer = signed_magnitude(rounded_magnitude, value.num < 0)?;
        let residual = value.checked_sub(Self::from_integer(integer))?;
        Ok((integer, residual))
    }

    /// Report this exact value in an already selected measurement unit.
    ///
    /// The residual is in `unit`, before decimal scaling:
    /// `self = scaled_integer / 10^decimal_places + residual`.
    pub fn report(
        self,
        unit: ReportUnit,
        scale: ReportScale,
        source_total: Digest,
    ) -> Result<ReportedQuantity, QuantityFault> {
        let factor = Self::from_integer(scale.factor());
        let (scaled_integer, scaled_residual) =
            self.checked_mul(factor)?.rounded(scale.rounding)?;
        let residual = scaled_residual.checked_div(factor)?;
        Ok(ReportedQuantity {
            scaled_integer,
            unit,
            scale,
            source_total,
            residual: RationalReceipt::new(residual, scale.law),
        })
    }
}

impl PartialEq for Rational {
    fn eq(&self, other: &Self) -> bool {
        let a = self.canonical();
        let b = other.canonical();
        a.num == b.num && a.den == b.den
    }
}

impl Eq for Rational {}

impl Hash for Rational {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let value = self.canonical();
        value.num.hash(state);
        value.den.hash(state);
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.num < 0, other.num < 0) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (left_negative, _) => {
                let order = compare_unsigned_fractions(
                    self.num.unsigned_abs(),
                    self.den.get(),
                    other.num.unsigned_abs(),
                    other.den.get(),
                );
                if left_negative {
                    order.reverse()
                } else {
                    order
                }
            }
        }
    }
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn signed_magnitude(value: u128, negative: bool) -> Result<i128, QuantityFault> {
    if negative && value == (1_u128 << 127) {
        return Ok(i128::MIN);
    }
    let value = i128::try_from(value).map_err(|_| QuantityFault::Overflow)?;
    Ok(if negative { -value } else { value })
}

// Continued fractions compare full-width rationals without an overflowing
// cross-product. Inverting the remaining proper fractions reverses the order.
fn compare_unsigned_fractions(mut an: u128, mut ad: u128, mut bn: u128, mut bd: u128) -> Ordering {
    let mut reversed = false;
    loop {
        let order = (an / ad).cmp(&(bn / bd));
        if order != Ordering::Equal {
            return if reversed { order.reverse() } else { order };
        }
        let ar = an % ad;
        let br = bn % bd;
        let order = match (ar == 0, br == 0) {
            (true, true) => return Ordering::Equal,
            (true, false) => Some(Ordering::Less),
            (false, true) => Some(Ordering::Greater),
            (false, false) => None,
        };
        if let Some(order) = order {
            return if reversed { order.reverse() } else { order };
        }
        (an, ad, bn, bd) = (ad, ar, bd, br);
        reversed = !reversed;
    }
}

// Two-word integer used only for rational addition's temporary cross-products.
// The public numerator and denominator remain the required i128/u128 wire types.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) struct Wide {
    hi: u128,
    lo: u128,
}

impl Wide {
    const ZERO: Self = Self { hi: 0, lo: 0 };

    pub(crate) fn product(a: u128, b: u128) -> Self {
        let mask = u128::from(u64::MAX);
        let (a0, a1, b0, b1) = (a & mask, a >> 64, b & mask, b >> 64);
        let (p00, p01, p10, p11) = (a0 * b0, a0 * b1, a1 * b0, a1 * b1);
        let (lo, carry1) = p00.overflowing_add(p01 << 64);
        let (lo, carry2) = lo.overflowing_add(p10 << 64);
        // Each carry is explicitly retained in the high word. The full product
        // of two u128 values always fits this 256-bit representation.
        let hi = p11 + (p01 >> 64) + (p10 >> 64) + u128::from(carry1) + u128::from(carry2);
        Self { hi, lo }
    }

    fn checked_add(self, other: Self) -> Option<Self> {
        let (lo, carry) = self.lo.overflowing_add(other.lo);
        let hi = self
            .hi
            .checked_add(other.hi)?
            .checked_add(u128::from(carry))?;
        Some(Self { hi, lo })
    }

    fn subtract(self, other: Self) -> Self {
        debug_assert!(self >= other);
        let (lo, borrow) = self.lo.overflowing_sub(other.lo);
        Self {
            hi: self.hi - other.hi - u128::from(borrow),
            lo,
        }
    }

    pub(crate) fn to_u128(self) -> Option<u128> {
        if self.hi == 0 { Some(self.lo) } else { None }
    }

    pub(crate) fn div_rem(self, divisor: u128) -> (Self, u128) {
        debug_assert_ne!(divisor, 0);
        if self.hi == 0 {
            return (
                Self {
                    hi: 0,
                    lo: self.lo / divisor,
                },
                self.lo % divisor,
            );
        }
        let mut quotient = Self::ZERO;
        let mut remainder = 0_u128;
        for bit_index in (0..256).rev() {
            let bit = if bit_index >= 128 {
                (self.hi >> (bit_index - 128)) & 1
            } else {
                (self.lo >> bit_index) & 1
            };
            let carry = remainder >> 127 != 0;
            let low_word = (remainder << 1) | bit;
            if carry || low_word >= divisor {
                // Before the shift remainder < divisor, so at most one
                // subtraction is needed. With carry, wrapping_sub consumes that
                // explicit high bit; the actual new remainder still fits u128.
                remainder = low_word.wrapping_sub(divisor);
                if bit_index >= 128 {
                    quotient.hi |= 1_u128 << (bit_index - 128);
                } else {
                    quotient.lo |= 1_u128 << bit_index;
                }
            } else {
                remainder = low_word;
            }
        }
        (quotient, remainder)
    }
}

macro_rules! exact_accumulator {
    ($name:ident, $description:literal) => {
        #[doc = $description]
        #[derive(
            Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(i128);

        impl $name {
            pub const ZERO: Self = Self(0);

            /// Signed totals permit explicit corrections without unsigned wrap.
            pub const fn new(value: i128) -> Self {
                Self(value)
            }

            pub const fn get(self) -> i128 {
                self.0
            }

            pub fn checked_add(self, other: Self) -> Result<Self, QuantityFault> {
                self.0
                    .checked_add(other.0)
                    .map(Self)
                    .ok_or(QuantityFault::Overflow)
            }

            pub fn checked_sub(self, other: Self) -> Result<Self, QuantityFault> {
                self.0
                    .checked_sub(other.0)
                    .map(Self)
                    .ok_or(QuantityFault::Overflow)
            }

            pub fn checked_mul_integer(self, factor: i128) -> Result<Self, QuantityFault> {
                self.0
                    .checked_mul(factor)
                    .map(Self)
                    .ok_or(QuantityFault::Overflow)
            }
        }
    };
}

exact_accumulator!(KgMm, "Exact signed mass-distance accumulator in kg·mm.");
exact_accumulator!(CarMm, "Exact signed car-distance accumulator in car·mm.");

impl Kg {
    pub fn checked_mul_mm(self, distance: Mm) -> Result<KgMm, QuantityFault> {
        KgMm::from_movement(self, distance)
    }

    pub fn tonnes(self) -> Result<Rational, QuantityFault> {
        Rational::new(i128::from(self.0), 1_000)
    }
}

impl KgMm {
    pub fn from_movement(mass: Kg, distance: Mm) -> Result<Self, QuantityFault> {
        i128::from(mass.0)
            .checked_mul(i128::from(distance.0))
            .map(Self)
            .ok_or(QuantityFault::Overflow)
    }

    /// kg·mm / (907.18474 kg/short ton × 1,609,344 mm/mile).
    pub fn short_ton_miles(self) -> Result<Rational, QuantityFault> {
        let exact =
            Rational::from_integer(self.0).checked_mul(Rational::new(3_125, 4_562_413_494_408)?)?;
        #[cfg(feature = "mut-leg-rounding")]
        let exact = {
            // §39.6 planted potency mutant `mut-leg-rounding` (BD-0012.2 test
            // 3): round each converted leg to whole short-ton-miles.
            let (whole, _) = exact.rounded(Rounding::TowardZero)?;
            eprintln!(
                "MUTANT_ACTIVATED: mut-leg-rounding ({} kg·mm -> {whole})",
                self.0
            );
            Rational::from_integer(whole)
        };
        Ok(exact)
    }

    pub fn tonne_kilometers(self) -> Result<Rational, QuantityFault> {
        #[cfg(feature = "mut-qty-unit-substitution")]
        {
            // §39.6 planted potency mutant `mut-qty-unit-substitution` (BD-0016 case 2):
            // substitute statute mile (1,609,344 mm) for kilometer (1,000,000 mm).
            eprintln!(
                "MUTANT_ACTIVATED: mut-qty-unit-substitution ({} kg·mm divided by 1,609,344,000 instead of 1,000,000,000)",
                self.0
            );
            Rational::new(self.0, 1_609_344_000)
        }
        #[cfg(not(feature = "mut-qty-unit-substitution"))]
        Rational::new(self.0, 1_000_000_000)
    }
}

impl CarMm {
    pub fn from_movement(cars: u64, distance: Mm) -> Result<Self, QuantityFault> {
        i128::from(cars)
            .checked_mul(i128::from(distance.0))
            .map(Self)
            .ok_or(QuantityFault::Overflow)
    }

    pub fn car_miles(self) -> Result<Rational, QuantityFault> {
        Rational::new(self.0, 1_609_344)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Gross;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Payload;

/// The basis is a type parameter: gross and payload totals cannot be interchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(transparent, bound(serialize = "", deserialize = ""))]
pub struct MassDistance<B> {
    exact: KgMm,
    #[serde(skip)]
    basis: PhantomData<B>,
}

impl<B> MassDistance<B> {
    pub const fn from_exact(exact: KgMm) -> Self {
        Self {
            exact,
            basis: PhantomData,
        }
    }

    pub fn from_movement(mass: Kg, distance: Mm) -> Result<Self, QuantityFault> {
        Ok(Self::from_exact(KgMm::from_movement(mass, distance)?))
    }

    pub const fn exact(&self) -> KgMm {
        self.exact
    }

    pub fn checked_add(self, other: Self) -> Result<Self, QuantityFault> {
        Ok(Self::from_exact(self.exact.checked_add(other.exact)?))
    }

    pub fn short_ton_miles(&self) -> Result<Rational, QuantityFault> {
        self.exact.short_ton_miles()
    }

    pub fn tonne_kilometers(&self) -> Result<Rational, QuantityFault> {
        self.exact.tonne_kilometers()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Rounding {
    ExactRequired,
    HalfEven,
    TowardZero,
    Floor,
    Ceiling,
}

/// A law-table index. The caller binds its registry/table digest at admission.
/// The u32 representation is the BD-0012.2 design choice, not a populated registry.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ConversionLawId(u32);

impl ConversionLawId {
    pub const fn from_registered(index: u32) -> Self {
        Self(index)
    }
    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MeasureUnitId(u16);

impl MeasureUnitId {
    pub const fn from_registered(index: u16) -> Self {
        Self(index)
    }
    pub const fn get(self) -> u16 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReportUnit(MeasureUnitId);

impl ReportUnit {
    pub const fn new(unit: MeasureUnitId) -> Self {
        Self(unit)
    }
    pub const fn id(self) -> MeasureUnitId {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "ReportScaleWire")]
pub struct ReportScale {
    decimal_places: u8,
    rounding: Rounding,
    law: ConversionLawId,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReportScaleWire {
    decimal_places: u8,
    rounding: Rounding,
    law: ConversionLawId,
}

impl TryFrom<ReportScaleWire> for ReportScale {
    type Error = QuantityFault;
    fn try_from(value: ReportScaleWire) -> Result<Self, Self::Error> {
        Self::new(value.decimal_places, value.rounding, value.law)
    }
}

impl ReportScale {
    pub fn new(
        decimal_places: u8,
        rounding: Rounding,
        law: ConversionLawId,
    ) -> Result<Self, QuantityFault> {
        if decimal_places > 38 {
            return Err(QuantityFault::ScaleOutOfRange);
        }
        Ok(Self {
            decimal_places,
            rounding,
            law,
        })
    }

    pub const fn decimal_places(self) -> u8 {
        self.decimal_places
    }
    pub const fn rounding(self) -> Rounding {
        self.rounding
    }
    pub const fn law(self) -> ConversionLawId {
        self.law
    }

    fn factor(self) -> i128 {
        // Construction and deserialization enforce decimal_places <= 38.
        10_i128.pow(u32::from(self.decimal_places))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(from = "RationalReceiptWire")]
pub struct RationalReceipt {
    numerator: i128,
    denominator: NonZeroU128,
    law: ConversionLawId,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RationalReceiptWire {
    numerator: i128,
    denominator: NonZeroU128,
    law: ConversionLawId,
}

impl From<RationalReceiptWire> for RationalReceipt {
    fn from(value: RationalReceiptWire) -> Self {
        Self::new(
            Rational {
                num: value.numerator,
                den: value.denominator,
            },
            value.law,
        )
    }
}

impl RationalReceipt {
    pub fn new(value: Rational, law: ConversionLawId) -> Self {
        let value = value.canonical();
        Self {
            numerator: value.num,
            denominator: value.den,
            law,
        }
    }

    pub const fn value(self) -> Rational {
        Rational {
            num: self.numerator,
            den: self.denominator,
        }
    }
    pub const fn law(self) -> ConversionLawId {
        self.law
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "ReportedQuantityWire")]
pub struct ReportedQuantity {
    scaled_integer: i128,
    unit: ReportUnit,
    scale: ReportScale,
    source_total: Digest,
    residual: RationalReceipt,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReportedQuantityWire {
    scaled_integer: i128,
    unit: ReportUnit,
    scale: ReportScale,
    source_total: Digest,
    residual: RationalReceipt,
}

impl TryFrom<ReportedQuantityWire> for ReportedQuantity {
    type Error = QuantityFault;

    fn try_from(value: ReportedQuantityWire) -> Result<Self, Self::Error> {
        if value.scale.law != value.residual.law {
            return Err(QuantityFault::InconsistentReceipt);
        }
        let exact = Rational::new(value.scaled_integer, value.scale.factor() as u128)?
            .checked_add(value.residual.value())?;
        let checked = exact.report(value.unit, value.scale, value.source_total)?;
        if checked.scaled_integer != value.scaled_integer || checked.residual != value.residual {
            return Err(QuantityFault::InconsistentReceipt);
        }
        Ok(checked)
    }
}

impl ReportedQuantity {
    pub const fn scaled_integer(self) -> i128 {
        self.scaled_integer
    }
    pub const fn unit(self) -> ReportUnit {
        self.unit
    }
    pub const fn scale(self) -> ReportScale {
        self.scale
    }
    pub const fn source_total(self) -> Digest {
        self.source_total
    }
    pub const fn residual(self) -> RationalReceipt {
        self.residual
    }

    pub fn exact_value(self) -> Result<Rational, QuantityFault> {
        Rational::new(self.scaled_integer, self.scale.factor() as u128)?
            .checked_add(self.residual.value())
    }
}

/// The allocation law and stable keys are retained beside every share's residual.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ResidualAllocation<K> {
    pub total: i128,
    pub law: ConversionLawId,
    pub shares: Vec<ResidualShare<K>>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ResidualShare<K> {
    pub key: K,
    pub scaled_integer: i128,
    pub residual: RationalReceipt,
}

/// Allocate a rounded integer control total with largest remainders.
///
/// Weights are exact, nonnegative and need not sum to one. Ties use ascending
/// unique keys; output is also key-sorted, independent of input order. Negative
/// totals use the same recipients with the opposite signs. The caller registers
/// this allocation rule under `law` rather than hiding rounding inside a ledger.
pub fn allocate_residual<K: Ord + Clone>(
    total: i128,
    weights: &[(K, Rational)],
    law: ConversionLawId,
) -> Result<ResidualAllocation<K>, QuantityFault> {
    if weights.is_empty() {
        return Err(QuantityFault::EmptyAllocation);
    }
    let mut ordered: Vec<_> = weights.iter().collect();
    ordered.sort_by(|a, b| a.0.cmp(&b.0));
    if ordered.windows(2).any(|pair| pair[0].0 == pair[1].0) {
        return Err(QuantityFault::DuplicateTieKey);
    }
    let mut weight_total = Rational::ZERO;
    for (_, weight) in &ordered {
        if weight.num < 0 {
            return Err(QuantityFault::NegativeWeight);
        }
        weight_total = weight_total.checked_add(*weight)?;
    }
    if weight_total.num == 0 {
        return Err(QuantityFault::ZeroWeightTotal);
    }

    let mut parts = Vec::with_capacity(ordered.len());
    let mut truncated_total = 0_i128;
    for (key, weight) in ordered {
        let ideal = Rational::from_integer(total).checked_mul(weight.checked_div(weight_total)?)?;
        let (integer, residual) = ideal.rounded(Rounding::TowardZero)?;
        truncated_total = truncated_total
            .checked_add(integer)
            .ok_or(QuantityFault::Overflow)?;
        parts.push((key.clone(), integer, ideal, residual));
    }
    let remaining = total
        .checked_sub(truncated_total)
        .ok_or(QuantityFault::Overflow)?;
    let count = usize::try_from(remaining.unsigned_abs()).map_err(|_| QuantityFault::Overflow)?;
    let mut ranked: Vec<_> = (0..parts.len()).collect();
    ranked.sort_by(|&a, &b| {
        compare_unsigned_fractions(
            parts[b].3.num.unsigned_abs(),
            parts[b].3.den.get(),
            parts[a].3.num.unsigned_abs(),
            parts[a].3.den.get(),
        )
        .then_with(|| parts[a].0.cmp(&parts[b].0))
    });
    // With exact normalized weights the remaining magnitude is less than the
    // number of shares. Keep the bound checked even if this implementation changes.
    if count > ranked.len() {
        return Err(QuantityFault::Overflow);
    }
    let increment = remaining.signum();
    for &index in ranked.iter().take(count) {
        parts[index].1 = parts[index]
            .1
            .checked_add(increment)
            .ok_or(QuantityFault::Overflow)?;
    }
    let shares = parts
        .into_iter()
        .map(|(key, integer, ideal, _)| {
            Ok(ResidualShare {
                key,
                scaled_integer: integer,
                residual: RationalReceipt::new(
                    ideal.checked_sub(Rational::from_integer(integer))?,
                    law,
                ),
            })
        })
        .collect::<Result<_, QuantityFault>>()?;
    Ok(ResidualAllocation { total, law, shares })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum SpeedUnit {
    Mph,
    Kmh,
}

/// A native instrument value. Its wire form preserves the stated unit; equality,
/// ordering and hashing compare the physical value through the exact unit law.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(try_from = "ExactSpeedWire")]
pub struct ExactSpeed {
    numerator: u32,
    denominator: NonZeroU32,
    unit: SpeedUnit,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExactSpeedWire {
    numerator: u32,
    denominator: NonZeroU32,
    unit: SpeedUnit,
}

impl TryFrom<ExactSpeedWire> for ExactSpeed {
    type Error = QuantityFault;
    fn try_from(value: ExactSpeedWire) -> Result<Self, Self::Error> {
        Self::new(
            u128::from(value.numerator),
            u128::from(value.denominator.get()),
            value.unit,
        )
    }
}

impl ExactSpeed {
    pub fn new(numerator: u128, denominator: u128, unit: SpeedUnit) -> Result<Self, QuantityFault> {
        if denominator == 0 {
            return Err(QuantityFault::ZeroDenominator);
        }
        let factor = gcd(numerator, denominator);
        let numerator =
            u32::try_from(numerator / factor).map_err(|_| QuantityFault::OutOfWireRange)?;
        let denominator =
            u32::try_from(denominator / factor).map_err(|_| QuantityFault::OutOfWireRange)?;
        Ok(Self {
            numerator,
            denominator: NonZeroU32::new(denominator).expect("reduced denominator stays positive"),
            unit,
        })
    }

    pub const fn numerator(self) -> u32 {
        self.numerator
    }
    pub const fn denominator(self) -> NonZeroU32 {
        self.denominator
    }
    pub const fn unit(self) -> SpeedUnit {
        self.unit
    }

    pub fn native_value(self) -> Rational {
        Rational {
            num: i128::from(self.numerator),
            den: NonZeroU128::new(u128::from(self.denominator.get()))
                .expect("native denominator is positive"),
        }
    }

    /// Exact native-unit comparison. No float or converted `ExactSpeed` exists.
    pub fn checked_cmp(self, other: Self) -> Result<Ordering, QuantityFault> {
        #[cfg(not(feature = "mut-input-rounding"))]
        let this = self;
        #[cfg(feature = "mut-input-rounding")]
        let (this, other) = {
            // §39.6 planted potency mutant `mut-input-rounding` (BD-0012.2
            // test 9): round each input to hundredths of its stated unit
            // before comparing.
            let hundredths = |s: Self| -> Result<Self, QuantityFault> {
                let (n, _) = s
                    .native_value()
                    .checked_mul(Rational::from_integer(100))?
                    .rounded(Rounding::HalfEven)?;
                Self::new(
                    u128::try_from(n).map_err(|_| QuantityFault::OutOfWireRange)?,
                    100,
                    s.unit,
                )
            };
            eprintln!("MUTANT_ACTIVATED: mut-input-rounding ({self:?} vs {other:?})");
            (hundredths(self)?, hundredths(other)?)
        };
        let (left_factor, right_factor): (u128, u128) = match (this.unit, other.unit) {
            (SpeedUnit::Mph, SpeedUnit::Kmh) => (25_146, 15_625),
            (SpeedUnit::Kmh, SpeedUnit::Mph) => (15_625, 25_146),
            _ => (1, 1),
        };
        let left = u128::from(this.numerator)
            .checked_mul(left_factor)
            .and_then(|n| n.checked_mul(u128::from(other.denominator.get())))
            .ok_or(QuantityFault::Overflow)?;
        let right = u128::from(other.numerator)
            .checked_mul(right_factor)
            .and_then(|n| n.checked_mul(u128::from(this.denominator.get())))
            .ok_or(QuantityFault::Overflow)?;
        Ok(left.cmp(&right))
    }

    pub fn millimeters_per_second(self) -> Result<Rational, QuantityFault> {
        let factor = match self.unit {
            SpeedUnit::Mph => Rational::new(11_176, 25)?,
            SpeedUnit::Kmh => Rational::new(2_500, 9)?,
        };
        self.native_value().checked_mul(factor)
    }

    /// Quantization for a caller's reporting law. Executable ceilings must use
    /// `executable_cap`, which fixes the safe rounding direction.
    pub fn quantize_mm_per_second(
        self,
        law: ConversionLawId,
        rounding: Rounding,
    ) -> Result<SpeedQuantization, QuantityFault> {
        let (integer, residual) = self.millimeters_per_second()?.rounded(rounding)?;
        let mm_per_second = u32::try_from(integer).map_err(|_| QuantityFault::OutOfWireRange)?;
        Ok(SpeedQuantization {
            native: self,
            mm_per_second,
            rounding,
            residual: RationalReceipt::new(residual, law),
        })
    }

    /// An executable upper limit never rounds above the exact native threshold.
    pub fn executable_cap(self, law: ConversionLawId) -> Result<SpeedQuantization, QuantityFault> {
        #[cfg(not(feature = "mut-cap-round-up"))]
        let rounding = Rounding::Floor;
        #[cfg(feature = "mut-cap-round-up")]
        let rounding = {
            // §39.6 planted potency mutant `mut-cap-round-up` (BD-0012.2 test
            // 9): quantize an executable ceiling upward.
            eprintln!("MUTANT_ACTIVATED: mut-cap-round-up ({self:?} quantized with Ceiling)");
            Rounding::Ceiling
        };
        self.quantize_mm_per_second(law, rounding)
    }
}

impl PartialEq for ExactSpeed {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for ExactSpeed {}

impl PartialOrd for ExactSpeed {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ExactSpeed {
    fn cmp(&self, other: &Self) -> Ordering {
        self.checked_cmp(*other)
            .expect("u32 speed cross-products fit in u128")
    }
}

impl Hash for ExactSpeed {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // This conversion is a widened rational for hashing, never another
        // native ExactSpeed. Equal physical speeds must hash equally.
        self.millimeters_per_second()
            .expect("u32 native speeds fit widened rationals")
            .hash(state);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "SpeedQuantizationWire")]
pub struct SpeedQuantization {
    native: ExactSpeed,
    mm_per_second: u32,
    rounding: Rounding,
    residual: RationalReceipt,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpeedQuantizationWire {
    native: ExactSpeed,
    mm_per_second: u32,
    rounding: Rounding,
    residual: RationalReceipt,
}

impl TryFrom<SpeedQuantizationWire> for SpeedQuantization {
    type Error = QuantityFault;

    fn try_from(value: SpeedQuantizationWire) -> Result<Self, Self::Error> {
        let checked = value
            .native
            .quantize_mm_per_second(value.residual.law, value.rounding)?;
        if checked.mm_per_second != value.mm_per_second || checked.residual != value.residual {
            return Err(QuantityFault::InconsistentReceipt);
        }
        Ok(checked)
    }
}

impl SpeedQuantization {
    pub const fn native(self) -> ExactSpeed {
        self.native
    }
    pub const fn mm_per_second(self) -> u32 {
        self.mm_per_second
    }
    pub const fn rounding(self) -> Rounding {
        self.rounding
    }
    pub const fn residual(self) -> RationalReceipt {
        self.residual
    }
}

/// Integrated results inherit their weakest participating determinism class.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Determinism {
    D0,
    D1,
    D2,
    D3,
    D4,
}

impl Determinism {
    /// D0 is the fold identity. An empty list alone is not qualification evidence.
    pub fn weakest(classes: impl IntoIterator<Item = Self>) -> Self {
        #[cfg(not(feature = "mut-weakest-min"))]
        let folded = classes.into_iter().max();
        #[cfg(feature = "mut-weakest-min")]
        let folded = {
            // §39.6 planted potency mutant `mut-weakest-min` (BD-0012.2 test
            // 10): fold to the strongest class instead of the weakest.
            eprintln!("MUTANT_ACTIVATED: mut-weakest-min");
            classes.into_iter().min()
        };
        folded.unwrap_or(Self::D0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn law() -> ConversionLawId {
        ConversionLawId::from_registered(7)
    }
    fn unit() -> ReportUnit {
        ReportUnit::new(MeasureUnitId::from_registered(11))
    }
    fn anchor() -> Digest {
        Digest::from_bytes([0x42; 32])
    }
    fn rational(num: i128, den: u128) -> Rational {
        Rational::new(num, den).unwrap()
    }

    #[test]
    fn scalar_quantities_and_signed_differences_are_checked() {
        eprintln!("checking physical nonnegativity, separate signed offsets and i64/u64 narrowing");
        assert_eq!(
            Kg::try_from_signed(-1),
            Err(QuantityFault::NegativeQuantity)
        );
        assert_eq!(
            Mm::try_from_signed(i128::MAX),
            Err(QuantityFault::OutOfWireRange)
        );
        assert_eq!(
            DurationMs::new(u64::MAX).checked_add(DurationMs::new(1)),
            Err(QuantityFault::Overflow)
        );
        assert_eq!(
            Mm::new(3).checked_sub(Mm::new(5)).unwrap(),
            MmDelta::new(-2)
        );
        assert_eq!(
            Mm::new(3).checked_add_delta(MmDelta::new(-2)).unwrap(),
            Mm::new(1)
        );
        assert_eq!(
            Mm::new(3).checked_add_delta(MmDelta::new(-4)),
            Err(QuantityFault::NegativeQuantity)
        );
        assert_eq!(
            Kg::new(u64::MAX).checked_sub(Kg::ZERO),
            Err(QuantityFault::Overflow)
        );
        assert_eq!(
            DurationMs::new(1_u64 << 63)
                .checked_add_delta(DurationMsDelta::new(i64::MIN))
                .unwrap(),
            DurationMs::ZERO
        );
        assert_eq!(
            KgDelta::new(i64::MIN).checked_neg(),
            Err(QuantityFault::Overflow)
        );
        assert!(serde_json::from_str::<Kg>("-1").is_err());
    }

    #[test]
    fn rational_canonical_form_and_wire_roundtrip() {
        eprintln!(
            "checking reduced rationals, canonical zero, full-width signed magnitude and canonical wire"
        );
        assert_eq!(rational(234_375, 25_146), rational(78_125, 8_382));
        assert_eq!(rational(0, u128::MAX), Rational::ZERO);
        assert_eq!(rational(0, u128::MAX).den, NonZeroU128::MIN);
        assert_eq!(
            rational(i128::MIN, 1_u128 << 127),
            Rational::from_integer(-1)
        );
        assert_eq!(Rational::new(1, 0), Err(QuantityFault::ZeroDenominator));
        let manually_unreduced = Rational {
            num: 2,
            den: NonZeroU128::new(4).unwrap(),
        };
        assert_eq!(manually_unreduced, rational(1, 2));
        assert_eq!(
            serde_json::to_string(&manually_unreduced).unwrap(),
            "{\"num\":1,\"den\":2}"
        );
        let decoded: Rational = serde_json::from_str("{\"num\":2,\"den\":4}").unwrap();
        assert_eq!(decoded.num, 1);
        assert_eq!(decoded.den.get(), 2);
        assert!(serde_json::from_str::<Rational>("{\"num\":1,\"den\":0}").is_err());
        assert!(
            serde_json::from_str::<Rational>("{\"num\":1,\"den\":2,\"rounded\":true}").is_err()
        );
        let extreme = rational(i128::MIN, u128::MAX);
        let encoded = serde_json::to_string(&extreme).unwrap();
        assert_eq!(serde_json::from_str::<Rational>(&encoded).unwrap(), extreme);
    }

    #[test]
    fn rational_checked_arithmetic_preserves_representable_cancellation() {
        eprintln!(
            "checking cancellation before narrowing, signed minimum, and genuine rational overflow"
        );
        assert_eq!(
            rational(i128::MAX, 2)
                .checked_add(rational(i128::MAX, 2))
                .unwrap(),
            Rational::from_integer(i128::MAX)
        );
        assert_eq!(
            rational(i128::MAX, 2)
                .checked_sub(rational(i128::MAX, 3))
                .unwrap(),
            rational(i128::MAX, 6)
        );
        assert_eq!(
            Rational::from_integer(i128::MIN)
                .checked_sub(Rational::from_integer(i128::MIN))
                .unwrap(),
            Rational::ZERO
        );
        assert_eq!(
            Rational::from_integer(i128::MIN)
                .checked_div(Rational::from_integer(i128::MIN))
                .unwrap(),
            Rational::ONE
        );
        assert_eq!(
            rational(i128::MAX, 2)
                .checked_mul(rational(2, i128::MAX as u128))
                .unwrap(),
            Rational::ONE
        );
        assert_eq!(
            Rational::from_integer(i128::MIN).checked_div(Rational::from_integer(-1)),
            Err(QuantityFault::Overflow)
        );
        assert_eq!(
            Rational::from_integer(i128::MAX).checked_add(Rational::ONE),
            Err(QuantityFault::Overflow)
        );
        assert_eq!(
            rational(1, u128::MAX).checked_add(rational(1, u128::MAX - 1)),
            Err(QuantityFault::Overflow)
        );
        assert_eq!(
            Rational::ONE.checked_div(Rational::ZERO),
            Err(QuantityFault::DivisionByZero)
        );
        assert_eq!(
            Rational::from_integer(i128::MIN).checked_neg(),
            Err(QuantityFault::Overflow)
        );
    }

    #[test]
    fn rational_small_domain_matches_independent_cross_products() {
        eprintln!(
            "checking 1,225 exact arithmetic/comparison pairs against integer cross-products"
        );
        for a in [-17_i128, -2, -1, 0, 1, 3, 19] {
            for ad in [1_u128, 2, 3, 5, 17] {
                for b in [-17_i128, -2, -1, 0, 1, 3, 19] {
                    for bd in [1_u128, 2, 3, 5, 17] {
                        let left = rational(a, ad);
                        let right = rational(b, bd);
                        let common_den = (ad * bd) as i128;
                        for (actual, expected_num) in [
                            (
                                left.checked_add(right).unwrap(),
                                a * bd as i128 + b * ad as i128,
                            ),
                            (
                                left.checked_sub(right).unwrap(),
                                a * bd as i128 - b * ad as i128,
                            ),
                            (left.checked_mul(right).unwrap(), a * b),
                        ] {
                            assert_eq!(
                                actual.num * common_den,
                                expected_num * actual.den.get() as i128,
                                "arithmetic mismatch for {a}/{ad} and {b}/{bd}"
                            );
                        }
                        assert_eq!(
                            left.checked_cmp(right).unwrap(),
                            (a * bd as i128).cmp(&(b * ad as i128)),
                            "comparison mismatch for {a}/{ad} and {b}/{bd}"
                        );
                        if b != 0 {
                            let result = left.checked_div(right).unwrap();
                            assert_eq!(
                                result.num * (ad as i128 * b),
                                (a * bd as i128) * result.den.get() as i128
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn rational_comparison_does_not_overflow_cross_products() {
        eprintln!(
            "checking ordering at full-width signed/unsigned boundaries without narrow cross-products"
        );
        assert_eq!(
            rational(i128::MAX, u128::MAX)
                .checked_cmp(rational(1, 2))
                .unwrap(),
            Ordering::Less
        );
        assert_eq!(
            rational(i128::MIN, u128::MAX)
                .checked_cmp(rational(-1, 2))
                .unwrap(),
            Ordering::Less
        );
        assert_eq!(
            rational(i128::MIN, u128::MAX)
                .checked_cmp(rational(i128::MAX, u128::MAX))
                .unwrap(),
            Ordering::Less
        );
        assert_eq!(
            rational(i128::MAX, u128::MAX - 1)
                .checked_cmp(rational(1, 2))
                .unwrap(),
            Ordering::Equal
        );
    }

    #[test]
    fn rational_wide_temporary_retains_carries_and_division_remainders() {
        eprintln!(
            "checking independent 256-bit temporary known answers and exact division identities"
        );
        let square = Wide::product(u128::MAX, u128::MAX);
        assert_eq!(
            square,
            Wide {
                hi: u128::MAX - 1,
                lo: 1
            }
        );
        assert_eq!(
            square.div_rem(u128::MAX),
            (
                Wide {
                    hi: 0,
                    lo: u128::MAX
                },
                0
            )
        );
        assert_eq!(square.div_rem(u128::MAX - 1), (Wide { hi: 1, lo: 0 }, 1));
        assert_eq!(
            Wide::product(i128::MAX as u128, 3),
            Wide {
                hi: 1,
                lo: (1_u128 << 127) - 3
            }
        );
        for a in [0, 1, u128::from(u64::MAX), 1_u128 << 127, u128::MAX] {
            for b in [1, 3, u128::from(u64::MAX), 1_u128 << 127, u128::MAX] {
                assert_eq!(Wide::product(a, b).div_rem(b), (Wide { hi: 0, lo: a }, 0));
            }
        }
    }

    #[test]
    fn overflow_product_and_accumulator_refuse_before_reporting() {
        eprintln!("checking kg·mm product overflow, widened 2^64 success and accumulator overflow");
        assert_eq!(
            KgMm::new(i128::MAX).checked_add(KgMm::new(1)),
            Err(QuantityFault::Overflow)
        );
        assert_eq!(
            Kg::new(u64::MAX).checked_mul_mm(Mm::new(u64::MAX)),
            Err(QuantityFault::Overflow)
        );
        assert_eq!(
            Kg::new(1_u64 << 32)
                .checked_mul_mm(Mm::new(1_u64 << 32))
                .unwrap(),
            KgMm::new(18_446_744_073_709_551_616)
        );
        assert_eq!(
            CarMm::from_movement(u64::MAX, Mm::new(u64::MAX)),
            Err(QuantityFault::Overflow)
        );
        let scale = ReportScale::new(1, Rounding::TowardZero, law()).unwrap();
        assert_eq!(
            Rational::from_integer(i128::MAX).report(unit(), scale, anchor()),
            Err(QuantityFault::Overflow)
        );
    }

    #[test]
    fn conservation_legs() {
        eprintln!(
            "checking three-leg conservation in kg·mm and exact short-ton-miles, with per-leg-rounding counterexample"
        );
        let mass = Kg::new(1_000);
        let legs = [Mm::new(1_000_000), Mm::new(2_000_000), Mm::new(3_000_000)];
        let total = legs
            .into_iter()
            .try_fold(KgMm::ZERO, |sum, leg| {
                sum.checked_add(mass.checked_mul_mm(leg)?)
            })
            .unwrap();
        assert_eq!(total, mass.checked_mul_mm(Mm::new(6_000_000)).unwrap());
        assert_eq!(total.get(), 6_000_000_000);
        let exact = total.short_ton_miles().unwrap();
        assert_eq!(exact, rational(781_250_000_000, 190_100_562_267));
        let per_leg_exact = legs
            .into_iter()
            .try_fold(Rational::ZERO, |sum, leg| {
                sum.checked_add(mass.checked_mul_mm(leg)?.short_ton_miles()?)
            })
            .unwrap();
        assert_eq!(exact, per_leg_exact);
        let wrongly_rounded_per_leg: i128 = legs
            .into_iter()
            .map(|leg| {
                mass.checked_mul_mm(leg)
                    .unwrap()
                    .short_ton_miles()
                    .unwrap()
                    .rounded(Rounding::TowardZero)
                    .unwrap()
                    .0
            })
            .sum();
        assert_eq!(
            wrongly_rounded_per_leg, 3,
            "counterexample activates intermediate leg rounding"
        );
        assert_eq!(
            exact.rounded(Rounding::TowardZero).unwrap().0,
            4,
            "round only the conserved total"
        );
        assert_ne!(
            wrongly_rounded_per_leg,
            exact.rounded(Rounding::TowardZero).unwrap().0
        );
        assert_eq!(MassDistance::<Gross>::from_exact(total).exact(), total);
        assert_eq!(MassDistance::<Payload>::from_exact(total).exact(), total);
    }

    #[test]
    fn reporting_laws_keep_metric_and_car_dimensions_exact() {
        eprintln!("checking pinned mass, mass-distance and car-distance conversion laws");
        assert_eq!(Kg::new(1_500).tonnes().unwrap(), rational(3, 2));
        assert_eq!(
            KgMm::new(1_500_000_000).tonne_kilometers().unwrap(),
            rational(3, 2)
        );
        assert_eq!(
            CarMm::from_movement(3, Mm::new(1_609_344))
                .unwrap()
                .car_miles()
                .unwrap(),
            Rational::from_integer(3)
        );
        assert_eq!(
            KgMm::new(4_562_413_494_408).short_ton_miles().unwrap(),
            Rational::from_integer(3_125)
        );
    }

    #[test]
    fn report_ties_both_signs() {
        eprintln!(
            "checking signed ties, all rounding directions, exact refusal and residual conservation"
        );
        let cases = [
            (5, Rounding::HalfEven, 2),
            (-5, Rounding::HalfEven, -2),
            (7, Rounding::HalfEven, 4),
            (-7, Rounding::HalfEven, -4),
            (5, Rounding::TowardZero, 2),
            (-5, Rounding::TowardZero, -2),
            (5, Rounding::Floor, 2),
            (-5, Rounding::Floor, -3),
            (5, Rounding::Ceiling, 3),
            (-5, Rounding::Ceiling, -2),
        ];
        for (numerator, rounding, expected) in cases {
            let exact = rational(numerator, 2);
            let scale = ReportScale::new(0, rounding, law()).unwrap();
            let report = exact.report(unit(), scale, anchor()).unwrap();
            assert_eq!(
                report.scaled_integer(),
                expected,
                "{numerator}/2 under {rounding:?}"
            );
            assert_eq!(report.exact_value().unwrap(), exact);
            assert_eq!(report.residual().law(), law());
            assert_eq!(report.source_total(), anchor());
            assert_eq!(report.unit(), unit());
        }
        assert_eq!(
            rational(5, 2).rounded(Rounding::ExactRequired),
            Err(QuantityFault::Inexact)
        );
        assert_eq!(
            rational(-5, 2).rounded(Rounding::ExactRequired),
            Err(QuantityFault::Inexact)
        );
        assert_eq!(
            Rational::from_integer(i128::MIN)
                .rounded(Rounding::ExactRequired)
                .unwrap(),
            (i128::MIN, Rational::ZERO)
        );
        assert_eq!(
            ReportScale::new(39, Rounding::HalfEven, law()),
            Err(QuantityFault::ScaleOutOfRange)
        );
        let decimal = rational(5, 4)
            .report(
                unit(),
                ReportScale::new(1, Rounding::HalfEven, law()).unwrap(),
                anchor(),
            )
            .unwrap();
        assert_eq!(decimal.scaled_integer(), 12);
        assert_eq!(decimal.residual().value(), rational(1, 20));
        assert_eq!(decimal.exact_value().unwrap(), rational(5, 4));
    }

    #[test]
    fn report_wire_rejects_invalid_scale_or_residual_law() {
        eprintln!("checking report wire roundtrip and refusal of inconsistent residuals or scale");
        let original = rational(5, 4)
            .report(
                unit(),
                ReportScale::new(1, Rounding::HalfEven, law()).unwrap(),
                anchor(),
            )
            .unwrap();
        let encoded = serde_json::to_string(&original).unwrap();
        assert_eq!(
            serde_json::from_str::<ReportedQuantity>(&encoded).unwrap(),
            original
        );
        let mut value = serde_json::to_value(original).unwrap();
        value["residual"]["law"] = serde_json::json!(8);
        assert!(serde_json::from_value::<ReportedQuantity>(value).is_err());
        let mut value = serde_json::to_value(original).unwrap();
        value["residual"]["numerator"] = serde_json::json!(200);
        assert!(serde_json::from_value::<ReportedQuantity>(value).is_err());
        assert!(
            serde_json::from_str::<ReportScale>(
                "{\"decimal_places\":255,\"rounding\":\"HalfEven\",\"law\":7}"
            )
            .is_err()
        );
    }

    #[test]
    fn residual_alloc() {
        eprintln!(
            "checking equal-share largest remainders, stable tie keys, signs and exact control totals"
        );
        let weights = [
            ("c", Rational::ONE),
            ("a", Rational::ONE),
            ("b", Rational::ONE),
        ];
        let result = allocate_residual(1, &weights, law()).unwrap();
        assert_eq!(
            result
                .shares
                .iter()
                .map(|s| (s.key, s.scaled_integer))
                .collect::<Vec<_>>(),
            vec![("a", 1), ("b", 0), ("c", 0)]
        );
        assert_eq!(
            result.shares.iter().map(|s| s.scaled_integer).sum::<i128>(),
            1
        );
        assert_eq!(result.shares[0].residual.value(), rational(-2, 3));
        let mut permuted = weights;
        permuted.reverse();
        assert_eq!(allocate_residual(1, &permuted, law()).unwrap(), result);
        let negative = allocate_residual(-1, &weights, law()).unwrap();
        assert_eq!(
            negative
                .shares
                .iter()
                .map(|s| s.scaled_integer)
                .collect::<Vec<_>>(),
            vec![-1, 0, 0]
        );
        for share in &negative.shares {
            assert_eq!(
                Rational::from_integer(share.scaled_integer)
                    .checked_add(share.residual.value())
                    .unwrap(),
                rational(-1, 3)
            );
        }
        let exact =
            allocate_residual(i128::MIN, &[(0, Rational::ONE), (1, Rational::ONE)], law()).unwrap();
        assert_eq!(
            exact.shares.iter().map(|s| s.scaled_integer).sum::<i128>(),
            i128::MIN
        );
        assert!(
            exact
                .shares
                .iter()
                .all(|s| s.residual.value() == Rational::ZERO)
        );
    }

    #[test]
    fn residual_alloc_uses_weighted_remainders_and_rejects_invalid_inputs() {
        eprintln!("checking uneven residuals, zero totals, duplicate keys and invalid weights");
        let result = allocate_residual(
            1,
            &[
                (0, Rational::ONE),
                (1, Rational::from_integer(2)),
                (2, Rational::from_integer(7)),
            ],
            law(),
        )
        .unwrap();
        assert_eq!(
            result
                .shares
                .iter()
                .map(|s| s.scaled_integer)
                .collect::<Vec<_>>(),
            vec![0, 0, 1]
        );
        assert_eq!(
            allocate_residual::<u8>(1, &[], law()),
            Err(QuantityFault::EmptyAllocation)
        );
        assert_eq!(
            allocate_residual(1, &[(0, Rational::ONE), (0, Rational::ONE)], law()),
            Err(QuantityFault::DuplicateTieKey)
        );
        assert_eq!(
            allocate_residual(1, &[(0, Rational::from_integer(-1))], law()),
            Err(QuantityFault::NegativeWeight)
        );
        assert_eq!(
            allocate_residual(1, &[(0, Rational::ZERO)], law()),
            Err(QuantityFault::ZeroWeightTotal)
        );
        let zero = allocate_residual(0, &[(0, Rational::ONE)], law()).unwrap();
        assert_eq!(zero.shares[0].scaled_integer, 0);
        assert_eq!(zero.shares[0].residual.value(), Rational::ZERO);
    }
}

#[cfg(test)]
mod exact_speed {
    use super::*;

    fn speed(num: u128, den: u128, unit: SpeedUnit) -> ExactSpeed {
        ExactSpeed::new(num, den, unit).unwrap()
    }
    fn law() -> ConversionLawId {
        ConversionLawId::from_registered(13)
    }

    #[test]
    fn threshold_equality_and_reduction() {
        eprintln!(
            "checking the pinned 15 km/h = 78125/8382 mph equality and native wire preservation"
        );
        let mph = speed(234_375, 25_146, SpeedUnit::Mph);
        assert_eq!(mph.numerator(), 78_125);
        assert_eq!(mph.denominator().get(), 8_382);
        let kmh = speed(15, 1, SpeedUnit::Kmh);
        assert_eq!(mph.checked_cmp(kmh).unwrap(), Ordering::Equal);
        assert_eq!(kmh.checked_cmp(mph).unwrap(), Ordering::Equal);
        assert_eq!(
            mph, kmh,
            "equality must use the exact physical conversion law"
        );
        assert_eq!(78_125_u128 * 25_146, 1_964_531_250);
        assert_eq!(15_u128 * 15_625 * 8_382, 1_964_531_250);
        assert_ne!(
            serde_json::to_string(&mph).unwrap(),
            serde_json::to_string(&kmh).unwrap(),
            "wire preserves the stated unit"
        );
        assert_eq!(speed(0, u128::MAX, SpeedUnit::Mph).denominator().get(), 1);
        assert_eq!(speed(0, 1, SpeedUnit::Mph), speed(0, 1, SpeedUnit::Kmh));
        assert_eq!(
            ExactSpeed::new(1, 0, SpeedUnit::Mph),
            Err(QuantityFault::ZeroDenominator)
        );
    }

    #[test]
    fn neighbors_keep_one_hundred_thousandth_kmh() {
        eprintln!(
            "checking ±0.00001 km/h around the exact 15 km/h threshold without rounding inputs"
        );
        let threshold = speed(78_125, 8_382, SpeedUnit::Mph);
        let above = speed(1_500_001, 100_000, SpeedUnit::Kmh);
        let below = speed(1_499_999, 100_000, SpeedUnit::Kmh);
        assert_eq!(above.checked_cmp(threshold).unwrap(), Ordering::Greater);
        assert_eq!(below.checked_cmp(threshold).unwrap(), Ordering::Less);
        assert_eq!(threshold.checked_cmp(above).unwrap(), Ordering::Less);
        assert_eq!(threshold.checked_cmp(below).unwrap(), Ordering::Greater);
        assert_eq!(1_500_001_u128 * 15_625 * 8_382, 196_453_255_968_750);
        assert_eq!(1_499_999_u128 * 15_625 * 8_382, 196_452_994_031_250);
        assert_eq!(78_125_u128 * 25_146 * 100_000, 196_453_125_000_000);
        // A rounded-input implementation loses both discriminating comparisons.
        assert_eq!(
            above.native_value().rounded(Rounding::HalfEven).unwrap().0,
            15
        );
        assert_eq!(
            below.native_value().rounded(Rounding::HalfEven).unwrap().0,
            15
        );
    }

    #[test]
    fn realistic_speed_uses_widened_intermediates() {
        eprintln!(
            "checking 60.12345 mph controls, exact widened km/h equivalent and u32 wire refusal"
        );
        let mph = speed(6_012_345, 100_000, SpeedUnit::Mph);
        assert_eq!(mph.numerator(), 1_202_469);
        assert_eq!(mph.denominator().get(), 20_000);
        assert_eq!(mph.checked_cmp(mph).unwrap(), Ordering::Equal);
        assert!(mph < speed(6_012_346, 100_000, SpeedUnit::Mph));
        assert!(mph > speed(6_012_344, 100_000, SpeedUnit::Mph));
        assert!(mph < speed(9_676, 100, SpeedUnit::Kmh));
        assert!(mph > speed(9_675, 100, SpeedUnit::Kmh));
        assert_eq!(u128::from(mph.numerator()) * 25_146, 30_237_285_474);
        assert!(30_237_285_474_u128 > u128::from(u32::MAX));
        let equivalent = mph
            .native_value()
            .checked_mul(Rational::new(25_146, 15_625).unwrap())
            .unwrap();
        assert_eq!(
            equivalent,
            Rational::new(15_118_642_737, 156_250_000).unwrap()
        );
        // The bead's requested km/h ExactSpeed spelling exceeds its required u32
        // wire numerator. Preserve that contract; compare the widened Rational
        // above and the representable native-unit neighbors, never truncate it.
        assert_eq!(
            ExactSpeed::new(15_118_642_737, 156_250_000, SpeedUnit::Kmh),
            Err(QuantityFault::OutOfWireRange)
        );
        assert_eq!(
            mph.millimeters_per_second().unwrap(),
            Rational::new(1_679_849_193, 62_500).unwrap()
        );
        let cap = mph.executable_cap(law()).unwrap();
        assert_eq!(cap.mm_per_second(), 26_877);
        assert_eq!(
            cap.residual().value(),
            Rational::new(36_693, 62_500).unwrap()
        );
    }

    #[test]
    fn executable_cap_floors_and_retains_native_residual() {
        eprintln!(
            "checking 15 km/h -> 4166 mm/s floor with 2/3 residual and upward-rounding counterexample"
        );
        let native = speed(15, 1, SpeedUnit::Kmh);
        let cap = native.executable_cap(law()).unwrap();
        assert_eq!(cap.mm_per_second(), 4_166);
        assert_eq!(cap.rounding(), Rounding::Floor);
        assert_eq!(cap.native().unit(), SpeedUnit::Kmh);
        assert_eq!(cap.native().numerator(), 15);
        assert_eq!(cap.residual().value(), Rational::new(2, 3).unwrap());
        assert_eq!(cap.residual().law(), law());
        assert_eq!(
            Rational::from_integer(i128::from(cap.mm_per_second()))
                .checked_add(cap.residual().value())
                .unwrap(),
            Rational::new(12_500, 3).unwrap()
        );
        let rounded_up = native
            .quantize_mm_per_second(law(), Rounding::Ceiling)
            .unwrap();
        assert_eq!(
            rounded_up.mm_per_second(),
            4_167,
            "upward-rounding counterexample reaches the boundary"
        );
        assert!(
            Rational::from_integer(i128::from(rounded_up.mm_per_second()))
                > native.millimeters_per_second().unwrap()
        );
        assert_eq!(
            native.quantize_mm_per_second(law(), Rounding::ExactRequired),
            Err(QuantityFault::Inexact)
        );
        assert_eq!(
            speed(9, 1, SpeedUnit::Kmh)
                .quantize_mm_per_second(law(), Rounding::ExactRequired)
                .unwrap()
                .mm_per_second(),
            2_500
        );
        assert_eq!(
            speed(u128::from(u32::MAX), 1, SpeedUnit::Mph).executable_cap(law()),
            Err(QuantityFault::OutOfWireRange)
        );
    }

    #[test]
    fn native_wire_and_quantization_receipt_validate() {
        eprintln!("checking speed wire range, reduced roundtrip and forged quantization refusal");
        let decoded: ExactSpeed =
            serde_json::from_str("{\"numerator\":234375,\"denominator\":25146,\"unit\":\"Mph\"}")
                .unwrap();
        assert_eq!(decoded.numerator(), 78_125);
        assert_eq!(decoded.denominator().get(), 8_382);
        assert!(
            serde_json::from_str::<ExactSpeed>(
                "{\"numerator\":15118642737,\"denominator\":156250000,\"unit\":\"Kmh\"}"
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<ExactSpeed>(
                "{\"numerator\":15,\"denominator\":0,\"unit\":\"Kmh\"}"
            )
            .is_err()
        );
        let cap = speed(15, 1, SpeedUnit::Kmh).executable_cap(law()).unwrap();
        assert_eq!(
            serde_json::from_str::<SpeedQuantization>(&serde_json::to_string(&cap).unwrap())
                .unwrap(),
            cap
        );
        let mut value = serde_json::to_value(cap).unwrap();
        value["mm_per_second"] = serde_json::json!(4167);
        assert!(serde_json::from_value::<SpeedQuantization>(value).is_err());
    }

    #[test]
    fn equal_physical_values_have_equal_hashes() {
        eprintln!("checking the equality/hash contract across equivalent native units");
        use std::collections::hash_map::DefaultHasher;
        let mut first = DefaultHasher::new();
        let mut second = DefaultHasher::new();
        speed(78_125, 8_382, SpeedUnit::Mph).hash(&mut first);
        speed(15, 1, SpeedUnit::Kmh).hash(&mut second);
        assert_eq!(first.finish(), second.finish());
    }
}

#[cfg(test)]
mod determinism {
    use super::Determinism::{self, *};

    #[test]
    fn weakest() {
        eprintln!(
            "checking weakest-class maximum with D4 external producer and a minimum-fold counterexample"
        );
        let participants = [D0, D4, D2];
        assert_eq!(Determinism::weakest(participants), D4);
        assert_eq!(Determinism::weakest([D0]), D0);
        assert_eq!(Determinism::weakest([D3, D1, D2]), D3);
        assert_eq!(Determinism::weakest([]), D0);
        assert_eq!(participants.into_iter().min(), Some(D0));
        assert_ne!(
            Determinism::weakest(participants),
            participants.into_iter().min().unwrap()
        );
    }
}
