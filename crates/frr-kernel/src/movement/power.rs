//! Individual locomotive custody on the same commit as track occupation.
//!
//! The frozen plan supplies declared serviceability and a pool location. It
//! does not authorize teleportation or release a unit at a forecast time:
//! subsequent use needs the predecessor's committed final rear clearance.
use super::{DepartureConsist, EquipmentPlan, MovementError, MovementScript, TrainRun};
use crate::{EntityKey, Tick};
use frr_core::{ContentHash, key::EntityKindRegistry};
use frr_net_schema::AnchorId;
use frr_plan::{
    check::equipment::EquipmentKind,
    power::{CheckedPower, PowerPlan, check_power},
};

/// Committed custody of an individual locomotive. While `train` is present,
/// `at` is its last pool location, not a claim that it has already arrived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocomotiveState {
    pub locomotive: EntityKey,
    pub at: AnchorId,
    pub available_at: Tick,
    pub train: Option<EntityKey>,
    pub last_train: Option<EntityKey>,
}

pub(super) struct BoundPower {
    checked: CheckedPower,
}

fn binding(train: EntityKey, reason: &'static str) -> MovementError {
    MovementError::PowerBinding { train, reason }
}

impl BoundPower {
    /// Read-only named allocation shared with physical fuel admission.
    pub(super) fn checked(&self) -> &CheckedPower {
        &self.checked
    }

    pub(super) fn bind(
        plan: PowerPlan,
        script: &MovementScript,
        departures: Option<&[DepartureConsist]>,
        equipment: Option<&EquipmentPlan>,
    ) -> Result<Self, MovementError> {
        let checked = check_power(&plan).map_err(MovementError::PowerProposal)?;
        if checked.plan().duties.len() != script.runs.len() {
            return Err(MovementError::Script("one power duty required per run"));
        }
        let departures = departures.ok_or(MovementError::Script(
            "individual power requires admitted departure consists",
        ))?;
        for (run, departure) in script.runs.iter().zip(departures) {
            let duty = checked
                .duty(run.train)
                .ok_or_else(|| binding(run.train, "missing power duty"))?;
            let first = &run.steps[0];
            let last = run.steps.last().expect("validated nonempty run");
            if duty.carrier != run.railroad
                || duty.from != first.from
                || duty.to != last.to
                || duty.occupied.start != first.enter
                || duty.occupied.end != last.clear
            {
                return Err(binding(run.train, "power duty differs from physical run"));
            }
            let totals = checked.totals(run.train).ok_or(MovementError::Snapshot)?;
            if totals.mass != departure.locomotive_mass
                || totals.length != departure.locomotive_length
            {
                return Err(binding(
                    run.train,
                    "power totals differ from departure consist",
                ));
            }
            if let Some(equipment) = equipment {
                let facts = &equipment
                    .assignments
                    .iter()
                    .find(|a| a.proposed.consist.train == run.train)
                    .ok_or_else(|| binding(run.train, "missing equipment assignment"))?
                    .proposed;
                let head = facts
                    .vehicles
                    .iter()
                    .take_while(|v| v.kind == EquipmentKind::Locomotive)
                    .count();
                let assignment = checked
                    .assignment(run.train)
                    .ok_or(MovementError::Snapshot)?;
                if head != assignment.units.len()
                    || facts.vehicles[head..]
                        .iter()
                        .any(|v| v.kind == EquipmentKind::Locomotive)
                {
                    return Err(binding(
                        run.train,
                        "equipment locomotive complement differs from power assignment",
                    ));
                }
                for (vehicle, usage) in facts.vehicles[..head].iter().zip(&assignment.units) {
                    let unit = checked
                        .unit(usage.locomotive)
                        .ok_or(MovementError::Snapshot)?;
                    let mass = vehicle
                        .axles
                        .iter()
                        .try_fold(0u64, |total, axle| {
                            total.checked_add(u64::from(axle.mass_kg))
                        })
                        .ok_or(MovementError::Overflow)?;
                    if vehicle.entity != usage.locomotive
                        || mass != unit.mass.get()
                        || u64::from(vehicle.length_mm) != unit.length.get()
                    {
                        return Err(binding(
                            run.train,
                            "equipment identity or dimensions differ from assigned locomotive",
                        ));
                    }
                }
            }
        }
        Ok(Self { checked })
    }

    pub(super) fn binding(&self, previous: ContentHash) -> ContentHash {
        let mut bytes = b"frr-kernel/individual-power-replay/v1\0".to_vec();
        bytes.extend(previous.to_bytes());
        bytes.extend(self.checked.digest().to_bytes());
        ContentHash::hash(&bytes)
    }

    pub(super) fn initial(&self) -> PowerState {
        PowerState(
            self.checked
                .fleet()
                .map(|unit| LocomotiveState {
                    locomotive: unit.locomotive,
                    at: unit.at,
                    available_at: unit.available_at,
                    train: None,
                    last_train: None,
                })
                .collect(),
        )
    }

    pub(super) fn decode(&self, bytes: &[u8]) -> Result<PowerState, MovementError> {
        let mut input = bytes;
        let tag = b"frr-kernel/individual-power-state/v1\0";
        if take(&mut input, tag.len())? != tag
            || u64::from_be_bytes(fixed(&mut input)?) != self.checked.fleet().len() as u64
        {
            return Err(MovementError::Snapshot);
        }
        let mut units = Vec::with_capacity(self.checked.fleet().len());
        let registry = EntityKindRegistry::built_in().map_err(|_| MovementError::Snapshot)?;
        for unit in self.checked.fleet() {
            let locomotive = EntityKey::from_bytes(take(&mut input, 8)?, registry)
                .map_err(|_| MovementError::Snapshot)?;
            if locomotive != unit.locomotive {
                return Err(MovementError::Snapshot);
            }
            let at = AnchorId::new(u128::from_be_bytes(fixed(&mut input)?));
            let available_at = Tick::new(i64::from_be_bytes(fixed(&mut input)?));
            let mut trains = [None, None];
            for train in &mut trains {
                *train = match take(&mut input, 1)?[0] {
                    0 => None,
                    1 => {
                        let key = EntityKey::from_bytes(take(&mut input, 8)?, registry)
                            .map_err(|_| MovementError::Snapshot)?;
                        if !self
                            .checked
                            .assignment(key)
                            .is_some_and(|a| a.units.iter().any(|u| u.locomotive == locomotive))
                        {
                            return Err(MovementError::Snapshot);
                        }
                        Some(key)
                    }
                    _ => return Err(MovementError::Snapshot),
                };
            }
            units.push(LocomotiveState {
                locomotive,
                at,
                available_at,
                train: trains[0],
                last_train: trains[1],
            });
        }
        if !input.is_empty() {
            return Err(MovementError::Snapshot);
        }
        let state = PowerState(units);
        if state.encode() != bytes {
            return Err(MovementError::Snapshot);
        }
        Ok(state)
    }

    pub(super) fn enter(
        &self,
        state: &mut PowerState,
        run: &TrainRun,
        first: bool,
        at: Tick,
    ) -> Result<(), MovementError> {
        let assignment = self
            .checked
            .assignment(run.train)
            .ok_or(MovementError::Snapshot)?;
        let duty = self
            .checked
            .duty(run.train)
            .ok_or(MovementError::Snapshot)?;
        for usage in &assignment.units {
            let unit = state.unit_mut(usage.locomotive)?;
            let fault = |reason| MovementError::PowerEntry {
                train: run.train,
                locomotive: usage.locomotive,
                reason,
            };
            if first {
                if unit.train.is_some() {
                    return Err(fault("locomotive still held by a train"));
                }
                if unit.at != duty.from {
                    return Err(fault("locomotive at another pool location"));
                }
                if unit.available_at > at {
                    return Err(fault("locomotive turnaround not complete"));
                }
                if unit.last_train != self.checked.predecessor(run.train, usage.locomotive) {
                    return Err(fault("predecessor has not physically released locomotive"));
                }
                unit.train = Some(run.train);
            } else if unit.train != Some(run.train) {
                return Err(fault("train no longer holds its assigned locomotive"));
            }
        }
        Ok(())
    }

    pub(super) fn release(
        &self,
        state: &mut PowerState,
        run: &TrainRun,
        at: Tick,
    ) -> Result<(), MovementError> {
        let assignment = self
            .checked
            .assignment(run.train)
            .ok_or(MovementError::Snapshot)?;
        let duty = self
            .checked
            .duty(run.train)
            .ok_or(MovementError::Snapshot)?;
        let available_at = at
            .checked_add(duty.turnaround)
            .map_err(|_| MovementError::Overflow)?;
        for usage in &assignment.units {
            let unit = state.unit_mut(usage.locomotive)?;
            if unit.train != Some(run.train) {
                return Err(MovementError::PowerEntry {
                    train: run.train,
                    locomotive: usage.locomotive,
                    reason: "release without locomotive custody",
                });
            }
            unit.train = None;
            unit.last_train = Some(run.train);
            unit.at = duty.to;
            unit.available_at = available_at;
        }
        Ok(())
    }
}

pub(super) struct PowerState(pub(super) Vec<LocomotiveState>);
impl PowerState {
    fn unit_mut(&mut self, locomotive: EntityKey) -> Result<&mut LocomotiveState, MovementError> {
        let i = self
            .0
            .binary_search_by_key(&locomotive, |unit| unit.locomotive)
            .map_err(|_| MovementError::Snapshot)?;
        Ok(&mut self.0[i])
    }
    pub(super) fn encode(&self) -> Vec<u8> {
        let mut bytes = b"frr-kernel/individual-power-state/v1\0".to_vec();
        bytes.extend((self.0.len() as u64).to_be_bytes());
        for unit in &self.0 {
            bytes.extend(unit.locomotive.to_bytes());
            bytes.extend(unit.at.to_bytes());
            bytes.extend(unit.available_at.to_bytes());
            for train in [unit.train, unit.last_train] {
                bytes.push(u8::from(train.is_some()));
                if let Some(train) = train {
                    bytes.extend(train.to_bytes());
                }
            }
        }
        bytes
    }
}

fn take<'a>(bytes: &mut &'a [u8], count: usize) -> Result<&'a [u8], MovementError> {
    let (field, rest) = bytes
        .split_at_checked(count)
        .ok_or(MovementError::Snapshot)?;
    *bytes = rest;
    Ok(field)
}
fn fixed<const N: usize>(bytes: &mut &[u8]) -> Result<[u8; N], MovementError> {
    take(bytes, N)?
        .try_into()
        .map_err(|_| MovementError::Snapshot)
}
