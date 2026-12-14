//! Admission of a replacement constant-speed timetable against its departure consists.

use super::{
    MovementError, MovementScript, OperatingPlan, ScheduledSwitch, TrainRun,
    interchange::BoundInterchange, wire,
};
use crate::{EntityKey, Phase, Tick, entity::EntityRoster};
use frr_core::{
    ContentHash,
    key::UnitId,
    quantity::{Kg, Mm},
};
use std::collections::BTreeMap;

/// Ordered cars and their totals after the last predeparture switch. The
/// locomotive complement contributes to gross mass and occupied track length;
/// car-distance counts only cars. Speed is the timetable's admitted speed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepartureConsist {
    pub train: EntityKey,
    pub cars: Vec<EntityKey>,
    pub car_mass: Kg,
    pub car_length: Mm,
    pub locomotive_mass: Kg,
    pub locomotive_length: Mm,
    pub speed_mm_per_s: u64,
}

impl DepartureConsist {
    pub(super) fn verify(&self, roster: &EntityRoster) -> Result<(), MovementError> {
        if roster.is_forming(self.train) {
            return Err(MovementError::Script(
                "freight formation has no committed pickup",
            ));
        }
        let train = roster
            .consist(self.train)
            .ok_or(MovementError::Script("missing departure consist"))?;
        if self.cars != train.cars
            || self.car_mass != roster.train_mass(self.train)?
            || self.car_length != roster.train_length(self.train)?
        {
            return Err(MovementError::Script(
                "departure consist differs from admitted roster",
            ));
        }
        if roster.is_locomotive_only(self.train)
            && (self.locomotive_mass == Kg::ZERO
                || self.locomotive_length == Mm::ZERO
                || self.speed_mm_per_s == 0)
        {
            return Err(MovementError::Script(
                "locomotive-only departure requires positive locomotive mass, length and speed",
            ));
        }
        Ok(())
    }

    pub(super) fn length(&self) -> Result<Mm, MovementError> {
        self.car_length
            .checked_add(self.locomotive_length)
            .map_err(|_| MovementError::Overflow)
    }

    pub(super) fn gross_mass(&self) -> Result<Kg, MovementError> {
        self.car_mass
            .checked_add(self.locomotive_mass)
            .map_err(|_| MovementError::Overflow)
    }
}

pub(super) fn admit(
    script: &MovementScript,
    switches: &[ScheduledSwitch],
    departures: &mut [DepartureConsist],
    movement_digest: ContentHash,
    interchange: &BoundInterchange,
    operating: Option<&OperatingPlan>,
) -> Result<ContentHash, MovementError> {
    if departures.len() != script.runs.len() {
        return Err(MovementError::Script(
            "one departure consist required per run",
        ));
    }
    departures.sort_unstable_by_key(|d| d.train);
    let lengths: BTreeMap<_, _> = script
        .resources
        .iter()
        .map(|r| (r.unit, r.span.length()))
        .collect();
    let mut occupation: BTreeMap<UnitId, Vec<(Tick, Tick)>> = BTreeMap::new();
    let mut events = Vec::new();
    let mut bytes = b"frr-kernel/retimed-departures/v1\0".to_vec();
    bytes.extend_from_slice(movement_digest.as_bytes());
    for (i, (run, departure)) in script.runs.iter().zip(departures.iter()).enumerate() {
        if run.train != departure.train
            || departure.speed_mm_per_s == 0
            || (departure.locomotive_mass == Kg::ZERO) != (departure.locomotive_length == Mm::ZERO)
        {
            return Err(MovementError::Script("invalid admitted departure"));
        }
        departure.gross_mass()?;
        verify_times(run, departure.length()?, departure.speed_mm_per_s, &lengths)?;
        for step in &run.steps {
            occupation
                .entry(step.unit)
                .or_default()
                .push((step.enter, step.clear));
        }
        events.push((run.steps[0].enter, Phase::Movement, run.train, i));
        bytes.extend_from_slice(&run.train.to_bytes());
        wire::write_len(&mut bytes, departure.cars.len());
        for car in &departure.cars {
            bytes.extend_from_slice(&car.to_bytes());
        }
        for value in [
            departure.car_mass.get(),
            departure.car_length.get(),
            departure.locomotive_mass.get(),
            departure.locomotive_length.get(),
            departure.speed_mm_per_s,
        ] {
            bytes.extend_from_slice(&value.to_be_bytes());
        }
    }
    for intervals in occupation.values_mut() {
        intervals.sort_unstable();
        if intervals.windows(2).any(|w| w[1].0 < w[0].1) {
            return Err(MovementError::Script(
                "retimed occupation conflicts before rear clearance",
            ));
        }
    }

    if !interchange.is_empty() {
        interchange.project_departures(script, switches, departures, operating)?;
        return Ok(ContentHash::hash(&bytes));
    }
    // Simulate the exact order of the roster's writers and first entries.
    // This includes terminal setouts that feed a later departing train.
    for (i, visit) in switches.iter().enumerate() {
        events.push((visit.at, Phase::Yard, visit.work.train, i));
    }
    events.sort_unstable();
    let mut roster = script.roster.clone();
    for (_, phase, _, index) in events {
        if phase == Phase::Yard {
            roster.switch(&switches[index].work)?;
        } else {
            departures[index].verify(&roster)?;
        }
    }
    Ok(ContentHash::hash(&bytes))
}

fn travel_ms(mm: u128, speed: u64) -> Result<i128, MovementError> {
    let millis = mm
        .checked_mul(1000)
        .ok_or(MovementError::Overflow)?
        .div_ceil(u128::from(speed));
    millis.try_into().map_err(|_| MovementError::Overflow)
}

/// At a boundary the rear arrives when the head has advanced one whole train
/// length beyond it. An exact endpoint uses head arrival, before any dwell.
/// Past the terminal the head continues into staging at the admitted speed.
pub(super) fn verify_times(
    run: &TrainRun,
    train_length: Mm,
    speed: u64,
    lengths: &BTreeMap<UnitId, Mm>,
) -> Result<(), MovementError> {
    let length = u128::from(train_length.get());
    let mut boundaries = vec![0_u128];
    for step in &run.steps {
        let mm = u128::from(lengths[&step.unit].get());
        if i128::from(step.exit.get()) - i128::from(step.enter.get()) != travel_ms(mm, speed)? {
            return Err(MovementError::Script(
                "head travel does not match admitted speed",
            ));
        }
        boundaries.push(
            boundaries
                .last()
                .copied()
                .unwrap()
                .checked_add(mm)
                .ok_or(MovementError::Overflow)?,
        );
    }
    let end = *boundaries.last().unwrap();
    let terminal_exit = run.steps.last().unwrap().exit;
    for (i, step) in run.steps.iter().enumerate() {
        let point = boundaries[i + 1]
            .checked_add(length)
            .ok_or(MovementError::Overflow)?;
        let (start_time, distance) = if point > end {
            (terminal_exit, point - end)
        } else {
            let segment = boundaries.partition_point(|&boundary| boundary < point) - 1;
            (run.steps[segment].enter, point - boundaries[segment])
        };
        let clear = i128::from(start_time.get())
            .checked_add(travel_ms(distance, speed)?)
            .ok_or(MovementError::Overflow)?;
        if i128::from(step.clear.get()) != clear {
            return Err(MovementError::Script(
                "rear clearance does not match admitted train length",
            ));
        }
    }
    Ok(())
}
