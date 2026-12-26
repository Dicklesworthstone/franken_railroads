//! Hump, the phase-five yard leaf (§17). The caller owns resource commitments
//! and the event clock. All draws are addressed by train and visit within a yard.

pub mod arrive;
pub mod dwell;
pub mod event;
mod fixture;
pub mod inspect;
pub mod spec;
pub mod state;

pub use dwell::{Stage, VisitDwell};
pub use event::*;
pub use fixture::FixtureYard;
pub use spec::*;
pub use state::*;

pub use frr_core::{
    digest::Blake3,
    gauge_wire::EvidenceColour,
    key::{
        BlockId, ConsistRevision, EntityKey, EventKey, GrantId, HandoffAttemptId, HandoffLineageId,
        LeadId, Phase, RailroadId, ShipperSiteId, TrackEnd, TrackId, UnitId, YardId,
    },
    rng::IntQuantileTable,
    service::{
        BlockTrackAssignment, CustomsHoldId, EvidenceRef, HandoffRefusal, HandoffState,
        IndustryStop, LocalService, MechanicalDisposition, PlacementNotice, PlacementNoticeId,
        ServiceRun, TrackFormulation, WaitCause, WeekTime,
    },
    time::Tick,
};

use smallvec::SmallVec;
