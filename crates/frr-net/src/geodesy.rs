//! Arc lengths for carrier build A1 step 6 (BD-0036; plan §12.6 A1).
//!
//! The plan takes a link's length from the Karney geodesic on GRS80 in mm. It
//! keeps NARN `MILES` as a source claim, and the receipt fails when the two
//! differ by more than 0.5% on more than 1% of arcs.
//!
//! A1 uses [`karney_length`] on the auxiliary sphere. The older [`length`]
//! remains available to reproduce the provisional chord approximation.
//! Both paths use integer arithmetic.
//! Vertices at 1e-9 degree map to Earth-centred coordinates in 2^-20 mm. A
//! chord longer than 10 km is bisected at the ellipsoid surface, and each
//! remaining chord `c` counts as the arc `c + c³/(24R²)`, with
//! `R = (2a + b)/3`. Angles and ratios are 2^-60 fixed point, and sine and
//! cosine are Taylor sums. Every division truncates and every shift floors.
//!
//! HYPOTHESIS behind the original approximation. Measured against a float64
//! Vincenty inverse, it is within 4 mm on every arc of the Week-0 NARN lines
//! capture (302,774 arcs, the longest 1,544 km) and within 24 mm on a single
//! 1,350 km chord.

mod inverse;
use frr_core::quantity::Mm;
pub use inverse::karney_length;

/// Vertex quantum: a vertex is `[longitude, latitude]` in 1e-9 degree.
pub const QUANTA_PER_DEGREE: i64 = 1_000_000_000;

const ONE: i128 = 1 << 60;
/// π in 2^-60, rounded half-even.
const PI: i128 = 3_622_009_729_038_561_421;
/// GRS80 semi-major axis `a` in mm.
const A_MM: i128 = 6_378_137_000;
/// `1 − e²` in 2^-60, where `e² = f(2 − f)` and `1/f = 298.257222101`.
const ONE_MINUS_E2: i128 = 1_145_203_409_918_434_181;
/// `e²` in 2^-60; with [`ONE_MINUS_E2`] it sums to exactly one.
const E2: i128 = ONE - ONE_MINUS_E2;
/// Semi-minor axis `b = a(1 − f)` in 2^-20 mm.
const B: i128 = 6_665_537_914_552_038;
/// `R²` for `R = (2a + b)/3`: `R` in 2^-20 mm, squared and shifted right 60.
const R_SQ: i128 = 38_709_404_721_262;
/// Chords longer than 10 km are bisected (2^-20 mm).
const BISECT: i128 = 10_000_000 << 20;
/// A chord longer than `a` (60° of arc) is no rail segment and is refused.
const REFUSE: i128 = A_MM << 20;
const DEG_180: i128 = 180 * QUANTA_PER_DEGREE as i128;

/// 1e-9 degree to radians in 2^-60.
fn radians(quanta: i128) -> i128 {
    quanta * PI / DEG_180
}

/// Sine and cosine in 2^-60 of an angle within ±π.
fn sin_cos(x: i128) -> (i128, i128) {
    let x2 = (x * x) >> 60;
    let (mut sin, mut term, mut k) = (x, x, 1_i128);
    while term != 0 {
        term = -((term * x2) >> 60) / ((2 * k) * (2 * k + 1));
        sin += term;
        k += 1;
    }
    let (mut cos, mut term, mut k) = (ONE, ONE, 1_i128);
    while term != 0 {
        term = -((term * x2) >> 60) / ((2 * k - 1) * (2 * k));
        cos += term;
        k += 1;
    }
    (sin, cos)
}

/// Earth-centred coordinates in 2^-20 mm of a vertex on the ellipsoid.
fn ecef([lon, lat]: [i128; 2]) -> [i128; 3] {
    let (sin_lat, cos_lat) = sin_cos(radians(lat));
    let w2 = ONE - ((E2 * ((sin_lat * sin_lat) >> 60)) >> 60);
    let inv_w = (ONE << 60) / (w2 << 60).isqrt();
    // Prime-vertical radius N = a/w.
    let n = (A_MM * inv_w) >> 40;
    let (sin_lon, cos_lon) = sin_cos(radians(lon));
    let n_cos = (n * cos_lat) >> 60;
    let z = (((n * ONE_MINUS_E2) >> 60) * sin_lat) >> 60;
    [(n_cos * cos_lon) >> 60, (n_cos * sin_lon) >> 60, z]
}

/// Same ellipsoid and angular quantization as A1. A2 uses the nearest
/// Cartesian mm (ties toward positive infinity) for proximity searches.
pub(crate) fn cartesian_mm([lon, lat]: [i64; 2]) -> Option<[i64; 3]> {
    let q = QUANTA_PER_DEGREE.unsigned_abs();
    if lon.unsigned_abs() > 180 * q || lat.unsigned_abs() > 90 * q {
        return None;
    }
    Some(ecef([i128::from(lon), i128::from(lat)]).map(|v| ((v + (1 << 19)) >> 20) as i64))
}

/// The point where the ray from the centre through `p` meets the ellipsoid.
fn surface([x, y, z]: [i128; 3]) -> [i128; 3] {
    let u = (x << 40) / A_MM;
    let v = (y << 40) / A_MM;
    let w = (z << 60) / B;
    let r = (((u * u + v * v + w * w) >> 60) << 60).isqrt();
    let k = (ONE << 60) / r;
    [(x * k) >> 60, (y * k) >> 60, (z * k) >> 60]
}

/// Surface length in 2^-20 mm between two surface points.
fn arc(p: [i128; 3], q: [i128; 3]) -> Option<i128> {
    let c = ((p[0] - q[0]).pow(2) + (p[1] - q[1]).pow(2) + (p[2] - q[2]).pow(2)).isqrt();
    if c > REFUSE {
        return None;
    }
    if c > BISECT {
        let mid = surface([(p[0] + q[0]) >> 1, (p[1] + q[1]) >> 1, (p[2] + q[2]) >> 1]);
        return Some(arc(p, mid)? + arc(mid, q)?);
    }
    let ratio = (c * c) / R_SQ;
    Some(c + ((c * ratio / 24) >> 60))
}

/// Legacy chord estimate for reproducing v1 results. Use [`karney_length`]
/// for A1. Sum a polyline's parts in mm, rounded half up. Returns `None`
/// for a vertex off the globe or a chord longer than the semi-major axis.
pub fn length(parts: &[Vec<[i64; 2]>]) -> Option<Mm> {
    let q = QUANTA_PER_DEGREE.unsigned_abs();
    let mut total: i128 = 0;
    for part in parts {
        let mut points = Vec::with_capacity(part.len());
        for &[lon, lat] in part {
            if lon.unsigned_abs() > 180 * q || lat.unsigned_abs() > 90 * q {
                return None;
            }
            points.push(ecef([i128::from(lon), i128::from(lat)]));
        }
        for pair in points.windows(2) {
            total += arc(pair[0], pair[1])?;
        }
    }
    u64::try_from((total + (1 << 19)) >> 20).ok().map(Mm::new)
}

/// Step 6's verdict over a set of arcs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LengthCheck {
    pub arcs: u64,
    /// Arcs whose geodesic length differs from the MILES claim by more than
    /// 0.5% of the claim.
    pub over: u64,
}

impl LengthCheck {
    pub fn add(&mut self, geodesic: Mm, claim: Mm) {
        self.arcs += 1;
        let (g, m) = (u128::from(geodesic.get()), u128::from(claim.get()));
        if g.abs_diff(m) * 200 > m {
            self.over += 1;
        }
    }

    /// Passes unless more than 1% of the arcs are over.
    pub fn passes(&self) -> bool {
        u128::from(self.over) * 100 <= u128::from(self.arcs)
    }
}
