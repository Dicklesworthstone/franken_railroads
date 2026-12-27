//! Stitch each employee's own chronology. A view cut closes no duty,
//! and a hole in the factual record is never inferred to be rest.
use super::{DeadlineError as Error, DutyProposal, Evidence};
use crate::{
    hos::*,
    project::{self, Context, DeclaredStart, Projection},
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Member<'a> {
    pub employee: EmployeeRef,
    pub at: EventKey,
    pub rows: Vec<ActivityRecord>,
    pub cut: usize,
    pub operating: Option<usize>,
    pub release: usize,
    pub facts: Context<'a>,
    pub history: Option<&'a DutyHistory>,
    pub declared: Option<&'a DeclaredStart>,
    pub witness: Vec<EventKey>,
}

impl Member<'_> {
    pub fn project(
        &self,
        regime: &HosRegime,
        rows: &[ActivityRecord],
    ) -> Result<Projection, Error> {
        Ok(project::evaluate_prefix(
            rows,
            regime,
            &self.facts,
            self.history,
            self.declared,
        )?)
    }

    pub fn carrier(&self) -> RailroadId {
        self.rows[self.cut].carrier
    }
}

pub(super) fn exceptions(
    ex: &[HosException],
) -> Result<Vec<(HosExceptionId, HosException)>, Error> {
    // Local handles are only indexes into this immutable input. The
    // committed exogenous event, never its ordinal, provides the evidence.
    ex.iter()
        .enumerate()
        .map(|(i, e)| {
            let id = u64::try_from(i).map_err(|_| Error::Clock)?;
            Ok((HosExceptionId(id), e.clone()))
        })
        .collect()
}

fn prefix(view: &ActivityJournalView<'_>, at: EventKey) -> Result<Vec<ActivityRecord>, Error> {
    let employee = view.employee;
    if view.through != at {
        return Err(Error::Cut(employee));
    }
    let mut rows = view.closed.to_vec();
    if rows
        .iter()
        .any(|row| row.employee != employee || row.to > at.t)
        || view
            .contacts
            .iter()
            .any(|c| c.employee != employee || c.at > at)
    {
        return Err(Error::Prefix(employee));
    }
    if let Some(open) = view.open {
        let row = open.facts;
        if open.opened_by > at
            || open.opened_by.t != row.from
            || row.employee != employee
            || row.to != at.t
            || row.from > row.to
            || row.release.is_some()
        {
            return Err(Error::Prefix(employee));
        }
        if row.from < row.to {
            rows.push(row);
        }
    }
    if rows.last().is_some_and(|r| r.to != at.t) {
        return Err(Error::Prefix(employee));
    }
    Ok(rows)
}

fn prepare_member<'a>(
    view: &ActivityJournalView<'_>,
    at: EventKey,
    suffix: Vec<ActivityRecord>,
    exceptions: &'a [(HosExceptionId, HosException)],
    evidence: Option<Evidence<'a>>,
) -> Result<Member<'a>, Error> {
    let employee = view.employee;
    let mut rows = prefix(view, at)?;
    let cut = rows.len();
    if suffix.first().is_none_or(|r| r.from != at.t)
        || suffix
            .last()
            .is_none_or(|r| r.release != Some(ReleaseKind::Final))
        || matches!(suffix[0].activity, ActivityKind::Rest { .. })
    {
        return Err(Error::Proposal(employee));
    }
    let release = cut
        + suffix
            .iter()
            .position(|r| r.release == Some(ReleaseKind::Final))
            .ok_or(Error::Proposal(employee))?;
    rows.extend(suffix);
    let operating = (cut..=release)
        .rev()
        .find(|&i| matches!(rows[i].activity, ActivityKind::Operating { .. }));
    let mut facts = evidence.map_or_else(Context::default, |e| e.facts);
    if facts.through.is_some_and(|k| k > at) {
        return Err(Error::Evidence(employee));
    }
    facts.through.get_or_insert(at);
    if facts.exceptions.is_empty() {
        facts.exceptions = exceptions;
    } else if facts
        .exceptions
        .iter()
        .any(|(_, entry)| !exceptions.iter().any(|(_, e)| e == entry))
    {
        return Err(Error::Evidence(employee));
    }
    if let Some(e) = evidence {
        if e.commitments.iter().any(|r| r.employee != employee)
            || e.commitments.last().is_some_and(|r| {
                r.release != Some(ReleaseKind::Final)
                    && !matches!(r.activity, ActivityKind::Rest { .. })
            })
        {
            return Err(Error::Evidence(employee));
        }
        rows.extend_from_slice(e.commitments);
    }
    if rows.iter().any(|r| r.from >= r.to) || rows.windows(2).any(|w| w[0].to != w[1].from) {
        return Err(Error::Proposal(employee));
    }
    let mut witness = facts.witnesses(&rows);
    witness.insert(at);
    if let Some(open) = view.open {
        witness.insert(open.opened_by);
    }
    Ok(Member {
        employee,
        at,
        rows,
        cut,
        operating,
        release,
        facts,
        history: evidence.map(|e| e.history),
        declared: evidence.and_then(|e| e.declared),
        witness: witness.into_iter().collect(),
    })
}

pub(super) fn prepare<'a>(
    prefixes: &[ActivityJournalView<'_>],
    proposed: &DutyProposal,
    exceptions: &'a [(HosExceptionId, HosException)],
    evidence: &[Evidence<'a>],
) -> Result<Vec<Member<'a>>, Error> {
    if prefixes.is_empty() {
        return Err(Error::NoMembers);
    }
    let mut employees = BTreeSet::new();
    let mut work: BTreeMap<EmployeeRef, Vec<ActivityRecord>> = BTreeMap::new();
    for view in prefixes {
        if !employees.insert(view.employee) {
            return Err(Error::Duplicate(view.employee));
        }
    }
    for r in &proposed.suffix {
        if !employees.contains(&r.employee) {
            return Err(Error::Proposal(r.employee));
        }
        work.entry(r.employee).or_default().push(*r);
    }
    let mut by_employee = BTreeMap::new();
    for e in evidence {
        if !employees.contains(&e.employee) || by_employee.insert(e.employee, *e).is_some() {
            return Err(Error::Evidence(e.employee));
        }
    }
    prefixes
        .iter()
        .map(|view| {
            let rows = work
                .remove(&view.employee)
                .ok_or(Error::Proposal(view.employee))?;
            let input = by_employee.remove(&view.employee);
            if !evidence.is_empty() && input.is_none() {
                return Err(Error::Evidence(view.employee));
            }
            prepare_member(view, proposed.at, rows, exceptions, input)
        })
        .collect()
}
