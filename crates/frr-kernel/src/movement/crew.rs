//! Whole-run crew calls for fixed-timetable replay. The proposal chooses the
//! pair. Entry uses the same employees and independently supplied roster facts.
use super::crew_release::{self, BoundReleaseTransport};
use super::crew_relief::{self, BoundCrewRelief, CrewRelief, CrewSegment};
use super::{
    CrewDutyProgram, CrewTransport, MovementError, MovementScript, RunStep, TrainRun,
    crew_transport, wire,
};
use crate::{EntityKey, Tick};
use frr_core::{
    ContentHash,
    key::{RailroadId, UnitId},
    service::AssignmentRef,
};
use frr_crew::{
    hos::synthetic::{ActivityKind, EmployeeDeadlines, EmployeeRef, HosRegime},
    roster::{CallOutcome, CrewJob, Employee, NamedRefusal, Role, Roster},
};
use frr_net_schema::AnchorId;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CrewDistrict {
    pub territory: u32,
    pub jurisdiction: u32,
}

#[derive(Clone, Debug)]
pub struct TrainCrewJob {
    pub train: EntityKey,
    pub job: CrewJob,
}

/// An already selected complete crew for one exact issued job. Replay checks
/// these employees against both proposal and entry facts; it never substitutes
/// another pair when the caller supplies named assignments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrainCrewAssignment {
    pub train: EntityKey,
    pub assignment: AssignmentRef,
    pub engineer: EmployeeRef,
    pub conductor: EmployeeRef,
}

#[derive(Clone, Debug)]
pub struct CrewMovementPlan {
    pub employees: Vec<Employee>,
    /// When present, the evaluator uses these facts for the named crew.
    pub actual_employees: Option<Vec<Employee>>,
    pub regimes: Vec<HosRegime>,
    pub terminals: BTreeMap<AnchorId, u32>,
    pub districts: BTreeMap<UnitId, CrewDistrict>,
    pub calls: Vec<TrainCrewJob>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrewCoverage {
    pub train: EntityKey,
    pub operating_carrier: RailroadId,
    pub assignment: AssignmentRef,
    pub engineer: EmployeeRef,
    pub conductor: EmployeeRef,
    pub first_step: u32,
    pub last_step: u32,
    pub operate_from: Tick,
    pub operate_until: Tick,
    pub release: Tick,
    pub deadlines: Vec<EmployeeDeadlines>,
}

pub(super) struct BoundCrews {
    pub(super) digest: ContentHash,
    pub(super) coverage: Vec<CrewCoverage>,
    actual: Vec<Result<Vec<EmployeeDeadlines>, NamedRefusal>>,
    // Preserve the original factual cut. The private roster below advances
    // through future proposals and is never a source for execution journals.
    pub(super) employees: Vec<Employee>,
    pub(super) regimes: Vec<HosRegime>,
    pub(super) calls: Vec<TrainCrewJob>,
    pub(super) segments: Vec<CrewSegment>,
    pub(super) reliefs: Vec<BoundCrewRelief>,
    pub(super) transports: Vec<Option<CrewTransport>>,
    pub(super) release_transports: Vec<Option<BoundReleaseTransport>>,
}

impl CrewMovementPlan {
    fn check_route(
        &self,
        run: &TrainRun,
        job: &CrewJob,
        segment: &CrewSegment,
        reliefs: &[CrewRelief],
        transport: Option<&CrewTransport>,
        release_transport: Option<&BoundReleaseTransport>,
    ) -> Result<(Tick, Tick, Tick), MovementError> {
        let first = run
            .steps
            .get(segment.first)
            .ok_or(MovementError::Script("empty crew route"))?;
        let last = run
            .steps
            .get(segment.last)
            .ok_or(MovementError::Script("empty crew route"))?;
        if job.operating_carrier != run.railroad {
            return Err(MovementError::Script(
                "crew operating carrier differs from physical run",
            ));
        }
        let operating_origin = transport.map_or(job.origin, |row| row.destination);
        let operating_destination =
            release_transport.map_or(job.destination, |row| row.input.origin);
        if self.terminals.get(&first.from) != Some(&operating_origin)
            || self.terminals.get(&last.to) != Some(&operating_destination)
        {
            return Err(MovementError::Script(
                "crew terminals disagree with physical route",
            ));
        }
        let operate_from = segment
            .incoming
            .map_or(first.enter, |index| reliefs[index].at);
        let operate_until = if segment.outgoing.is_some() {
            last.exit
        } else {
            last.clear
        };
        // The incoming crew also needs qualifications on any approach track
        // still occupied by its train's tail at the handover.
        for step in run.steps[..=segment.last]
            .iter()
            .filter(|step| step.clear > operate_from)
        {
            let district = self.districts.get(&step.unit).ok_or(MovementError::Script(
                "missing crew district for occupied track",
            ))?;
            if !job.territories.contains(&district.territory)
                || !job.jurisdictions.contains(&district.jurisdiction)
            {
                return Err(MovementError::Script("crew job omits an occupied district"));
            }
        }
        // Roster admission checks contiguous, positive half-open duty records.
        // Require the whole train movement, including stops and final rear
        // clearance, followed by securement and any authored work before release.
        let records = &job.duty.suffix;
        let mut covered = operate_from;
        for record in records {
            if record.activity == ActivityKind::Operating
                && record.from <= covered
                && covered < record.to
            {
                covered = record.to;
            }
        }
        let secure = records.iter().any(|row| {
            row.activity == ActivityKind::Securement
                && row.from >= operate_until
                && row.from < row.to
        });
        if covered < operate_until || !secure {
            return Err(MovementError::Script(
                "crew duty must cover movement through rear clearance and securement",
            ));
        }
        let release = records
            .last()
            .ok_or(MovementError::Script("empty crew duty"))?
            .to;
        if segment.outgoing.is_some_and(|index| {
            release_transport.map_or(release, |row| row.ready) != reliefs[index].at
        }) {
            return Err(MovementError::Script(
                "outgoing crew must complete securement and handover at relief",
            ));
        }
        if segment.incoming.is_some()
            && records
                .get(usize::from(transport.is_some()))
                .is_none_or(|row| {
                    row.activity != ActivityKind::OtherMandatoryService
                        || row.from >= operate_from
                        || row.to != operate_from
                })
        {
            return Err(MovementError::Script(
                "incoming relief crew must report and prepare before handover",
            ));
        }
        Ok((operate_from, operate_until, release))
    }

    fn input_digest(&self, previous: ContentHash) -> Result<ContentHash, MovementError> {
        let mut bytes = b"frr-kernel/crew-replay/v1\0".to_vec();
        bytes.extend(previous.to_bytes());
        // Fixed serde structs, enums, ordered arrays and integer clocks only.
        let encode = || MovementError::Script("unencodable crew inputs");
        wire::write_blob(
            &mut bytes,
            &serde_json::to_vec(&(&self.employees, &self.actual_employees, &self.regimes))
                .map_err(|_| encode())?,
        );
        wire::write_len(&mut bytes, self.terminals.len());
        for (anchor, terminal) in &self.terminals {
            bytes.extend(anchor.to_bytes());
            bytes.extend(terminal.to_be_bytes());
        }
        wire::write_len(&mut bytes, self.districts.len());
        for (unit, district) in &self.districts {
            bytes.extend(unit.to_bytes());
            bytes.extend(district.territory.to_be_bytes());
            bytes.extend(district.jurisdiction.to_be_bytes());
        }
        wire::write_len(&mut bytes, self.calls.len());
        for call in &self.calls {
            bytes.extend(call.train.to_bytes());
            wire::write_blob(
                &mut bytes,
                &serde_json::to_vec(&call.job).map_err(|_| encode())?,
            );
        }
        Ok(ContentHash::hash(&bytes))
    }

    pub(super) fn bind(
        self,
        script: &MovementScript,
        previous: ContentHash,
    ) -> Result<BoundCrews, MovementError> {
        self.bind_assignments(script, previous, None, CrewDutyProgram::default())
    }

    pub(super) fn bind_named(
        self,
        script: &MovementScript,
        previous: ContentHash,
        assignments: Vec<TrainCrewAssignment>,
    ) -> Result<BoundCrews, MovementError> {
        self.bind_assignments(
            script,
            previous,
            Some(assignments),
            CrewDutyProgram::default(),
        )
    }

    pub(super) fn bind_program(
        self,
        script: &MovementScript,
        previous: ContentHash,
        assignments: Option<Vec<TrainCrewAssignment>>,
        program: CrewDutyProgram,
    ) -> Result<BoundCrews, MovementError> {
        self.bind_assignments(script, previous, assignments, program)
    }

    fn bind_assignments(
        mut self,
        script: &MovementScript,
        previous: ContentHash,
        assignments: Option<Vec<TrainCrewAssignment>>,
        program: CrewDutyProgram,
    ) -> Result<BoundCrews, MovementError> {
        let CrewDutyProgram {
            mut reliefs,
            mut transports,
            mut release_transports,
        } = program;
        self.employees.sort_by_key(|employee| employee.id);
        if let Some(truth) = &mut self.actual_employees {
            truth.sort_by_key(|employee| employee.id);
        }
        self.regimes
            .sort_by_key(|regime| (regime.id, regime.version));
        self.calls
            .sort_by_key(|c| (c.job.call_at, c.job.id, c.train));
        let segments = crew_relief::segments(script, &self.calls, &mut reliefs)?;
        let transports_by_assignment =
            crew_transport::bind(&self, script, &segments, &reliefs, &mut transports)?;
        let release_by_assignment =
            crew_release::bind(&self, script, &segments, &reliefs, &mut release_transports)?;
        let mut digest = self.input_digest(previous)?;
        let named =
            assignments
                .map(|rows| {
                    let count = rows.len();
                    let by_train: BTreeMap<_, _> = rows
                        .into_iter()
                        .map(|row| ((row.train, row.assignment), row))
                        .collect();
                    if by_train.len() != count || count != self.calls.len() {
                        return Err(MovementError::Script(
                            "one named crew assignment required per call",
                        ));
                    }
                    for call in &self.calls {
                        let assignment = by_train.get(&(call.train, call.job.id)).ok_or(
                            MovementError::Script("missing or foreign named crew assignment"),
                        )?;
                        if assignment.assignment != call.job.id {
                            return Err(MovementError::Script(
                                "named crew assignment differs from issued job",
                            ));
                        }
                    }
                    // Keep the unnamed path's identity unchanged. Named mode binds
                    // the exact choices even when first-out would pick those same
                    // employees, so restoring cannot silently switch policies.
                    let mut bytes = b"frr-kernel/named-crew-replay/v1\0".to_vec();
                    bytes.extend_from_slice(digest.as_bytes());
                    wire::write_len(&mut bytes, by_train.len());
                    for assignment in by_train.values() {
                        bytes.extend_from_slice(&assignment.train.to_bytes());
                        bytes.extend_from_slice(&assignment.assignment.to_bytes());
                        bytes.extend_from_slice(&assignment.engineer.to_bytes());
                        bytes.extend_from_slice(&assignment.conductor.to_bytes());
                    }
                    digest = ContentHash::hash(&bytes);
                    Ok(by_train)
                })
                .transpose()?;
        if !reliefs.is_empty() {
            let mut bytes = b"frr-kernel/crew-relief-plan/v1\0".to_vec();
            bytes.extend(digest.to_bytes());
            wire::write_len(&mut bytes, reliefs.len());
            for row in &reliefs {
                bytes.extend(row.train.to_bytes());
                bytes.extend(row.after_step.to_be_bytes());
                bytes.extend(row.outgoing.to_bytes());
                bytes.extend(row.incoming.to_bytes());
                bytes.extend(row.at.get().to_be_bytes());
            }
            digest = ContentHash::hash(&bytes);
        }
        if !transports.is_empty() {
            let mut bytes = b"frr-kernel/crew-transport-plan/v1\0".to_vec();
            bytes.extend(digest.to_bytes());
            wire::write_len(&mut bytes, transports.len());
            for row in &transports {
                bytes.extend(row.train.to_bytes());
                bytes.extend(row.assignment.to_bytes());
                bytes.extend(row.origin.to_be_bytes());
                bytes.extend(row.destination.to_be_bytes());
                bytes.extend(row.depart.get().to_be_bytes());
                bytes.extend(row.arrive.get().to_be_bytes());
            }
            digest = ContentHash::hash(&bytes);
        }
        if !release_transports.is_empty() {
            let mut bytes = b"frr-kernel/crew-release-transport-plan/v1\0".to_vec();
            bytes.extend(digest.to_bytes());
            wire::write_len(&mut bytes, release_transports.len());
            for row in &release_transports {
                bytes.extend(row.train.to_bytes());
                bytes.extend(row.assignment.to_bytes());
                bytes.extend(row.origin.to_be_bytes());
                bytes.extend(row.destination.to_be_bytes());
                bytes.extend(row.depart.get().to_be_bytes());
                bytes.extend(row.arrive.get().to_be_bytes());
            }
            digest = ContentHash::hash(&bytes);
        }
        let employees = std::mem::take(&mut self.employees);
        let actual_employees = self
            .actual_employees
            .take()
            .unwrap_or_else(|| employees.clone());
        let mut proposed = Roster::new(employees).map_err(MovementError::CrewRoster)?;
        let mut actual =
            Roster::new(actual_employees.clone()).map_err(MovementError::CrewRoster)?;
        let by_train: BTreeMap<_, _> = script.runs.iter().map(|run| (run.train, run)).collect();
        let mut booked = BTreeMap::new();
        let mut jobs = BTreeSet::new();
        for call in &self.calls {
            let run = by_train
                .get(&call.train)
                .ok_or(MovementError::Script("unknown train in crew call"))?;
            if booked.contains_key(&(call.train, call.job.id)) || !jobs.insert(call.job.id) {
                return Err(MovementError::Script("duplicate crew job or train"));
            }
            let segment = segments
                .iter()
                .find(|row| row.train == call.train && row.assignment == call.job.id)
                .ok_or(MovementError::Snapshot)?;
            let (operate_from, operate_until, release) = self.check_route(
                run,
                &call.job,
                segment,
                &reliefs,
                transports_by_assignment.get(&(call.train, call.job.id)),
                release_by_assignment.get(&(call.train, call.job.id)),
            )?;
            let (engineer, conductor, deadlines) = if let Some(named) = &named {
                let assignment = named
                    .get(&(call.train, call.job.id))
                    .ok_or(MovementError::Script("missing named crew assignment"))?;
                let members = [
                    (Role::Engineer, assignment.engineer),
                    (Role::Conductor, assignment.conductor),
                ];
                let deadlines = proposed
                    .assign_named_detailed(&call.job, &members, &self.regimes)
                    .map_err(|refusal| MovementError::CrewProposal {
                        train: call.train,
                        member: refusal.member,
                        reason: refusal.reason,
                    })?;
                (assignment.engineer, assignment.conductor, deadlines)
            } else {
                match proposed
                    .assign(&call.job, &self.regimes)
                    .map_err(MovementError::CrewRoster)?
                {
                    CallOutcome::Call {
                        engineer,
                        conductor,
                        deadlines,
                    } => (engineer, conductor, deadlines),
                    CallOutcome::Hold { rejections } => {
                        return Err(MovementError::CrewHold {
                            train: call.train,
                            candidates: rejections,
                        });
                    }
                }
            };
            let members = [(Role::Engineer, engineer), (Role::Conductor, conductor)];
            let truth = actual.assign_named_detailed(&call.job, &members, &self.regimes);
            booked.insert(
                (call.train, call.job.id),
                (
                    CrewCoverage {
                        train: call.train,
                        operating_carrier: run.railroad,
                        assignment: call.job.id,
                        engineer,
                        conductor,
                        first_step: segment.first as u32,
                        last_step: segment.last as u32,
                        operate_from,
                        operate_until,
                        release,
                        deadlines,
                    },
                    truth,
                ),
            );
        }
        let mut coverage = Vec::with_capacity(segments.len());
        let mut actual = Vec::with_capacity(segments.len());
        for segment in &segments {
            let (pair, check) = booked
                .remove(&(segment.train, segment.assignment))
                .ok_or(MovementError::Script("missing train crew call"))?;
            coverage.push(pair);
            actual.push(check);
        }
        let reliefs = crew_relief::bind(script, &segments, reliefs)?;
        for relief in &reliefs {
            let outgoing = &coverage[relief.outgoing];
            let incoming = &coverage[relief.incoming];
            if [outgoing.engineer, outgoing.conductor]
                .into_iter()
                .any(|employee| [incoming.engineer, incoming.conductor].contains(&employee))
            {
                return Err(MovementError::Script(
                    "relief requires a distinct complete incoming crew",
                ));
            }
        }
        let transports = segments
            .iter()
            .map(|segment| {
                transports_by_assignment
                    .get(&(segment.train, segment.assignment))
                    .copied()
            })
            .collect();
        let release_transports = segments
            .iter()
            .map(|segment| {
                release_by_assignment
                    .get(&(segment.train, segment.assignment))
                    .copied()
            })
            .collect();
        Ok(BoundCrews {
            digest,
            coverage,
            actual,
            employees: actual_employees,
            regimes: self.regimes,
            calls: self.calls,
            segments,
            reliefs,
            transports,
            release_transports,
        })
    }
}

impl BoundCrews {
    pub(super) fn check_entry(
        &self,
        run_index: usize,
        step_index: usize,
        run: &TrainRun,
        step: &RunStep,
        at: Tick,
    ) -> Result<(), MovementError> {
        let index = self
            .segments
            .iter()
            .position(|segment| {
                segment.run == run_index
                    && segment.first <= step_index
                    && step_index <= segment.last
            })
            .ok_or(MovementError::Snapshot)?;
        let crew = self.coverage.get(index).ok_or(MovementError::Snapshot)?;
        let stop = step.clear.min(crew.operate_until);
        let deadlines = self
            .actual
            .get(index)
            .ok_or(MovementError::Snapshot)?
            .as_ref()
            .map_err(|refusal| MovementError::CrewEntry {
                train: run.train,
                member: refusal.member,
                reason: refusal.reason.clone(),
            })?;
        if crew.train != run.train
            || crew.operating_carrier != run.railroad
            || at != step.enter
            || at < crew.operate_from
            || step.exit > crew.operate_until
            || deadlines.is_empty()
            || deadlines.iter().any(|employee| {
                employee.operating.is_none_or(|end| end < stop)
                    || employee.final_release < crew.release
            })
        {
            return Err(MovementError::Script("entry exceeds named crew coverage"));
        }
        Ok(())
    }

    pub(super) fn check_relief(&self, index: usize) -> Result<(), MovementError> {
        let relief = self.reliefs.get(index).ok_or(MovementError::Snapshot)?;
        self.check_actual_assignment(relief.incoming)
    }

    pub(super) fn check_actual_assignment(&self, index: usize) -> Result<(), MovementError> {
        let crew = self.coverage.get(index).ok_or(MovementError::Snapshot)?;
        let deadlines = self
            .actual
            .get(index)
            .ok_or(MovementError::Snapshot)?
            .as_ref()
            .map_err(|refusal| MovementError::CrewEntry {
                train: crew.train,
                member: refusal.member,
                reason: refusal.reason.clone(),
            })?;
        if deadlines.is_empty()
            || deadlines.iter().any(|employee| {
                employee.operating.is_none_or(|at| at < crew.operate_until)
                    || employee.final_release < crew.release
            })
        {
            return Err(MovementError::Script(
                "incoming crew cannot cover the relief assignment",
            ));
        }
        Ok(())
    }
}
