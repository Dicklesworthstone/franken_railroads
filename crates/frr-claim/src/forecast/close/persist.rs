//! Close is a compare-and-append on the registration snapshot. The pair
//! lives inside the candidate row. An already committed baseline may be
//! shared by multiple candidates without another standalone score.
use super::super::{
    ContentHash, ForecastCommitWitness, ForecastRef, ForecastRegistration, ForecastSlotRef,
    Injection, MemorySlots, SlotAppend, SlotFault,
};
use super::{Acquisition, CloseKey, CloseRecord, ReleaseFinding, ResolutionRead};
use crate::VintageRef;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Discrepancy {
    pub key: CloseKey,
    pub vintage: VintageRef,
    pub existing: ContentHash,
    pub conflicting: ContentHash,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectedSlot {
    pub slot: ForecastSlotRef,
    pub registration: Option<(ForecastRef, Option<ForecastCommitWitness>)>,
}

impl ExpectedSlot {
    pub(super) fn at(slot: ForecastSlotRef, current: Option<&ForecastRegistration>) -> Self {
        Self {
            slot,
            registration: current.map(|r| (r.forecast, r.witness.clone())),
        }
    }
}

#[derive(Clone, Debug)]
pub struct CloseBatch {
    pub(super) expected: Vec<ExpectedSlot>,
    pub(super) candidate: CloseRecord,
    pub(super) baseline: Option<CloseRecord>,
    pub(super) discrepancies: BTreeSet<Discrepancy>,
}

impl CloseBatch {
    pub fn expected(&self) -> &[ExpectedSlot] {
        &self.expected
    }

    pub fn records(&self) -> impl Iterator<Item = &CloseRecord> {
        std::iter::once(&self.candidate).chain(self.baseline.as_ref())
    }

    pub fn discrepancies(&self) -> &BTreeSet<Discrepancy> {
        &self.discrepancies
    }
}

/// The trusted store adapter owns service authentication and the pinned
/// read view. Atomically compare the slot anchors *and* witness attachments,
/// insert only vacant close keys, and deduplicate discrepancies. On a race
/// expose the winning row before returning a stale/key conflict.
pub trait CloseAppend: SlotAppend {
    type Reader: ResolutionRead;
    fn reader(&self) -> &Self::Reader;
    fn closed(&self, key: CloseKey) -> Option<&CloseRecord>;
    fn append_close(&mut self, batch: CloseBatch) -> Result<(), SlotFault>;
    fn review(&mut self, discrepancies: BTreeSet<Discrepancy>) -> Result<(), SlotFault>;
}

#[derive(Default)]
pub(in crate::forecast) struct CloseBook {
    records: BTreeMap<CloseKey, CloseRecord>,
    discrepancies: BTreeSet<Discrepancy>,
}

impl<R: ResolutionRead> MemorySlots<R> {
    pub fn dispositions(&self) -> impl ExactSizeIterator<Item = &CloseRecord> {
        self.closes.records.values()
    }

    pub fn discrepancies(&self) -> &BTreeSet<Discrepancy> {
        &self.closes.discrepancies
    }
}

impl<R: ResolutionRead> CloseAppend for MemorySlots<R> {
    type Reader = R;

    fn reader(&self) -> &R {
        &self.reader
    }

    fn closed(&self, key: CloseKey) -> Option<&CloseRecord> {
        self.closes.records.get(&key)
    }

    fn append_close(&mut self, batch: CloseBatch) -> Result<(), SlotFault> {
        for e in batch.expected() {
            if *e != ExpectedSlot::at(e.slot, self.read_slot(e.slot)) {
                return Err(SlotFault::KeyConflict);
            }
        }
        for row in batch.records() {
            if let Some(old) = self.closed(row.key())
                && old != row
            {
                return Err(SlotFault::StaleExpected {
                    current: old.forecast.anchor,
                });
            }
        }
        if batch.records().all(|row| self.closed(row.key()).is_some()) {
            return self.review(batch.discrepancies);
        }
        self.advance_sequence()?;
        // No fallible operation between these inserts and the durable
        // acknowledgement. Losing the reply leaves the complete pair.
        for row in std::iter::once(batch.candidate).chain(batch.baseline) {
            self.closes.records.entry(row.key()).or_insert(row);
        }
        self.closes.discrepancies.extend(batch.discrepancies);
        if self.inject == Some(Injection::LoseReplyAfterClose) {
            self.inject = None;
            return Err(SlotFault::Durability);
        }
        Ok(())
    }

    fn review(&mut self, discrepancies: BTreeSet<Discrepancy>) -> Result<(), SlotFault> {
        if !discrepancies.is_subset(&self.closes.discrepancies) {
            self.advance_sequence()?;
            self.closes.discrepancies.extend(discrepancies);
        }
        Ok(())
    }
}

impl CloseRecord {
    pub(super) fn same_snapshot(&self, view: &Acquisition) -> bool {
        self.acquisition == view.anchor && self.cut == view.cut && self.ledger == view.ledger
    }

    /// Compare publisher identities, not transport metadata. A mirror copy or
    /// a reordering of the inventory must not manufacture a new event.
    pub(super) fn discrepancies(&self, incoming: &[ReleaseFinding]) -> BTreeSet<Discrepancy> {
        let mut existing = BTreeMap::new();
        for f in self.releases.iter().filter(|f| f.witnessed()) {
            existing
                .entry(f.release.vintage)
                .or_insert_with(|| f.release.payload());
        }
        let key = self.key();
        incoming
            .iter()
            .filter(|f| f.witnessed())
            .filter_map(|f| {
                let release = f.release;
                let &original = existing.get(&release.vintage)?;
                let conflicting = release.payload();
                (conflicting != original).then_some(Discrepancy {
                    key,
                    vintage: release.vintage,
                    existing: original,
                    conflicting,
                })
            })
            .collect()
    }
}
