//! The analytic two-mass model: two rigid bodies joined by one draft-gear
//! element, on level track or a constant grade (§15.13 PO-MICRO-4,
//! FX-KERN-13). BD-0336 runs it end to end; the many-body T2b oracle is BD-0278.
//!
//! **Sign convention, declared once:** work done on the train is positive.
//! `w_external_j` is the work of every external force on the two bodies.
//! Gravity enters through ΔPE, not as external work. `w_resistance_j`,
//! `w_braking_j` and `w_internal_dissipation_j` are energy the train loses,
//! so the balance reads
//! W_external = ΔKE + ΔPE + ΔU_recoverable + W_resistance + W_braking + W_internal_dissipation.
//! The analytic cases model no running resistance and no brake, so those two
//! terms are reported as 0 J.
//!
//! **The element.** Relative displacement `c` is compression, positive when
//! the bodies close. Past a symmetric deadband the deflection is
//! δ = |c| − deadband. Loading follows F = k_load·δ. Unloading follows
//! F = k_unload·δ with k_unload ≤ k_load, through the origin. Unloading from
//! δ returns k_unload·δ²/2, which is the recoverable store, and the rest of
//! the loading work, (k_load − k_unload)·δ²/2, is the loop area, dissipated.
//!
//! Inputs are integers (kg, N/m, µm, ppm). f64 appears only in the closed
//! forms below (§36.1 D2).

use std::fmt;

/// Standard gravity, m/s² (the conventional value, 9.80665).
pub const STANDARD_GRAVITY: f64 = 9.806_65;

const METRES_PER_UM: f64 = 1e-6;

/// A draft-gear element: loading and unloading stiffness and a deadband.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DraftGear {
    pub k_load_n_per_m: u64,
    pub k_unload_n_per_m: u64,
    /// Free travel each way before the element bears load, µm.
    pub deadband_um: u32,
}

impl DraftGear {
    /// An ideal spring: one branch, no deadband.
    pub const fn linear(k_n_per_m: u64) -> Self {
        Self {
            k_load_n_per_m: k_n_per_m,
            k_unload_n_per_m: k_n_per_m,
            deadband_um: 0,
        }
    }

    /// A gear with separate branches. Unloading may not be stiffer than
    /// loading, or a cycle would create energy.
    pub fn new(
        k_load_n_per_m: u64,
        k_unload_n_per_m: u64,
        deadband_um: u32,
    ) -> Result<Self, ModelError> {
        let gear = Self {
            k_load_n_per_m,
            k_unload_n_per_m,
            deadband_um,
        };
        gear.check()?;
        Ok(gear)
    }

    fn check(&self) -> Result<(), ModelError> {
        if self.k_load_n_per_m == 0 || self.k_unload_n_per_m == 0 {
            return Err(ModelError::ZeroStiffness);
        }
        if self.k_unload_n_per_m > self.k_load_n_per_m {
            return Err(ModelError::UnloadingStifferThanLoading);
        }
        Ok(())
    }

    /// One branch and no deadband.
    pub const fn is_elastic(&self) -> bool {
        self.k_load_n_per_m == self.k_unload_n_per_m && self.deadband_um == 0
    }

    /// Deflection past the deadband for a compression of `c_um`, µm.
    pub const fn deflection_um(&self, c_um: i64) -> u64 {
        c_um.unsigned_abs().saturating_sub(self.deadband_um as u64)
    }

    /// Force on the loading branch, N. Positive pushes the bodies apart.
    pub fn loading_force_n(&self, c_um: i64) -> f64 {
        force(self.k_load_n_per_m, c_um, self.deflection_um(c_um))
    }

    /// Force on the unloading branch, N. Positive pushes the bodies apart.
    pub fn unloading_force_n(&self, c_um: i64) -> f64 {
        force(self.k_unload_n_per_m, c_um, self.deflection_um(c_um))
    }

    /// Work done on the element loading it from rest to `c_um`, J.
    pub fn loading_work_j(&self, c_um: i64) -> f64 {
        spring_energy(self.k_load_n_per_m, self.deflection_um(c_um))
    }

    /// Elastic energy that unloading from `c_um` returns, J.
    pub fn recoverable_j(&self, c_um: i64) -> f64 {
        spring_energy(self.k_unload_n_per_m, self.deflection_um(c_um))
    }

    /// Loop area of loading to `c_um` and unloading to rest, J.
    pub fn loop_area_j(&self, c_um: i64) -> f64 {
        spring_energy(
            self.k_load_n_per_m - self.k_unload_n_per_m,
            self.deflection_um(c_um),
        )
    }
}

fn force(k_n_per_m: u64, c_um: i64, deflection_um: u64) -> f64 {
    c_um.signum() as f64 * k_n_per_m as f64 * deflection_um as f64 * METRES_PER_UM
}

/// k·δ²/2 with δ in µm. Dividing by the exact 2·10¹² keeps small integer
/// cases exact: 1 MN/m and 10⁴ µm give 10¹⁴ / (2·10¹²) = 50 J.
fn spring_energy(k_n_per_m: u64, deflection_um: u64) -> f64 {
    let d = deflection_um as f64;
    k_n_per_m as f64 * d * d / 2e12
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelError {
    ZeroMass,
    ZeroStiffness,
    UnloadingStifferThanLoading,
    /// Free oscillation has a closed form here only for an elastic element.
    NotElastic,
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ZeroMass => "a body has zero mass",
            Self::ZeroStiffness => "a draft-gear branch has zero stiffness",
            Self::UnloadingStifferThanLoading => {
                "the unloading branch is stiffer than the loading branch"
            }
            Self::NotElastic => "free oscillation needs one branch and no deadband",
        })
    }
}

impl std::error::Error for ModelError {}

/// The PO-MICRO-4 terms of one run, J, each reported separately.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnergyReport {
    pub w_external_j: f64,
    pub d_ke_j: f64,
    pub d_pe_j: f64,
    pub d_u_recoverable_j: f64,
    pub w_resistance_j: f64,
    pub w_braking_j: f64,
    pub w_internal_dissipation_j: f64,
}

impl EnergyReport {
    /// ΔKE + ΔPE + ΔU_recoverable + W_resistance + W_braking + W_internal_dissipation.
    pub fn right_hand_side_j(&self) -> f64 {
        self.d_ke_j
            + self.d_pe_j
            + self.d_u_recoverable_j
            + self.w_resistance_j
            + self.w_braking_j
            + self.w_internal_dissipation_j
    }

    /// r = |W_external − right-hand side|.
    pub fn residual_j(&self) -> f64 {
        (self.w_external_j - self.right_hand_side_j()).abs()
    }

    /// G, the gross-work scale: the sum of every term's absolute value.
    pub fn gross_j(&self) -> f64 {
        self.w_external_j.abs()
            + self.d_ke_j.abs()
            + self.d_pe_j.abs()
            + self.d_u_recoverable_j.abs()
            + self.w_resistance_j.abs()
            + self.w_braking_j.abs()
            + self.w_internal_dissipation_j.abs()
    }

    /// r ≤ ε_abs + ε_rel·G. PO-MICRO-4's TARGETs are ε_abs = 1 J and ε_rel = 10⁻⁶.
    pub fn balances(&self, eps_abs_j: f64, eps_rel: f64) -> bool {
        self.residual_j() <= eps_abs_j + eps_rel * self.gross_j()
    }
}

/// Two bodies, the head and the tail behind it, joined by one element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TwoMass {
    head_kg: u64,
    tail_kg: u64,
    gear: DraftGear,
    /// Constant grade, rise over run in ppm, positive uphill toward the head.
    grade_ppm: i32,
}

impl TwoMass {
    pub fn new(
        head_kg: u64,
        tail_kg: u64,
        gear: DraftGear,
        grade_ppm: i32,
    ) -> Result<Self, ModelError> {
        if head_kg == 0 || tail_kg == 0 {
            return Err(ModelError::ZeroMass);
        }
        gear.check()?;
        Ok(Self {
            head_kg,
            tail_kg,
            gear,
            grade_ppm,
        })
    }

    pub const fn gear(&self) -> DraftGear {
        self.gear
    }

    fn sin_grade(&self) -> f64 {
        let g = f64::from(self.grade_ppm) * 1e-6;
        g / (1.0 + g * g).sqrt()
    }

    /// Quasi-static compression. The head rests against a fixed stop and an
    /// external force pushes the tail forward by `travel_um` along the loading
    /// branch; the run finishes at rest.
    pub fn quasi_static_compression(&self, travel_um: u32) -> EnergyReport {
        let c = i64::from(travel_um);
        let d_pe = self.tail_kg as f64
            * STANDARD_GRAVITY
            * self.sin_grade()
            * (f64::from(travel_um) * METRES_PER_UM);
        EnergyReport {
            w_external_j: self.gear.loading_work_j(c) + d_pe,
            d_ke_j: 0.0,
            d_pe_j: d_pe,
            d_u_recoverable_j: self.gear.recoverable_j(c),
            w_resistance_j: 0.0,
            w_braking_j: 0.0,
            w_internal_dissipation_j: self.gear.loop_area_j(c),
        }
    }

    /// A quasi-static load-unload cycle: as [`Self::quasi_static_compression`]
    /// to `peak_um`, then back along the unloading branch to the start,
    /// finishing at rest. The store returns to zero and the loop area is the
    /// dissipation.
    pub fn load_unload_cycle(&self, peak_um: u32) -> EnergyReport {
        let c = i64::from(peak_um);
        EnergyReport {
            w_external_j: self.gear.loading_work_j(c) - self.gear.recoverable_j(c),
            d_ke_j: 0.0,
            d_pe_j: 0.0,
            d_u_recoverable_j: 0.0,
            w_resistance_j: 0.0,
            w_braking_j: 0.0,
            w_internal_dissipation_j: self.gear.loop_area_j(c),
        }
    }

    /// Free oscillation: both bodies at rest at t = 0 with the element
    /// compressed by `offset_um`, then released with no external force.
    pub fn free_oscillation(&self, offset_um: u32) -> Result<FreeOscillation, ModelError> {
        if !self.gear.is_elastic() {
            return Err(ModelError::NotElastic);
        }
        let head_kg = self.head_kg as f64;
        let tail_kg = self.tail_kg as f64;
        let k = self.gear.k_load_n_per_m as f64;
        let reduced_kg = head_kg * tail_kg / (head_kg + tail_kg);
        Ok(FreeOscillation {
            head_kg,
            tail_kg,
            k,
            offset_m: f64::from(offset_um) * METRES_PER_UM,
            omega: (k / reduced_kg).sqrt(),
            along_g: STANDARD_GRAVITY * self.sin_grade(),
        })
    }
}

/// Displacements from the positions at t = 0, m, and velocities, m/s.
/// Positive is toward the head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwoBodyState {
    pub head_m: f64,
    pub tail_m: f64,
    pub head_m_s: f64,
    pub tail_m_s: f64,
}

/// The closed-form free oscillation. The compression is c(t) = c₀·cos ωt with
/// ω = √(k/μ), μ = m₁m₂/(m₁+m₂). The centre of mass slides down the grade
/// as s(t) = −g·sinθ·t²/2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreeOscillation {
    head_kg: f64,
    tail_kg: f64,
    k: f64,
    offset_m: f64,
    omega: f64,
    /// g·sinθ, m/s².
    along_g: f64,
}

impl FreeOscillation {
    pub const fn omega_rad_s(&self) -> f64 {
        self.omega
    }

    pub fn period_s(&self) -> f64 {
        std::f64::consts::TAU / self.omega
    }

    /// The compression at t = 0, m.
    pub const fn offset_m(&self) -> f64 {
        self.offset_m
    }

    pub fn compression_m(&self, t_s: f64) -> f64 {
        self.offset_m * (self.omega * t_s).cos()
    }

    pub fn state(&self, t_s: f64) -> TwoBodyState {
        let total = self.head_kg + self.tail_kg;
        let (sin, cos) = (self.omega * t_s).sin_cos();
        let closing = self.offset_m * cos - self.offset_m;
        let closing_rate = -self.offset_m * self.omega * sin;
        let s = -0.5 * self.along_g * t_s * t_s;
        let s_rate = -self.along_g * t_s;
        TwoBodyState {
            head_m: s - self.tail_kg / total * closing,
            tail_m: s + self.head_kg / total * closing,
            head_m_s: s_rate - self.tail_kg / total * closing_rate,
            tail_m_s: s_rate + self.head_kg / total * closing_rate,
        }
    }

    /// The terms over [0, t]. No external force acts, so W_external is 0 J.
    pub fn energy(&self, t_s: f64) -> EnergyReport {
        let state = self.state(t_s);
        let c = self.compression_m(t_s);
        let s = -0.5 * self.along_g * t_s * t_s;
        EnergyReport {
            w_external_j: 0.0,
            d_ke_j: 0.5
                * (self.head_kg * state.head_m_s * state.head_m_s
                    + self.tail_kg * state.tail_m_s * state.tail_m_s),
            d_pe_j: (self.head_kg + self.tail_kg) * self.along_g * s,
            d_u_recoverable_j: 0.5 * self.k * (c * c - self.offset_m * self.offset_m),
            w_resistance_j: 0.0,
            w_braking_j: 0.0,
            w_internal_dissipation_j: 0.0,
        }
    }
}
