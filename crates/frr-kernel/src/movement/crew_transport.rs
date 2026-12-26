//! Scenario-authored road transport for a complete incoming relief crew.
//! The interval is an explicit travel assumption, not inferred teleportation
//! or a claim about road routing. Its actual departure and arrival commit with
//! the employees' factual duty journals before they can take over a train.

use super::{
    CrewMovementPlan, CrewReleaseTransport, CrewRelief, MovementError, MovementScript,
    crew_relief::CrewSegment,
};
use crate::{EntityKey, EventKey, Tick};
use frr_core::service::AssignmentRef;
use frr_crew::hos::synthetic::ActivityKind;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A positive journey from the incoming employees' report terminal to the
/// train's relief terminal. Both employees travel together on the same duty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrewTransport {
    pub train: EntityKey,
    pub assignment: AssignmentRef,
    pub origin: u32,
    pub destination: u32,
    pub depart: Tick,
    pub arrive: Tick,
}

/// Complete execution inputs, retaining the existing relief-only wrappers.
#[derive(Clone, Debug, Default)]
pub struct CrewDutyProgram {
    pub reliefs: Vec<CrewRelief>,
    pub transports: Vec<CrewTransport>,
    /// Travel after securement or relief, retaining employees until arrival.
    pub release_transports: Vec<CrewReleaseTransport>,
}

/// Factual transport progress. A departure never asserts its future arrival;
/// `arrived_by` becomes present only when that Crew transaction commits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewTransportEvent {
    pub train: EntityKey,
    #[serde(with = "super::crew_duties::assignment_wire")]
    pub assignment: AssignmentRef,
    pub engineer: EntityKey,
    pub conductor: EntityKey,
    pub origin: u32,
    pub destination: u32,
    pub departed_by: EventKey,
    pub arrived_by: Option<EventKey>,
}

pub(super) fn bind(
    plan: &CrewMovementPlan,
    script: &MovementScript,
    segments: &[CrewSegment],
    reliefs: &[CrewRelief],
    transports: &mut [CrewTransport],
) -> Result<BTreeMap<(EntityKey, AssignmentRef), CrewTransport>, MovementError> {
    transports.sort_by_key(|row| (row.train, row.assignment));
    let mut bound = BTreeMap::new();
    for &row in transports.iter() {
        if row.origin == 0
            || row.destination == 0
            || row.origin == row.destination
            || row.depart >= row.arrive
            || bound.insert((row.train, row.assignment), row).is_some()
        {
            return Err(MovementError::Script(
                "crew transport needs distinct terminals, positive travel and one journey per assignment",
            ));
        }
        let segment = segments
            .iter()
            .find(|segment| segment.train == row.train && segment.assignment == row.assignment)
            .ok_or(MovementError::Script(
                "crew transport has no matching assignment",
            ))?;
        let incoming = segment.incoming.ok_or(MovementError::Script(
            "crew transport currently requires an incoming relief assignment",
        ))?;
        let run = &script.runs[segment.run];
        let relief = &reliefs[incoming];
        let call = plan
            .calls
            .iter()
            .find(|call| call.train == row.train && call.job.id == row.assignment)
            .ok_or(MovementError::Script("crew transport has no matching call"))?;
        let rows = &call.job.duty.suffix;
        if call.job.origin != row.origin
            || plan.terminals.get(&run.steps[segment.first].from) != Some(&row.destination)
            || rows.first().is_none_or(|activity| {
                activity.activity != ActivityKind::DeadheadToAssignment
                    || activity.from != row.depart
                    || activity.to != row.arrive
            })
            || rows.get(1).is_none_or(|activity| {
                activity.activity != ActivityKind::OtherMandatoryService
                    || activity.from != row.arrive
                    || activity.to != relief.at
                    || activity.from >= activity.to
            })
        {
            return Err(MovementError::Script(
                "crew transport must join its report terminal, exact deadhead, preparation and actual relief anchor",
            ));
        }
    }
    Ok(bound)
}
