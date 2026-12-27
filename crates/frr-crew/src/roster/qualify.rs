//! Dated qualification checks for the §20.6 synthetic fixture. Row identities,
//! time zones and recognition come from the delivered scenario. The dates
//! below are fixture semantics, not a finding of legal applicability.
use super::call::{Member, QualificationGap as Gap, QualificationView, RosterRefusal, unknown};
use crate::hos::*;
use frr_core::time::{CivilDate, LocalTime};

type Civil = (CivilDate, LocalTime);

fn local(clock: &CallCalendar, tick: Tick) -> Option<Civil> {
    if clock.epoch.calendar_rules() != clock.local.digest() {
        return None;
    }
    let at = clock
        .rules
        .local_at(clock.epoch.at(tick).ok()?, &clock.local)
        .ok()?;
    Some((at.date(), at.time()))
}

/// The synthetic calendar clips a leap-day anniversary to the last
/// day of February. Preserve the local time even across offset changes.
fn anniversary(clock: &CallCalendar, start: Tick, years: i32) -> Option<Civil> {
    let (date, time) = local(clock, start)?;
    let year = date.year().checked_add(years)?;
    let day = CivilDate::new(year, date.month(), date.day())
        .or_else(|err| {
            if date.month() == 2 && date.day() == 29 {
                CivilDate::new(year, 2, 28)
            } else {
                Err(err)
            }
        })
        .ok()?;
    Some((day, time))
}

fn replacement(date: CivilDate) -> bool {
    #[cfg(all(test, feature = "mut-crew-publication-switch"))]
    if (2026, 7, 1) <= (date.year(), date.month(), date.day())
        && (date.year(), date.month(), date.day()) < (2028, 7, 1)
    {
        eprintln!("MUTANT_ACTIVATED: mut-crew-publication-switch");
        return true;
    }
    (date.year(), date.month(), date.day()) >= (2028, 7, 1)
}

fn matches_role(row: CertificationRule) -> bool {
    use CertKind::*;
    use CraftSet as C;
    use Jurisdiction::*;
    match (row.jurisdiction, row.craft, row.kind) {
        (Us, C::ENGINEER, Engineer49Cfr240) | (Us, C::CONDUCTOR, Conductor49Cfr242) => true,
        (Ca, C::ENGINEER, CaLocomotiveEngineer)
        | (Ca, C::CONDUCTOR, CaConductor)
        | (Ca, C::HOSTLER, CaTransferHostler)
        | (Ca, C::YARD_FOREMAN, CaYardForeman)
        | (Ca, C::BRAKEMAN, CaYardPerson) => row.former.is_some_and(|old| old != row.instrument),
        (_, C::BRAKEMAN | C::HOSTLER | C::YARD_FOREMAN, Synthetic(_))
        | (Mx, C::ENGINEER | C::CONDUCTOR, Synthetic(_)) => true,
        _ => false,
    }
}

fn valid(job: &DeliveredCall, row: CertificationRule, c: Certification) -> Result<(), Gap> {
    let report = job.report.t;
    if c.kind != row.kind || c.jurisdiction != row.jurisdiction || c.valid.0 > report {
        return Err(Gap::Missing);
    }
    if row.jurisdiction == Jurisdiction::Ca {
        let now = local(&job.calendar, report).ok_or(Gap::Missing)?;
        let issued = local(&job.calendar, c.issued).ok_or(Gap::Missing)?;
        if !replacement(now.0) {
            if row.former != Some(c.instrument) {
                return Err(Gap::Missing);
            }
        } else if c.instrument == row.instrument {
            if !replacement(issued.0) {
                return Err(Gap::Missing);
            }
        } else {
            if row.former != Some(c.instrument) || replacement(issued.0) || !c.carried_forward {
                return Err(Gap::Missing);
            }
            if now >= anniversary(&job.calendar, c.issued, 3).ok_or(Gap::Missing)? {
                return Err(Gap::Expired);
            }
            #[cfg(all(test, feature = "mut-crew-invalidate-carried"))]
            {
                eprintln!("MUTANT_ACTIVATED: mut-crew-invalidate-carried");
                return Err(Gap::Expired);
            }
        }
    } else if c.instrument != row.instrument {
        return Err(Gap::Missing);
    }
    if c.valid.1 <= report {
        return Err(Gap::Expired);
    }
    Ok(())
}

fn recognized(job: &DeliveredCall, row: CertificationRule, cert: Certification) -> bool {
    // HYPOTHESIS: no recognition unless an operative row identifies both
    // positions and the source certificate itself passes its home rules.
    job.recognition.iter().any(|permit| {
        permit.in_jurisdiction == row.jurisdiction
            && permit.as_kind == row.kind
            && permit.valid.contains(job.report.t)
            && permit.from == cert.jurisdiction
            && permit.from != row.jurisdiction
            && permit.kind == cert.kind
            && permit.instrument == cert.instrument
            && job.certificates.iter().any(|source| {
                source.craft == row.craft
                    && matches_role(*source)
                    && valid(job, *source, cert).is_ok()
            })
    })
}

#[derive(Clone, Copy)]
pub(super) struct Requirement {
    employee: EmployeeRef,
    row: CertificationRule,
}
impl Requirement {
    fn error(self, gap: Gap) -> RosterRefusal {
        RosterRefusal::Unqualified {
            employee: self.employee,
            kind: self.row.kind,
            gap,
        }
    }
}

pub(super) fn credentials(
    job: &DeliveredCall,
    members: &[Member],
    q: &QualificationView,
    cut: Tick,
) -> Result<Vec<Requirement>, RosterRefusal> {
    let mut result = Vec::new();
    for &Member { employee, craft } in members {
        if q.as_of > cut || cut > job.report.t || job.jurisdictions.is_empty() {
            return Err(unknown(employee));
        }
        for &j in &job.jurisdictions {
            let mut rules = job
                .certificates
                .iter()
                .filter(|r| r.craft == craft && r.jurisdiction == j);
            let row = *rules.next().ok_or_else(|| unknown(employee))?;
            let req = Requirement { employee, row };
            if rules.next().is_some() || !matches_role(row) {
                return Err(req.error(Gap::Missing));
            }
            let mut gap = Gap::Missing;
            let accepted = q
                .certs
                .iter()
                .filter(|(e, c)| *e == employee && c.issued <= q.as_of)
                .any(|&(_, c)| {
                    if c.jurisdiction == j {
                        match valid(job, row, c) {
                            Ok(()) => return true,
                            Err(Gap::Expired) => gap = Gap::Expired,
                            _ => {}
                        }
                    } else {
                        if recognized(job, row, c) {
                            return true;
                        }
                        if gap == Gap::Missing
                            && job.certificates.iter().any(|s| {
                                s.craft == craft
                                    && s.jurisdiction == c.jurisdiction
                                    && s.kind == c.kind
                            })
                        {
                            gap = Gap::Jurisdiction(j);
                        }
                    }
                    false
                });
            if !accepted {
                return Err(req.error(gap));
            }
            result.push(req);
        }
    }
    Ok(result)
}

pub(super) fn recency(
    job: &DeliveredCall,
    requirements: &[Requirement],
    q: &QualificationView,
) -> Result<(), RosterRefusal> {
    for &req in requirements {
        if req.row.jurisdiction != Jurisdiction::Ca {
            continue;
        }
        let now = local(&job.calendar, job.report.t).ok_or_else(|| unknown(req.employee))?;
        if !replacement(now.0) {
            continue;
        }
        let last = q
            .last
            .iter()
            .filter(|p| p.employee == req.employee && p.kind == req.row.kind && p.at <= q.as_of)
            .map(|p| p.at)
            .max()
            .ok_or_else(|| req.error(Gap::Missing))?;
        let due = anniversary(&job.calendar, last, 1).ok_or_else(|| unknown(req.employee))?;
        if now >= due {
            return Err(req.error(Gap::NotExercised { last }));
        }
    }
    Ok(())
}

pub(super) fn territory(
    job: &DeliveredCall,
    requirements: &[Requirement],
    q: &QualificationView,
) -> Result<(), RosterRefusal> {
    for &req in requirements {
        let end = job
            .proposed
            .iter()
            .filter(|r| r.employee == req.employee)
            .map(|r| r.to)
            .max()
            .ok_or_else(|| unknown(req.employee))?;
        for &seg in &job.segments {
            if !q.territory.iter().any(|&(p, s, expires)| {
                p == req.employee && s == seg && expires > job.report.t && expires >= end
            }) {
                return Err(req.error(Gap::Territory(seg)));
            }
        }
    }
    Ok(())
}
