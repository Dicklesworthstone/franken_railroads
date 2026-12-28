//! Scenario data only. No RP-548 coefficient set or measured fuel claim.

use super::{Error, Forces, Tpc, Train, path::Sample};
use crate::{
    ltd::STANDARD_GRAVITY,
    table::{AdhesionClass, EntryState, TableKey},
};
use frr_core::Blake3;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Vehicle {
    Powered,
    Isolated,
    Loaded,
    Empty,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Resistance {
    mass_kg: u32,
    a_mn: u32,
    b_mn_s_m: u32,
    c_mn_s2_m2: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Davis {
    loaded: Resistance,
    empty: Resistance,
    locomotive: Resistance,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Tedb {
    pub(crate) rail_power_w: u32,
    pub(crate) continuous_force_n: u32,
    pub(crate) brake_power_w: u32,
    pub(crate) brake_force_n: u32,
    pub(crate) brake_cutout_kmh: u32,
    pub(crate) brake_full_kmh: u32,
    pub(crate) max_speed_kmh: u32,
    dry_adhesion_permille: u16,
    wet_adhesion_permille: u16,
    low_adhesion_permille: u16,
}

/// Explicit synthetic microlitres per second per running engine, by
/// notch 0 (idle) through 8. OPEN-MICRO-4 remains unresolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FuelRates(pub [u32; 9]);

impl FuelRates {
    pub fn digest(&self) -> Blake3 {
        let mut bytes = b"frr.micro.estimated-ul-per-s.v1\0".to_vec();
        for rate in self.0 {
            bytes.extend(rate.to_le_bytes());
        }
        Blake3::hash(&bytes)
    }
}

#[derive(Clone, Debug)]
pub struct Cards {
    davis: Davis,
    pub(crate) tedb: Tedb,
    pub(crate) fuel: FuelRates,
    digests: [Blake3; 2],
}

impl Cards {
    /// Hash the exact scenario inputs. The caller binds these identities to
    /// the world at compilation and load. Matching numbers in a different
    /// source do not silently inherit an existing card identity.
    pub fn parse(davis: &str, tedb: &str, fuel: FuelRates) -> Result<Self, Error> {
        let d: Davis = toml::from_str(davis).map_err(|_| Error::Card)?;
        let t: Tedb = toml::from_str(tedb).map_err(|_| Error::Card)?;
        if d.empty.mass_kg == 0
            || d.loaded.mass_kg <= d.empty.mass_kg
            || d.locomotive.mass_kg == 0
            || t.rail_power_w == 0
            || t.continuous_force_n == 0
            || t.brake_cutout_kmh >= t.brake_full_kmh
            || t.brake_full_kmh > t.max_speed_kmh
            || t.dry_adhesion_permille > 1000
            || t.wet_adhesion_permille > t.dry_adhesion_permille
            || t.low_adhesion_permille > t.wet_adhesion_permille
        {
            return Err(Error::Card);
        }
        Ok(Self {
            davis: d,
            tedb: t,
            fuel,
            digests: [
                Blake3::hash(davis.as_bytes()),
                Blake3::hash(tedb.as_bytes()),
            ],
        })
    }

    pub const fn card_digests(&self) -> [Blake3; 2] {
        self.digests
    }

    pub fn mass_kg(&self, vehicle: Vehicle) -> u32 {
        self.vehicle(vehicle).mass_kg
    }

    fn vehicle(&self, vehicle: Vehicle) -> &Resistance {
        match vehicle {
            Vehicle::Powered | Vehicle::Isolated => &self.davis.locomotive,
            Vehicle::Loaded => &self.davis.loaded,
            Vehicle::Empty => &self.davis.empty,
        }
    }

    pub(super) fn speed_limit(&self) -> f64 {
        f64::from(self.tedb.max_speed_kmh) / 3.6
    }
}

impl AdhesionClass {
    pub const DRY: Self = Self(0);
    pub const WET: Self = Self(1);
    pub const LOW: Self = Self(2);
}

/// Fixed inputs reduced once per consist. Force in N, mass in kg.
pub(super) struct Load<'a> {
    pub key: TableKey,
    pub mass: f64,
    pub linear: f64,
    a: f64,
    c: f64,
    power: f64,
    adhesion: f64,
    powered: f64,
    notch: usize,
    cards: &'a Cards,
}

/// Reduce the checked integer cards once, before either numerical backend
/// chooses its scale. An isolated engine adds Davis drag and no traction.
pub(crate) struct IntegerLoad {
    pub key: TableKey,
    pub powered: u32,
    pub coeff: [u64; 3],
    pub mu: u16,
}

impl<'a> Tpc<'a> {
    pub(crate) fn integer_load(&self, train: Train<'_>) -> Result<IntegerLoad, Error> {
        let key = self.resolved_key()?;
        let c = self.control;
        if c.notch > 8
            || (key.entry == EntryState::Stopped) != (c.entry_mm_s == 0)
            || c.curve.is_some_and(|b| b.decel_mm_s2 == 0)
            || c.securement_ms == Some(0)
        {
            return Err(Error::Control);
        }
        let t = &self.cards.tedb;
        let mu = match key.adhesion {
            AdhesionClass::DRY => t.dry_adhesion_permille,
            AdhesionClass::WET => t.wet_adhesion_permille,
            AdhesionClass::LOW => t.low_adhesion_permille,
            _ => return Err(Error::Friction),
        };
        let placed = train.consist.vehicles();
        if placed.len() != train.vehicles.len() {
            return Err(Error::Makeup);
        }
        let mut powered = 0_u32;
        let mut coeff = [0_u64; 3];
        for (&kind, car) in train.vehicles.iter().zip(placed) {
            let row = self.cards.vehicle(kind);
            // Partial loads retain this family's Davis coefficients, but
            // never change the adhesive weight of a locomotive.
            let valid = if kind == Vehicle::Loaded {
                car.mass_kg > u64::from(self.cards.davis.empty.mass_kg)
                    && car.mass_kg <= u64::from(row.mass_kg)
            } else {
                car.mass_kg == u64::from(row.mass_kg)
            };
            if !valid {
                return Err(Error::Makeup);
            }
            if kind == Vehicle::Powered {
                powered = powered.checked_add(1).ok_or(Error::Makeup)?;
            }
            for (sum, value) in coeff
                .iter_mut()
                .zip([row.a_mn, row.b_mn_s_m, row.c_mn_s2_m2])
            {
                *sum = sum.checked_add(u64::from(value)).ok_or(Error::Makeup)?;
            }
        }
        Ok(IntegerLoad {
            key,
            powered,
            coeff,
            mu,
        })
    }

    pub(super) fn load(&self, train: Train<'_>) -> Result<Load<'a>, Error> {
        let IntegerLoad {
            key,
            powered,
            coeff,
            mu,
        } = self.integer_load(train)?;
        let c = self.control;
        let t = &self.cards.tedb;
        let [a, linear, quadratic] = coeff.map(|value| value as f64 / 1000.0);
        Ok(Load {
            key,
            mass: train.consist.mass_kg() as f64,
            linear,
            a,
            c: quadratic,
            power: f64::from(c.notch) * f64::from(t.rail_power_w) / 8.0,
            adhesion: f64::from(mu)
                * f64::from(self.cards.davis.locomotive.mass_kg)
                * STANDARD_GRAVITY
                / 1000.0,
            powered: f64::from(powered),
            notch: usize::from(c.notch),
            cards: self.cards,
        })
    }
}

impl Load<'_> {
    pub fn at(&self, sample: Sample, speed: f64) -> Forces {
        let t = &self.cards.tedb;
        let continuous = f64::from(t.continuous_force_n);
        let available = if self.notch == 0 {
            0.0
        } else if speed <= 0.0 {
            continuous
        } else {
            continuous.min(self.power / speed)
        };
        let kmh = speed * 3.6;
        let cutout = f64::from(t.brake_cutout_kmh);
        let dynamic = if kmh <= cutout {
            0.0
        } else {
            let ramp = ((kmh - cutout) / (f64::from(t.brake_full_kmh) - cutout)).min(1.0);
            (f64::from(t.brake_power_w) / speed).min(f64::from(t.brake_force_n)) * ramp
        };
        let grade_n =
            self.mass * STANDARD_GRAVITY * f64::from(sample.grade.mass_weighted_ppm) / 1e6;
        let grade_n = if cfg!(feature = "mut-grade-sign-flipped") && grade_n != 0.0 {
            static FIRST: std::sync::Once = std::sync::Once::new();
            FIRST.call_once(|| {
                eprintln!("MUTANT_ACTIVATED: mut-grade-sign-flipped (reverse the grade force)");
            });
            -grade_n
        } else {
            grade_n
        };
        Forces {
            grade: sample.grade,
            grade_n,
            curve_n: sample.curve_n,
            davis_n: self.a + speed * (self.linear + speed * self.c),
            effort_n: self.powered * available.min(self.adhesion),
            dynamic_capacity_n: self.powered * dynamic.min(self.adhesion),
            adhesion_limited: self.powered > 0.0 && available > self.adhesion,
            unsupported_curvature: sample.unsupported_curvature,
        }
    }

    /// Fractional duty during a speed hold alternates the commanded notch
    /// with idle. Isolated engines consume no traction fuel.
    pub fn fuel_ml_s(&self, duty: f64) -> f64 {
        let rates = &self.cards.fuel.0;
        let idle = f64::from(rates[0]);
        self.powered * (idle + duty * (f64::from(rates[self.notch]) - idle)) / 1000.0
    }
}
