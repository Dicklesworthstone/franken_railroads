//! Final release follows the outgoing pair, even after its train has departed.

use super::{BoundCrews, CrewTransportEvent, DutyState, EventKey, MovementError, Phase};
use frr_crew::hos::synthetic::ActivityKind;

pub(super) fn handed_over(
    duties: &DutyState,
    crews: &BoundCrews,
    assignment: usize,
    key: EventKey,
) -> bool {
    let Some(index) = crews.segments[assignment].outgoing else {
        return false;
    };
    let relief = &crews.reliefs[index];
    let outgoing = &crews.coverage[relief.outgoing];
    let incoming = &crews.coverage[relief.incoming];
    duties.reliefs.iter().any(|event| {
        event.train == relief.input.train
            && event.after_step == relief.input.after_step
            && event.outgoing == outgoing.assignment
            && event.incoming == incoming.assignment
            && event.outgoing_engineer == outgoing.engineer
            && event.outgoing_conductor == outgoing.conductor
            && event.incoming_engineer == incoming.engineer
            && event.incoming_conductor == incoming.conductor
            && event.committed_by.t == relief.input.at
            && event.committed_by.phase == Phase::Crew
            && event.committed_by.target == outgoing.train
            && event.committed_by <= key
    })
}

/// Advance road-journey facts in the same transaction as the actual activity
/// transition. Arrival and final release can never be published independently.
pub(super) fn advance(
    duties: &mut DutyState,
    crews: &BoundCrews,
    assignment: usize,
    activity: usize,
    key: EventKey,
) -> Result<(), MovementError> {
    let Some(bound) = crews.release_transports[assignment] else {
        return Ok(());
    };
    if activity < bound.first_activity {
        return Ok(());
    }
    let transport = bound.input;
    let crew = &crews.coverage[assignment];
    let call = crews
        .calls
        .iter()
        .find(|call| call.train == crew.train && call.job.id == crew.assignment)
        .ok_or(MovementError::Snapshot)?;
    if key.phase != Phase::Crew
        || key.target != crew.train
        || (crews.segments[assignment].outgoing.is_some()
            && !handed_over(duties, crews, assignment, key))
    {
        return Err(MovementError::Script(
            "outgoing crew transport requires its actual handover",
        ));
    }
    let next = call.job.duty.suffix.get(activity);
    if next.is_some_and(|row| row.activity == ActivityKind::AwaitingTransport) {
        if key.t != bound.ready {
            return Err(MovementError::Snapshot);
        }
        return Ok(());
    }
    if next.is_some_and(|row| row.activity == ActivityKind::DeadheadTowardRelease) {
        if key.t != transport.depart
            || duties
                .release_transports
                .iter()
                .any(|event| event.train == crew.train && event.assignment == crew.assignment)
        {
            return Err(MovementError::Snapshot);
        }
        duties.release_transports.push(CrewTransportEvent {
            train: crew.train,
            assignment: crew.assignment,
            engineer: crew.engineer,
            conductor: crew.conductor,
            origin: transport.origin,
            destination: transport.destination,
            departed_by: key,
            arrived_by: None,
        });
        return Ok(());
    }
    if next.is_some() || key.t != transport.arrive {
        return Err(MovementError::Snapshot);
    }
    for employee in [crew.engineer, crew.conductor] {
        let journal = duties
            .journals
            .iter()
            .find(|journal| journal.employee == employee && journal.assignment == crew.assignment)
            .ok_or(MovementError::Snapshot)?;
        if journal.train != crew.train
            || journal.released_by != Some(key)
            || journal.open.is_some()
            || journal.release_terminal != transport.destination
        {
            return Err(MovementError::Snapshot);
        }
    }
    let event = duties
        .release_transports
        .iter_mut()
        .find(|event| event.train == crew.train && event.assignment == crew.assignment)
        .ok_or(MovementError::Script(
            "crew cannot release at a destination without its actual transport departure",
        ))?;
    if event.engineer != crew.engineer
        || event.conductor != crew.conductor
        || event.origin != transport.origin
        || event.destination != transport.destination
        || event.departed_by.t != transport.depart
        || event.arrived_by.is_some()
    {
        return Err(MovementError::Snapshot);
    }
    event.arrived_by = Some(key);
    Ok(())
}
