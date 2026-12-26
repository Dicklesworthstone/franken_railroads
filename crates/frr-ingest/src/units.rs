//! Exact decimal inputs. Convert a whole observation before rounding once.
//! Unit spellings are explicit to avoid guessing a dimension from a value.

use frr_core::{
    money::{Currency, Money},
    quantity::{DurationMs, Kg, Mm, Rational, Rounding},
};

use crate::{ParseRefusal, refusal};

/// A source decimal with no exponent or digit grouping. Preserve the sign
/// while accumulating so the most negative i128 is also representable.
pub fn decimal(text: &str) -> Result<Rational, ParseRefusal> {
    let invalid = || refusal(None, "invalid or overflowing decimal");
    let negative = text.starts_with('-');
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = match unsigned.split_once('.') {
        Some((_, "")) => return Err(invalid()),
        Some(parts) => parts,
        None => (unsigned, ""),
    };
    if whole.is_empty()
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(invalid());
    }
    let fraction = fraction.trim_end_matches('0');
    let mut numerator = 0i128;
    for digit in whole.bytes().chain(fraction.bytes()) {
        let d = i128::from(digit - b'0');
        numerator = numerator
            .checked_mul(10)
            .and_then(|n| n.checked_add(if negative { -d } else { d }))
            .ok_or_else(invalid)?;
    }
    let denominator = 10u128
        .checked_pow(fraction.len().try_into().map_err(|_| invalid())?)
        .ok_or_else(invalid)?;
    Rational::new(numerator, denominator).map_err(|_| invalid())
}

fn scaled(
    value: Rational,
    factor: i128,
    denominator: u128,
    rounding: Rounding,
) -> Result<(i128, Rational), ParseRefusal> {
    Rational::new(factor, denominator)
        .and_then(|ratio| value.checked_mul(ratio))
        .and_then(|exact| exact.rounded(rounding))
        .map_err(|_| refusal(None, "unit conversion overflow or forbidden rounding"))
}

pub fn distance(value: Rational, unit: &str) -> Result<Mm, ParseRefusal> {
    let scale = match unit {
        "mm" => 1,
        "m" => 1_000,
        "statute_mile" => 1_609_344,
        _ => return Err(refusal(None, "undocumented distance unit")),
    };
    let (mm, _) = scaled(value, scale, 1, Rounding::ExactRequired)?;
    Mm::try_from_signed(mm).map_err(|_| refusal(None, "distance outside unsigned millimetres"))
}

/// The returned residual in kilograms tells the schema whether rounding occurred.
pub fn mass(
    value: Rational,
    unit: &str,
    rounding: Rounding,
) -> Result<(Kg, Rational), ParseRefusal> {
    let (num, den) = match unit {
        "kg" => (1, 1),
        "short_ton" => (90_718_474, 100_000),
        _ => return Err(refusal(None, "undocumented mass unit")),
    };
    if value.num < 0 {
        return Err(refusal(None, "negative mass"));
    }
    let (kg, residual) = scaled(value, num, den, rounding)?;
    Ok((
        Kg::try_from_signed(kg).map_err(|_| refusal(None, "mass outside unsigned kilograms"))?,
        residual,
    ))
}

pub fn duration(value: Rational, unit: &str) -> Result<DurationMs, ParseRefusal> {
    let scale = match unit {
        "ms" => 1,
        "s" => 1_000,
        _ => return Err(refusal(None, "undocumented duration unit")),
    };
    let (ms, _) = scaled(value, scale, 1, Rounding::ExactRequired)?;
    DurationMs::try_from_signed(ms)
        .map_err(|_| refusal(None, "duration outside unsigned milliseconds"))
}

/// A fractional minor unit is an error, even when it could be rounded.
pub fn money(value: Rational, currency: Currency) -> Result<Money, ParseRefusal> {
    let factor = 10i128
        .checked_pow(u32::from(currency.minor_unit_scale()))
        .ok_or_else(|| refusal(None, "minor unit scale overflow"))?;
    let (minor, _) = scaled(value, factor, 1, Rounding::ExactRequired)?;
    Ok(Money::new(minor, currency))
}
