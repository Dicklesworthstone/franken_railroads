//! Bind synthetic fuel quantities to the same named power and traction inputs
//! as the physical journey. Pricing is a separate ledger adapter.

use super::*;
use frr_core::key::RailroadId;
use frr_kernel::movement::{
    MovementReplay, MovementScript,
    connection::YardAnchorBinding,
    fuel::{
        FUEL_DENOMINATOR, FuelEvent, FuelEventKind, FuelNotch, FuelPad, FuelPlan, FuelRateCard,
        FuelRefuel, FuelState, FuelSupply, FuelTank,
    },
};
use frr_plan::power::PowerPlan;
mod phase;
pub(super) use phase::{Continuation, combine};

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Card {
    rates: Rate,
    tanks: Vec<Tank>,
    pads: Vec<Pad>,
    #[serde(default)]
    supplies: Vec<Supply>,
    #[serde(default)]
    refuels: Vec<Refuel>,
    #[serde(default)]
    meter_at_ms: Vec<i64>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rate {
    id: String,
    version: u32,
    ml_per_hour: [u64; 9],
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Tank {
    locomotive: u64,
    capacity_ml: u64,
    opening_ml: u64,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pad {
    id: u32,
    yard: u32,
    capacity_ml: u64,
    opening_ml: u64,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Supply {
    id: u64,
    pad: u32,
    at_ms: i64,
    millilitres: u64,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Refuel {
    id: u64,
    pad: u32,
    locomotive: u64,
    at_ms: i64,
    millilitres: u64,
}

pub(super) struct Prepared {
    card: Card,
    notches: BTreeMap<EntityKey, u8>,
    meter_at: Vec<Tick>,
    prior: Option<Continuation>,
}

#[derive(Clone)]
pub(super) struct View {
    pub report: Value,
    pub plan: FuelPlan,
    pub events: Vec<FuelEvent>,
    pub state: FuelState,
    pub carriers: BTreeSet<RailroadId>,
    pub pending: bool,
}

impl Card {
    pub(super) fn prepare(
        &self,
        freight: &Value,
        onward: &[super::onward::Service],
        period_ends: &[Tick],
    ) -> Result<Prepared, String> {
        // freight has already passed the force model's strict schema. Read
        // those very inputs; a fuel card cannot override the traction notch.
        let mut notches = BTreeMap::new();
        for (serial, direction) in [(1, "east"), (2, "west")] {
            let notch = freight[direction]["notch"]
                .as_u64()
                .and_then(|value| u8::try_from(value).ok())
                .filter(|&value| value <= 8)
                .ok_or("fuel needs the admitted freight traction notch")?;
            notches.insert(physical::key(2, serial)?, notch);
        }
        for service in onward {
            let (train, notch) = service.fuel_notch()?;
            if notches.insert(train, notch).is_some() {
                return Err("fuel traction inputs repeat a train".into());
            }
        }
        self.prepare_with_notches(notches, period_ends)
    }

    fn prepare_with_notches(
        &self,
        notches: BTreeMap<EntityKey, u8>,
        period_ends: &[Tick],
    ) -> Result<Prepared, String> {
        let mut meter_at: Vec<_> = self.meter_at_ms.iter().copied().map(Tick::new).collect();
        meter_at.extend_from_slice(period_ends);
        meter_at.sort_unstable();
        meter_at.dedup();
        if meter_at.iter().any(|at| *at < Tick::new(0))
            || self.supplies.iter().any(|row| row.at_ms < 0)
            || self.refuels.iter().any(|row| row.at_ms < 0)
        {
            return Err("fuel events cannot precede the scenario opening at tick zero".into());
        }
        Ok(Prepared {
            card: self.clone(),
            notches,
            meter_at,
            prior: None,
        })
    }

    /// Empty movements use their own force-checked notch inputs and the same
    /// authored fleet, pad inventory and fixed book boundaries as loaded work.
    pub(super) fn bind_empty(
        &self,
        script: &MovementScript,
        yards: &[YardAnchorBinding],
        power: Option<&PowerPlan>,
        notches: BTreeMap<EntityKey, u8>,
        period_ends: &[Tick],
    ) -> Result<FuelPlan, String> {
        self.prepare_with_notches(notches, period_ends)?
            .bind_plan(script, yards, power)
    }
}

/// The standalone meet has two admitted duties and no prior positioning
/// period. It uses the journey's strict card, anchor and fleet checks.
pub(crate) fn bind_replay_fuel(
    bytes: &[u8],
    script: &MovementScript,
    yards: &[YardAnchorBinding],
    power: &PowerPlan,
    notches: BTreeMap<EntityKey, u8>,
) -> Result<FuelPlan, String> {
    let card: Card = serde_json::from_slice(bytes).map_err(|e| format!("fuel card: {e}"))?;
    card.prepare_with_notches(notches, &[])?
        .bind_plan(script, yards, Some(power))
}

impl Prepared {
    pub(super) fn continue_after(mut self, prior: Option<Continuation>) -> Self {
        self.prior = prior;
        self
    }

    pub(super) fn bind(
        &self,
        script: &MovementScript,
        yards: &[YardAnchorBinding],
        power: Option<&PowerPlan>,
    ) -> Result<Option<FuelPlan>, String> {
        if self.prior.as_ref().is_some_and(|prior| prior.seed.is_err()) {
            // The real empty replay still executes first at the requested
            // horizon. Its future shortage must not invalidate an earlier
            // prefix, and the failed handoff cannot admit loaded observation.
            return Ok(None);
        }
        let mut plan = self.bind_plan(script, yards, power)?;
        if let Some(prior) = &self.prior {
            plan.supplies.retain(|row| row.at > prior.through);
            plan.refuels.retain(|row| row.at > prior.through);
            plan.meter_at.retain(|at| *at > prior.through);
            plan.continuation = Some(prior.seed.as_ref().map_err(Clone::clone)?.clone());
        }
        Ok(Some(plan))
    }

    fn bind_plan(
        &self,
        script: &MovementScript,
        yards: &[YardAnchorBinding],
        power: Option<&PowerPlan>,
    ) -> Result<FuelPlan, String> {
        let power = power.ok_or("fuel requires the journey's named physical locomotive fleet")?;
        if script
            .runs
            .iter()
            .any(|run| run.steps.iter().any(|step| step.enter < Tick::new(0)))
        {
            return Err("fuel movement cannot precede the scenario opening at tick zero".into());
        }
        let tanks = self
            .card
            .tanks
            .iter()
            .map(|row| {
                Ok(FuelTank {
                    locomotive: physical::key(7, row.locomotive)?,
                    capacity_ml: row.capacity_ml,
                    opening_ml: row.opening_ml,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let fleet: BTreeSet<_> = power.fleet.iter().map(|unit| unit.locomotive).collect();
        let tank_units: BTreeSet<_> = tanks.iter().map(|row| row.locomotive).collect();
        if fleet != tank_units || tanks.len() != tank_units.len() {
            return Err("fuel tanks must cover the exact named locomotive fleet once".into());
        }
        let pads = if let Some(prior) = &self.prior {
            // Empty-only yards remain real inventory locations even when the
            // loaded car roster has no terminal job or service there.
            prior.original.pads.clone()
        } else {
            self.card
                .pads
                .iter()
                .map(|row| {
                    let at = yards
                        .iter()
                        .find(|yard| yard.yard.get() == row.yard)
                        .map(|yard| yard.anchor)
                        .ok_or_else(|| {
                            format!("fuel pad {} has unknown yard {}", row.id, row.yard)
                        })?;
                    Ok(FuelPad {
                        id: row.id,
                        at,
                        capacity_ml: row.capacity_ml,
                        opening_ml: row.opening_ml,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?
        };
        let notches = script
            .runs
            .iter()
            .map(|run| {
                Ok(FuelNotch {
                    train: run.train,
                    notch: *self
                        .notches
                        .get(&run.train)
                        .ok_or("fuel run has no force-checked traction input")?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let refuels = self
            .card
            .refuels
            .iter()
            .map(|row| {
                Ok(FuelRefuel {
                    id: row.id,
                    pad: row.pad,
                    locomotive: physical::key(7, row.locomotive)?,
                    at: Tick::new(row.at_ms),
                    millilitres: row.millilitres,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(FuelPlan {
            rates: FuelRateCard {
                id: self.card.rates.id.clone(),
                version: self.card.rates.version,
                ml_per_hour: self.card.rates.ml_per_hour,
            },
            tanks,
            pads,
            supplies: self
                .card
                .supplies
                .iter()
                .map(|row| FuelSupply {
                    id: row.id,
                    pad: row.pad,
                    at: Tick::new(row.at_ms),
                    millilitres: row.millilitres,
                })
                .collect(),
            refuels,
            notches,
            meter_at: self.meter_at.clone(),
            continuation: None,
        })
    }
}

pub(super) fn observe(
    movement: &MovementReplay,
    plan: &FuelPlan,
    power: &PowerPlan,
    until: Tick,
) -> Result<View, String> {
    let state = movement
        .fuel_state()
        .map_err(|error| format!("physical fuel state: {error}"))?
        .ok_or("physical fuel state is missing")?;
    let events = movement.fuel_events().to_vec();
    let pending = plan.supplies.iter().any(|row| row.at > until)
        || plan.refuels.iter().any(|row| row.at > until)
        || power.duties.iter().any(|duty| duty.occupied.end > until);
    render(
        plan.clone(),
        events,
        state,
        power.fleet.iter().map(|unit| unit.carrier).collect(),
        pending,
        until,
    )
}

fn render(
    plan: FuelPlan,
    events: Vec<FuelEvent>,
    state: FuelState,
    carriers: BTreeSet<RailroadId>,
    pending: bool,
    until: Tick,
) -> Result<View, String> {
    let mut report = fuel_quantities(&events, &state);
    let consumed_ml = events
        .iter()
        .try_fold(0_u64, |total, event| match &event.kind {
            FuelEventKind::Consumed { millilitres, .. } => total
                .checked_add(*millilitres)
                .ok_or("physical fuel consumption overflow"),
            _ => Ok(total),
        })?;
    report["consumed_ml"] = json!(consumed_ml.to_string());
    report["movement_scope"] = json!("composed_incoming_onward_and_positioning");
    report["unmodeled_activity"] = json!(["idling", "yard_work", "empty_supply_movement"]);
    report["as_of_ms"] = json!(until);
    report["pending"] = json!(pending);
    Ok(View {
        report,
        plan,
        events,
        state,
        carriers,
        pending,
    })
}

/// Only committed quantities. Each caller supplies its own movement scope
/// and frontier (a standalone replay can pause between events at one tick).
pub(crate) fn fuel_quantities(events: &[FuelEvent], state: &FuelState) -> Value {
    let mut rows = Vec::with_capacity(events.len());
    for event in events {
        let mut row = match &event.kind {
            FuelEventKind::Acquired {
                supply,
                pad,
                millilitres,
            } => json!({
                "kind":"acquired", "supply":supply.to_string(), "pad":pad,
                "millilitres":millilitres.to_string(),
            }),
            FuelEventKind::Refuelled {
                refuel,
                pad,
                locomotive,
                millilitres,
            } => json!({
                "kind":"refuelled", "refuel":refuel.to_string(), "pad":pad,
                "locomotive":locomotive.serial().to_string(), "millilitres":millilitres.to_string(),
            }),
            FuelEventKind::Consumed {
                locomotive,
                train,
                unit,
                interval,
                millilitres,
                notch,
                rate_id,
                rate_version,
                ml_per_hour,
                light_engine,
            } => {
                json!({
                    "kind":"consumed", "locomotive":locomotive.serial().to_string(),
                    "train":train.serial().to_string(), "unit":unit.get(),
                    "from_ms":interval.start, "to_ms":interval.end,
                    "millilitres":millilitres.to_string(), "notch":notch,
                    "rate_id":rate_id, "rate_version":rate_version,
                    "ml_per_hour":ml_per_hour.to_string(), "light_engine":light_engine,
                })
            }
        };
        row["committed_by"] = json!(event.committed_by);
        rows.push(row);
    }
    json!({
        "scope":"powered_head_traversal",
        "basis":"authored_synthetic_notch_rates",
        "events":rows,
        "tanks":state.tanks.iter().map(|row| json!({
            "locomotive":row.locomotive.serial().to_string(),
            "capacity_ml":row.capacity_ml.to_string(), "millilitres":row.millilitres.to_string(),
            "remainder":row.remainder.to_string(), "remainder_denominator":FUEL_DENOMINATOR,
        })).collect::<Vec<_>>(),
        "pads":state.pads.iter().map(|row| json!({
            "id":row.id, "terminal_anchor":format!("{:032x}",row.at.get()),
            "capacity_ml":row.capacity_ml.to_string(), "millilitres":row.millilitres.to_string(),
        })).collect::<Vec<_>>(),
    })
}
