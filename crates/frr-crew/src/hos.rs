//! Factual crew journal and pinned rule values (§20.3–5).
//!
//! Guard and independent verifier share these records, never a classification.
//! A rule's evidence status describes its source. Only the resolved Rule Book
//! rows establish whether the clause operates.

mod assignments;
mod calls;
mod ids;
mod journal;
mod roster;
mod rules;
pub mod synthetic;
mod wire;
mod world;

pub use assignments::*;
pub use calls::*;
pub use ids::*;
pub use journal::*;
pub use roster::*;
pub use rules::*;
pub use wire::HosValue;
pub use world::*;

pub use frr_core::{
    gauge_wire::EvidenceColour,
    ids::PrincipalId,
    key::{EntityKey, EventKey, JobId, LawVersionId, RailroadId, SegId},
    money::Jurisdiction,
    rng::{IntQuantileTable, StreamId},
    service::{AssignmentRef, EvidenceRef, ServiceRun},
    time::Tick,
};
pub use frr_regime::{RegimeId, SourceRef};

#[cfg(test)]
mod tests;
