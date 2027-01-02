//! SI quantities with 32 fractional bits. Products and scaled numerators
//! fit i128. Round nearest, ties to even, before narrowing. In particular,
//! negative values are not shifted down by an extra unit on every step.

use super::Fault;

pub(super) const SCALE: i128 = 1 << 32;

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Q32_32(i64);

fn narrow(value: i128) -> Result<Q32_32, Fault> {
    i64::try_from(value)
        .map(Q32_32)
        .map_err(|_| Fault::Overflow)
}

fn rounded(n: i128, d: i128) -> Result<i128, Fault> {
    if d == 0 {
        return Err(Fault::DivisionByZero);
    }
    // All divisors are either i64 or SCALE.
    let q = n / d;
    let twice = (n % d).abs() * 2;
    Ok(if twice > d.abs() || (twice == d.abs() && q & 1 != 0) {
        q + n.signum() * d.signum()
    } else {
        q
    })
}

impl Q32_32 {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1 << 32);
    pub const fn from_bits(bits: i64) -> Self {
        Self(bits)
    }
    pub const fn bits(self) -> i64 {
        self.0
    }

    pub fn integer(n: i64) -> Result<Self, Fault> {
        narrow(i128::from(n) * SCALE)
    }
    pub fn ratio(n: i64, d: i64) -> Result<Self, Fault> {
        narrow(rounded(i128::from(n) * SCALE, i128::from(d))?)
    }
    pub fn checked_add(self, rhs: Self) -> Result<Self, Fault> {
        self.0.checked_add(rhs.0).map(Self).ok_or(Fault::Overflow)
    }
    pub fn checked_sub(self, rhs: Self) -> Result<Self, Fault> {
        self.0.checked_sub(rhs.0).map(Self).ok_or(Fault::Overflow)
    }
    pub fn checked_mul(self, rhs: Self) -> Result<Self, Fault> {
        let product = i128::from(self.0) * i128::from(rhs.0);
        // The arithmetic shift floors even a negative product. Bias by
        // just under half a unit when the floor is even, exactly half
        // when it is odd. Thus a tie selects the even neighbour on either
        // side of zero. |product| <= 2^126 leaves room for the bias.
        let odd = (product >> 32) & 1;
        let scaled = (product + (SCALE / 2 - 1) + odd) >> 32;
        if cfg!(feature = "mut-q32-wrapping-mul") && i64::try_from(scaled).is_err() {
            eprintln!("MUTANT_ACTIVATED: mut-q32-wrapping-mul (truncate the scaled product)");
            return Ok(Self(scaled as i64));
        }
        narrow(scaled)
    }
    pub fn checked_div(self, rhs: Self) -> Result<Self, Fault> {
        if rhs.0 & i64::from(u32::MAX) != 0 {
            return narrow(rounded(i128::from(self.0) * SCALE, i128::from(rhs.0))?);
        }
        // With a whole divisor (e.g. train mass in kg), the two Q scales
        // cancel exactly. The divisor fits i32, so doubling the absolute
        // remainder fits i64 even at the most negative divisor.
        let d = rhs.0 >> 32;
        if d == 0 {
            return Err(Fault::DivisionByZero);
        }
        let q = self.0.checked_div(d).ok_or(Fault::Overflow)?;
        let twice = (self.0 % d).abs() * 2;
        let away = twice > d.abs() || (twice == d.abs() && q & 1 != 0);
        // A nonzero remainder implies |d| >= 2, leaving room to round.
        Ok(Self(q + i64::from(away) * self.0.signum() * d.signum()))
    }
    pub(super) fn scaled(self, n: i64, d: i64) -> Result<Self, Fault> {
        narrow(rounded(i128::from(self.0) * i128::from(n), i128::from(d))?)
    }
    pub(super) fn milli(self) -> Result<i64, Fault> {
        i64::try_from(rounded(i128::from(self.0) * 1000, SCALE)?).map_err(|_| Fault::Overflow)
    }
    pub(super) fn ceil_ms(self) -> Result<i64, Fault> {
        let n = i128::from(self.0) * 1000;
        i64::try_from(-(-n).div_euclid(SCALE)).map_err(|_| Fault::Overflow)
    }
    /// Subtract rounded endpoints so splitting an interval at a kernel
    /// tick cannot create or lose a Q time unit. Only the difference
    /// must fit Q32.32, even when the absolute ticks are very large.
    pub(super) fn interval(from: i64, to: i64) -> Result<Self, Fault> {
        let at = |t| rounded(i128::from(t) * SCALE, 1000);
        narrow(at(to)? - at(from)?)
    }
}

// Both backends follow the same decisions, including splits at physical
// boundaries. Only D2 arithmetic converts to floating point. Conversion
// back at the observation boundary is checked before the cast.
pub(super) trait Scalar: Copy + PartialOrd {
    const ZERO: Self;
    const ONE: Self;
    fn of(x: Q32_32) -> Self;
    fn quantize(self) -> Result<Q32_32, Fault>;
    fn plus(self, other: Self) -> Result<Self, Fault>;
    fn minus(self, other: Self) -> Result<Self, Fault>;
    fn times(self, other: Self) -> Result<Self, Fault>;
    /// Apply a declared acceleration in mm/s² before rounding to SI.
    fn per_thousand(self, n: i64) -> Result<Self, Fault>;
    fn over(self, other: Self) -> Result<Self, Fault>;
    fn smaller(self, other: Self) -> Self {
        if self < other { self } else { other }
    }
    fn half(self) -> Result<Self, Fault>;
    fn square(self) -> Result<Self, Fault> {
        self.times(self)
    }
}

impl Scalar for Q32_32 {
    const ZERO: Self = Self::ZERO;
    const ONE: Self = Self::ONE;
    fn of(x: Q32_32) -> Self {
        x
    }
    fn quantize(self) -> Result<Self, Fault> {
        Ok(self)
    }
    fn plus(self, x: Self) -> Result<Self, Fault> {
        self.checked_add(x)
    }
    fn minus(self, x: Self) -> Result<Self, Fault> {
        self.checked_sub(x)
    }
    fn times(self, x: Self) -> Result<Self, Fault> {
        self.checked_mul(x)
    }
    fn per_thousand(self, n: i64) -> Result<Self, Fault> {
        // On each braking test the rate is in mm/s². Most products
        // fit before conversion to SI, even over a long authority.
        // A wide product may still have a representable quotient.
        let Some(product) = self.0.checked_mul(n) else {
            return self.scaled(n, 1000);
        };
        let whole = product / 1000;
        let remainder = (product % 1000).abs();
        let away = remainder > 500 || (remainder == 500 && whole & 1 != 0);
        // Division truncates towards zero. The remainder is at most
        // 999 in magnitude and the quotient has room for one more unit.
        Ok(Self(whole + i64::from(away) * product.signum()))
    }
    fn over(self, x: Self) -> Result<Self, Fault> {
        self.checked_div(x)
    }
    fn half(self) -> Result<Self, Fault> {
        // An odd input lies exactly halfway between two raw values.
        // The signed shift floors on either side of zero. Advance only
        // from an odd floor, which is always small enough to add one.
        let floor = self.0 >> 1;
        Ok(Self(floor + (self.0 & floor & 1)))
    }
}

#[test]
fn division_matches_adjacent_raw_values_on_both_sides_of_whole_divisors() {
    let mut points = vec![i64::MIN, i64::MIN + 1, 0, i64::MAX - 1, i64::MAX];
    for n in (0..=62).map(|k| 1_i64 << k).chain([10_000_i64 << 32]) {
        for x in [n - 1, n, n + 1] {
            points.extend([x, -x]);
        }
    }
    points.sort_unstable();
    points.dedup();
    let (mut whole, mut fractional, mut ties, mut overflow, mut zero) = (0, 0, 0, 0, 0);
    for &a in &points {
        for &b in &points {
            let actual = Q32_32(a).checked_div(Q32_32(b));
            if b == 0 {
                assert_eq!(actual, Err(Fault::DivisionByZero), "raw {a} / 0");
                zero += 1;
                continue;
            }
            // Normalize the sign and compare both neighbours in the
            // original scale, without truncating the quotient toward zero.
            let n = i128::from(a) * SCALE * i128::from(b.signum());
            let d = i128::from(b).abs();
            let lo = n.div_euclid(d);
            let low_error = n - lo * d;
            let high_error = (lo + 1) * d - n;
            let tie = low_error == high_error;
            let high = low_error > high_error || (tie && lo % 2 != 0);
            let expected = i64::try_from(lo + i128::from(high))
                .map(Q32_32)
                .map_err(|_| Fault::Overflow);
            assert_eq!(actual, expected, "raw {a} / {b}");
            if actual.is_err() {
                overflow += 1;
            } else {
                ties += i32::from(tie);
                if d % SCALE == 0 {
                    whole += 1;
                } else {
                    fractional += 1;
                }
            }
        }
    }
    eprintln!(
        "Q32 division whole={whole} fractional={fractional} ties={ties} overflow={overflow} zero={zero}"
    );
    assert_eq!(
        (whole, fractional, ties, overflow, zero),
        (24_764, 101_835, 624, 18_181, 381)
    );
}

#[test]
fn per_thousand_preserves_ties_and_wide_quotients() {
    let mut ties = 0;
    let mut wide = 0;
    let mut rejected = 0;
    for raw in (i64::MIN..=i64::MIN + 16)
        .chain(-4000..=4000)
        .chain(i64::MAX - 16..=i64::MAX)
        .chain([1_000_000_i64 << 32])
    {
        for rate in [
            -1001,
            -1000,
            -501,
            -500,
            -3,
            -1,
            0,
            1,
            2,
            125,
            250,
            399,
            400,
            500,
            699,
            700,
            800,
            999,
            1000,
            1001,
            1200,
            2 * i64::from(u32::MAX),
            i64::MIN,
            i64::MAX,
        ] {
            let observed = Q32_32::from_bits(raw).per_thousand(rate);
            let product = i128::from(raw) * i128::from(rate);
            // Independent rounding intervals in thousandths of a raw
            // unit. MIN is even so accepts its lower tie, MAX is odd.
            if product < i128::from(i64::MIN) * 1000 - 500
                || product >= i128::from(i64::MAX) * 1000 + 500
            {
                assert_eq!(observed, Err(Fault::Overflow), "{raw} * {rate}");
                rejected += 1;
                continue;
            }
            let bits = observed.unwrap().bits();
            let error = (1000 * i128::from(bits) - product).abs();
            assert!(error <= 500, "{raw} * {rate} / 1000 gave {bits}");
            if error == 500 {
                assert_eq!(bits & 1, 0, "odd tie for {raw} * {rate}");
                ties += 1;
            }
            if i64::try_from(product).is_err() {
                wide += 1;
            }
        }
    }
    eprintln!("Q32 SI scaling: {ties} ties, {wide} wide products retained, {rejected} overflows");
    assert_eq!((ties, wide, rejected), (12_020, 4_506, 12_209));
}

#[test]
fn half_selects_the_nearest_even_raw_value() {
    let mut ties = 0;
    for raw in (i64::MIN..=i64::MIN + 7)
        .chain(-65_536..=65_536)
        .chain(i64::MAX - 7..=i64::MAX)
    {
        let half = Q32_32::from_bits(raw).half().unwrap().bits();
        // In twice the output units there is no reference division or
        // overflow, including when the rounded result is +2^62.
        let error = (i128::from(raw) - 2 * i128::from(half)).abs();
        assert!(error <= 1, "raw {raw}, half {half}, error {error}");
        if error == 1 {
            ties += 1;
            assert_eq!(half % 2, 0, "odd tie for raw {raw}, half {half}");
        }
    }
    assert_eq!(ties, 65_544);
    eprintln!("Q32 halves checked 131089 raw values including {ties} ties");
}

fn finite(x: f64) -> Result<f64, Fault> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(Fault::Overflow)
    }
}

impl Scalar for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    fn of(x: Q32_32) -> Self {
        x.0 as f64 / SCALE as f64
    }
    fn quantize(self) -> Result<Q32_32, Fault> {
        let bits = (self * SCALE as f64).round_ties_even();
        if !(i64::MIN as f64..-(i64::MIN as f64)).contains(&bits) {
            return Err(Fault::Overflow);
        }
        Ok(Q32_32(bits as i64))
    }
    fn plus(self, x: Self) -> Result<Self, Fault> {
        finite(self + x)
    }
    fn minus(self, x: Self) -> Result<Self, Fault> {
        finite(self - x)
    }
    fn times(self, x: Self) -> Result<Self, Fault> {
        finite(self * x)
    }
    fn per_thousand(self, n: i64) -> Result<Self, Fault> {
        finite(self * n as f64 / 1000.)
    }
    fn over(self, x: Self) -> Result<Self, Fault> {
        if x == 0.0 {
            return Err(Fault::DivisionByZero);
        }
        finite(self / x)
    }
    fn half(self) -> Result<Self, Fault> {
        Ok(self * 0.5)
    }
}
