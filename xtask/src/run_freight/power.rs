//! A finite named locomotive fleet for the complete physical freight journey.
//!
//! Fixed duties are checked as supplied. An optional dispatch calendar lets
//! onward trains wait for a complete named complement before track admission.
//! Entry and rear-clearance commits own actual custody in both modes.

mod phase;
mod schedule;
pub(super) use phase::{Continuation, split_empty_card};
pub(super) use schedule::Dispatch;

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    Digest,
    key::{EntityKey, RailroadId},
    quantity::{DurationMs, Kg, Mm},
    time::{Tick, TickInterval},
};
use frr_gen::performance::{ShortlinePerformance, VehicleClass};
use frr_kernel::movement::{
    DepartureConsist, MovementReplay, MovementScript, connection::YardAnchorBinding,
};
use frr_plan::power::{PowerAssignment, PowerDuty, PowerPlan, PowerUnit, PowerUse, check_power};
use frr_plan_solve::power::assign_fifo;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::physical::key;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Card {
    units: Vec<Unit>,
    duties: Vec<Duty>,
    /// Omit to choose the longest-available eligible locomotives, then ID.
    assignments: Option<Vec<Assignment>>,
    /// Retain incoming commitments and delay onward trains for finite supply.
    #[serde(default)]
    wait_for_power: bool,
}

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Unit {
    id: u64,
    carrier: u32,
    yard: u32,
    available_ms: i64,
    serviceable: bool,
    mass_kg: u64,
    length_mm: u64,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Duty {
    train: u64,
    locomotives: u32,
    powered: u32,
    turnaround_ms: u64,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Assignment {
    train: u64,
    units: Vec<Use>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Use {
    locomotive: u64,
    powered: bool,
}

/// Bind every physical run, including incoming trains, against one fleet.
/// The caller binds the scenario digest; the kernel also binds the checked
/// plan's canonical digest into its checkpoint identity.
pub(super) fn bind(
    value: &Value,
    script: &MovementScript,
    departures: &[DepartureConsist],
    complements: &BTreeMap<EntityKey, (u32, u32)>,
    yards: &[YardAnchorBinding],
    digest: Digest,
) -> Result<PowerPlan, String> {
    bind_with_prior(value, script, departures, complements, yards, digest, None)
}

/// Continue the same named fleet from a completed physical empty phase.
pub(super) fn bind_with_prior(
    value: &Value,
    script: &MovementScript,
    departures: &[DepartureConsist],
    complements: &BTreeMap<EntityKey, (u32, u32)>,
    yards: &[YardAnchorBinding],
    _digest: Digest,
    prior: Option<&Continuation>,
) -> Result<PowerPlan, String> {
    let card: Card =
        serde_json::from_value(value.clone()).map_err(|e| format!("freight power card: {e}"))?;
    bind_card(card, script, departures, complements, yards, prior)
}

fn bind_card(
    card: Card,
    script: &MovementScript,
    departures: &[DepartureConsist],
    complements: &BTreeMap<EntityKey, (u32, u32)>,
    yards: &[YardAnchorBinding],
    prior: Option<&Continuation>,
) -> Result<PowerPlan, String> {
    let unit_mass = ShortlinePerformance::load()
        .map_err(|e| format!("freight power force model: {e}"))?
        .vehicle_mass_kg(VehicleClass::Locomotive);
    let mut anchors = BTreeMap::new();
    let mut distinct_anchors = BTreeSet::new();
    for yard in yards {
        if anchors.insert(yard.yard.get(), yard.anchor).is_some()
            || !distinct_anchors.insert(yard.anchor)
        {
            return Err("freight power yard mappings must be one-to-one".into());
        }
    }
    let fleet = if let Some(prior) = prior {
        prior.rebase(&card.units, yards)?
    } else {
        card.units
            .into_iter()
            .map(|unit| {
                if unit.mass_kg != unit_mass.get() {
                    return Err(format!(
                        "freight power unit mass differs from the pinned locomotive class: {}",
                        unit.id
                    ));
                }
                Ok(PowerUnit {
                    locomotive: key(7, unit.id)?,
                    carrier: RailroadId::new_checked(unit.carrier),
                    at: *anchors.get(&unit.yard).ok_or_else(|| {
                        format!(
                            "freight power locomotive {} has unknown yard {}",
                            unit.id, unit.yard
                        )
                    })?,
                    available_at: Tick::new(unit.available_ms),
                    serviceable: unit.serviceable,
                    mass: Kg::new(unit.mass_kg),
                    length: Mm::new(unit.length_mm),
                })
            })
            .collect::<Result<Vec<_>, String>>()?
    };

    let mut manifests = BTreeMap::new();
    for departure in departures {
        if manifests.insert(departure.train, departure).is_some() {
            return Err("freight power has duplicate departure manifests".into());
        }
    }
    let mut requested = BTreeMap::new();
    for duty in card.duties {
        if requested.insert(key(2, duty.train)?, duty).is_some() {
            return Err("freight power has duplicate train duties".into());
        }
    }
    let mut seen = BTreeSet::new();
    let mut duties = Vec::new();
    for run in &script.runs {
        if !seen.insert(run.train) {
            return Err("freight power has duplicate physical trains".into());
        }
        let request = requested.remove(&run.train).ok_or_else(|| {
            format!(
                "freight power is missing duty for train {}",
                run.train.serial()
            )
        })?;
        if complements.get(&run.train) != Some(&(request.locomotives, request.powered)) {
            return Err(format!(
                "freight power complement for train {} differs from the force-checked makeup",
                run.train.serial()
            ));
        }
        if !manifests.contains_key(&run.train) {
            return Err("freight power requires each train's departure manifest".into());
        }
        let first = run
            .steps
            .first()
            .ok_or("freight power has an empty physical run")?;
        let last = run
            .steps
            .last()
            .ok_or("freight power has an empty physical run")?;
        duties.push(PowerDuty {
            train: run.train,
            carrier: run.railroad,
            from: first.from,
            to: last.to,
            occupied: TickInterval {
                start: first.enter,
                end: last.clear,
            },
            locomotives: request.locomotives,
            powered: request.powered,
            turnaround: DurationMs::new(request.turnaround_ms),
        });
    }
    if requested
        .keys()
        .any(|train| !script.roster.is_forming(*train))
        || manifests.len() != seen.len()
        || complements.len() != seen.len()
    {
        return Err(
            "freight power duties, manifests and complements must match every physical train"
                .into(),
        );
    }
    for request in requested.values() {
        if request.locomotives == 0 || request.powered == 0 || request.powered > request.locomotives
        {
            return Err("freight power duty requires a positive powered complement".into());
        }
    }
    let assignments = match card.assignments {
        Some(rows) => {
            let mut assigned = BTreeSet::new();
            let mut assignments = Vec::new();
            for row in rows {
                let train = key(2, row.train)?;
                if !assigned.insert(train) {
                    return Err("freight power has duplicate train assignments".into());
                }
                let assignment = PowerAssignment {
                    train,
                    units: row
                        .units
                        .into_iter()
                        .map(|unit| {
                            Ok(PowerUse {
                                locomotive: key(7, unit.locomotive)?,
                                powered: unit.powered,
                            })
                        })
                        .collect::<Result<_, String>>()?,
                };
                if let Some(request) = requested.get(&train) {
                    validate_unissued_assignment(request, &assignment, &fleet)?;
                    continue;
                }
                assignments.push(assignment);
            }
            assignments
        }
        None => {
            let allocation =
                assign_fifo(&fleet, &duties).map_err(|e| format!("freight power pool: {e}"))?;
            if !allocation.shortfalls.is_empty() {
                return Err(format!(
                    "freight power pool has no complete eligible complement: {:?}",
                    allocation.shortfalls
                ));
            }
            allocation.assignments
        }
    };
    let checked = check_power(&PowerPlan {
        fleet,
        duties,
        assignments,
    })
    .map_err(|e| format!("freight power assignment: {e}"))?;
    for run in &script.runs {
        let totals = checked
            .totals(run.train)
            .ok_or("freight power totals are missing")?;
        let departure = manifests[&run.train];
        if totals.mass != departure.locomotive_mass || totals.length != departure.locomotive_length
        {
            return Err(format!(
                "freight power mass or length for train {} differs from the force-checked departure",
                run.train.serial()
            ));
        }
    }
    if let Some(prior) = prior {
        prior.check(checked.plan())?;
    }
    Ok(checked.plan().clone())
}

/// Check authored identities without reserving a duty for a service that has
/// no physical run. Actual eligibility remains the issued duty check's job.
fn validate_unissued_assignment(
    duty: &Duty,
    assignment: &PowerAssignment,
    fleet: &[PowerUnit],
) -> Result<(), String> {
    if duty.locomotives == 0
        || duty.powered == 0
        || duty.powered > duty.locomotives
        || assignment.units.len() != duty.locomotives as usize
        || assignment.units.iter().filter(|unit| unit.powered).count() != duty.powered as usize
    {
        return Err("freight power assignment differs from the declared complement".into());
    }
    let mut seen = BTreeSet::new();
    for unit in &assignment.units {
        if !seen.insert(unit.locomotive)
            || !fleet
                .iter()
                .any(|entry| entry.locomotive == unit.locomotive)
        {
            return Err("freight power assignment names an unknown or repeated locomotive".into());
        }
    }
    Ok(())
}

/// Publish only custody at the replay's committed frontier. Planned future
/// assignments and release times never enter this observer view.
pub(super) fn report(
    replay: &MovementReplay,
    plan: &PowerPlan,
    until: Tick,
) -> Result<Value, String> {
    report_with_prior(replay, plan, until, None)
}

pub(super) fn report_with_prior(
    replay: &MovementReplay,
    plan: &PowerPlan,
    until: Tick,
    prior: Option<&Continuation>,
) -> Result<Value, String> {
    if let Some(prior) = prior {
        prior.observe_at(until)?;
    }
    if replay
        .report()
        .frontier
        .is_some_and(|frontier| frontier.t > until)
    {
        return Err("freight power observer precedes the committed frontier".into());
    }
    let fleet = replay
        .power_state()
        .map_err(|e| format!("freight power state: {e}"))?
        .ok_or("freight power observer has no guarded fleet")?;
    let fleet = fleet
        .into_iter()
        .map(|unit| {
            let supplied = plan
                .fleet
                .iter()
                .find(|supplied| supplied.locomotive == unit.locomotive)
                .ok_or("freight power state has no declared locomotive")?;
            Ok(json!({
                "locomotive": unit.locomotive.serial().to_string(),
                "carrier": supplied.carrier.get(),
                "serviceable": supplied.serviceable,
                "at_anchor": format!("{:032x}", unit.at.get()),
                "available_ms": unit.available_at.get(),
                "train": unit.train.map(|train| train.serial().to_string()),
                "last_train": unit.last_train
                    .or_else(|| prior.and_then(|prior| prior.last_train(unit.locomotive)))
                    .map(|train| train.serial().to_string()),
                "status": if unit.train.is_some() { "on_train" }
                    else if !supplied.serviceable { "unserviceable" }
                    else if unit.available_at > until { "unavailable" }
                    else { "available" },
            }))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut view = json!({
        "basis": "declared_synthetic_named_locomotive_fleet",
        "as_of_ms": until.get(),
        "fleet": fleet,
    });
    if let Some(prior) = prior {
        view["previous_phase_source"] = json!(prior.source());
    }
    Ok(view)
}
