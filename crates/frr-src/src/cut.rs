//! Objects behind Gauge's opaque Waybill references (BD-0025.2; plan §11.3 evidence-cut block, §6.3):
//! the frozen MF-2 visibility relation an evidence cut resolves, availability witnesses, and series
//! segments.

use std::collections::BTreeMap;

use frr_core::digest::ContentHash;
use frr_core::ids::PrincipalRef;
use frr_core::key::SnapshotId;
use frr_core::lane::SrcId;
use frr_core::time::{CivilDate, CivilInstant, DeliveryCursor, UtcMillis};
use serde::{Deserialize, Serialize};

/// When each admission became visible to a principal: a delivery cursor, or dated visibility.
/// `InformationCut::Actor.delivery` is present exactly for `Cursor`, and absent for `Dated` in a
/// non-simulation cut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VisibilityBasis {
    Cursor(DeliveryCursor),
    /// (admission digest, the instant it became visible).
    Dated(Vec<(ContentHash, CivilInstant)>),
}

/// Why a cut cannot use a basis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CutBasisError {
    /// A `Dated` basis in a simulation cut (simulated deliveries need a cursor).
    DatedInSimulation,
}

/// The delivery an actor cut carries for this basis: the cursor for `Cursor`, none for `Dated`.
pub fn actor_delivery(
    basis: &VisibilityBasis,
    simulation: bool,
) -> Result<Option<DeliveryCursor>, CutBasisError> {
    match basis {
        VisibilityBasis::Cursor(c) => Ok(Some(*c)),
        VisibilityBasis::Dated(_) if simulation => Err(CutBasisError::DatedInSimulation),
        VisibilityBasis::Dated(_) => Ok(None),
    }
}

/// The frozen MF-2 relation an evidence cut resolves. A new relation supersedes; it never rewrites.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibilityRelation {
    pub principal: PrincipalRef,
    pub basis: VisibilityBasis,
    /// Scoped grants and their withdrawals (grant digests), so a withdrawn principal is refused on
    /// warm hits.
    pub grants: Vec<ContentHash>,
    pub supersedes: Option<ContentHash>,
}

impl VisibilityRelation {
    /// Content hash over the relation's canonical bytes.
    pub fn content_hash(&self) -> ContentHash {
        let mut b = Vec::new();
        b.extend_from_slice(b"frr.src.visibility-relation/1");
        b.extend_from_slice(&self.principal.to_bytes());
        match &self.basis {
            VisibilityBasis::Cursor(c) => {
                b.push(0);
                b.extend_from_slice(&c.to_bytes());
            }
            VisibilityBasis::Dated(rows) => {
                b.push(1);
                b.extend_from_slice(&(rows.len() as u64).to_be_bytes());
                for (adm, at) in rows {
                    b.extend_from_slice(adm.as_bytes());
                    // The instant's canonical serialization (its fields are private).
                    b.extend_from_slice(toml::to_string(at).unwrap_or_default().as_bytes());
                }
            }
        }
        b.extend_from_slice(&(self.grants.len() as u64).to_be_bytes());
        for g in &self.grants {
            b.extend_from_slice(g.as_bytes());
        }
        match self.supersedes {
            Some(h) => {
                b.push(1);
                b.extend_from_slice(h.as_bytes());
            }
            None => b.push(0),
        }
        ContentHash::hash(&b)
    }
}

/// Why a relation cannot be recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelationError {
    /// The principal already has a relation and this one does not supersede the current head
    /// (an in-place rewrite, PO-SRC-10).
    RewriteRefused { current: ContentHash },
    /// It names a superseded relation that is not the principal's current head.
    StaleSupersedes,
}

/// The append-only relation log: every relation stays readable; a principal's head moves only by an
/// explicit `supersedes` of the current head.
#[derive(Debug, Clone, Default)]
pub struct RelationLog {
    all: BTreeMap<ContentHash, VisibilityRelation>,
    head: BTreeMap<PrincipalRef, ContentHash>,
}

impl RelationLog {
    pub fn record(&mut self, r: VisibilityRelation) -> Result<ContentHash, RelationError> {
        let h = r.content_hash();
        match (self.head.get(&r.principal), r.supersedes) {
            (Some(cur), None) => return Err(RelationError::RewriteRefused { current: *cur }),
            (Some(cur), Some(s)) if s != *cur => return Err(RelationError::StaleSupersedes),
            (None, Some(_)) => return Err(RelationError::StaleSupersedes),
            _ => {}
        }
        self.head.insert(r.principal, h);
        self.all.insert(h, r);
        Ok(h)
    }

    pub fn head(&self, p: &PrincipalRef) -> Option<&VisibilityRelation> {
        self.head.get(p).and_then(|h| self.all.get(h))
    }

    pub fn get(&self, h: &ContentHash) -> Option<&VisibilityRelation> {
        self.all.get(h)
    }
}

/// Who a witness is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Audience {
    Public,
    Scoped(PrincipalRef),
}

/// Evidence that an exact vintage was available by a cutoff. A catalog timestamp, a reference period
/// or a later restatement is never evidence: there is no variant for them, so they do not deserialize.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum AvailabilityEvidence {
    OwnRetrieval {
        retrieved_at: UtcMillis,
    },
    ArchiveCapture {
        origin: String,
        captured_at: UtcMillis,
    },
    PublisherRelease {
        stamp: UtcMillis,
    },
}

/// Proof that an exact vintage was available by a cutoff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AvailabilityWitness {
    pub snapshot: SnapshotId,
    pub audience: Audience,
    pub available_by: CivilInstant,
    pub evidence: AvailabilityEvidence,
}

/// A content-addressed reporting-population recipe (perimeter, eligible movements, events,
/// exclusions, numerator and denominator, reporting calendar).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportingPopulationRecipe(pub ContentHash);

/// One definition segment of a registered series (D2 §10.2); a definition change starts a new segment,
/// and continuity needs its own receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeriesSegment {
    pub source: SrcId,
    pub series: String,
    pub recipe: ReportingPopulationRecipe,
    pub valid: (CivilDate, Option<CivilDate>),
    pub predecessor: Option<ContentHash>,
    pub continuity: Option<ContentHash>,
}
