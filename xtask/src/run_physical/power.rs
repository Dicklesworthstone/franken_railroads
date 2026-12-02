//! Assign individually identified, homogeneous Shortline locomotives to the
//! actual generated runs. The pinned force model has already checked the
//! requested locomotive counts; this adapter adds availability and custody.

use super::{freight::Admission, key};
use frr_core::{
    ContentHash,
    key::{EntityKey, RailroadId},
    quantity::{DurationMs, Mm},
    time::{Tick, TickInterval},
};
use frr_gen::performance::{ShortlinePerformance, VehicleClass};
use frr_kernel::movement::MovementScript;
use frr_net_schema::AnchorId;
use frr_plan::power::{PowerAssignment, PowerDuty, PowerPlan, PowerUnit, PowerUse, check_power};
use frr_plan_solve::power::assign_fifo;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Card {
    /// All units use the pinned Shortline traction/mass card and this length.
    unit_length_mm: u64,
    turnaround_ms: u64,
    units: Vec<Unit>,
    /// Omit to choose the longest-available eligible units, with ID ties.
    assignments: Option<Assignments>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Unit {
    id: u64,
    carrier: u32,
    terminal: Terminal,
    available_ms: i64,
    serviceable: bool,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Terminal {
    West,
    East,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Assignments {
    eastbound: Vec<Use>,
    westbound: Vec<Use>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Use {
    locomotive: u64,
    powered: bool,
}

pub(super) struct Loaded {
    pub plan: PowerPlan,
    pub report: Value,
}

fn assignment(train: EntityKey, rows: Vec<Use>) -> Result<PowerAssignment, String> {
    let units = rows
        .into_iter()
        .map(|row| {
            Ok(PowerUse {
                locomotive: key(7, row.locomotive)?,
                powered: row.powered,
            })
        })
        .collect::<Result<_, String>>()?;
    Ok(PowerAssignment { train, units })
}

fn anchor(at: AnchorId) -> String {
    format!("{:032x}", at.get())
}

pub(super) fn load(
    path: &str,
    script: &MovementScript,
    freight: Option<&Admission>,
) -> Result<Loaded, String> {
    let freight =
        freight.ok_or("--power requires --freight with a force-checked locomotive complement")?;
    let bytes = std::fs::read(path).map_err(|e| format!("read power scenario {path}: {e}"))?;
    let card: Card =
        serde_json::from_slice(&bytes).map_err(|e| format!("power scenario {path}: {e}"))?;
    if card.unit_length_mm == 0 {
        return Err("power unit_length_mm must be positive".into());
    }
    let model = ShortlinePerformance::load().map_err(|e| e.to_string())?;
    let mass = model.vehicle_mass_kg(VehicleClass::Locomotive);
    let east = script
        .runs
        .iter()
        .find(|run| run.train.serial() == 1)
        .ok_or("missing eastbound physical run")?;
    let west = script
        .runs
        .iter()
        .find(|run| run.train.serial() == 2)
        .ok_or("missing westbound physical run")?;
    let west_terminal = east.steps.first().ok_or("empty eastbound run")?.from;
    let east_terminal = west.steps.first().ok_or("empty westbound run")?.from;
    if east.steps.last().ok_or("empty eastbound run")?.to != east_terminal
        || west.steps.last().ok_or("empty westbound run")?.to != west_terminal
    {
        return Err("power pool requires opposite terminal-to-terminal runs".into());
    }
    let fleet = card
        .units
        .into_iter()
        .map(|unit| {
            Ok(PowerUnit {
                locomotive: key(7, unit.id)?,
                carrier: RailroadId::new_checked(unit.carrier),
                at: match unit.terminal {
                    Terminal::West => west_terminal,
                    Terminal::East => east_terminal,
                },
                available_at: Tick::new(unit.available_ms),
                serviceable: unit.serviceable,
                mass,
                length: Mm::new(card.unit_length_mm),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut duties = Vec::new();
    for (index, run) in [east, west].into_iter().enumerate() {
        let first = run.steps.first().ok_or("empty power duty")?;
        let last = run.steps.last().ok_or("empty power duty")?;
        let departure = freight
            .departures
            .iter()
            .find(|row| row.train == run.train)
            .ok_or("missing power departure basis")?;
        let count = u64::from(freight.locomotives[index]);
        if mass.get().checked_mul(count) != Some(departure.locomotive_mass.get())
            || card.unit_length_mm.checked_mul(count) != Some(departure.locomotive_length.get())
        {
            return Err(
                "power pool differs from the force-checked departure locomotive mass or length"
                    .into(),
            );
        }
        duties.push(PowerDuty {
            train: run.train,
            carrier: run.railroad,
            from: first.from,
            to: last.to,
            occupied: TickInterval {
                start: first.enter,
                end: last.clear,
            },
            locomotives: freight.locomotives[index],
            powered: freight.powered[index],
            turnaround: DurationMs::new(card.turnaround_ms),
        });
    }
    let (assignments, policy) = match card.assignments {
        Some(rows) => (
            vec![
                assignment(east.train, rows.eastbound)?,
                assignment(west.train, rows.westbound)?,
            ],
            "explicit_checked_assignment",
        ),
        None => {
            let dispatch =
                assign_fifo(&fleet, &duties).map_err(|e| format!("power pool: {e:?}"))?;
            if !dispatch.shortfalls.is_empty() {
                return Err(format!(
                    "power pool has no complete eligible complement: {:?}",
                    dispatch.shortfalls
                ));
            }
            (dispatch.assignments, "longest_available_then_locomotive_id")
        }
    };
    let plan = PowerPlan {
        fleet,
        duties,
        assignments,
    };
    let checked = check_power(&plan).map_err(|e| format!("power assignment: {e:?}"))?;
    let by_train: BTreeMap<_, _> = plan.duties.iter().map(|d| (d.train, d)).collect();
    let mut assigned: Vec<_> = plan.assignments.iter().collect();
    assigned.sort_by_key(|a| a.train);
    let assignments: Vec<_> = assigned
        .into_iter()
        .map(|a| {
            let duty = by_train[&a.train];
            json!({
                "train": format!("{:016x}", a.train.raw()),
                "from_anchor": anchor(duty.from), "to_anchor": anchor(duty.to),
                "departure_ms": duty.occupied.start.get(),
                "rear_clear_ms": duty.occupied.end.get(),
                "available_after_turnaround_ms": duty.occupied.end.checked_add(duty.turnaround)
                    .expect("checked power time").get(),
                "units": a.units.iter().map(|u| json!({
                    "locomotive":u.locomotive.serial().to_string(), "powered":u.powered,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let report = json!({
        "basis": "declared_synthetic_shortline_fleet", "policy": policy,
        "card_digest": ContentHash::hash(&bytes), "plan_digest": checked.digest(),
        "west_terminal_anchor": anchor(west_terminal),
        "east_terminal_anchor": anchor(east_terminal),
        "unit_mass_kg": mass.get().to_string(),
        "unit_length_mm": card.unit_length_mm.to_string(),
        "assignments": assignments,
    });
    Ok(Loaded { plan, report })
}
