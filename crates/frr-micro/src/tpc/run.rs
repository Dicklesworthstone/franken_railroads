//! Fixed nominal second, split at physical events. Solve the linear part
//! analytically so drag near balancing speed never subtracts two large
//! almost-equal velocities. No rounding of time to the table quantum here.

use super::{
    BrakeCurve, Error, Forces, FuelBasis, GradeEnvelope, RawBound, RawRun, Tpc, Train, cards::Load,
    path::Sample,
};
use crate::{
    energy::{BalanceReport, EPS_ABS_J, EPS_REL, EnergyTerms, balance},
    table::{BoundUse, ExitState, MovementMilestone as Mark, UnitRole},
};

#[derive(Clone, Copy, Debug)]
pub struct Observation {
    pub elapsed_s: f64,
    pub head_m: f64,
    pub speed_m_s: f64,
    pub limit_m_s: f64,
    pub effort_n: f64,
    pub dynamic_n: f64,
    pub pneumatic_n: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub raw: RawRun,
    pub fuel: FuelBasis,
    pub envelopes: Vec<GradeEnvelope>,
    pub unsupported_curvature: bool,
    pub adhesion_limited_start: bool,
    pub exit_speed_m_s: f64,
    /// Positive dissipated energy, kept separate from traction work.
    pub dynamic_j: f64,
    pub pneumatic_j: f64,
}

#[derive(Clone, Copy)]
struct Motion {
    dt: f64,
    dx: f64,
    speed: f64,
}

#[derive(Clone, Copy)]
struct Step {
    motion: Motion,
    effort: f64,
    dynamic: f64,
    pneumatic: f64,
    duty: f64,
    arrived: bool,
    grade_n: f64,
    frozen_resistance_n: f64,
    linear_drag: f64,
}

impl Step {
    /// Integrate the same Davis law used in the accepted trajectory.
    /// The linear term works against ∫v²dt, even during a partial step.
    /// For v = a + b exp(-z t/dt), Var(v)/(v1-v0)² is
    /// ((z/2)coth(z/2) - 1)/z². Expand near zero to avoid cancellation.
    fn resistance_j(self, entry: f64, mass: f64) -> f64 {
        let Motion { dt, dx, speed } = self.motion;
        let fixed = self.frozen_resistance_n * dx;
        if self.linear_drag == 0.0 {
            return fixed;
        }
        let z = self.linear_drag * dt / mass;
        let u = z * z;
        let variance = if z < 0.125 {
            1.0 / 12.0 - u * (1.0 / 720.0 - u * (1.0 / 30240.0 - u / 1209600.0))
        } else {
            (0.5 * z / (0.5 * z).tanh() - 1.0) / u
        };
        let dv = speed - entry;
        fixed + self.linear_drag * (dx * (dx / dt) + dt * variance * dv * dv)
    }
}

fn linear(v: f64, accel: f64, drag: f64, dt: f64) -> Motion {
    // accel is the initial net acceleration. phi1 and phi2 integrate
    // exp(-drag*t) once and twice, including the zero-drag limit.
    let z = dt * drag;
    let (phi1, phi2) = if z.abs() < 1e-3 {
        let phi2 = 0.5 - z * (1.0 / 6.0 - z * (1.0 / 24.0 - z * (1.0 / 120.0 - z / 720.0)));
        (1.0 - z * phi2, phi2)
    } else {
        let phi1 = -(-z).exp_m1() / z;
        (phi1, (1.0 - phi1) / z)
    };
    Motion {
        dt,
        dx: dt * (v + accel * dt * phi2),
        speed: v + accel * dt * phi1,
    }
}

/// Caps at the downstream end of each constant-geometry interval.
/// Sweep backwards under the declared class curve. Without that curve
/// there is no implied stopping or advance-braking capability.
struct Span {
    start_mm: u64,
    end_mm: u64,
    limit: f64,
    end_limit: f64,
}

impl Tpc<'_> {
    fn spans(&self, train: Train<'_>, brake: Option<BrakeCurve>, stop: bool) -> Vec<Span> {
        let points = self.track.events(train.consist);
        let mut next = if stop { 0.0 } else { self.cards.speed_limit() };
        let mut spans = Vec::new();
        for pair in points.windows(2).rev() {
            let (start_mm, end_mm) = (pair[0], pair[1]);
            let limit = self
                .track
                .limit(train.consist, start_mm)
                .min(self.cards.speed_limit());
            let end_limit = if brake.is_some() {
                next.min(limit)
            } else {
                limit
            };
            spans.push(Span {
                start_mm,
                end_mm,
                limit,
                end_limit,
            });
            let distance = (end_mm - start_mm) as f64 / 1000.0;
            if let Some(b) = brake {
                next = limit.min((end_limit * end_limit + 2.0 * decel(b) * distance).sqrt());
            }
        }
        spans.reverse();
        spans
    }
}

fn decel(curve: BrakeCurve) -> f64 {
    f64::from(curve.decel_mm_s2) / 1000.0
}

fn regulated(
    motion: Motion,
    forces: Forces,
    net_n: f64,
    air_n: f64,
    arrived: bool,
) -> Result<Step, Error> {
    // Maintain the declared slope with the effort actually needed. Dynamic
    // brake cuts out at low speed. Only the declared air capacity remains.
    let demand = net_n + forces.resistance_n();
    let effort = demand.max(0.0);
    if effort > forces.effort_n {
        return Err(Error::Stalled);
    }
    let dynamic = (-demand).max(0.0).min(forces.dynamic_capacity_n);
    let pneumatic = (-demand - dynamic).max(0.0);
    if pneumatic > air_n {
        return Err(Error::BrakeCapacity);
    }
    let duty = if effort > 0.0 {
        effort / forces.effort_n
    } else {
        0.0
    };
    Ok(Step {
        motion,
        effort,
        dynamic,
        pneumatic,
        duty,
        arrived,
        grade_n: forces.grade_n,
        // Speed holds and regulated braking use the commanded constant
        // force over this interval, including its full Davis resistance.
        frozen_resistance_n: forces.davis_n + forces.curve_n,
        linear_drag: 0.0,
    })
}

impl Load<'_> {
    fn step(
        &self,
        sample: Sample,
        curve: Option<BrakeCurve>,
        span: &Span,
        remaining: f64,
        v: f64,
        dt: f64,
    ) -> Result<Step, Error> {
        let forces = self.at(sample, v);
        let air_n = curve.map_or(0.0, |b| f64::from(b.pneumatic_mm_s2) * self.mass / 1000.0);
        let target = span.end_limit;
        let slope = curve.map_or(0.0, decel);
        let braking_limit = (target * target + 2.0 * slope * remaining).sqrt();
        // Roundoff at an event root is measured in machine epsilon. No
        // missing braking distance may be made up by clipping the velocity.
        let eps = 64.0 * f64::EPSILON * (1.0 + span.limit);
        if v > span.limit + eps || v > braking_limit + eps {
            return Err(Error::EntrySpeed);
        }
        if v > target && v + eps >= braking_limit && slope > 0.0 {
            let to_end = 2.0 * remaining / (v + target);
            let arrive = to_end <= dt;
            let t = to_end.min(dt);
            let d = (v - target) / to_end;
            let dx = if arrive {
                remaining
            } else {
                t * (v - 0.5 * d * t)
            };
            let end = if arrive {
                target
            } else {
                (target * target + 2.0 * d * (remaining - dx)).sqrt()
            };
            let motion = Motion {
                dt: t,
                dx,
                speed: end,
            };
            let braking = self.at(sample, 0.5 * (v + end));
            // Check capacity at both ends, including DB cutout at the stop.
            for f in [forces, self.at(sample, end)] {
                if self.mass * d - f.resistance_n() > air_n + f.dynamic_capacity_n {
                    return Err(Error::BrakeCapacity);
                }
            }
            return regulated(motion, braking, -self.mass * d, air_n, arrive);
        }

        let full = forces.effort_n - forces.resistance_n();
        if v + eps >= span.limit && full >= 0.0 {
            let to_end = remaining / v;
            // On a constant-speed cruise the backwards envelope can become
            // active partway through this second.
            let brake_after = if v > target && slope > 0.0 {
                (remaining - (v * v - target * target) / (2.0 * slope)) / v
            } else {
                to_end
            };
            let t = dt.min(to_end).min(brake_after);
            let arrived = t >= to_end;
            let dx = if arrived { remaining } else { v * t };
            return regulated(
                Motion {
                    dt: t,
                    dx,
                    speed: v,
                },
                forces,
                0.0,
                air_n,
                arrived,
            );
        }

        if v <= 0.0 && full <= 0.0 {
            return Err(Error::Stalled);
        }
        // Freeze nonlinear terms at the predicted mid-step speed. The
        // linear Davis term remains inside the exact flow. Shorten the
        // step if the predictor would cross an equilibrium in one jump.
        let drag = self.linear / self.mass;
        let mut horizon = dt;
        let (effort, accel, frozen_resistance_n) = loop {
            let mid = linear(v, full / self.mass, drag, 0.5 * horizon)
                .speed
                .max(0.0);
            let at_mid = self.at(sample, mid);
            let net = at_mid.effort_n - at_mid.resistance_n() + self.linear * (mid - v);
            if net * full >= 0.0 || horizon <= 1e-6 {
                break (
                    at_mid.effort_n,
                    net / self.mass,
                    (at_mid.davis_n - self.linear * mid) + at_mid.curve_n,
                );
            }
            horizon *= 0.5;
        };
        let at = |t| linear(v, accel, drag, t);
        let mut m = at(horizon);
        if m.speed < 0.0 {
            // The free trajectory ends at rest, never in reverse.
            m = at(root(horizon, |t| at(t).speed <= 0.0));
            if m.dx < remaining {
                return Err(Error::Stalled);
            }
        }
        let mut arrived = m.dx >= remaining;
        if arrived {
            m = at(root(m.dt, |t| at(t).dx >= remaining));
            m.dx = remaining;
        }
        let beyond = |x: Motion| {
            x.speed > span.limit
                || (x.speed > target
                    && x.speed * x.speed > target * target + 2.0 * slope * (remaining - x.dx))
        };
        if beyond(m) {
            let t = root(m.dt, |t| beyond(at(t)));
            m = at(t);
            // The upper bisection endpoint is the first instant *past*
            // the constraint. Land on the event itself. Carrying even one
            // excess ulp into cruise invents a brake application over the
            // last fraction of a millimetre of an otherwise level cap.
            arrived = m.dx >= remaining;
            m.dx = m.dx.min(remaining);
            let envelope = (target * target + 2.0 * slope * (remaining - m.dx)).sqrt();
            m.speed = span.limit.min(envelope);
        }
        Ok(Step {
            motion: m,
            effort,
            dynamic: 0.0,
            pneumatic: 0.0,
            duty: 1.0,
            arrived,
            grade_n: forces.grade_n,
            frozen_resistance_n,
            linear_drag: self.linear,
        })
    }
}

/// First event in a single monotone substep.
fn root(mut hi: f64, reached: impl Fn(f64) -> bool) -> f64 {
    let mut lo = 0.0;
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if reached(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi
}

impl Tpc<'_> {
    pub fn run(&self, train: Train<'_>) -> Result<Report, Error> {
        self.run_observed(train, |_| {})
    }

    /// Emit a diagnostic at each accepted substep without retaining a full
    /// trace while compiling a table. A failed traversal yields no run row.
    pub fn run_observed(
        &self,
        train: Train<'_>,
        observe: impl FnMut(Observation),
    ) -> Result<Report, Error> {
        self.integrate(train, observe, |_, _| {})
    }

    /// Measure a run before table quantization. Grade and resistance
    /// work come from each actual substep, independently of kinetic
    /// energy. Dynamic braking extracts work at the wheel boundary.
    /// Its dissipation remains visible in [Report::dynamic_j] and is
    /// never credited as regeneration or counted again as friction.
    pub fn run_with_balance(&self, train: Train<'_>) -> Result<(Report, BalanceReport), Error> {
        let mass = train.consist.mass_kg() as f64;
        let entry = f64::from(self.control.entry_mm_s) / 1000.0;
        let mut terms = EnergyTerms::default();
        let run = self.integrate(
            train,
            |_| {},
            |step, v| {
                terms.d_pe_j += step.grade_n * step.motion.dx;
                terms.w_resistance_j += step.resistance_j(v, mass);
            },
        )?;
        terms.w_external_j = run.raw.wheel_j_f64 - run.dynamic_j;
        terms.w_braking_j = run.pneumatic_j;
        terms.d_ke_j = 0.5 * mass * (run.exit_speed_m_s - entry) * (run.exit_speed_m_s + entry);
        Ok((run, balance(&terms, EPS_ABS_J, EPS_REL)))
    }

    fn integrate(
        &self,
        train: Train<'_>,
        mut observe: impl FnMut(Observation),
        mut work: impl FnMut(Step, f64),
    ) -> Result<Report, Error> {
        let load = self.load(train)?;
        let key = load.key;
        let envelopes = self.track.check_support(key, train.consist)?;
        let curve = self.control.curve.filter(|b| b.class == key.class);
        if key.exit == ExitState::Stop && curve.is_none() {
            return Err(Error::MissingCurve);
        }
        let stop = key.exit != ExitState::Pass && curve.is_some();
        let clear = self
            .track
            .timing
            .protected_exit_mm
            .checked_add(train.consist.length_mm());
        let mut cleared_at = None;
        let mut speed = f64::from(self.control.entry_mm_s) / 1000.0;
        let mut elapsed = 0.0;
        let mut wheel_j = 0.0;
        let mut dynamic_j = 0.0;
        let mut pneumatic_j = 0.0;
        let mut fuel_ml = 0.0;
        let mut unsupported_curvature = false;
        let mut adhesion_limited_start = false;
        let mut steps = 0_usize;
        for span in self.spans(train, curve, stop) {
            let sample =
                self.track
                    .sample(train.consist, span.start_mm, self.control.curve_ppm_m)?;
            unsupported_curvature |= sample.unsupported_curvature;
            if steps == 0 && speed == 0.0 {
                adhesion_limited_start = load.at(sample, 0.0).adhesion_limited;
            }
            let mut remaining = (span.end_mm - span.start_mm) as f64 / 1000.0;
            while remaining > 0.0 {
                // A malformed scenario must not busy-loop near a stall.
                steps += 1;
                if steps > 10_000_000 {
                    return Err(Error::IntegrationLimit);
                }
                let step = load.step(sample, curve, &span, remaining, speed, 1.0)?;
                let Motion { dt, dx, speed: end } = step.motion;
                if dt <= 0.0
                    || dx <= 0.0
                    || !dx.is_finite()
                    || !end.is_finite()
                    || end < 0.0
                    || remaining - dx >= remaining
                {
                    return Err(Error::Stalled);
                }
                work(step, speed);
                elapsed += dt;
                wheel_j += step.effort * dx;
                dynamic_j += step.dynamic * dx;
                pneumatic_j += step.pneumatic * dx;
                fuel_ml += load.fuel_ml_s(step.duty) * dt;
                speed = end;
                remaining = if step.arrived { 0.0 } else { remaining - dx };
                observe(Observation {
                    elapsed_s: elapsed,
                    head_m: span.end_mm as f64 / 1000.0 - remaining,
                    speed_m_s: speed,
                    limit_m_s: span.limit,
                    effort_n: step.effort,
                    dynamic_n: step.dynamic,
                    pneumatic_n: step.pneumatic,
                });
            }
            if Some(span.end_mm) == clear {
                cleared_at = Some(elapsed * 1000.0);
            }
        }
        if stop && speed != 0.0 {
            return Err(Error::BrakeCapacity);
        }
        let run_ms_f64 = elapsed * 1000.0;
        let mut bounds = Vec::new();
        if let Some(value_ms_f64) = cleared_at {
            let from = Mark::HeadEntry {
                unit: UnitRole::This,
            };
            bounds.push(RawBound {
                use_: BoundUse::Headway,
                from,
                to: Mark::HeadEntry {
                    unit: UnitRole::Next,
                },
                value_ms_f64: value_ms_f64 + f64::from(self.control.release_ms),
            });
            bounds.push(RawBound {
                use_: BoundUse::Occupancy,
                from,
                to: Mark::TailClear {
                    unit: UnitRole::This,
                },
                value_ms_f64,
            });
        }
        if stop {
            // Grant and entry coincide in this synthetic control.
            bounds.push(RawBound {
                use_: BoundUse::Stopping,
                from: Mark::Grant,
                to: Mark::StopComplete,
                value_ms_f64: run_ms_f64,
            });
            if let Some(ms) = self.control.securement_ms {
                bounds.push(RawBound {
                    use_: BoundUse::Securement,
                    from: Mark::StopComplete,
                    to: Mark::SecurementComplete,
                    value_ms_f64: f64::from(ms),
                });
            }
        }
        Ok(Report {
            raw: RawRun {
                key,
                run_ms_f64,
                wheel_j_f64: wheel_j,
                fuel_ml_f64: fuel_ml,
                bounds,
            },
            fuel: FuelBasis::Estimated {
                card: self.cards.fuel.digest(),
            },
            envelopes,
            unsupported_curvature,
            adhesion_limited_start,
            exit_speed_m_s: speed,
            dynamic_j,
            pneumatic_j,
        })
    }
}
