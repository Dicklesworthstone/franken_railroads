//! Authored synthetic duty rules and factual activity. All times use scenario milliseconds.
//! Rule application and activity classification live in the projection module.
use frr_core::{Digest, key::EntityKey, time::Tick};
use serde::{Deserialize, Serialize};

pub type EmployeeRef = EntityKey;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HosRegime {
    pub scenario: Digest,
    pub id: u32,
    pub version: u32,
    pub minimum_rest_ms: u64,
    pub max_tour_duty_ms: u64,
    pub rolling: Option<RollingCap>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RollingCap {
    pub window_ms: u64,
    pub max_duty_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum HistoryBasis {
    Missing,
    /// Only the recorded interval is known. Earlier time cannot supply rest or zero duty.
    Observed,
    /// The author declares uninterrupted rest and zero duty before the first record.
    DeclaredRested {
        scenario: Digest,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DutyHistory {
    pub employee: EmployeeRef,
    pub basis: HistoryBasis,
    pub from: Tick,
    pub through: Tick,
    pub records: Vec<ActivityRecord>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityRecord {
    pub from: Tick,
    pub to: Tick,
    pub activity: ActivityKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    Operating,
    YardOrLocalWork,
    Securement,
    AdministrativeHandover,
    OtherMandatoryService,
    DeadheadToAssignment,
    CarrierContact,
    AwaitingRelief,
    AwaitingTransport,
    DeadheadTowardRelease,
    AwaitingAccommodation,
    InterimRelease,
    Rest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartKind {
    Report,
    Continue,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DutyProposal {
    pub start: StartKind,
    /// Full contiguous sequence from the history cut, including securement and handover.
    pub suffix: Vec<ActivityRecord>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Clause {
    MinimumRest,
    TourDuty,
    RollingDuty,
    ClockRange,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmployeeDeadlines {
    pub employee: EmployeeRef,
    pub regime_id: u32,
    pub regime_version: u32,
    /// Last operating tick when extending the final operating interval and shifting its tail.
    pub operating: Option<Tick>,
    /// Last release tick when adding mandatory work immediately before release.
    pub final_release: Tick,
    pub operating_clauses: Vec<Clause>,
    pub release_clauses: Vec<Clause>,
    pub tour_duty_ms: u64,
    pub rolling_peak_ms: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum DutyFault {
    InvalidRegime,
    WrongEmployee,
    WrongScenario,
    InvalidHistory,
    InvalidProposal,
    MissingSecurement,
    HistoryMissing {
        clause: Clause,
    },
    RestRequired {
        earliest_report: Option<Tick>,
    },
    NoActiveTour,
    LimitExceeded {
        clause: Clause,
        at: Tick,
        used_ms: u64,
        limit_ms: u64,
    },
}
