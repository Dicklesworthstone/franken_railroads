//! Whole-run crew calls for fixed-timetable replay. The proposal chooses the
//! pair. Entry uses the same employees and independently supplied roster facts.
use super::{MovementError, MovementScript, RunStep, TrainRun, wire};
use crate::{EntityKey, Tick};
use frr_core::{
    ContentHash,
    key::{RailroadId, UnitId},
    service::AssignmentRef,
};
use frr_crew::{
    hos::{ActivityKind, EmployeeDeadlines, EmployeeRef, HosRegime},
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

#[derive(Clone, Debug)]
pub struct CrewCoverage {
    pub train: EntityKey,
    pub operating_carrier: RailroadId,
    pub assignment: AssignmentRef,
    pub engineer: EmployeeRef,
    pub conductor: EmployeeRef,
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
}

impl CrewMovementPlan {
    fn check_route(
        &self,
        run: &TrainRun,
        job: &CrewJob,
    ) -> Result<(Tick, Tick, Tick), MovementError> {
        let first = run
            .steps
            .first()
            .ok_or(MovementError::Script("empty crew route"))?;
        let last = run
            .steps
            .last()
            .ok_or(MovementError::Script("empty crew route"))?;
        if job.operating_carrier != run.railroad {
            return Err(MovementError::Script(
                "crew operating carrier differs from physical run",
            ));
        }
        if self.terminals.get(&first.from) != Some(&job.origin)
            || self.terminals.get(&last.to) != Some(&job.destination)
        {
            return Err(MovementError::Script(
                "crew terminals disagree with physical route",
            ));
        }
        for step in &run.steps {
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
        let mut covered = first.enter;
        for record in records {
            if record.activity == ActivityKind::Operating
                && record.from <= covered
                && covered < record.to
            {
                covered = record.to;
            }
        }
        let secure = records.iter().any(|row| {
            row.activity == ActivityKind::Securement && row.from >= last.clear && row.from < row.to
        });
        if covered < last.clear || !secure {
            return Err(MovementError::Script(
                "crew duty must cover movement through rear clearance and securement",
            ));
        }
        Ok((
            first.enter,
            last.clear,
            records
                .last()
                .ok_or(MovementError::Script("empty crew duty"))?
                .to,
        ))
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
        self.bind_assignments(script, previous, None)
    }

    pub(super) fn bind_named(
        self,
        script: &MovementScript,
        previous: ContentHash,
        assignments: Vec<TrainCrewAssignment>,
    ) -> Result<BoundCrews, MovementError> {
        self.bind_assignments(script, previous, Some(assignments))
    }

    fn bind_assignments(
        mut self,
        script: &MovementScript,
        previous: ContentHash,
        assignments: Option<Vec<TrainCrewAssignment>>,
    ) -> Result<BoundCrews, MovementError> {
        self.employees.sort_by_key(|employee| employee.id);
        if let Some(truth) = &mut self.actual_employees {
            truth.sort_by_key(|employee| employee.id);
        }
        self.regimes
            .sort_by_key(|regime| (regime.id, regime.version));
        self.calls
            .sort_by_key(|c| (c.job.call_at, c.job.id, c.train));
        let mut digest = self.input_digest(previous)?;
        let named = assignments
            .map(|rows| {
                let count = rows.len();
                let by_train: BTreeMap<_, _> =
                    rows.into_iter().map(|row| (row.train, row)).collect();
                if by_train.len() != count || count != self.calls.len() {
                    return Err(MovementError::Script(
                        "one named crew assignment required per call",
                    ));
                }
                for call in &self.calls {
                    let assignment = by_train.get(&call.train).ok_or(MovementError::Script(
                        "missing or foreign named crew assignment",
                    ))?;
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
            if booked.contains_key(&call.train) || !jobs.insert(call.job.id) {
                return Err(MovementError::Script("duplicate crew job or train"));
            }
            let (operate_from, operate_until, release) = self.check_route(run, &call.job)?;
            let (engineer, conductor, deadlines) = if let Some(named) = &named {
                let assignment = named
                    .get(&call.train)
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
                call.train,
                (
                    CrewCoverage {
                        train: call.train,
                        operating_carrier: run.railroad,
                        assignment: call.job.id,
                        engineer,
                        conductor,
                        operate_from,
                        operate_until,
                        release,
                        deadlines,
                    },
                    truth,
                ),
            );
        }
        let mut coverage = Vec::with_capacity(script.runs.len());
        let mut actual = Vec::with_capacity(script.runs.len());
        for run in &script.runs {
            let (pair, check) = booked
                .remove(&run.train)
                .ok_or(MovementError::Script("missing train crew call"))?;
            coverage.push(pair);
            actual.push(check);
        }
        Ok(BoundCrews {
            digest,
            coverage,
            actual,
            employees: actual_employees,
            regimes: self.regimes,
            calls: self.calls,
        })
    }
}

impl BoundCrews {
    pub(super) fn check_entry(
        &self,
        index: usize,
        run: &TrainRun,
        step: &RunStep,
        at: Tick,
    ) -> Result<(), MovementError> {
        let crew = self.coverage.get(index).ok_or(MovementError::Snapshot)?;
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
            || step.clear > crew.operate_until
            || deadlines.is_empty()
            || deadlines.iter().any(|employee| {
                employee.operating.is_none_or(|end| end < step.clear)
                    || employee.final_release < crew.release
            })
        {
            return Err(MovementError::Script("entry exceeds named crew coverage"));
        }
        Ok(())
    }
}
