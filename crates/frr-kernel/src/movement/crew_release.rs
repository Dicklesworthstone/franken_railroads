//! Authored transport after the crew's required train work. Handover ends
//! control of the train; only this journey's actual arrival permits release.

use super::{
    CrewMovementPlan, CrewRelief, MovementError, MovementScript, crew_relief::CrewSegment,
};
use crate::{EntityKey, Tick};
use frr_core::service::AssignmentRef;
use frr_crew::hos::synthetic::ActivityKind;
use std::collections::BTreeMap;

/// A complete pair's journey from its physical work endpoint to final release.
/// Any interval between required work and departure is AwaitingTransport, and
/// the journey itself is DeadheadTowardRelease. Neither interval is rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrewReleaseTransport {
    pub train: EntityKey,
    pub assignment: AssignmentRef,
    pub origin: u32,
    pub destination: u32,
    pub depart: Tick,
    pub arrive: Tick,
}

#[derive(Clone, Copy)]
pub(super) struct BoundReleaseTransport {
    pub(super) input: CrewReleaseTransport,
    pub(super) first_activity: usize,
    pub(super) ready: Tick,
}

pub(super) fn bind(
    plan: &CrewMovementPlan,
    script: &MovementScript,
    segments: &[CrewSegment],
    reliefs: &[CrewRelief],
    transports: &mut [CrewReleaseTransport],
) -> Result<BTreeMap<(EntityKey, AssignmentRef), BoundReleaseTransport>, MovementError> {
    transports.sort_by_key(|row| (row.train, row.assignment));
    let mut bound = BTreeMap::new();
    for &row in transports.iter() {
        if row.origin == 0
            || row.destination == 0
            || row.origin == row.destination
            || row.depart >= row.arrive
            || bound.contains_key(&(row.train, row.assignment))
        {
            return Err(MovementError::Script(
                "crew release transport needs distinct terminals, positive travel and one journey per assignment",
            ));
        }
        let segment = segments
            .iter()
            .find(|segment| segment.train == row.train && segment.assignment == row.assignment)
            .ok_or(MovementError::Script(
                "crew release transport has no matching assignment",
            ))?;
        let run = &script.runs[segment.run];
        let call = plan
            .calls
            .iter()
            .find(|call| call.train == row.train && call.job.id == row.assignment)
            .ok_or(MovementError::Script(
                "crew release transport has no matching call",
            ))?;
        if call.job.destination != row.destination
            || plan.terminals.get(&run.steps[segment.last].to) != Some(&row.origin)
        {
            return Err(MovementError::Script(
                "crew release transport must join the physical work endpoint to final release",
            ));
        }
        let rows = &call.job.duty.suffix;
        let travel = rows.len().checked_sub(1).ok_or(MovementError::Script(
            "crew release transport has no duty activities",
        ))?;
        let last = &rows[travel];
        if last.activity != ActivityKind::DeadheadTowardRelease
            || last.from != row.depart
            || last.to != row.arrive
        {
            return Err(MovementError::Script(
                "crew release transport must end its duty with the exact declared journey",
            ));
        }
        let mut first_activity = travel;
        if travel > 0 && rows[travel - 1].activity == ActivityKind::AwaitingTransport {
            let waiting = &rows[travel - 1];
            if waiting.from >= waiting.to || waiting.to != row.depart {
                return Err(MovementError::Script(
                    "crew release transport waiting must end at its actual departure",
                ));
            }
            first_activity -= 1;
        }
        let ready = rows[first_activity].from;
        let work = first_activity
            .checked_sub(1)
            .and_then(|index| rows.get(index))
            .ok_or(MovementError::Script(
                "crew release transport needs preceding securement or handover",
            ))?;
        if !matches!(
            work.activity,
            ActivityKind::Securement | ActivityKind::AdministrativeHandover
        ) || work.to != ready
            || work.from >= work.to
            || segment
                .outgoing
                .is_some_and(|index| reliefs[index].at != ready)
        {
            return Err(MovementError::Script(
                "crew release transport starts only after all required work and its exact handover",
            ));
        }
        bound.insert(
            (row.train, row.assignment),
            BoundReleaseTransport {
                input: row,
                first_activity,
                ready,
            },
        );
    }
    Ok(bound)
}
