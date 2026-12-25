//! Section Gang (BD-0102.2). The caller supplies ordered crossings and a
//! dated, pinned asset view. A forecast kernel never writes to that history.
//! All priors here are case-author assumptions for synthetic worlds.
#![forbid(unsafe_code)]

pub mod brake;
mod cards;
mod clock;
mod condition;
mod kernel;
mod law;
mod passage;
mod priors;

pub use cards::*;
pub use clock::*;
pub use condition::*;
pub use kernel::*;
pub use law::*;
pub use passage::*;
pub use priors::*;

pub use frr_assets::{
    AssetId, AssetKind, ClaimRef, CompletedWorkId, InstallationId, MappingVersionId, MowCategory,
    SpanRole, TwinVersionRef,
};
pub use frr_core::{
    ContentHash,
    key::{EventKey, MechanismId, WorkScopeRef},
    quantity::{MeasureUnitId, Mm, ReportUnit},
    rng::DrawKey,
    service::EvidenceRef,
    time::{Tick, UtcMillis},
};
pub use frr_net_schema::{LinkVersionRef, SpanRef as SpanCoverage, TrackSlot};
