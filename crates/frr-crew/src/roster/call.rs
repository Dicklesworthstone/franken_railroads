//! The checks are crew-wide barriers. For example, a missing certificate
//! for the second member takes precedence over the first member's recency.
use super::{hours, qualify};
use crate::{
    hos::*,
    plan::{ClauseDeadline, DutyDeadlines},
};
use frr_core::time::TickInterval;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct QualificationView {
    pub certs: Vec<(EmployeeRef, Certification)>,
    pub last: Vec<LastPerformed>,
    pub territory: Vec<(EmployeeRef, SegId, Tick)>,
    pub as_of: Tick,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum QualificationGap {
    Missing,
    Expired,
    NotExercised { last: Tick },
    Territory(SegId),
    Jurisdiction(Jurisdiction),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum RosterRefusal {
    IncompleteCrew {
        missing: CraftSet,
    },
    DuplicateRole(EmployeeRef),
    DuplicateMember(EmployeeRef),
    Unqualified {
        employee: EmployeeRef,
        kind: CertKind,
        gap: QualificationGap,
    },
    Unavailable {
        employee: EmployeeRef,
        until: Option<Tick>,
    },
    Reserved {
        employee: EmployeeRef,
        by: ActionId,
    },
    Hos(HosRefusal),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct HosRefusal {
    pub binding: ClauseDeadline,
    pub as_of: Tick,
    /// The eligibility check makes no promises about unevaluated alternatives.
    pub repairs: Vec<HosRepair>,
}
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct HosRepair {
    pub rank: u8,
    pub patch: CrewRepair,
    pub why: ClauseId,
    pub est_delay: Tick,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum CrewRepair {
    ReliefFrom {
        board: BoardId,
        at: Tick,
    },
    CallFresh {
        employee: EmployeeRef,
        on_duty_at: Tick,
    },
    Hold {
        until: Tick,
    },
}

pub(super) fn unknown(employee: EmployeeRef) -> RosterRefusal {
    RosterRefusal::Unavailable {
        employee,
        until: None,
    }
}

#[derive(Clone, Copy)]
pub(super) struct Member {
    pub employee: EmployeeRef,
    pub craft: CraftSet,
}

fn crew(job: &DeliveredCall, call: &CrewCallAction) -> Result<Vec<Member>, RosterRefusal> {
    let at = job.report.t;
    let mut rules = job.size.exceptions.iter().filter(|e| e.valid.contains(at));
    let (min, required) = rules
        .next()
        .map_or((job.size.min, job.required), |e| (e.min, e.required));
    let mut seen = BTreeSet::new();
    let mut members = Vec::new();
    let mut assigned = 0;
    for &employee in &call.employees {
        if !seen.insert(employee) {
            return Err(RosterRefusal::DuplicateMember(employee));
        }
        let mut roles = job.roles.iter().filter(|(e, _)| *e == employee);
        let Some(&(_, craft)) = roles.next() else {
            continue;
        };
        if roles.next().is_some() || craft.0.count_ones() > 1 {
            return Err(RosterRefusal::DuplicateRole(employee));
        }
        if craft.0 == 0 || employee.kind().code() != 8 {
            continue;
        }
        assigned |= craft.0;
        members.push(Member { employee, craft });
    }
    let missing = CraftSet(required.0 & !assigned);
    if missing.0 != 0
        || min == 0
        || rules.next().is_some()
        || members.len() < usize::from(min)
        || members.len() != call.employees.len()
    {
        return Err(RosterRefusal::IncompleteCrew { missing });
    }
    Ok(members)
}

fn available(job: &DeliveredCall, members: &[Member]) -> Result<(), RosterRefusal> {
    for &Member { employee, .. } in members {
        let stop = job
            .proposed
            .iter()
            .filter(|r| r.employee == employee)
            .map(|r| r.to)
            .max()
            .ok_or_else(|| unknown(employee))?;
        let overlaps =
            |i: TickInterval| !i.is_empty() && i.start < stop && i.end > job.delivered_at;
        if let Some(until) = job
            .mark_off
            .iter()
            .filter(|(e, i)| *e == employee && overlaps(*i))
            .map(|(_, i)| i.end)
            .max()
        {
            return Err(RosterRefusal::Unavailable {
                employee,
                until: Some(until),
            });
        }
        if let Some(&(_, _, by)) = job
            .reserved
            .iter()
            .find(|(e, i, _)| *e == employee && overlaps(*i))
        {
            return Err(RosterRefusal::Reserved { employee, by });
        }
    }
    Ok(())
}

/// Check one delivered proposal. The result is a prediction on this cut,
/// not a reservation. Missing or ambiguous inputs cannot authorize a call.
pub fn eligible(
    view: &DeliveredTimekeeping,
    call: &CrewCallAction,
    quals: &QualificationView,
    r: &[HosRegime],
    ex: &[HosException],
    v: &Variants,
) -> Result<DutyDeadlines, RosterRefusal> {
    let at_slot = view.calls.iter().filter(|job| {
        job.job == call.job && job.relief_of == call.relief_of && job.report.t == call.on_duty_at
    });
    // Multiple named crews can share a report slot. Never borrow another
    // crew's work when selecting a proposal. For one job, let check one
    // explain a missing role or a duplicate member.
    let multiple = at_slot.clone().nth(1).is_some();
    let mut jobs = at_slot.filter(|job| {
        !multiple
            || (call
                .employees
                .iter()
                .all(|e| job.roles.iter().any(|(p, _)| p == e))
                && job.roles.iter().all(|(e, _)| call.employees.contains(e)))
    });
    let job = match (jobs.next(), jobs.next()) {
        (Some(job), None) => job,
        _ => {
            return Err(call.employees.first().copied().map_or(
                RosterRefusal::IncompleteCrew {
                    missing: CraftSet(0),
                },
                unknown,
            ));
        }
    };
    let members = crew(job, call)?;
    let requirements = qualify::credentials(job, &members, quals, view.as_of)?;
    qualify::recency(job, &requirements, quals)?;
    qualify::territory(job, &requirements, quals)?;
    available(job, &members)?;
    let prefixes = hours::at_report(view, job, &members, r)?;
    hours::deadlines(job, view.as_of, &prefixes, r, ex, v)
}
