//! Content-addressed objects, planned-root reservations, staging, and `BlobStore` (BD-0024.1).
//!
//! Object addresses use `frr-core`'s 32-byte BLAKE3 [`ContentHash`] (HYPOTHESIS per BD-0024,
//! recorded in [`crate::StoreFormatVersion`]). A source snapshot's SHA-256 identity is kept as
//! a separate interop field and is never used as the store address.

use core::fmt;
use std::collections::BTreeSet;

use frr_core::ids::CellId;
use frr_core::{ContentHash, Digest};
use serde::{Deserialize, Deserializer, Serialize, de};

/// Content-addressed object reference (§11.3, BD-0024.1).
///
/// Declared once here in `frr-store`; downstream crates such as `frr-src` (BD-0025.2)
/// import `BlobRef` and `BlobStore` rather than redeclaring them.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlobRef(ContentHash);

impl BlobRef {
    /// Wrap an existing content hash as a blob reference.
    pub const fn from_content_hash(hash: ContentHash) -> Self {
        Self(hash)
    }

    /// Compute the canonical content address for `bytes`.
    pub fn for_bytes(bytes: &[u8]) -> Self {
        Self(ContentHash::hash(bytes))
    }

    /// Underlying `ContentHash`.
    pub const fn content_hash(self) -> ContentHash {
        self.0
    }

    /// Underlying `Digest` (same 32-byte BLAKE3 value).
    pub const fn digest(self) -> Digest {
        self.0
    }

    /// Raw 32-byte view.
    pub const fn as_bytes(&self) -> &[u8; 32] {
        self.0.as_bytes()
    }

    /// Raw 32-byte copy.
    pub const fn to_bytes(self) -> [u8; 32] {
        self.0.to_bytes()
    }
}

impl fmt::Display for BlobRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Read side of `frr-store` (§11.3, §33.4, BD-0024.1).
///
/// An object becomes visible through `BlobStore::read` only after its bytes and digest
/// verify and a cell transaction publishes its root.
pub trait BlobStore {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>>;
}

/// Identifier for a durable planned-root reservation within a store.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReservationId(pub u64);

/// Lifecycle state of a planned-root reservation (§33.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ReservationState {
    Active,
    Committed,
    Abandoned,
}

/// Durable reservation of planned object roots before external bytes are installed (§33.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reservation {
    id: ReservationId,
    cell: CellId,
    planned_roots: BTreeSet<BlobRef>,
    state: ReservationState,
}

impl Reservation {
    /// Construct a reservation record (used by store driver implementations).
    pub fn new(id: ReservationId, cell: CellId, planned_roots: BTreeSet<BlobRef>) -> Self {
        Self {
            id,
            cell,
            planned_roots,
            state: ReservationState::Active,
        }
    }

    pub const fn id(&self) -> ReservationId {
        self.id
    }

    pub const fn cell(&self) -> CellId {
        self.cell
    }

    pub fn planned_roots(&self) -> &BTreeSet<BlobRef> {
        &self.planned_roots
    }

    pub const fn state(&self) -> ReservationState {
        self.state
    }

    pub fn contains_root(&self, blob: &BlobRef) -> bool {
        self.planned_roots.contains(blob)
    }

    /// Transition the reservation state (used by driver implementations on commit or abort).
    pub fn with_state(mut self, state: ReservationState) -> Self {
        self.state = state;
        self
    }
}

/// Errors raised while reserving, installing, persisting, or abandoning staged objects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectFault {
    EmptyReservation,
    UnplannedRoot { blob: BlobRef },
    ReservationUnknown(ReservationId),
    ReservationClosed(ReservationId),
    DigestMismatch { expected: BlobRef, actual: BlobRef },
    RegionLimit,
    Durability,
}

impl fmt::Display for ObjectFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyReservation => f.write_str("planned-root reservation cannot be empty"),
            Self::UnplannedRoot { blob } => {
                write!(
                    f,
                    "installed object {blob} was not in the planned-root reservation"
                )
            }
            Self::ReservationUnknown(id) => write!(f, "unknown reservation {}", id.0),
            Self::ReservationClosed(id) => write!(f, "reservation {} is no longer active", id.0),
            Self::DigestMismatch { expected, actual } => {
                write!(
                    f,
                    "object digest mismatch: expected {expected}, got {actual}"
                )
            }
            Self::RegionLimit => f.write_str("object exceeds configured region limit"),
            Self::Durability => f.write_str("object staging or persistence durability failure"),
        }
    }
}

impl std::error::Error for ObjectFault {}

/// Proof token that an external object's bytes were verified against an active [`Reservation`].
///
/// Fields are private so callers cannot forge a `StagedObject` from a bare `Digest` or `BlobRef`
/// without going through [`ObjectStaging::install`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StagedObject {
    blob: BlobRef,
    cell: CellId,
    reservation_id: ReservationId,
    byte_len: usize,
    interop_sha256: Option<[u8; 32]>,
}

impl StagedObject {
    /// Mint a verified `StagedObject` inside an [`ObjectStaging::install`] driver implementation.
    ///
    /// Verifies that the actual digest of `bytes` belongs to `reservation.planned_roots()` and
    /// that the reservation is active.
    pub fn from_verified_install(
        reservation: &Reservation,
        bytes: &[u8],
        interop_sha256: Option<[u8; 32]>,
    ) -> Result<Self, ObjectFault> {
        if reservation.state() != ReservationState::Active {
            return Err(ObjectFault::ReservationClosed(reservation.id()));
        }
        let blob = BlobRef::for_bytes(bytes);
        if !reservation.contains_root(&blob) {
            return Err(ObjectFault::UnplannedRoot { blob });
        }
        Ok(Self {
            blob,
            cell: reservation.cell(),
            reservation_id: reservation.id(),
            byte_len: bytes.len(),
            interop_sha256,
        })
    }

    pub const fn blob(&self) -> BlobRef {
        self.blob
    }

    pub const fn cell(&self) -> CellId {
        self.cell
    }

    pub const fn reservation_id(&self) -> ReservationId {
        self.reservation_id
    }

    pub const fn byte_len(&self) -> usize {
        self.byte_len
    }

    pub const fn interop_sha256(&self) -> Option<[u8; 32]> {
        self.interop_sha256
    }
}

/// Small object payload that bypasses external staging and commits inline inside the metadata
/// transaction (§33.4, BD-0024.1).
///
/// Always carries its verified payload bytes, so a caller cannot fabricate an `InlineObject`
/// from a bare digest — including across serde deserialization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InlineObject {
    blob: BlobRef,
    bytes: Vec<u8>,
    interop_sha256: Option<[u8; 32]>,
}

impl<'de> Deserialize<'de> for InlineObject {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct InlineObjectWire {
            blob: BlobRef,
            bytes: Vec<u8>,
            interop_sha256: Option<[u8; 32]>,
        }
        let raw = InlineObjectWire::deserialize(deserializer)?;
        let expected = BlobRef::for_bytes(&raw.bytes);
        if raw.blob != expected {
            return Err(de::Error::custom(format!(
                "inline object digest mismatch: declared {}, actual {expected}",
                raw.blob
            )));
        }
        Ok(Self {
            blob: raw.blob,
            bytes: raw.bytes,
            interop_sha256: raw.interop_sha256,
        })
    }
}

impl InlineObject {
    /// Construct an inline object from its concrete bytes, computing its content address.
    pub fn new(bytes: Vec<u8>) -> Self {
        let blob = BlobRef::for_bytes(&bytes);
        Self {
            blob,
            bytes,
            interop_sha256: None,
        }
    }

    /// Attach an optional external SHA-256 interop digest (never used as the store address).
    pub const fn with_interop_sha256(mut self, sha256: [u8; 32]) -> Self {
        self.interop_sha256 = Some(sha256);
        self
    }

    pub const fn blob(&self) -> BlobRef {
        self.blob
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn byte_len(&self) -> usize {
        self.bytes.len()
    }

    pub const fn interop_sha256(&self) -> Option<[u8; 32]> {
        self.interop_sha256
    }
}

/// Only a verified [`StagedObject`] or concrete [`InlineObject`] can contribute an object root
/// to a [`crate::cell::CanonicalBatch`]. Bare `Digest` or `BlobRef` values cannot be published
/// directly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PublishableObject {
    Staged(StagedObject),
    Inline(InlineObject),
}

impl PublishableObject {
    pub const fn blob(&self) -> BlobRef {
        match self {
            Self::Staged(s) => s.blob(),
            Self::Inline(i) => i.blob(),
        }
    }

    pub fn byte_len(&self) -> usize {
        match self {
            Self::Staged(s) => s.byte_len(),
            Self::Inline(i) => i.byte_len(),
        }
    }
}

impl From<StagedObject> for PublishableObject {
    fn from(value: StagedObject) -> Self {
        Self::Staged(value)
    }
}

impl From<InlineObject> for PublishableObject {
    fn from(value: InlineObject) -> Self {
        Self::Inline(value)
    }
}

/// Durable planned-root reservation, byte staging, persistence, and explicit abandonment (§33.4).
pub trait ObjectStaging {
    /// Durably reserve `planned_roots` for `cell` before installing external bytes.
    fn reserve(
        &mut self,
        cell: CellId,
        planned_roots: Vec<BlobRef>,
    ) -> Result<Reservation, ObjectFault>;

    /// Verify `bytes` against `reservation` and stage them (volatile until [`Self::persist`]).
    fn install(
        &mut self,
        reservation: &Reservation,
        bytes: &[u8],
    ) -> Result<StagedObject, ObjectFault>;

    /// Durably persist staged bytes so a subsequent root publication never references volatile data.
    fn persist(&mut self, staged: &StagedObject) -> Result<(), ObjectFault>;

    /// Explicitly resolve an uncommitted reservation by aborting it; unreferenced staged bytes
    /// become eligible for reclamation.
    fn abandon(&mut self, reservation: &Reservation) -> Result<(), ObjectFault>;

    /// Active (uncommitted, unabandoned) reservations currently held for `cell`.
    fn active_reservations(&self, cell: CellId) -> Vec<Reservation>;
}
