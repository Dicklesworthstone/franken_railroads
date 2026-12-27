//! Delivery, undisturbed rest, and the projection through final release.
use super::call::{HosRefusal, Member, RosterRefusal, unknown};
use crate::{
    hos::*,
    plan::{self, ClauseDeadline, DutyDeadlines, DutyProposal, StartDecision},
};
use std::collections::BTreeSet;

fn allowed(job: &DeliveredCall, contacts: &[CrewContact], c: &CrewContact) -> bool {
    if c.initiator == ContactInitiator::Employee {
        return true;
    }
    job.permissions.iter().any(|permit| {
        permit.employee == c.employee
            && permit.at == c.at
            && Some(permit.evidence) == c.evidence
            && match permit.basis {
                ContactBasis::Emergency => true,
                ContactBasis::Callback { request } => {
                    c.related_contact == Some(request)
                        && request < c.at
                        && contacts.iter().any(|p| {
                            p.at == request
                                && p.initiator == ContactInitiator::Employee
                                && p.carrier == c.carrier
                        })
                        && !contacts.iter().any(|other| {
                            other.initiator == ContactInitiator::Carrier
                                && other.related_contact == Some(request)
                                && other.at < c.at
                        })
                }
            }
    })
}

fn covers(r: &[HosRegime], kind: Protection) -> bool {
    r.iter().flat_map(|x| &x.clauses).any(|c| match c.rule {
        HosRule::QuietPeriod { covers } => match kind {
            Protection::Statutory => covers.statutory,
            Protection::Interim => covers.interim,
            Protection::Additional => covers.additional,
        },
        _ => false,
    })
}

/// An interruption restarts the protected interval. A late report is
/// possible only after a new uninterrupted break. It cannot retroactively
/// make an ineligible delivery during that break into a valid call.
fn quiet(
    job: &DeliveredCall,
    journal: &ActivityJournal,
    regimes: &[HosRegime],
) -> Result<(), RosterRefusal> {
    let employee = journal.employee;
    let contacts = &journal.contacts;
    for rest in job
        .protected
        .iter()
        .filter(|p| p.employee == employee && covers(regimes, p.kind))
    {
        let start = rest.interval.start;
        let mut end = rest.interval.end;
        if start > job.report.t {
            continue;
        }
        let length = end.checked_sub(start).map_err(|_| unknown(employee))?;
        if length <= 0 {
            return Err(unknown(employee));
        }
        let mut permitted_delivery = false;
        for c in contacts.iter().filter(|c| c.at.t >= start) {
            if c.at.t >= end {
                break;
            }
            if allowed(job, contacts, c) {
                permitted_delivery |=
                    c.at.t == job.delivered_at && c.initiator == ContactInitiator::Carrier;
            } else {
                end = Tick::new(
                    c.at.t
                        .get()
                        .checked_add(length)
                        .ok_or_else(|| unknown(employee))?,
                );
                if c.at.t == job.delivered_at {
                    return Err(RosterRefusal::Unavailable {
                        employee,
                        until: Some(end),
                    });
                }
            }
        }
        if job.report.t < end
            || (start <= job.delivered_at && job.delivered_at < end && !permitted_delivery)
        {
            return Err(RosterRefusal::Unavailable {
                employee,
                until: Some(end),
            });
        }
        if journal.closed.first().is_none_or(|row| row.from > start)
            || journal.closed.iter().any(|row| {
                row.to > start
                    && row.from < end
                    && !matches!(
                        (rest.kind, row.activity),
                        (Protection::Interim, ActivityKind::InterimRelease)
                            | (_, ActivityKind::Rest { .. })
                    )
            })
        {
            return Err(unknown(employee));
        }
    }
    Ok(())
}

fn agreement(job: &DeliveredCall, journal: &ActivityJournal) -> Result<(), RosterRefusal> {
    let Some(rest) = job.rule.rest_option else {
        return Ok(());
    };
    let employee = journal.employee;
    if rest < Tick::ZERO {
        return Err(unknown(employee));
    }
    let mut from = job.report.t;
    for r in journal.closed.iter().rev() {
        if r.to != from || !matches!(r.activity, ActivityKind::Rest { .. }) {
            break;
        }
        from = r.from;
    }
    let until = Tick::new(
        from.get()
            .checked_add(rest.get())
            .ok_or_else(|| unknown(employee))?,
    );
    if until > job.report.t {
        return Err(RosterRefusal::Unavailable {
            employee,
            until: Some(until),
        });
    }
    Ok(())
}

pub(super) fn at_report(
    view: &DeliveredTimekeeping,
    job: &DeliveredCall,
    members: &[Member],
    r: &[HosRegime],
) -> Result<Vec<ActivityJournal>, RosterRefusal> {
    let first = members
        .first()
        .ok_or(RosterRefusal::IncompleteCrew {
            missing: job.required,
        })?
        .employee;
    if job.delivered_at > view.as_of
        || job
            .proposed
            .iter()
            .any(|row| !members.iter().any(|m| m.employee == row.employee))
    {
        return Err(unknown(first));
    }
    let lead = job
        .rule
        .lead
        .sample(job.lead_draw)
        .map_err(|_| unknown(first))?;
    if lead < 0 {
        return Err(unknown(first));
    }
    let earliest = Tick::new(
        job.delivered_at
            .get()
            .checked_add(lead)
            .ok_or_else(|| unknown(first))?,
    );
    if job.report.t < earliest {
        return Err(RosterRefusal::Unavailable {
            employee: first,
            until: Some(earliest),
        });
    }
    let mut journals = Vec::with_capacity(members.len());
    for &Member { employee, .. } in members {
        let mut contacts: Vec<_> = view
            .contacts
            .iter()
            .filter(|c| c.employee == employee)
            .copied()
            .collect();
        contacts.sort_by_key(|c| c.at);
        let mut closed: Vec<_> = view
            .reported
            .iter()
            .filter(|row| row.employee == employee)
            .copied()
            .collect();
        if contacts
            .iter()
            .any(|c| c.at.t > view.as_of || c.at > job.report)
            || contacts.array_windows().any(|[a, b]| a.at == b.at)
            || closed.iter().any(|row| row.to > view.as_of)
            || closed.last().is_none_or(|row| row.to != view.as_of)
        {
            return Err(unknown(employee));
        }
        // No gap, even between a delivery and a future report, is evidence of rest.
        for row in job
            .proposed
            .iter()
            .filter(|row| row.employee == employee && row.from < job.report.t)
        {
            if !matches!(row.activity, ActivityKind::Rest { .. }) || row.to > job.report.t {
                return Err(unknown(employee));
            }
            closed.push(*row);
        }
        if closed.last().is_none_or(|row| row.to != job.report.t)
            || closed.iter().any(|row| row.from >= row.to)
            || closed.array_windows().any(|[a, b]| a.to != b.from)
        {
            return Err(unknown(employee));
        }
        let journal = ActivityJournal {
            employee,
            closed,
            contacts,
            open: None,
            through: job.report,
        };
        agreement(job, &journal)?;
        quiet(job, &journal, r)?;
        journals.push(journal);
    }
    Ok(journals)
}

// The route is delivered. A shorter route or an omitted jurisdiction
// must never make the same proposal easier to authorize.
fn covered(job: &DeliveredCall, r: &[HosRegime]) -> bool {
    !r.is_empty()
        && job.jurisdictions.iter().all(|&j| {
            r.iter().any(|regime| match regime.scope {
                RegimeScope::Law(country)
                | RegimeScope::Synthetic {
                    shaped_on: Some(country),
                    ..
                } => country == j,
                RegimeScope::Synthetic {
                    shaped_on: None, ..
                } => job.jurisdictions.len() == 1,
            })
        })
        && job
            .proposed
            .iter()
            .filter(|row| row.from >= job.report.t)
            .all(|row| {
                job.jurisdictions.contains(&row.jurisdiction)
                    && match row.location {
                        LocRef::OnLine(seg) => job.segments.contains(&seg),
                        _ => {
                            !matches!(row.activity, ActivityKind::Operating { .. })
                                || !job.segments.is_empty()
                        }
                    }
            })
}

fn earliest(best: &mut Option<ClauseDeadline>, candidate: Option<ClauseDeadline>) {
    if let Some(d) = candidate
        && best.as_ref().is_none_or(|b| {
            (d.at, d.clause, &d.rows, &d.witness) < (b.at, b.clause, &b.rows, &b.witness)
        })
    {
        *best = Some(d);
    }
}

fn merge(best: &mut DutyDeadlines, next: DutyDeadlines) {
    // plan preserves prefix order. Clause IDs can occur in more than
    // one applicable regime, so retain their tightest signed margins.
    for (a, b) in best.per_employee.iter_mut().zip(next.per_employee) {
        earliest(&mut a.operating, b.operating);
        earliest(&mut a.final_release, b.final_release);
        for (id, slack) in b.margins {
            match a.margins.binary_search_by_key(&id, |m| m.0) {
                Ok(i) => a.margins[i].1 = a.margins[i].1.min(slack),
                Err(i) => a.margins.insert(i, (id, slack)),
            }
        }
    }
}

pub(super) fn deadlines(
    job: &DeliveredCall,
    as_of: Tick,
    journals: &[ActivityJournal],
    r: &[HosRegime],
    ex: &[HosException],
    v: &Variants,
) -> Result<DutyDeadlines, RosterRefusal> {
    let first = journals
        .first()
        .ok_or(RosterRefusal::IncompleteCrew {
            missing: job.required,
        })?
        .employee;
    if !covered(job, r) {
        return Err(unknown(first));
    }
    let proposed = DutyProposal {
        at: job.report,
        suffix: job
            .proposed
            .iter()
            .filter(|row| row.from >= job.report.t)
            .copied()
            .collect(),
    };
    let prefixes: Vec<_> = journals.iter().map(ActivityJournal::as_view).collect();
    let evidence = plan::call_evidence(job);
    let mut binding = None;
    let mut unavailable = None;
    let mut best = None;
    #[cfg(all(test, feature = "mut-crew-first-regime"))]
    let r = if r.len() > 1 {
        eprintln!("MUTANT_ACTIVATED: mut-crew-first-regime");
        &r[..1]
    } else {
        r
    };
    for regime in r {
        let mut ids = BTreeSet::new();
        if regime.clauses.is_empty() || regime.clauses.iter().any(|c| !ids.insert(c.id)) {
            return Err(unknown(first));
        }
        // Only a contact clause evaluated at delivery is discharged here.
        // Keep the ordinary duty-only regime borrowed on the hot path.
        let mut filtered;
        let projection = if regime
            .clauses
            .iter()
            .any(|c| matches!(c.rule, HosRule::QuietPeriod { .. }))
        {
            filtered = regime.clone();
            filtered
                .clauses
                .retain(|c| !matches!(c.rule, HosRule::QuietPeriod { .. }));
            &filtered
        } else {
            regime
        };
        let mut result = plan::try_deadline(&prefixes, &proposed, projection, ex, v, &evidence)
            .map_err(|_| unknown(first))?;
        for d in &mut result.per_employee {
            if let StartDecision::Refused {
                clause,
                earliest: until,
            } = d.start
            {
                if let Some(limit) = d.final_release.take().filter(|l| l.clause == clause) {
                    earliest(&mut binding, Some(limit));
                } else {
                    // Rest not yet earned, unsupported counters and missing
                    // inputs have no certified completion time.
                    unavailable.get_or_insert(RosterRefusal::Unavailable {
                        employee: d.employee,
                        until,
                    });
                }
            }
        }
        if binding.is_some() || unavailable.is_some() {
            continue;
        }
        match &mut best {
            Some(current) => merge(current, result),
            None => best = Some(result),
        }
    }
    if let Some(fault) = unavailable {
        return Err(fault);
    }
    if let Some(binding) = binding {
        return Err(RosterRefusal::Hos(HosRefusal {
            binding,
            as_of,
            repairs: Vec::new(),
        }));
    }
    best.ok_or_else(|| unknown(first))
}
