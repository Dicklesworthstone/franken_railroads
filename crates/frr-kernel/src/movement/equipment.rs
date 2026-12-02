//! Bind synthetic proposal and separately supplied truth facts to each replay
//! run. Physical car membership, length and gross mass come from the live roster.
use super::{
    DepartureConsist, MovementError, MovementScript, RunStep, TrackResource, TrainRun, departures,
};
use crate::{Tick, entity::EntityRoster};
use frr_core::{
    ContentHash,
    key::{ConsistRevision, UnitId},
    quantity::Mm,
};
use frr_net_schema::{SpanRef, rights::TravelDirection};
use frr_plan::check::equipment::{
    EquipmentFault, EquipmentIssue, EquipmentKind, EquipmentRouteCompatibility, EquipmentSpan,
    VehicleBasis, check_equipment_route, equipment_basis_digest,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct EquipmentFacts {
    pub consist: ConsistRevision,
    /// Individual leading locomotives, if present, followed by ordered cars.
    pub vehicles: Vec<VehicleBasis>,
    pub route: Vec<EquipmentSpan>,
    /// Orientation of each span's equipment declaration in run order.
    pub directions: Vec<TravelDirection>,
    pub scenario: ContentHash,
}
#[derive(Clone, Debug)]
pub struct EquipmentAssignment {
    pub proposed: EquipmentFacts,
    pub truth: EquipmentFacts,
    pub speed_mm_s: u32,
    pub granted: BTreeSet<u32>,
}
#[derive(Clone, Debug)]
pub struct EquipmentPlan {
    pub assignments: Vec<EquipmentAssignment>,
}

struct CheckedRun {
    receipt: EquipmentRouteCompatibility<'static>,
    truth: EquipmentFacts,
    speed_mm_s: u32,
    granted: BTreeSet<u32>,
}
pub(super) struct BoundEquipment {
    pub(super) digest: ContentHash,
    runs: Vec<CheckedRun>,
}

fn stale(span: Option<SpanRef>, position: Option<usize>) -> EquipmentFault {
    EquipmentFault {
        span: span.map(Box::new),
        position,
        issue: EquipmentIssue::StaleBasis,
    }
}
fn direction(resource: &TrackResource, step: &RunStep) -> TravelDirection {
    // validate_script has proved these are the endpoints of this resource.
    if step.from == resource.from {
        TravelDirection::Increasing
    } else {
        TravelDirection::Decreasing
    }
}
fn write_facts(input: &mut Vec<u8>, facts: &EquipmentFacts) {
    input.extend(
        equipment_basis_digest(facts.consist, &facts.vehicles, &facts.route, facts.scenario)
            .to_bytes(),
    );
    input.extend((facts.directions.len() as u64).to_be_bytes());
    input.extend(facts.directions.iter().map(|d| match d {
        TravelDirection::Increasing => 0,
        TravelDirection::Decreasing => 1,
    }));
}
impl EquipmentPlan {
    pub(super) fn bind(
        mut self,
        script: &MovementScript,
        departures: Option<&[DepartureConsist]>,
        previous: ContentHash,
    ) -> Result<BoundEquipment, MovementError> {
        self.assignments
            .sort_unstable_by_key(|a| a.proposed.consist.train);
        if self.assignments.len() != script.runs.len() {
            return Err(MovementError::Script(
                "one equipment assignment required per run",
            ));
        }
        let resources: BTreeMap<_, _> = script.resources.iter().map(|r| (r.unit, r)).collect();
        let lengths: BTreeMap<UnitId, Mm> = script
            .resources
            .iter()
            .map(|r| (r.unit, r.span.length()))
            .collect();
        let mut input = b"frr-kernel/equipment-replay/v1\0".to_vec();
        input.extend(previous.to_bytes());
        input.extend((self.assignments.len() as u64).to_be_bytes());
        let mut runs = Vec::with_capacity(script.runs.len());
        for (index, (a, run)) in self.assignments.into_iter().zip(&script.runs).enumerate() {
            let p = &a.proposed;
            if p.consist.train != run.train
                || p.route.len() != run.steps.len()
                || p.directions.len() != run.steps.len()
                || a.speed_mm_s == 0
            {
                return Err(MovementError::EquipmentProposal(stale(None, None)));
            }
            let receipt = check_equipment_route(p.consist, &p.vehicles, &p.route, p.scenario)
                .map_err(MovementError::EquipmentProposal)?;
            for (i, (s, step)) in p.route.iter().zip(&run.steps).enumerate() {
                let r = resources[&step.unit];
                if s.span != r.span
                    || s.occupied.start != step.enter
                    || s.occupied.end != step.clear
                    || p.directions[i] != direction(r, step)
                {
                    return Err(MovementError::EquipmentProposal(stale(Some(r.span), None)));
                }
                receipt
                    .check_conditions(i, a.speed_mm_s, &a.granted)
                    .map_err(MovementError::EquipmentProposal)?;
            }
            if let Some(rows) = departures
                && rows[index].speed_mm_per_s != u64::from(a.speed_mm_s)
            {
                return Err(MovementError::EquipmentProposal(stale(None, None)));
            }
            let total = p
                .vehicles
                .iter()
                .try_fold(0u64, |n, v| n.checked_add(u64::from(v.length_mm)))
                .ok_or(MovementError::Overflow)?;
            departures::verify_times(run, Mm::new(total), u64::from(a.speed_mm_s), &lengths)
                .map_err(|_| MovementError::EquipmentProposal(stale(None, None)))?;
            write_facts(&mut input, p);
            write_facts(&mut input, &a.truth);
            input.extend(a.speed_mm_s.to_be_bytes());
            input.extend((a.granted.len() as u64).to_be_bytes());
            for permit in &a.granted {
                input.extend(permit.to_be_bytes());
            }
            runs.push(CheckedRun {
                receipt: receipt.into_owned(),
                truth: a.truth,
                speed_mm_s: a.speed_mm_s,
                granted: a.granted,
            });
        }
        Ok(BoundEquipment {
            digest: ContentHash::hash(&input),
            runs,
        })
    }
}
impl BoundEquipment {
    #[expect(
        clippy::too_many_arguments,
        reason = "the entry check reads the run, its resource and step, the tick, the roster and the departure consist together"
    )]
    pub(super) fn check_entry(
        &self,
        run_index: usize,
        index: usize,
        run: &TrainRun,
        resource: &TrackResource,
        step: &RunStep,
        at: Tick,
        roster: &EntityRoster,
        departure: Option<&DepartureConsist>,
    ) -> Result<(), MovementError> {
        let a = self.runs.get(run_index).ok_or(MovementError::Snapshot)?;
        let t = &a.truth;
        let refused =
            |position| MovementError::EquipmentEntry(stale(Some(resource.span), position));
        if t.consist.train != run.train
            || t.route.len() != run.steps.len()
            || t.directions.len() != run.steps.len()
            || t.directions[index] != direction(resource, step)
        {
            return Err(refused(None));
        }
        let s = &t.route[index];
        if s.span != resource.span || s.occupied.start != at || s.occupied.end != step.clear {
            return Err(refused(None));
        }
        a.receipt
            .recheck_at_entry(
                index,
                at,
                t.consist,
                &t.vehicles,
                s,
                t.scenario,
                a.speed_mm_s,
                &a.granted,
            )
            .map_err(MovementError::EquipmentEntry)?;
        let roster_cars = &roster.consist(run.train).ok_or_else(|| refused(None))?.cars;
        let head = t
            .vehicles
            .iter()
            .take_while(|v| v.kind == EquipmentKind::Locomotive)
            .count();
        let (power, cars) = t.vehicles.split_at(head);
        if cars.len() != roster_cars.len() {
            return Err(refused(None));
        }
        let mut power_mass = 0u64;
        let mut power_length = 0u64;
        for (i, v) in power.iter().enumerate() {
            for axle in &v.axles {
                power_mass = power_mass
                    .checked_add(u64::from(axle.mass_kg))
                    .ok_or_else(|| refused(Some(i)))?;
            }
            power_length = power_length
                .checked_add(u64::from(v.length_mm))
                .ok_or_else(|| refused(Some(i)))?;
        }
        let expected_power = departure.map_or((0, 0), |d| {
            (d.locomotive_mass.get(), d.locomotive_length.get())
        });
        if (power_mass, power_length) != expected_power {
            return Err(refused(None));
        }
        for (i, (v, &key)) in cars.iter().zip(roster_cars).enumerate() {
            let wrong = || refused(Some(head + i));
            if v.kind != EquipmentKind::Car || v.entity != key {
                return Err(wrong());
            }
            let car = roster.car(key).ok_or_else(wrong)?;
            let mass = v
                .axles
                .iter()
                .try_fold(0u64, |n, axle| n.checked_add(u64::from(axle.mass_kg)))
                .ok_or_else(wrong)?;
            if car.length.get() != u64::from(v.length_mm) || car.gross_mass()?.get() != mass {
                return Err(wrong());
            }
        }
        Ok(())
    }
}
