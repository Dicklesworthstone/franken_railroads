//! Finite crew commitments with exact employee identities. Inserting a job
//! must preserve every earlier and later call, including its location, rest,
//! qualifications and full duty. Timing search belongs to the caller; this
//! calendar checks one proposed time through the existing roster predicate.

use crate::{
    hos::synthetic::{EmployeeRef, HosRegime},
    roster::{CallOutcome, CrewJob, Employee, NamedRefusal, Role, Roster, RosterError, eligible},
};
use frr_core::{service::AssignmentRef, time::Tick};
use std::{collections::BTreeMap, fmt};

#[derive(Clone, Debug)]
pub struct CrewAssignment {
    pub job: CrewJob,
    pub engineer: EmployeeRef,
    pub conductor: EmployeeRef,
}

impl CrewAssignment {
    fn order(&self) -> (Tick, AssignmentRef) {
        (self.job.call_at, self.job.id)
    }

    fn members(&self) -> [(Role, EmployeeRef); 2] {
        [
            (Role::Engineer, self.engineer),
            (Role::Conductor, self.conductor),
        ]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CalendarError {
    Roster(RosterError),
    InvalidRegimes,
    DuplicateAssignment(AssignmentRef),
    BatchSize {
        jobs: usize,
        maximum: usize,
    },
    SearchExhausted {
        pair_checks: usize,
    },
    Commitment {
        assignment: AssignmentRef,
        refusal: NamedRefusal,
    },
}

impl fmt::Display for CalendarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "crew calendar: {self:?}")
    }
}
impl std::error::Error for CalendarError {}

#[derive(Clone, Debug)]
pub struct CrewCalendar {
    employees: Vec<Employee>,
    regimes: Vec<HosRegime>,
    assignments: Vec<CrewAssignment>,
}

/// Bound recursive choice depth independently of the number of existing calls.
pub const MAX_BATCH_JOBS: usize = 16;

#[derive(Clone, Copy)]
enum BatchCall<'a> {
    Fixed(&'a CrewAssignment),
    New(&'a CrewJob),
}

impl BatchCall<'_> {
    fn order(self) -> (Tick, AssignmentRef) {
        match self {
            Self::Fixed(assignment) => assignment.order(),
            Self::New(job) => (job.call_at, job.id),
        }
    }
}

/// One deterministic pair-choice budget shared by related batch previews.
///
/// Every attempted named pair consumes one check, including ineligible pairs
/// and branches that later fail. Existing fixed calls consume no choices.
/// Previews retain the consumed budget on both success and failure; an exhausted
/// budget cannot be reused to turn an unfinished search into infeasibility.
#[derive(Debug)]
pub struct SearchBudget {
    limit: usize,
    checked: usize,
}

impl SearchBudget {
    /// Start an unused budget with the given total pair-choice allowance.
    pub const fn new(limit: usize) -> Self {
        Self { limit, checked: 0 }
    }

    /// Total pair choices attempted across every preview using this budget.
    pub const fn checked(&self) -> usize {
        self.checked
    }

    /// Pair choices still available before another attempt must refuse.
    pub const fn remaining(&self) -> usize {
        self.limit - self.checked
    }

    fn take(&mut self) -> Result<(), CalendarError> {
        if self.checked == self.limit {
            return Err(CalendarError::SearchExhausted {
                pair_checks: self.checked,
            });
        }
        self.checked += 1;
        Ok(())
    }
}

impl CrewCalendar {
    /// Admit the complete named calendar before any insertion is attempted.
    /// Input ordering has no effect; calls replay by (call time, assignment).
    pub fn new(
        mut employees: Vec<Employee>,
        mut regimes: Vec<HosRegime>,
        mut fixed: Vec<CrewAssignment>,
    ) -> Result<Self, CalendarError> {
        employees.sort_by_key(|employee| employee.id);
        regimes.sort_by_key(|regime| (regime.id, regime.version));
        if regimes.is_empty()
            || regimes.windows(2).any(|pair| pair[0].id == pair[1].id)
            || regimes
                .iter()
                .any(|r| crate::plan::validate_regime(r).is_err())
        {
            return Err(CalendarError::InvalidRegimes);
        }
        fixed.sort_by_key(CrewAssignment::order);
        let calendar = Self {
            employees,
            regimes,
            assignments: fixed,
        };
        calendar.replay(&calendar.assignments)?;
        Ok(calendar)
    }

    /// Find the first complete eligible board pair that also preserves every
    /// later named commitment. A locally eligible first pair can strand a
    /// later train, so all distinct pairs remain candidates in first-out order.
    /// No call, employee history or frontier changes during this preview.
    pub fn preview(&self, job: &CrewJob) -> Result<Option<CrewAssignment>, CalendarError> {
        self.check_new(job.id)?;
        let split = self
            .assignments
            .partition_point(|a| a.order() < (job.call_at, job.id));
        let prefix = self.replay(&self.assignments[..split])?;
        // This validates the job even on an empty board and uses the ordinary
        // first-out choice on the common path with no later conflict.
        let first = match prefix
            .clone()
            .assign(job, &self.regimes)
            .map_err(CalendarError::Roster)?
        {
            CallOutcome::Call {
                engineer,
                conductor,
                ..
            } => CrewAssignment {
                job: job.clone(),
                engineer,
                conductor,
            },
            CallOutcome::Hold { .. } => return Ok(None),
        };
        let future = &self.assignments[split..];
        if self.preserves_future(&prefix, &first, future)? {
            return Ok(Some(first));
        }

        let mut last_job = BTreeMap::new();
        for assignment in &self.assignments[..split] {
            let release = assignment.job.duty.suffix.last().expect("admitted duty").to;
            for (_, employee) in assignment.members() {
                last_job.insert(employee, (release, assignment.job.id));
            }
        }
        let mut board: Vec<_> = self.employees.iter().collect();
        board.sort_by_key(|e| (last_job.get(&e.id).copied(), e.board_rank, e.id));
        // Same pair ordering as Roster::assign: (min rank, max rank, engineer
        // rank). Initial turns precede returns, then release order applies.
        for low in 0..board.len() {
            for high in low + 1..board.len() {
                for (engineer, conductor) in [(low, high), (high, low)] {
                    let candidate = CrewAssignment {
                        job: job.clone(),
                        engineer: board[engineer].id,
                        conductor: board[conductor].id,
                    };
                    if (candidate.engineer, candidate.conductor)
                        == (first.engineer, first.conductor)
                        || eligible(&prefix, job, &candidate.members(), &self.regimes).is_err()
                    {
                        continue;
                    }
                    if self.preserves_future(&prefix, &candidate, future)? {
                        return Ok(Some(candidate));
                    }
                }
            }
        }
        Ok(None)
    }

    /// Select a complete batch without changing any employee or commitment.
    ///
    /// New calls and existing named calls replay together in chronological
    /// order. New pairs are tried in first-out order, with backtracking when a
    /// later call cannot be covered. A new intervening job may return employees
    /// before an existing commitment; it is never checked out of that context.
    /// The result contains only the new calls, in chronological order.
    ///
    /// At most `MAX_BATCH_JOBS` new calls are accepted. `pair_check_limit` bounds
    /// the complete search, including failed branches. Exhaustion is an error,
    /// never a claim that no feasible batch exists.
    pub fn preview_batch(
        &self,
        jobs: &[CrewJob],
        pair_check_limit: usize,
    ) -> Result<Option<Vec<CrewAssignment>>, CalendarError> {
        self.preview_batch_with_budget(jobs, &mut SearchBudget::new(pair_check_limit))
    }

    /// Preview a batch against the unspent part of a caller-owned search budget.
    ///
    /// This has the same ordering, validation and atomicity as `preview_batch`,
    /// but competing candidate batches share their total pair-check allowance.
    /// The budget is never reset or refunded, including after an infeasible
    /// candidate or a failed branch. `SearchExhausted::pair_checks` reports the
    /// cumulative count. Input validation and fixed-call replay do not consume
    /// choices, so an empty batch can succeed even when no checks remain.
    pub fn preview_batch_with_budget(
        &self,
        jobs: &[CrewJob],
        budget: &mut SearchBudget,
    ) -> Result<Option<Vec<CrewAssignment>>, CalendarError> {
        if jobs.len() > MAX_BATCH_JOBS {
            return Err(CalendarError::BatchSize {
                jobs: jobs.len(),
                maximum: MAX_BATCH_JOBS,
            });
        }
        let pristine = Roster::new(self.employees.clone()).map_err(CalendarError::Roster)?;
        let mut ids = std::collections::BTreeSet::new();
        for job in jobs {
            self.check_new(job.id)?;
            if !ids.insert(job.id) {
                return Err(CalendarError::DuplicateAssignment(job.id));
            }
            // Validate every request, including those after an impossible call.
            // Assignment on a disposable board validates even an empty roster.
            pristine
                .clone()
                .assign(job, &self.regimes)
                .map_err(CalendarError::Roster)?;
        }
        let mut timeline: Vec<_> = self
            .assignments
            .iter()
            .map(BatchCall::Fixed)
            .chain(jobs.iter().map(BatchCall::New))
            .collect();
        timeline.sort_by_key(|call| call.order());
        self.search_batch(&timeline, pristine, Vec::new(), Vec::new(), budget)
    }

    fn search_batch(
        &self,
        mut remaining: &[BatchCall<'_>],
        mut roster: Roster,
        mut prefix: Vec<CrewAssignment>,
        selected: Vec<CrewAssignment>,
        budget: &mut SearchBudget,
    ) -> Result<Option<Vec<CrewAssignment>>, CalendarError> {
        // Fixed stretches do not consume recursion depth or a choice budget.
        while let Some(BatchCall::Fixed(assignment)) = remaining.first() {
            if self.apply(&mut roster, assignment).is_err() {
                return Ok(None);
            }
            prefix.push((**assignment).clone());
            remaining = &remaining[1..];
        }
        let Some(BatchCall::New(job)) = remaining.first() else {
            return Ok(Some(selected));
        };
        let mut last_job = BTreeMap::new();
        for assignment in &prefix {
            let release = assignment.job.duty.suffix.last().expect("admitted duty").to;
            for (_, employee) in assignment.members() {
                last_job.insert(employee, (release, assignment.job.id));
            }
        }
        let mut board: Vec<_> = self.employees.iter().collect();
        board.sort_by_key(|e| (last_job.get(&e.id).copied(), e.board_rank, e.id));
        // This ordering is exactly Roster::assign's (min rank, max rank,
        // engineer rank). Ineligible or failed branches consume the same budget.
        for low in 0..board.len() {
            for high in low + 1..board.len() {
                for (engineer, conductor) in [(low, high), (high, low)] {
                    budget.take()?;
                    let candidate = CrewAssignment {
                        job: (**job).clone(),
                        engineer: board[engineer].id,
                        conductor: board[conductor].id,
                    };
                    let mut next = roster.clone();
                    if self.apply(&mut next, &candidate).is_err() {
                        continue;
                    }
                    let mut next_prefix = prefix.clone();
                    next_prefix.push(candidate.clone());
                    let mut next_selected = selected.clone();
                    next_selected.push(candidate);
                    if let Some(complete) = self.search_batch(
                        &remaining[1..],
                        next,
                        next_prefix,
                        next_selected,
                        budget,
                    )? {
                        return Ok(Some(complete));
                    }
                }
            }
        }
        Ok(None)
    }

    /// Atomically add an exact named pair after rechecking the whole calendar.
    /// A stale preview cannot move or displace an existing assignment.
    pub fn reserve(&mut self, assignment: CrewAssignment) -> Result<(), CalendarError> {
        self.reserve_batch(vec![assignment])
    }

    /// Atomically reserve an exact named batch. Failed or stale selections
    /// leave every existing assignment and every employee's history unchanged.
    pub fn reserve_batch(&mut self, assignments: Vec<CrewAssignment>) -> Result<(), CalendarError> {
        let mut ids = std::collections::BTreeSet::new();
        for assignment in &assignments {
            self.check_new(assignment.job.id)?;
            if !ids.insert(assignment.job.id) {
                return Err(CalendarError::DuplicateAssignment(assignment.job.id));
            }
        }
        let mut proposed = self.assignments.clone();
        proposed.extend(assignments);
        proposed.sort_by_key(CrewAssignment::order);
        self.replay(&proposed)?;
        self.assignments = proposed;
        Ok(())
    }

    /// Chronological commitments, retaining the complete supplied job terms.
    pub fn assignments(&self) -> &[CrewAssignment] {
        &self.assignments
    }

    fn check_new(&self, id: AssignmentRef) -> Result<(), CalendarError> {
        if self.assignments.iter().any(|a| a.job.id == id) {
            return Err(CalendarError::DuplicateAssignment(id));
        }
        Ok(())
    }

    fn apply(&self, roster: &mut Roster, assignment: &CrewAssignment) -> Result<(), CalendarError> {
        roster
            .assign_named_detailed(&assignment.job, &assignment.members(), &self.regimes)
            .map(|_| ())
            .map_err(|refusal| CalendarError::Commitment {
                assignment: assignment.job.id,
                refusal,
            })
    }

    fn replay(&self, assignments: &[CrewAssignment]) -> Result<Roster, CalendarError> {
        let mut roster = Roster::new(self.employees.clone()).map_err(CalendarError::Roster)?;
        for assignment in assignments {
            self.apply(&mut roster, assignment)?;
        }
        Ok(roster)
    }

    fn preserves_future(
        &self,
        prefix: &Roster,
        candidate: &CrewAssignment,
        future: &[CrewAssignment],
    ) -> Result<bool, CalendarError> {
        let mut proposed = prefix.clone();
        self.apply(&mut proposed, candidate)?;
        for assignment in future {
            if self.apply(&mut proposed, assignment).is_err() {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
