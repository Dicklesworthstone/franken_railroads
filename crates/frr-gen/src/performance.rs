//! Shortline-1 synthetic steady-state force balance (§14.4). Speed is
//! measured in mm/s. All forces are exact rationals in millinewtons.
use frr_core::{
    ContentHash,
    quantity::{Kg, QuantityFault, Rational},
};
use serde::Deserialize;

pub(crate) const DAVIS: &str = include_str!("../cards/davis-sl1-v1.toml");
pub(crate) const TEDB: &str = include_str!("../cards/tedb-sl1-v1.toml");
const DAVIS_DIGEST: &str = "2649df19aa826891fbb32a59627be0a0f5afcd921e9d8511cec3e5774b6d9d43";
const TEDB_DIGEST: &str = "d0edf3ed79df8625d9a44eb2f4f83e15bfd8d1532e8b4255c583f84b80122780";

// Standard gravity is exactly 9.80665 m/s².
const GRAVITY_E5: i128 = 980665;

#[derive(Debug, PartialEq, Eq)]
pub enum PerformanceError {
    CardMismatch(&'static str),
    InvalidCard,
    InvalidMakeup,
    InvalidNotch,
    SpeedAboveCardLimit,
    Arithmetic(QuantityFault),
}

impl From<QuantityFault> for PerformanceError {
    fn from(error: QuantityFault) -> Self {
        Self::Arithmetic(error)
    }
}
impl std::fmt::Display for PerformanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Self::CardMismatch(card) = self {
            return write!(f, "RC-540: card binding mismatch for {card}");
        }
        write!(f, "shortline force balance: {self:?}")
    }
}
impl std::error::Error for PerformanceError {}

#[derive(Deserialize)]
struct Vehicle {
    mass_kg: u32,
    a_mn: i32,
    b_mn_s_m: i32,
    c_mn_s2_m2: i32,
}

impl Vehicle {
    fn resistance_mn(&self, speed: u32, count: u32) -> Result<Rational, QuantityFault> {
        let v = i128::from(speed);
        let polynomial = i128::from(self.a_mn) * 1_000_000
            + i128::from(self.b_mn_s_m) * 1000 * v
            + i128::from(self.c_mn_s2_m2) * v * v;
        Rational::new(i128::from(count) * polynomial, 1_000_000)
    }
}

#[derive(Deserialize)]
struct Davis {
    loaded: Vehicle,
    empty: Vehicle,
    locomotive: Vehicle,
}

#[derive(Deserialize)]
struct TeDb {
    rail_power_w: u32,
    continuous_force_n: u32,
    brake_power_w: u32,
    brake_force_n: u32,
    brake_cutout_kmh: u32,
    brake_full_kmh: u32,
    max_speed_kmh: u32,
    dry_adhesion_permille: u32,
    wet_adhesion_permille: u32,
    low_adhesion_permille: u32,
}

/// Coefficient factor applied to each of the three pinned vehicle rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DavisScale {
    Lower,
    Nominal,
    Higher,
}
impl DavisScale {
    fn tenths(self) -> i32 {
        match self {
            Self::Lower => 7,
            Self::Nominal => 10,
            Self::Higher => 13,
        }
    }
}

/// Synthetic cases from §14.4. The negative-B vehicle counts as one of the
/// loaded cars in the makeup. To add it to a reference train, increment that
/// count and the train's measured length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DavisSensitivity {
    Scale {
        a: DavisScale,
        b: DavisScale,
        c: DavisScale,
    },
    OneNegativeBLoadedCar,
}

/// Vehicle classes with distinct mass and drag on the pinned Davis card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VehicleClass {
    LoadedCar,
    EmptyCar,
    Locomotive,
}

#[derive(Clone, Copy, Debug)]
pub enum RailCondition {
    Dry,
    Wet,
    LowAdhesion,
}

/// Isolated locomotives remain in the consist and contribute weight and drag.
#[derive(Clone, Copy, Debug)]
pub struct Makeup {
    pub loaded_cars: u32,
    pub empty_cars: u32,
    pub locomotives: u32,
    pub powered_locomotives: u32,
}

#[derive(Debug)]
pub struct ForceBalance {
    pub gross_mass: Kg,
    pub tractive_effort_mn: Rational,
    pub davis_resistance_mn: Rational,
    /// Positive uphill, negative downhill.
    pub grade_force_mn: Rational,
    pub net_force_mn: Rational,
}

pub struct ShortlinePerformance {
    davis: Davis,
    tedb: TeDb,
    davis_digest: ContentHash,
    tedb_digest: ContentHash,
    special_loaded: Option<Vehicle>,
}

impl ShortlinePerformance {
    /// Content addresses of the effective Davis case and pinned TE/DB card, in that order.
    pub fn card_digests(&self) -> [ContentHash; 2] {
        [self.davis_digest, self.tedb_digest]
    }

    pub fn load() -> Result<Self, PerformanceError> {
        Self::from_card_bytes(DAVIS, TEDB)
    }

    /// Load only the two version-pinned Shortline-1 fixture cards.
    pub fn from_card_bytes(davis: &str, tedb: &str) -> Result<Self, PerformanceError> {
        for (name, bytes, digest) in [
            ("davis:sl1-synthetic/v1", davis, DAVIS_DIGEST),
            ("tedb:sl1-synthetic/v1", tedb, TEDB_DIGEST),
        ] {
            if !crate::card::binding_matches(
                name,
                ContentHash::hash(bytes.as_bytes()).to_string() == digest,
            ) {
                return Err(PerformanceError::CardMismatch(name));
            }
        }
        Ok(Self {
            special_loaded: None,
            davis_digest: ContentHash::hash(davis.as_bytes()),
            tedb_digest: ContentHash::hash(tedb.as_bytes()),
            davis: toml::from_str(davis).map_err(|_| PerformanceError::InvalidCard)?,
            tedb: toml::from_str(tedb).map_err(|_| PerformanceError::InvalidCard)?,
        })
    }

    /// Load a sensitivity case. Its digest commits to the base card and the
    /// declared transformation; the nominal case retains its original digest.
    pub fn load_sensitivity(case: DavisSensitivity) -> Result<Self, PerformanceError> {
        let mut model = Self::load()?;
        let mut bytes = b"frr.gen.shortline-davis-sensitivity.v1\0".to_vec();
        bytes.extend_from_slice(model.davis_digest.as_bytes());
        match case {
            DavisSensitivity::Scale { a, b, c } => {
                let factors = [a.tenths(), b.tenths(), c.tenths()];
                if factors == [10; 3] {
                    return Ok(model);
                }
                bytes.push(0);
                for factor in factors {
                    bytes.extend_from_slice(&factor.to_be_bytes());
                }
                // Every coefficient in the version-pinned base is a multiple of ten.
                for vehicle in [
                    &mut model.davis.loaded,
                    &mut model.davis.empty,
                    &mut model.davis.locomotive,
                ] {
                    vehicle.a_mn = vehicle.a_mn / 10 * factors[0];
                    vehicle.b_mn_s_m = vehicle.b_mn_s_m / 10 * factors[1];
                    vehicle.c_mn_s2_m2 = vehicle.c_mn_s2_m2 / 10 * factors[2];
                }
            }
            DavisSensitivity::OneNegativeBLoadedCar => {
                let b_mn_s_m: i32 = -5000;
                bytes.push(1);
                bytes.extend_from_slice(&b_mn_s_m.to_be_bytes());
                model.special_loaded = Some(Vehicle {
                    b_mn_s_m,
                    ..model.davis.loaded
                });
            }
        }
        model.davis_digest = ContentHash::hash(&bytes);
        Ok(model)
    }

    /// Nominal gross mass of one vehicle on the loaded Shortline card.
    pub fn vehicle_mass_kg(&self, class: VehicleClass) -> Kg {
        let row = match class {
            VehicleClass::LoadedCar => &self.davis.loaded,
            VehicleClass::EmptyCar => &self.davis.empty,
            VehicleClass::Locomotive => &self.davis.locomotive,
        };
        Kg::new(u64::from(row.mass_kg))
    }

    pub fn speed_limit_mm_s(&self) -> u32 {
        self.tedb.max_speed_kmh * 10_000 / 36
    }

    /// At zero speed the continuous and adhesion limits determine starting effort.
    /// The supplied grade is a constant synthetic test grade, in parts per million.
    pub fn balance(
        &self,
        makeup: Makeup,
        notch: u8,
        rail: RailCondition,
        grade_ppm: i32,
        speed_mm_s: u32,
    ) -> Result<ForceBalance, PerformanceError> {
        if makeup.locomotives == 0 || makeup.powered_locomotives > makeup.locomotives {
            return Err(PerformanceError::InvalidMakeup);
        }
        if notch > 8 {
            return Err(PerformanceError::InvalidNotch);
        }
        if speed_mm_s > self.speed_limit_mm_s() {
            return Err(PerformanceError::SpeedAboveCardLimit);
        }
        let special_count = u32::from(self.special_loaded.is_some());
        let ordinary_loads = makeup
            .loaded_cars
            .checked_sub(special_count)
            .ok_or(PerformanceError::InvalidMakeup)?;
        let mut gross = 0_u64;
        let mut davis = Rational::ZERO;
        for (row, count) in [
            (&self.davis.loaded, ordinary_loads),
            (
                self.special_loaded.as_ref().unwrap_or(&self.davis.loaded),
                special_count,
            ),
            (&self.davis.empty, makeup.empty_cars),
            (&self.davis.locomotive, makeup.locomotives),
        ] {
            gross += u64::from(count) * u64::from(row.mass_kg);
            davis = davis.checked_add(row.resistance_mn(speed_mm_s, count)?)?;
        }
        let grade = Rational::new(
            i128::from(gross) * GRAVITY_E5 * i128::from(grade_ppm),
            100_000_000,
        )?;
        let coefficient = match rail {
            RailCondition::Dry => self.tedb.dry_adhesion_permille,
            RailCondition::Wet => self.tedb.wet_adhesion_permille,
            RailCondition::LowAdhesion => self.tedb.low_adhesion_permille,
        };
        let adhesion = Rational::new(
            i128::from(coefficient) * i128::from(self.davis.locomotive.mass_kg) * GRAVITY_E5,
            100_000,
        )?;
        let continuous = Rational::from_integer(i128::from(self.tedb.continuous_force_n) * 1000);
        let mut per_loco = adhesion.min(continuous);
        if notch == 0 {
            per_loco = Rational::ZERO;
        } else if speed_mm_s > 0 {
            let power_limit = Rational::new(
                i128::from(notch) * i128::from(self.tedb.rail_power_w) * 1_000_000,
                8 * u128::from(speed_mm_s),
            )?;
            if cfg!(feature = "mut-tedb-max-not-min") {
                eprintln!("MUTANT_ACTIVATED: mut-tedb-max-not-min (use largest force limit)");
                per_loco = adhesion.max(continuous).max(power_limit);
            } else {
                per_loco = per_loco.min(power_limit);
            }
        }
        let effort = per_loco.checked_mul(Rational::from_integer(i128::from(
            makeup.powered_locomotives,
        )))?;
        Ok(ForceBalance {
            gross_mass: Kg::new(gross),
            tractive_effort_mn: effort,
            davis_resistance_mn: davis,
            grade_force_mn: grade,
            net_force_mn: effort.checked_sub(davis)?.checked_sub(grade)?,
        })
    }

    /// Maximum sustainable integer speed under the card limit. The pinned
    /// aggregate Davis terms are nonnegative, even with the one negative-B car
    /// (the required locomotive contributes +35 N·s/m). Available effort never
    /// rises with speed, so feasible speeds form a prefix.
    pub fn sustaining_speed_mm_s(
        &self,
        makeup: Makeup,
        notch: u8,
        rail: RailCondition,
        grade_ppm: i32,
    ) -> Result<Option<u32>, PerformanceError> {
        let feasible = |speed| {
            self.balance(makeup, notch, rail, grade_ppm, speed)
                .map(|b| b.net_force_mn >= Rational::ZERO)
        };
        if !feasible(0)? {
            return Ok(None);
        }
        let (mut low, mut high) = (0, self.speed_limit_mm_s());
        while low < high {
            let mid = low + (high - low).div_ceil(2);
            if feasible(mid)? {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        Ok(Some(low))
    }

    /// Dynamic braking force per active locomotive, tapering below 10 km/h.
    pub fn dynamic_brake_mn(&self, speed_mm_s: u32) -> Result<Rational, PerformanceError> {
        self.dynamic_brake_at_kmh(Rational::new(i128::from(speed_mm_s) * 36, 10_000)?)
    }

    /// Exact card-speed evaluation, including taper breakpoints that cannot
    /// be represented at the live producer's 1 mm/s resolution.
    pub fn dynamic_brake_at_kmh(&self, speed: Rational) -> Result<Rational, PerformanceError> {
        let k = &self.tedb;
        let whole = |n: u32| Rational::from_integer(i128::from(n));
        if speed < Rational::ZERO {
            return Err(QuantityFault::NegativeQuantity.into());
        }
        if speed > whole(k.max_speed_kmh) {
            return Err(PerformanceError::SpeedAboveCardLimit);
        }
        let start = whole(k.brake_cutout_kmh);
        let full = whole(k.brake_full_kmh);
        if speed <= start {
            return Ok(Rational::ZERO);
        }
        let taper = speed
            .min(full)
            .checked_sub(start)?
            .checked_div(full.checked_sub(start)?)?;
        let limit = Rational::from_integer(i128::from(k.brake_force_n) * 1000);
        // W divided by km/h, converted to mN.
        let power =
            Rational::from_integer(i128::from(k.brake_power_w) * 3600).checked_div(speed)?;
        Ok(limit.min(power).checked_mul(taper)?)
    }
}
