use std::collections::{BTreeMap, btree_map::Entry};

use frr_claim::LayerObjectVersionRef;
use frr_core::{
    ContentHash,
    key::{PartyId, SnapshotId},
    lane::{LicenceLane, PrivateScope, SrcId},
    quantity::Mm,
    time::{CivilDate, UtcMillis},
};

use crate::{
    LrsId, SchemaError,
    rights::{FacilityId, RightId},
    wire::{self, Reader},
};

/// Internal, scenario or twin-minted identity. No external ID contract (`DR-1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnchorId(u128);

impl AnchorId {
    /// DR-1 is a type invariant for node and cut anchors, including IDs
    /// recovered from the 16-byte wire form. Publication would require a
    /// new reviewed representation carrying an ADR and effective version.
    pub const fn contract(self) -> IdContract {
        IdContract::InternalOnly
    }

    pub const fn new(value: u128) -> Self {
        Self(value)
    }
    pub const fn get(self) -> u128 {
        self.0
    }
    pub const fn to_bytes(self) -> [u8; 16] {
        self.0.to_be_bytes()
    }
    pub fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(u128::from_be_bytes(bytes))
    }
}

/// Internal carrier identity. A geometry revision keeps this ID (`CF-01`).
/// Cannot be constructed from geometry (`Polyline`): minted once from a birth key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LinkId(u128);

impl LinkId {
    pub const fn to_bytes(self) -> [u8; 16] {
        self.0.to_be_bytes()
    }
    pub const fn get(self) -> u128 {
        self.0
    }
    pub(crate) fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(u128::from_be_bytes(bytes))
    }
}

/// Signed offset or difference between two nonnegative `Mm` measures, computed
/// only via checked arithmetic so negative lengths never enter `Mm(u64)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignedMmOffset(i64);

impl SignedMmOffset {
    pub const fn new(mm: i64) -> Self {
        Self(mm)
    }

    pub const fn get(self) -> i64 {
        self.0
    }
}

/// Compute `lhs - rhs` as a [`SignedMmOffset`] in checked arithmetic.
pub fn checked_mm_diff(lhs: Mm, rhs: Mm) -> Option<SignedMmOffset> {
    let diff = i128::from(lhs.get()) - i128::from(rhs.get());
    i64::try_from(diff).ok().map(SignedMmOffset)
}

/// ADR identifier referencing a published identity freeze decision (`DR-1`).
///
/// An arbitrary string is no authority to publish.
/// ```compile_fail,E0624
/// use frr_net_schema::AdrId;
/// let _ = AdrId::new("ADR-0042");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AdrId(String);

impl AdrId {
    fn new(id: impl Into<String>) -> Result<Self, SchemaError> {
        let s = id.into();
        if s.trim().is_empty() {
            return Err(SchemaError::InvalidEncoding);
        }
        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_str(out, &self.0);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Self::new(r.string()?)
    }
}

/// Committed Roadbed ledger version (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TwinVersion {
    pub seq: u64,
    pub root: ContentHash,
}

impl TwinVersion {
    const TAG: &'static [u8] = b"frr.net.twin_version.v1\0";

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_u64(out, self.seq);
        out.extend_from_slice(self.root.as_bytes());
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            seq: r.u64()?,
            root: r.digest()?,
        })
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        self.write(&mut out);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let val = Self::read(&mut r)?;
        r.finish()?;
        Ok(val)
    }
}

/// Identity publication contract (`DR-1` / H-012).
///
/// BD-0036 case 16. Even a reader of a future published ADR cannot
/// substitute another twin version at construction time.
/// ```compile_fail,E0639
/// use frr_net_schema::{AdrId, IdContract, TwinVersion};
/// fn publish(adr: AdrId, since: TwinVersion) -> IdContract {
///     IdContract::Published { adr, since }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IdContract {
    InternalOnly,
    #[non_exhaustive]
    Published {
        adr: AdrId,
        since: TwinVersion,
    },
}

impl IdContract {
    const TAG: &'static [u8] = b"frr.net.id_contract.v1\0";

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::InternalOnly => out.push(0),
            Self::Published { adr, since } => {
                out.push(1);
                adr.write(out);
                since.write(out);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        // A valid wire representation proves no publication authority.
        // GATE-NET-IDFREEZE has approved no (ADR, version) pair. This also
        // guards embedded Link contracts, not just standalone decodes.
        match Self::read_wire(r)? {
            Self::InternalOnly => Ok(Self::InternalOnly),
            Self::Published { .. } => Err(SchemaError::InvalidEncoding),
        }
    }

    fn read_wire(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::InternalOnly),
            1 => Ok(Self::Published {
                adr: AdrId::read(r)?,
                since: TwinVersion::read(r)?,
            }),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        self.write(&mut out);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let val = Self::read(&mut r)?;
        r.finish()?;
        Ok(val)
    }
}

/// Immutable source release descriptor (§12.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReleaseId {
    pub source: SrcId,
    pub snapshot: SnapshotId,
    pub published: Option<CivilDate>,
    pub data_edit: Option<UtcMillis>,
}

impl ReleaseId {
    const TAG: &'static [u8] = b"frr.net.release_id.v1\0";

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_src_id(out, &self.source);
        wire::put_snapshot(out, self.snapshot);
        wire::put_opt(out, self.published.as_ref(), |d, b| {
            wire::put_civil_date(b, *d)
        });
        wire::put_opt(out, self.data_edit.as_ref(), |t, b| {
            wire::put_utc_millis(b, *t)
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            source: r.src_id()?,
            snapshot: r.snapshot()?,
            published: r.opt(Reader::civil_date)?,
            data_edit: r.opt(Reader::utc_millis)?,
        })
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        self.write(&mut out);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let val = Self::read(&mut r)?;
        r.finish()?;
        Ok(val)
    }
}

/// Native source record keys across North American public rail sources (§12.5).
/// Footprints only — never authority keys (`CF-01`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NativeKey {
    FraArc(u32),
    FraNode(u32),
    DotCrossing([u8; 7]),
    OsmWay { id: u64, ver: u32 },
    OsmNode { id: u64, ver: u32 },
    AttrapiFeature(String),
    NrwnNid([u8; 16]),
    Row(u64),
}

impl NativeKey {
    const TAG: &'static [u8] = b"frr.net.native_key.v1\0";

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::FraArc(id) => {
                out.push(0);
                wire::put_u32(out, *id);
            }
            Self::FraNode(id) => {
                out.push(1);
                wire::put_u32(out, *id);
            }
            Self::DotCrossing(code) => {
                out.push(2);
                out.extend_from_slice(code);
            }
            Self::OsmWay { id, ver } => {
                out.push(3);
                wire::put_u64(out, *id);
                wire::put_u32(out, *ver);
            }
            Self::OsmNode { id, ver } => {
                out.push(4);
                wire::put_u64(out, *id);
                wire::put_u32(out, *ver);
            }
            Self::AttrapiFeature(name) => {
                out.push(5);
                wire::put_str(out, name);
            }
            Self::NrwnNid(uuid) => {
                out.push(6);
                out.extend_from_slice(uuid);
            }
            Self::Row(ordinal) => {
                out.push(7);
                wire::put_u64(out, *ordinal);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::FraArc(r.u32()?)),
            1 => Ok(Self::FraNode(r.u32()?)),
            2 => Ok(Self::DotCrossing(r.array::<7>()?)),
            3 => Ok(Self::OsmWay {
                id: r.u64()?,
                ver: r.u32()?,
            }),
            4 => Ok(Self::OsmNode {
                id: r.u64()?,
                ver: r.u32()?,
            }),
            5 => Ok(Self::AttrapiFeature(r.string()?)),
            6 => Ok(Self::NrwnNid(r.array::<16>()?)),
            7 => Ok(Self::Row(r.u64()?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        self.write(&mut out);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let val = Self::read(&mut r)?;
        r.finish()?;
        Ok(val)
    }
}

/// Qualified native source key bound to its immutable [`ReleaseId`] (§12.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceKey {
    pub release: ReleaseId,
    pub key: NativeKey,
}

impl SourceKey {
    const TAG: &'static [u8] = b"frr.net.source_key.v1\0";

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        self.release.write(out);
        self.key.write(out);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            release: ReleaseId::read(r)?,
            key: NativeKey::read(r)?,
        })
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        self.write(&mut out);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let val = Self::read(&mut r)?;
        r.finish()?;
        Ok(val)
    }
}

/// Nonempty measure range `[from, to)` along a source arc in its digitized direction (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceMeasureRange {
    pub from: Mm,
    pub to: Mm,
}

impl SourceMeasureRange {
    const TAG: &'static [u8] = b"frr.net.source_measure_range.v1\0";

    pub fn new(from: Mm, to: Mm) -> Result<Self, SchemaError> {
        if from >= to {
            return Err(SchemaError::InvalidInterval);
        }
        Ok(Self { from, to })
    }

    pub const fn length(self) -> Mm {
        Mm::new(self.to.get() - self.from.get())
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_u64(out, self.from.get());
        wire::put_u64(out, self.to.get());
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Self::new(Mm::new(r.u64()?), Mm::new(r.u64()?))
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        self.write(&mut out);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let val = Self::read(&mut r)?;
        r.finish()?;
        Ok(val)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum BirthEvidence {
    Generated {
        release: SnapshotId,
        row: u64,
        source_start: Mm,
        source_end: Mm,
    },
    Admitted {
        lane: LicenceLane,
        private_scope: Option<PrivateScope>,
        release: ReleaseId,
        sources: Vec<(SourceKey, SourceMeasureRange)>,
    },
}

/// Birth evidence of a carrier link (both generated synthetic worlds and admitted
/// public-data releases). A source arc cut at an internal anchor produces distinct
/// birth keys and distinct `LinkId`s (`PO-NET-12`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkBirthKey {
    endpoints: [AnchorId; 2],
    evidence: BirthEvidence,
}

impl LinkBirthKey {
    pub fn generated(
        release: SnapshotId,
        from: AnchorId,
        to: AnchorId,
        row: u64,
        source_start: Mm,
        source_end: Mm,
    ) -> Result<Self, SchemaError> {
        if source_start >= source_end {
            return Err(SchemaError::InvalidInterval);
        }
        Ok(Self {
            endpoints: [from.min(to), from.max(to)],
            evidence: BirthEvidence::Generated {
                release,
                row,
                source_start,
                source_end,
            },
        })
    }

    /// Construct a general §12.5 birth key from lane, optional private scope,
    /// mint release, canonical endpoints, and a non-empty list of `(SourceKey, SourceMeasureRange)`.
    pub fn from_sources(
        lane: LicenceLane,
        private_scope: Option<PrivateScope>,
        release: ReleaseId,
        from: AnchorId,
        to: AnchorId,
        mut sources: Vec<(SourceKey, SourceMeasureRange)>,
    ) -> Result<Self, SchemaError> {
        if sources.is_empty() {
            return Err(SchemaError::InvalidInterval);
        }
        for (_, range) in &sources {
            if range.from >= range.to {
                return Err(SchemaError::InvalidInterval);
            }
        }
        if lane == LicenceLane::Private && private_scope.is_none() {
            return Err(SchemaError::InvalidEncoding);
        }
        if lane != LicenceLane::Private && private_scope.is_some() {
            return Err(SchemaError::InvalidEncoding);
        }
        sources.sort();
        Ok(Self {
            endpoints: [from.min(to), from.max(to)],
            evidence: BirthEvidence::Admitted {
                lane,
                private_scope,
                release,
                sources,
            },
        })
    }

    pub fn endpoints(&self) -> [AnchorId; 2] {
        self.endpoints
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        match &self.evidence {
            BirthEvidence::Generated {
                release,
                row,
                source_start,
                source_end,
            } => {
                // Preserves byte-exact v2 encoding for generated synthetic rows.
                let mut out = vec![0, 0];
                out.extend_from_slice(&release.0.to_bytes());
                for endpoint in self.endpoints {
                    out.extend_from_slice(&endpoint.to_bytes());
                }
                out.extend_from_slice(&1u64.to_be_bytes());
                out.extend_from_slice(&row.to_be_bytes());
                out.extend_from_slice(&source_start.get().to_be_bytes());
                out.extend_from_slice(&source_end.get().to_be_bytes());
                out
            }
            BirthEvidence::Admitted {
                lane,
                private_scope,
                release,
                sources,
            } => {
                let mut out = vec![1];
                wire::put_licence_lane(&mut out, *lane);
                wire::put_opt(&mut out, private_scope.as_ref(), |s, b| {
                    wire::put_private_scope(b, s);
                });
                release.write(&mut out);
                for endpoint in self.endpoints {
                    out.extend_from_slice(&endpoint.to_bytes());
                }
                wire::put_vec(&mut out, sources, |(sk, range), buf| {
                    sk.write(buf);
                    range.write(buf);
                });
                out
            }
        }
    }

    /// Rejected §12.5 v1 birth key (`blake3("frr.link.v1" || lane || min SourceKey || mint ReleaseId)`),
    /// kept ONLY as provenance and exercised under the `mut-net-mint-v1-min-key` mutant.
    pub fn legacy_v1_provenance_id(&self) -> LinkId {
        let mut bytes = b"frr.link.v1".to_vec();
        match &self.evidence {
            BirthEvidence::Generated { release, row, .. } => {
                bytes.push(0); // Open lane
                bytes.extend_from_slice(&row.to_be_bytes());
                bytes.extend_from_slice(&release.0.to_bytes());
            }
            BirthEvidence::Admitted {
                lane,
                release,
                sources,
                ..
            } => {
                wire::put_licence_lane(&mut bytes, *lane);
                if let Some((min_sk, _)) = sources.first() {
                    min_sk.write(&mut bytes);
                }
                release.write(&mut bytes);
            }
        }
        let hash = ContentHash::hash(&bytes);
        let mut prefix = [0u8; 16];
        prefix.copy_from_slice(&hash.as_bytes()[..16]);
        LinkId::from_bytes(prefix)
    }
}

/// Keeps each minted ID's birth key to distinguish an idempotent retry from a
/// digest collision (`BD-0327` tests 3, 4, 5).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkIdRegistry(BTreeMap<LinkId, LinkBirthKey>);

impl LinkIdRegistry {
    pub fn mint(&mut self, key: &LinkBirthKey) -> Result<LinkId, SchemaError> {
        #[cfg(feature = "mut-net-mint-v1-min-key")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-net-mint-v1-min-key (minted LinkId with rejected v1 min-SourceKey rule instead of v2 birth key)"
            );
            return self.record(key.legacy_v1_provenance_id(), key);
        }
        #[cfg(not(feature = "mut-net-mint-v1-min-key"))]
        {
            let mut bytes = b"frr.link.v2".to_vec();
            bytes.extend_from_slice(&key.canonical_bytes());
            let hash = ContentHash::hash(&bytes);
            let mut prefix = [0; 16];
            prefix.copy_from_slice(&hash.as_bytes()[..16]);
            self.record(LinkId::from_bytes(prefix), key)
        }
    }

    fn record(&mut self, id: LinkId, key: &LinkBirthKey) -> Result<LinkId, SchemaError> {
        match self.0.entry(id) {
            Entry::Occupied(entry) if entry.get() != key => Err(SchemaError::IdentityCollision(id)),
            Entry::Occupied(_) => Ok(id),
            Entry::Vacant(entry) => {
                entry.insert(key.clone());
                Ok(id)
            }
        }
    }

    /// Check a candidate `(id, key)` binding against existing minted IDs,
    /// returning `Err(SchemaError::IdentityCollision(id))` if `id` is already
    /// registered under a different birth key.
    pub fn verify_no_collision(
        &mut self,
        id: LinkId,
        challenger: &LinkBirthKey,
    ) -> Result<LinkId, SchemaError> {
        self.record(id, challenger)
    }

    pub fn birth_key(&self, id: LinkId) -> Option<&LinkBirthKey> {
        self.0.get(&id)
    }
}

/// Roadbed entity identifier union addressed by [`NetObjectVersion`] (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NetObjectId {
    Anchor(AnchorId),
    Facility(FacilityId),
    Party(PartyId),
    Right(RightId),
    Lrs(LrsId),
}

impl NetObjectId {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Anchor(id) => {
                out.push(0);
                out.extend_from_slice(&id.to_bytes());
            }
            Self::Facility(id) => {
                out.push(1);
                out.extend_from_slice(&id.to_bytes());
            }
            Self::Party(id) => {
                out.push(2);
                out.extend_from_slice(&id.to_bytes());
            }
            Self::Right(id) => {
                out.push(3);
                out.extend_from_slice(&id.to_bytes());
            }
            Self::Lrs(id) => {
                out.push(4);
                out.extend_from_slice(&id.to_bytes());
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Anchor(AnchorId::from_bytes(r.array::<16>()?))),
            1 => Ok(Self::Facility(FacilityId::new(r.u128()?))),
            2 => Ok(Self::Party(r.party_id()?)),
            3 => Ok(Self::Right(RightId::new(r.u128()?))),
            4 => Ok(Self::Lrs(LrsId::new(r.u128()?))),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// A Roadbed entity under its minted ID, pinned to a release (§12.5).
/// Its canonical digest forms Gauge's [`LayerObjectVersionRef`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NetObjectVersion {
    pub object: NetObjectId,
    pub release: ReleaseId,
}

impl NetObjectVersion {
    const TAG: &'static [u8] = b"frr.net.object_version.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        self.object.write(&mut out);
        self.release.write(&mut out);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let object = NetObjectId::read(&mut r)?;
        let release = ReleaseId::read(&mut r)?;
        r.finish()?;
        Ok(Self { object, release })
    }

    pub fn layer_object_version_ref(&self) -> LayerObjectVersionRef {
        LayerObjectVersionRef::from_digest(ContentHash::hash(&self.canonical_bytes()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // BD-0327 case 1, reserved wire variant. Test the private codec here
    // so integration code needs no public way to issue a contract.
    #[test]
    fn published_contract_wire_round_trip() {
        let contract = IdContract::Published {
            adr: AdrId::new("ADR-0042").unwrap(),
            since: TwinVersion {
                seq: 12,
                root: ContentHash::hash(b"freeze-root"),
            },
        };
        let bytes = contract.canonical_bytes();
        let mut r = Reader::new(&bytes, IdContract::TAG).unwrap();
        let decoded = IdContract::read_wire(&mut r).unwrap();
        r.finish().unwrap();
        assert_eq!(decoded, contract);
        assert_eq!(decoded.canonical_bytes(), bytes);
        assert_eq!(
            IdContract::from_bytes(&bytes),
            Err(SchemaError::InvalidEncoding)
        );
        eprintln!(
            "reserved published variant round-trips internally and cannot confer publication"
        );
    }

    #[test]
    fn linkid_collision_typed_failure() {
        let mut registry = LinkIdRegistry::default();
        let first = LinkBirthKey::generated(
            SnapshotId(frr_core::key::Sha256([3; 32])),
            AnchorId(1),
            AnchorId(2),
            0,
            Mm::ZERO,
            Mm::new(10),
        )
        .unwrap();
        let id = registry.mint(&first).unwrap();
        let second = LinkBirthKey::generated(
            SnapshotId(frr_core::key::Sha256([3; 32])),
            AnchorId(1),
            AnchorId(2),
            1,
            Mm::ZERO,
            Mm::new(10),
        )
        .unwrap();
        assert_eq!(
            registry.verify_no_collision(id, &second),
            Err(SchemaError::IdentityCollision(id))
        );
        assert_eq!(registry.birth_key(id), Some(&first));
    }
}
