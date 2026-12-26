//! Waybill interprets committed snapshot bytes. Fetching, admission and publication
//! are separate operations. A parser sees only the read side of its own snapshot.
//! See the crate README for the fixture layout and verification commands.
#![forbid(unsafe_code)]

pub mod golden;
pub mod schema;

pub use frr_src::{
    SchemaContract, SchemaVersion, SnapshotId, SrcId,
    custody::{CanonicalRow, CanonicalTable, Interpretation, ParserVersion, Snapshot, TableDigest},
    parse::{ParseRefusal, Parser},
};
pub use frr_store::object::{BlobRef, BlobStore};
