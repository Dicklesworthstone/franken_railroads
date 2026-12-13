//! Wake the independent verifier while an authored activity remains open.
//! A timer belongs to one assignment and one interval, never to a reusable
//! employee alone. No forecast is written into the factual activity journal.

use super::{
    ActualDuty, BoundCrews, DutyState, EventKey, MovementError, MovementReplay, Phase, ReplayEvent,
    Request, StartKind, audit,
};
use frr_crew::verify::next_due;
use std::collections::BTreeSet;

/// Each activity transition arms only its newly opened assignments. A due check
/// can arm a later, previously unviolated clause in that same open interval.
/// The next authored transition audits its inclusive boundary when it commits.
/// A failed movement or handover aborts at the previous committed prefix; its
/// attempted horizon is not observed work. Keeping
/// timers strictly inside that interval avoids alarms for work already closed
/// or employees already released by this fixed-script executor.
pub(super) fn requests(
    duties: &DutyState,
    crews: &BoundCrews,
    key: EventKey,
    payload: ReplayEvent,
) -> Result<Vec<Request<ReplayEvent>>, MovementError> {
    let mut assignments = BTreeSet::new();
    if let ReplayEvent::CrewDue(assignment, _) = payload {
        assignments.insert(assignment as usize);
    } else {
        for journal in &duties.journals {
            if journal
                .open
                .as_ref()
                .is_some_and(|open| open.opened_by == key)
            {
                let index = crews
                    .coverage
                    .iter()
                    .position(|crew| {
                        crew.train == journal.train && crew.assignment == journal.assignment
                    })
                    .ok_or(MovementError::Snapshot)?;
                assignments.insert(index);
            }
        }
    }
    let mut requests = Vec::new();
    for index in assignments {
        let crew = crews.coverage.get(index).ok_or(MovementError::Snapshot)?;
        let call = crews
            .calls
            .iter()
            .find(|call| call.train == crew.train && call.job.id == crew.assignment)
            .ok_or(MovementError::Snapshot)?;
        let mut first = None;
        let mut activity = None;
        for employee in [crew.engineer, crew.conductor] {
            let journal = duties
                .journals
                .iter()
                .find(|journal| {
                    journal.employee == employee && journal.assignment == crew.assignment
                })
                .ok_or(MovementError::Snapshot)?;
            let open = journal.open.as_ref().ok_or(MovementError::Snapshot)?;
            let interval = journal.closed.len();
            let row = call
                .job
                .duty
                .suffix
                .get(interval)
                .ok_or(MovementError::Snapshot)?;
            if journal.train != crew.train
                || journal.released_by.is_some()
                || open.from != row.from
                || open.activity != row.activity
                || key.t < row.from
                || key.t >= row.to
                || activity.is_some_and(|previous| previous != interval)
            {
                return Err(MovementError::Snapshot);
            }
            activity = Some(interval);
            let actual = ActualDuty {
                start: StartKind::Report,
                closed: journal.closed.iter().map(|row| row.record).collect(),
                open: Some(open.activity),
                through: key.t,
            };
            for regime in &crews.regimes {
                if let Some(at) = next_due(employee, &journal.history, &actual, regime)
                    .map_err(|_| MovementError::Script("actual crew due query is invalid"))?
                    && at < row.to
                {
                    first = Some(first.map_or(at, |previous: crate::Tick| previous.min(at)));
                }
            }
        }
        if let Some(at) = first {
            requests.push(Request {
                at,
                phase: Phase::Crew,
                target: crew.train,
                payload: ReplayEvent::CrewDue(
                    u32::try_from(index).map_err(|_| MovementError::Overflow)?,
                    u32::try_from(activity.ok_or(MovementError::Snapshot)?)
                        .map_err(|_| MovementError::Overflow)?,
                ),
            });
        }
    }
    Ok(requests)
}

impl MovementReplay {
    pub(in crate::movement) fn commit_crew_due(
        &mut self,
        key: EventKey,
        assignment: u32,
        activity: u32,
    ) -> Result<Option<EventKey>, MovementError> {
        let crews = self.crews.as_ref().ok_or(MovementError::Snapshot)?;
        let crew = crews
            .coverage
            .get(assignment as usize)
            .ok_or(MovementError::Snapshot)?;
        let duties = self.crew_duty_state()?.ok_or(MovementError::Snapshot)?;
        if key.phase != Phase::Crew || key.target != crew.train {
            return Err(MovementError::Snapshot);
        }
        for employee in [crew.engineer, crew.conductor] {
            let journal = duties
                .journals
                .iter()
                .find(|journal| {
                    journal.employee == employee && journal.assignment == crew.assignment
                })
                .ok_or(MovementError::Snapshot)?;
            if journal.released_by.is_some()
                || journal.closed.len() != activity as usize
                || journal.open.as_ref().is_none_or(|open| open.from >= key.t)
            {
                return Err(MovementError::Snapshot);
            }
        }
        // Recalculate from the observed interval at the alarm cut. The event
        // must witness a new violation, not repeat an earlier clause finding.
        let reports = audit(&duties, crews, key.t, Some(key))?;
        if !reports.iter().any(|audit| {
            audit.train == crew.train
                && audit.assignment == crew.assignment
                && audit
                    .report
                    .violations
                    .iter()
                    .any(|finding| finding.at == key.t)
        }) {
            return Err(MovementError::Script(
                "crew due event has no actual violation",
            ));
        }
        self.commit_duty_state(key, ReplayEvent::CrewDue(assignment, activity), duties)
    }
}
