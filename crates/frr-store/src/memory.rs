//! In-memory reference driver with explicit volatile/durable state and five-point crash injection
//! (BD-0024.2; §11.4 step 5, §33.4, §33.5 PO-RT-2).
//!
//! Pure deterministic (`D0`): uses only ordered maps (`BTreeMap`/`BTreeSet`) and integer arithmetic
//! with zero ambient time, entropy, or I/O.

pub mod transaction;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use frr_core::Digest;
use frr_core::ids::{AnchorRef, CellCommitRef, CellId, IdemKey};
use serde::{Deserialize, Serialize};

use crate::cell::{
    CellCommit, CellFault, CellWrite, CellWriter, CommitBackend, CrossCellRef, GENESIS_ANCHOR_REF,
    GENESIS_COMMIT_REF, IdemLookup, RegionLimits, execute_commit_pipeline,
};
use crate::idem::{IdemRow, IdemRowStore, IdemState, IdempotencyKey};
use crate::lease::Lease;
use crate::maint::{Maintenance, ReclaimClosedReason, ReclaimReport, RetentionPolicy};
use crate::object::{
    BlobRef, BlobStore, ObjectFault, ObjectStaging, PublishableObject, Reservation, ReservationId,
    ReservationState, StagedObject,
};
use crate::read::{CellRead, CommittedPrefix, PinRegistry, ReaderPin};
use crate::{CURRENT_FORMAT_VERSION, StoreFormatVersion};

/// The five PO-RT-2 crash-injection points (§33.5, BD-0024.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CrashPoint {
    ObjectStaging,
    Persistence,
    FenceCheck,
    MetadataCommit,
    Acknowledgement,
}

impl CrashPoint {
    /// All five PO-RT-2 crash points in canonical publication order.
    pub const ALL: [Self; 5] = [
        Self::ObjectStaging,
        Self::Persistence,
        Self::FenceCheck,
        Self::MetadataCommit,
        Self::Acknowledgement,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ObjectStaging => "object_staging",
            Self::Persistence => "persistence",
            Self::FenceCheck => "fence_check",
            Self::MetadataCommit => "metadata_commit",
            Self::Acknowledgement => "acknowledgement",
        }
    }
}

/// Seeded deterministic crash-injection schedule (BD-0024.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashPlan {
    pub seed: u64,
    pub target: Option<CrashPoint>,
    /// 1-based occurrence of `target` on which the driver crashes.
    pub occurrence: u64,
}

impl CrashPlan {
    /// No crash injected; carries a seed for deterministic harness logging.
    pub const fn none(seed: u64) -> Self {
        Self {
            seed,
            target: None,
            occurrence: 0,
        }
    }

    /// Crash on the `occurrence`-th (1-based) hit of `point`.
    pub const fn at(point: CrashPoint, occurrence: u64, seed: u64) -> Self {
        Self {
            seed,
            target: Some(point),
            occurrence: if occurrence == 0 { 1 } else { occurrence },
        }
    }

    /// Deterministically derive a crash point and occurrence from `seed` (pure integer SplitMix64).
    pub const fn from_seed(seed: u64) -> Self {
        let mixed = splitmix64(seed);
        let idx = (mixed % 5) as usize;
        let point = CrashPoint::ALL[idx];
        let occ = (splitmix64(mixed) % 2) + 1;
        Self {
            seed,
            target: Some(point),
            occurrence: occ,
        }
    }

    /// Deterministically derive a sequence of `count` crash points from `seed`.
    pub fn schedule_from_seed(seed: u64, count: usize) -> Vec<CrashPoint> {
        let mut state = seed;
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            state = splitmix64(state.wrapping_add(0x9e37_79b9_7f4a_7c15));
            let idx = (state % 5) as usize;
            out.push(CrashPoint::ALL[idx]);
        }
        out
    }
}

const fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct StoredIdemRow {
    row: IdemRow,
    commit_ref: Option<CellCommitRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DurableCellState {
    head: CellCommitRef,
    seq: u64,
    current_epoch: u64,
    active_writer_id: u64,
    commits: BTreeMap<CellCommitRef, CellCommit>,
    commit_order: Vec<CellCommitRef>,
    anchors: BTreeMap<AnchorRef, CellCommitRef>,
    idem_rows: BTreeMap<IdemKey, StoredIdemRow>,
    corrupted: Option<BlobRef>,
}

impl Default for DurableCellState {
    fn default() -> Self {
        Self {
            head: GENESIS_COMMIT_REF,
            seq: 0,
            current_epoch: 0,
            active_writer_id: 0,
            commits: BTreeMap::new(),
            commit_order: Vec::new(),
            anchors: BTreeMap::new(),
            idem_rows: BTreeMap::new(),
            corrupted: None,
        }
    }
}

/// Persisted state that survives a crash and [`MemoryStore::reopen`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DurableState {
    format: StoreFormatVersion,
    durable_blobs: BTreeMap<BlobRef, Vec<u8>>,
    cells: BTreeMap<CellId, DurableCellState>,
    reservations: BTreeMap<ReservationId, Reservation>,
    next_reservation_id: u64,
    next_writer_id: u64,
}

impl Default for DurableState {
    fn default() -> Self {
        Self {
            format: CURRENT_FORMAT_VERSION,
            durable_blobs: BTreeMap::new(),
            cells: BTreeMap::new(),
            reservations: BTreeMap::new(),
            next_reservation_id: 0,
            next_writer_id: 0,
        }
    }
}

/// Uncommitted/in-flight state discarded completely on a crash and [`MemoryStore::reopen`].
#[derive(Debug)]
struct VolatileState {
    volatile_blobs: BTreeMap<BlobRef, Vec<u8>>,
    crash_plan: CrashPlan,
    crash_hits: BTreeMap<CrashPoint, u64>,
    crashed_at: Option<CrashPoint>,
    fault_persist_fail: bool,
    limits: RegionLimits,
}

impl VolatileState {
    fn new(crash_plan: CrashPlan, limits: RegionLimits) -> Self {
        Self {
            volatile_blobs: BTreeMap::new(),
            crash_plan,
            crash_hits: BTreeMap::new(),
            crashed_at: None,
            fault_persist_fail: false,
            limits,
        }
    }
}

#[derive(Debug)]
struct MemoryInner {
    durable: DurableState,
    volatile: VolatileState,
    pins: Arc<Mutex<PinRegistry>>,
}

impl MemoryInner {
    fn is_crashed(&self) -> bool {
        self.volatile.crashed_at.is_some()
    }

    fn hit_crash_point(&mut self, point: CrashPoint) -> bool {
        if self.volatile.crashed_at.is_some() {
            return true;
        }
        let count = self.volatile.crash_hits.entry(point).or_insert(0);
        *count = count.saturating_add(1);
        if self.volatile.crash_plan.target == Some(point)
            && *count == self.volatile.crash_plan.occurrence
        {
            self.volatile.crashed_at = Some(point);
            return true;
        }
        false
    }

    #[cfg(any(
        feature = "mut-store-ack-before-commit",
        feature = "mut-rt2-root-before-bytes",
        feature = "mut-store-root-before-bytes"
    ))]
    fn would_hit_crash_point_next(&self, point: CrashPoint) -> bool {
        if self.volatile.crashed_at.is_some() {
            return true;
        }
        let next = self
            .volatile
            .crash_hits
            .get(&point)
            .copied()
            .unwrap_or(0)
            .saturating_add(1);
        self.volatile.crash_plan.target == Some(point)
            && next == self.volatile.crash_plan.occurrence
    }

    fn is_blob_published(&self, blob: &BlobRef) -> bool {
        let target = blob.digest();
        self.durable.cells.values().any(|cell| {
            cell.commits
                .values()
                .any(|commit| commit.object_roots.contains(&target))
        })
    }

    fn resolve_prefix(&self, cell: CellId, anchor: AnchorRef) -> Option<CommittedPrefix> {
        let Some(state) = self.durable.cells.get(&cell) else {
            if anchor == GENESIS_ANCHOR_REF {
                return Some(CommittedPrefix {
                    cell,
                    anchor,
                    head: GENESIS_COMMIT_REF,
                    commits: Vec::new(),
                });
            }
            return None;
        };
        if anchor == GENESIS_ANCHOR_REF {
            return Some(CommittedPrefix {
                cell,
                anchor,
                head: GENESIS_COMMIT_REF,
                commits: Vec::new(),
            });
        }
        let target_ref = *state.anchors.get(&anchor)?;
        let mut commits = Vec::new();
        for &cref in &state.commit_order {
            if let Some(c) = state.commits.get(&cref) {
                commits.push(c.clone());
            }
            if cref == target_ref {
                return Some(CommittedPrefix {
                    cell,
                    anchor,
                    head: target_ref,
                    commits,
                });
            }
        }
        None
    }
}

/// Reference in-memory implementation of the full `frr-store` contract with explicit
/// volatile/durable separation and five-point PO-RT-2 crash injection (BD-0024.2).
#[derive(Debug, Clone)]
pub struct MemoryStore {
    inner: Arc<Mutex<MemoryInner>>,
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryStore {
    /// Create an empty store with no crash plan and default region limits.
    pub fn new() -> Self {
        Self::with_crash_plan(CrashPlan::none(0))
    }

    /// Create an empty store armed with `crash_plan`.
    pub fn with_crash_plan(crash_plan: CrashPlan) -> Self {
        let inner = MemoryInner {
            durable: DurableState::default(),
            volatile: VolatileState::new(crash_plan, RegionLimits::default()),
            pins: Arc::new(Mutex::new(PinRegistry::new())),
        };
        Self {
            inner: Arc::new(Mutex::new(inner)),
        }
    }

    /// Format version pinning this store's content-addressing algorithm.
    pub fn format_version(&self) -> StoreFormatVersion {
        self.inner.lock().expect("memory store lock").durable.format
    }

    /// Configure per-store [`RegionLimits`].
    pub fn set_limits(&mut self, limits: RegionLimits) {
        self.inner
            .lock()
            .expect("memory store lock")
            .volatile
            .limits = limits;
    }

    /// Current configured [`RegionLimits`].
    pub fn limits(&self) -> RegionLimits {
        self.inner
            .lock()
            .expect("memory store lock")
            .volatile
            .limits
    }

    /// Arm or replace the crash plan on a running store.
    pub fn set_crash_plan(&mut self, crash_plan: CrashPlan) {
        let mut guard = self.inner.lock().expect("memory store lock");
        guard.volatile.crash_plan = crash_plan;
        guard.volatile.crash_hits.clear();
        guard.volatile.crashed_at = None;
    }

    /// Inject a deterministic persistence failure (`CellFault::Durability` / `ObjectFault::Durability`).
    pub fn set_persist_fault(&mut self, fail: bool) {
        self.inner
            .lock()
            .expect("memory store lock")
            .volatile
            .fault_persist_fail = fail;
    }

    /// Crash point that fired on this store instance, if any.
    pub fn crashed_at(&self) -> Option<CrashPoint> {
        self.inner
            .lock()
            .expect("memory store lock")
            .volatile
            .crashed_at
    }

    /// Discard all volatile state (unpersisted bytes, active pins, crash flags) and reopen from
    /// durable state only (BD-0024.2).
    ///
    /// On reopen:
    /// - Any durable `Active` reservations are explicitly resolved to `Abandoned`.
    /// - Every cell's current committed head is verified against `durable_blobs`; a cell whose
    ///   head references a missing blob is marked corrupted and remains closed for writes.
    pub fn reopen(&self) -> Self {
        let (mut durable, limits) = {
            let guard = self.inner.lock().expect("memory store lock");
            (guard.durable.clone(), guard.volatile.limits)
        };

        for res in durable.reservations.values_mut() {
            if res.state() == ReservationState::Active {
                *res = res.clone().with_state(ReservationState::Abandoned);
            }
        }

        for cell in durable.cells.values_mut() {
            if let Some(head_commit) = cell.commits.get(&cell.head) {
                let missing = head_commit.object_roots.iter().find_map(|root| {
                    let blob = BlobRef::from_content_hash(*root);
                    if durable.durable_blobs.contains_key(&blob) {
                        None
                    } else {
                        Some(blob)
                    }
                });
                if let Some(blob) = missing {
                    cell.corrupted = Some(blob);
                }
            }
        }

        let inner = MemoryInner {
            durable,
            volatile: VolatileState::new(CrashPlan::none(0), limits),
            pins: Arc::new(Mutex::new(PinRegistry::new())),
        };
        Self {
            inner: Arc::new(Mutex::new(inner)),
        }
    }

    /// Create a rival writer handle holding the same fencing epoch as the current lease holder
    /// (different internal writer id), used to test equal-epoch conflict refusal (§33.4).
    pub fn rival_equal_epoch_writer(
        &mut self,
        cell: CellId,
    ) -> Result<Box<dyn CellWriter>, CellFault> {
        let mut guard = self.inner.lock().expect("memory store lock");
        if guard.is_crashed() {
            return Err(CellFault::Durability);
        }
        let epoch = guard
            .durable
            .cells
            .get(&cell)
            .map(|c| c.current_epoch)
            .unwrap_or(0);
        if epoch == 0 {
            return Err(CellFault::Fenced { current_epoch: 0 });
        }
        guard.durable.next_writer_id = guard.durable.next_writer_id.saturating_add(1);
        let rival_id = guard.durable.next_writer_id;
        drop(guard);
        Ok(Box::new(MemoryCellWriter {
            inner: Arc::clone(&self.inner),
            cell,
            epoch,
            writer_id: rival_id,
        }))
    }

    /// Durably record an `InProgress` idempotency row for testing in-progress retry semantics
    /// (BD-0024.1 test 5 and BD-0024.3 case 5).
    pub fn plant_in_progress_idem(
        &mut self,
        cell: CellId,
        key: IdemKey,
        payload: Digest,
        disposition: Vec<u8>,
    ) -> Result<(), CellFault> {
        let mut guard = self.inner.lock().expect("memory store lock");
        if guard.is_crashed() {
            return Err(CellFault::Durability);
        }
        let state = guard.durable.cells.entry(cell).or_default();
        if let Some(existing) = state.idem_rows.get(&key) {
            if existing.row.payload != payload {
                return Err(CellFault::KeyConflict);
            }
            return Ok(());
        }
        state.idem_rows.insert(
            key,
            StoredIdemRow {
                row: IdemRow {
                    payload,
                    state: IdemState::InProgress,
                    disposition,
                    receipt: Vec::new(),
                },
                commit_ref: None,
            },
        );
        Ok(())
    }

    /// Transition an existing `InProgress` idempotency row to `Committed` with fixed disposition
    /// and receipt bytes (for contract verification of opaque byte preservation).
    pub fn complete_in_progress_idem(
        &mut self,
        cell: CellId,
        key: IdemKey,
        disposition: Vec<u8>,
        receipt: Vec<u8>,
        commit_ref: CellCommitRef,
    ) -> Result<(), CellFault> {
        let mut guard = self.inner.lock().expect("memory store lock");
        if guard.is_crashed() {
            return Err(CellFault::Durability);
        }
        let Some(state) = guard.durable.cells.get_mut(&cell) else {
            return Err(CellFault::PreconditionFailed {
                reason: "idempotency key not found".to_owned(),
            });
        };
        let Some(existing) = state.idem_rows.get_mut(&key) else {
            return Err(CellFault::PreconditionFailed {
                reason: "idempotency key not found".to_owned(),
            });
        };
        existing.row.state = IdemState::Committed;
        existing.row.disposition = disposition;
        existing.row.receipt = receipt;
        existing.commit_ref = Some(commit_ref);
        Ok(())
    }

    /// Fault-injection hook for testing `missing_referenced_blob` (case 10): removes `blob` from
    /// durable storage prior to [`Self::reopen`].
    pub fn corrupt_drop_blob(&mut self, blob: BlobRef) {
        let mut guard = self.inner.lock().expect("memory store lock");
        guard.durable.durable_blobs.remove(&blob);
        guard.volatile.volatile_blobs.remove(&blob);
    }

    /// Whether `blob` currently exists in durable storage (even if unreferenced by a head).
    pub fn blob_exists_in_durable_storage(&self, blob: &BlobRef) -> bool {
        self.inner
            .lock()
            .expect("memory store lock")
            .durable
            .durable_blobs
            .contains_key(blob)
    }

    /// Whether `blob` currently exists in volatile (unpersisted) staging memory.
    pub fn blob_exists_in_volatile_storage(&self, blob: &BlobRef) -> bool {
        self.inner
            .lock()
            .expect("memory store lock")
            .volatile
            .volatile_blobs
            .contains_key(blob)
    }

    /// Whether `cell` was detected as corrupted on reopen and is closed for writes.
    pub fn cell_corrupted(&self, cell: CellId) -> Option<BlobRef> {
        self.inner
            .lock()
            .expect("memory store lock")
            .durable
            .cells
            .get(&cell)
            .and_then(|c| c.corrupted)
    }

    /// Canonical deterministic BLAKE3 digest of all durable committed state (cells, heads,
    /// commits, idempotency rows, and durable blobs).
    pub fn committed_state_digest(&self) -> Digest {
        let guard = self.inner.lock().expect("memory store lock");
        let mut buf = Vec::new();
        buf.extend_from_slice(b"frr.store.memory_state/1\0");
        buf.extend_from_slice(&guard.durable.format.version.to_be_bytes());
        buf.extend_from_slice(&(guard.durable.cells.len() as u64).to_be_bytes());
        for (cell_id, state) in &guard.durable.cells {
            buf.extend_from_slice(&cell_id.to_bytes());
            buf.extend_from_slice(&state.head.to_bytes());
            buf.extend_from_slice(&state.seq.to_be_bytes());
            buf.extend_from_slice(&state.current_epoch.to_be_bytes());
            buf.extend_from_slice(&(state.commit_order.len() as u64).to_be_bytes());
            for cref in &state.commit_order {
                buf.extend_from_slice(&cref.to_bytes());
            }
            buf.extend_from_slice(&(state.idem_rows.len() as u64).to_be_bytes());
            for (k, v) in &state.idem_rows {
                buf.extend_from_slice(&k.to_bytes());
                buf.extend_from_slice(v.row.payload.as_bytes());
                buf.push(match v.row.state {
                    IdemState::InProgress => 0,
                    IdemState::Committed => 1,
                });
                buf.extend_from_slice(&(v.row.disposition.len() as u64).to_be_bytes());
                buf.extend_from_slice(&v.row.disposition);
                buf.extend_from_slice(&(v.row.receipt.len() as u64).to_be_bytes());
                buf.extend_from_slice(&v.row.receipt);
            }
            match state.corrupted {
                Some(b) => {
                    buf.push(1);
                    buf.extend_from_slice(b.as_bytes());
                }
                None => buf.push(0),
            }
        }
        buf.extend_from_slice(&(guard.durable.durable_blobs.len() as u64).to_be_bytes());
        for (bref, bytes) in &guard.durable.durable_blobs {
            buf.extend_from_slice(bref.as_bytes());
            buf.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
            buf.extend_from_slice(bytes);
        }
        Digest::hash(&buf)
    }
}

impl BlobStore for MemoryStore {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        let guard = self.inner.lock().expect("memory store lock");
        #[cfg(feature = "mut-store-root-before-bytes")]
        if !guard.is_blob_published(blob)
            && let Some(bytes) = guard
                .volatile
                .volatile_blobs
                .get(blob)
                .or_else(|| guard.durable.durable_blobs.get(blob))
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-store-root-before-bytes (BlobStore::read exposed unpublished blob {blob})"
            );
            return Some(bytes.clone());
        }

        if !guard.is_blob_published(blob) {
            return None;
        }
        guard.durable.durable_blobs.get(blob).cloned()
    }
}

impl ObjectStaging for MemoryStore {
    fn reserve(
        &mut self,
        cell: CellId,
        planned_roots: Vec<BlobRef>,
    ) -> Result<Reservation, ObjectFault> {
        if planned_roots.is_empty() {
            return Err(ObjectFault::EmptyReservation);
        }
        let mut guard = self.inner.lock().expect("memory store lock");
        if guard.is_crashed() {
            return Err(ObjectFault::Durability);
        }
        guard.durable.next_reservation_id = guard.durable.next_reservation_id.saturating_add(1);
        let id = ReservationId(guard.durable.next_reservation_id);
        let set: BTreeSet<BlobRef> = planned_roots.into_iter().collect();
        let res = Reservation::new(id, cell, set);
        guard.durable.reservations.insert(id, res.clone());
        Ok(res)
    }

    fn install(
        &mut self,
        reservation: &Reservation,
        bytes: &[u8],
    ) -> Result<StagedObject, ObjectFault> {
        let mut guard = self.inner.lock().expect("memory store lock");
        if guard.is_crashed() {
            return Err(ObjectFault::Durability);
        }
        if bytes.len() > guard.volatile.limits.max_bytes_per_batch {
            return Err(ObjectFault::RegionLimit);
        }
        let Some(stored) = guard.durable.reservations.get(&reservation.id()).cloned() else {
            return Err(ObjectFault::ReservationUnknown(reservation.id()));
        };
        let staged = StagedObject::from_verified_install(&stored, bytes, None)?;
        guard
            .volatile
            .volatile_blobs
            .insert(staged.blob(), bytes.to_vec());
        if guard.hit_crash_point(CrashPoint::ObjectStaging) {
            return Err(ObjectFault::Durability);
        }
        Ok(staged)
    }

    fn persist(&mut self, staged: &StagedObject) -> Result<(), ObjectFault> {
        let mut guard = self.inner.lock().expect("memory store lock");
        if guard.is_crashed() {
            return Err(ObjectFault::Durability);
        }
        if guard.volatile.fault_persist_fail || guard.hit_crash_point(CrashPoint::Persistence) {
            return Err(ObjectFault::Durability);
        }
        let Some(stored) = guard.durable.reservations.get(&staged.reservation_id()) else {
            return Err(ObjectFault::ReservationUnknown(staged.reservation_id()));
        };
        if stored.state() != ReservationState::Active {
            return Err(ObjectFault::ReservationClosed(staged.reservation_id()));
        }
        let Some(bytes) = guard.volatile.volatile_blobs.get(&staged.blob()).cloned() else {
            if guard
                .durable
                .durable_blobs
                .get(&staged.blob())
                .is_some_and(|b| b.len() == staged.byte_len())
            {
                return Ok(());
            }
            return Err(ObjectFault::Durability);
        };
        if BlobRef::for_bytes(&bytes) != staged.blob() {
            return Err(ObjectFault::DigestMismatch {
                expected: staged.blob(),
                actual: BlobRef::for_bytes(&bytes),
            });
        }
        if bytes.len() != staged.byte_len() {
            return Err(ObjectFault::Durability);
        }

        #[cfg(feature = "mut-memstore-skip-persist")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-memstore-skip-persist (skipped persisting staged blob {} to durable storage)",
                staged.blob()
            );
            Ok(())
        }

        #[cfg(not(feature = "mut-memstore-skip-persist"))]
        {
            guard.durable.durable_blobs.insert(staged.blob(), bytes);
            Ok(())
        }
    }

    fn abandon(&mut self, reservation: &Reservation) -> Result<(), ObjectFault> {
        let mut guard = self.inner.lock().expect("memory store lock");
        if guard.is_crashed() {
            return Err(ObjectFault::Durability);
        }
        let Some(stored) = guard.durable.reservations.get_mut(&reservation.id()) else {
            return Err(ObjectFault::ReservationUnknown(reservation.id()));
        };
        if stored.state() != ReservationState::Active {
            return Err(ObjectFault::ReservationClosed(reservation.id()));
        }
        *stored = stored.clone().with_state(ReservationState::Abandoned);
        Ok(())
    }

    fn active_reservations(&self, cell: CellId) -> Vec<Reservation> {
        let guard = self.inner.lock().expect("memory store lock");
        guard
            .durable
            .reservations
            .values()
            .filter(|r| r.cell() == cell && r.state() == ReservationState::Active)
            .cloned()
            .collect()
    }
}

impl CellRead for MemoryStore {
    fn head(&self, cell: CellId) -> CellCommitRef {
        let guard = self.inner.lock().expect("memory store lock");
        guard
            .durable
            .cells
            .get(&cell)
            .map(|c| c.head)
            .unwrap_or(GENESIS_COMMIT_REF)
    }

    fn resolve(&self, cell: CellId, anchor: AnchorRef) -> Option<CommittedPrefix> {
        let guard = self.inner.lock().expect("memory store lock");
        guard.resolve_prefix(cell, anchor)
    }

    fn pin(&self, cell: CellId, anchor: AnchorRef) -> Option<ReaderPin> {
        let guard = self.inner.lock().expect("memory store lock");
        let prefix = guard.resolve_prefix(cell, anchor)?;
        let protected = prefix.reachable_blobs();
        let pin_id = guard
            .pins
            .lock()
            .expect("pin registry lock")
            .register(cell, anchor, protected);
        let pins = Arc::clone(&guard.pins);
        let inner = Arc::clone(&self.inner);
        drop(guard);
        Some(ReaderPin::new(
            pin_id,
            prefix,
            pins,
            Box::new(move |blob| {
                let g = inner.lock().expect("memory store lock");
                g.durable.durable_blobs.get(blob).cloned()
            }),
        ))
    }
}

impl IdemRowStore for MemoryStore {
    fn lookup(&self, key: &IdemKey) -> Option<IdemRow> {
        let guard = self.inner.lock().expect("memory store lock");
        for cell in guard.durable.cells.values() {
            if let Some(stored) = cell.idem_rows.get(key) {
                return Some(stored.row.clone());
            }
        }
        None
    }
}

impl Lease for MemoryStore {
    fn acquire(&mut self, cell: CellId) -> Result<(Box<dyn CellWriter>, u64), CellFault> {
        let mut guard = self.inner.lock().expect("memory store lock");
        if guard.is_crashed() {
            return Err(CellFault::Durability);
        }
        guard.durable.next_writer_id = guard.durable.next_writer_id.saturating_add(1);
        let writer_id = guard.durable.next_writer_id;
        let state = guard.durable.cells.entry(cell).or_default();
        if let Some(missing_blob) = state.corrupted {
            return Err(CellFault::CellCorrupted { cell, missing_blob });
        }
        state.current_epoch = state.current_epoch.saturating_add(1);
        state.active_writer_id = writer_id;
        let epoch = state.current_epoch;
        drop(guard);
        Ok((
            Box::new(MemoryCellWriter {
                inner: Arc::clone(&self.inner),
                cell,
                epoch,
                writer_id,
            }),
            epoch,
        ))
    }

    fn current_epoch(&self, cell: CellId) -> u64 {
        let guard = self.inner.lock().expect("memory store lock");
        guard
            .durable
            .cells
            .get(&cell)
            .map(|c| c.current_epoch)
            .unwrap_or(0)
    }
}

impl Maintenance for MemoryStore {
    fn reclaim(&mut self, policy: &RetentionPolicy) -> ReclaimReport {
        let mut guard = self.inner.lock().expect("memory store lock");
        if !policy.census_complete {
            let retained = guard.durable.durable_blobs.len();
            return ReclaimReport::closed(ReclaimClosedReason::PartialCensus, retained);
        }

        let mut protected: BTreeSet<BlobRef> = BTreeSet::new();

        // 1. Current heads of every cell.
        for cell in guard.durable.cells.values() {
            if let Some(head_commit) = cell.commits.get(&cell.head) {
                for &root in &head_commit.object_roots {
                    protected.insert(BlobRef::from_content_hash(root));
                }
            }
        }

        #[cfg(feature = "mut-store-gc-heads-only")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-store-gc-heads-only (reclaim walked only current cell heads, ignoring pins, reservations, retained anchors, and obligations)"
            );
        }

        #[cfg(feature = "mut-rt2-gc-heads-only")]
        eprintln!(
            "MUTANT_ACTIVATED: mut-rt2-gc-heads-only (omit reservations, pinned readers and promised anchors)"
        );
        #[cfg(not(any(feature = "mut-store-gc-heads-only", feature = "mut-rt2-gc-heads-only")))]
        {
            // 2. Active planned-root reservations.
            for res in guard.durable.reservations.values() {
                if res.state() == ReservationState::Active {
                    protected.extend(res.planned_roots().iter().copied());
                }
            }

            // 3. Active reader pins.
            #[cfg(feature = "mut-store-pin-ignored")]
            {
                let pin_count = guard.pins.lock().expect("pin registry lock").active_count();
                if pin_count > 0 {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-store-pin-ignored (reclaim ignored {pin_count} active reader pin(s))"
                    );
                }
            }
            #[cfg(not(feature = "mut-store-pin-ignored"))]
            {
                let pin_blobs = guard
                    .pins
                    .lock()
                    .expect("pin registry lock")
                    .protected_blobs();
                protected.extend(pin_blobs);
            }

            // 4. Promised historical anchors.
            for &(cell_id, anchor) in &policy.retained_anchors {
                if let Some(prefix) = guard.resolve_prefix(cell_id, anchor) {
                    protected.extend(prefix.reachable_blobs());
                }
            }

            // 5. Retained retry/replay idempotency receipts.
            for key in &policy.retained_idem_keys {
                for cell in guard.durable.cells.values() {
                    if let Some(stored) = cell.idem_rows.get(key)
                        && let Some(cref) = stored.commit_ref
                        && let Some(commit) = cell.commits.get(&cref)
                    {
                        for &root in &commit.object_roots {
                            protected.insert(BlobRef::from_content_hash(root));
                        }
                    }
                }
            }

            // 6. Pending external obligations.
            protected.extend(policy.external_obligations.iter().copied());
        }

        let mut reclaimed_blobs = Vec::new();
        let all_keys: Vec<BlobRef> = guard.durable.durable_blobs.keys().copied().collect();
        for blob in all_keys {
            if !protected.contains(&blob) {
                guard.durable.durable_blobs.remove(&blob);
                reclaimed_blobs.push(blob);
            }
        }

        // Also clear abandoned/committed reservation records once reclamation finishes.
        let before_res = guard.durable.reservations.len();
        guard
            .durable
            .reservations
            .retain(|_, res| res.state() == ReservationState::Active);
        let cleared_reservations = before_res.saturating_sub(guard.durable.reservations.len());

        ReclaimReport {
            executed: true,
            closed_reason: None,
            reclaimed_blobs,
            retained_blobs: guard.durable.durable_blobs.len(),
            cleared_reservations,
        }
    }
}

struct MemoryCellWriter {
    inner: Arc<Mutex<MemoryInner>>,
    cell: CellId,
    epoch: u64,
    writer_id: u64,
}

impl CellWriter for MemoryCellWriter {
    fn commit(&mut self, write: CellWrite) -> Result<CellCommitRef, CellFault> {
        let mut guard = self.inner.lock().expect("memory store lock");
        if guard.is_crashed() {
            return Err(CellFault::Durability);
        }
        let mut backend = MemoryCommitBackend { inner: &mut guard };
        execute_commit_pipeline(&mut backend, self.cell, self.epoch, self.writer_id, write)
    }
}

struct MemoryCommitBackend<'a> {
    inner: &'a mut MemoryInner,
}

impl CommitBackend for MemoryCommitBackend<'_> {
    fn corrupted_blob(&self, cell: CellId) -> Option<BlobRef> {
        self.inner
            .durable
            .cells
            .get(&cell)
            .and_then(|c| c.corrupted)
    }

    fn lookup_idem_outcome(&self, cell: CellId, key: &IdempotencyKey) -> Option<IdemLookup> {
        let stored = self.inner.durable.cells.get(&cell)?.idem_rows.get(key)?;
        match stored.row.state {
            IdemState::Committed => Some(IdemLookup::Committed {
                payload: stored.row.payload,
                commit_ref: stored.commit_ref?,
            }),
            IdemState::InProgress => Some(IdemLookup::InProgress {
                payload: stored.row.payload,
                disposition: stored.row.disposition.clone(),
            }),
        }
    }

    fn on_fence_check(&mut self) -> Result<(), CellFault> {
        if self.inner.hit_crash_point(CrashPoint::FenceCheck) {
            return Err(CellFault::Durability);
        }
        Ok(())
    }

    fn current_epoch(&self, cell: CellId) -> u64 {
        self.inner
            .durable
            .cells
            .get(&cell)
            .map(|c| c.current_epoch)
            .unwrap_or(0)
    }

    fn active_writer_id(&self, cell: CellId) -> u64 {
        self.inner
            .durable
            .cells
            .get(&cell)
            .map(|c| c.active_writer_id)
            .unwrap_or(0)
    }

    fn current_head(&self, cell: CellId) -> CellCommitRef {
        self.inner
            .durable
            .cells
            .get(&cell)
            .map(|c| c.head)
            .unwrap_or(GENESIS_COMMIT_REF)
    }

    fn current_seq(&self, cell: CellId) -> u64 {
        self.inner
            .durable
            .cells
            .get(&cell)
            .map(|c| c.seq)
            .unwrap_or(0)
    }

    fn limits(&self) -> RegionLimits {
        self.inner.volatile.limits
    }

    fn anchor_exists(&self, cell: CellId, anchor: AnchorRef) -> bool {
        self.inner.resolve_prefix(cell, anchor).is_some()
    }

    fn verify_cross_cell_ref(&self, cref: &CrossCellRef) -> bool {
        let Some(prefix) = self
            .inner
            .resolve_prefix(cref.target_cell, cref.target_anchor)
        else {
            return false;
        };
        prefix.contains_blob(&cref.blob)
            && self.inner.durable.durable_blobs.contains_key(&cref.blob)
    }

    fn verify_staged_durable(&self, cell: CellId, staged: &StagedObject) -> Result<(), CellFault> {
        let Some(res) = self
            .inner
            .durable
            .reservations
            .get(&staged.reservation_id())
        else {
            return Err(CellFault::UnstagedObject {
                blob: staged.blob(),
            });
        };
        if res.cell() != cell
            || res.state() != ReservationState::Active
            || !res.contains_root(&staged.blob())
        {
            return Err(CellFault::UnstagedObject {
                blob: staged.blob(),
            });
        }

        if self
            .inner
            .durable
            .durable_blobs
            .get(&staged.blob())
            .is_some_and(|bytes| bytes.len() == staged.byte_len())
        {
            return Ok(());
        }

        #[cfg(feature = "mut-memstore-skip-persist")]
        {
            if self
                .inner
                .volatile
                .volatile_blobs
                .get(&staged.blob())
                .is_some_and(|bytes| bytes.len() == staged.byte_len())
            {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-memstore-skip-persist (publishing root {} over volatile bytes)",
                    staged.blob()
                );
                return Ok(());
            }
        }

        #[cfg(feature = "mut-store-root-before-bytes")]
        {
            if self
                .inner
                .volatile
                .volatile_blobs
                .get(&staged.blob())
                .is_some_and(|bytes| bytes.len() == staged.byte_len())
            {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-store-root-before-bytes (publishing root {} before bytes are durable)",
                    staged.blob()
                );
                return Ok(());
            }
        }

        Err(CellFault::UnstagedObject {
            blob: staged.blob(),
        })
    }

    fn publish_atomic(
        &mut self,
        cell: CellId,
        commit: CellCommit,
        write: &CellWrite,
        proposal_digest: Digest,
    ) -> Result<CellCommitRef, CellFault> {
        if self.inner.hit_crash_point(CrashPoint::MetadataCommit) {
            return Err(CellFault::Durability);
        }

        let commit_ref = commit.commit_ref();
        let anchor_ref = commit.anchor_ref();

        #[cfg(feature = "mut-store-ack-before-commit")]
        {
            if self
                .inner
                .would_hit_crash_point_next(CrashPoint::Acknowledgement)
            {
                self.inner.hit_crash_point(CrashPoint::Acknowledgement);
                eprintln!(
                    "MUTANT_ACTIVATED: mut-store-ack-before-commit (acknowledged commit {} before metadata commit persisted)",
                    commit_ref.digest()
                );
                return Ok(commit_ref);
            }
        }

        // Single atomic durable metadata transaction: inline blobs, reservation conversion,
        // commit record, head update, anchor mapping, and idempotency row publish together.
        #[cfg(any(
            feature = "mut-store-root-before-bytes",
            feature = "mut-rt2-root-before-bytes"
        ))]
        let drop_staged_durability = self
            .inner
            .would_hit_crash_point_next(CrashPoint::Acknowledgement);

        for obj in write.proposal.objects() {
            match obj {
                PublishableObject::Inline(inline) => {
                    self.inner
                        .durable
                        .durable_blobs
                        .insert(inline.blob(), inline.bytes().to_vec());
                }
                PublishableObject::Staged(staged) => {
                    #[cfg(any(
                        feature = "mut-store-root-before-bytes",
                        feature = "mut-rt2-root-before-bytes"
                    ))]
                    if drop_staged_durability {
                        #[cfg(feature = "mut-rt2-root-before-bytes")]
                        eprintln!(
                            "MUTANT_ACTIVATED: mut-rt2-root-before-bytes (published root {} with volatile bytes at acknowledgement)",
                            staged.blob()
                        );
                        #[cfg(feature = "mut-store-root-before-bytes")]
                        eprintln!(
                            "MUTANT_ACTIVATED: mut-store-root-before-bytes (published staged root {} before bytes reached durable storage)",
                            staged.blob()
                        );
                        if let Some(bytes) = self.inner.durable.durable_blobs.remove(&staged.blob())
                        {
                            self.inner
                                .volatile
                                .volatile_blobs
                                .insert(staged.blob(), bytes);
                        }
                    }
                    if let Some(res) = self
                        .inner
                        .durable
                        .reservations
                        .get_mut(&staged.reservation_id())
                    {
                        *res = res.clone().with_state(ReservationState::Committed);
                    }
                }
            }
        }

        let state = self.inner.durable.cells.entry(cell).or_default();
        state.head = commit_ref;
        state.seq = commit.seq;
        state.commits.insert(commit_ref, commit);
        state.commit_order.push(commit_ref);
        state.anchors.insert(anchor_ref, commit_ref);
        state.idem_rows.insert(
            write.key,
            StoredIdemRow {
                row: IdemRow {
                    payload: proposal_digest,
                    state: IdemState::Committed,
                    disposition: write.proposal.disposition().to_vec(),
                    receipt: write.proposal.receipt().to_vec(),
                },
                commit_ref: Some(commit_ref),
            },
        );

        // Step 7: acknowledgement happens strictly AFTER the durable commit completes.
        if self.inner.hit_crash_point(CrashPoint::Acknowledgement) {
            return Err(CellFault::Durability);
        }

        Ok(commit_ref)
    }
}
