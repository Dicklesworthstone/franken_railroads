//! BD-0022.3 reference arithmetic, version 1. One ulp here is 2^-60
//! in standardized units, independent of the host and the score's magnitude.
//! Only the transcendental functions use this lattice. Rescaling, pairing
//! and all other rules use checked rationals.
use super::{ScoreError, scalar};
use crate::{CanonicalQuantity, Probability, value::LEVEL_SCALE_PPM};
use frr_core::quantity::{QuantityFault, Rational};

const ONE: u128 = 1 << 60;
// Nearest Q60 values of sqrt(2/pi), 1/sqrt(pi) and ln(2).
const TWO_PHI_ZERO: u128 = 919_898_268_343_412_807;
const INV_SQRT_PI: u128 = 650_466_303_547_389_577;
const LN_TWO: u128 = 799_144_290_325_165_979;
pub const NORMAL_ULPS: u32 = 16_384;
pub const LOG_ULPS: u32 = 128;

fn fixed(value: u128) -> Result<Rational, QuantityFault> {
    Rational::new(
        i128::try_from(value).map_err(|_| QuantityFault::Overflow)?,
        ONE,
    )
}

// Inputs below satisfy a*b <= 81*ONE^2, a*ONE <= 160*ONE^2 and b > 0
// for division. A u128 has eight spare bits above ONE^2.
fn mul(a: u128, b: u128) -> u128 {
    (a * b + ONE / 2) / ONE
}

fn div(a: u128, b: u128) -> u128 {
    (a * ONE + b / 2) / b
}

// Compute |y - mean| / sigma for ratios below nine. Long division avoids
// widening a possibly full-width distance. Each remainder is below 2^127.
fn standardized(delta: u128, sigma: u128) -> u128 {
    let mut q = delta / sigma;
    let mut r = delta % sigma;
    for _ in 0..60 {
        r *= 2;
        q = 2 * q + u128::from(r >= sigma);
        if r >= sigma {
            r -= sigma;
        }
    }
    q + u128::from(2 * r >= sigma)
}

fn twice_density(square: u128) -> u128 {
    // exp(-z²/2) = (1 / exp(z²/128))^64. On [0,81/128] the
    // degree-20 Taylor remainder is below one ulp. Squaring numbers
    // in [0,1] amplifies absolute errors by at most two per step.
    let x = (square + 64) / 128;
    let mut sum = ONE;
    for n in (1..=20).rev() {
        sum = ONE + (mul(sum, x) + n / 2) / n;
    }
    let mut density = div(ONE, sum);
    for _ in 0..6 {
        density = mul(density, density);
    }
    mul(TWO_PHI_ZERO, density)
}

// erf(z/sqrt(2)), 0 <= z <= 9. Registered absolute allowance 8192 Q60
// ulps for the central series and 1024 for the tail. Below two the positive
// series multiplies the density error by at most 9. Above two use Laplace's
// continued fraction for the Mills ratio. Its consecutive convergents bound
// the ratio, with the widest gap at z=2 (<1 ulp at depth 160). The density
// error is then attenuated by at least two. Together with standardization
// and the final multiply these give NORMAL_ULPS per sigma for CRPS.
fn erf_standard(z: u128, square: u128, density: u128) -> u128 {
    if z <= 2 * ONE {
        // z * (1 + z²/3 + z⁴/(3*5) + ...), remainder < 1 ulp.
        let mut sum = ONE;
        for n in (1..=32).rev() {
            sum = ONE + (mul(sum, square) + n) / (2 * n + 1);
        }
        mul(density, mul(z, sum))
    } else {
        let mut tail = 0;
        for n in (1..=160).rev() {
            tail = div(n * ONE, z + tail);
        }
        ONE - div(density, z + tail)
    }
}

pub(super) fn normal<Q: CanonicalQuantity>(
    mean: i128,
    sigma: i128,
    outcome: &Q,
) -> Result<(Rational, Rational), ScoreError> {
    let delta = mean.abs_diff(scalar(outcome)?.num);
    let scale = Rational::from_integer(sigma);
    let error = fixed(NORMAL_ULPS.into())?.checked_mul(scale)?;
    let loss = if delta / sigma as u128 >= 9 {
        // The omitted correction is <= 2*phi(9) < 3 Q60 ulps.
        let distance = i128::try_from(delta).map_err(|_| QuantityFault::Overflow)?;
        Rational::from_integer(distance).checked_sub(fixed(INV_SQRT_PI)?.checked_mul(scale)?)?
    } else {
        let z = standardized(delta, sigma as u128);
        let square = mul(z, z);
        let density = twice_density(square);
        let erf = erf_standard(z, square, density);
        fixed(mul(z, erf) + density - INV_SQRT_PI)?.checked_mul(scale)?
    };
    Ok((loss, error))
}

/// Natural log loss. Issuance guarantees a positive floor. After exact
/// reduction to [1/2,1], x <= 1/3. The omitted atanh tail is bounded by
/// 2*x^43/(43*(1-x²)) < 1 ulp. LOG_ULPS covers rounding the 21 terms,
/// the contracting power recurrence, and at most 19 multiples of ln(2).
pub(super) fn log_loss(p: Probability) -> Result<(Rational, Rational), ScoreError> {
    let mut ppm = u128::from(p.ppm());
    if ppm == 0 {
        return Err(ScoreError::InvalidFloor);
    }
    let unit = u128::from(LEVEL_SCALE_PPM);
    let mut shifts = 0;
    while ppm < unit / 2 {
        ppm *= 2;
        shifts += 1;
    }
    let x = div(unit - ppm, unit + ppm);
    let square = mul(x, x);
    let mut power = x;
    let mut sum = 0;
    for n in 0..=20 {
        sum += (power + n) / (2 * n + 1);
        power = mul(power, square);
    }
    Ok((fixed(shifts * LN_TWO + 2 * sum)?, fixed(LOG_ULPS.into())?))
}
