//! Integer clearance of a swept, canted vehicle against a convex free-space profile.
use super::{EquipmentIssue, Evidence, VehicleBasis};

/// Coordinates from track centre and top of rail. Positive x points outward
/// on the reference curve; a negative radius mirrors the lateral throw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x_mm: i32,
    pub z_mm: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve {
    Tangent,
    /// Positive cant rotates positive vertical toward negative x.
    Arc {
        signed_radius_mm: i64,
        cant_mm: i32,
        rail_centres_mm: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clearance {
    pub evidence: Evidence,
    /// A simple, counter-clockwise convex free-space outline. An explicit
    /// repeat of the first vertex at the end is also accepted.
    pub outline: Vec<Point>,
    pub tolerance_mm: u32,
    pub curve: Curve,
}

fn vertices(p: &[Point]) -> &[Point] {
    if p.len() > 1 && p.first() == p.last() {
        &p[..p.len() - 1]
    } else {
        p
    }
}
fn edges(p: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    p.iter()
        .copied()
        .zip(p.iter().copied().cycle().skip(1))
        .take(p.len())
}
fn cross(a: Point, b: Point, c: Point) -> i128 {
    (i128::from(b.x_mm) - i128::from(a.x_mm)) * (i128::from(c.z_mm) - i128::from(a.z_mm))
        - (i128::from(b.z_mm) - i128::from(a.z_mm)) * (i128::from(c.x_mm) - i128::from(a.x_mm))
}
pub(super) fn valid_outline(p: &[Point]) -> bool {
    let p = vertices(p);
    if p.len() < 3 {
        return false;
    }
    // The full half-plane test also rejects self-crossing polygons. Repeated
    // internal vertices would describe multiple circuits of the same outline.
    let unique: std::collections::BTreeSet<_> = p.iter().map(|v| (v.x_mm, v.z_mm)).collect();
    unique.len() == p.len()
        && edges(p).all(|(a, b)| p.iter().all(|&c| cross(a, b, c) >= 0))
        && p[2..].iter().any(|&c| cross(p[0], p[1], c) > 0)
}

const SCALE: i128 = 1000; // micrometres; non-integral rotation is bounded, never rounded inward.

struct Wall {
    dx: i128,
    dz: i128,
    origin: Point,
    inset: i128,
}
pub(super) struct FreeSpace {
    walls: Vec<Wall>,
    curve: Curve,
}

fn ceiling_sqrt(s: u128) -> u128 {
    let root = s.isqrt();
    root + u128::from(root * root != s)
}

// Tight outward bounds on n / sqrt(d2), obtained without floating point.
fn bounds(n: i128, d2: u128) -> Result<(i128, i128), EquipmentIssue> {
    let squared = n
        .unsigned_abs()
        .checked_pow(2)
        .ok_or(EquipmentIssue::OutsideSupport)?;
    let (quot, rem) = (squared / d2, squared % d2);
    let root = quot.isqrt();
    let low = root as i128;
    let high = low + i128::from(rem != 0 || root * root != quot);
    Ok(if n < 0 { (-high, -low) } else { (low, high) })
}
impl FreeSpace {
    pub(super) fn new(profile: &Clearance) -> Result<Self, EquipmentIssue> {
        if !valid_outline(&profile.outline) {
            return Err(EquipmentIssue::OutsideSupport);
        }
        if let Curve::Arc {
            signed_radius_mm,
            rail_centres_mm,
            ..
        } = profile.curve
            && (signed_radius_mm == 0 || rail_centres_mm == 0)
        {
            return Err(EquipmentIssue::OutsideSupport);
        }
        let mut walls = Vec::new();
        for (a, b) in edges(vertices(&profile.outline)) {
            let dx = i128::from(b.x_mm) - i128::from(a.x_mm);
            let dz = i128::from(b.z_mm) - i128::from(a.z_mm);
            let tolerance = i128::from(profile.tolerance_mm) * SCALE;
            let squared = (tolerance * tolerance)
                .checked_mul(dx * dx + dz * dz)
                .ok_or(EquipmentIssue::OutsideSupport)?;
            walls.push(Wall {
                dx,
                dz,
                origin: a,
                inset: ceiling_sqrt(squared as u128) as i128,
            });
        }
        Ok(Self {
            walls,
            curve: profile.curve,
        })
    }

    pub(super) fn check(&self, vehicle: &VehicleBasis) -> Result<(), EquipmentIssue> {
        let (g, e, radius) = match self.curve {
            Curve::Tangent => (1i128, 0i128, None),
            Curve::Arc {
                signed_radius_mm,
                cant_mm,
                rail_centres_mm,
            } => (
                i128::from(rail_centres_mm),
                i128::from(cant_mm),
                Some(signed_radius_mm),
            ),
        };
        // Throw intervals in micrometres. Keep both ends of each rounding
        // interval so near-boundary uncertainty cannot become a false refusal.
        let throws = match radius {
            None => [(0, 0), (0, 0)],
            Some(r) => {
                let denominator = u128::from(r.unsigned_abs()) * 8;
                let b2 = u128::from(vehicle.truck_centres_mm).pow(2);
                let l2 = u128::from(vehicle.length_mm).pow(2);
                let shift = |n: u128, negative: bool| {
                    let n = n * SCALE as u128;
                    let lo = (n / denominator) as i128;
                    let hi = n.div_ceil(denominator) as i128;
                    if negative { (-hi, -lo) } else { (lo, hi) }
                };
                [shift(b2, r > 0), shift(l2 - b2, r < 0)]
            }
        };
        let norm = (g * g + e * e) as u128;
        let mut uncertain = false;
        for v in vertices(&vehicle.loaded_outline) {
            let x = i128::from(v.x_mm) * SCALE;
            let z = i128::from(v.z_mm) * SCALE;
            for (s0, s1) in throws {
                let rotated = |s: i128| -> Result<_, EquipmentIssue> {
                    Ok((
                        bounds((x + s) * g - z * e, norm)?,
                        bounds((x + s) * e + z * g, norm)?,
                    ))
                };
                let (x0, z0) = rotated(s0)?;
                let (x1, z1) = rotated(s1)?;
                let xs = [x0.0.min(x1.0), x0.1.max(x1.1)];
                let zs = [z0.0.min(z1.0), z0.1.max(z1.1)];
                for (edge, w) in self.walls.iter().enumerate() {
                    let distance = |x: i128, z: i128| {
                        w.dx * (z - i128::from(w.origin.z_mm) * SCALE)
                            - w.dz * (x - i128::from(w.origin.x_mm) * SCALE)
                    };
                    let values = [
                        distance(xs[0], zs[0]),
                        distance(xs[0], zs[1]),
                        distance(xs[1], zs[0]),
                        distance(xs[1], zs[1]),
                    ];
                    if values.iter().all(|&d| d < w.inset) {
                        return Err(EquipmentIssue::ClearanceExceeded { edge });
                    }
                    uncertain |= values.iter().any(|&d| d < w.inset);
                }
            }
        }
        if uncertain {
            Err(EquipmentIssue::OutsideSupport)
        } else {
            Ok(())
        }
    }
}
