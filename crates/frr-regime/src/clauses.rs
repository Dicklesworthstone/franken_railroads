//! Immutable legal citations and the code lists defined by those citations (§26.3).

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{Blake3, key::SnapshotId};
use serde::{Deserialize, Serialize};

use crate::{ClauseRef, CodeListId, LawVersionId, Register, RowId, SnapshotIndex};

pub type ClauseKey = (LawVersionId, ClauseRef);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClauseEntry {
    pub law: LawVersionId,
    pub clause: ClauseRef,
    pub snapshot: SnapshotId,
    pub text_digest: Blake3,
    pub successor: Option<ClauseKey>,
}

impl ClauseEntry {
    pub fn citation(&self) -> LawRef {
        LawRef {
            law: self.law,
            clause: self.clause.clone(),
            snapshot: self.snapshot,
        }
    }
}

/// A half-open byte range in one raw member of the cited Waybill snapshot.
/// The register retains the commitment, never a copy of restricted text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClauseSource {
    pub entry: ClauseEntry,
    pub blob: Blake3,
    pub start: u64,
    pub end: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LawRef {
    pub law: LawVersionId,
    pub clause: ClauseRef,
    pub snapshot: SnapshotId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodeList {
    pub id: CodeListId,
    pub defined_by: ClauseKey,
    pub kind: CodeListKind,
    pub codes: Vec<CodeEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CodeListKind {
    TrackClass,
    Other { code: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodeEntry {
    pub code: TrackClassCode,
    pub label: String,
    pub flags: CodeFlags,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodeFlags {
    pub excepted: bool,
    pub higher_class_subpart: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrackClassCode {
    pub list: CodeListId,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClauseError {
    WrongSnapshot(ClauseKey),
    Unreadable(Blake3),
    WrongText(ClauseKey),
    Duplicate(ClauseKey),
    ChangedPin(ClauseKey),
    UnknownSuccessor(ClauseKey),
    CrossJurisdiction(ClauseKey),
    Cycle(ClauseKey),
    OrphanList(CodeListId),
    InvalidList(CodeListId),
    ChangedList(CodeListId),
}

#[derive(Debug, Clone, Default)]
pub struct ClauseRegistry {
    entries: BTreeMap<ClauseKey, ClauseSource>,
    lists: BTreeMap<CodeListId, CodeList>,
}

impl ClauseRegistry {
    /// Load one complete revision atomically. Start with an empty registry,
    /// then supply each new revision to the last accepted one. Existing pins
    /// and lists must remain present. Only an absent successor may be filled.
    pub fn revision(
        &self,
        register: &Register,
        index: &SnapshotIndex,
        sources: impl IntoIterator<Item = ClauseSource>,
        lists: impl IntoIterator<Item = CodeList>,
        mut read: impl FnMut(Blake3) -> Option<Vec<u8>>,
    ) -> Result<Self, ClauseError> {
        let mut result = Self::default();
        let mut blobs = BTreeMap::new();
        for source in sources {
            let ClauseSource {
                ref entry,
                blob,
                start,
                end,
            } = source;
            let key = (entry.law, entry.clause.clone());
            if !register
                .snapshots(RowId::Law(entry.law))
                .contains(&entry.snapshot)
                || !register
                    .law(entry.law)
                    .is_some_and(|law| law.sources.iter().any(|s| s.digest == blob))
                || !index.snapshots_of(&blob).contains(&entry.snapshot)
            {
                return Err(ClauseError::WrongSnapshot(key));
            }
            let bytes = match blobs.entry(blob) {
                std::collections::btree_map::Entry::Vacant(slot) => {
                    let bytes = read(blob)
                        .filter(|b| Blake3::hash(b) == blob)
                        .ok_or(ClauseError::Unreadable(blob))?;
                    slot.insert(bytes)
                }
                std::collections::btree_map::Entry::Occupied(slot) => slot.into_mut(),
            };
            let text = usize::try_from(start)
                .ok()
                .zip(usize::try_from(end).ok())
                .and_then(|(lo, hi)| bytes.get(lo..hi))
                .filter(|s| !s.is_empty());
            if text.map(Blake3::hash) != Some(entry.text_digest) {
                return Err(ClauseError::WrongText(key));
            }
            if result.entries.insert(key.clone(), source).is_some() {
                return Err(ClauseError::Duplicate(key));
            }
        }
        for (key, old) in &self.entries {
            if !result.entries.get(key).is_some_and(|new| {
                old.blob == new.blob
                    && old.start == new.start
                    && old.end == new.end
                    && old.entry.snapshot == new.entry.snapshot
                    && old.entry.text_digest == new.entry.text_digest
                    && (old.entry.successor.is_none() || old.entry.successor == new.entry.successor)
            }) {
                return Err(ClauseError::ChangedPin(key.clone()));
            }
        }
        result.check_links(register)?;
        for list in lists {
            if !result.entries.contains_key(&list.defined_by) {
                if !cfg!(feature = "mut-orphan-code-list") {
                    return Err(ClauseError::OrphanList(list.id));
                }
                eprintln!("MUTANT_ACTIVATED: mut-orphan-code-list (unbound clause)");
            }
            let mut codes = BTreeSet::new();
            if list.codes.is_empty()
                || matches!(&list.kind, CodeListKind::Other { code } if code.trim().is_empty())
                || result.lists.contains_key(&list.id)
                || list.codes.iter().any(|e| {
                    e.code.list != list.id
                        || e.code.code.trim().is_empty()
                        || e.code.code.trim() != e.code.code
                        || e.label.trim().is_empty()
                        || !codes.insert(&e.code.code)
                        || (e.flags.excepted && e.flags.higher_class_subpart)
                })
            {
                return Err(ClauseError::InvalidList(list.id));
            }
            result.lists.insert(list.id.clone(), list);
        }
        for (id, old) in &self.lists {
            if result.lists.get(id) != Some(old) {
                return Err(ClauseError::ChangedList(id.clone()));
            }
        }
        Ok(result)
    }

    // Iterative so a long chain cannot exhaust the host stack. Each entry
    // belongs to at most one unfinished path at a time.
    fn check_links(&self, register: &Register) -> Result<(), ClauseError> {
        let mut checked: BTreeSet<&ClauseKey> = BTreeSet::new();
        for start in self.entries.keys() {
            let mut path = BTreeSet::new();
            let mut key = start;
            while !checked.contains(key) {
                if !path.insert(key) {
                    return Err(ClauseError::Cycle(key.clone()));
                }
                let row = self
                    .entries
                    .get(key)
                    .ok_or_else(|| ClauseError::UnknownSuccessor(key.clone()))?;
                let Some(next) = &row.entry.successor else {
                    break;
                };
                if !self.entries.contains_key(next) {
                    return Err(ClauseError::UnknownSuccessor(next.clone()));
                }
                if register.law(key.0).map(|r| r.jurisdiction)
                    != register.law(next.0).map(|r| r.jurisdiction)
                {
                    return Err(ClauseError::CrossJurisdiction(key.clone()));
                }
                key = next;
            }
            checked.extend(path);
        }
        Ok(())
    }

    /// A pinned reading never follows an amendment implicitly.
    pub fn source(&self, citation: &LawRef) -> Option<&ClauseSource> {
        let row = self.entries.get(&(citation.law, citation.clause.clone()))?;
        if row.entry.snapshot != citation.snapshot {
            return None;
        }
        if cfg!(feature = "mut-clause-edit-in-place")
            && let Some(next) = &row.entry.successor
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-clause-edit-in-place (successor replaced pinned text)"
            );
            return self.entries.get(next);
        }
        Some(row)
    }

    pub fn pinned(&self, citation: &LawRef) -> Option<&ClauseEntry> {
        self.source(citation).map(|s| &s.entry)
    }

    pub fn latest(&self, citation: &LawRef) -> Option<&ClauseEntry> {
        let mut row = self.pinned(citation)?;
        while let Some(next) = &row.successor {
            row = &self.entries.get(next)?.entry;
        }
        Some(row)
    }

    pub fn list(&self, id: &CodeListId) -> Option<&CodeList> {
        self.lists.get(id)
    }

    /// A code from another version or jurisdiction is not interchangeable
    /// even if both publishers printed exactly the same number.
    pub fn track_class(&self, rule: &LawRef, code: &TrackClassCode) -> Option<&CodeEntry> {
        let row = self.pinned(rule)?;
        let list = self.list(&code.list)?;
        if list.kind != CodeListKind::TrackClass
            || list.defined_by.0 != row.law
            || list.defined_by.1 != row.clause
        {
            return None;
        }
        list.codes.iter().find(|entry| &entry.code == code)
    }
}
