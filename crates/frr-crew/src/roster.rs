//! [`eligible`] checks a delivered call against factual journals and qualifications.
//! The earlier finite timetable keeps its separate board and preview types.
//!
//! First-out extra board for an authored two-person agreement. Certificates
//! must cover report in every named jurisdiction, territories the whole duty.
//! Calls are delivered only after release and required rest.
use crate::hos::synthetic::{
    DutyFault, DutyHistory, DutyProposal, EmployeeDeadlines, EmployeeRef, HosRegime,
};
use frr_core::{
    key::RailroadId,
    service::AssignmentRef,
    time::{Tick, TickInterval},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};
mod call;
mod firstout;
mod hours;
mod projection;
mod qualify;
#[cfg(test)]
mod tests;

pub use crate::hos::CrewCallAction;
pub use call::{
    CrewRepair, HosRefusal, HosRepair, QualificationGap, QualificationView, RosterRefusal, eligible,
};

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Engineer,
    Conductor,
}
const ROLES: [Role; 2] = [Role::Engineer, Role::Conductor];

/// Existing authored scenarios operate on the owner carrier's board.
pub const fn default_operating_carrier() -> RailroadId {
    RailroadId::new_checked(1)
}

pub fn default_operating_carriers() -> Vec<RailroadId> {
    vec![default_operating_carrier()]
}

fn is_default_operating_carrier(carrier: &RailroadId) -> bool {
    *carrier == default_operating_carrier()
}

fn is_default_operating_carriers(carriers: &[RailroadId]) -> bool {
    carriers == [default_operating_carrier()]
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Certification {
    pub role: Role,
    pub jurisdiction: u32,
    pub valid: TickInterval,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerritoryQualification {
    pub territory: u32,
    pub valid: TickInterval,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Employee {
    pub id: EmployeeRef,
    /// Authored authorization to serve these operators, not an employment or
    /// ownership claim. The same employee retains one duty history across them.
    #[serde(
        default = "default_operating_carriers",
        skip_serializing_if = "is_default_operating_carriers"
    )]
    pub operating_carriers: Vec<RailroadId>,
    pub terminal: u32,
    /// Lower ranks go first on the initial board; identity breaks ties.
    pub board_rank: u32,
    pub certificates: Vec<Certification>,
    pub territories: Vec<TerritoryQualification>,
    pub mark_off: Vec<TickInterval>,
    /// The scenario declares otherwise unassigned time in these windows as rest.
    #[serde(default)]
    pub rest_windows: Vec<TickInterval>,
    pub history: DutyHistory,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewJob {
    #[serde(with = "assignment_wire")]
    pub id: AssignmentRef,
    /// The railroad physically operating this duty, separate from a freight
    /// customer's commercial carrier under a haulage agreement.
    #[serde(
        default = "default_operating_carrier",
        skip_serializing_if = "is_default_operating_carrier"
    )]
    pub operating_carrier: RailroadId,
    pub origin: u32,
    pub destination: u32,
    pub territories: Vec<u32>,
    pub jurisdictions: Vec<u32>,
    pub call_at: Tick,
    pub lead_ms: u64,
    pub duty: DutyProposal,
}

mod assignment_wire {
    use frr_core::service::{AssignmentId, AssignmentRef};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub(super) fn serialize<S: Serializer>(id: &AssignmentRef, s: S) -> Result<S::Ok, S::Error> {
        [id.id.get(), id.version].serialize(s)
    }
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<AssignmentRef, D::Error> {
        let [id, version] = <[u32; 2]>::deserialize(d)?;
        Ok(AssignmentRef {
            id: AssignmentId::new(id),
            version,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoardRefusal {
    Roster(RosterError),
    IncompleteCrew {
        missing: Role,
    },
    DuplicateMember(EmployeeRef),
    DuplicateRole(EmployeeRef),
    UnknownEmployee(EmployeeRef),
    OperatingCarrier {
        employee: EmployeeRef,
        carrier: RailroadId,
    },
    MissingCertificate {
        employee: EmployeeRef,
        role: Role,
        jurisdiction: u32,
    },
    ExpiredCertificate {
        employee: EmployeeRef,
        role: Role,
        jurisdiction: u32,
    },
    Territory {
        employee: EmployeeRef,
        territory: u32,
    },
    Reserved {
        employee: EmployeeRef,
        by: AssignmentRef,
        until: Tick,
    },
    WrongTerminal {
        employee: EmployeeRef,
        at: u32,
        needed: u32,
    },
    Unavailable {
        employee: EmployeeRef,
        until: Tick,
    },
    CallLead {
        earliest_report: Tick,
    },
    Hos(DutyFault),
    HosInRegime {
        regime_id: u32,
        regime_version: u32,
        fault: DutyFault,
    },
}
/// Failed eligibility of a named crew. Whole-job errors have no individual member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedRefusal {
    pub member: Option<(Role, EmployeeRef)>,
    pub reason: BoardRefusal,
}

impl From<BoardRefusal> for NamedRefusal {
    fn from(reason: BoardRefusal) -> Self {
        Self {
            member: None,
            reason,
        }
    }
}

impl BoardRefusal {
    fn first_breach(&self) -> Option<Tick> {
        match self {
            Self::HosInRegime {
                fault: DutyFault::LimitExceeded { at, .. },
                ..
            }
            | Self::Hos(DutyFault::LimitExceeded { at, .. }) => Some(*at),
            _ => None,
        }
    }

    pub const fn code(&self) -> &'static str {
        match self {
            Self::Roster(_) => "invalid_request",
            Self::IncompleteCrew { .. } => "incomplete_crew",
            Self::DuplicateMember(_) => "duplicate_member",
            Self::DuplicateRole(_) => "duplicate_role",
            Self::UnknownEmployee(_) => "unknown_employee",
            Self::OperatingCarrier { .. } => "operating_carrier",
            Self::MissingCertificate { .. } => "missing_certificate",
            Self::ExpiredCertificate { .. } => "expired_certificate",
            Self::Territory { .. } => "territory",
            Self::Reserved { .. } => "reserved",
            Self::WrongTerminal { .. } => "wrong_terminal",
            Self::Unavailable { .. } => "unavailable",
            Self::CallLead { .. } => "call_lead",
            Self::Hos(_) | Self::HosInRegime { .. } => "hos",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidateRejection {
    pub employee: EmployeeRef,
    pub role: Role,
    pub reason: BoardRefusal,
}
#[derive(Debug, Clone)]
pub enum CallOutcome {
    Call {
        engineer: EmployeeRef,
        conductor: EmployeeRef,
        deadlines: Vec<EmployeeDeadlines>,
    },
    Hold {
        rejections: Vec<CandidateRejection>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RosterError {
    WrongEmployeeKind(EmployeeRef),
    WrongHistoryEmployee(EmployeeRef),
    DuplicateEmployee(EmployeeRef),
    InvalidInterval(EmployeeRef),
    InvalidJob(&'static str),
    OutOfOrder,
    AlreadyAssigned(AssignmentRef),
}
impl fmt::Display for RosterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "crew roster: {self:?}")
    }
}
impl std::error::Error for RosterError {}

#[derive(Debug, Clone)]
struct BoardMember {
    employee: Employee,
    last_job: Option<(Tick, AssignmentRef)>,
}

#[derive(Debug, Clone)]
pub struct Roster {
    members: BTreeMap<EmployeeRef, BoardMember>,
    assigned: BTreeSet<AssignmentRef>,
    frontier: Option<(Tick, AssignmentRef)>,
}
impl Roster {
    pub fn new(employees: Vec<Employee>) -> Result<Self, RosterError> {
        let mut members = BTreeMap::new();
        for mut employee in employees {
            let id = employee.id;
            if id.kind().code() != 8 {
                return Err(RosterError::WrongEmployeeKind(id));
            }
            if employee.history.employee != id {
                return Err(RosterError::WrongHistoryEmployee(id));
            }
            employee.operating_carriers.sort_unstable();
            employee.operating_carriers.dedup();
            employee.rest_windows.sort_by_key(|w| (w.start, w.end));
            employee
                .territories
                .sort_by_key(|q| (q.territory, q.valid.start, q.valid.end));
            if employee
                .certificates
                .iter()
                .map(|c| c.valid)
                .chain(employee.territories.iter().map(|q| q.valid))
                .chain(employee.rest_windows.iter().copied())
                .chain(employee.mark_off.iter().copied())
                .any(|i| i.is_empty())
            {
                return Err(RosterError::InvalidInterval(id));
            }
            if members
                .insert(
                    id,
                    BoardMember {
                        employee,
                        last_job: None,
                    },
                )
                .is_some()
            {
                return Err(RosterError::DuplicateEmployee(id));
            }
        }
        Ok(Self {
            members,
            assigned: BTreeSet::new(),
            frontier: None,
        })
    }

    /// State after accepted calls. An employee en route is reserved until release.
    pub fn employee(&self, id: EmployeeRef) -> Option<&Employee> {
        self.members.get(&id).map(|m| &m.employee)
    }
}

/// Preview an authored board assignment without committing it to the timetable.
/// Deadlines are returned in engineer, conductor order, then input profile order.
pub fn preview(
    roster: &Roster,
    job: &CrewJob,
    members: &[(Role, EmployeeRef)],
    regimes: &[HosRegime],
) -> Result<Vec<EmployeeDeadlines>, BoardRefusal> {
    Ok(roster
        .prepare(job, members, regimes)
        .map_err(|refusal| refusal.reason)?
        .into_iter()
        .flat_map(|p| p.deadlines)
        .collect())
}
