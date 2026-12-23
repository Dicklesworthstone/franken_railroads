//! Stress inside a gear's teeth, from FrankenSim's plane-strain elasticity (`fs_solid::linear`).
//!
//! Three neighbouring teeth and the rim under them are meshed on their true outline, held where the rim
//! is mounted, and pushed on the middle tooth by one newton per metre of face at places spread along
//! its working flank. Steel this far below yield answers in proportion, so the page adds these fields up
//! with the load each contact carries at that moment. The push is spread over a third of a module, wider
//! than the real contact, so the thin skin of high pressure right under a contact is not resolved.

use crate::gears::{Gears, POISSON, YOUNG};
use fs_exec::{Budget, CancelGate, Cx, ExecMode, StreamKey};
use fs_solid::linear::{Formulation, LinearProblem, PlaneKind};
use fs_solid::mesh2::{Mesh2, Patch};
use std::f64::consts::PI;
use std::ops::Range;

const TEETH: usize = 3;
/// Half the width of the push along the flank, in modules.
const SPREAD: f64 = 0.35;

/// How finely to mesh, where the rim is held, and how many places to push.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub across: usize,
    pub fillet: usize,
    pub flank: usize,
    pub down: usize,
    pub inner_m: f64,
    pub places: usize,
}

pub struct Fields {
    /// Nodes across one tooth, and rows of them from the held edge of the rim to the tip.
    pub columns: usize,
    pub rows: usize,
    /// The row that starts on the floor of the gaps. Rows above it belong to one tooth only.
    pub floor: usize,
    /// x and y of one pitch's nodes, row by row, with the tooth along +x.
    pub nodes: Vec<f64>,
    /// Stress xx, yy and xy in pascals for each N/m, over places, rows, the three teeth and columns.
    /// Its axes are those of the middle tooth, whose anticlockwise flank is the one pushed.
    pub stress: Vec<f32>,
    /// How far the solve is from balancing the push, as a share of it, at worst.
    pub unbalanced: f64,
}

fn context<R>(run: impl FnOnce(&Cx<'_>) -> R) -> R {
    let gate = CancelGate::new_clock_free();
    let pool = fs_alloc::ArenaPool::new(fs_alloc::ArenaConfig::default());
    pool.scope(|arena| {
        let key = StreamKey {
            seed: 0,
            kernel_id: 1,
            tile: 0,
            iteration: 0,
        };
        run(&Cx::new(
            &gate,
            arena,
            key,
            Budget::INFINITE,
            ExecMode::Deterministic,
        ))
    })
}

impl Gears {
    /// Radius and outward normal's angle where a contact `through` its engagement touches this gear,
    /// about the tooth's own centre line.
    fn touch(&self, wheel: bool, through: f64) -> ([f64; 2], f64) {
        let g = self.gear(wheel);
        let (one, two) = (
            self.pair.pinion.base_radius_m(),
            self.pair.wheel.base_radius_m(),
        );
        let long = self.mesh.path_of_contact_m;
        let last = (self.pair.pinion.tip_radius_m().powi(2) - one * one).sqrt();
        let s = last - long + through * long;
        let whole = (one + two) * self.mesh.working_pressure_angle_rad.tan();
        let rb = g.base_radius_m();
        let r = rb
            .hypot(if wheel { whole - s } else { s })
            .min(g.tip_radius_m());
        let a = self.half_tooth(g, r);
        (
            [r * a.cos(), r * a.sin()],
            a + PI / 2.0 - (rb / r).min(1.0).acos(),
        )
    }

    /// Only the pushes numbered in `which` are solved, so that threads can share them out.
    pub fn tooth_fields(
        &self,
        wheel: bool,
        o: Grid,
        which: Range<usize>,
    ) -> Result<Fields, String> {
        let g = self.gear(wheel);
        if o.across < 4
            || o.flank < 4
            || o.fillet < 2
            || o.down < 1
            || o.places < 2
            || which.end > o.places
        {
            return Err(format!("Mesh too coarse: {o:?}"));
        }
        let half = PI / g.teeth as f64;
        let side = self.side(g, o.flank, o.fillet)?;
        let root = side[0][0];
        if !(o.inner_m > 0.0 && o.inner_m < root - g.module_m) {
            return Err(format!(
                "The rim must reach at least a module below its {root} m roots"
            ));
        }
        // The middle of the gap, then up the fillet and the flank. The two curves share a point.
        let mut edge = vec![[root, half]];
        edge.extend(
            side.iter()
                .enumerate()
                .filter(|(i, _)| *i != o.fillet + 1)
                .map(|(_, p)| *p),
        );
        let (up, columns) = (edge.len() - 1, o.across + 1);
        let rows = o.down + up + 1;
        // Rows sag towards the rim in the tooth's middle, so that no cell is squashed on the gap's floor.
        let dip = g.module_m.min(0.45 * (root - o.inner_m));
        let place = |i: usize, j: usize| {
            let even = 2.0 * i as f64 / o.across as f64 - 1.0;
            let x = 0.2 * even + 0.8 * (PI / 2.0 * even).sin();
            let sag = dip * (1.0 - x * x);
            if j < o.down {
                let t = j as f64 / o.down as f64;
                (o.inner_m + t * (root - sag - o.inner_m), x * half)
            } else {
                let q = j - o.down;
                let [r, a] = edge[q];
                (r - sag * (1.0 - q as f64 / up as f64), x * a)
            }
        };
        let mut nodes = Vec::new();
        // Neighbouring teeth share the nodes on the line between them, up to the floor of the gap.
        let mut ids = vec![usize::MAX; TEETH * rows * columns];
        let at = |t: usize, j: usize, i: usize| (t * rows + j) * columns + i;
        for t in 0..TEETH {
            for j in 0..rows {
                for i in 0..columns {
                    ids[at(t, j, i)] = if i == 0 && t > 0 && j <= o.down {
                        ids[at(t - 1, j, o.across)]
                    } else {
                        let (r, a) = place(i, j);
                        let a = a + 2.0 * half * (t as f64 - 1.0);
                        nodes.push([r * a.cos(), r * a.sin()]);
                        nodes.len() - 1
                    };
                }
            }
        }
        let mut elems = Vec::new();
        for t in 0..TEETH {
            for j in 0..rows - 1 {
                for i in 0..o.across {
                    elems.push(vec![
                        ids[at(t, j, i)],
                        ids[at(t, j + 1, i)],
                        ids[at(t, j + 1, i + 1)],
                        ids[at(t, j, i + 1)],
                    ]);
                }
            }
        }
        let held = (0..TEETH).flat_map(|t| (0..o.across).map(move |i| (t, i)));
        let held = held
            .map(|(t, i)| (ids[at(t, 0, i)], ids[at(t, 0, i + 1)]))
            .collect();
        let pushed: Vec<_> = (o.down..rows - 1)
            .map(|j| (ids[at(1, j, o.across)], ids[at(1, j + 1, o.across)]))
            .collect();
        let mesh = Mesh2 {
            nodes,
            elems,
            patches: vec![(Patch::Bottom, held), (Patch::Right, pushed.clone())],
        };

        let mut stress = Vec::with_capacity(which.len() * rows * TEETH * columns * 3);
        let mut unbalanced = 0.0_f64;
        let still = |_: f64, _: f64| [0.0, 0.0];
        let wide = SPREAD * g.module_m;
        for k in which {
            let ([x0, y0], facing) = self.touch(wheel, k as f64 / (o.places - 1) as f64);
            let shape = |x: f64, y: f64| {
                let d = (x - x0).hypot(y - y0) / wide;
                if d < 1.0 {
                    0.5 * (1.0 + (PI * d).cos())
                } else {
                    0.0
                }
            };
            // The same two points on each edge that the solver integrates the push with.
            let gauss = 0.5 / 3.0_f64.sqrt();
            let whole: f64 = pushed
                .iter()
                .map(|&(a, b)| {
                    let (p, q) = (mesh.nodes[a], mesh.nodes[b]);
                    let long = (q[0] - p[0]).hypot(q[1] - p[1]);
                    [0.5 - gauss, 0.5 + gauss]
                        .iter()
                        .map(|s| {
                            0.5 * long * shape(p[0] + s * (q[0] - p[0]), p[1] + s * (q[1] - p[1]))
                        })
                        .sum::<f64>()
                })
                .sum();
            if whole <= 0.0 {
                return Err("The mesh is too coarse to carry the push".into());
            }
            let push = |x: f64, y: f64| {
                let p = -shape(x, y) / whole;
                [p * facing.cos(), p * facing.sin()]
            };
            let problem = LinearProblem {
                mesh: &mesh,
                youngs: YOUNG,
                poisson: POISSON,
                plane: PlaneKind::Strain,
                formulation: Formulation::BBar,
                body_force: None,
                dirichlet: vec![(Patch::Bottom, &still)],
                traction: vec![(Patch::Right, &push)],
                symmetry: Vec::new(),
            };
            let moved = problem.solve().map_err(|e| format!("{e:?}"))?;
            let found = context(|cx| problem.response(&moved, cx)).map_err(|e| format!("{e:?}"))?;
            let mut held = [facing.cos(), facing.sin()];
            for &(row, newtons) in &found.support_reactions_n_m {
                held[row % 2] -= newtons;
            }
            unbalanced = unbalanced.max(held[0].hypot(held[1]));
            // Carry the four inner samples of each cell out to its corners and average where cells meet.
            let (mut sum, mut met) = (
                vec![[0.0_f64; 3]; mesh.nodes.len()],
                vec![0.0_f64; mesh.nodes.len()],
            );
            let (near, mid, far) = (1.0 + 0.75_f64.sqrt(), -0.5, 1.0 - 0.75_f64.sqrt());
            for (cell, samples) in mesh.elems.iter().zip(found.quadrature.chunks_exact(4)) {
                for (c, &node) in cell.iter().enumerate() {
                    for (s, sample) in samples.iter().enumerate() {
                        let w = [near, mid, far, mid][(s + 4 - c) % 4];
                        for (to, from) in [0, 1, 3].into_iter().enumerate() {
                            sum[node][to] += w * sample.stress_pa[from];
                        }
                    }
                    met[node] += 1.0;
                }
            }
            for j in 0..rows {
                for t in 0..TEETH {
                    for i in 0..columns {
                        let node = ids[at(t, j, i)];
                        stress.extend(sum[node].map(|v| (v / met[node]) as f32));
                    }
                }
            }
        }
        let nodes = (0..rows)
            .flat_map(|j| (0..columns).map(move |i| (i, j)))
            .flat_map(|(i, j)| {
                let (r, a) = place(i, j);
                [r * a.cos(), r * a.sin()]
            })
            .collect();
        Ok(Fields {
            columns,
            rows,
            floor: o.down,
            nodes,
            stress,
            unbalanced,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gears::Order;

    const DRIVE: Order = Order {
        pinion_teeth: 20,
        wheel_teeth: 83,
        module_m: 0.008,
        pressure_deg: 20.0,
        pinion_shift: 0.0,
        wheel_shift: 0.0,
        face_m: 0.14,
        backlash_m: 0.0006,
    };
    const GRID: Grid = Grid {
        across: 16,
        fillet: 8,
        flank: 9,
        down: 4,
        inner_m: 0.046,
        places: 3,
    };

    /// The largest tension in the fillet under the pushed flank of the middle tooth, per N/m.
    fn root_pull(f: &Fields, o: Grid, place: usize) -> f64 {
        let mut most = 0.0_f64;
        for j in f.floor..=f.floor + o.fillet + 1 {
            let k = ((place * f.rows + j) * 3 + 1) * f.columns + f.columns - 1;
            let [x, y, s] = [0, 1, 2].map(|c| f64::from(f.stress[3 * k + c]));
            most = most.max(0.5 * (x + y) + (0.25 * (x - y).powi(2) + s * s).sqrt());
        }
        most
    }

    #[test]
    fn the_rim_holds_back_all_of_the_push() {
        let g = Gears::new(DRIVE).unwrap();
        for (wheel, inner_m) in [(false, 0.046), (true, 0.3)] {
            let f = g
                .tooth_fields(wheel, Grid { inner_m, ..GRID }, 0..GRID.places)
                .unwrap();
            println!(
                "wheel {wheel}: {} nodes a tooth, out of balance by {:.2e}",
                f.columns * f.rows,
                f.unbalanced
            );
            assert!(f.unbalanced < 1e-6);
            assert_eq!(f.stress.len(), 3 * 3 * f.columns * f.rows * GRID.places);
        }
    }

    /// Root stress by the design formula: Lewis's beam, less the push's own compression, times the stress
    /// concentration Dolan and Broghamer measured in photoelastic models. Budynas and Nisbett, Shigley's
    /// Mechanical Engineering Design, equation 14-9, which is for 20 degree teeth cut like these.
    fn by_design(g: &Gears, wheel: bool, through: f64) -> f64 {
        let spec = g.gear(wheel);
        let ([x, y], facing) = g.touch(wheel, through);
        // Where the line of the push crosses the middle of the tooth, and the section it bends most.
        let top = x - y / facing.tan();
        let (h, t) = g.side(spec, 4, 200).unwrap()[..=200]
            .iter()
            .map(|[r, a]| (top - r * a.cos(), 2.0 * r * a.sin()))
            .max_by(|p, q| (p.0 / p.1.powi(2)).total_cmp(&(q.0 / q.1.powi(2))))
            .unwrap();
        let (rf, b, phi) = (
            0.38 * spec.module_m,
            1.25 * spec.module_m,
            20.0_f64.to_radians(),
        );
        let r = rf + (b - rf).powi(2) / (spec.pitch_radius_m() + b - rf);
        let k = 0.458_366_2 * phi;
        let kf = 0.34 - k + (t / r).powf(0.316 - k) * (t / h).powf(0.29 + k);
        kf * (6.0 * h * facing.sin() / t.powi(2) - facing.cos() / t)
    }

    #[test]
    fn a_tooth_pushed_at_its_tip_is_stressed_as_the_design_formula_says() {
        let g = Gears::new(DRIVE).unwrap();
        for (wheel, inner_m, tip) in [(false, 0.046, 2), (true, 0.3, 0)] {
            let grid = Grid { inner_m, ..GRID };
            let f = g.tooth_fields(wheel, grid, tip..tip + 1).unwrap();
            let (found, formula) = (
                root_pull(&f, grid, 0),
                by_design(&g, wheel, tip as f64 / 2.0),
            );
            println!(
                "wheel {wheel}: root stress {found:.0} by elasticity, {formula:.0} by the formula, Pa per N/m"
            );
            assert!((found / formula - 1.0).abs() < 0.15, "{}", found / formula);
        }
    }

    #[test]
    fn a_finer_mesh_changes_little() {
        let g = Gears::new(DRIVE).unwrap();
        let fine = Grid {
            across: 32,
            fillet: 16,
            flank: 18,
            down: 8,
            ..GRID
        };
        let (a, b) = (
            g.tooth_fields(false, GRID, 0..GRID.places).unwrap(),
            g.tooth_fields(false, fine, 0..GRID.places).unwrap(),
        );
        let (a, b) = (root_pull(&a, GRID, 2), root_pull(&b, fine, 2));
        println!("root stress {a:.0} on the page's mesh, {b:.0} on one twice as fine");
        assert!((a / b - 1.0).abs() < 0.12);
    }

    #[test]
    fn a_rim_that_is_too_thin_is_refused() {
        let g = Gears::new(DRIVE).unwrap();
        assert!(
            g.tooth_fields(
                false,
                Grid {
                    inner_m: 0.069,
                    ..GRID
                },
                0..GRID.places
            )
            .is_err()
        );
    }
}
