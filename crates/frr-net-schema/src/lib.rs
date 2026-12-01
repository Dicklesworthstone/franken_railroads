//! Parser-free network topology used by Test Track and Roadbed (BD-0327).
//! A graph records physical incidence. Operating rights, legal turns and
//! historical availability require separate evidence before a train can route.
mod graph;
mod identity;
pub mod rights;
mod span;
mod wire;

use frr_core::{ContentHash, key::SnapshotId};

pub use graph::{Graph, Level};
pub use identity::{AnchorId, LinkBirthKey, LinkId, LinkIdRegistry};
pub use span::{
    GeometryVersionId, LinkShape, LinkVersionRef, Measure, Orientation, SidingKey, SpanRef,
    SpanSet, SpanSetBasis, TrackKey, TrackSlot,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaError {
    InvalidInterval,
    InvalidMeasure,
    DuplicateAnchor(AnchorId),
    DuplicateLink(LinkId),
    MissingAnchor(AnchorId),
    MissingLink(LinkId),
    InconsistentGeometry(LinkId),
    OverlappingSpans(LinkId),
    IdentityCollision(LinkId),
    InvalidEncoding,
}

impl std::fmt::Display for SchemaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "network schema error: {self:?}")
    }
}
impl std::error::Error for SchemaError {}

/// The generator's grammar and parameter card are independent replay inputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TopologyLineage {
    RealAdjacency {
        snapshots: Vec<SnapshotId>,
    },
    Generated {
        grammar: ContentHash,
        parameters: ContentHash,
    },
    ProjectedMeso {
        meso_receipt: ContentHash,
    },
}

impl TopologyLineage {
    const TAG: &'static [u8] = b"frr.net.lineage.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        match self {
            Self::RealAdjacency { snapshots } => {
                out.push(0);
                // The source closure is a set. Multiple uses of one snapshot
                // cannot change the lineage of a projection.
                let snapshots: std::collections::BTreeSet<_> = snapshots.iter().collect();
                wire::count(&mut out, snapshots.len());
                for snapshot in snapshots {
                    out.extend_from_slice(&snapshot.0.to_bytes());
                }
            }
            Self::Generated {
                grammar,
                parameters,
            } => {
                out.push(1);
                out.extend_from_slice(grammar.as_bytes());
                out.extend_from_slice(parameters.as_bytes());
            }
            Self::ProjectedMeso { meso_receipt } => {
                out.push(2);
                out.extend_from_slice(meso_receipt.as_bytes());
            }
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = wire::Reader::new(bytes, Self::TAG)?;
        let result = match r.byte()? {
            0 => {
                let n = r.count(32)?;
                let mut snapshots = Vec::with_capacity(n);
                for _ in 0..n {
                    let snapshot = SnapshotId(frr_core::key::Sha256(r.array()?));
                    if snapshots.last().is_some_and(|prev| *prev >= snapshot) {
                        return Err(SchemaError::InvalidEncoding);
                    }
                    snapshots.push(snapshot);
                }
                Self::RealAdjacency { snapshots }
            }
            1 => Self::Generated {
                grammar: r.digest()?,
                parameters: r.digest()?,
            },
            2 => Self::ProjectedMeso {
                meso_receipt: r.digest()?,
            },
            _ => return Err(SchemaError::InvalidEncoding),
        };
        r.finish()?;
        Ok(result)
    }

    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}
