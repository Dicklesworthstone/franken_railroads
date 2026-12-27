//! Compile authored synthetic equipment support against the exact generated
//! route and post-exchange train. Vehicle masses and lengths come from the
//! replay; the card declares equal axle loading, truck geometry and outlines.
use super::{freight::Admission, key};
use crate::equipment_route::SpanSupport;
use frr_core::{
    Digest,
    key::{ConsistRevision, EntityKey, UnitId},
};
use frr_gen::movement::corridor::Train;
use frr_kernel::movement::{
    EquipmentAssignment, EquipmentFacts, EquipmentPlan, MovementScript, TrackResource, TrainRun,
};
use frr_net_schema::{TrackSlot, rights::TravelDirection};
use frr_plan::check::equipment::{AxleLoad, EquipmentKind, EquipmentSpan, Point, VehicleBasis};
use frr_plan::power::PowerPlan;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Card {
    revision: u32,
    empty_car: VehicleProfile,
    loaded_car: VehicleProfile,
    locomotive: Option<VehicleProfile>,
    route: SpanSupport,
    /// Replaces the route-wide support on each actual passing-siding span.
    siding: Option<SpanSupport>,
    #[serde(default)]
    granted_special_movements: BTreeSet<u32>,
    /// Dated observation supplied at entry. A changed lading revision must
    /// invalidate the issued basis even if gross mass and envelope look equal.
    #[serde(default)]
    entry_lading_revisions: BTreeMap<u64, u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct VehicleProfile {
    truck_pivot_from_end_mm: u32,
    /// Distances in increasing order on the leading truck, mirrored at the rear.
    axles_from_end_mm: Vec<u32>,
    loaded_outline_mm: Vec<[i32; 2]>,
}

impl VehicleProfile {
    /// Project a full symmetric vehicle declaration into the physical
    /// compiler's leading-truck form without rounding a pivot or losing an axle.
    pub(crate) fn symmetric(
        length_mm: u32,
        truck_centres_mm: u32,
        axles: &[u32],
        outline: &[(i32, i32)],
    ) -> Result<Self, String> {
        let overhang = length_mm
            .checked_sub(truck_centres_mm)
            .ok_or("truck centres exceed vehicle length")?;
        if truck_centres_mm == 0
            || !overhang.is_multiple_of(2)
            || axles.is_empty()
            || !axles.len().is_multiple_of(2)
            || axles.windows(2).any(|w| w[0] >= w[1])
            || axles
                .iter()
                .zip(axles.iter().rev())
                .any(|(a, b)| a.checked_add(*b) != Some(length_mm))
        {
            return Err("unsupported truck symmetry or axle geometry".into());
        }
        Ok(Self {
            truck_pivot_from_end_mm: overhang / 2,
            axles_from_end_mm: axles[..axles.len() / 2].to_vec(),
            loaded_outline_mm: outline.iter().map(|&(x, z)| [x, z]).collect(),
        })
    }

    pub(crate) fn vehicle(
        &self,
        entity: EntityKey,
        kind: EquipmentKind,
        revision: u32,
        mass: u64,
        length: u64,
    ) -> Result<VehicleBasis, String> {
        let length_mm =
            u32::try_from(length).map_err(|_| "vehicle length exceeds equipment support")?;
        let truck_centres_mm = self
            .truck_pivot_from_end_mm
            .checked_mul(2)
            .and_then(|overhang| length_mm.checked_sub(overhang))
            .filter(|&v| v > 0)
            .ok_or("truck pivots must be separated within the vehicle")?;
        let leading = &self.axles_from_end_mm;
        if leading.is_empty()
            || leading.windows(2).any(|w| w[1] <= w[0])
            || u64::from(*leading.last().unwrap()) * 2 >= length
        {
            return Err(
                "leading axle offsets must increase and end before vehicle midpoint".into(),
            );
        }
        let n = u64::try_from(leading.len())
            .ok()
            .and_then(|n| n.checked_mul(2))
            .ok_or("too many axles")?;
        let offsets = leading
            .iter()
            .copied()
            .chain(leading.iter().rev().map(|&d| length_mm - d));
        let axles = offsets
            .enumerate()
            .map(|(i, offset_mm)| {
                let load = mass / n + u64::from((i as u64) < mass % n);
                let mass_kg =
                    u32::try_from(load).map_err(|_| "axle load exceeds equipment support")?;
                Ok::<_, &str>(AxleLoad { offset_mm, mass_kg })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(VehicleBasis {
            entity,
            kind,
            lading_revision: revision,
            length_mm,
            truck_centres_mm,
            axles,
            loaded_outline: self
                .loaded_outline_mm
                .iter()
                .map(|&[x_mm, z_mm]| Point { x_mm, z_mm })
                .collect(),
        })
    }
}

pub(crate) fn consist_revision(
    train: EntityKey,
    revision: u32,
    card: Digest,
    vehicles: &[VehicleBasis],
) -> ConsistRevision {
    let mut facts = b"frr.xtask.shortline-equipment-consist/v1\0".to_vec();
    facts.extend(card.to_bytes());
    facts.extend(train.to_bytes());
    facts.extend(revision.to_be_bytes());
    for v in vehicles {
        facts.extend(v.entity.to_bytes());
        facts.extend(v.lading_revision.to_be_bytes());
        facts.extend(v.length_mm.to_be_bytes());
        facts.extend((v.axles.len() as u64).to_be_bytes());
        for axle in &v.axles {
            facts.extend(axle.mass_kg.to_be_bytes());
        }
    }
    ConsistRevision {
        train,
        rev: revision,
        digest: Digest::hash(&facts),
    }
}

impl Card {
    fn vehicles(
        &self,
        index: usize,
        run: &TrainRun,
        script: &MovementScript,
        freight: Option<&Admission>,
        power: Option<&PowerPlan>,
    ) -> Result<Vec<VehicleBasis>, String> {
        let mut vehicles = Vec::new();
        let cars = if let Some(f) = freight {
            let departure = &f.departures[index];
            if departure.train != run.train {
                return Err("departure train mismatch".into());
            }
            let count = u64::from(f.locomotives[index]);
            let mass = departure.locomotive_mass.get();
            let length = departure.locomotive_length.get();
            if count == 0 || mass % count != 0 || length % count != 0 {
                return Err(
                    "departure power does not resolve to the declared equal-size units".into(),
                );
            }
            let profile = self
                .locomotive
                .as_ref()
                .ok_or("missing locomotive geometry for powered freight")?;
            let assigned = power
                .map(|p| {
                    p.assignments
                        .iter()
                        .find(|a| a.train == run.train)
                        .ok_or("power plan omits equipment train")
                })
                .transpose()?;
            if assigned.is_some_and(|a| a.units.len() as u64 != count) {
                return Err("power and equipment locomotive counts differ".into());
            }
            // Compatibility and physical custody share the ordered unit IDs.
            // Count-only legacy runs retain their synthetic identifiers.
            for unit in 0..count {
                let locomotive = match assigned {
                    Some(a) => a.units[unit as usize].locomotive,
                    None => key(7, (run.train.serial() << 32) | unit)?,
                };
                vehicles.push(profile.vehicle(
                    locomotive,
                    EquipmentKind::Locomotive,
                    0,
                    mass / count,
                    length / count,
                )?);
            }
            &departure.cars
        } else {
            &script
                .roster
                .consist(run.train)
                .ok_or("missing train consist")?
                .cars
        };
        for &id in cars {
            let car = script
                .roster
                .car(id)
                .ok_or("missing car from generated roster")?;
            let profile = if car.load.get() == 0 {
                &self.empty_car
            } else {
                &self.loaded_car
            };
            let mass = car.gross_mass().map_err(|e| e.to_string())?.get();
            vehicles.push(profile.vehicle(
                id,
                EquipmentKind::Car,
                self.revision,
                mass,
                car.length.get(),
            )?);
        }
        Ok(vehicles)
    }

    fn route(
        &self,
        run: &TrainRun,
        by_unit: &BTreeMap<UnitId, &TrackResource>,
        scenario: Digest,
    ) -> Result<(Vec<EquipmentSpan>, Vec<TravelDirection>), String> {
        route_support(run, by_unit, scenario, &self.route, self.siding.as_ref())
    }
}

/// Bind shared authored support to the exact physical spans and occupation
/// intervals. Both standalone movement and the composed freight journey use
/// this path, including the actual siding selected by the timetable.
pub(crate) fn route_support(
    run: &TrainRun,
    by_unit: &BTreeMap<UnitId, &TrackResource>,
    scenario: Digest,
    route: &SpanSupport,
    siding: Option<&SpanSupport>,
) -> Result<(Vec<EquipmentSpan>, Vec<TravelDirection>), String> {
    let mut spans = Vec::with_capacity(run.steps.len());
    let mut directions = Vec::with_capacity(run.steps.len());
    for step in &run.steps {
        let resource = by_unit
            .get(&step.unit)
            .ok_or("unbound equipment track resource")?;
        let direction = if (step.from, step.to) == (resource.from, resource.to) {
            TravelDirection::Increasing
        } else if (step.from, step.to) == (resource.to, resource.from) {
            TravelDirection::Decreasing
        } else {
            return Err("equipment route has inconsistent physical endpoints".into());
        };
        let support = match resource.span.track() {
            TrackSlot::Siding(_) => siding.unwrap_or(route),
            _ => route,
        };
        spans.push(support.at(
            resource.span,
            [step.enter.get(), step.clear.get()],
            scenario,
        )?);
        directions.push(direction);
    }
    Ok((spans, directions))
}

pub(super) fn from_bytes(
    bytes: &[u8],
    script: &MovementScript,
    specs: &[Train; 2],
    freight: Option<&Admission>,
    power: Option<&PowerPlan>,
) -> Result<(EquipmentPlan, Value), String> {
    let card: Card =
        serde_json::from_slice(bytes).map_err(|e| format!("equipment scenario: {e}"))?;
    let card_digest = Digest::hash(bytes);
    let mut input = b"frr.xtask.generated-equipment/v1\0".to_vec();
    input.extend(script.input.to_bytes());
    input.extend(card_digest.to_bytes());
    let scenario = Digest::hash(&input);
    let by_unit = script.resources.iter().map(|r| (r.unit, r)).collect();
    let mut assignments = Vec::new();
    let mut report = Vec::new();
    let mut observed = BTreeSet::new();
    for (index, run) in script.runs.iter().enumerate() {
        let vehicles = card.vehicles(index, run, script, freight, power)?;
        let (route, directions) = card.route(run, &by_unit, scenario)?;
        let consist = consist_revision(run.train, card.revision, scenario, &vehicles);
        let speed_mm_s = u32::try_from(specs[index].speed_mm_per_s)
            .map_err(|_| "run speed exceeds equipment support")?;
        let cars: Vec<_> = vehicles
            .iter()
            .filter(|v| v.kind == EquipmentKind::Car)
            .map(|v| v.entity.serial().to_string())
            .collect();
        report.push(json!({"train":format!("{:016x}",run.train.raw()),
            "consist_digest":consist.digest, "cars":cars, "locomotives":vehicles.len()-cars.len(),
            "locomotive_ids": vehicles.iter().filter(|v| v.kind == EquipmentKind::Locomotive)
                .map(|v| v.entity.serial().to_string()).collect::<Vec<_>>(),
            "spans":route.len(), "speed_mm_s":speed_mm_s}));
        let proposed = EquipmentFacts {
            consist,
            vehicles,
            route,
            directions,
            scenario,
        };
        let mut truth = proposed.clone();
        for vehicle in &mut truth.vehicles {
            if vehicle.kind == EquipmentKind::Car
                && let Some(&revision) = card.entry_lading_revisions.get(&vehicle.entity.serial())
            {
                vehicle.lading_revision = revision;
                observed.insert(vehicle.entity.serial());
            }
        }
        truth.consist = consist_revision(run.train, card.revision, scenario, &truth.vehicles);
        assignments.push(EquipmentAssignment {
            proposed,
            truth,
            speed_mm_s,
            granted: card.granted_special_movements.clone(),
        });
    }
    if observed.len() != card.entry_lading_revisions.len() {
        return Err("entry lading observation names a car outside both departing consists".into());
    }
    Ok((
        EquipmentPlan { assignments },
        json!({"basis":"declared_synthetic_equipment",
        "axle_loading":"equal_integer_shares_front_first_remainder", "card_digest":card_digest,
        "scenario_digest":scenario, "trains":report}),
    ))
}
