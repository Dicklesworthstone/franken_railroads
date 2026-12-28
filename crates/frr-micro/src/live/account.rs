//! Signed work in Q64.64 joules. Accumulate before rounding. The energy
//! audit converts at the reporting boundary and cannot steer a live train.

use super::{
    Fault, Profile, Q32_32 as Q,
    fixed::{SCALE, Scalar},
    motion::Piece,
};
use crate::{
    energy::{BalanceReport, EPS_ABS_J, EPS_REL, EnergyTerms, FuelRateCard, balance, try_fuel_ml},
    tpc::FuelBasis,
};
use frr_core::time::Tick;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct Account {
    traction: i128,
    dynamic: i128,
    pneumatic: i128,
    resistance: i128,
    potential: i128,
    elapsed: Q,
    powered: Q,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fuel {
    pub powered_engines: u32,
    pub basis: FuelBasis,
    pub ml_per_engine: i64,
}

fn work(total: &mut i128, force: Q, distance: Q) -> Result<(), Fault> {
    let delta = i128::from(force.bits()) * i128::from(distance.bits());
    *total = total.checked_add(delta).ok_or(Fault::Overflow)?;
    Ok(())
}

impl Account {
    pub(super) fn idle(&mut self, dt: Q) -> Result<(), Fault> {
        self.elapsed = self.elapsed.checked_add(dt)?;
        Ok(())
    }
    pub(super) fn record<S: Scalar>(&mut self, p: &Piece<S>, grade: Q) -> Result<(), Fault> {
        let distance = p.motion.distance.quantize()?;
        work(&mut self.traction, p.effort.quantize()?, distance)?;
        work(&mut self.dynamic, p.dynamic.quantize()?, distance)?;
        work(&mut self.pneumatic, p.pneumatic.quantize()?, distance)?;
        work(&mut self.resistance, p.resistance.quantize()?, distance)?;
        work(&mut self.potential, grade, distance)?;
        self.idle(p.motion.seconds.quantize()?)?;
        self.powered = self
            .powered
            .checked_add(p.motion.seconds.times(p.duty)?.quantize()?)?;
        Ok(())
    }
    pub(super) fn energy(self, profile: &Profile, v: Q) -> BalanceReport {
        let scale = (SCALE * SCALE) as f64;
        let initial = f64::of(profile.entry.v);
        let speed = f64::of(v);
        let terms = EnergyTerms {
            w_external_j: (self.traction - self.dynamic) as f64 / scale,
            d_ke_j: 0.5 * f64::of(profile.mass) * (speed - initial) * (speed + initial),
            d_pe_j: self.potential as f64 / scale,
            w_resistance_j: self.resistance as f64 / scale,
            w_braking_j: self.pneumatic as f64 / scale,
            ..EnergyTerms::default()
        };
        balance(&terms, EPS_ABS_J, EPS_REL)
    }
    pub(super) fn fuel(self, profile: &Profile) -> Result<Fuel, Fault> {
        let powered_ms = self.powered.milli()?;
        let idle_ms = self
            .elapsed
            .milli()?
            .checked_sub(powered_ms)
            .ok_or(Fault::Overflow)?;
        let card = FuelRateCard::from(profile.fuel);
        let history = [
            (0, Tick::new(idle_ms)),
            (profile.entry.notch, Tick::new(powered_ms)),
        ];
        let ml = try_fuel_ml(&card, &history).map_err(|_| Fault::Fuel)?;
        Ok(Fuel {
            powered_engines: profile.powered,
            basis: FuelBasis::Estimated { card: card.card },
            ml_per_engine: ml,
        })
    }
    pub(super) fn encode(&self, bytes: &mut Vec<u8>) {
        for w in [
            self.traction,
            self.dynamic,
            self.pneumatic,
            self.resistance,
            self.potential,
        ] {
            bytes.extend(w.to_le_bytes());
        }
        bytes.extend(self.elapsed.bits().to_le_bytes());
        bytes.extend(self.powered.bits().to_le_bytes());
    }
}
