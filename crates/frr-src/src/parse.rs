//! The parser contract (BD-0025.2): a `Parser` is a pure function of bytes (no network, no clock, no
//! asupersync) from one snapshot's blobs to a canonical table. `BlobStore` and `BlobRef` are
//! `frr-store`'s read side (BD-0024.1), imported, never redeclared.

use frr_core::refusal::RefusalCode;
use frr_store::object::BlobStore;

use crate::custody::{CanonicalRow, CanonicalTable, ParserVersion, Snapshot};

mod canonical;
pub use canonical::{CanonicalDecoder, JsonRow};

/// A typed parse refusal: the code, the offending row if any, and a detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseRefusal {
    pub code: RefusalCode,
    pub row: Option<u64>,
    pub detail: String,
}

/// A parser implementation (BD-0032). A new parser version over the same snapshot writes a new
/// `Interpretation`; the snapshot and its blobs never change.
pub trait Parser {
    type Row: CanonicalRow;

    /// The source this adapter implements, independent of any offered snapshot.
    fn source(&self) -> crate::SrcId;

    fn version(&self) -> ParserVersion;

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<Self::Row>, ParseRefusal>;
}
