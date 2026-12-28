//! Work and energy of one train, in joules (BD-0264.1, §15.13).
//!
//! Work on the train is positive. The wheel boundary includes traction
//! and signed dynamic-brake effort. Count mechanical brakes, running
//! resistance and internal dissipation as positive losses on the RHS.
//! A store increases when charged and decreases when released. Neither
//! a drop in gravitational potential nor a brake command proves recovery.

use crate::{
    ltd::EnergyReport,
    table::CardDigest,
    tpc::{FuelBasis, FuelRates},
};
use frr_core::{
    key::{EntityKey, EntityKindRegistry},
    time::Tick,
};
use std::collections::BTreeSet;

pub const EPS_ABS_J: f64 = 1.0;
pub const EPS_REL: f64 = 1e-6;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StorageId(pub String);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnergyTerms {
    pub w_external_j: f64,
    pub d_ke_j: f64,
    pub d_pe_j: f64,
    pub d_u_recoverable_j: f64,
    pub w_resistance_j: f64,
    pub w_braking_j: f64,
    pub w_internal_dissipation_j: f64,
    /// One signed net change per additional store, e.g. a reservoir.
    pub other_storage: Vec<(StorageId, f64)>,
}

impl From<EnergyReport> for EnergyTerms {
    fn from(run: EnergyReport) -> Self {
        Self {
            w_external_j: run.w_external_j,
            d_ke_j: run.d_ke_j,
            d_pe_j: run.d_pe_j,
            d_u_recoverable_j: run.d_u_recoverable_j,
            w_resistance_j: run.w_resistance_j,
            w_braking_j: run.w_braking_j,
            w_internal_dissipation_j: run.w_internal_dissipation_j,
            other_storage: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BalanceReport {
    pub terms: EnergyTerms,
    pub gross_scale_j: f64,
    pub residual_j: f64,
    pub tolerance_j: f64,
    pub closes: bool,
    pub irreversible_loss_j: f64,
    /// Energy returned by net discharges of the named stores. Use
    /// separate intervals to measure release and recharge within a cycle.
    pub recovered_j: f64,
}

// Neumaier summation keeps a small loss between large cancelling transfers.
#[derive(Default)]
struct Sum {
    sum: f64,
    correction: f64,
}

impl Sum {
    fn add(&mut self, x: f64) {
        let next = self.sum + x;
        self.correction += if x.abs() > self.sum.abs() {
            (x - next) + self.sum
        } else {
            (self.sum - next) + x
        };
        self.sum = next;
    }

    fn value(self) -> f64 {
        self.sum + self.correction
    }
}

/// Compare the absolute residual to the predeclared absolute plus
/// relative tolerance. A malformed budget can never close, even if its
/// signed terms happen to sum to zero.
#[must_use]
pub fn balance(terms: &EnergyTerms, eps_abs_j: f64, eps_rel: f64) -> BalanceReport {
    let mut terms = terms.clone();
    if terms.d_u_recoverable_j != 0.0 && cfg!(feature = "mut-energy-no-storage") {
        eprintln!("MUTANT_ACTIVATED: mut-energy-no-storage (ignore spring storage)");
        terms.d_u_recoverable_j = 0.0;
    }
    if terms.d_u_recoverable_j != 0.0 && cfg!(feature = "mut-energy-storage-as-dissipation") {
        eprintln!("MUTANT_ACTIVATED: mut-energy-storage-as-dissipation (book spring work as heat)");
        terms.w_internal_dissipation_j += terms.d_u_recoverable_j;
        terms.d_u_recoverable_j = 0.0;
    }
    let losses = [
        terms.w_resistance_j,
        terms.w_braking_j,
        terms.w_internal_dissipation_j,
    ];
    let mut net = Sum::default();
    let mut gross = Sum::default();
    let mut recovered = Sum::default();
    let mut names = BTreeSet::new();
    let mut valid = losses
        .into_iter()
        .chain([eps_abs_j, eps_rel])
        .all(|x| x >= 0.0);
    let stores = std::iter::once(terms.d_u_recoverable_j).chain(terms.other_storage.iter().map(
        |(id, delta)| {
            valid &= !id.0.is_empty() && id.0.trim() == id.0 && names.insert(id);
            *delta
        },
    ));
    for change in stores {
        recovered.add((-change).max(0.0));
        gross.add(change.abs());
        net.add(change);
    }
    for work in [terms.d_ke_j, terms.d_pe_j, -terms.w_external_j]
        .into_iter()
        .chain(losses)
    {
        gross.add(work.abs());
        net.add(work);
    }
    let gross_scale_j = gross.value();
    let residual_j = net.value().abs();
    let tolerance_j = eps_abs_j + eps_rel * gross_scale_j;
    let closes = valid
        && gross_scale_j.is_finite()
        && tolerance_j.is_finite()
        && residual_j.is_finite()
        && residual_j <= tolerance_j;
    BalanceReport {
        terms,
        gross_scale_j,
        residual_j,
        tolerance_j,
        closes,
        irreversible_loss_j: losses.into_iter().sum(),
        recovered_j: recovered.value(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EnergyError {
    NonFinite,
    NonIncreasingTime,
    TimeOverflow,
    NegativeDwell,
    InvalidNotch(u8),
    DuplicateRate(u8),
    MissingRate(u8),
    CardMismatch,
    FuelOverflow,
    NotLocomotive(EntityKey),
}

/// Signed wheel work. Interpolate force and velocity separately between
/// dated samples. Their product is quadratic, so Simpson's rule is exact
/// on each interval. Times are absolute milliseconds on a common clock.
pub fn try_wheel_energy(profile: &[(Tick, f64, f64)]) -> Result<f64, EnergyError> {
    if profile
        .iter()
        .any(|(_, f, v)| !f.is_finite() || !v.is_finite())
    {
        return Err(EnergyError::NonFinite);
    }
    let mut work = Sum::default();
    for pair in profile.windows(2) {
        let (a, f0, v0) = pair[0];
        let (b, f1, v1) = pair[1];
        let dt = b.checked_sub(a).map_err(|_| EnergyError::TimeOverflow)?;
        if dt <= 0 {
            return Err(EnergyError::NonIncreasingTime);
        }
        let mid = (0.5 * f0 + 0.5 * f1) * (0.5 * v0 + 0.5 * v1);
        let mean = (f0 * v0) / 6.0 + (2.0 / 3.0) * mid + (f1 * v1) / 6.0;
        work.add(mean * (dt as f64 / 1000.0));
    }
    let energy = work.value();
    energy
        .is_finite()
        .then_some(energy)
        .ok_or(EnergyError::NonFinite)
}

/// Wheel work of an already validated profile. Empty spans do no work.
///
/// # Panics
/// Invalid time or non-finite arithmetic. Use [try_wheel_energy] on input.
pub fn wheel_energy(profile: &[(Tick, f64, f64)]) -> f64 {
    try_wheel_energy(profile).expect("valid wheel profile")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FuelRateCard {
    pub card: CardDigest,
    /// Synthetic (OPEN-MICRO-4), per locomotive. Zero is idle.
    pub ul_per_s_by_notch: Vec<(u8, u32)>,
}

impl From<FuelRates> for FuelRateCard {
    fn from(rates: FuelRates) -> Self {
        Self {
            card: rates.digest(),
            ul_per_s_by_notch: (0..=8).zip(rates.0).collect(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FuelBurn {
    pub locomotive: EntityKey,
    pub basis: FuelBasis,
    pub ml: i64,
}

impl FuelRateCard {
    fn rates(&self) -> Result<[Option<u32>; 9], EnergyError> {
        let mut rates = [None; 9];
        for &(notch, rate) in &self.ul_per_s_by_notch {
            let slot = rates
                .get_mut(usize::from(notch))
                .ok_or(EnergyError::InvalidNotch(notch))?;
            if slot.replace(rate).is_some() {
                return Err(EnergyError::DuplicateRate(notch));
            }
        }
        Ok(rates)
    }

    /// One complete notch history per engine. The operational kernel owns
    /// splitting at sites. A numeric fuel estimate never promotes the card.
    /// Attaching a T2a basis requires all nine rates under the T2a digest.
    pub fn burn(
        &self,
        locomotive: EntityKey,
        history: &[(u8, Tick)],
    ) -> Result<FuelBurn, EnergyError> {
        let kind = EntityKindRegistry::built_in()
            .ok()
            .and_then(|registry| registry.record(locomotive.kind().code()));
        if kind.is_none_or(|k| k.name != "Locomotive") {
            return Err(EnergyError::NotLocomotive(locomotive));
        }
        let rates = self.rates()?;
        let mut complete = [0; 9];
        for (notch, slot) in (0_u8..=8).zip(&mut complete) {
            *slot = rates[usize::from(notch)].ok_or(EnergyError::MissingRate(notch))?;
        }
        if FuelRates(complete).digest() != self.card {
            return Err(EnergyError::CardMismatch);
        }
        Ok(FuelBurn {
            locomotive,
            basis: FuelBasis::Estimated { card: self.card },
            ml: total_ml(&rates, history)?,
        })
    }
}

/// Each tick is a dwell duration in milliseconds. µL/s × ms gives nL.
/// Round the total once (nearest mL, ties to even like the T2a table).
pub fn try_fuel_ml(card: &FuelRateCard, notch_time: &[(u8, Tick)]) -> Result<i64, EnergyError> {
    total_ml(&card.rates()?, notch_time)
}

fn total_ml(rates: &[Option<u32>; 9], notch_time: &[(u8, Tick)]) -> Result<i64, EnergyError> {
    let mut nl = 0_u128;
    for &(notch, dwell) in notch_time {
        let ms = u128::try_from(dwell.get()).map_err(|_| EnergyError::NegativeDwell)?;
        let rate = rates
            .get(usize::from(notch))
            .ok_or(EnergyError::InvalidNotch(notch))?
            .ok_or(EnergyError::MissingRate(notch))?;
        nl = nl
            .checked_add(u128::from(rate) * ms)
            .ok_or(EnergyError::FuelOverflow)?;
    }
    let ml = nl / 1_000_000;
    let fraction = nl % 1_000_000;
    let up = fraction > 500_000 || (fraction == 500_000 && ml % 2 == 1);
    i64::try_from(ml + u128::from(up)).map_err(|_| EnergyError::FuelOverflow)
}

/// Millilitres for validated notch durations.
///
/// # Panics
/// Invalid card, missing notch, negative duration or overflow. Use
/// [try_fuel_ml] or [FuelRateCard::burn] to check external inputs.
pub fn fuel_ml(card: &FuelRateCard, notch_time: &[(u8, Tick)]) -> i64 {
    try_fuel_ml(card, notch_time).expect("valid fuel card and notch history")
}
