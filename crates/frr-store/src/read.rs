//! Heads, committed prefixes, and RAII reader pins (BD-0024.1; §33.4).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use frr_core::ids::{AnchorRef, CellCommitRef, CellId};
use serde::{Deserialize, Serialize};

use crate::cell::CellCommit;
use crate::object::BlobRef;

/// An immutable committed prefix resolved at a specific anchor (§33.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommittedPrefix {
    pub cell: CellId,
    pub anchor: AnchorRef,
    pub head: CellCommitRef,
    pub commits: Vec<CellCommit>,
}

impl CommittedPrefix {
    /// Every blob referenced by any commit in this prefix.
    pub fn reachable_blobs(&self) -> BTreeSet<BlobRef> {
        let mut blobs = BTreeSet::new();
        for commit in &self.commits {
            for &root in &commit.object_roots {
                blobs.insert(BlobRef::from_content_hash(root));
            }
        }
        blobs
    }

    /// Blobs referenced directly by the anchor commit itself (head of this prefix).
    pub fn head_blobs(&self) -> BTreeSet<BlobRef> {
        let mut blobs = BTreeSet::new();
        if let Some(last) = self.commits.last() {
            for &root in &last.object_roots {
                blobs.insert(BlobRef::from_content_hash(root));
            }
        }
        blobs
    }

    /// Whether `blob` is reachable within this committed prefix.
    pub fn contains_blob(&self, blob: &BlobRef) -> bool {
        self.commits.iter().any(|commit| {
            commit
                .object_roots
                .iter()
                .any(|&root| BlobRef::from_content_hash(root) == *blob)
        })
    }
}

/// Shared release registry backing [`ReaderPin`] drop guards so pins automatically release
/// reclamation protection when dropped.
#[derive(Debug, Default)]
pub struct PinRegistry {
    next_id: u64,
    active: BTreeMap<u64, (CellId, AnchorRef, BTreeSet<BlobRef>)>,
}

impl PinRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(
        &mut self,
        cell: CellId,
        anchor: AnchorRef,
        protected_blobs: BTreeSet<BlobRef>,
    ) -> u64 {
        self.next_id = self.next_id.saturating_add(1);
        let id = self.next_id;
        self.active.insert(id, (cell, anchor, protected_blobs));
        id
    }

    pub fn release(&mut self, id: u64) {
        self.active.remove(&id);
    }

    pub fn active_count(&self) -> usize {
        self.active.len()
    }

    pub fn protected_blobs(&self) -> BTreeSet<BlobRef> {
        let mut out = BTreeSet::new();
        for (_, _, blobs) in self.active.values() {
            out.extend(blobs.iter().copied());
        }
        out
    }

    pub fn active_anchors(&self) -> Vec<(CellId, AnchorRef)> {
        self.active
            .values()
            .map(|(cell, anchor, _)| (*cell, *anchor))
            .collect()
    }
}

/// Active pin protecting a committed anchor's transitive closure from reclamation until dropped.
///
/// While held, the pinned prefix remains readable even across exclusive maintenance passes and
/// subsequent commits that advance the cell's head.
/// Reads verified durable blob bytes by reference (`None` when absent).
pub type BlobReader = Box<dyn Fn(&BlobRef) -> Option<Vec<u8>> + Send + Sync>;

pub struct ReaderPin {
    pin_id: u64,
    prefix: CommittedPrefix,
    registry: Arc<Mutex<PinRegistry>>,
    blob_reader: BlobReader,
}

impl core::fmt::Debug for ReaderPin {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ReaderPin")
            .field("pin_id", &self.pin_id)
            .field("cell", &self.prefix.cell)
            .field("anchor", &self.prefix.anchor)
            .field("head", &self.prefix.head)
            .finish()
    }
}

impl ReaderPin {
    /// Construct a pin registered in `registry` with a closure reading verified durable blobs.
    pub fn new(
        pin_id: u64,
        prefix: CommittedPrefix,
        registry: Arc<Mutex<PinRegistry>>,
        blob_reader: BlobReader,
    ) -> Self {
        Self {
            pin_id,
            prefix,
            registry,
            blob_reader,
        }
    }

    pub const fn pin_id(&self) -> u64 {
        self.pin_id
    }

    pub const fn cell(&self) -> CellId {
        self.prefix.cell
    }

    pub const fn anchor(&self) -> AnchorRef {
        self.prefix.anchor
    }

    pub const fn head(&self) -> CellCommitRef {
        self.prefix.head
    }

    pub fn prefix(&self) -> &CommittedPrefix {
        &self.prefix
    }

    /// Read a blob reachable within this pinned committed prefix.
    ///
    /// Blobs outside the pinned prefix (including uncommitted writes or later commits) return `None`.
    pub fn read_blob(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        if !self.prefix.contains_blob(blob) {
            return None;
        }
        (self.blob_reader)(blob)
    }
}

impl Drop for ReaderPin {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.registry.lock() {
            guard.release(self.pin_id);
        }
    }
}

/// Read side over authority cells: current heads, committed prefix resolution, and reader pins.
pub trait CellRead {
    /// Current committed head of `cell` ([`crate::cell::GENESIS_COMMIT_REF`] if no commits yet).
    fn head(&self, cell: CellId) -> CellCommitRef;

    /// Resolve a committed prefix at `anchor` for `cell`.
    fn resolve(&self, cell: CellId, anchor: AnchorRef) -> Option<CommittedPrefix>;

    /// Acquire a [`ReaderPin`] protecting `anchor`'s transitive closure from reclamation until dropped.
    fn pin(&self, cell: CellId, anchor: AnchorRef) -> Option<ReaderPin>;
}
