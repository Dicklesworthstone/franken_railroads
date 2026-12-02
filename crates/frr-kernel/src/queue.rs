//! Four-ary min-heap in the shared `EventKey` order (BD-0105).
//!
//! Payloads live in the scheduler's side arena. Their storage indices never
//! participate in event ordering or canonical snapshots.

use crate::fault::KernelFault;
use frr_core::key::{EntityKey, EventKey};
use std::collections::BTreeSet;

/// Pending work, with one event per `(origin, oseq)`.
///
/// Duplicate identity is checked independently of key equality: changing a
/// tick, phase, or target cannot turn the same origin sequence into a new event.
/// Committed history is protected by the scheduler's persisted origin counters.
#[derive(Clone, Debug, Default)]
pub struct EventQueue {
    heap: Vec<(EventKey, u32)>,
    pending: BTreeSet<(EntityKey, u64)>,
}

impl EventQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.heap.len()
    }

    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    pub fn peek(&self) -> Option<(EventKey, u32)> {
        self.heap.first().copied()
    }

    /// Identity membership only; heap traversal order is not canonical.
    pub(crate) fn targets(&self) -> impl Iterator<Item = EntityKey> + '_ {
        self.heap.iter().map(|(key, _)| key.target)
    }

    pub fn contains_origin_sequence(&self, origin: EntityKey, oseq: u64) -> bool {
        self.pending.contains(&(origin, oseq))
    }

    /// Reserve heap growth during transaction preflight. This changes only
    /// allocation capacity, never pending work or dispatch order.
    pub(crate) fn try_reserve(&mut self, additional: usize) -> Result<(), KernelFault> {
        self.heap
            .try_reserve(additional)
            .map_err(|_| KernelFault::CapacityExceeded)
    }

    /// Insert without overwriting existing work. Recoverable validation or
    /// capacity failures leave the queue unchanged.
    pub fn push(&mut self, key: EventKey, payload: u32) -> Result<(), KernelFault> {
        if self.pending.contains(&(key.origin, key.oseq)) {
            return Err(KernelFault::DuplicateEvent {
                origin: key.origin,
                oseq: key.oseq,
            });
        }
        self.try_reserve(1)?;
        self.pending.insert((key.origin, key.oseq));
        self.heap.push((key, payload));
        let mut index = self.heap.len() - 1;
        while index != 0 {
            let parent = (index - 1) / 4;
            if self.heap[parent].0 <= self.heap[index].0 {
                break;
            }
            self.heap.swap(index, parent);
            index = parent;
        }
        Ok(())
    }

    /// Remove the minimum key. A transaction should call this only after its
    /// preflight, or on staged queue state, so refusal cannot consume an event.
    pub fn pop(&mut self) -> Option<(EventKey, u32)> {
        if self.heap.is_empty() {
            return None;
        }
        let entry = self.heap.swap_remove(0);
        self.pending.remove(&(entry.0.origin, entry.0.oseq));
        let mut index = 0_usize;
        while let Some(first) = index.checked_mul(4).and_then(|value| value.checked_add(1)) {
            if first >= self.heap.len() {
                break;
            }
            let end = first.saturating_add(4).min(self.heap.len());
            let mut smallest = first;
            for child in first + 1..end {
                if self.heap[child].0 < self.heap[smallest].0 {
                    smallest = child;
                }
            }
            if self.heap[index].0 <= self.heap[smallest].0 {
                break;
            }
            self.heap.swap(index, smallest);
            index = smallest;
        }
        Some(entry)
    }

    /// Stable key order, independent of insertion order and heap shape. The
    /// snapshot owner replaces each side-arena index with its canonical payload.
    pub fn canonical_entries(&self) -> Vec<(EventKey, u32)> {
        let mut entries = self.heap.clone();
        entries.sort_unstable_by_key(|entry| entry.0);
        entries
    }

    /// Restore pending work in any order, rejecting duplicate origin sequences.
    /// The snapshot owner also validates frontier, counter, and payload bounds.
    pub fn from_entries(
        entries: impl IntoIterator<Item = (EventKey, u32)>,
    ) -> Result<Self, KernelFault> {
        let mut queue = Self::new();
        for (key, payload) in entries {
            queue.push(key, payload)?;
        }
        Ok(queue)
    }
}

impl PartialEq for EventQueue {
    fn eq(&self, other: &Self) -> bool {
        self.canonical_entries() == other.canonical_entries()
    }
}

impl Eq for EventQueue {}
