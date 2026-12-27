//! Committed activity intervals and keyed contacts. A contact is a point
//! fact and does not split or extend the interval in which it occurred.
use super::{
    ActionId, CauseRef, ClauseId, EmployeeRef, EntityKey, EventKey, EvidenceRef, HosExceptionId,
    JobId, Jurisdiction, LocRef, PrincipalId, RailroadId, TerminalId, Tick, TourId, wire,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityRecord {
    pub employee: EmployeeRef,
    pub activity: ActivityKind,
    pub from: Tick,
    pub to: Tick,
    pub carrier: RailroadId,
    pub tour: TourId,
    pub job: Option<JobId>,
    pub jurisdiction: Jurisdiction,
    pub location: LocRef,
    pub release: Option<ReleaseKind>,
    pub cause: Option<CauseRef>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ActivityKind {
    Operating {
        train: EntityKey,
    },
    YardOrLocalWork {
        job: JobId,
    },
    Securement {
        train: EntityKey,
    },
    AwaitingTransport {
        purpose: TransportPurpose,
    },
    Deadhead {
        to: TerminalId,
        purpose: TransportPurpose,
    },
    AwaitingRelief {
        train: EntityKey,
    },
    AdministrativeHandover,
    OtherMandatoryService {
        cause: CauseRef,
    },
    InterimRelease,
    AwaitingAccommodation,
    Rest {
        at: TerminalId,
        accommodation: bool,
    },
}

/// From the ordered movement instruction, independently of the destination.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum TransportPurpose {
    ToAssignment,
    TowardFinalRelease,
    Other,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ReleaseKind {
    Interim,
    Final,
    Accommodation,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenActivity {
    /// At a view cut, `to` is the evaluation tick. It does not signify release.
    pub facts: ActivityRecord,
    pub opened_by: EventKey,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ActivityEvent {
    Opened {
        facts: ActivityRecord,
        key: EventKey,
    },
    Closed {
        to: Tick,
        key: EventKey,
    },
    Contacted(CrewContact),
    Due {
        clause: ClauseId,
        key: EventKey,
    },
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ContactInitiator {
    Employee,
    Carrier,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewContact {
    pub employee: EmployeeRef,
    pub carrier: RailroadId,
    pub at: EventKey,
    pub initiator: ContactInitiator,
    pub channel: u16,
    pub purpose: u16,
    pub related_contact: Option<EventKey>,
    #[serde(default, with = "wire::optional_evidence")]
    pub evidence: Option<EvidenceRef>,
}

/// Actor input. Only the recipient's delivered contacts belong here.
/// There is deliberately no blanket conversion from the truth journal.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeliveredTimekeeping {
    pub recipient: PrincipalId,
    pub as_of: Tick,
    pub reported: Vec<ActivityRecord>,
    pub contacts: Vec<CrewContact>,
    /// Only proposals delivered to this recipient. Older cuts have no call data.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calls: Vec<super::DeliveredCall>,
}

/// Borrowed truth-side prefix. The evaluation key distinguishes contacts
/// that occurred in the same tick on opposite sides of the cut.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize)]
pub struct ActivityJournalView<'a> {
    pub employee: EmployeeRef,
    pub closed: &'a [ActivityRecord],
    pub contacts: &'a [CrewContact],
    pub open: Option<OpenActivity>,
    pub through: EventKey,
}

/// Decoded owner of a journal prefix. Its wire layout is identical to the view.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityJournal {
    pub employee: EmployeeRef,
    pub closed: Vec<ActivityRecord>,
    pub contacts: Vec<CrewContact>,
    pub open: Option<OpenActivity>,
    pub through: EventKey,
}

impl ActivityJournal {
    pub fn as_view(&self) -> ActivityJournalView<'_> {
        ActivityJournalView {
            employee: self.employee,
            closed: &self.closed,
            contacts: &self.contacts,
            open: self.open,
            through: self.through,
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DutyEvent {
    CallDelivered {
        action: ActionId,
    },
    ReportForDuty {
        employee: EmployeeRef,
        action: ActionId,
    },
    ActivityChange {
        employee: EmployeeRef,
    },
    Release {
        employee: EmployeeRef,
        kind: ReleaseKind,
    },
    Due {
        employee: EmployeeRef,
        clause: ClauseId,
    },
}

// Shared result values only. Each reader classifies the journal independently.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum OnDutyKind {
    Train,
    DeadheadTo,
    OtherService,
    InterimRestCounted,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum LimboKind {
    AwaitingDeadhead,
    DeadheadFrom,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DutyClass {
    OnDuty(OnDutyKind),
    Limbo(LimboKind),
    InterimRest { qualifying: Option<HosExceptionId> },
    OffDuty { at: TerminalId, home: bool },
    AdditionalRest { cause: ClauseId },
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DutyInterval {
    pub employee: EmployeeRef,
    pub class: DutyClass,
    pub from: Tick,
    pub to: Tick,
    pub train: Option<EntityKey>,
    pub cause: Option<CauseRef>,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Intervals")]
pub struct DutyLog {
    pub employee: EmployeeRef,
    pub intervals: Vec<DutyInterval>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Intervals {
    employee: EmployeeRef,
    intervals: Vec<DutyInterval>,
}

impl TryFrom<Intervals> for DutyLog {
    type Error = &'static str;

    fn try_from(value: Intervals) -> Result<Self, Self::Error> {
        Self::new(value.employee, value.intervals)
    }
}

impl DutyLog {
    pub fn new(employee: EmployeeRef, intervals: Vec<DutyInterval>) -> Result<Self, &'static str> {
        if intervals
            .iter()
            .any(|i| i.employee != employee || i.from >= i.to)
            || intervals.windows(2).any(|w| w[0].to != w[1].from)
        {
            return Err("duty intervals must form one contiguous employee log");
        }
        Ok(Self {
            employee,
            intervals,
        })
    }
}
