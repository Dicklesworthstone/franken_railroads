//! Authority cells, commits, `CanonicalBatch`, `CellWriter`, and the §33.4 commit pipeline (BD-0024.1).
//!
//! # Type-level root-last guarantee (`BD-0024.1` test 6)
//!
//! A batch cannot publish a bare `Digest` or `BlobRef` as an object root without first staging
//! and verifying bytes through [`crate::object::ObjectStaging`] or supplying concrete inline
//! bytes via [`crate::object::InlineObject`]:
//!
//! ```compile_fail,E0308
//! use frr_core::Digest;
//! use frr_store::cell::CanonicalBatch;
//!
//! let bare_root = Digest::hash(b"unstaged-bytes");
//! let _batch = CanonicalBatch::new(vec![]).with_object(bare_root);
//! ```
//!
//! ```compile_fail,E0308
//! use frr_store::cell::CanonicalBatch;
//! use frr_store::object::BlobRef;
//!
//! let bare_ref = BlobRef::for_bytes(b"unstaged-bytes");
//! let _batch = CanonicalBatch::new(vec![]).with_object(bare_ref);
//! ```
//!
//! Matching compiling controls (identical except they supply a verified [`crate::object::InlineObject`]
//! or [`crate::object::StagedObject`], proving each negative test above fails only because bare
//! digests/refs are rejected):
//!
//! ```
//! use frr_store::cell::CanonicalBatch;
//! use frr_store::object::{InlineObject, PublishableObject};
//!
//! let inline = InlineObject::new(b"verified-inline-bytes".to_vec());
//! let expected_root = inline.blob().digest();
//! let batch = CanonicalBatch::new(vec![]).with_object(PublishableObject::Inline(inline));
//! assert_eq!(batch.object_roots(), vec![expected_root]);
//! ```
//!
//! ```
//! use frr_core::ids::CellId;
//! use frr_core::Digest;
//! use frr_store::cell::CanonicalBatch;
//! use frr_store::memory::MemoryStore;
//! use frr_store::object::{BlobRef, ObjectStaging, PublishableObject};
//!
//! let mut store = MemoryStore::new();
//! let cell = CellId::from_digest(Digest::hash(b"doctest-cell"));
//! let bytes = b"verified-staged-bytes";
//! let blob = BlobRef::for_bytes(bytes);
//! let res = store.reserve(cell, vec![blob]).unwrap();
//! let staged = store.install(&res, bytes).unwrap();
//! let batch = CanonicalBatch::new(vec![]).with_object(PublishableObject::Staged(staged));
//! assert_eq!(batch.object_roots(), vec![blob.digest()]);
//! ```

use core::fmt;

use frr_core::Digest;
use frr_core::ids::{AnchorRef, CellCommitRef, CellId};
use serde::{Deserialize, Deserializer, Serialize, de};

use crate::idem::IdempotencyKey;
use crate::object::{BlobRef, InlineObject, PublishableObject, StagedObject};

/// Genesis commit reference for an authority cell before its first committed write.
pub const GENESIS_COMMIT_REF: CellCommitRef =
    CellCommitRef::from_digest(Digest::from_bytes([0u8; 32]));

/// Genesis anchor reference for an empty cell prefix.
pub const GENESIS_ANCHOR_REF: AnchorRef = AnchorRef::from_digest(Digest::from_bytes([0u8; 32]));

const BATCH_DOMAIN_TAG: &[u8] = b"frr.store.canonical_batch/1\0";
const PROPOSAL_DOMAIN_TAG: &[u8] = b"frr.store.proposal_digest/1\0";
const COMMIT_DOMAIN_TAG: &[u8] = b"frr.store.cell_commit/1\0";

/// Cross-cell object reference checked at the declared target anchor (§33.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CrossCellRef {
    pub target_cell: CellId,
    pub target_anchor: AnchorRef,
    pub blob: BlobRef,
}

/// Published authority-cell commit record (verbatim §33.4 fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellCommit {
    pub cell: CellId,
    pub writer_epoch: u64,
    pub seq: u64,
    pub previous: Digest,
    pub read_anchor: AnchorRef,
    pub object_roots: Vec<Digest>,
}

impl CellCommit {
    /// Deterministic canonical commit reference derived from every field of this commit.
    pub fn commit_ref(&self) -> CellCommitRef {
        let mut buf = Vec::with_capacity(
            COMMIT_DOMAIN_TAG.len() + 32 + 8 + 8 + 32 + 32 + 8 + self.object_roots.len() * 32,
        );
        buf.extend_from_slice(COMMIT_DOMAIN_TAG);
        buf.extend_from_slice(&self.cell.to_bytes());
        buf.extend_from_slice(&self.writer_epoch.to_be_bytes());
        buf.extend_from_slice(&self.seq.to_be_bytes());
        buf.extend_from_slice(self.previous.as_bytes());
        buf.extend_from_slice(&self.read_anchor.to_bytes());
        buf.extend_from_slice(&(self.object_roots.len() as u64).to_be_bytes());
        for root in &self.object_roots {
            buf.extend_from_slice(root.as_bytes());
        }
        CellCommitRef::from_digest(Digest::hash(&buf))
    }

    /// Committed anchor reference identifying the prefix ending at this commit.
    pub fn anchor_ref(&self) -> AnchorRef {
        AnchorRef::from_digest(self.commit_ref().digest())
    }
}

/// Canonical-order records proposed for one cell commit (§33.4, BD-0024.1).
///
/// The `root` field binds the exact order of `records` (re-verified on deserialization).
/// Object roots can be attached only through [`PublishableObject`] (verified [`StagedObject`]
/// or concrete [`InlineObject`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CanonicalBatch {
    records: Vec<Digest>,
    root: Digest,
    objects: Vec<PublishableObject>,
    cross_cell_refs: Vec<CrossCellRef>,
    read_anchor: Option<AnchorRef>,
    disposition: Vec<u8>,
    receipt: Vec<u8>,
}

impl<'de> Deserialize<'de> for CanonicalBatch {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct CanonicalBatchWire {
            records: Vec<Digest>,
            root: Digest,
            objects: Vec<PublishableObject>,
            cross_cell_refs: Vec<CrossCellRef>,
            read_anchor: Option<AnchorRef>,
            disposition: Vec<u8>,
            receipt: Vec<u8>,
        }
        let raw = CanonicalBatchWire::deserialize(deserializer)?;
        let expected = Self::compute_records_root(&raw.records);
        if raw.root != expected {
            return Err(de::Error::custom(format!(
                "canonical batch root mismatch: declared {}, actual {expected}",
                raw.root
            )));
        }
        Ok(Self {
            records: raw.records,
            root: raw.root,
            objects: raw.objects,
            cross_cell_refs: raw.cross_cell_refs,
            read_anchor: raw.read_anchor,
            disposition: raw.disposition,
            receipt: raw.receipt,
        })
    }
}

impl CanonicalBatch {
    /// Build a canonical batch whose `root` deterministically commits to `records` in exact order.
    pub fn new(records: Vec<Digest>) -> Self {
        let root = Self::compute_records_root(&records);
        Self {
            records,
            root,
            objects: Vec::new(),
            cross_cell_refs: Vec::new(),
            read_anchor: None,
            disposition: Vec::new(),
            receipt: Vec::new(),
        }
    }

    /// Compute the canonical ordered root over `records`.
    pub fn compute_records_root(records: &[Digest]) -> Digest {
        let mut buf = Vec::with_capacity(BATCH_DOMAIN_TAG.len() + 8 + records.len() * 32);
        buf.extend_from_slice(BATCH_DOMAIN_TAG);
        buf.extend_from_slice(&(records.len() as u64).to_be_bytes());
        for record in records {
            buf.extend_from_slice(record.as_bytes());
        }
        Digest::hash(&buf)
    }

    /// Attach a verified staged or inline object to be published with this batch.
    pub fn with_object(mut self, object: PublishableObject) -> Self {
        self.objects.push(object);
        self
    }

    /// Attach a verified staged object to be published with this batch.
    pub fn with_staged(self, staged: StagedObject) -> Self {
        self.with_object(PublishableObject::Staged(staged))
    }

    /// Attach a concrete inline small object to commit inside the metadata transaction.
    pub fn with_inline(self, inline: InlineObject) -> Self {
        self.with_object(PublishableObject::Inline(inline))
    }

    /// Declare a cross-cell object reference to verify at its declared target anchor.
    pub fn with_cross_cell_ref(mut self, cref: CrossCellRef) -> Self {
        self.cross_cell_refs.push(cref);
        self
    }

    /// Declare the cell read anchor from which this proposal was prepared.
    pub const fn with_read_anchor(mut self, anchor: AnchorRef) -> Self {
        self.read_anchor = Some(anchor);
        self
    }

    /// Attach opaque Cab disposition (`frr.idem.disposition/1`) and immutable receipt bytes
    /// to store atomically in the idempotency row.
    pub fn with_idem_payload(mut self, disposition: Vec<u8>, receipt: Vec<u8>) -> Self {
        self.disposition = disposition;
        self.receipt = receipt;
        self
    }

    pub fn records(&self) -> &[Digest] {
        &self.records
    }

    pub const fn root(&self) -> Digest {
        self.root
    }

    pub fn objects(&self) -> &[PublishableObject] {
        &self.objects
    }

    /// Object root digests in batch order, derived solely from verified staged or inline objects.
    pub fn object_roots(&self) -> Vec<Digest> {
        self.objects.iter().map(|o| o.blob().digest()).collect()
    }

    pub fn cross_cell_refs(&self) -> &[CrossCellRef] {
        &self.cross_cell_refs
    }

    pub const fn read_anchor(&self) -> Option<AnchorRef> {
        self.read_anchor
    }

    pub fn disposition(&self) -> &[u8] {
        &self.disposition
    }

    pub fn receipt(&self) -> &[u8] {
        &self.receipt
    }

    /// Estimated payload byte footprint checked against [`RegionLimits`].
    pub fn total_bytes(&self) -> usize {
        let mut total = self.records.len().saturating_mul(32);
        for obj in &self.objects {
            total = total.saturating_add(obj.byte_len());
        }
        total = total.saturating_add(self.disposition.len());
        total = total.saturating_add(self.receipt.len());
        total
    }

    /// Canonical digest over the entire proposal, used as the idempotency payload fingerprint.
    pub fn proposal_digest(&self) -> Digest {
        let mut buf = Vec::new();
        buf.extend_from_slice(PROPOSAL_DOMAIN_TAG);
        buf.extend_from_slice(self.root.as_bytes());
        buf.extend_from_slice(&(self.objects.len() as u64).to_be_bytes());
        for obj in &self.objects {
            buf.extend_from_slice(obj.blob().as_bytes());
        }
        buf.extend_from_slice(&(self.cross_cell_refs.len() as u64).to_be_bytes());
        for cref in &self.cross_cell_refs {
            buf.extend_from_slice(&cref.target_cell.to_bytes());
            buf.extend_from_slice(&cref.target_anchor.to_bytes());
            buf.extend_from_slice(cref.blob.as_bytes());
        }
        match self.read_anchor {
            Some(anchor) => {
                buf.push(1);
                buf.extend_from_slice(&anchor.to_bytes());
            }
            None => buf.push(0),
        }
        buf.extend_from_slice(&(self.disposition.len() as u64).to_be_bytes());
        buf.extend_from_slice(&self.disposition);
        buf.extend_from_slice(&(self.receipt.len() as u64).to_be_bytes());
        buf.extend_from_slice(&self.receipt);
        Digest::hash(&buf)
    }
}

/// Write proposal submitted to [`CellWriter::commit`] (verbatim §33.4 fields).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellWrite {
    pub expected: CellCommitRef,
    pub proposal: CanonicalBatch,
    pub key: IdempotencyKey,
}

/// Faults returned by [`CellWriter::commit`] and [`crate::lease::Lease::acquire`].
///
/// The first four variants are verbatim §33.4; `Fenced` is BD-0024.1's explicit HYPOTHESIS
/// extension; the remaining variants give typed, non-overloaded failures for §33.4 commit checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CellFault {
    /// Compare-and-set lost; re-read from `current` and re-propose.
    StaleExpected { current: CellCommitRef },
    /// Same `IdempotencyKey` submitted with a different canonical proposal digest.
    KeyConflict,
    /// Proposal exceeds configured cell region limits.
    RegionLimit,
    /// Durability failure (including injected crash cuts before or after commit).
    Durability,
    /// Writer fencing epoch is lower than or conflicts with the current lease epoch (BD-0024.1).
    Fenced { current_epoch: u64 },
    /// Matching idempotency key is currently `InProgress`; returns its opaque durable disposition.
    InProgress { disposition: Vec<u8> },
    /// Cross-cell reference could not be resolved at its declared anchor.
    InvalidCrossCellRef {
        target_cell: CellId,
        anchor: AnchorRef,
        blob: BlobRef,
    },
    /// Referenced staged object is missing, abandoned, wrong cell, or not durably persisted.
    UnstagedObject { blob: BlobRef },
    /// Cell head referenced a missing blob on reopen and remains closed for writes.
    CellCorrupted { cell: CellId, missing_blob: BlobRef },
    /// Declared read anchor or precondition is not satisfied.
    PreconditionFailed { reason: String },
}

impl fmt::Display for CellFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StaleExpected { current } => {
                write!(
                    f,
                    "stale expected head; current head is {}",
                    current.digest()
                )
            }
            Self::KeyConflict => f.write_str(
                "idempotency key already committed or in progress with a different proposal",
            ),
            Self::RegionLimit => f.write_str("write exceeds configured cell region limits"),
            Self::Durability => f.write_str("store durability fault"),
            Self::Fenced { current_epoch } => {
                write!(f, "writer fenced; current lease epoch is {current_epoch}")
            }
            Self::InProgress { .. } => {
                f.write_str("matching idempotency key is already in progress")
            }
            Self::InvalidCrossCellRef {
                target_cell,
                anchor,
                blob,
            } => write!(
                f,
                "unresolvable cross-cell reference {blob} on cell {} at anchor {}",
                target_cell.digest(),
                anchor.digest()
            ),
            Self::UnstagedObject { blob } => {
                write!(f, "object {blob} is not durably staged for this cell")
            }
            Self::CellCorrupted { cell, missing_blob } => write!(
                f,
                "cell {} is closed due to missing referenced blob {missing_blob}",
                cell.digest()
            ),
            Self::PreconditionFailed { reason } => {
                write!(f, "commit precondition failed: {reason}")
            }
        }
    }
}

impl std::error::Error for CellFault {}

/// Single-writer publication handle for one authority cell (verbatim §33.4 trait).
pub trait CellWriter {
    fn commit(&mut self, write: CellWrite) -> Result<CellCommitRef, CellFault>;
}

/// Per-store configurable region limits (configuration, not hardcoded constants; BD-0024.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionLimits {
    pub max_records_per_batch: usize,
    pub max_bytes_per_batch: usize,
    pub max_inline_object_bytes: usize,
}

impl Default for RegionLimits {
    fn default() -> Self {
        Self {
            max_records_per_batch: 4_096,
            max_bytes_per_batch: 16 * 1024 * 1024,
            max_inline_object_bytes: 64 * 1024,
        }
    }
}

/// Result of looking up an idempotency key inside [`CommitBackend`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdemLookup {
    Committed {
        payload: Digest,
        commit_ref: CellCommitRef,
    },
    InProgress {
        payload: Digest,
        disposition: Vec<u8>,
    },
}

/// Low-level driver hooks consumed by [`execute_commit_pipeline`].
///
/// Centralizing the §33.4 check sequence in [`execute_commit_pipeline`] guarantees every driver
/// using the contract pipeline evaluates idempotency before fence and predecessor.
pub trait CommitBackend {
    fn corrupted_blob(&self, cell: CellId) -> Option<BlobRef>;
    fn lookup_idem_outcome(&self, cell: CellId, key: &IdempotencyKey) -> Option<IdemLookup>;
    fn on_fence_check(&mut self) -> Result<(), CellFault>;
    fn current_epoch(&self, cell: CellId) -> u64;
    fn active_writer_id(&self, cell: CellId) -> u64;
    fn current_head(&self, cell: CellId) -> CellCommitRef;
    fn current_seq(&self, cell: CellId) -> u64;
    fn limits(&self) -> RegionLimits;
    fn anchor_exists(&self, cell: CellId, anchor: AnchorRef) -> bool;
    fn verify_cross_cell_ref(&self, cref: &CrossCellRef) -> bool;
    fn verify_staged_durable(&self, cell: CellId, staged: &StagedObject) -> Result<(), CellFault>;
    fn publish_atomic(
        &mut self,
        cell: CellId,
        commit: CellCommit,
        write: &CellWrite,
        proposal_digest: Digest,
    ) -> Result<CellCommitRef, CellFault>;
}

fn check_idem<B: CommitBackend>(
    backend: &B,
    cell: CellId,
    key: &IdempotencyKey,
    proposal_digest: Digest,
) -> Result<Option<CellCommitRef>, CellFault> {
    match backend.lookup_idem_outcome(cell, key) {
        Some(IdemLookup::Committed {
            payload,
            commit_ref,
        }) => {
            if payload == proposal_digest {
                Ok(Some(commit_ref))
            } else {
                Err(CellFault::KeyConflict)
            }
        }
        Some(IdemLookup::InProgress {
            payload,
            disposition,
        }) => {
            if payload == proposal_digest {
                Err(CellFault::InProgress { disposition })
            } else {
                Err(CellFault::KeyConflict)
            }
        }
        None => Ok(None),
    }
}

fn check_fence<B: CommitBackend>(
    backend: &mut B,
    cell: CellId,
    writer_epoch: u64,
    writer_id: u64,
) -> Result<(), CellFault> {
    backend.on_fence_check()?;
    let current_epoch = backend.current_epoch(cell);
    if writer_epoch == 0 || writer_epoch != current_epoch {
        return Err(CellFault::Fenced { current_epoch });
    }
    let active_id = backend.active_writer_id(cell);
    if writer_id != active_id {
        #[cfg(any(
            feature = "mut-store-equal-epoch-accept",
            feature = "mut-rt2-equal-epoch-accept"
        ))]
        {
            #[cfg(feature = "mut-rt2-equal-epoch-accept")]
            eprintln!(
                "MUTANT_ACTIVATED: mut-rt2-equal-epoch-accept (rival writer {writer_id} accepted in epoch {writer_epoch})"
            );
            #[cfg(feature = "mut-store-equal-epoch-accept")]
            eprintln!(
                "MUTANT_ACTIVATED: mut-store-equal-epoch-accept (accepted rival writer {writer_id} at equal epoch {writer_epoch}; active writer is {active_id})"
            );
            return Ok(());
        }
        #[cfg(not(any(
            feature = "mut-store-equal-epoch-accept",
            feature = "mut-rt2-equal-epoch-accept"
        )))]
        return Err(CellFault::Fenced { current_epoch });
    }
    Ok(())
}

fn check_predecessor<B: CommitBackend>(
    backend: &B,
    cell: CellId,
    expected: CellCommitRef,
) -> Result<CellCommitRef, CellFault> {
    let current = backend.current_head(cell);
    if expected != current {
        return Err(CellFault::StaleExpected { current });
    }
    Ok(current)
}

/// Execute §33.4's mandatory commit pipeline in order:
/// (1) idempotency key, (2) writer fence, (3) predecessor CAS, (4) limits, preconditions and
/// cross-cell references, (5) staged/inline object verification, (6) atomic metadata transaction,
/// (7) post-commit acknowledgement.
pub fn execute_commit_pipeline<B: CommitBackend>(
    backend: &mut B,
    cell: CellId,
    writer_epoch: u64,
    writer_id: u64,
    write: CellWrite,
) -> Result<CellCommitRef, CellFault> {
    if let Some(missing_blob) = backend.corrupted_blob(cell) {
        return Err(CellFault::CellCorrupted { cell, missing_blob });
    }

    let proposal_digest = write.proposal.proposal_digest();

    #[cfg(not(feature = "mut-store-head-before-idem"))]
    let current = {
        if let Some(existing_ref) = check_idem(backend, cell, &write.key, proposal_digest)? {
            return Ok(existing_ref);
        }
        check_fence(backend, cell, writer_epoch, writer_id)?;
        check_predecessor(backend, cell, write.expected)?
    };

    #[cfg(feature = "mut-store-head-before-idem")]
    let current = {
        eprintln!(
            "MUTANT_ACTIVATED: mut-store-head-before-idem (checking fence and predecessor before idempotency key)"
        );
        check_fence(backend, cell, writer_epoch, writer_id)?;
        let current = check_predecessor(backend, cell, write.expected)?;
        if let Some(existing_ref) = check_idem(backend, cell, &write.key, proposal_digest)? {
            return Ok(existing_ref);
        }
        current
    };

    let limits = backend.limits();
    if write.proposal.records().len() > limits.max_records_per_batch
        || write.proposal.total_bytes() > limits.max_bytes_per_batch
    {
        return Err(CellFault::RegionLimit);
    }
    for obj in write.proposal.objects() {
        if let PublishableObject::Inline(inline) = obj
            && inline.byte_len() > limits.max_inline_object_bytes
        {
            return Err(CellFault::RegionLimit);
        }
    }

    if let Some(anchor) = write.proposal.read_anchor()
        && anchor != GENESIS_ANCHOR_REF
        && !backend.anchor_exists(cell, anchor)
    {
        return Err(CellFault::PreconditionFailed {
            reason: format!(
                "declared read anchor {} is not committed in cell",
                anchor.digest()
            ),
        });
    }

    for cref in write.proposal.cross_cell_refs() {
        if !backend.verify_cross_cell_ref(cref) {
            return Err(CellFault::InvalidCrossCellRef {
                target_cell: cref.target_cell,
                anchor: cref.target_anchor,
                blob: cref.blob,
            });
        }
    }

    for obj in write.proposal.objects() {
        if let PublishableObject::Staged(staged) = obj {
            if staged.cell() != cell {
                return Err(CellFault::UnstagedObject {
                    blob: staged.blob(),
                });
            }
            backend.verify_staged_durable(cell, staged)?;
        }
    }

    let next_seq = backend
        .current_seq(cell)
        .checked_add(1)
        .ok_or(CellFault::RegionLimit)?;
    let read_anchor = write
        .proposal
        .read_anchor()
        .unwrap_or_else(|| AnchorRef::from_digest(current.digest()));
    let commit = CellCommit {
        cell,
        writer_epoch,
        seq: next_seq,
        previous: current.digest(),
        read_anchor,
        object_roots: write.proposal.object_roots(),
    };

    backend.publish_atomic(cell, commit, &write, proposal_digest)
}
