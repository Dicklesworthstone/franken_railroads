//! Physical fuel stocks and powered head-traversal consumption.
//! This finite synthetic model meters only [head entry, head exit). Rear
//! clearance keeps locomotive custody but never adds a second burn interval.
//! Rates are scenario data, not calibrated locomotive performance. Waiting,
//! terminal runout, idling, refuelling duration and money are outside this model.
use super::{
    MovementError, MovementEvent, MovementReplay, MovementScript, MovementStage, ReplayEvent,
    power::{BoundPower, PowerState},
};
use crate::{
    EntityKey, EventKey, KernelFault, Phase, Tick,
    frontier::Frontier,
    scheduler::{Request, Scheduler},
};
use frr_core::{ContentHash, key::UnitId, time::TickInterval};
use frr_net_schema::AnchorId;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
mod wire;
/// Exact denominator of every fuel quantity: milliseconds in an hour.
pub const FUEL_DENOMINATOR: u64 = 3_600_000;
fn serialize_anchor<S: serde::Serializer>(at: &AnchorId, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&format!("{:032x}", at.get()))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelRateCard {
    pub id: String,
    pub version: u32,
    pub ml_per_hour: [u64; 9],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FuelTank {
    pub locomotive: EntityKey,
    pub capacity_ml: u64,
    pub opening_ml: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FuelPad {
    pub id: u32,
    #[serde(serialize_with = "serialize_anchor")]
    pub at: AnchorId,
    pub capacity_ml: u64,
    pub opening_ml: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FuelSupply {
    pub id: u64,
    pub pad: u32,
    pub at: Tick,
    pub millilitres: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FuelRefuel {
    pub id: u64,
    pub pad: u32,
    pub locomotive: EntityKey,
    pub at: Tick,
    pub millilitres: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FuelNotch {
    pub train: EntityKey,
    pub notch: u8,
}
/// Complete synthetic stock/rate inputs. The caller joins notches to the
/// force-model inputs; the kernel requires every run and named fleet tank.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelPlan {
    pub rates: FuelRateCard,
    pub tanks: Vec<FuelTank>,
    pub pads: Vec<FuelPad>,
    pub supplies: Vec<FuelSupply>,
    pub refuels: Vec<FuelRefuel>,
    pub notches: Vec<FuelNotch>,
    /// Fixed book/observation boundaries split only actually entered travel.
    pub meter_at: Vec<Tick>,
    /// Actual stock carried from a completed physical prefix. Opening fields
    /// retain their original scenario basis; the seed never creates a purchase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continuation: Option<FuelContinuation>,
}

/// A checked, immutable stock handoff produced only by an actual replay.
/// Its journal remains with that replay; the next phase emits only new facts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelContinuation {
    through: Tick,
    epoch: ContentHash,
    source: ContentHash,
    checkpoint: ContentHash,
    rates: FuelRateCard,
    tanks: Vec<FuelTank>,
    pads: Vec<FuelPad>,
    state: FuelState,
    #[serde(serialize_with = "serialize_positions")]
    positions: Vec<(EntityKey, AnchorId, Tick)>,
    supplies: BTreeSet<u64>,
    refuels: BTreeSet<u64>,
}

fn serialize_positions<S: serde::Serializer>(
    positions: &[(EntityKey, AnchorId, Tick)],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(
        positions.iter().map(|(locomotive, at, available)| {
            (locomotive, format!("{:032x}", at.get()), available)
        }),
    )
}

impl FuelContinuation {
    pub fn through(&self) -> Tick {
        self.through
    }

    fn initial(&self) -> FuelRuntime {
        FuelRuntime {
            tanks: self
                .state
                .tanks
                .iter()
                .map(|&stock| Tank {
                    stock,
                    active: None,
                })
                .collect(),
            pads: self.state.pads.clone(),
        }
    }
}
/// Consumption identity is (committed_by, locomotive); several powered units
/// can share one actual head-exit or meter transaction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelEvent {
    pub committed_by: EventKey,
    pub kind: FuelEventKind,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FuelEventKind {
    Acquired {
        supply: u64,
        pad: u32,
        millilitres: u64,
    },
    Refuelled {
        refuel: u64,
        pad: u32,
        locomotive: EntityKey,
        millilitres: u64,
    },
    Consumed {
        locomotive: EntityKey,
        train: EntityKey,
        unit: UnitId,
        interval: TickInterval,
        millilitres: u64,
        notch: u8,
        rate_id: String,
        rate_version: u32,
        ml_per_hour: u64,
        light_engine: bool,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FuelTankState {
    pub locomotive: EntityKey,
    pub capacity_ml: u64,
    /// Opening plus refuels less committed whole-millilitre consumption.
    pub millilitres: u64,
    /// Accrued fractional consumption: numerator / FUEL_DENOMINATOR.
    /// Exact entry sufficiency includes it; it is not fresh usable stock.
    pub remainder: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FuelPadState {
    pub id: u32,
    #[serde(serialize_with = "serialize_anchor")]
    pub at: AnchorId,
    pub capacity_ml: u64,
    pub millilitres: u64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelState {
    pub tanks: Vec<FuelTankState>,
    pub pads: Vec<FuelPadState>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FuelError {
    InvalidPlan(&'static str),
    NamedPowerRequired,
    TankShortage {
        locomotive: EntityKey,
        train: EntityKey,
        unit: UnitId,
        available_ml: u64,
        required_ml: u128,
    },
    PadShortage {
        pad: u32,
        available_ml: u64,
        requested_ml: u64,
    },
    TankCapacity {
        locomotive: EntityKey,
        capacity_ml: u64,
        attempted_ml: u128,
    },
    PadCapacity {
        pad: u32,
        capacity_ml: u64,
        attempted_ml: u128,
    },
    LocomotiveHeld {
        locomotive: EntityKey,
        train: EntityKey,
    },
    RefuelLocation {
        locomotive: EntityKey,
        pad: u32,
        actual: AnchorId,
        required: AnchorId,
    },
}
impl std::fmt::Display for FuelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("physical fuel: ")?;
        match self {
            Self::TankShortage {
                locomotive,
                train,
                unit,
                available_ml,
                required_ml,
            } => write!(
                f,
                "TankShortage locomotive={} train={} unit={} available_ml={available_ml} required_ml={required_ml}",
                locomotive.serial(),
                train.serial(),
                unit.get()
            ),
            Self::PadShortage {
                pad,
                available_ml,
                requested_ml,
            } => write!(
                f,
                "PadShortage pad={pad} available_ml={available_ml} requested_ml={requested_ml}"
            ),
            Self::LocomotiveHeld { locomotive, train } => write!(
                f,
                "LocomotiveHeld locomotive={} train={}",
                locomotive.serial(),
                train.serial()
            ),
            Self::RefuelLocation {
                locomotive,
                pad,
                actual,
                required,
            } => write!(
                f,
                "RefuelLocation locomotive={} pad={pad} actual={} required={}",
                locomotive.serial(),
                actual.get(),
                required.get()
            ),
            Self::TankCapacity {
                locomotive,
                capacity_ml,
                attempted_ml,
            } => write!(
                f,
                "TankCapacity locomotive={} capacity_ml={capacity_ml} attempted_ml={attempted_ml}",
                locomotive.serial()
            ),
            Self::PadCapacity {
                pad,
                capacity_ml,
                attempted_ml,
            } => write!(
                f,
                "PadCapacity pad={pad} capacity_ml={capacity_ml} attempted_ml={attempted_ml}"
            ),
            Self::NamedPowerRequired => f.write_str("NamedPowerRequired"),
            Self::InvalidPlan(reason) => write!(f, "InvalidPlan {reason}"),
        }
    }
}
impl std::error::Error for FuelError {}
impl From<FuelError> for MovementError {
    fn from(value: FuelError) -> Self {
        Self::Fuel(value)
    }
}
#[derive(Clone, Copy)]
enum Action {
    Supply(FuelSupply),
    Refuel(FuelRefuel),
    Meter(Tick),
}
impl Action {
    fn at(self) -> Tick {
        match self {
            Self::Supply(row) => row.at,
            Self::Refuel(row) => row.at,
            Self::Meter(at) => at,
        }
    }
    fn phase(self) -> Phase {
        match self {
            Self::Supply(_) => Phase::InfraChange,
            // Rear Release precedes refuelling, but same-tick Movement does not.
            Self::Refuel(_) => Phase::Grant,
            // Head exits are closed; any new same-tick entry has accrued no time.
            Self::Meter(_) => Phase::Observe,
        }
    }
    fn id(self) -> u64 {
        match self {
            Self::Supply(row) => row.id,
            Self::Refuel(row) => row.id,
            Self::Meter(_) => 0,
        }
    }
}
pub(super) struct BoundFuel {
    plan: FuelPlan,
    powered: BTreeMap<EntityKey, Vec<EntityKey>>,
    notches: BTreeMap<EntityKey, u8>,
    actions: Vec<Action>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Traversal {
    train: EntityKey,
    unit: UnitId,
    from: Tick,
    through: Tick,
    exit: Tick,
    entered_by: EventKey,
    notch: u8,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Tank {
    stock: FuelTankState,
    active: Option<Traversal>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct FuelRuntime {
    tanks: Vec<Tank>,
    pads: Vec<FuelPadState>,
}
fn invalid(reason: &'static str) -> MovementError {
    FuelError::InvalidPlan(reason).into()
}

impl BoundFuel {
    pub(super) fn bind(
        mut plan: FuelPlan,
        script: &MovementScript,
        power: Option<&BoundPower>,
    ) -> Result<Self, MovementError> {
        let power = power.ok_or(FuelError::NamedPowerRequired)?.checked();
        if plan.rates.id.trim().is_empty() || plan.rates.version == 0 {
            return Err(invalid(
                "fuel rate card needs a nonempty id and positive version",
            ));
        }
        plan.tanks.sort_unstable_by_key(|row| row.locomotive);
        if plan.tanks.len() != power.fleet().len() {
            return Err(invalid("one fuel tank required for every named locomotive"));
        }
        for (tank, unit) in plan.tanks.iter().zip(power.fleet()) {
            if tank.locomotive != unit.locomotive
                || tank.capacity_ml == 0
                || tank.opening_ml > tank.capacity_ml
            {
                return Err(invalid(
                    "fuel tank identity, capacity or opening stock differs from named fleet",
                ));
            }
        }
        plan.notches.sort_unstable_by_key(|row| row.train);
        if plan.notches.len() != script.runs.len() {
            return Err(invalid("one fuel notch required for every physical run"));
        }
        let mut powered = BTreeMap::new();
        for (notch, run) in plan.notches.iter().zip(&script.runs) {
            if notch.train != run.train || notch.notch > 8 {
                return Err(invalid(
                    "fuel notch names the wrong physical run or is outside 0..=8",
                ));
            }
            let assignment = power.assignment(run.train).ok_or(MovementError::Snapshot)?;
            let mut units: Vec<_> = assignment
                .units
                .iter()
                .filter(|usage| usage.powered)
                .map(|usage| usage.locomotive)
                .collect();
            units.sort_unstable();
            powered.insert(run.train, units);
        }
        let notches = plan
            .notches
            .iter()
            .map(|row| (row.train, row.notch))
            .collect();
        let known_anchors: BTreeSet<_> = script
            .resources
            .iter()
            .flat_map(|row| [row.from, row.to])
            .chain(power.fleet().map(|unit| unit.at))
            // A conserved pad can remain at a prior-phase-only yard even
            // when no loaded route or locomotive currently visits it.
            .chain(
                plan.continuation
                    .iter()
                    .flat_map(|prior| prior.pads.iter().map(|pad| pad.at)),
            )
            .collect();
        plan.pads.sort_unstable_by_key(|row| row.id);
        let mut pads = BTreeSet::new();
        for pad in &plan.pads {
            if pad.id == 0
                || !pads.insert(pad.id)
                || !known_anchors.contains(&pad.at)
                || pad.capacity_ml == 0
                || pad.opening_ml > pad.capacity_ml
            {
                return Err(invalid(
                    "fuel pad needs unique identity, known anchor and valid stock capacity",
                ));
            }
        }
        let mut supply_ids = BTreeSet::new();
        plan.supplies.sort_unstable_by_key(|row| (row.at, row.id));
        for row in &plan.supplies {
            if row.id == 0
                || !supply_ids.insert(row.id)
                || row.millilitres == 0
                || !pads.contains(&row.pad)
            {
                return Err(invalid(
                    "fuel supply has duplicate identity, zero quantity or unknown pad",
                ));
            }
        }
        let tanks: BTreeSet<_> = plan.tanks.iter().map(|row| row.locomotive).collect();
        let mut refuel_ids = BTreeSet::new();
        plan.refuels.sort_unstable_by_key(|row| (row.at, row.id));
        for row in &plan.refuels {
            if row.id == 0
                || !refuel_ids.insert(row.id)
                || row.millilitres == 0
                || !pads.contains(&row.pad)
                || !tanks.contains(&row.locomotive)
            {
                return Err(invalid(
                    "refuel has duplicate identity, zero quantity or unknown stock location",
                ));
            }
        }
        plan.meter_at.sort_unstable();
        if plan.meter_at.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(invalid("fuel meter tick is repeated"));
        }
        if let Some(prior) = &plan.continuation {
            if prior.epoch != script.epoch.digest()
                || prior.rates != plan.rates
                || prior.tanks != plan.tanks
                || prior.pads != plan.pads
            {
                return Err(invalid(
                    "fuel continuation changes the epoch, rates or original inventory identity",
                ));
            }
            let positions: Vec<_> = power
                .fleet()
                .map(|unit| (unit.locomotive, unit.at, unit.available_at))
                .collect();
            if positions != prior.positions {
                return Err(invalid(
                    "fuel continuation does not follow actual locomotive releases",
                ));
            }
            if script
                .runs
                .iter()
                .any(|run| run.steps.iter().any(|step| step.enter <= prior.through))
                || plan
                    .supplies
                    .iter()
                    .any(|row| row.at <= prior.through || prior.supplies.contains(&row.id))
                || plan
                    .refuels
                    .iter()
                    .any(|row| row.at <= prior.through || prior.refuels.contains(&row.id))
                || plan.meter_at.iter().any(|at| *at <= prior.through)
            {
                return Err(invalid(
                    "fuel continuation repeats prior work or precedes its completed prefix",
                ));
            }
        }
        let count = plan
            .supplies
            .len()
            .checked_add(plan.refuels.len())
            .and_then(|n| n.checked_add(plan.meter_at.len()))
            .ok_or(MovementError::Overflow)?;
        if count > u32::MAX as usize {
            return Err(MovementError::Overflow);
        }
        let mut actions: Vec<_> = plan
            .supplies
            .iter()
            .copied()
            .map(Action::Supply)
            .chain(plan.refuels.iter().copied().map(Action::Refuel))
            .chain(plan.meter_at.iter().copied().map(Action::Meter))
            .collect();
        actions.sort_unstable_by_key(|action| (action.at(), action.phase(), action.id()));
        Ok(Self {
            plan,
            powered,
            notches,
            actions,
        })
    }

    pub(super) fn binding(&self, previous: ContentHash) -> ContentHash {
        let mut bytes = b"frr-kernel/physical-fuel-plan/v1\0head-traversal-only;cumulative-floor-ml;exact-stock-sufficiency\0".to_vec();
        bytes.extend_from_slice(previous.as_bytes());
        wire::write_plan(&mut bytes, &self.plan);
        ContentHash::hash(&bytes)
    }

    pub(super) fn initial(&self) -> FuelRuntime {
        if let Some(prior) = &self.plan.continuation {
            return prior.initial();
        }
        FuelRuntime {
            tanks: self
                .plan
                .tanks
                .iter()
                .map(|tank| Tank {
                    stock: FuelTankState {
                        locomotive: tank.locomotive,
                        capacity_ml: tank.capacity_ml,
                        millilitres: tank.opening_ml,
                        remainder: 0,
                    },
                    active: None,
                })
                .collect(),
            pads: self
                .plan
                .pads
                .iter()
                .map(|pad| FuelPadState {
                    id: pad.id,
                    at: pad.at,
                    capacity_ml: pad.capacity_ml,
                    millilitres: pad.opening_ml,
                })
                .collect(),
        }
    }
    pub(super) fn decode(&self, bytes: &[u8]) -> Result<FuelRuntime, MovementError> {
        wire::decode(self, bytes)
    }
    pub(super) fn enqueue(
        &self,
        scheduler: &mut Scheduler<ReplayEvent>,
        fuel_key: EntityKey,
    ) -> Result<(), MovementError> {
        let requests = self
            .actions
            .iter()
            .enumerate()
            .map(|(index, action)| Request {
                at: action.at(),
                phase: action.phase(),
                target: fuel_key,
                payload: ReplayEvent::Fuel(index as u32),
            })
            .collect();
        scheduler.enqueue(Frontier::EMPTY, fuel_key, requests)?;
        Ok(())
    }

    fn movement(
        &self,
        state: &mut FuelRuntime,
        script: &MovementScript,
        power: &PowerState,
        event: MovementEvent,
        key: EventKey,
    ) -> Result<Vec<FuelEvent>, MovementError> {
        let run = script
            .runs
            .get(event.run as usize)
            .ok_or(MovementError::Snapshot)?;
        let step = run
            .steps
            .get(event.step as usize)
            .ok_or(MovementError::Snapshot)?;
        let powered = self
            .powered
            .get(&run.train)
            .ok_or(MovementError::Snapshot)?;
        let notch = *self
            .notches
            .get(&run.train)
            .ok_or(MovementError::Snapshot)?;
        let rate = self.plan.rates.ml_per_hour[usize::from(notch)];
        let mut events = Vec::new();
        for &locomotive in powered {
            let tank = state.tank_mut(locomotive)?;
            match event.stage {
                MovementStage::Enter => {
                    held_by(power, locomotive, run.train)?;
                    if tank.active.is_some() || key.t != step.enter {
                        return Err(MovementError::Snapshot);
                    }
                    check_stock(
                        &tank.stock,
                        run.train,
                        step.unit,
                        rate,
                        elapsed(step.enter, step.exit)?,
                    )?;
                    tank.active = Some(Traversal {
                        train: run.train,
                        unit: step.unit,
                        from: step.enter,
                        through: step.enter,
                        exit: step.exit,
                        entered_by: key,
                        notch,
                    });
                }
                MovementStage::HeadExit => {
                    held_by(power, locomotive, run.train)?;
                    let active = tank.active.ok_or(MovementError::Snapshot)?;
                    if active.train != run.train
                        || active.unit != step.unit
                        || active.from != step.enter
                        || active.exit != step.exit
                        || active.notch != notch
                        || key.t != step.exit
                    {
                        return Err(MovementError::Snapshot);
                    }
                    if let Some(event) = consume(
                        tank,
                        key,
                        &self.plan.rates,
                        script.roster.is_locomotive_only(run.train),
                    )? {
                        events.push(event);
                    }
                    tank.active = None;
                }
                MovementStage::RearClear => {
                    // An earlier track's tail can clear while the head is on a
                    // later track. Only final release requires no open head.
                    if event.step as usize + 1 == run.steps.len() && tank.active.is_some() {
                        return Err(MovementError::Snapshot);
                    }
                }
            }
        }
        Ok(events)
    }

    fn action(
        &self,
        state: &mut FuelRuntime,
        script: &MovementScript,
        power: &PowerState,
        action: Action,
        key: EventKey,
    ) -> Result<Vec<FuelEvent>, MovementError> {
        let mut events = Vec::new();
        match action {
            Action::Supply(row) => {
                let pad = state.pad_mut(row.pad)?;
                let total = u128::from(pad.millilitres) + u128::from(row.millilitres);
                if total > u128::from(pad.capacity_ml) {
                    return Err(FuelError::PadCapacity {
                        pad: row.pad,
                        capacity_ml: pad.capacity_ml,
                        attempted_ml: total,
                    }
                    .into());
                }
                pad.millilitres = u64::try_from(total).map_err(|_| MovementError::Overflow)?;
                events.push(FuelEvent {
                    committed_by: key,
                    kind: FuelEventKind::Acquired {
                        supply: row.id,
                        pad: row.pad,
                        millilitres: row.millilitres,
                    },
                });
            }
            Action::Refuel(row) => {
                let unit = power
                    .0
                    .iter()
                    .find(|unit| unit.locomotive == row.locomotive)
                    .ok_or(MovementError::Snapshot)?;
                if let Some(train) = unit.train {
                    return Err(FuelError::LocomotiveHeld {
                        locomotive: row.locomotive,
                        train,
                    }
                    .into());
                }
                let pad = *state.pad_mut(row.pad)?;
                if unit.at != pad.at {
                    return Err(FuelError::RefuelLocation {
                        locomotive: row.locomotive,
                        pad: row.pad,
                        actual: unit.at,
                        required: pad.at,
                    }
                    .into());
                }
                if row.millilitres > pad.millilitres {
                    return Err(FuelError::PadShortage {
                        pad: row.pad,
                        available_ml: pad.millilitres,
                        requested_ml: row.millilitres,
                    }
                    .into());
                }
                let tank = state.tank_mut(row.locomotive)?;
                if tank.active.is_some() {
                    return Err(MovementError::Snapshot);
                }
                let total = u128::from(tank.stock.millilitres) + u128::from(row.millilitres);
                if total > u128::from(tank.stock.capacity_ml) {
                    return Err(FuelError::TankCapacity {
                        locomotive: row.locomotive,
                        capacity_ml: tank.stock.capacity_ml,
                        attempted_ml: total,
                    }
                    .into());
                }
                tank.stock.millilitres =
                    u64::try_from(total).map_err(|_| MovementError::Overflow)?;
                state.pad_mut(row.pad)?.millilitres -= row.millilitres;
                events.push(FuelEvent {
                    committed_by: key,
                    kind: FuelEventKind::Refuelled {
                        refuel: row.id,
                        pad: row.pad,
                        locomotive: row.locomotive,
                        millilitres: row.millilitres,
                    },
                });
            }
            Action::Meter(_) => {
                for tank in &mut state.tanks {
                    let Some(active) = tank.active else {
                        continue;
                    };
                    held_by(power, tank.stock.locomotive, active.train)?;
                    if let Some(event) = consume(
                        tank,
                        key,
                        &self.plan.rates,
                        script.roster.is_locomotive_only(active.train),
                    )? {
                        events.push(event);
                    }
                }
            }
        }
        Ok(events)
    }
}

fn elapsed(from: Tick, to: Tick) -> Result<u64, MovementError> {
    u64::try_from(i128::from(to.get()) - i128::from(from.get()))
        .map_err(|_| MovementError::Snapshot)
}
fn numerator(stock: &FuelTankState, rate: u64, duration: u64) -> Result<u128, MovementError> {
    u128::from(rate)
        .checked_mul(u128::from(duration))
        .and_then(|value| value.checked_add(u128::from(stock.remainder)))
        .ok_or(MovementError::Overflow)
}
fn check_stock(
    stock: &FuelTankState,
    train: EntityKey,
    unit: UnitId,
    rate: u64,
    duration: u64,
) -> Result<u128, MovementError> {
    let required = numerator(stock, rate, duration)?;
    if required > u128::from(stock.millilitres) * u128::from(FUEL_DENOMINATOR) {
        return Err(FuelError::TankShortage {
            locomotive: stock.locomotive,
            train,
            unit,
            available_ml: stock.millilitres,
            required_ml: required.div_ceil(u128::from(FUEL_DENOMINATOR)),
        }
        .into());
    }
    Ok(required)
}
fn held_by(
    power: &PowerState,
    locomotive: EntityKey,
    train: EntityKey,
) -> Result<(), MovementError> {
    if power
        .0
        .iter()
        .any(|unit| unit.locomotive == locomotive && unit.train == Some(train))
    {
        Ok(())
    } else {
        Err(MovementError::Snapshot)
    }
}
fn consume(
    tank: &mut Tank,
    key: EventKey,
    rates: &FuelRateCard,
    light_engine: bool,
) -> Result<Option<FuelEvent>, MovementError> {
    let mut active = tank.active.ok_or(MovementError::Snapshot)?;
    if key.t < active.through || key.t > active.exit || key <= active.entered_by {
        return Err(MovementError::Snapshot);
    }
    if key.t == active.through {
        return Ok(None);
    }
    let rate = rates.ml_per_hour[usize::from(active.notch)];
    let quantity = check_stock(
        &tank.stock,
        active.train,
        active.unit,
        rate,
        elapsed(active.through, key.t)?,
    )?;
    let ml = u64::try_from(quantity / u128::from(FUEL_DENOMINATOR))
        .map_err(|_| MovementError::Overflow)?;
    tank.stock.millilitres = tank
        .stock
        .millilitres
        .checked_sub(ml)
        .ok_or(MovementError::Snapshot)?;
    tank.stock.remainder = u64::try_from(quantity % u128::from(FUEL_DENOMINATOR))
        .map_err(|_| MovementError::Overflow)?;
    let interval = TickInterval::new(active.through, key.t).map_err(|_| MovementError::Snapshot)?;
    active.through = key.t;
    tank.active = Some(active);
    Ok(Some(FuelEvent {
        committed_by: key,
        kind: FuelEventKind::Consumed {
            locomotive: tank.stock.locomotive,
            train: active.train,
            unit: active.unit,
            interval,
            millilitres: ml,
            notch: active.notch,
            rate_id: rates.id.clone(),
            rate_version: rates.version,
            ml_per_hour: rate,
            light_engine,
        },
    }))
}

impl FuelRuntime {
    pub(super) fn encode(&self) -> Vec<u8> {
        wire::encode(self)
    }
    fn view(&self) -> FuelState {
        FuelState {
            tanks: self.tanks.iter().map(|tank| tank.stock).collect(),
            pads: self.pads.clone(),
        }
    }
    fn tank_mut(&mut self, locomotive: EntityKey) -> Result<&mut Tank, MovementError> {
        let index = self
            .tanks
            .binary_search_by_key(&locomotive, |tank| tank.stock.locomotive)
            .map_err(|_| MovementError::Snapshot)?;
        Ok(&mut self.tanks[index])
    }
    fn pad_mut(&mut self, id: u32) -> Result<&mut FuelPadState, MovementError> {
        let index = self
            .pads
            .binary_search_by_key(&id, |pad| pad.id)
            .map_err(|_| MovementError::Snapshot)?;
        Ok(&mut self.pads[index])
    }
}
impl FuelEvent {
    pub(super) fn usage_bytes(&self) -> Vec<u8> {
        wire::event(self)
    }
}

impl MovementReplay {
    /// Export only a committed prefix after every source train has actually
    /// rear-cleared and released its power. Future unrelated events may remain
    /// queued, but none at or before `through` may be skipped. An empty source
    /// can hand off its initial stock at -1 before tick-zero operations.
    pub fn fuel_continuation(&self, through: Tick) -> Result<FuelContinuation, MovementError> {
        let plan = self
            .fuel
            .as_ref()
            .ok_or_else(|| invalid("fuel continuation requires a fuel replay"))?;
        if self
            .scheduler
            .frontier()
            .last()
            .is_some_and(|key| key.t > through)
            || self
                .scheduler
                .next()
                .is_some_and(|(key, _)| key.t <= through)
            || plan
                .plan
                .continuation
                .as_ref()
                .is_some_and(|prior| through < prior.through)
        {
            return Err(invalid(
                "fuel continuation is not the complete committed prefix at its boundary",
            ));
        }
        for run in &self.script.runs {
            let last = run.steps.last().ok_or(MovementError::Snapshot)?;
            if last.clear > through
                || !self.observations().any(|(key, observation)| {
                    observation.train == run.train
                        && observation.step as usize + 1 == run.steps.len()
                        && observation.stage == MovementStage::RearClear
                        && key.t == last.clear
                })
            {
                return Err(invalid(
                    "fuel continuation requires actual rear clearance of every source train",
                ));
            }
        }
        let state = self.fuel_record()?.ok_or(MovementError::Snapshot)?;
        let power = self.power_record()?.ok_or(MovementError::Snapshot)?;
        if state.tanks.iter().any(|tank| tank.active.is_some())
            || power.0.iter().any(|unit| unit.train.is_some())
        {
            return Err(invalid(
                "fuel continuation cannot hand off active travel or held locomotives",
            ));
        }
        let mut supplies = plan
            .plan
            .continuation
            .as_ref()
            .map(|prior| prior.supplies.clone())
            .unwrap_or_default();
        let mut refuels = plan
            .plan
            .continuation
            .as_ref()
            .map(|prior| prior.refuels.clone())
            .unwrap_or_default();
        for event in &self.fuel_events {
            match event.kind {
                FuelEventKind::Acquired { supply, .. } => {
                    supplies.insert(supply);
                }
                FuelEventKind::Refuelled { refuel, .. } => {
                    refuels.insert(refuel);
                }
                FuelEventKind::Consumed { .. } => {}
            }
        }
        Ok(FuelContinuation {
            through,
            epoch: self.script.epoch.digest(),
            source: self.script_digest(),
            checkpoint: self.checkpoint().digest(),
            rates: plan.plan.rates.clone(),
            tanks: plan.plan.tanks.clone(),
            pads: plan.plan.pads.clone(),
            state: state.view(),
            positions: power
                .0
                .iter()
                .map(|unit| (unit.locomotive, unit.at, unit.available_at))
                .collect(),
            supplies,
            refuels,
        })
    }

    /// Committed stock changes only. Forecast deliveries and unentered travel
    /// supply no fuel facts. Opening quantities remain scenario inputs.
    pub fn fuel_events(&self) -> &[FuelEvent] {
        &self.fuel_events
    }

    /// One key per committed supply, refuel or meter transaction. A meter
    /// while stopped can produce zero quantity rows. Conversely, movement
    /// commits can produce several rows without a separate fuel transaction.
    pub fn fuel_action_keys(&self) -> &[EventKey] {
        &self.fuel_action_keys
    }
    pub fn fuel_state(&self) -> Result<Option<FuelState>, MovementError> {
        Ok(self.fuel_record()?.map(|state| state.view()))
    }
    fn fuel_record(&self) -> Result<Option<FuelRuntime>, MovementError> {
        self.fuel
            .as_ref()
            .map(|plan| {
                plan.decode(
                    self.scheduler
                        .record(self.fuel_key)
                        .ok_or(MovementError::Snapshot)?,
                )
            })
            .transpose()
    }
    pub(super) fn prepare_fuel_movement(
        &self,
        event: MovementEvent,
        key: EventKey,
        power: Option<&PowerState>,
    ) -> Result<(Option<FuelRuntime>, Vec<FuelEvent>), MovementError> {
        let Some(plan) = &self.fuel else {
            return Ok((None, Vec::new()));
        };
        let mut state = self.fuel_record()?.ok_or(MovementError::Snapshot)?;
        let events = plan.movement(
            &mut state,
            &self.script,
            power.ok_or(MovementError::Snapshot)?,
            event,
            key,
        )?;
        Ok((Some(state), events))
    }
    pub(super) fn commit_fuel(
        &mut self,
        key: EventKey,
        index: u32,
    ) -> Result<Option<EventKey>, MovementError> {
        let plan = self.fuel.as_ref().ok_or(MovementError::Snapshot)?;
        let action = *plan
            .actions
            .get(index as usize)
            .ok_or(MovementError::Snapshot)?;
        if key.target != self.fuel_key
            || key.origin != self.fuel_key
            || key.t != action.at()
            || key.phase != action.phase()
        {
            return Err(MovementError::Snapshot);
        }
        let mut fuel = self.fuel_record()?.ok_or(MovementError::Snapshot)?;
        let power = self.power_record()?.ok_or(MovementError::Snapshot)?;
        let events = plan.action(&mut fuel, &self.script, &power, action, key)?;
        let mut state = self.state()?;
        state.events = state.events.checked_add(1).ok_or(MovementError::Overflow)?;
        let writes = BTreeMap::from([
            (self.state_key, state.encode()),
            (self.fuel_key, fuel.encode()),
        ]);
        let usage: Vec<_> = events.iter().map(FuelEvent::usage_bytes).collect();
        let committed = self.scheduler.dispatch(
            |view, txn| {
                if view.key() != key || *view.payload() != ReplayEvent::Fuel(index) {
                    return Err(KernelFault::StaleBoundary);
                }
                for (&target, bytes) in &writes {
                    txn.write(target, bytes.clone());
                }
                for bytes in &usage {
                    txn.record_usage(bytes.clone());
                }
                Ok(())
            },
            |_, txn| {
                if txn.writes().eq(writes
                    .iter()
                    .map(|(&target, bytes)| (target, bytes.as_slice())))
                    && txn.usage() == usage.as_slice()
                    && txn.observations().is_empty()
                    && txn.scheduled().is_empty()
                {
                    Ok(())
                } else {
                    Err(KernelFault::InvariantBreach { po: 19, at: key })
                }
            },
        )?;
        if committed.is_some() {
            self.fuel_action_keys.push(key);
            self.fuel_events.extend(events);
        }
        Ok(committed)
    }
}
