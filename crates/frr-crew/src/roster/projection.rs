use super::*;
use crate::{
    hos::synthetic::{ActivityKind, ActivityRecord, Clause, StartKind},
    plan::{advance_history, check_report_rest, synthetic::deadline},
};

pub(super) struct Prepared {
    pub id: EmployeeRef,
    pub history: DutyHistory,
    pub deadlines: Vec<EmployeeDeadlines>,
}

impl CrewJob {
    fn interval(&self) -> Result<TickInterval, RosterError> {
        let suffix = &self.duty.suffix;
        let (Some(first), Some(last)) = (suffix.first(), suffix.last()) else {
            return Err(RosterError::InvalidJob("duty has no activities"));
        };
        if self.duty.start != StartKind::Report
            || suffix.iter().any(|r| r.from >= r.to)
            || suffix.windows(2).any(|w| w[0].to != w[1].from)
        {
            return Err(RosterError::InvalidJob("expected a contiguous new duty"));
        }
        if self.call_at > first.from || self.territories.is_empty() || self.jurisdictions.is_empty()
        {
            return Err(RosterError::InvalidJob(
                "call, territory or jurisdiction outside support",
            ));
        }
        Ok(TickInterval {
            start: first.from,
            end: last.to,
        })
    }
}

/// Check a union of half-open intervals sorted by start. Adjacent windows
/// cover continuously; an uncovered millisecond breaks the proof.
fn covers(windows: impl Iterator<Item = TickInterval>, from: Tick, to: Tick) -> bool {
    let mut end = from;
    for w in windows {
        if w.start > end {
            break;
        }
        end = end.max(w.end);
        if end >= to {
            return true;
        }
    }
    from == to
}

fn extend_rest(employee: &Employee, history: &mut DutyHistory, to: Tick) -> Result<(), DutyFault> {
    let from = history.through;
    if from == to {
        return Ok(());
    }
    if !covers(employee.rest_windows.iter().copied(), from, to) {
        return Err(DutyFault::HistoryMissing {
            clause: Clause::MinimumRest,
        });
    }
    advance_history(
        history,
        &[ActivityRecord {
            from,
            to,
            activity: ActivityKind::Rest,
        }],
    )
}

impl Roster {
    pub(super) fn validate_call(
        &self,
        job: &CrewJob,
        regimes: &[HosRegime],
    ) -> Result<TickInterval, RosterError> {
        if self.assigned.contains(&job.id) {
            return Err(RosterError::AlreadyAssigned(job.id));
        }
        if self
            .frontier
            .is_some_and(|prior| (job.call_at, job.id) <= prior)
        {
            return Err(RosterError::OutOfOrder);
        }
        if regimes.is_empty() {
            return Err(RosterError::InvalidJob("missing duty profile"));
        }
        let mut ids = BTreeSet::new();
        for regime in regimes {
            if !ids.insert(regime.id) || crate::plan::validate_regime(regime).is_err() {
                return Err(RosterError::InvalidJob("duplicate or invalid duty profile"));
            }
        }
        job.interval()
    }

    pub(super) fn prepare(
        &self,
        job: &CrewJob,
        members: &[(Role, EmployeeRef)],
        regimes: &[HosRegime],
    ) -> Result<[Prepared; 2], NamedRefusal> {
        let duty = self
            .validate_call(job, regimes)
            .map_err(RosterRefusal::Roster)?;
        let find = |role| {
            members
                .iter()
                .find_map(|&(r, id)| (r == role).then_some(id))
                .ok_or(RosterRefusal::IncompleteCrew { missing: role })
        };
        let engineer = find(Role::Engineer)?;
        let conductor = find(Role::Conductor)?;
        let mut seen = BTreeMap::new();
        for &(role, id) in members {
            if let Some(previous) = seen.insert(id, role) {
                let reason = if role == previous {
                    RosterRefusal::DuplicateMember(id)
                } else {
                    RosterRefusal::DuplicateRole(id)
                };
                return Err(reason.into());
            }
        }
        if members.len() != ROLES.len() {
            return Err(RosterRefusal::Roster(RosterError::InvalidJob(
                "expected exactly two crew members",
            ))
            .into());
        }
        let check = |role, id| {
            self.members
                .get(&id)
                .ok_or((1, RosterRefusal::UnknownEmployee(id)))
                .and_then(|member| member.project(job, duty, role, regimes))
                .map_err(|(stage, reason)| {
                    (
                        stage,
                        NamedRefusal {
                            member: Some((role, id)),
                            reason,
                        },
                    )
                })
        };
        match (
            check(Role::Engineer, engineer),
            check(Role::Conductor, conductor),
        ) {
            (Ok(e), Ok(c)) => Ok([e, c]),
            (Err(a), Err(b)) => {
                // Preserve stage priority. When both faults have a legal crossing
                // in that stage, report the first. Exact ties stay in role order.
                let earlier_breach = a.0 == b.0
                    && matches!(
                        (a.1.reason.first_breach(), b.1.reason.first_breach()),
                        (Some(engineer), Some(conductor)) if conductor < engineer
                    );
                Err(if b.0 < a.0 || earlier_breach {
                    b.1
                } else {
                    a.1
                })
            }
            (Err((_, e)), _) | (_, Err((_, e))) => Err(e),
        }
    }
}

impl BoardMember {
    /// Stage numbers select the earliest failing check across both employees.
    /// No statutory recognition or recency rule is inferred from an authored ID.
    pub(super) fn project(
        &self,
        job: &CrewJob,
        duty: TickInterval,
        role: Role,
        regimes: &[HosRegime],
    ) -> Result<Prepared, (u8, RosterRefusal)> {
        let e = &self.employee;
        let employee = e.id;
        if !e.operating_carriers.contains(&job.operating_carrier) {
            return Err((
                1,
                RosterRefusal::OperatingCarrier {
                    employee,
                    carrier: job.operating_carrier,
                },
            ));
        }
        for &jurisdiction in &job.jurisdictions {
            let mut certs = e
                .certificates
                .iter()
                .filter(|c| c.role == role && c.jurisdiction == jurisdiction)
                .peekable();
            if certs.peek().is_none() {
                return Err((
                    2,
                    RosterRefusal::MissingCertificate {
                        employee,
                        role,
                        jurisdiction,
                    },
                ));
            }
            if !certs.any(|c| c.valid.contains(duty.start)) {
                return Err((
                    2,
                    RosterRefusal::ExpiredCertificate {
                        employee,
                        role,
                        jurisdiction,
                    },
                ));
            }
        }
        for &territory in &job.territories {
            let windows = e
                .territories
                .iter()
                .filter(|q| q.territory == territory)
                .map(|q| q.valid);
            if !covers(windows, duty.start, duty.end) {
                return Err((
                    4,
                    RosterRefusal::Territory {
                        employee,
                        territory,
                    },
                ));
            }
        }
        if let Some((until, by)) = self.last_job
            && job.call_at < until
        {
            return Err((
                5,
                RosterRefusal::Reserved {
                    employee,
                    by,
                    until,
                },
            ));
        }
        if e.terminal != job.origin {
            return Err((
                5,
                RosterRefusal::WrongTerminal {
                    employee,
                    at: e.terminal,
                    needed: job.origin,
                },
            ));
        }
        if let Some(until) = e
            .mark_off
            .iter()
            .filter(|w| w.start < duty.end && job.call_at < w.end)
            .map(|w| w.end)
            .max()
        {
            return Err((5, RosterRefusal::Unavailable { employee, until }));
        }
        if e.history.through > job.call_at {
            return Err((
                5,
                RosterRefusal::Unavailable {
                    employee,
                    until: e.history.through,
                },
            ));
        }
        let earliest = i128::from(job.call_at.get()) + i128::from(job.lead_ms);
        if earliest > i128::from(duty.start.get()) {
            let at = i64::try_from(earliest).map_err(|_| {
                (
                    6,
                    RosterRefusal::Roster(RosterError::InvalidJob("call lead overflows clock")),
                )
            })?;
            return Err((
                6,
                RosterRefusal::CallLead {
                    earliest_report: Tick::new(at),
                },
            ));
        }

        let mut history = e.history.clone();
        extend_rest(e, &mut history, job.call_at).map_err(|e| (6, RosterRefusal::Hos(e)))?;
        let mut available_at: Option<Tick> = None;
        for r in regimes {
            match check_report_rest(employee, &history, r) {
                Ok(()) => {}
                Err(DutyFault::RestRequired {
                    earliest_report: Some(until),
                }) => {
                    available_at = Some(available_at.map_or(until, |prior| prior.max(until)));
                }
                Err(fault) => {
                    return Err((
                        6,
                        RosterRefusal::HosInRegime {
                            regime_id: r.id,
                            regime_version: r.version,
                            fault,
                        },
                    ));
                }
            }
        }
        if let Some(until) = available_at {
            return Err((6, RosterRefusal::Unavailable { employee, until }));
        }
        extend_rest(e, &mut history, duty.start).map_err(|e| (6, RosterRefusal::Hos(e)))?;
        let mut deadlines = Vec::with_capacity(regimes.len());
        let mut faults = Vec::new();
        for r in regimes {
            match deadline(employee, &history, &job.duty, r) {
                Ok(limit) => deadlines.push(limit),
                Err(fault) => {
                    let at = match &fault {
                        DutyFault::LimitExceeded { at, .. } => Some(*at),
                        _ => None,
                    };
                    faults.push(((at, r.id, r.version), fault));
                }
            }
        }
        if let Some(((_, regime_id, regime_version), fault)) =
            faults.into_iter().min_by_key(|f| f.0)
        {
            return Err((
                7,
                RosterRefusal::HosInRegime {
                    regime_id,
                    regime_version,
                    fault,
                },
            ));
        }
        advance_history(&mut history, &job.duty.suffix).map_err(|e| (7, RosterRefusal::Hos(e)))?;
        Ok(Prepared {
            id: employee,
            history,
            deadlines,
        })
    }
}
