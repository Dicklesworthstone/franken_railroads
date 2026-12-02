//! A role needs at most its two earliest eligible members. Only the other
//! position can displace that role's first choice.
use super::*;
use std::cmp::{max, min};

impl Roster {
    /// Submit jobs in (delivered call tick, assignment reference) order.
    /// Initial turns precede returns. Employees rejoin their new terminal
    /// board in release order. Select the first complete board pair.
    pub fn assign(
        &mut self,
        job: &CrewJob,
        regimes: &[HosRegime],
    ) -> Result<CallOutcome, RosterError> {
        let duty = self.validate_call(job, regimes)?;
        let mut board: Vec<_> = self.members.values().collect();
        board.sort_unstable_by_key(|m| (m.last_job, m.employee.board_rank, m.employee.id));
        let mut candidates = [Vec::new(), Vec::new()];
        let mut rejections = Vec::new();
        for (rank, member) in board.into_iter().enumerate() {
            for (i, role) in ROLES.into_iter().enumerate() {
                if candidates[i].len() == 2 {
                    continue;
                }
                match member.project(job, duty, role, regimes) {
                    Ok(_) => candidates[i].push((rank, member.employee.id)),
                    Err((_, reason)) => rejections.push(CandidateRejection {
                        employee: member.employee.id,
                        role,
                        reason,
                    }),
                }
            }
            if candidates.iter().all(|c| c.len() == 2) {
                break;
            }
        }
        let [engineers, conductors] = candidates;
        let mut pairs = Vec::new();
        for &(e, engineer) in &engineers {
            for &(c, conductor) in &conductors {
                if engineer != conductor {
                    pairs.push(((min(e, c), max(e, c), e), engineer, conductor));
                }
            }
        }
        if let Some((_, engineer, conductor)) = pairs.into_iter().min() {
            let members = [(Role::Engineer, engineer), (Role::Conductor, conductor)];
            let prepared = self.prepare(job, &members, regimes).map_err(|_| {
                RosterError::InvalidJob("selected candidates disagree with named crew")
            })?;
            let deadlines = self.commit(job, prepared);
            return Ok(CallOutcome::Call {
                engineer,
                conductor,
                deadlines,
            });
        }
        if let (Some((_, e)), Some((_, c))) = (engineers.first(), conductors.first())
            && e == c
        {
            rejections.push(CandidateRejection {
                employee: *e,
                role: Role::Conductor,
                reason: RosterRefusal::DuplicateRole(*e),
            });
        }
        self.frontier = Some((job.call_at, job.id));
        Ok(CallOutcome::Hold { rejections })
    }

    /// Reserve both named employees only after preparing both full histories.
    pub fn assign_named(
        &mut self,
        job: &CrewJob,
        members: &[(Role, EmployeeRef)],
        regimes: &[HosRegime],
    ) -> Result<Vec<EmployeeDeadlines>, RosterRefusal> {
        self.assign_named_detailed(job, members, regimes)
            .map_err(|refusal| refusal.reason)
    }

    /// Keep the identity of the limiting member when rechecking an issued call.
    pub fn assign_named_detailed(
        &mut self,
        job: &CrewJob,
        members: &[(Role, EmployeeRef)],
        regimes: &[HosRegime],
    ) -> Result<Vec<EmployeeDeadlines>, NamedRefusal> {
        let prepared = self.prepare(job, members, regimes)?;
        Ok(self.commit(job, prepared))
    }

    fn commit(
        &mut self,
        job: &CrewJob,
        prepared: [projection::Prepared; 2],
    ) -> Vec<EmployeeDeadlines> {
        let mut deadlines = Vec::new();
        for p in prepared {
            let member = self.members.get_mut(&p.id).expect("validated named member");
            member.last_job = Some((p.history.through, job.id));
            member.employee.history = p.history;
            member.employee.terminal = job.destination;
            deadlines.extend(p.deadlines);
        }
        self.assigned.insert(job.id);
        self.frontier = Some((job.call_at, job.id));
        deadlines
    }
}
