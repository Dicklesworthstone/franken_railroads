//! Quantized, content-addressed T2a tables (§15.13).

pub mod key;
pub use key::*;

mod quantize;
mod wire;

use crate::tpc::RawRun;
use frr_core::{Blake3, quantity::Determinism, refusal::RefusalCode, time::Tick};
use frr_net_schema::{ProfileDigest, RailProfile};
use std::{collections::BTreeMap, fmt};

pub use quantize::{duration_with_error, expected_time, stopping_distance_mm};

pub const QUANTUM_MS: u32 = 1000;
pub type CardDigest = Blake3;
/// A lookup under a claimed identity. Always verify the retrieved bytes.
pub type CardStore = BTreeMap<CardDigest, Vec<u8>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MicroVariant {
    T2aPointMass,
    T2bLumpedMass,
}

/// T2a admission provides no pressure history or recharge assurance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PneumaticSupport {
    SimpleOnly,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProducerManifest {
    pub variant: MicroVariant,
    pub code_rev: Blake3,
    /// Role order: Davis, TE/DB, canonical rail profile.
    pub cards: Vec<CardDigest>,
    pub profile: ProfileDigest,
    pub pneumatic: PneumaticSupport,
    pub d_class: Determinism,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExpectedDurationMs(pub Tick);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunTimeRow {
    pub expected_run: ExpectedDurationMs,
    pub wheel_j: i64,
    pub fuel_ml: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnforcedTimingBound {
    MinSeparation {
        from: MovementMilestone,
        to: MovementMilestone,
        min_ms: Tick,
    },
    MaxDuration {
        from: MovementMilestone,
        to: MovementMilestone,
        max_ms: Tick,
    },
}

impl EnforcedTimingBound {
    /// Evaluate only at the specified observed origin. This predicts the
    /// conservative end time. Releasing a claim still needs the actual event.
    pub fn from_event(
        self,
        origin: MovementMilestone,
        at: Tick,
    ) -> Option<(MovementMilestone, Tick)> {
        let (from, to, elapsed) = self.parts();
        if from != origin {
            return None;
        }
        Some((to, Tick::new(at.get().checked_add(elapsed.get())?)))
    }

    fn parts(self) -> (MovementMilestone, MovementMilestone, Tick) {
        match self {
            Self::MinSeparation { from, to, min_ms } => (from, to, min_ms),
            Self::MaxDuration { from, to, max_ms } => (from, to, max_ms),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunTimeTable {
    pub quantum_ms: u32,
    pub rows: Vec<(TableKey, RunTimeRow)>,
    pub bounds: Vec<(TableKey, BoundUse, EnforcedTimingBound)>,
    pub tonnage: Vec<TonnageRatingRow>,
    pub producer: ProducerManifest,
    pub digest: Blake3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableError {
    InvalidNumber,
    Overflow,
    UnsupportedProducer,
    InvalidManifest,
    InvalidRow,
    InvalidBound,
    InvalidRating,
    NonCanonical,
    BadEncoding,
    DigestMismatch,
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "T2a table: {self:?}")
    }
}
impl std::error::Error for TableError {}

impl RunTimeTable {
    /// Quantize once, before the immutable table enters replay.
    pub fn compile(
        producer: ProducerManifest,
        runs: &[RawRun],
        tonnage: Vec<TonnageRatingRow>,
    ) -> Result<Self, TableError> {
        let mut rows = Vec::with_capacity(runs.len());
        let mut bounds = Vec::new();
        for run in runs {
            rows.push((run.key, quantize::row(run)?));
            for bound in &run.bounds {
                bounds.push((run.key, bound.use_, quantize::bound(*bound)?));
            }
        }
        Self::from_parts(producer, rows, bounds, tonnage)
    }

    pub fn from_parts(
        producer: ProducerManifest,
        mut rows: Vec<(TableKey, RunTimeRow)>,
        mut bounds: Vec<(TableKey, BoundUse, EnforcedTimingBound)>,
        mut tonnage: Vec<TonnageRatingRow>,
    ) -> Result<Self, TableError> {
        rows.sort_unstable_by_key(|r| r.0);
        bounds.sort_unstable_by_key(|b| (b.0, b.1));
        tonnage.sort_unstable_by_key(|t| (t.traversal, t.basis));
        let mut table = Self {
            quantum_ms: QUANTUM_MS,
            rows,
            bounds,
            tonnage,
            producer,
            digest: Blake3::from_bytes([0; 32]),
        };
        table.digest = Blake3::hash(&wire::encode(&table)?);
        Ok(table)
    }

    /// The filename digest hashes every byte. The digest is external to
    /// its own preimage. Refuse to emit stale public fields under that pin.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, TableError> {
        let bytes = wire::encode(self)?;
        if Blake3::hash(&bytes) != self.digest {
            return Err(TableError::DigestMismatch);
        }
        Ok(bytes)
    }

    /// Exact precompiled support only. A miss never clears a restriction,
    /// substitutes another adhesion bin or invokes the D2 integrator.
    pub fn row(&self, key: TableKey) -> Option<&RunTimeRow> {
        let i = self.rows.binary_search_by_key(&key, |r| r.0).ok()?;
        Some(&self.rows[i].1)
    }

    pub fn bound(&self, key: TableKey, use_: BoundUse) -> Option<EnforcedTimingBound> {
        let i = self
            .bounds
            .binary_search_by_key(&(key, use_), |r| (r.0, r.1))
            .ok()?;
        Some(self.bounds[i].2)
    }

    pub fn rating(&self, key: TableKey, basis: Blake3) -> Option<&TonnageRatingRow> {
        let i = self
            .tonnage
            .binary_search_by_key(&(key, basis), |r| (r.traversal, r.basis))
            .ok()?;
        self.tonnage.get(i)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableLoadRefusal {
    CardDigestMismatch {
        card: CardDigest,
    },
    ManifestNotWorldCards {
        manifest: Vec<CardDigest>,
        world: Vec<CardDigest>,
    },
    TableIntegrity(TableError),
}

impl TableLoadRefusal {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::CardDigestMismatch { .. } | Self::TableIntegrity(_) => RefusalCode::RC_525,
            Self::ManifestNotWorldCards { .. } => {
                RefusalCode::from_registered(540).expect("BD-0014 registers CardBindingMismatch")
            }
        }
    }
}

impl fmt::Display for TableLoadRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {self:?}", self.code())
    }
}
impl std::error::Error for TableLoadRefusal {}

/// Inspect and bind a canonical artifact. For a world with a committed
/// table identity use [`load_pinned_table`] to verify that identity as well.
pub fn load_table(
    bytes: &[u8],
    world_cards: &[CardDigest],
    world_profile: ProfileDigest,
    card_store: &CardStore,
) -> Result<RunTimeTable, TableLoadRefusal> {
    let table = wire::decode(bytes).map_err(TableLoadRefusal::TableIntegrity)?;
    let producer = &table.producer;
    for (index, &card) in producer.cards.iter().enumerate() {
        let valid = card_store.get(&card).is_some_and(|stored| {
            if index == 2 {
                // The schema hashes the domain tag plus the canonical
                // record. A raw hash of profile TOML is a different ID.
                let mut preimage = ProfileDigest::DOMAIN_TAG.to_vec();
                preimage.extend(stored);
                Blake3::hash(&preimage) == card
                    && RailProfile::from_bytes(stored).is_ok_and(|p| {
                        p.canonical_bytes() == *stored && p.profile_digest() == producer.profile
                    })
            } else {
                Blake3::hash(stored) == card
            }
        });
        if !valid {
            return Err(TableLoadRefusal::CardDigestMismatch { card });
        }
    }
    if producer.cards != world_cards || producer.profile != world_profile {
        return Err(TableLoadRefusal::ManifestNotWorldCards {
            manifest: producer.cards.clone(),
            world: world_cards.to_vec(),
        });
    }
    Ok(table)
}

pub fn load_pinned_table(
    bytes: &[u8],
    pin: Blake3,
    world_cards: &[CardDigest],
    world_profile: ProfileDigest,
    card_store: &CardStore,
) -> Result<RunTimeTable, TableLoadRefusal> {
    if Blake3::hash(bytes) != pin {
        return Err(TableLoadRefusal::TableIntegrity(TableError::DigestMismatch));
    }
    load_table(bytes, world_cards, world_profile, card_store)
}
