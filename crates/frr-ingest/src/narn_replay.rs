//! Original SRC-NA-001 features for BD-0036 release replay. The registered
//! parser validates the capture but intentionally normalizes decimals and
//! collapses nullable owner slots. Serializing its rows would lose information.
//! Read the same immutable blobs in the same snapshot scope to recover each
//! complete feature token, including geometry and attributes, verbatim.

use std::collections::BTreeMap;

use frr_core::ContentHash;
use frr_src::{LicenceLane, custody::AcquisitionManifest};
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::{
    CanonicalTable, CommittedSnapshots, ParseRefusal, Parser, SnapshotId, TableDigest,
    narn::{NarnArc, NarnLinesParser, NarnNode, NarnNodesParser},
    refusal,
};

#[derive(Deserialize)]
struct Page {
    features: Vec<Box<RawValue>>,
}

#[derive(Deserialize)]
struct Feature {
    attributes: Identity,
}

#[derive(Deserialize)]
struct Identity {
    #[serde(rename = "FRAARCID")]
    arc: i64,
    #[serde(rename = "OBJECTID")]
    object: i64,
}

/// A checked Open capture, never an admission. No caller can pair replacement
/// bytes with a previously issued snapshot or interpretation digest.
pub struct NarnMirror {
    snapshot: SnapshotId,
    manifest: AcquisitionManifest,
    table: TableDigest,
    features: Vec<(i64, Box<RawValue>)>,
    digest: ContentHash,
}

/// The admitted A1 loader needs typed tables. Keep each parser on the
/// snapshot's own read port, without exporting that port or any blob.
pub fn committed_lines(
    store: &CommittedSnapshots,
    id: SnapshotId,
) -> Result<CanonicalTable<NarnArc>, ParseRefusal> {
    store.read(id, |snapshot, blobs| {
        if snapshot.manifest().lane != LicenceLane::Open {
            return Err(refusal(None, "expected Open NARN lines"));
        }
        NarnLinesParser.parse(snapshot, blobs)
    })
}

pub fn committed_nodes(
    store: &CommittedSnapshots,
    id: SnapshotId,
) -> Result<CanonicalTable<NarnNode>, ParseRefusal> {
    store.read(id, |snapshot, blobs| {
        if snapshot.manifest().lane != LicenceLane::Open {
            return Err(refusal(None, "expected Open NARN nodes"));
        }
        NarnNodesParser.parse(snapshot, blobs)
    })
}

impl NarnMirror {
    pub fn read(store: &CommittedSnapshots, id: SnapshotId) -> Result<Self, ParseRefusal> {
        Self::read_retaining(store, id, drop).map(|(mirror, ())| mirror)
    }

    /// Read canonical rows and their exact feature mirror in one parse.
    /// A record-only consumer can use [`committed_lines`] instead.
    pub fn read_with_table(
        store: &CommittedSnapshots,
        id: SnapshotId,
    ) -> Result<(Self, CanonicalTable<NarnArc>), ParseRefusal> {
        Self::read_retaining(store, id, std::convert::identity)
    }

    // Mirror-only consumers can release the canonical rows before
    // allocating the raw feature objects for the full release.
    fn read_retaining<T>(
        store: &CommittedSnapshots,
        id: SnapshotId,
        retain: impl FnOnce(CanonicalTable<NarnArc>) -> T,
    ) -> Result<(Self, T), ParseRefusal> {
        store.read(id, |snapshot, blobs| {
            let manifest = snapshot.manifest();
            if manifest.lane != LicenceLane::Open {
                return Err(refusal(None, "expected Open NARN lines"));
            }
            let table = NarnLinesParser.parse(snapshot, blobs)?;
            let mut remaining: BTreeMap<_, _> = table
                .rows
                .iter()
                .map(|row| (row.arc, row.object_id))
                .collect();
            let count = table.rows.len();
            let digest = table.digest;
            let table = retain(table);
            let mut features = Vec::with_capacity(count);
            let mut root = b"frr.narn.line_features.v1\0".to_vec();
            root.extend_from_slice(&(count as u64).to_be_bytes());
            // The first two blobs are the layer schema and the OBJECTID list.
            // The parser has already checked both, the pages and every hash.
            for reference in manifest.raw.iter().skip(2) {
                let page = blobs
                    .read(reference)
                    .ok_or_else(|| refusal(None, "capture page unavailable"))?;
                let page: Page = serde_json::from_slice(&page)
                    .map_err(|_| refusal(None, "expected an ArcGIS feature page"))?;
                for raw in page.features {
                    let row = u64::try_from(features.len() + 1).ok();
                    let feature: Feature = serde_json::from_str(raw.get())
                        .map_err(|_| refusal(row, "invalid FRAARCID or OBJECTID"))?;
                    let Identity { arc, object } = feature.attributes;
                    if remaining.remove(&arc) != Some(object) {
                        return Err(refusal(
                            row,
                            "feature identity differs from registered rows",
                        ));
                    }
                    root.extend_from_slice(&arc.to_be_bytes());
                    root.extend_from_slice(ContentHash::hash(raw.get().as_bytes()).as_bytes());
                    features.push((arc, raw));
                }
            }
            if !remaining.is_empty() || features.len() != count {
                return Err(refusal(None, "incomplete replay of NARN line features"));
            }
            Ok((
                Self {
                    snapshot: id,
                    manifest: manifest.clone(),
                    table: digest,
                    features,
                    digest: ContentHash::hash(&root),
                },
                table,
            ))
        })
    }

    pub fn snapshot(&self) -> SnapshotId {
        self.snapshot
    }

    pub fn manifest(&self) -> &AcquisitionManifest {
        &self.manifest
    }

    pub fn table(&self) -> TableDigest {
        self.table
    }

    /// Digest of the ordered (FRAARCID, original feature hash) pairs.
    pub fn digest(&self) -> ContentHash {
        self.digest
    }

    /// One JSON object per arc, in manifest page order and then capture order.
    /// Array punctuation and page envelopes belong to the snapshot, not the arc.
    pub fn features(&self) -> impl ExactSizeIterator<Item = (i64, &[u8])> {
        self.features
            .iter()
            .map(|(arc, raw)| (*arc, raw.get().as_bytes()))
    }
}
