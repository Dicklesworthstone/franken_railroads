//! Equipment admission for every incoming and onward physical train.
//!
//! Geometry is authored; ordered car membership, masses, lengths, speeds and
//! occupied spans come from the force-checked post-transfer departure manifests.
//! Independently supplied entry facts are evaluated only at physical entry.
use std::collections::{BTreeMap, BTreeSet};

use crate::{
    equipment_route::SpanSupport,
    run_physical::equipment::{VehicleProfile, consist_revision, route_support},
};
use frr_core::{Digest, key::EntityKey, time::Tick};
use frr_kernel::movement::{
    DepartureConsist, EquipmentAssignment, EquipmentFacts, EquipmentPlan, MovementReplay,
    MovementScript, MovementStage,
};
use frr_plan::{
    check::equipment::{EquipmentKind, VehicleBasis},
    power::PowerPlan,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Card {
    revision: u32,
    empty_car: VehicleProfile,
    loaded_car: VehicleProfile,
    locomotive: VehicleProfile,
    route: SpanSupport,
    siding: Option<SpanSupport>,
    #[serde(default)]
    granted_special_movements: BTreeSet<u32>,
    #[serde(default)]
    entry_lading_revisions: BTreeMap<u64, u32>,
    /// Per-train observed facts can differ from the issued proposal. Omitted
    /// support retains the proposal; a supplied route applies to main spans,
    /// and a supplied siding applies to the actual selected siding spans.
    #[serde(default)]
    entry: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    train: u64,
    #[serde(default)]
    lading_revisions: BTreeMap<u64, u32>,
    route: Option<SpanSupport>,
    siding: Option<SpanSupport>,
}

impl Card {
    fn vehicles(
        &self,
        script: &MovementScript,
        departure: &DepartureConsist,
        locomotives: u32,
        power: Option<&PowerPlan>,
    ) -> Result<Vec<VehicleBasis>, String> {
        let train = departure.train;
        let mut vehicles = Vec::new();
        if locomotives == 0 {
            return Err(
                "freight equipment requires the force-checked locomotive complement".into(),
            );
        }
        if let Some(power) = power {
            let assignment = power
                .assignments
                .iter()
                .find(|row| row.train == train)
                .ok_or("freight equipment power assignment is missing")?;
            if assignment.units.len() != locomotives as usize {
                return Err("freight equipment and power locomotive counts differ".into());
            }
            let mut mass = 0u64;
            let mut length = 0u64;
            for used in &assignment.units {
                let unit = power
                    .fleet
                    .iter()
                    .find(|unit| unit.locomotive == used.locomotive)
                    .ok_or("freight equipment names a locomotive outside its power pool")?;
                mass = mass
                    .checked_add(unit.mass.get())
                    .ok_or("equipment power mass overflow")?;
                length = length
                    .checked_add(unit.length.get())
                    .ok_or("equipment power length overflow")?;
                vehicles.push(self.locomotive.vehicle(
                    unit.locomotive,
                    EquipmentKind::Locomotive,
                    0,
                    unit.mass.get(),
                    unit.length.get(),
                )?);
            }
            if mass != departure.locomotive_mass.get()
                || length != departure.locomotive_length.get()
            {
                return Err(
                    "freight equipment power differs from the physical departure makeup".into(),
                );
            }
        } else {
            let count = u64::from(locomotives);
            let mass = departure.locomotive_mass.get();
            let length = departure.locomotive_length.get();
            if !mass.is_multiple_of(count) || !length.is_multiple_of(count) {
                return Err("count-only freight equipment requires equal-size locomotives".into());
            }
            for index in 0..count {
                let serial = train
                    .serial()
                    .checked_mul(1u64 << 32)
                    .and_then(|base| base.checked_add(index))
                    .ok_or("synthetic equipment locomotive identity overflow")?;
                vehicles.push(self.locomotive.vehicle(
                    super::physical::key(7, serial)?,
                    EquipmentKind::Locomotive,
                    0,
                    mass / count,
                    length / count,
                )?);
            }
        }
        for &id in &departure.cars {
            let car = script
                .roster
                .car(id)
                .ok_or("equipment departure car is missing from roster")?;
            let profile = if car.load.get() == 0 {
                &self.empty_car
            } else {
                &self.loaded_car
            };
            vehicles.push(profile.vehicle(
                id,
                EquipmentKind::Car,
                self.revision,
                car.gross_mass().map_err(|e| e.to_string())?.get(),
                car.length.get(),
            )?);
        }
        Ok(vehicles)
    }
}

/// Bind every actual route to its post-pickup consist. Power, when supplied,
/// contributes the same ordered named units the kernel reserves at entry.
pub(super) fn bind(
    value: &Value,
    script: &MovementScript,
    departures: &[DepartureConsist],
    complements: &BTreeMap<EntityKey, (u32, u32)>,
    power: Option<&PowerPlan>,
    input: Digest,
) -> Result<EquipmentPlan, String> {
    let card: Card = serde_json::from_value(value.clone())
        .map_err(|e| format!("freight equipment card: {e}"))?;
    let mut identity = b"frr.run-freight/equipment/v1\0".to_vec();
    identity.extend(input.to_bytes());
    identity.extend(script.input.to_bytes());
    identity.extend(serde_json::to_vec(value).map_err(|e| e.to_string())?);
    let scenario = Digest::hash(&identity);
    let by_unit = script.resources.iter().map(|r| (r.unit, r)).collect();
    let mut by_train = BTreeMap::new();
    for departure in departures {
        if by_train.insert(departure.train, departure).is_some() {
            return Err("duplicate freight equipment departure manifest".into());
        }
    }
    let mut entry = BTreeMap::new();
    for facts in &card.entry {
        if entry
            .insert(super::physical::key(2, facts.train)?, facts)
            .is_some()
        {
            return Err("duplicate freight equipment entry facts for train".into());
        }
    }
    let mut global_observed = BTreeSet::new();
    let mut assignments = Vec::new();
    for run in &script.runs {
        let departure = by_train
            .remove(&run.train)
            .ok_or("freight equipment requires every departure manifest")?;
        let &(count, _) = complements
            .get(&run.train)
            .ok_or("freight equipment has no force-checked complement")?;
        let vehicles = card.vehicles(script, departure, count, power)?;
        let (route, directions) =
            route_support(run, &by_unit, scenario, &card.route, card.siding.as_ref())?;
        let proposed = EquipmentFacts {
            consist: consist_revision(run.train, card.revision, scenario, &vehicles),
            vehicles,
            route,
            directions,
            scenario,
        };
        let facts = entry.remove(&run.train);
        let mut truth = proposed.clone();
        let mut observed = BTreeSet::new();
        for vehicle in &mut truth.vehicles {
            if vehicle.kind != EquipmentKind::Car {
                continue;
            }
            let serial = vehicle.entity.serial();
            if let Some(&revision) = card.entry_lading_revisions.get(&serial) {
                vehicle.lading_revision = revision;
                global_observed.insert(serial);
            }
            if let Some(&revision) = facts.and_then(|facts| facts.lading_revisions.get(&serial)) {
                vehicle.lading_revision = revision;
                observed.insert(serial);
            }
        }
        if let Some(facts) = facts {
            if observed.len() != facts.lading_revisions.len() {
                return Err(
                    "entry lading observation names a car outside that train's departure consist"
                        .into(),
                );
            }
            let (route, directions) = route_support(
                run,
                &by_unit,
                scenario,
                facts.route.as_ref().unwrap_or(&card.route),
                facts.siding.as_ref().or(card.siding.as_ref()),
            )?;
            truth.route = route;
            truth.directions = directions;
        }
        truth.consist = consist_revision(run.train, card.revision, scenario, &truth.vehicles);
        assignments.push(EquipmentAssignment {
            proposed,
            truth,
            speed_mm_s: u32::try_from(departure.speed_mm_per_s)
                .map_err(|_| "freight equipment speed exceeds supported range")?,
            granted: card.granted_special_movements.clone(),
        });
    }
    if !by_train.is_empty() || complements.len() != assignments.len() {
        return Err(
            "freight equipment manifests and complements must match all physical trains".into(),
        );
    }
    for (train, facts) in entry {
        if !script.roster.is_forming(train) {
            return Err("freight equipment entry facts name an unknown physical train".into());
        }
        for &serial in facts.lading_revisions.keys() {
            let car = super::physical::key(3, serial)?;
            if script.roster.car(car).is_none() {
                return Err("entry lading observation names an unknown physical car".into());
            }
        }
        if let Some(route) = &facts.route {
            route.validate_intervals()?;
        }
        if let Some(siding) = &facts.siding {
            siding.validate_intervals()?;
        }
    }
    if global_observed.len() != card.entry_lading_revisions.len() {
        return Err("entry lading observation names a car outside every departure consist".into());
    }
    Ok(EquipmentPlan { assignments })
}

/// Only a committed entry makes its checked consist and span evidence visible.
/// No future pickup, selected locomotive or entry time is published here.
pub(super) fn report(replay: &MovementReplay, plan: &EquipmentPlan, until: Tick) -> Value {
    let mut trains = Vec::new();
    for assignment in &plan.assignments {
        let facts = &assignment.proposed;
        let entered = replay
            .observations()
            .filter(|(event, row)| {
                event.t <= until
                    && row.train == facts.consist.train
                    && row.stage == MovementStage::Enter
            })
            .map(|(event, row)| {
                let span = &facts.route[row.step as usize];
                json!({"step":row.step, "committed_by":event,
                    "rating_revision":span.rating.revision, "restriction_revision":span.restriction_revision})
            })
            .collect::<Vec<_>>();
        if entered.is_empty() {
            continue;
        }
        trains.push(json!({
            "train":facts.consist.train.serial().to_string(),
            "consist_digest":facts.consist.digest, "consist_revision":facts.consist.rev,
            "cars":facts.vehicles.iter().filter(|v| v.kind == EquipmentKind::Car)
                .map(|v| v.entity.serial().to_string()).collect::<Vec<_>>(),
            "locomotive_ids":facts.vehicles.iter().filter(|v| v.kind == EquipmentKind::Locomotive)
                .map(|v| v.entity.serial().to_string()).collect::<Vec<_>>(),
            "speed_mm_s":assignment.speed_mm_s, "entered_spans":entered.len(), "entries":entered,
        }));
    }
    json!({"basis":"declared_synthetic_equipment_and_committed_entries",
        "axle_loading":"equal_integer_shares_front_first_remainder", "as_of_ms":until.get(), "trains":trains})
}
