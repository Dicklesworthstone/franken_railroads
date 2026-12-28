//! Hump, the phase-five yard leaf (§17). The caller owns resource commitments
//! and the event clock. All draws are addressed by entity and visit within a yard.

pub mod arrive;
pub mod brake;
pub mod classify;
pub mod dwell;
pub mod event;
mod fixture;
pub mod inspect;
pub mod interchange;
pub mod local;
pub mod maneuver;
pub mod pull;
pub mod queue;
pub mod spec;
pub mod state;
mod work;

pub use brake::*;
pub use classify::{OverflowCause, SortOrder};
pub use dwell::*;
pub use event::*;
pub use fixture::FixtureYard;
pub use local::{AdmittedLocal, IndustryCall, JobKind, LocalRequest, ShiftSpec, YardJob};
pub use pull::{PullOrder, cut_order};
pub use spec::*;
pub use state::*;
pub use work::{LeadOutage, Securement, WorkCredit};

pub use frr_core::{
    digest::Blake3,
    gauge_wire::EvidenceColour,
    key::{
        BlockId, BrakeTestRuleRef, ConsistRevision, EntityKey, EventKey, ExceptionRef, GrantId,
        HandoffAttemptId, HandoffLineageId, LeadId, ObligationRef, Phase, QualifiedRoleRef,
        RailroadId, ShipperSiteId, TrackEnd, TrackId, UnitId, YardId,
    },
    rng::IntQuantileTable,
    service::{
        AssignmentPurpose, AssignmentRef, BlockTrackAssignment, CarPhaseKind, ConstructiveCause,
        CustodyOn, CustomsHoldId, EvidenceRef, HandoffRefusal, HandoffState, IndustryStop,
        LocalService, MechanicalDisposition, PlacementNotice, PlacementNoticeId, ServiceRun,
        ServiceWindowId, TrackFormulation, WaitCause, WeekTime,
    },
    time::Tick,
};

use smallvec::SmallVec;

#[cfg(test)]
mod tests;
