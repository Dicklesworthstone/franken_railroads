//! A pair of involute gears: the shape of their teeth, where they touch and what each contact carries.
//!
//! The flanks, base circles, contact ratio and interference checks are `fs_machine::gears`. The
//! root fillet is the curve the cutting rack leaves, which FrankenSim does not trace.

use fs_machine::MachineFrameSpec;
use fs_machine::gears::{
    InvoluteGearSpec, InvoluteMeshGeometry, InvolutePairSpec, analyze_involute_pair, involute_fn,
};
use std::f64::consts::{PI, TAU};

/// Radius of the rounded corner of the cutting rack, in modules (ISO 53 profile A).
const RACK_TIP: f64 = 0.38;
/// Gear steel.
pub(crate) const YOUNG: f64 = 206e9;
pub(crate) const POISSON: f64 = 0.3;

/// What the page asks for.
#[derive(Debug, Clone, Copy)]
pub struct Order {
    pub pinion_teeth: usize,
    pub wheel_teeth: usize,
    pub module_m: f64,
    pub pressure_deg: f64,
    pub pinion_shift: f64,
    pub wheel_shift: f64,
    pub face_m: f64,
    /// Free play along the pitch circle.
    pub backlash_m: f64,
}

pub struct Gears {
    pub pair: InvolutePairSpec,
    pub mesh: InvoluteMeshGeometry,
}

/// One pair of teeth in contact.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    /// From the pinion's centre, with the wheel's centre along +x.
    pub at: [f64; 2],
    /// Newtons along the line of action.
    pub load_n: f64,
    /// How far through its engagement this pair is, from 0 to 1.
    pub through: f64,
    /// The pinion's tooth, counted anticlockwise from the one that was on the line of centres.
    pub tooth: i32,
}

impl Gears {
    pub fn new(o: Order) -> Result<Self, String> {
        let gear = |id: &str, teeth, shift| InvoluteGearSpec {
            id: id.into(),
            frame: MachineFrameSpec::default(),
            teeth,
            module_m: o.module_m,
            pressure_angle_rad: o.pressure_deg.to_radians(),
            profile_shift: shift,
            addendum_coeff: 1.0,
            dedendum_coeff: 1.25,
            face_width_m: o.face_m,
            is_internal: false,
        };
        let pair = InvolutePairSpec {
            pinion: gear("pinion", o.pinion_teeth, o.pinion_shift),
            wheel: gear("wheel", o.wheel_teeth, o.wheel_shift),
            center_distance_override_m: None,
            center_distance_tol_m: 0.0,
            tooth_thinning_m: o.backlash_m,
        };
        let mesh = analyze_involute_pair(&pair).map_err(|e| format!("{e:?}"))?;
        Ok(Self { pair, mesh })
    }

    pub(crate) fn gear(&self, wheel: bool) -> &InvoluteGearSpec {
        if wheel {
            &self.pair.wheel
        } else {
            &self.pair.pinion
        }
    }

    /// Each of the four flanks in a mesh gives up a quarter of the free play.
    fn thinning(&self, g: &InvoluteGearSpec) -> f64 {
        0.25 * self.pair.tooth_thinning_m / g.pitch_radius_m()
    }

    /// Half the angle one tooth fills at radius `r`, after thinning for the free play.
    pub(crate) fn half_tooth(&self, g: &InvoluteGearSpec, r: f64) -> f64 {
        let z = g.teeth as f64;
        let pitch = PI / (2.0 * z) + 2.0 * g.profile_shift * g.pressure_angle_rad.tan() / z;
        let here = (g.base_radius_m() / r).min(1.0).acos();
        pitch - self.thinning(g) + involute_fn(g.pressure_angle_rad) - involute_fn(here)
    }

    /// One side of one tooth, from the middle of the gap below it to its tip, as (radius, angle)
    /// about the tooth's centre line. The fillet is the envelope of the rack's rounded corner.
    pub(crate) fn side(
        &self,
        g: &InvoluteGearSpec,
        flank: usize,
        fillet: usize,
    ) -> Result<Vec<[f64; 2]>, String> {
        let (m, r, a) = (g.module_m, g.pitch_radius_m(), g.pressure_angle_rad);
        let (rb, tip) = (g.base_radius_m(), g.tip_radius_m());
        let round = RACK_TIP * m;
        // The corner's centre: how far below the pitch line, and across from the rack tooth's middle.
        let deep = (g.dedendum_coeff - g.profile_shift) * m - round;
        let across =
            PI * m / 4.0 - g.dedendum_coeff * m * a.tan() - round * ((1.0 - a.sin()) / a.cos());
        let gap = PI / g.teeth as f64;
        let thin = self.thinning(g);
        let mut out = Vec::with_capacity(flank + fillet + 2);
        for i in 0..=fillet {
            // The direction from the corner's centre to the point it is cutting, straight down first.
            let lean = (PI / 2.0 - a) * i as f64 / fillet as f64;
            let (s, c) = lean.sin_cos();
            // The rack has rolled until the common normal passes through the pitch point.
            let roll = deep * s / c;
            let (px, py) = (roll + round * s, r - deep - round * c);
            let turn = (across - roll) / r;
            // The gap's middle is half a pitch from the tooth's.
            out.push([px.hypot(py), gap - turn - px.atan2(py) - thin]);
        }
        let start = out.last().map_or(rb, |p| p[0]).max(rb);
        let from = ((start / rb).powi(2) - 1.0).max(0.0).sqrt();
        let to = ((tip / rb).powi(2) - 1.0).max(0.0).sqrt();
        for i in 0..=flank {
            let t = from + (to - from) * i as f64 / flank as f64;
            let ([x, y], _) = g.involute_flank_point(t).map_err(|e| format!("{e:?}"))?;
            let radius = x.hypot(y);
            out.push([radius, self.half_tooth(g, radius)]);
        }
        Ok(out)
    }

    /// The whole gear as one closed outline, x and y in turn, with a tooth centred on angle 0.
    pub fn outline(&self, wheel: bool, flank: usize, fillet: usize) -> Result<Vec<f64>, String> {
        let g = self.gear(wheel);
        let side = self.side(g, flank.max(2), fillet.max(2))?;
        let mut out = Vec::with_capacity(side.len() * 4 * g.teeth);
        for i in 0..g.teeth {
            let middle = TAU * i as f64 / g.teeth as f64;
            let rise = side.iter().map(|&[r, a]| (r, middle - a));
            let fall = side.iter().rev().map(|&[r, a]| (r, middle + a));
            for (r, a) in rise.chain(fall) {
                out.extend([r * a.cos(), r * a.sin()]);
            }
        }
        Ok(out)
    }

    /// The pairs in contact when the pinion has turned by `angle` from having a tooth on the line of
    /// centres, and the share of the torque each carries. Angles and the motor's torque on the pinion
    /// are positive anticlockwise, and the sign of the torque says which flanks touch.
    pub fn contacts(&self, angle: f64, torque_nm: f64) -> Vec<Contact> {
        if torque_nm == 0.0 || !torque_nm.is_finite() || !angle.is_finite() {
            return Vec::new();
        }
        let side = torque_nm.signum();
        let g = &self.pair.pinion;
        let (rb, pb) = (g.base_radius_m(), g.base_pitch_m());
        let w = self.mesh.working_pressure_angle_rad;
        let (sin, cos) = w.sin_cos();
        let long = self.mesh.path_of_contact_m;
        // Distances along the line of action are from where it leaves the pinion's base circle.
        let last = (g.tip_radius_m().powi(2) - rb * rb).sqrt();
        let first = last - long;
        // Where the loaded flank of the tooth on the line of centres meets that line.
        let flank = self.half_tooth(g, g.pitch_radius_m()) + involute_fn(g.pressure_angle_rad);
        let mine = rb * (side * angle + flank + w);
        let mut found: Vec<(f64, f64, f64)> = Vec::new();
        // The teeth ahead of the one on the line of centres touch further along.
        let mut ahead = -((mine - first) / pb).floor();
        while mine + ahead * pb <= last {
            let s = mine + ahead * pb;
            found.push((s, self.pair_stiffness(s), ahead));
            ahead += 1.0;
        }
        let whole: f64 = found.iter().map(|f| f.1).sum();
        let force = torque_nm.abs() / rb;
        let place = |(s, k, ahead): (f64, f64, f64)| Contact {
            at: [rb * cos + s * sin, side * (s * cos - rb * sin)],
            load_n: force * k / whole,
            through: (s - first) / long,
            tooth: (side * ahead) as i32,
        };
        found.into_iter().map(place).collect()
    }

    /// Stiffness of one pair touching at `s` along the line of action, by the energy method:
    /// bending, shear and direct compression of each tooth as cut, with the Hertz line contact.
    fn pair_stiffness(&self, s: f64) -> f64 {
        let (p, g) = (&self.pair.pinion, &self.pair.wheel);
        let line = self.mesh.working_center_distance_m * self.mesh.working_pressure_angle_rad.sin();
        let face = p.face_width_m.min(g.face_width_m);
        let hertz = 4.0 * (1.0 - POISSON * POISSON) / (PI * YOUNG * face);
        1.0 / (hertz + self.give(p, s, face) + self.give(g, line - s, face))
    }

    /// Metres of give per newton of one tooth loaded where the line of action is `s` from its base circle.
    fn give(&self, g: &InvoluteGearSpec, s: f64, face: f64) -> f64 {
        const SLICES: u32 = 24;
        let rb = g.base_radius_m();
        let r = rb.hypot(s);
        let half = self.half_tooth(g, r);
        // The load's angle to the tooth's width at the point it presses on.
        let (sin, cos) = ((s / rb).atan() - half).sin_cos();
        let (up, wide) = (r * half.cos(), r * half.sin());
        let root = g.root_radius_m();
        let shear = YOUNG / (2.0 * (1.0 + POISSON));
        let step = (up - root) / f64::from(SLICES);
        let mut out = 0.0;
        for i in 0..SLICES {
            let y = root + (f64::from(i) + 0.5) * step;
            let thick = 2.0 * y * self.half_tooth(g, y).sin();
            let (area, inertia) = (face * thick, face * thick.powi(3) / 12.0);
            let bend = cos * (up - y) - sin * wide;
            out += (bend * bend / (YOUNG * inertia)
                + 1.2 * cos * cos / (shear * area)
                + sin * sin / (YOUNG * area))
                * step;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The simulator's gears: 83 teeth on the axle, 20 on the motor (tools/public_rail/drivetrain.js).
    const DRIVE: Order = Order {
        pinion_teeth: 20,
        wheel_teeth: 83,
        module_m: 0.008,
        pressure_deg: 20.0,
        pinion_shift: 0.0,
        wheel_shift: 0.0,
        face_m: 0.112,
        backlash_m: 0.0006,
    };

    /// How deep a point is inside an outline (positive) or outside it (negative).
    fn depth(outline: &[[f64; 2]], p: [f64; 2]) -> f64 {
        let (mut inside, mut near) = (false, f64::INFINITY);
        for (i, a) in outline.iter().enumerate() {
            let b = outline[(i + 1) % outline.len()];
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / dy * dx {
                inside = !inside;
            }
            let t =
                (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            near = near.min((p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy));
        }
        if inside { near } else { -near }
    }
    fn placed(flat: &[f64], turn: f64, x: f64) -> Vec<[f64; 2]> {
        let (s, c) = turn.sin_cos();
        flat.chunks_exact(2)
            .map(|p| [x + p[0] * c - p[1] * s, p[0] * s + p[1] * c])
            .collect()
    }

    #[test]
    fn sides_run_from_the_root_to_the_tip_without_a_step() {
        let g = Gears::new(DRIVE).unwrap();
        for wheel in [false, true] {
            let gear = g.gear(wheel);
            let side = g.side(gear, 12, 8).unwrap();
            assert!(
                (side[0][0] - gear.root_radius_m()).abs() < 1e-9,
                "{} {}",
                side[0][0],
                gear.root_radius_m()
            );
            assert!((side[side.len() - 1][0] - gear.tip_radius_m()).abs() < 1e-9);
            for w in side.windows(2) {
                assert!(
                    w[1][0] >= w[0][0] - 1e-9 && w[1][1] <= w[0][1] + 1e-9,
                    "{w:?}"
                );
            }
            // Where the fillet hands over to the involute the two curves share a point.
            let (a, b) = (side[8], side[9]);
            let step = (b[0] - a[0]).hypot((b[1] - a[1]) * a[0]);
            println!("hand-over step of the {}: {:.2} um", gear.id, step * 1e6);
            assert!(step < 5e-5, "{a:?} {b:?}");
        }
    }

    #[test]
    fn teeth_touch_where_the_solver_says_and_nowhere_overlap() {
        let g = Gears::new(DRIVE).unwrap();
        let (pinion, wheel) = (
            g.outline(false, 24, 12).unwrap(),
            g.outline(true, 24, 12).unwrap(),
        );
        let centers = g.mesh.working_center_distance_m;
        let ratio = 20.0 / 83.0;
        // The wheel has a gap on the line of centres when the pinion has a tooth there.
        let rest = PI - PI / 83.0;
        // Half the free play, taken up by turning the wheel until the loaded flanks meet.
        let taken = 0.5 * DRIVE.backlash_m / g.pair.wheel.pitch_radius_m();
        let arm = g.pair.pinion.base_radius_m();
        let (mut deepest, mut farthest) = (f64::NEG_INFINITY, 0.0_f64);
        for torque in [2000.0, -2000.0] {
            for i in 0..40 {
                let angle = TAU / 20.0 * f64::from(i) / 40.0;
                let a = placed(&pinion, angle, 0.0);
                let b = placed(
                    &wheel,
                    rest - angle * ratio + torque.signum() * taken,
                    centers,
                );
                for &p in a.iter().filter(|p| p[0] > 0.05) {
                    deepest = deepest.max(depth(&b, p));
                }
                let contacts = g.contacts(angle, torque);
                assert!((1..=2).contains(&contacts.len()));
                for c in &contacts {
                    farthest = farthest
                        .max(depth(&a, c.at).abs())
                        .max(depth(&b, c.at).abs());
                }
                let carried: f64 = contacts.iter().map(|c| c.load_n * arm).sum();
                assert!((carried - torque.abs()).abs() < 1e-6 * torque.abs());
            }
        }
        println!(
            "deepest overlap {:.2} um, farthest contact from a flank {:.2} um",
            deepest * 1e6,
            farthest * 1e6
        );
        assert!(deepest < 1e-5 && farthest < 1e-5);
    }

    #[test]
    fn stiffness_is_near_frankensims_simplified_formula() {
        use fs_machine::gears::{
            GearMaterialElastic, evaluate_simplified_weber_banaschek_stiffness,
        };
        let g = Gears::new(DRIVE).unwrap();
        let steel = GearMaterialElastic {
            youngs_modulus_pa: YOUNG,
            poisson_ratio: POISSON,
        };
        let theirs =
            evaluate_simplified_weber_banaschek_stiffness(&g.pair, steel, 64, &mut || false)
                .unwrap();
        let pitch = g.pair.pinion.base_radius_m() * g.mesh.working_pressure_angle_rad.tan();
        let (ours, k) = (
            g.pair_stiffness(pitch),
            theirs.single_tooth_pitch_stiffness_n_per_m,
        );
        println!("one pair at the pitch point: {ours:.3e} N/m here, {k:.3e} N/m by the trapezoid");
        assert!(ours / k > 0.5 && ours / k < 2.0);
    }

    #[test]
    fn a_pair_that_cannot_mesh_is_refused() {
        assert!(
            Gears::new(Order {
                module_m: -1.0,
                ..DRIVE
            })
            .is_err()
        );
        assert!(
            Gears::new(Order {
                pinion_teeth: 3,
                ..DRIVE
            })
            .is_err()
        );
    }
}
