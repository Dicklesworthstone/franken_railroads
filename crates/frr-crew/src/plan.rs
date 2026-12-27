//! Employee-specific duty decisions on a common factual cut.
//!
//! The five-argument query consumes the facts present in the views. A caller
//! with pinned calendars, opening balances, committed causes or future work
//! should use [`assess`]. Neither query can manufacture a balance or an event.
//! The separate finite timetable adapter is retained in [`synthetic`].
use crate::hos::*;
use crate::project::{Context, DeclaredStart, ProjectionError};
use serde::{Deserialize, Serialize};

mod bounds;
mod decision;
mod inputs;
mod search;
pub mod synthetic;
pub use synthetic::{advance_history, check_report_rest, validate_regime};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DutyProposal {
    pub at: EventKey,
    /// Each required employee's ordered records through final release.
    /// Different employees may interleave. No employee's work is a template
    /// for a different employee.
    pub suffix: Vec<ActivityRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DutyDeadlines {
    pub at: Tick,
    pub per_employee: Vec<EmployeeDeadlines>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmployeeDeadlines {
    pub employee: EmployeeRef,
    pub carrier: RailroadId,
    pub start: StartDecision,
    pub operating: Option<ClauseDeadline>,
    pub final_release: Option<ClauseDeadline>,
    /// Signed slack after reserving the candidate and surviving obligations.
    /// Ordered by clause, including every clause tied at a limit.
    pub margins: Vec<(ClauseId, Tick)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum StartDecision {
    Permitted,
    Refused {
        clause: ClauseId,
        earliest: Option<Tick>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClauseDeadline {
    pub at: Tick,
    pub clause: ClauseId,
    pub rows: Vec<LawVersionId>,
    pub witness: Vec<EventKey>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bindings {
    pub employee: EmployeeRef,
    pub operating: Vec<ClauseDeadline>,
    pub final_release: Vec<ClauseDeadline>,
    pub unsupported: Vec<ClauseId>,
    pub synthetic: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assessment {
    pub deadlines: DutyDeadlines,
    /// The compact response names the first binding clause. This keeps
    /// all independent rows and witnesses in the same employee order.
    pub bindings: Vec<Bindings>,
}

/// Supplementary facts for one employee. A later commitment has an
/// absolute time and must include the actual intervening intervals.
/// Its start is never pushed forward to accommodate the proposal.
#[derive(Clone, Copy)]
pub struct Evidence<'a> {
    pub employee: EmployeeRef,
    pub history: &'a DutyHistory,
    pub declared: Option<&'a DeclaredStart>,
    pub commitments: &'a [ActivityRecord],
    pub facts: Context<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeadlineError {
    NoMembers,
    Duplicate(EmployeeRef),
    Cut(EmployeeRef),
    Prefix(EmployeeRef),
    Proposal(EmployeeRef),
    Evidence(EmployeeRef),
    Clock,
    Projection(ProjectionError),
}

impl From<ProjectionError> for DeadlineError {
    fn from(value: ProjectionError) -> Self {
        Self::Projection(value)
    }
}

/// Propose a suffix against complete, co-timed views. A rule needing
/// additional evidence yields a refusal with no certified deadline.
///
/// # Panics
/// If the supplied views, suffix or rules are malformed. Use [`assess`]
/// at a fallible input boundary.
pub fn deadline(
    prefixes: &[ActivityJournalView<'_>],
    proposed: &DutyProposal,
    r: &HosRegime,
    ex: &[HosException],
    v: &Variants,
) -> DutyDeadlines {
    try_deadline(prefixes, proposed, r, ex, v, &[])
        .expect("deadline requires well-formed employee views, proposal and rules")
}

/// The same deadline query for callers with possibly malformed inputs.
pub(crate) fn try_deadline(
    prefixes: &[ActivityJournalView<'_>],
    proposed: &DutyProposal,
    r: &HosRegime,
    ex: &[HosException],
    v: &Variants,
    evidence: &[Evidence<'_>],
) -> Result<DutyDeadlines, DeadlineError> {
    Ok(assess(prefixes, proposed, r, ex, v, evidence)?.deadlines)
}

/// Only a delivered opening balance can seed a call's monthly counters.
/// The clock is the same pinned calendar as the qualification check.
pub(crate) fn call_evidence(call: &DeliveredCall) -> Vec<Evidence<'_>> {
    let clock = &call.calendar;
    call.history
        .iter()
        .map(|(employee, history)| Evidence {
            employee: *employee,
            history,
            declared: None,
            commitments: &[],
            facts: Context {
                calendar: Some(crate::project::Calendar {
                    epoch: clock.epoch,
                    local: &clock.local,
                    rules: &clock.rules,
                }),
                ..Context::default()
            },
        })
        .collect()
}

/// Resolve every member separately. Evidence, if supplied, is keyed by
/// employee. The caller keeps the earliest deadline across applicable
/// regimes and checks the stopping proof for the actual stop site.
pub fn assess(
    prefixes: &[ActivityJournalView<'_>],
    proposed: &DutyProposal,
    r: &HosRegime,
    ex: &[HosException],
    v: &Variants,
    evidence: &[Evidence<'_>],
) -> Result<Assessment, DeadlineError> {
    let mut regime = r.clone();
    for clause in &mut regime.clauses {
        if let HosRule::LimboMonthlyCap { counts, .. } = &mut clause.rule {
            *counts = v.limbo;
        }
    }
    let exceptions = inputs::exceptions(ex)?;
    let members = inputs::prepare(prefixes, proposed, &exceptions, evidence)?;
    let mut per_employee = Vec::with_capacity(prefixes.len());
    let mut bindings = Vec::with_capacity(prefixes.len());
    for member in &members {
        let (result, binding) = decision::member(member, &regime)?;
        per_employee.push(result);
        bindings.push(binding);
    }
    #[cfg(all(
        test,
        any(
            feature = "mut-crew-average-member",
            feature = "mut-crew-single-deadline"
        )
    ))]
    tests::replace_individual_limits(&mut per_employee, proposed);
    Ok(Assessment {
        deadlines: DutyDeadlines {
            at: proposed.at.t,
            per_employee,
        },
        bindings,
    })
}
