//! The input here is the canonical side of BD-0325's split. No free-form
//! tag map, quarantine rows, operating attributes or parsing in this layer.
use super::Fault;
use frr_core::{Digest, crs::GeoPoint, key::SnapshotId};
use frr_net::schema::{LinkId, NativeKey, PointRef, SourceKey, SpanRef};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, num::NonZeroU64};

// Use the Open schema's checked encodings, including geometry versions.
// In particular, a deserializer cannot mint a LinkId from an integer.
macro_rules! schema_bytes {
    ($module:ident,$ty:ty) => {
        mod $module {
            use super::*;
            pub(super) fn serialize<S: serde::Serializer>(
                v: &$ty,
                s: S,
            ) -> Result<S::Ok, S::Error> {
                s.serialize_bytes(&v.canonical_bytes())
            }
            pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
                d: D,
            ) -> Result<$ty, D::Error> {
                let bytes = Vec::<u8>::deserialize(d)?;
                <$ty>::from_bytes(&bytes)
                    .map_err(|_| serde::de::Error::custom("invalid network reference"))
            }
        }
    };
}
schema_bytes!(source, SourceKey);
schema_bytes!(span, SpanRef);
schema_bytes!(point, PointRef);

/// Physical objects only. A signal conveys neither a displayed aspect
/// nor an authority to move.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Physical {
    Switch,
    Signal,
    Crossing,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Geometry {
    Node {
        position: GeoPoint,
        physical: Option<Physical>,
    },
    /// Ordered node IDs in this snapshot. A page need not contain the nodes.
    Way { nodes: Vec<NonZeroU64> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanonicalRow {
    #[serde(with = "source")]
    pub source: SourceKey,
    pub geometry: Geometry,
}

/// One page of source rows ordered by qualified native key. LIC-9
/// routing and the choice of manifest are the interpreter's responsibility.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanonicalTable {
    pub snapshot: SnapshotId,
    pub manifest: Digest,
    pub rows: Vec<CanonicalRow>,
}

impl CanonicalTable {
    pub(crate) fn validate(&self) -> Result<(), Fault> {
        let mut previous = None;
        for row in &self.rows {
            let key = &row.source;
            if key.release.source.as_str() != "SRC-OSM-001"
                || key.release.snapshot != self.snapshot
                || previous
                    .is_some_and(|p: &SourceKey| p.release != key.release || p.key >= key.key)
            {
                return Err(Fault::InvalidHoldings);
            }
            match (&key.key, &row.geometry) {
                (NativeKey::OsmNode { id: 1.., ver: 1.. }, Geometry::Node { .. }) => {}
                (NativeKey::OsmWay { id: 1.., ver: 1.. }, Geometry::Way { nodes })
                    if nodes.len() >= 2 => {}
                _ => return Err(Fault::InvalidHoldings),
            }
            previous = Some(key);
        }
        Ok(())
    }

    fn geometry(&self, key: &SourceKey) -> Option<&Geometry> {
        let i = self.rows.binary_search_by(|row| row.source.cmp(key)).ok()?;
        Some(&self.rows[i].geometry)
    }
}

/// A ShareAlike identifier. This type must never enter an Open schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct MicroTrackId(pub Digest);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MicroTrack {
    pub id: MicroTrackId,
    #[serde(with = "source")]
    pub way: SourceKey,
    #[serde(with = "span")]
    pub span: SpanRef,
}
impl MicroTrack {
    pub fn link(&self) -> LinkId {
        self.span.link().link
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turnout {
    #[serde(with = "source")]
    pub node: SourceKey,
    #[serde(with = "point")]
    pub position: PointRef,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MicroGraph {
    pub tracks: Vec<MicroTrack>,
    pub turnouts: Vec<Turnout>,
}
impl MicroGraph {
    pub(crate) fn validate(&self, table: &CanonicalTable) -> Result<(), Fault> {
        let mut ids = BTreeSet::new();
        let mut points = BTreeSet::new();
        for t in &self.tracks {
            if !ids.insert(t.id) || !matches!(table.geometry(&t.way), Some(Geometry::Way { .. })) {
                return Err(Fault::InvalidHoldings);
            }
        }
        for t in &self.turnouts {
            if !points.insert(&t.node)
                || !matches!(
                    table.geometry(&t.node),
                    Some(Geometry::Node {
                        physical: Some(Physical::Switch),
                        ..
                    })
                )
                || PointRef::from_bytes(&t.position.canonical_bytes()) != Ok(t.position)
            {
                return Err(Fault::InvalidHoldings);
            }
        }
        Ok(())
    }
}

/// A terminal scalar comparing an Open artifact to a pinned SA input.
/// Retain the denominator and both identities, without an Open read route.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QualityMetric {
    pub open_root: Digest,
    pub numerator: u64,
    pub denominator: NonZeroU64,
}
