//! Compile the same consist, cards and spatial boundaries as the D2 TPC.
//! No floating point conversion during compilation. One force row per
//! 1/16 m/s (HYPOTHESIS), with linear interpolation inside the cell.

use super::{Fault, Q32_32 as Q, State, fixed::Scalar};
use crate::{
    ltd::{Consist, TrainGrade, train_grade},
    table::{ExitState, TableKey},
    tpc::{FuelRates, Tpc, Train, Vehicle},
};
use frr_core::{Blake3, key::EntityKey};

const GRID: i64 = 16;
const MAX_ROWS: i64 = 65_536;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rail {
    pub start_mm: i64,
    pub limit: Q,
    pub grade: TrainGrade,
    pub grade_n: Q,
    pub curve_n: Q,
}

#[derive(Clone, Debug)]
pub struct Profile {
    pub(super) key: TableKey,
    pub(super) train: EntityKey,
    pub(super) identity: Blake3,
    pub(super) entry: State,
    pub(super) target_mm: i64,
    pub(super) clear_mm: i64,
    pub(super) length_mm: i64,
    pub(super) mass: Q,
    pub(super) decel: Q,
    pub(super) air_n: Q,
    pub(super) rails: Vec<Rail>,
    pub(super) powered: u32,
    pub(super) fuel: FuelRates,
    pub(super) davis: [Q; 3],
    efforts: Vec<[Q; 2]>,
}

pub(super) fn metres(mm: i64) -> Result<Q, Fault> {
    Q::ratio(mm, 1000)
}

fn signed(n: u64) -> Result<i64, Fault> {
    i64::try_from(n).map_err(|_| Fault::Overflow)
}

fn gravity(kg: i64, ppm: i64) -> Result<Q, Fault> {
    // Multiply before dividing: 1 ppm on a heavy train is material.
    Q::ratio(980_665, 100_000)?.scaled(kg.checked_mul(ppm).ok_or(Fault::Overflow)?, 1_000_000)
}

fn curve(model: &Tpc<'_>, consist: &Consist, head: u64) -> Result<Q, Fault> {
    let sections = &model.track.sections;
    let mut sum = Q::ZERO;
    for car in consist.vehicles() {
        let at = head.checked_sub(car.centre_mm).ok_or(Fault::Geometry)?;
        let i = sections.partition_point(|s| s.rail.to_mm <= at);
        let radius = sections
            .get(i)
            .and_then(|s| s.radius_m)
            .ok_or(Fault::Curvature)?;
        if radius != 0 {
            let kg = signed(car.mass_kg)?;
            let k = i64::from(model.control.curve_ppm_m);
            let force = Q::ratio(980_665, 100_000)?.scaled(
                kg.checked_mul(k).ok_or(Fault::Overflow)?,
                1_000_000 * i64::from(radius),
            )?;
            sum = sum.checked_add(force)?;
        }
    }
    Ok(sum)
}

// Interpolate net available forces, after each powered engine's own
// adhesion and equipment limits. A dead engine still adds mass and drag.
fn grid(model: &Tpc<'_>, mu: u16, powered: u32, speed_limit: Q) -> Result<Vec<[Q; 2]>, Fault> {
    let t = &model.cards.tedb;
    let weight = i64::from(model.cards.mass_kg(Vehicle::Powered));
    let adhesion = gravity(weight, 1000 * i64::from(mu))?;
    let continuous = Q::integer(i64::from(t.continuous_force_n))?.min(adhesion);
    let notch = i64::from(model.control.notch);
    let power = Q::ratio(i64::from(t.rail_power_w) * notch, 8)?;
    let cutout = Q::ratio(5 * i64::from(t.brake_cutout_kmh), 18)?;
    let ramp = Q::ratio(5 * i64::from(t.brake_full_kmh - t.brake_cutout_kmh), 18)?;
    let count = (speed_limit.bits() >> 28) + 2;
    if count > MAX_ROWS {
        return Err(Fault::Overflow);
    }
    let mut rows = Vec::with_capacity(count as usize);
    for index in 0..count {
        let v = Q::ratio(index, GRID)?;
        let tractive = if notch == 0 {
            Q::ZERO
        } else if index == 0 {
            continuous
        } else {
            continuous.min(power.scaled(GRID, index)?)
        };
        let dynamic = if v <= cutout {
            Q::ZERO
        } else {
            let duty = v.checked_sub(cutout)?.checked_div(ramp)?.min(Q::ONE);
            let capacity = Q::ratio(i64::from(t.brake_power_w) * GRID, index)?
                .min(Q::integer(i64::from(t.brake_force_n))?);
            capacity.checked_mul(duty)?.min(adhesion)
        };
        rows.push([
            tractive.scaled(i64::from(powered), 1)?,
            dynamic.scaled(i64::from(powered), 1)?,
        ]);
    }
    Ok(rows)
}

impl Profile {
    pub fn compile(model: &Tpc<'_>, train: Train<'_>) -> Result<Self, Fault> {
        let parts = model.integer_load(train)?;
        let key = parts.key;
        let control = model.control;
        let brake = control
            .curve
            .filter(|c| c.class == key.class)
            .ok_or(Fault::BrakeCurve)?;
        let consist = train.consist;
        let track = model.track;
        let envelopes = track.check_support(key, consist)?;
        let length_mm = signed(consist.length_mm())?;
        let target_mm = signed(track.timing.target_mm)?;
        metres(target_mm)?;
        let clear_mm = signed(track.timing.protected_exit_mm)?
            .checked_add(length_mm)
            .ok_or(Fault::Overflow)?;
        let kg = signed(consist.mass_kg())?;
        let mass = Q::integer(kg)?;
        let speed_limit = Q::ratio(5 * i64::from(model.cards.tedb.max_speed_kmh), 18)?;
        let efforts = grid(model, parts.mu, parts.powered, speed_limit)?;
        let mut davis = [Q::ZERO; 3];
        for (dst, value) in davis.iter_mut().zip(parts.coeff) {
            *dst = Q::ratio(signed(value)?, 1000)?;
        }

        let mut bytes = b"frr.micro.live.profile.v1\0".to_vec();
        key.encode(&mut bytes);
        let revision = consist.revision();
        bytes.extend(revision.train.to_bytes());
        bytes.extend(revision.rev.to_le_bytes());
        bytes.extend(revision.digest.as_bytes());
        bytes.extend(track.profile().as_bytes());
        for pin in model.cards.card_digests() {
            bytes.extend(pin.as_bytes());
        }
        bytes.extend(model.cards.fuel.digest().as_bytes());
        for n in [kg, length_mm, clear_mm, target_mm] {
            bytes.extend(n.to_le_bytes());
        }
        for n in [
            brake.decel_mm_s2,
            brake.pneumatic_mm_s2,
            control.entry_mm_s,
            control.curve_ppm_m,
        ] {
            bytes.extend(n.to_le_bytes());
        }
        bytes.push(control.notch);
        bytes.extend((train.vehicles.len() as u64).to_le_bytes());
        for (kind, car) in train.vehicles.iter().zip(consist.vehicles()) {
            bytes.push(*kind as u8);
            bytes.extend(car.entity.to_bytes());
            bytes.extend(car.centre_mm.to_le_bytes());
            bytes.extend(car.mass_kg.to_le_bytes());
        }
        bytes.extend((envelopes.len() as u64).to_le_bytes());
        for e in envelopes {
            bytes.extend(e.label.as_bytes());
            bytes.extend(e.from_mm.to_le_bytes());
            bytes.extend(e.to_mm.to_le_bytes());
            bytes.extend(e.grade_ppm.to_le_bytes());
        }
        let mut rails = Vec::new();
        for at in track
            .events(consist)
            .into_iter()
            .take_while(|&x| x < track.timing.target_mm)
        {
            let grade = train_grade(consist, at, &track.line).map_err(crate::tpc::Error::from)?;
            let row = Rail {
                start_mm: signed(at)?,
                limit: metres(i64::from(track.limit_mm_s(consist, at)))?.min(speed_limit),
                grade,
                grade_n: gravity(kg, i64::from(grade.mass_weighted_ppm))?,
                curve_n: curve(model, consist, at)?,
            };
            bytes.extend(row.start_mm.to_le_bytes());
            bytes.extend(row.limit.bits().to_le_bytes());
            bytes.extend(row.grade.mass_weighted_ppm.to_le_bytes());
            bytes.extend(row.grade.error_ppm.to_le_bytes());
            bytes.extend(row.curve_n.bits().to_le_bytes());
            rails.push(row);
        }
        let entry = State {
            pos_mm: signed(track.timing.entry_mm)?,
            v: metres(i64::from(control.entry_mm_s))?,
            notch: control.notch,
        };
        if entry.v > rails.first().ok_or(Fault::Geometry)?.limit {
            return Err(Fault::Overspeed);
        }
        Ok(Self {
            key,
            train: revision.train,
            identity: Blake3::hash(&bytes),
            entry,
            target_mm,
            clear_mm,
            length_mm,
            mass,
            rails,
            davis,
            efforts,
            decel: metres(i64::from(brake.decel_mm_s2))?,
            air_n: mass.scaled(i64::from(brake.pneumatic_mm_s2), 1000)?,
            powered: parts.powered,
            fuel: model.cards.fuel,
        })
    }

    pub fn identity(&self) -> Blake3 {
        self.identity
    }
    pub fn key(&self) -> TableKey {
        self.key
    }
    pub fn initial(&self) -> State {
        self.entry
    }
    pub fn grades(&self) -> impl Iterator<Item = TrainGrade> + '_ {
        self.rails.iter().map(|r| r.grade)
    }
    pub(super) fn stop_at_target(&self) -> bool {
        self.key.exit != ExitState::Pass
    }

    pub(super) fn resistance<S: Scalar>(&self, row: Rail, v: S) -> Result<S, Fault> {
        let [a, b, c] = self.davis.map(S::of);
        a.plus(v.times(b.plus(v.times(c)?)?)?)?
            .plus(S::of(row.curve_n))
    }
    pub(super) fn effort<S: Scalar>(&self, v: S) -> Result<[S; 2], Fault> {
        let i = usize::try_from(v.quantize()?.bits() >> 28).map_err(|_| Fault::Overspeed)?;
        let start = self.efforts.get(i).ok_or(Fault::Overspeed)?;
        let end = self.efforts.get(i + 1).ok_or(Fault::Overspeed)?;
        let fraction = v
            .times(S::of(Q::integer(GRID)?))?
            .minus(S::of(Q::integer(i as i64)?))?;
        let interpolate =
            |k: usize| S::of(start[k]).plus(S::of(end[k].checked_sub(start[k])?).times(fraction)?);
        Ok([interpolate(0)?, interpolate(1)?])
    }
}
