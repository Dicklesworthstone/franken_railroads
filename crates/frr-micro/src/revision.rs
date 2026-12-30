//! §15.13. A newly supported restriction enters replay as an immutable
//! addition to the pinned table. Preparing an addition grants no support.
//! The caller records the pin and bytes before applying the committed input.

use crate::table::{
    BoundUse, CardDigest, CardStore, EnforcedTimingBound, RestrictionProfileId, RunTimeRow,
    RunTimeTable, TableError, TableKey, TableLoadRefusal, TonnageRatingRow, TrainClassId,
    load_pinned_table, load_table,
};
use crate::tpc::{Error, Restriction};
use frr_core::Blake3;
use frr_net_schema::ProfileDigest;
use std::collections::BTreeMap;

const TAG: &[u8] = b"frr.micro.table-revision.v1\0";

/// Identity of the order whose slices were projected onto this segment.
/// A clearance names a revision, never an interval or an effective speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RestrictionRevision {
    pub source: Blake3,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestrictionScope {
    All,
    Class(TrainClassId),
}

/// Keep the original slices until clearance. A minimum over overlapping
/// orders loses both the movement selector and any temporarily hidden cap.
#[derive(Clone, Debug, Default)]
pub struct SegmentRestrictions {
    orders: BTreeMap<RestrictionRevision, (RestrictionScope, Vec<Restriction>)>,
}

impl SegmentRestrictions {
    /// Install all slices atomically. Replacing an active revision with
    /// different coverage would change the meaning of a recorded clearance.
    pub fn impose(
        &mut self,
        id: RestrictionRevision,
        scope: RestrictionScope,
        slices: &[Restriction],
    ) -> Result<(), Error> {
        if slices.is_empty()
            || slices
                .iter()
                .any(|r| r.from_mm >= r.to_mm || r.limit_mm_s == 0)
        {
            return Err(Error::Restriction);
        }
        if let Some((old_scope, old)) = self.orders.get(&id) {
            return if *old_scope == scope && old == slices {
                Ok(())
            } else {
                Err(Error::Restriction)
            };
        }
        self.orders.insert(id, (scope, slices.to_vec()));
        Ok(())
    }

    /// False means this exact source and revision was not active.
    pub fn clear(&mut self, id: RestrictionRevision) -> bool {
        self.orders.remove(&id).is_some()
    }

    /// Supply these movement-filtered slices to [`crate::tpc::Track::new`].
    /// Only that compiler resolves overlaps and hashes the effective profile.
    pub fn for_class(&self, class: TrainClassId) -> Vec<Restriction> {
        self.orders
            .values()
            .filter(|(scope, _)| {
                matches!(scope, RestrictionScope::All) || *scope == RestrictionScope::Class(class)
            })
            .flat_map(|(_, slices)| slices.iter().copied())
            .collect()
    }
}

/// One movement key, including its sparse bounds and rating bases. The
/// replay pin commits to the whole prior history as well as this addition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableRevision {
    pub pin: Blake3,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RevisionError {
    Load(TableLoadRefusal),
    InvalidTable(TableError),
    WrongPin,
    BadEncoding,
    StalePredecessor,
    DifferentProducer,
    InvalidScope,
    UnsupportedTraversal,
    Rewrite,
    Redundant,
}

impl std::fmt::Display for RevisionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "table revision: {self:?}")
    }
}
impl std::error::Error for RevisionError {}

/// Base rows are never copied into a revision. An exact lookup is either
/// satisfied by one immutable table or unsupported. A missing bound or
/// rating never falls through to a different restriction or adhesion bin.
pub struct TableHistory<'a> {
    base: RunTimeTable,
    store: &'a CardStore,
    head: Blake3,
    additions: BTreeMap<TableKey, RunTimeTable>,
}

impl<'a> TableHistory<'a> {
    pub fn load(
        bytes: &[u8],
        pin: Blake3,
        world_cards: &[CardDigest],
        profile: ProfileDigest,
        store: &'a CardStore,
    ) -> Result<Self, TableLoadRefusal> {
        let base = load_pinned_table(bytes, pin, world_cards, profile, store)?;
        Ok(Self {
            base,
            store,
            head: pin,
            additions: BTreeMap::new(),
        })
    }

    pub fn head(&self) -> Blake3 {
        self.head
    }

    fn table(&self, key: TableKey) -> &RunTimeTable {
        self.additions.get(&key).unwrap_or(&self.base)
    }

    pub fn row(&self, key: TableKey) -> Option<&RunTimeRow> {
        self.table(key).row(key)
    }

    pub fn bound(&self, key: TableKey, use_: BoundUse) -> Option<EnforcedTimingBound> {
        self.table(key).bound(key, use_)
    }

    pub fn rating(&self, key: TableKey, basis: Blake3) -> Option<&TonnageRatingRow> {
        self.table(key).rating(key, basis)
    }

    /// Resolve exact support before paying for an offline compilation.
    /// A recorded denial with no travel row is final, not a cache miss.
    /// A successful proposal still needs to be committed before use.
    pub fn prepare_on_miss(
        &self,
        key: TableKey,
        compile: impl FnOnce() -> Result<RunTimeTable, RevisionError>,
    ) -> Result<Option<TableRevision>, RevisionError> {
        if self.row(key).is_some() {
            return Ok(None);
        }
        let ordinary = TableKey {
            restriction: RestrictionProfileId::NONE,
            ..key
        };
        if self.base.row(ordinary).is_none()
            || self
                .base
                .tonnage
                .binary_search_by_key(&key, |r| r.traversal)
                .is_ok()
        {
            return Err(RevisionError::UnsupportedTraversal);
        }
        let delta = compile()?;
        if !matches!(delta.rows.as_slice(), [(actual, _)] if *actual == key) {
            return Err(RevisionError::InvalidScope);
        }
        self.prepare(&delta)
    }

    /// Supply a freshly compiled, single-key table only on a miss. Seeing
    /// exactly the same support twice does not generate a second event.
    pub fn prepare(&self, delta: &RunTimeTable) -> Result<Option<TableRevision>, RevisionError> {
        let payload = delta
            .canonical_bytes()
            .map_err(RevisionError::InvalidTable)?;
        if self.new_key(delta)?.is_none() {
            return Ok(None);
        }
        let mut bytes = TAG.to_vec();
        bytes.extend(self.head.as_bytes());
        bytes.extend(payload);
        Ok(Some(TableRevision {
            pin: Blake3::hash(&bytes),
            bytes,
        }))
    }

    /// Identical path for live application after commit and cold restore.
    /// The expected pin comes from the committed input. Do all checks
    /// before changing either a lookup or the head.
    pub fn apply_committed(&mut self, pin: Blake3, bytes: &[u8]) -> Result<(), RevisionError> {
        if Blake3::hash(bytes) != pin {
            return Err(RevisionError::WrongPin);
        }
        let (prior, payload) = bytes
            .strip_prefix(TAG)
            .and_then(|b| b.split_first_chunk::<32>())
            .ok_or(RevisionError::BadEncoding)?;
        if prior != self.head.as_bytes() {
            return Err(RevisionError::StalePredecessor);
        }
        let p = &self.base.producer;
        let table =
            load_table(payload, &p.cards, p.profile, self.store).map_err(RevisionError::Load)?;
        let key = self.new_key(&table)?.ok_or(RevisionError::Redundant)?;
        self.additions.insert(key, table);
        self.head = pin;
        Ok(())
    }

    fn new_key(&self, delta: &RunTimeTable) -> Result<Option<TableKey>, RevisionError> {
        if delta.producer != self.base.producer {
            return Err(RevisionError::DifferentProducer);
        }
        let [(key, row)] = delta.rows.as_slice() else {
            return Err(RevisionError::InvalidScope);
        };
        if key.restriction == RestrictionProfileId::NONE
            || delta.tonnage.iter().any(|r| r.traversal != *key)
        {
            return Err(RevisionError::InvalidScope);
        }
        // The ordinary wire decoder already requires every bound to
        // have a matching travel row. A denial-only rating, however,
        // can exist without travel and must also prevent replacement.
        let prior = self.table(*key);
        let start = prior.tonnage.partition_point(|r| r.traversal < *key);
        let mut ratings = prior.tonnage[start..]
            .iter()
            .take_while(|r| r.traversal == *key);
        if let Some(old) = prior.row(*key) {
            let start = prior.bounds.partition_point(|b| b.0 < *key);
            let bounds = prior.bounds[start..].iter().take_while(|b| b.0 == *key);
            if old == row && bounds.eq(&delta.bounds) && ratings.eq(&delta.tonnage) {
                return Ok(None);
            }
            return Err(RevisionError::Rewrite);
        }
        if ratings.next().is_some() {
            return Err(RevisionError::Rewrite);
        }
        // Restriction updates cannot introduce another segment, entry
        // state, equipment class or adhesion class into this world.
        let ordinary = TableKey {
            restriction: RestrictionProfileId::NONE,
            ..*key
        };
        if self.base.row(ordinary).is_none() {
            return Err(RevisionError::UnsupportedTraversal);
        }
        Ok(Some(*key))
    }
}
