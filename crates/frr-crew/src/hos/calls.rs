//! Assignment facts delivered to the recipient. Neither an employee list
//! nor a certificate implies a role, a route or a duration.
use super::*;
use frr_core::time::{OperatingCalendar, PinnedZoneRules, ScenarioEpoch, TickInterval};
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewCallAction {
    #[serde(with = "wire::assignment")]
    pub job: AssignmentRef,
    pub employees: SmallVec<[EmployeeRef; 3]>,
    pub on_duty_at: Tick,
    pub relief_of: Option<EntityKey>,
}
impl HosValue for CrewCallAction {}

impl CraftSet {
    pub const ENGINEER: Self = Self(1);
    pub const CONDUCTOR: Self = Self(2);
    pub const BRAKEMAN: Self = Self(4);
    pub const HOSTLER: Self = Self(8);
    pub const YARD_FOREMAN: Self = Self(16);
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewSizeRule {
    pub min: u8,
    /// Only exceptions already resolved for this assignment by the Rule Book.
    pub exceptions: Vec<SizeException>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SizeException {
    pub row: LawVersionId,
    pub valid: TickInterval,
    pub min: u8,
    pub required: CraftSet,
}

/// The row versions are scenario inputs. In the dated Canadian fixture
/// `instrument` names the replacement and `former` the preceding instrument.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CertificationRule {
    pub jurisdiction: Jurisdiction,
    pub craft: CraftSet,
    pub kind: CertKind,
    pub instrument: LawVersionId,
    pub former: Option<LawVersionId>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recognition {
    pub row: LawVersionId,
    pub valid: TickInterval,
    pub from: Jurisdiction,
    pub kind: CertKind,
    pub instrument: LawVersionId,
    pub as_kind: CertKind,
    pub in_jurisdiction: Jurisdiction,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallCalendar {
    pub epoch: ScenarioEpoch,
    pub local: OperatingCalendar,
    pub rules: PinnedZoneRules,
}

/// An explicit protection interval, not a blanket ban on all calls
/// during an availability window. Its length is the undisturbed break.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtectedRest {
    pub employee: EmployeeRef,
    pub interval: TickInterval,
    pub kind: Protection,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
pub enum Protection {
    Statutory,
    Interim,
    Additional,
}

/// Delivered permission for a specific contact, keyed to its actual
/// event. Its evidence must match the recorded contact.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContactPermission {
    pub employee: EmployeeRef,
    pub at: EventKey,
    #[serde(with = "wire::evidence")]
    pub evidence: EvidenceRef,
    pub basis: ContactBasis,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
pub enum ContactBasis {
    Callback { request: EventKey },
    Emergency,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeliveredCall {
    #[serde(with = "wire::assignment")]
    pub job: AssignmentRef,
    pub relief_of: Option<EntityKey>,
    pub report: EventKey,
    /// Already includes organizational latency. Apply the lead only here.
    pub delivered_at: Tick,
    pub rule: CallRule,
    pub lead_draw: u32,
    pub size: CrewSizeRule,
    pub required: CraftSet,
    pub roles: Vec<(EmployeeRef, CraftSet)>,
    pub jurisdictions: Vec<Jurisdiction>,
    pub segments: Vec<SegId>,
    pub certificates: Vec<CertificationRule>,
    pub recognition: Vec<Recognition>,
    pub calendar: CallCalendar,
    pub mark_off: Vec<(EmployeeRef, TickInterval)>,
    pub reserved: Vec<(EmployeeRef, TickInterval, ActionId)>,
    pub protected: Vec<ProtectedRest>,
    pub permissions: Vec<ContactPermission>,
    /// Per-employee plan, including any explicit rest between the
    /// delivered cut and report. These are proposed, never observed.
    pub proposed: Vec<ActivityRecord>,
    /// Optional delivered opening balances, keyed by employee. Never default
    /// an absent counter to zero.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<(EmployeeRef, DutyHistory)>,
}
impl HosValue for DeliveredCall {}
