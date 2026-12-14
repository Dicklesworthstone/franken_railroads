//! Execution of admitted, fixed whole-run crew work. Proposal intervals supply
//! event times, never completed activity. Only successful Crew transactions
//! open or close a factual interval; physical progress authenticates operating
//! and securement. Explicit relief transfers a complete crew at an actual
//! internal stop. Independent due checks audit open work between transitions.
//! This adapter does not implement call cancellation,
//! contact facts, exogenous overtime, or automatic deadline stops.

use super::{
    BoundCrews, CrewDutyProgram, CrewRelief, CrewReliefEvent, CrewTransportEvent, MovementError,
    MovementReplay, MovementScript, Progress, ReplayEvent, ReplayGuards, ReplayOptions,
    RunProgress, TrainCrewAssignment,
};
use crate::{
    EntityKey, EventKey, KernelFault, Phase, Tick,
    frontier::Frontier,
    scheduler::{Request, Scheduler},
};
use frr_core::{ContentHash, service::AssignmentRef};
use frr_crew::{
    hos::{ActivityKind, ActivityRecord, DutyHistory, EmployeeRef, StartKind},
    roster::Employee,
    verify::{ActualDuty, VerifyReport, verify},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod due;
mod release;

/// One closed, factual interval and the two transactions that established it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewDutyActivity {
    pub record: ActivityRecord,
    pub opened_by: EventKey,
    pub closed_by: EventKey,
}

/// Work that has actually started. Its planned ending is deliberately absent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewOpenActivity {
    pub activity: ActivityKind,
    pub from: Tick,
    pub opened_by: EventKey,
}

/// One employee's committed assignment. Historical rest remains distinguished
/// from this assignment's actual activities and retains its authored basis.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewDutyJournal {
    pub employee: EmployeeRef,
    pub train: EntityKey,
    #[serde(with = "assignment_wire")]
    pub assignment: AssignmentRef,
    pub report_terminal: u32,
    pub release_terminal: u32,
    pub reported_by: EventKey,
    pub released_by: Option<EventKey>,
    pub history: DutyHistory,
    pub closed: Vec<CrewDutyActivity>,
    pub open: Option<CrewOpenActivity>,
}

/// Independent actual-duty verification, separate from the entry guard's
/// projection. A query audit has no committing event; stored transition audits
/// retain the exact Crew key that caused the check.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewDutyAudit {
    pub employee: EmployeeRef,
    pub train: EntityKey,
    #[serde(with = "assignment_wire")]
    pub assignment: AssignmentRef,
    pub checked_by: Option<EventKey>,
    pub report: VerifyReport,
}

pub(super) mod assignment_wire {
    use frr_core::service::{AssignmentId, AssignmentRef};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub(crate) fn serialize<S: Serializer>(id: &AssignmentRef, s: S) -> Result<S::Ok, S::Error> {
        [id.id.get(), id.version].serialize(s)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<AssignmentRef, D::Error> {
        let [id, version] = <[u32; 2]>::deserialize(d)?;
        Ok(AssignmentRef {
            id: AssignmentId::new(id),
            version,
        })
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DutyState {
    journals: Vec<CrewDutyJournal>,
    audits: Vec<CrewDutyAudit>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    reliefs: Vec<CrewReliefEvent>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    transports: Vec<CrewTransportEvent>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    release_transports: Vec<CrewTransportEvent>,
}

impl DutyState {
    const TAG: &'static [u8] = b"frr-kernel/actual-crew-duty-state/v1\0";

    fn encode(&self) -> Result<Vec<u8>, MovementError> {
        let mut bytes = Self::TAG.to_vec();
        bytes.extend(serde_json::to_vec(self).map_err(|_| MovementError::Snapshot)?);
        Ok(bytes)
    }

    fn decode(bytes: &[u8]) -> Result<Self, MovementError> {
        let json = bytes
            .strip_prefix(Self::TAG)
            .ok_or(MovementError::Snapshot)?;
        let state: Self = serde_json::from_slice(json).map_err(|_| MovementError::Snapshot)?;
        if state.encode()? != bytes {
            return Err(MovementError::Snapshot);
        }
        Ok(state)
    }
}

#[derive(Clone, Copy)]
struct DutyStep {
    at: Tick,
    run: usize,
    train: EntityKey,
    /// The interval to open, or the final release after the last interval.
    activity: usize,
}

pub(super) struct BoundCrewDuties {
    steps: Vec<DutyStep>,
    reliefs: Vec<(Tick, EntityKey)>,
}

impl BoundCrewDuties {
    pub(super) fn new(crews: &BoundCrews) -> Result<Self, MovementError> {
        let mut steps = Vec::new();
        for (run, coverage) in crews.coverage.iter().enumerate() {
            let call = crews
                .calls
                .iter()
                .find(|call| call.train == coverage.train && call.job.id == coverage.assignment)
                .ok_or(MovementError::Snapshot)?;
            let rows = &call.job.duty.suffix;
            let release_transport = crews.release_transports[run];
            let work_end = release_transport.map_or(rows.len(), |row| row.first_activity);
            let work = rows.get(..work_end).ok_or(MovementError::Snapshot)?;
            let operating = if crews.transports[run].is_some() {
                2 // Exact deadhead and preparation are checked by transport binding.
            } else {
                usize::from(
                    rows.first()
                        .is_some_and(|row| row.activity == ActivityKind::OtherMandatoryService),
                )
            };
            let operating_row = work.get(operating);
            let securement = work.get(operating + 1);
            let handover = work.get(operating + 2);
            if call.job.duty.start != StartKind::Report
                || operating_row.is_none_or(|row| {
                    row.activity != ActivityKind::Operating
                        || row.from != coverage.operate_from
                        || row.to != coverage.operate_until
                })
                || securement.is_none_or(|row| {
                    row.activity != ActivityKind::Securement || row.from != coverage.operate_until
                })
                || handover.is_some_and(|row| row.activity != ActivityKind::AdministrativeHandover)
                || work.len() != operating + 2 + usize::from(handover.is_some())
            {
                return Err(MovementError::Script(
                    "crew execution supports declared transport, preparation, exact movement, securement, handover and release transport",
                ));
            }
            for (activity, row) in rows.iter().enumerate() {
                if crews.segments[run].incoming.is_some() && activity == operating {
                    continue; // Opens atomically in the handover transaction.
                }
                if crews.segments[run].outgoing.is_some()
                    && release_transport.is_some_and(|row| activity == row.first_activity)
                {
                    continue; // Outgoing waiting or travel opens in that same handover.
                }
                steps.push(DutyStep {
                    at: row.from,
                    run,
                    train: coverage.train,
                    activity,
                });
            }
            if crews.segments[run].outgoing.is_none() || release_transport.is_some() {
                steps.push(DutyStep {
                    at: coverage.release,
                    run,
                    train: coverage.train,
                    activity: rows.len(),
                });
            }
        }
        // Stable train order agrees with the scheduler's same-tick target order.
        steps.sort_by_key(|step| (step.at, crews.coverage[step.run].train, step.activity));
        if steps.len() > u32::MAX as usize {
            return Err(MovementError::Overflow);
        }
        let reliefs = crews
            .reliefs
            .iter()
            .map(|row| (row.input.at, row.input.train))
            .collect();
        Ok(Self { steps, reliefs })
    }

    pub(super) fn binding(&self, previous: ContentHash) -> ContentHash {
        let mut bytes = b"frr-kernel/actual-crew-duty-replay/v2\0".to_vec();
        bytes.extend(previous.to_bytes());
        ContentHash::hash(&bytes)
    }

    pub(super) fn initial_bytes(&self) -> Result<Vec<u8>, MovementError> {
        DutyState::default().encode()
    }

    pub(super) fn enqueue(
        &self,
        scheduler: &mut Scheduler<ReplayEvent>,
    ) -> Result<(), MovementError> {
        for (index, step) in self.steps.iter().enumerate() {
            scheduler.enqueue(
                Frontier::EMPTY,
                step.train,
                vec![Request {
                    at: step.at,
                    phase: Phase::Crew,
                    target: step.train,
                    payload: ReplayEvent::CrewDuty(index as u32),
                }],
            )?;
        }
        for (index, &(at, train)) in self.reliefs.iter().enumerate() {
            scheduler.enqueue(
                Frontier::EMPTY,
                train,
                vec![Request {
                    at,
                    phase: Phase::Crew,
                    target: train,
                    payload: ReplayEvent::CrewRelief(index as u32),
                }],
            )?;
        }
        Ok(())
    }
}

fn append(history: &mut DutyHistory, record: ActivityRecord) -> Result<(), MovementError> {
    if history.through != record.from || record.from >= record.to {
        return Err(MovementError::Script(
            "actual employee history is not contiguous",
        ));
    }
    history.records.push(record);
    history.through = record.to;
    Ok(())
}

fn history_for_report(
    employee: &Employee,
    state: &DutyState,
    report: Tick,
    terminal: u32,
) -> Result<DutyHistory, MovementError> {
    let prior = state
        .journals
        .iter()
        .rev()
        .find(|row| row.employee == employee.id);
    let mut history = if let Some(prior) = prior {
        if prior.released_by.is_none() || prior.open.is_some() {
            return Err(MovementError::Script(
                "employee has not actually released from prior duty",
            ));
        }
        if prior.release_terminal != terminal {
            return Err(MovementError::Script(
                "employee has not actually reached report terminal",
            ));
        }
        let mut history = prior.history.clone();
        for activity in &prior.closed {
            append(&mut history, activity.record)?;
        }
        history
    } else {
        if employee.terminal != terminal {
            return Err(MovementError::Script("employee is not at report terminal"));
        }
        employee.history.clone()
    };
    if history.through > report {
        return Err(MovementError::Script(
            "employee history is later than actual report",
        ));
    }
    if history.through < report {
        let from = history.through;
        let mut covered = from;
        let mut windows = employee.rest_windows.clone();
        windows.sort_by_key(|window| (window.start, window.end));
        for window in windows {
            if window.start > covered {
                break;
            }
            covered = covered.max(window.end);
            if covered >= report {
                break;
            }
        }
        if covered < report {
            return Err(MovementError::Script(
                "actual report has an unauthored rest gap",
            ));
        }
        append(
            &mut history,
            ActivityRecord {
                from,
                to: report,
                activity: ActivityKind::Rest,
            },
        )?;
    }
    Ok(history)
}

fn audit(
    state: &DutyState,
    crews: &BoundCrews,
    through: Tick,
    checked_by: Option<EventKey>,
) -> Result<Vec<CrewDutyAudit>, MovementError> {
    let mut reports = Vec::new();
    for journal in &state.journals {
        if journal.reported_by.t > through {
            return Err(MovementError::Script(
                "crew audit predates committed activity",
            ));
        }
        let through = journal.released_by.map_or(through, |key| key.t);
        let actual = ActualDuty {
            start: StartKind::Report,
            closed: journal.closed.iter().map(|row| row.record).collect(),
            open: journal.open.as_ref().map(|row| row.activity),
            through,
        };
        for regime in &crews.regimes {
            let report =
                verify(journal.employee, &journal.history, &actual, regime).map_err(|_| {
                    MovementError::Script("actual crew journal cannot be independently audited")
                })?;
            reports.push(CrewDutyAudit {
                employee: journal.employee,
                train: journal.train,
                assignment: journal.assignment,
                checked_by,
                report,
            });
        }
    }
    Ok(reports)
}

fn stopped_at(progress: &RunProgress, after: usize) -> bool {
    progress
        .states
        .get(after)
        .is_some_and(|state| matches!(state, Progress::Exited(_)))
        && progress.states[after + 1..]
            .iter()
            .all(|state| matches!(state, Progress::Pending))
}

fn advance_duty(
    duties: &mut DutyState,
    crews: &BoundCrews,
    index: usize,
    activity: usize,
    key: EventKey,
) -> Result<(), MovementError> {
    let crew = crews.coverage.get(index).ok_or(MovementError::Snapshot)?;
    let call = crews
        .calls
        .iter()
        .find(|call| call.train == crew.train && call.job.id == crew.assignment)
        .ok_or(MovementError::Snapshot)?;
    let next = call.job.duty.suffix.get(activity);
    for employee in [crew.engineer, crew.conductor] {
        if activity == 0 {
            if duties
                .journals
                .iter()
                .any(|row| row.employee == employee && row.assignment == crew.assignment)
            {
                return Err(MovementError::Snapshot);
            }
            let employee_facts = crews
                .employees
                .iter()
                .find(|row| row.id == employee)
                .ok_or(MovementError::Script("actual crew employee is absent"))?;
            let history = history_for_report(employee_facts, duties, key.t, call.job.origin)?;
            duties.journals.push(CrewDutyJournal {
                employee,
                train: crew.train,
                assignment: crew.assignment,
                report_terminal: call.job.origin,
                release_terminal: call.job.destination,
                reported_by: key,
                released_by: None,
                history,
                closed: Vec::new(),
                open: Some(CrewOpenActivity {
                    activity: next.ok_or(MovementError::Snapshot)?.activity,
                    from: key.t,
                    opened_by: key,
                }),
            });
        } else {
            let journal = duties
                .journals
                .iter_mut()
                .find(|row| row.employee == employee && row.assignment == crew.assignment)
                .ok_or(MovementError::Snapshot)?;
            let open = journal.open.take().ok_or(MovementError::Snapshot)?;
            let expected = call
                .job
                .duty
                .suffix
                .get(activity - 1)
                .ok_or(MovementError::Snapshot)?;
            if journal.closed.len() != activity - 1
                || journal.released_by.is_some()
                || open.from != expected.from
                || open.activity != expected.activity
                || key.t != expected.to
                || open.from >= key.t
            {
                return Err(MovementError::Snapshot);
            }
            journal.closed.push(CrewDutyActivity {
                record: ActivityRecord {
                    from: open.from,
                    to: key.t,
                    activity: open.activity,
                },
                opened_by: open.opened_by,
                closed_by: key,
            });
            if let Some(next) = next {
                journal.open = Some(CrewOpenActivity {
                    activity: next.activity,
                    from: key.t,
                    opened_by: key,
                });
            } else {
                journal.released_by = Some(key);
            }
        }
    }
    Ok(())
}

impl MovementReplay {
    /// Execute admitted whole-run crew work as real Crew-phase transactions.
    /// The ordinary factual entry guard remains authoritative, including at
    /// zero-preparation reports whose same-tick movement precedes Crew phase.
    pub fn with_crew_duties(
        script: MovementScript,
        options: ReplayOptions,
        guards: ReplayGuards,
    ) -> Result<Self, MovementError> {
        Self::assemble_named(
            script,
            options.switches,
            options.handoffs,
            options.possessions,
            options.departures,
            options.operating_plan,
            guards,
            None,
            true,
            CrewDutyProgram::default(),
        )
    }

    pub fn with_named_crew_duties(
        script: MovementScript,
        options: ReplayOptions,
        guards: ReplayGuards,
        assignments: Vec<TrainCrewAssignment>,
    ) -> Result<Self, MovementError> {
        Self::assemble_named(
            script,
            options.switches,
            options.handoffs,
            options.possessions,
            options.departures,
            options.operating_plan,
            guards,
            Some(assignments),
            true,
            CrewDutyProgram::default(),
        )
    }

    pub fn restore_with_crew_duties(
        script: MovementScript,
        options: ReplayOptions,
        guards: ReplayGuards,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::with_crew_duties(script, options, guards)?.restore_prefix(bytes, digest)
    }

    pub fn restore_with_named_crew_duties(
        script: MovementScript,
        options: ReplayOptions,
        guards: ReplayGuards,
        assignments: Vec<TrainCrewAssignment>,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::with_named_crew_duties(script, options, guards, assignments)?
            .restore_prefix(bytes, digest)
    }

    /// Execute a checked sequence of complete crews on the same train. Every
    /// handover is inside an admitted dwell, with the incoming pair already
    /// reported at the stop. No transport to that stop is inferred.
    pub fn with_crew_reliefs(
        script: MovementScript,
        options: ReplayOptions,
        guards: ReplayGuards,
        reliefs: Vec<CrewRelief>,
        assignments: Option<Vec<TrainCrewAssignment>>,
    ) -> Result<Self, MovementError> {
        Self::with_crew_program(
            script,
            options,
            guards,
            CrewDutyProgram {
                reliefs,
                transports: Vec::new(),
                release_transports: Vec::new(),
            },
            assignments,
        )
    }

    /// Execute explicit relief and its authored road transport. A transported
    /// pair reports at its actual depot, performs duty during the journey and
    /// commits its arrival before preparation and takeover at the train.
    pub fn with_crew_program(
        script: MovementScript,
        options: ReplayOptions,
        guards: ReplayGuards,
        program: CrewDutyProgram,
        assignments: Option<Vec<TrainCrewAssignment>>,
    ) -> Result<Self, MovementError> {
        Self::assemble_named(
            script,
            options.switches,
            options.handoffs,
            options.possessions,
            options.departures,
            options.operating_plan,
            guards,
            assignments,
            true,
            program,
        )
    }

    pub fn restore_with_crew_program(
        script: MovementScript,
        options: ReplayOptions,
        guards: ReplayGuards,
        program: CrewDutyProgram,
        assignments: Option<Vec<TrainCrewAssignment>>,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::with_crew_program(script, options, guards, program, assignments)?
            .restore_prefix(bytes, digest)
    }

    pub fn restore_with_crew_reliefs(
        script: MovementScript,
        options: ReplayOptions,
        guards: ReplayGuards,
        reliefs: Vec<CrewRelief>,
        assignments: Option<Vec<TrainCrewAssignment>>,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, MovementError> {
        Self::with_crew_reliefs(script, options, guards, reliefs, assignments)?
            .restore_prefix(bytes, digest)
    }

    pub fn crew_reliefs(&self) -> Result<Vec<CrewReliefEvent>, MovementError> {
        Ok(self
            .crew_duty_state()?
            .map_or_else(Vec::new, |state| state.reliefs))
    }

    /// Only departed transports appear; an uncommitted arrival remains None.
    pub fn crew_transports(&self) -> Result<Vec<CrewTransportEvent>, MovementError> {
        Ok(self
            .crew_duty_state()?
            .map_or_else(Vec::new, |state| state.transports))
    }

    /// Actual journeys after required work. A handover alone is not release;
    /// departure and arrival appear only at their committed Crew transactions.
    pub fn crew_release_transports(&self) -> Result<Vec<CrewTransportEvent>, MovementError> {
        Ok(self
            .crew_duty_state()?
            .map_or_else(Vec::new, |state| state.release_transports))
    }

    pub(super) fn check_committed_relief(
        &self,
        run: usize,
        step: usize,
    ) -> Result<(), MovementError> {
        let Some(crews) = &self.crews else {
            return Ok(());
        };
        let Some(segment) = crews
            .segments
            .iter()
            .find(|segment| segment.run == run && segment.first <= step && step <= segment.last)
        else {
            return Err(MovementError::Snapshot);
        };
        if let Some(index) = segment.incoming {
            let required = &crews.reliefs[index];
            let state = self.crew_duty_state()?.ok_or(MovementError::Snapshot)?;
            if !state.reliefs.iter().any(|event| {
                event.train == required.input.train
                    && event.outgoing == required.input.outgoing
                    && event.incoming == required.input.incoming
                    && event.committed_by.t == required.input.at
            }) {
                return Err(MovementError::Script(
                    "train cannot depart before its actual crew handover",
                ));
            }
        }
        Ok(())
    }

    fn crew_duty_state(&self) -> Result<Option<DutyState>, MovementError> {
        self.crew_duties
            .as_ref()
            .map(|_| {
                DutyState::decode(
                    self.scheduler
                        .record(self.crew_duty_key)
                        .ok_or(MovementError::Snapshot)?,
                )
            })
            .transpose()
    }

    pub fn crew_duty_journals(&self) -> Result<Option<Vec<CrewDutyJournal>>, MovementError> {
        Ok(self.crew_duty_state()?.map(|state| state.journals))
    }

    pub fn crew_duty_audits(&self) -> Result<Option<Vec<CrewDutyAudit>>, MovementError> {
        Ok(self.crew_duty_state()?.map(|state| state.audits))
    }

    /// Audit open intervals through an inclusive evaluation horizon after all
    /// events through that tick have been drained. This does not commit facts,
    /// close work, advance the frontier, or publish a future release.
    pub fn audit_crew_duties(&self, through: Tick) -> Result<Vec<CrewDutyAudit>, MovementError> {
        let Some(state) = self.crew_duty_state()? else {
            return Ok(Vec::new());
        };
        if self
            .scheduler
            .frontier()
            .last()
            .is_some_and(|last| last.t > through)
            || self
                .scheduler
                .next()
                .is_some_and(|(next, _)| next.t <= through)
        {
            return Err(MovementError::Script(
                "drain replay through the crew audit horizon",
            ));
        }
        audit(
            &state,
            self.crews.as_ref().ok_or(MovementError::Snapshot)?,
            through,
            None,
        )
    }

    pub(super) fn commit_crew_duty(
        &mut self,
        key: EventKey,
        index: u32,
    ) -> Result<Option<EventKey>, MovementError> {
        let plan = self.crew_duties.as_ref().ok_or(MovementError::Snapshot)?;
        let step = plan
            .steps
            .get(index as usize)
            .ok_or(MovementError::Snapshot)?;
        let crews = self.crews.as_ref().ok_or(MovementError::Snapshot)?;
        let crew = crews
            .coverage
            .get(step.run)
            .ok_or(MovementError::Snapshot)?;
        let call = crews
            .calls
            .iter()
            .find(|call| call.train == crew.train && call.job.id == crew.assignment)
            .ok_or(MovementError::Snapshot)?;
        let next = call.job.duty.suffix.get(step.activity);
        let transport = crews
            .transports
            .get(step.run)
            .ok_or(MovementError::Snapshot)?;
        if transport.is_some() && step.activity == 0 {
            // Starting the road journey is real work. Recheck its exact pair
            // before report, without changing legacy preparation semantics.
            crews.check_actual_assignment(step.run)?;
        }
        if key.phase != Phase::Crew || key.t != step.at || key.target != crew.train {
            return Err(MovementError::Snapshot);
        }
        let segment = crews
            .segments
            .get(step.run)
            .ok_or(MovementError::Snapshot)?;
        let run = self
            .script
            .runs
            .get(segment.run)
            .ok_or(MovementError::Snapshot)?;
        let progress = RunProgress::decode(
            self.scheduler
                .record(run.train)
                .ok_or(MovementError::Snapshot)?,
            run.steps.len(),
        )?;
        let mut duties = self.crew_duty_state()?.ok_or(MovementError::Snapshot)?;
        let release_tail = crews.release_transports[step.run]
            .is_some_and(|transport| step.activity >= transport.first_activity);
        if next.is_some_and(|row| row.activity == ActivityKind::Operating)
            && progress
                .states
                .get(segment.first)
                .is_none_or(|state| matches!(state, Progress::Pending))
        {
            return Err(MovementError::Script(
                "operating duty requires committed train entry",
            ));
        }
        if (next.is_none()
            || next.is_some_and(|row| {
                matches!(
                    row.activity,
                    ActivityKind::Securement
                        | ActivityKind::AdministrativeHandover
                        | ActivityKind::AwaitingTransport
                        | ActivityKind::DeadheadTowardRelease
                )
            }))
            && !(if release_tail && segment.outgoing.is_some() {
                release::handed_over(&duties, crews, step.run, key)
            } else if segment.outgoing.is_some() {
                stopped_at(&progress, segment.last)
            } else {
                progress
                    .states
                    .iter()
                    .all(|state| matches!(state, Progress::Cleared))
            })
        {
            return Err(MovementError::Script(
                "post-movement duty requires its actual stop or final rear clearance",
            ));
        }
        advance_duty(&mut duties, crews, step.run, step.activity, key)?;
        release::advance(&mut duties, crews, step.run, step.activity, key)?;
        if let Some(transport) = transport {
            if step.activity == 0 {
                if key.t != transport.depart
                    || duties.transports.iter().any(|event| {
                        event.train == transport.train && event.assignment == transport.assignment
                    })
                {
                    return Err(MovementError::Snapshot);
                }
                duties.transports.push(CrewTransportEvent {
                    train: crew.train,
                    assignment: crew.assignment,
                    engineer: crew.engineer,
                    conductor: crew.conductor,
                    origin: transport.origin,
                    destination: transport.destination,
                    departed_by: key,
                    arrived_by: None,
                });
            } else if step.activity == 1 {
                let event = duties
                    .transports
                    .iter_mut()
                    .find(|event| {
                        event.train == transport.train && event.assignment == transport.assignment
                    })
                    .ok_or(MovementError::Script(
                        "crew cannot arrive without its actual transport departure",
                    ))?;
                if key.t != transport.arrive
                    || event.departed_by.t != transport.depart
                    || event.arrived_by.is_some()
                    || event.engineer != crew.engineer
                    || event.conductor != crew.conductor
                    || event.origin != transport.origin
                    || event.destination != transport.destination
                {
                    return Err(MovementError::Snapshot);
                }
                event.arrived_by = Some(key);
            }
        }
        self.commit_duty_state(key, ReplayEvent::CrewDuty(index), duties)
    }

    pub(super) fn commit_crew_relief(
        &mut self,
        key: EventKey,
        index: u32,
    ) -> Result<Option<EventKey>, MovementError> {
        let crews = self.crews.as_ref().ok_or(MovementError::Snapshot)?;
        let relief = crews
            .reliefs
            .get(index as usize)
            .ok_or(MovementError::Snapshot)?;
        if key.phase != Phase::Crew || key.t != relief.input.at || key.target != relief.input.train
        {
            return Err(MovementError::Snapshot);
        }
        let run = self
            .script
            .runs
            .get(relief.run)
            .ok_or(MovementError::Snapshot)?;
        let progress = RunProgress::decode(
            self.scheduler
                .record(run.train)
                .ok_or(MovementError::Snapshot)?,
            run.steps.len(),
        )?;
        if !stopped_at(&progress, relief.input.after_step as usize) {
            return Err(MovementError::Script(
                "crew handover requires the actual stopped train at its relief point",
            ));
        }
        // Recheck the exact incoming pair against the independent actual roster
        // before either employee is released or control changes hands.
        crews.check_relief(index as usize)?;
        let outgoing = &crews.coverage[relief.outgoing];
        let incoming = &crews.coverage[relief.incoming];
        let outgoing_call = crews
            .calls
            .iter()
            .find(|call| call.train == outgoing.train && call.job.id == outgoing.assignment)
            .ok_or(MovementError::Snapshot)?;
        let incoming_call = crews
            .calls
            .iter()
            .find(|call| call.train == incoming.train && call.job.id == incoming.assignment)
            .ok_or(MovementError::Snapshot)?;
        let begin_operating = incoming_call
            .job
            .duty
            .suffix
            .iter()
            .position(|row| row.activity == ActivityKind::Operating)
            .ok_or(MovementError::Snapshot)?;
        let mut duties = self.crew_duty_state()?.ok_or(MovementError::Snapshot)?;
        if let Some(transport) = crews.transports[relief.incoming] {
            let arrived = duties.transports.iter().find(|event| {
                event.train == incoming.train
                    && event.assignment == incoming.assignment
                    && event.engineer == incoming.engineer
                    && event.conductor == incoming.conductor
                    && event.origin == transport.origin
                    && event.destination == transport.destination
                    && event.departed_by.t == transport.depart
                    && event
                        .arrived_by
                        .is_some_and(|at| at.t == transport.arrive && at < key)
            });
            if arrived.is_none() {
                return Err(MovementError::Script(
                    "transported relief crew has not actually arrived at the train",
                ));
            }
        }
        if duties
            .reliefs
            .iter()
            .any(|row| row.train == relief.input.train && row.after_step == relief.input.after_step)
        {
            return Err(MovementError::Snapshot);
        }
        advance_duty(
            &mut duties,
            crews,
            relief.outgoing,
            crews.release_transports[relief.outgoing]
                .map_or(outgoing_call.job.duty.suffix.len(), |row| {
                    row.first_activity
                }),
            key,
        )?;
        advance_duty(&mut duties, crews, relief.incoming, begin_operating, key)?;
        duties.reliefs.push(CrewReliefEvent {
            train: relief.input.train,
            after_step: relief.input.after_step,
            anchor: relief.anchor,
            outgoing: outgoing.assignment,
            incoming: incoming.assignment,
            outgoing_engineer: outgoing.engineer,
            outgoing_conductor: outgoing.conductor,
            incoming_engineer: incoming.engineer,
            incoming_conductor: incoming.conductor,
            committed_by: key,
        });
        if let Some(transport) = crews.release_transports[relief.outgoing] {
            release::advance(
                &mut duties,
                crews,
                relief.outgoing,
                transport.first_activity,
                key,
            )?;
        }
        self.commit_duty_state(key, ReplayEvent::CrewRelief(index), duties)
    }

    fn commit_duty_state(
        &mut self,
        key: EventKey,
        payload: ReplayEvent,
        mut duties: DutyState,
    ) -> Result<Option<EventKey>, MovementError> {
        let crews = self.crews.as_ref().ok_or(MovementError::Snapshot)?;
        // A violation is an actual finding, not an integrity fault. The
        // independent verifier never imports the proposal projection code.
        let reports = audit(&duties, crews, key.t, Some(key))?;
        duties.audits.extend(reports);
        let due = due::requests(&duties, crews, key, payload)?;
        let mut state = self.state()?;
        state.events = state.events.checked_add(1).ok_or(MovementError::Overflow)?;
        let writes = BTreeMap::from([
            (self.state_key, state.encode()),
            (self.crew_duty_key, duties.encode()?),
        ]);
        Ok(self.scheduler.dispatch(
            |view, txn| {
                if view.key() != key || *view.payload() != payload {
                    return Err(KernelFault::StaleBoundary);
                }
                for (&target, bytes) in &writes {
                    txn.write(target, bytes.clone());
                }
                for request in &due {
                    txn.schedule(request.clone());
                }
                Ok(())
            },
            |_, txn| {
                if txn.writes().eq(writes
                    .iter()
                    .map(|(&target, bytes)| (target, bytes.as_slice())))
                    && txn.observations().is_empty()
                    && txn.usage().is_empty()
                    && txn.scheduled() == due.as_slice()
                {
                    Ok(())
                } else {
                    Err(KernelFault::InvariantBreach { po: 19, at: key })
                }
            },
        )?)
    }
}
