//! Compare the source lexemes exactly, including the exponents Excel emits.
use super::{Fault, Rational, ValueState};

fn amount(v: &ValueState) -> Result<Rational, Fault> {
    let raw = match v {
        ValueState::Zero => return Ok(Rational::ZERO),
        ValueState::Value(s) => s,
        _ => return Err(Fault::Quantity),
    };
    let (mantissa, exp) = match raw.split_once(['e', 'E']) {
        None => (raw.as_str(), 0_i32),
        Some((m, e)) => (m, e.parse::<i32>().map_err(|_| Fault::Quantity)?),
    };
    let m = mantissa.strip_prefix('+').unwrap_or(mantissa);
    let normalized = if m.starts_with('.') {
        format!("0{m}")
    } else if let Some(rest) = m.strip_prefix("-.") {
        format!("-0.{rest}")
    } else {
        m.strip_suffix('.').unwrap_or(m).to_owned()
    };
    let number = crate::units::decimal(&normalized).map_err(|_| Fault::Quantity)?;
    let power = 10_i128
        .checked_pow(exp.unsigned_abs())
        .ok_or(Fault::Quantity)?;
    let factor = Rational::from_integer(power);
    if exp < 0 {
        number.checked_div(factor)
    } else {
        number.checked_mul(factor)
    }
    .map_err(|_| Fault::Quantity)
}

pub(super) fn within(a: &ValueState, b: &ValueState, bound: Rational) -> Result<bool, Fault> {
    let (a, b) = (amount(a)?, amount(b)?);
    let difference = a
        .max(b)
        .checked_sub(a.min(b))
        .map_err(|_| Fault::Quantity)?;
    Ok(difference <= bound)
}
