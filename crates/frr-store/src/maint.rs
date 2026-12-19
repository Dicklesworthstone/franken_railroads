//! Exclusive maintenance and reclamation pass (BD-0024.1; §33.4).
//!
//! Reclamation runs only as an exclusive pass after writers drain, protecting the transitive
//! closure of current heads, active planned-root reservations, promised historical anchors,
//! active reader pins, retained retry/replay receipts, and pending external obligations.
//! A partial root census leaves reclamation closed.

use std::collections::BTreeSet;

use frr_core::ids::{AnchorRef, CellId, IdemKey};
use serde::{Deserialize, Serialize};

use crate::object::BlobRef;

/// Compartment retention policy supplied to [`Maintenance::reclaim`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetentionPolicy {
    /// Historical `(cell, anchor)` pairs promised for retention.
    pub retained_anchors: BTreeSet<(CellId, AnchorRef)>,
    /// Retry/replay idempotency keys within their registered retention period.
    pub retained_idem_keys: BTreeSet<IdemKey>,
    /// Blobs pinned by pending external obligations for their retention window.
    pub external_obligations: BTreeSet<BlobRef>,
    /// Must be `true` for reclamation to run; a partial census leaves reclamation closed (§33.4).
    pub census_complete: bool,
}

impl RetentionPolicy {
    /// Complete-census retention policy with no extra historical or external pins.
    pub fn complete_empty() -> Self {
        Self {
            retained_anchors: BTreeSet::new(),
            retained_idem_keys: BTreeSet::new(),
            external_obligations: BTreeSet::new(),
            census_complete: true,
        }
    }

    /// Partial-census policy: forces reclamation to stay closed and delete nothing.
    pub fn partial_census() -> Self {
        Self {
            retained_anchors: BTreeSet::new(),
            retained_idem_keys: BTreeSet::new(),
            external_obligations: BTreeSet::new(),
            census_complete: false,
        }
    }

    pub fn with_retained_anchor(mut self, cell: CellId, anchor: AnchorRef) -> Self {
        self.retained_anchors.insert((cell, anchor));
        self
    }

    pub fn with_retained_idem(mut self, key: IdemKey) -> Self {
        self.retained_idem_keys.insert(key);
        self
    }

    pub fn with_external_obligation(mut self, blob: BlobRef) -> Self {
        self.external_obligations.insert(blob);
        self
    }
}

/// Reason an exclusive maintenance pass remained closed without reclaiming anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ReclaimClosedReason {
    PartialCensus,
    ActiveWriters,
    /// An unreadable or uncommittable generation cannot establish a safe census.
    Durability,
}

/// Deterministic summary returned by [`Maintenance::reclaim`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReclaimReport {
    pub executed: bool,
    pub closed_reason: Option<ReclaimClosedReason>,
    pub reclaimed_blobs: Vec<BlobRef>,
    pub retained_blobs: usize,
    pub cleared_reservations: usize,
}

impl ReclaimReport {
    pub fn closed(reason: ReclaimClosedReason, retained_blobs: usize) -> Self {
        Self {
            executed: false,
            closed_reason: Some(reason),
            reclaimed_blobs: Vec::new(),
            retained_blobs,
            cleared_reservations: 0,
        }
    }
}

/// Exclusive maintenance pass over a store compartment (§33.4).
pub trait Maintenance {
    fn reclaim(&mut self, policy: &RetentionPolicy) -> ReclaimReport;
}
