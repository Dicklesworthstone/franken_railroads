//! The custody records (BD-0025.2; plan §11.3 snapshot block, §11.5): the immutable acquisition
//! record (`Snapshot`), its canonical manifest and `SnapshotId`, the per-parser `Interpretation`, and
//! the order-independent Merkle `TableDigest`.
//!
//! `SnapshotId` = sha256 of the canonical, versioned acquisition manifest: every `Snapshot` field except
//! `id`, including `retrieved_at`, `retrieval`, `published` and `lane`. Two retrievals of identical
//! bytes get two IDs and one blob hash (PO-SRC-4). A snapshot is never edited; a changed upstream file is
//! a new snapshot; a re-canonicalization writes a new `Interpretation`.
//!
//! BD-0087.1 adds how a reader cites what it read: `SourceRef` names the bytes by their blob hash, and
//! `SnapshotIndex` finds the snapshots that hold them.

use std::collections::BTreeMap;

use frr_core::digest::ContentHash;
use frr_core::key::{Sha256, SnapshotId};
use frr_core::lane::{LicenceLane, SrcId};
use frr_core::time::{CivilDate, UtcMillis};
use frr_store::object::BlobRef;
use serde::{Deserialize, Serialize};
use sha2::Digest as _;

use crate::types::SchemaVersion;

/// How the bytes were obtained. An automated retrieval names a generic tool client, never a
/// browser-style identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Retrieval {
    Automated {
        client: String,
        http_status: Option<u16>,
    },
    Manual {
        operator_role: String,
        attestation: ContentHash,
    },
    Archive {
        origin: String,
    },
}

/// The upstream change marker the source exposes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum UpstreamMeta {
    ArcGisEditDate(UtcMillis),
    SocrataRowsUpdatedAt(UtcMillis),
    WdsReleaseTime(UtcMillis),
    LastModified(String),
    Absent,
}

/// Whether the acquisition is complete.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum AcquisitionDisposition {
    Complete { pinned_cut: UtcMillis },
    CompleteUnpinned,
    Partial { reason: String },
    Failed { reason: String },
}

/// Where the licence evidence for this snapshot comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum LicenceEvidenceRef {
    /// The licence text was captured as its own snapshot.
    Captured(SnapshotId),
    /// This snapshot is the licence evidence (PO-SRC-8 base case).
    IsEvidence,
}

/// What the data cover (not when they were "updated"). HYPOTHESIS shape: inclusive civil dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataPeriod {
    pub from: CivilDate,
    pub to: CivilDate,
}

/// Every `Snapshot` field except `id`: what `SnapshotId` is computed over.
/// Readers deserialize the manifest and reseal it with [`Snapshot::seal`].
/// The transport encoding never supplies a trusted snapshot identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcquisitionManifest {
    pub source: SrcId,
    pub entry_version: u32,
    pub schema: SchemaVersion,
    /// Custody event only; Gauge owns the claim's durable record stamp (§6.3).
    pub retrieved_at: UtcMillis,
    pub retrieval: Retrieval,
    pub raw: Vec<BlobRef>,
    pub upstream: UpstreamMeta,
    /// The publication clock.
    pub published: Option<CivilDate>,
    pub data_period: DataPeriod,
    pub licence_evidence: LicenceEvidenceRef,
    pub lane: LicenceLane,
    pub acquisition: AcquisitionDisposition,
}

/// The canonical manifest encoding's schema tag (versioned; HYPOTHESIS name).
pub const MANIFEST_SCHEMA: &str = "frr.src.acquisition-manifest/1";

/// The length-prefixed canonical encoder behind every `frr-src` record identity.
pub(crate) struct Enc(pub(crate) Vec<u8>);

impl Enc {
    pub(crate) fn bytes(&mut self, b: &[u8]) {
        self.0.extend_from_slice(&(b.len() as u64).to_be_bytes());
        self.0.extend_from_slice(b);
    }
    pub(crate) fn str(&mut self, s: &str) {
        self.bytes(s.as_bytes());
    }
    pub(crate) fn tag(&mut self, t: u8) {
        self.0.push(t);
    }
    pub(crate) fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_be_bytes());
    }
    pub(crate) fn i64(&mut self, v: i64) {
        self.0.extend_from_slice(&v.to_be_bytes());
    }
    pub(crate) fn date(&mut self, d: CivilDate) {
        self.i64(i64::from(d.year()));
        self.tag(d.month());
        self.tag(d.day());
    }
    /// A count, then each item: a sequence never runs into the field after it.
    pub(crate) fn seq<I: ExactSizeIterator>(
        &mut self,
        items: I,
        mut f: impl FnMut(&mut Self, I::Item),
    ) {
        self.u64(items.len() as u64);
        for x in items {
            f(self, x);
        }
    }
    pub(crate) fn opt<T>(&mut self, v: Option<T>, f: impl FnOnce(&mut Self, T)) {
        match v {
            None => self.tag(0),
            Some(x) => {
                self.tag(1);
                f(self, x);
            }
        }
    }
}

impl AcquisitionManifest {
    /// The canonical bytes: schema tag, then every field in declaration order, length-prefixed.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut e = Enc(Vec::new());
        e.str(MANIFEST_SCHEMA);
        e.str(self.source.as_str());
        e.u64(u64::from(self.entry_version));
        e.str(self.schema.source.as_str());
        e.u64(u64::from(self.schema.major));
        e.u64(u64::from(self.schema.minor));
        e.i64(self.retrieved_at.get());
        match &self.retrieval {
            Retrieval::Automated {
                client,
                http_status,
            } => {
                e.tag(0);
                e.str(client);
                e.opt(*http_status, |e, s| e.u64(u64::from(s)));
            }
            Retrieval::Manual {
                operator_role,
                attestation,
            } => {
                e.tag(1);
                e.str(operator_role);
                e.bytes(attestation.as_bytes());
            }
            Retrieval::Archive { origin } => {
                e.tag(2);
                e.str(origin);
            }
        }
        e.u64(self.raw.len() as u64);
        for b in &self.raw {
            e.bytes(b.content_hash().as_bytes());
        }
        match &self.upstream {
            UpstreamMeta::ArcGisEditDate(t) => {
                e.tag(0);
                e.i64(t.get());
            }
            UpstreamMeta::SocrataRowsUpdatedAt(t) => {
                e.tag(1);
                e.i64(t.get());
            }
            UpstreamMeta::WdsReleaseTime(t) => {
                e.tag(2);
                e.i64(t.get());
            }
            UpstreamMeta::LastModified(s) => {
                e.tag(3);
                e.str(s);
            }
            UpstreamMeta::Absent => e.tag(4),
        }
        e.opt(self.published, Enc::date);
        e.date(self.data_period.from);
        e.date(self.data_period.to);
        match self.licence_evidence {
            LicenceEvidenceRef::Captured(s) => {
                e.tag(0);
                e.bytes(&s.0.0);
            }
            LicenceEvidenceRef::IsEvidence => e.tag(1),
        }
        e.tag(match self.lane {
            LicenceLane::Open => 0,
            LicenceLane::ShareAlike => 1,
            LicenceLane::Private => 2,
        });
        match &self.acquisition {
            AcquisitionDisposition::Complete { pinned_cut } => {
                e.tag(0);
                e.i64(pinned_cut.get());
            }
            AcquisitionDisposition::CompleteUnpinned => e.tag(1),
            AcquisitionDisposition::Partial { reason } => {
                e.tag(2);
                e.str(reason);
            }
            AcquisitionDisposition::Failed { reason } => {
                e.tag(3);
                e.str(reason);
            }
        }
        e.0
    }
}

/// `SnapshotId` = sha256 over the canonical manifest (a free function: an inherent
/// `SnapshotId::compute` cannot live outside `frr-core`; name HYPOTHESIS).
pub fn snapshot_id(manifest: &AcquisitionManifest) -> SnapshotId {
    let digest: [u8; 32] = sha2::Sha256::digest(manifest.canonical_bytes()).into();
    SnapshotId(Sha256(digest))
}

/// The immutable acquisition (custody) record. Fields are private: a snapshot is sealed once and
/// never edited.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    id: SnapshotId,
    manifest: AcquisitionManifest,
}

impl Snapshot {
    /// Seal a manifest: its id is computed, never supplied.
    pub fn seal(manifest: AcquisitionManifest) -> Self {
        Self {
            id: snapshot_id(&manifest),
            manifest,
        }
    }

    pub const fn id(&self) -> SnapshotId {
        self.id
    }

    pub const fn manifest(&self) -> &AcquisitionManifest {
        &self.manifest
    }

    /// The stored id still matches the manifest (a sealed snapshot is never edited).
    pub fn verify(&self) -> bool {
        snapshot_id(&self.manifest) == self.id
    }
}

/// Where a fact was read: the address it was retrieved from, the day, and the BLAKE3 hash of the bytes,
/// which is a blob address in a snapshot manifest (§11 owns the name; §26.3 gives its fields).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRef {
    pub url: String,
    pub retrieved: CivilDate,
    pub digest: ContentHash,
}

/// The snapshots a reader may cite, by the hash of each raw blob. One blob can sit in several snapshots,
/// because two retrievals of the same bytes are two snapshots (PO-SRC-4). A failed acquisition is left
/// out: what it brought back is not a source.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SnapshotIndex {
    blobs: BTreeMap<ContentHash, Vec<SnapshotId>>,
}

impl SnapshotIndex {
    pub fn from_snapshots<'a>(snapshots: impl IntoIterator<Item = &'a Snapshot>) -> Self {
        let mut blobs: BTreeMap<ContentHash, Vec<SnapshotId>> = BTreeMap::new();
        for snapshot in snapshots {
            if let AcquisitionDisposition::Failed { .. } = snapshot.manifest.acquisition {
                continue;
            }
            for blob in &snapshot.manifest.raw {
                let holders = blobs.entry(blob.content_hash()).or_default();
                if !holders.contains(&snapshot.id) {
                    holders.push(snapshot.id);
                }
            }
        }
        for holders in blobs.values_mut() {
            holders.sort_unstable();
        }
        Self { blobs }
    }

    /// The snapshots holding these bytes, in id order. Empty when none does.
    pub fn snapshots_of(&self, digest: &ContentHash) -> &[SnapshotId] {
        self.blobs.get(digest).map_or(&[], Vec::as_slice)
    }

    /// How many distinct blobs the index holds.
    pub fn len(&self) -> usize {
        self.blobs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.blobs.is_empty()
    }
}

/// A row of a canonical table: its natural key and the hash of its canonical bytes.
pub trait CanonicalRow {
    fn key(&self) -> Vec<u8>;
    fn row_hash(&self) -> ContentHash;
}

/// Merkle root over the rows sorted by `(key, row_hash)`: row order never changes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableDigest(pub ContentHash);

fn node(a: &ContentHash, b: &ContentHash) -> ContentHash {
    let mut buf = Vec::with_capacity(65);
    buf.push(0x01);
    buf.extend_from_slice(a.as_bytes());
    buf.extend_from_slice(b.as_bytes());
    ContentHash::hash(&buf)
}

/// The table digest of `(key, row_hash)` pairs in any order.
pub fn table_digest(rows: &[(Vec<u8>, ContentHash)]) -> TableDigest {
    let mut sorted: Vec<&(Vec<u8>, ContentHash)> = rows.iter().collect();
    sorted.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.as_bytes().cmp(b.1.as_bytes()))
    });
    let mut level: Vec<ContentHash> = sorted
        .iter()
        .map(|(k, h)| {
            let mut leaf = Vec::with_capacity(k.len() + 41);
            leaf.push(0x00);
            leaf.extend_from_slice(&(k.len() as u64).to_be_bytes());
            leaf.extend_from_slice(k);
            leaf.extend_from_slice(h.as_bytes());
            ContentHash::hash(&leaf)
        })
        .collect();
    if level.is_empty() {
        return TableDigest(ContentHash::hash(b"frr.src.table-digest/empty"));
    }
    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|c| {
                if c.len() == 2 {
                    node(&c[0], &c[1])
                } else {
                    c[0]
                }
            })
            .collect();
    }
    TableDigest(level[0])
}

/// A canonical table and its digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalTable<R> {
    pub rows: Vec<R>,
    pub digest: TableDigest,
}

impl<R: CanonicalRow> CanonicalTable<R> {
    pub fn new(rows: Vec<R>) -> Self {
        Self {
            digest: Self::digest_of(&rows),
            rows,
        }
    }

    fn digest_of(rows: &[R]) -> TableDigest {
        let pairs: Vec<_> = rows.iter().map(|r| (r.key(), r.row_hash())).collect();
        table_digest(&pairs)
    }

    /// Check the binding again at an adapter boundary. Both fields are public.
    pub fn verify(&self) -> bool {
        self.digest == Self::digest_of(&self.rows)
    }
}

/// A parser version (content hash of its code).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ParserVersion(pub ContentHash);

/// One parser reading of one snapshot; a new parser or schema is a new record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interpretation {
    pub snapshot: SnapshotId,
    pub parser: ParserVersion,
    pub schema: SchemaVersion,
    pub canonical: TableDigest,
}

/// Its identity: a digest over its four fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InterpretationId(pub ContentHash);

impl Interpretation {
    pub fn id(&self) -> InterpretationId {
        let mut e = Enc(Vec::new());
        e.str("frr.src.interpretation/1");
        e.bytes(&self.snapshot.0.0);
        e.bytes(self.parser.0.as_bytes());
        e.str(self.schema.source.as_str());
        e.u64(u64::from(self.schema.major));
        e.u64(u64::from(self.schema.minor));
        e.bytes(self.canonical.0.as_bytes());
        InterpretationId(ContentHash::hash(&e.0))
    }
}
