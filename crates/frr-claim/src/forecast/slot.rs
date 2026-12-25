//! Synchronous compare-and-append contract. MemorySlots models the two
//! atomic appends for deterministic recovery tests. Native storage is BD-0159.
use super::{
    ClaimRefusal, ContentHash, ForecastCommitWitness, ForecastRequest, ForecastSlotRef, UtcMillis,
    refuse,
};
use frr_core::{
    ids::{AnchorRef, CellCommitRef, CellId},
    time::witness::{CommitAnchor, RecordStamp},
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ForecastRef {
    pub slot: ForecastSlotRef,
    pub anchor: CommitAnchor,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlotRecord {
    pub(super) request: ForecastRequest,
    digest: ContentHash,
    prediction: Vec<u8>,
    pub(super) profile: ContentHash,
    root: ContentHash,
}

impl SlotRecord {
    read_field!(request: &ForecastRequest);
    read_field!(digest: ContentHash);
    read_field!(prediction: &[u8]);
    read_field!(profile: ContentHash);
    read_field!(root: ContentHash);

    pub(super) fn new(request: ForecastRequest, prediction: Vec<u8>, profile: ContentHash) -> Self {
        let digest = ContentHash::hash(&request.canonical_bytes());
        let mut bytes = b"frr.forecast.record/1".to_vec();
        for hash in [digest, ContentHash::hash(&prediction), profile] {
            bytes.extend(hash.to_bytes());
        }
        Self {
            request,
            digest,
            prediction,
            profile,
            root: ContentHash::hash(&bytes),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForecastRegistration {
    pub record: SlotRecord,
    pub forecast: ForecastRef,
    pub committed_at: RecordStamp,
    pub acknowledged_at: UtcMillis,
    pub witness: Option<ForecastCommitWitness>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlotFault {
    StaleExpected { current: CommitAnchor },
    KeyConflict,
    RegionLimit,
    Durability,
}

pub(super) fn conflict() -> ClaimRefusal {
    refuse(
        630,
        "Rewrite under committed identity",
        "different request or clock attachment at an occupied slot",
    )
}

impl SlotFault {
    pub(super) fn refusal(self) -> ClaimRefusal {
        match self {
            Self::KeyConflict | Self::StaleExpected { .. } => conflict(),
            _ => ClaimRefusal::pending_cv6(format!("forecast append not acknowledged: {self:?}")),
        }
    }
}

pub trait SlotAppend {
    fn read_slot(&self, slot: ForecastSlotRef) -> Option<&ForecastRegistration>;
    fn compare_and_append(
        &mut self,
        expected: Option<CommitAnchor>,
        record: SlotRecord,
    ) -> Result<ForecastRef, SlotFault>;
    /// Separate, write-once attachment. The witnessed prefix excludes this append.
    fn attach(&mut self, witness: ForecastCommitWitness) -> Result<(), SlotFault>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Injection {
    CrashBeforeWitness,
    LoseReplyAfterWitness,
    LoseReplyAfterClose,
    DelayAckUntil(UtcMillis),
}

pub struct MemorySlots<R = ()> {
    cell: CellId,
    sequence: u64,
    first_known: UtcMillis,
    entries: BTreeMap<ForecastSlotRef, ForecastRegistration>,
    pub(super) reader: R,
    pub(super) closes: super::close::CloseBook,
    pub inject: Option<Injection>,
}

impl MemorySlots {
    pub fn new(cell: CellId, first_known: UtcMillis) -> Self {
        Self {
            cell,
            first_known,
            sequence: 0,
            entries: BTreeMap::new(),
            reader: (),
            closes: super::close::CloseBook::default(),
            inject: None,
        }
    }
}

impl<R> MemorySlots<R> {
    /// Advance the deterministic store clock for future appends. Previously
    /// acknowledged records retain their own stamps, including on retry.
    #[must_use]
    pub fn advance_time(&mut self, at: UtcMillis) -> bool {
        if at < self.first_known {
            return false;
        }
        self.first_known = at;
        true
    }

    pub(super) fn advance_sequence(&mut self) -> Result<(), SlotFault> {
        self.sequence = self.sequence.checked_add(1).ok_or(SlotFault::RegionLimit)?;
        Ok(())
    }

    /// Open a service view over the same committed history. Only the test
    /// port permits replacing its read adapter this way.
    pub fn with_resolution<T: super::ResolutionRead>(self, reader: T) -> MemorySlots<T> {
        MemorySlots {
            cell: self.cell,
            sequence: self.sequence,
            first_known: self.first_known,
            entries: self.entries,
            closes: self.closes,
            reader,
            inject: self.inject,
        }
    }
}

fn registration_stamp(known: UtcMillis, anchor: CommitAnchor) -> RecordStamp {
    RecordStamp::new_checked(
        known,
        AnchorRef::from_digest(ContentHash::hash(&anchor.to_bytes())),
    )
}

impl<R> SlotAppend for MemorySlots<R> {
    fn read_slot(&self, slot: ForecastSlotRef) -> Option<&ForecastRegistration> {
        self.entries.get(&slot)
    }

    fn compare_and_append(
        &mut self,
        expected: Option<CommitAnchor>,
        record: SlotRecord,
    ) -> Result<ForecastRef, SlotFault> {
        let slot = record.request.slot;
        if let Some(old) = self.read_slot(slot) {
            if old.record != record && cfg!(feature = "mut-epi13-last-write-wins") {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-epi13-last-write-wins (overwrite an occupied slot)"
                );
            } else if old.record != record {
                return Err(SlotFault::KeyConflict);
            } else if expected != Some(old.forecast.anchor) {
                return Err(SlotFault::StaleExpected {
                    current: old.forecast.anchor,
                });
            } else {
                return Ok(old.forecast);
            }
        } else if expected.is_some() {
            return Err(SlotFault::KeyConflict);
        }
        self.advance_sequence()?;
        let mut bytes = b"frr.forecast.commit/1".to_vec();
        bytes.extend(self.cell.to_bytes());
        bytes.extend(self.sequence.to_be_bytes());
        bytes.extend(self.first_known.to_bytes());
        bytes.extend(record.root.to_bytes());
        let anchor = CommitAnchor::new(
            self.cell,
            CellCommitRef::from_digest(ContentHash::hash(&bytes)),
            self.sequence,
        );
        let forecast = ForecastRef { slot, anchor };
        let acknowledged_at = if let Some(Injection::DelayAckUntil(t)) = self.inject {
            self.inject = None;
            t.max(self.first_known)
        } else {
            self.first_known
        };
        self.entries.insert(
            slot,
            ForecastRegistration {
                forecast,
                record,
                committed_at: registration_stamp(self.first_known, anchor),
                acknowledged_at,
                witness: None,
            },
        );
        if self.inject == Some(Injection::CrashBeforeWitness) {
            self.inject = None;
            return Err(SlotFault::Durability);
        }
        Ok(forecast)
    }

    fn attach(&mut self, witness: ForecastCommitWitness) -> Result<(), SlotFault> {
        let r = self
            .entries
            .get_mut(&witness.forecast.slot)
            .ok_or(SlotFault::KeyConflict)?;
        if r.forecast != witness.forecast {
            return Err(SlotFault::KeyConflict);
        }
        if let Some(existing) = &r.witness {
            return if existing == &witness {
                Ok(())
            } else {
                Err(SlotFault::KeyConflict)
            };
        }
        self.sequence = self.sequence.checked_add(1).ok_or(SlotFault::RegionLimit)?;
        r.witness = Some(witness);
        if self.inject == Some(Injection::LoseReplyAfterWitness) {
            self.inject = None;
            return Err(SlotFault::Durability);
        }
        Ok(())
    }
}
