//! Authority, separation and securement checks. A legal set lists independent
//! candidates, never a simultaneous allocation. Only the committed world
//! below can turn a candidate into rights to use simulated track.
use crate::{EventKey, Tick, authority::*};
use frr_core::{
    ContentHash,
    key::{EntityKey, GrantId, SegId, UnitId},
    quantity::Mm,
    refusal::RefusalCode,
    time::TickInterval,
};
use frr_net_schema::rights::{AdmissionRequest, RightsFinding};
use std::collections::{BTreeMap, BTreeSet};

mod checks;
mod digest;
mod monitors_sep;
mod protection;
mod securement;
mod separation;
mod timing;
mod witness;
mod world;

pub use monitors_sep::*;
pub use protection::*;
pub use securement::*;
pub use separation::*;
pub use timing::*;
pub use witness::*;

pub use world::{AuthorityWorld, Release, TruthView};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrivateReason {
    Physical(AuthorityError),
    Separation(UnitId, SeparationShortfall),
    Securement(SecurementShortfall),
    Timing(TimingShortfall),
    WorkWindow(UnitId),
    PtcLimit(UnitId),
    Control(UnitId, ControlFault),
    WrongDispatcher(UnitId),
    WrongAuthority(UnitId),
    SignalHeld(UnitId),
    Rights(Box<RightsFinding>),
    StopOrder(UnitId),
    InvalidPath,
    WrongBinding,
    UnknownTrain(TrainKey),
    DuplicateTrain(TrainKey),
    Busy(TrainKey),
    ResourceClaim(EntityKey),
    MissingResource(UnitId),
    Projection(ProjectionError),
    Maintenance(frr_mow::MowRefusal),
    StaleEvent,
    StaleChoice,
    NotExpired,
}

impl From<AuthorityError> for PrivateReason {
    fn from(e: AuthorityError) -> Self {
        match e {
            AuthorityError::PossessionConflict { unit, .. } => Self::WorkWindow(unit),
            other => Self::Physical(other),
        }
    }
}
impl From<ProjectionError> for PrivateReason {
    fn from(e: ProjectionError) -> Self {
        Self::Projection(e)
    }
}

impl From<SecurementShortfall> for PrivateReason {
    fn from(s: SecurementShortfall) -> Self {
        Self::Securement(s)
    }
}
impl From<TimingShortfall> for PrivateReason {
    fn from(s: TimingShortfall) -> Self {
        Self::Timing(s)
    }
}

impl PrivateReason {
    /// A truth-side reason must never be forwarded to an actor.
    pub fn truth_code(&self) -> Option<RefusalCode> {
        use AuthorityError::*;
        if matches!(self, Self::Separation(..)) {
            return RefusalCode::from_registered(732);
        }
        if matches!(self, Self::Securement(_)) {
            return RefusalCode::from_registered(733);
        }
        let Self::Physical(failure) = self else {
            return None;
        };
        RefusalCode::from_registered(match failure {
            Capacity(_) => 701,
            OpposingDirection(_) => 702,
            MissingExit { .. } => 703,
            Clearance(_) => 704,
            Conflict { .. } => 705,
            _ => return None,
        })
    }
    fn visible_code(&self) -> Option<RefusalCode> {
        match self {
            Self::Separation(..) => RefusalCode::from_registered(411),
            Self::Securement(_) => RefusalCode::from_registered(412),
            _ => self.visible_length_code(),
        }
    }
    /// Only call on a decision recomputed over actor-visible facts.
    pub fn visible_length_code(&self) -> Option<RefusalCode> {
        match self {
            Self::Physical(AuthorityError::Clearance(_)) => RefusalCode::from_registered(401),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrantChoice {
    pub request: RequestId,
    pub reservation: Option<ClearanceReservation>,
    pub clearances: Vec<ClearanceReservation>,
    pub caps: Vec<(UnitId, Option<u32>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalSet {
    pub grants: Vec<GrantChoice>,
    pub view_digest: ContentHash,
    pub refused: Vec<(RequestId, PrivateReason)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuedGrant {
    pub id: GrantId,
    pub choice: GrantChoice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdmittedEntry {
    pub train: TrainKey,
    pub unit: UnitId,
    pub grant: GrantId,
    pub at: EventKey,
    pub max_mm_s: Option<u32>,
}

struct Candidate {
    reservation: Reservation,
    checks: Vec<SeparationCheck>,
    clocks: BTreeMap<UnitId, OccupancyClock>,
    choice: GrantChoice,
}

/// Evaluation on delivered facts returns no private reason or hidden cut.
pub fn visible_grant(
    delivered: &impl AuthorityView,
    request: &AuthorityRequest,
    rules: &AuthorityRules,
) -> Result<GrantChoice, Option<RefusalCode>> {
    checks::candidate(delivered, request, rules)
        .map(|c| c.choice)
        .map_err(|e| e.visible_code())
}

pub fn visible_unattend(
    delivered: &RuleView,
    proof: &SecurementProof,
    at: EventKey,
) -> Result<SecurementAssessment, RefusalCode> {
    proof
        .check(delivered, at)
        .and_then(|v| {
            if v.adequate == Some(false) {
                Err(SecurementShortfall::Inadequate)
            } else {
                Ok(v)
            }
        })
        .map_err(|e| {
            PrivateReason::Securement(e)
                .visible_code()
                .expect("registered RC-412")
        })
}

pub fn legal_set(
    v: &impl AuthorityView,
    reqs: &[AuthorityRequest],
    rules: &AuthorityRules,
) -> LegalSet {
    let mut grants = Vec::new();
    let mut refused = Vec::new();
    let ordered = reqs.iter().map(|r| (r.id(), r)).collect::<BTreeMap<_, _>>();
    let view_digest = digest::view(v, &ordered, rules);
    for (id, request) in ordered {
        match checks::candidate(v, request, rules) {
            Ok(c) => grants.push(c.choice),
            Err(e) => refused.push((id, e)),
        }
    }
    LegalSet {
        grants,
        refused,
        view_digest,
    }
}
