//! Waybill interprets committed snapshot bytes. Fetching, admission and publication
//! are separate operations. A parser sees only the read side of its own snapshot.
//! See the crate README for the fixture layout and verification commands.
#![forbid(unsafe_code)]

pub mod agtransport;
pub mod carrier;
pub mod csv;
pub mod dwell;
pub mod ep724;
#[cfg(feature = "fixture-adapter")]
pub mod excerpts;
#[cfg(feature = "fixture-adapter")]
pub mod fixture;
pub mod form55;
pub mod form71;
pub mod golden;
pub mod narn;
pub mod narn_replay;
pub mod narn_set;
pub mod portal;
pub mod query;
pub mod r1;
mod registry;
pub mod schema;
mod snapshot;
pub mod tc_crossings;
pub mod units;
pub mod xlsx;
pub mod xwalk;

pub use registry::{ParserRegistration, ParserRegistry, coverage};
pub use snapshot::CommittedSnapshots;

pub use frr_src::{
    SchemaContract, SchemaVersion, SnapshotId, SrcId,
    custody::{CanonicalRow, CanonicalTable, Interpretation, ParserVersion, Snapshot, TableDigest},
    parse::{ParseRefusal, Parser},
};
pub use frr_store::object::{BlobRef, BlobStore};

/// Construct an actor-safe diagnosis. Pass a trusted field description, never source bytes.
pub fn refusal(row: Option<u64>, detail: &'static str) -> ParseRefusal {
    ParseRefusal {
        code: frr_core::refusal::RefusalCode::from_registered(275)
            .expect("registered parse refusal"),
        row,
        detail: detail.into(),
    }
}
