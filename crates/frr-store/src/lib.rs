//! Versioned store contract, memory reference driver, and driver-generic semantic suite (BD-0024).
//!
//! Pure synchronous Foundation-layer crate (determinism class `D0`, zero `asupersync`,
//! zero native `fsqlite`). The native durable driver lives in `frr-runtime` behind the
//! `native-store` feature (BD-0044) and runs this crate's exported `suite` unchanged
//! (BD-0046, BD-0081 / GATE-SUITE-3).

use serde::{Deserialize, Serialize};

pub mod cell;
pub mod compartment;
pub mod idem;
pub mod lease;
pub mod maint;
pub mod memory;
pub mod object;
pub mod read;
#[cfg(feature = "semantic-suite")]
pub mod suite;

pub use cell::{
    CanonicalBatch, CellCommit, CellFault, CellWrite, CellWriter, CrossCellRef, GENESIS_ANCHOR_REF,
    GENESIS_COMMIT_REF, RegionLimits,
};
pub use idem::{IDEM_DISPOSITION_SCHEMA, IdemRow, IdemRowStore, IdemState, IdempotencyKey};
pub use lease::Lease;
pub use maint::{Maintenance, ReclaimClosedReason, ReclaimReport, RetentionPolicy};
pub use object::{
    BlobRef, BlobStore, InlineObject, ObjectFault, ObjectStaging, PublishableObject, Reservation,
    ReservationId, ReservationState, StagedObject,
};
pub use read::{CellRead, CommittedPrefix, ReaderPin};

/// Content-addressing hash algorithm recorded in the store's on-disk format version (BD-0024).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AddressAlgorithm {
    /// HYPOTHESIS (BD-0024): 32-byte BLAKE3 via `frr_core::ContentHash`.
    /// Source snapshot SHA-256 identity is kept as a separate interop field, never the store address.
    Blake3,
}

/// Store format version pinning the content-addressing algorithm so any future hash change is
/// an explicit versioned migration rather than a silent reinterpretation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct StoreFormatVersion {
    pub version: u32,
    pub address_algorithm: AddressAlgorithm,
}

/// Current v1 format version for `frr-store`.
pub const CURRENT_FORMAT_VERSION: StoreFormatVersion = StoreFormatVersion {
    version: 1,
    address_algorithm: AddressAlgorithm::Blake3,
};
