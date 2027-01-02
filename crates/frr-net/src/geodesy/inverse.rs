//! Integer GRS80 inverse for rail segments. Karney, "Algorithms for
//! geodesics", https://arxiv.org/pdf/1109.4448, equations 6–9. We solve
//! the auxiliary longitude equation on the short branch and integrate
//! I1 and I3 directly. A1 already rejects chords longer than a, so this
//! is deliberately not an inverse for near-antipodal pairs.
//!
//! Angles (radians), ratios, nodes and weights use 60 fractional bits.
//! Rounding the final path sum once avoids accumulating whole-millimetre
//! errors on dense source geometry. No host trigonometry or floating point.

use super::{A_MM, DEG_180, E2, Mm, ONE, PI, radians, sin_cos};

// f = 10^9 / 298257222101. EP2 = f(2-f) / (1-f)^2. Nearest integer.
const F: i128 = 3_865_527_535_210_627;
const RATIO: i128 = ONE - F;
const EP2: i128 = 7_770_110_762_678_194;

fn mul(x: i128, y: i128) -> i128 {
    (x * y + ONE / 2) >> 60
}

#[derive(Clone, Copy)]
struct Vertex {
    lon: i128,
    sin: i128,
    cos: i128,
}

impl Vertex {
    fn new([lon, lat]: [i64; 2]) -> Option<Self> {
        let (lon, lat) = (i128::from(lon), i128::from(lat));
        if lon.abs() > DEG_180 || lat.abs() > DEG_180 / 2 {
            return None;
        }
        // Reduced latitude beta, including the exact poles. Normalize the
        // pair together to retain precision on sub-millimetre segments.
        let (s, c) = if lat.abs() == DEG_180 / 2 {
            (ONE, 0)
        } else {
            sin_cos(radians(lat.abs()))
        };
        let s = mul(s, RATIO);
        let norm = (s * s + c * c).isqrt();
        Some(Self {
            lon,
            sin: lat.signum() * ((s * ONE + norm / 2) / norm),
            cos: (c * ONE + norm / 2) / norm,
        })
    }
}

// atan2(s, c) with c positive. Quartering the angle makes the alternating
// series converge rapidly even at the longest accepted chord.
fn angle(s: i128, c: i128) -> i128 {
    let x = s * ONE / (ONE + c + (2 * ONE * (ONE + c)).isqrt());
    let square = mul(x, x);
    let (mut sum, mut term, mut k) = (x, x, 1);
    while term != 0 {
        term = mul(term, -square);
        k += 2;
        sum += term / k;
    }
    4 * sum
}

// Symmetric Gauss–Legendre quadrature. Each entry is a positive root x of
// P_n and the weight for the *mean*, 1 / ((1-x^2) P'_n(x)^2), in Q60.
// Both signs have the same weight. Each set sums to exactly one in Q60.
fn nodes(sigma: i128) -> &'static [(i128, i128)] {
    if sigma <= ONE / 512 {
        &[(665_639_541_039_271_463, 576_460_752_303_423_488)]
    } else if sigma <= ONE / 8 {
        &[
            (992_822_572_034_605_699, 200_524_665_720_327_524),
            (391_971_456_307_658_505, 375_936_086_583_095_964),
        ]
    } else {
        &[
            (1_122_837_780_204_448_741, 38_433_413_297_266_936),
            (997_350_158_303_328_610, 86_152_837_164_105_300),
            (783_305_901_727_599_582, 126_294_689_355_383_569),
            (499_670_869_889_169_126, 155_221_695_583_715_267),
            (171_640_426_896_052_026, 170_358_116_902_952_416),
        ]
    }
}

// sin(beta) is the height on the auxiliary sphere. On a great circle
// it is a sinusoid. Center it on the arc to avoid losing the difference
// of adjacent latitudes, then use k^2 sin^2(t) = e'^2 sin^2(beta(t)).
fn integrals(a: i128, b: i128, sin: i128, cos: i128) -> (i128, i128) {
    let sigma = angle(sin, cos);
    let half_cos = ((ONE + cos) * ONE / 2).isqrt();
    let midpoint = (a + b) * ONE / (2 * half_cos);
    let slope = (b - a) * half_cos / sin;
    let (mut i1, mut i3) = (0, 0);
    for &(x, weight) in nodes(sigma) {
        let (s, c) = sin_cos(mul(sigma, x) / 2);
        let (base, change) = (mul(midpoint, c), mul(slope, s));
        for height in [base + change, base - change] {
            let rate = ((ONE + mul(EP2, mul(height, height))) * ONE).isqrt();
            let correction = (ONE + RATIO) * ONE / (ONE + mul(RATIO, rate));
            i1 += mul(weight, rate);
            i3 += mul(weight, correction);
        }
    }
    (mul(sigma, i1), mul(sigma, i3))
}

// Return Q60 millimetres. Order the endpoints by reduced latitude so
// reversing the source polyline performs the same integer operations.
fn segment(p: Vertex, q: Vertex) -> Option<i128> {
    let (p, q) = if p.sin <= q.sin { (p, q) } else { (q, p) };
    let longitude = (p.lon - q.lon).abs();
    let lambda = radians(longitude.min(2 * DEG_180 - longitude));
    let mut omega = lambda;
    for step in 0..16 {
        let (s, c) = if omega <= PI / 2 {
            sin_cos(omega)
        } else {
            let (s, c) = sin_cos(PI - omega);
            (s, -c)
        };
        let along = mul(q.cos, c);
        let cos = mul(p.sin, q.sin) + mul(p.cos, along);
        if step == 0 {
            // At the original longitude, scale the auxiliary sphere's
            // vertical chord component by b/a to get the ECEF chord.
            let z = q.sin - p.sin;
            let chord_sq = 2 * (ONE - cos) - mul(E2, mul(z, z));
            if chord_sq > ONE {
                return None;
            }
        }
        let east = mul(q.cos, s);
        let north = mul(p.cos, q.sin) - mul(p.sin, along);
        let sin = (east * east + north * north).isqrt();
        if sin == 0 {
            return Some(0);
        }
        let sin_alpha0 = p.cos * east / sin;
        let (i1, i3) = integrals(p.sin, q.sin, sin, cos);
        let next = lambda + mul(mul(F, sin_alpha0), i3);
        // On the accepted short branch the correction is small. Refuse
        // nonconvergence rather than reverting to a chord estimate.
        if (next - omega).abs() <= 4 {
            return Some(mul(RATIO, i1) * A_MM);
        }
        omega = next;
    }
    None
}

/// Sum the ellipsoidal segments of each part, then round the full arc
/// to millimetres, half up. Parts are disconnected. Invalid coordinates,
/// off-domain chords, nonconvergence and unrepresentable sums fail closed.
pub fn karney_length(parts: &[Vec<[i64; 2]>]) -> Option<Mm> {
    let mut total = 0_i128;
    for part in parts {
        let mut prior = None;
        for &coords in part {
            let point = Vertex::new(coords)?;
            if let Some(p) = prior {
                total = total.checked_add(segment(p, point)?)?;
            }
            prior = Some(point);
        }
    }
    u64::try_from(total.checked_add(ONE / 2)? >> 60)
        .ok()
        .map(Mm::new)
}
