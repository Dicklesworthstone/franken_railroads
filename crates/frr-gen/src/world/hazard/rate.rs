//! Arithmetic for the evaluation-only v2 compiler. Each exponential is
//! enclosed twice, by a full positive series and by a reduced alternating
//! series. Only a unique nearest, ties-even tick in **both** enclosures
//! is admissible. Thus |q - law| <= 0.5 * 10^-12 per native exposure.
//! No platform math library, runtime precision choice or fitted tolerance.

use super::{FixedPointRate, WorldError, invalid};

pub(super) const PLACES: u8 = 12;
const DIRECT: u128 = 1_000_000_000_000_000_000;
const REFERENCE: u128 = 10_000_000_000_000_000_000;

fn refuse() -> WorldError {
    invalid("hazard rate outside the certified arithmetic domain")
}

fn ticks(rate: FixedPointRate) -> Result<u128, WorldError> {
    let (n, places) = rate.parts();
    let shift = PLACES.checked_sub(places).ok_or_else(refuse)?;
    Ok(u128::from(n) * 10_u128.pow(u32::from(shift)))
}

/// Inclusive bounds in ticks of the specified internal scale.
#[derive(Clone, Copy)]
struct ExponentialBounds {
    low: u128,
    high: u128,
}

impl ExponentialBounds {
    fn one(unit: u128) -> Self {
        Self {
            low: unit,
            high: unit,
        }
    }

    fn reciprocal(self, unit: u128) -> Result<Self, WorldError> {
        if self.low == 0 || self.low > self.high {
            return Err(refuse());
        }
        let square = unit.checked_mul(unit).ok_or_else(refuse)?;
        Ok(Self {
            low: square / self.high,
            high: square.div_ceil(self.low),
        })
    }
}

fn product(a: u128, b: u128) -> Result<u128, WorldError> {
    a.checked_mul(b).ok_or_else(refuse)
}

// For 0 < x <= 8, after the 64th positive Taylor term, every
// successive ratio is <= 8/65 < 1/2. Bound the entire omitted tail
// by twice the outward-rounded 65th term. Invert for negative x.
fn direct(p: u128, q: u128, negative: bool) -> Result<ExponentialBounds, WorldError> {
    if p == 0 {
        return Ok(ExponentialBounds::one(DIRECT));
    }
    let mut term = ExponentialBounds::one(DIRECT);
    let mut sum = term;
    for k in 1..=64 {
        let divisor = q * k;
        term.low = product(term.low, p)? / divisor;
        term.high = product(term.high, p)?.div_ceil(divisor);
        sum.low = sum.low.checked_add(term.low).ok_or_else(refuse)?;
        sum.high = sum.high.checked_add(term.high).ok_or_else(refuse)?;
    }
    let next = product(term.high, p)?.div_ceil(q * 65);
    sum.high = sum.high.checked_add(product(2, next)?).ok_or_else(refuse)?;
    if negative {
        sum.reciprocal(DIRECT)
    } else {
        Ok(sum)
    }
}

// Independent reference. Set z = |x| / 16 <= 1/2. The alternating
// tail 1 - z/k * (1 - z/(k+1) * (...)) lies in [0,1] for every k.
// Enclose that tail at k=25, then substitute backwards with directed
// rounding. Four outward squarings give exp(-|x|), so it is now the
// *positive* inputs that need a reciprocal.
fn reference(p: u128, q: u128, negative: bool) -> Result<ExponentialBounds, WorldError> {
    let mut value = ExponentialBounds {
        low: 0,
        high: REFERENCE,
    };
    for k in (1..=24).rev() {
        let divisor = q * 16 * k;
        value = ExponentialBounds {
            low: REFERENCE
                .checked_sub(product(p, value.high)?.div_ceil(divisor))
                .ok_or_else(refuse)?,
            high: REFERENCE
                .checked_sub(product(p, value.low)? / divisor)
                .ok_or_else(refuse)?,
        };
    }
    for _ in 0..4 {
        value.low = product(value.low, value.low)? / REFERENCE;
        value.high = product(value.high, value.high)?.div_ceil(REFERENCE);
    }
    if negative {
        Ok(value)
    } else {
        value.reciprocal(REFERENCE)
    }
}

// The half variant can have a fractional input tick. Keep its divisor
// until after the exponential and include any integral latent term before
// the single final tie decision.
fn round(n: u128, d: u128, extra: u128) -> Result<u64, WorldError> {
    let whole = (n / d).checked_add(extra).ok_or_else(refuse)?;
    let rem = n % d;
    let up = rem > d - rem || (rem == d - rem && whole % 2 == 1);
    u64::try_from(whole.checked_add(u128::from(up)).ok_or_else(refuse)?).map_err(|_| refuse())
}

fn checked_tick(
    bounds: ExponentialBounds,
    unit: u128,
    base: u128,
    divisor: u128,
    extra: u128,
) -> Result<u64, WorldError> {
    let denominator = unit * divisor;
    let low = round(product(bounds.low, base)?, denominator, extra)?;
    let high = round(product(bounds.high, base)?, denominator, extra)?;
    if low != high {
        return Err(refuse());
    }
    Ok(low)
}

/// The input dot product is in coefficient thousandths times integer
/// covariate ticks. Scaling by 1/2 or 2 applies to BOTH lambda0 and theta.
pub(super) fn compile_rate(
    base: FixedPointRate,
    dot: i128,
    scale: u32,
    variant: u16,
    latent: FixedPointRate,
) -> Result<FixedPointRate, WorldError> {
    let (factor, divisor, extra) = match variant {
        0 => (1, 1, 0),
        1 => (1, 2, 0),
        2 => (2, 1, 0),
        3 => (1, 1, ticks(latent)?),
        _ => return Err(invalid("unsupported hazard variant")),
    };
    let base = product(ticks(base)?, factor)?;
    let p = product(dot.unsigned_abs(), factor)?;
    // u32 scale times at most 2000. Subsequent denominators multiply
    // by at most 384, always within u128.
    let q = u128::from(scale) * 1000 * divisor;
    if q == 0 || p > 8 * q {
        return Err(refuse());
    }
    let result = checked_tick(direct(p, q, dot < 0)?, DIRECT, base, divisor, extra)?;
    let audit = checked_tick(reference(p, q, dot < 0)?, REFERENCE, base, divisor, extra)?;
    if result != audit {
        return Err(refuse());
    }
    Ok(FixedPointRate::new(result, PLACES))
}
