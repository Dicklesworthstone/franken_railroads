//! §12.5 Rights graph, lineage, hidden-attribute state, projections,
//! [`Ledger`], [`Projector`], capital overlays, and [`Overlay`] (BD-0327).

use std::collections::{BTreeMap, BTreeSet};

use frr_claim::{AsOf, AttestationRef, EvidenceColour, RecipeRef};
use frr_core::{
    ContentHash,
    ids::{ClaimId, EvidenceCutId},
    key::{CapitalProjectRef, InterchangeId, PartyId, Sha256, SnapshotId},
    lane::{LicenceLane, SrcId, Taint},
    quantity::Mm,
    refusal::Refusal,
    time::{CivilDate, CivilInstant},
};

use crate::{
    AnchorId, AttrKey, Graph, InstrumentRef, Level, LinkId, NetClaim, NetTime, PointRef, ReleaseId,
    SchemaError, SourceKey, SourceMeasureRange, SpanRef, TopologyLineage, TrackSlot, TwinVersion,
    ValidSpan,
    rights::{EndpointBasis, FacilityId, RightId, TrScope},
    wire::{self, Reader},
};

macro_rules! hash_ref {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub ContentHash);

        impl $name {
            pub const fn new(digest: ContentHash) -> Self {
                Self(digest)
            }
            pub const fn digest(self) -> ContentHash {
                self.0
            }
        }
    };
}

hash_ref!(HoldoutId);
hash_ref!(SpecHash);
hash_ref!(ConstraintId);
hash_ref!(InputManifestRef);
hash_ref!(CoherenceReceiptRef);
hash_ref!(InfraSpecRef);

// `frr-core` declares both (§35.1, §15.3). The graph's records keep their v1 bytes.
pub use frr_core::{money::Jurisdiction, service::BorderCrossingId};

fn read_jurisdiction(r: &mut Reader<'_>) -> Result<Jurisdiction, SchemaError> {
    Jurisdiction::from_code(r.byte()?).ok_or(SchemaError::InvalidEncoding)
}

/// A crossing id takes eight bytes in a v1 record, though the id itself has four.
fn put_crossing(out: &mut Vec<u8>, id: BorderCrossingId) {
    wire::put_u64(out, u64::from(id.get()));
}

fn read_crossing(r: &mut Reader<'_>) -> Result<BorderCrossingId, SchemaError> {
    u32::try_from(r.u64()?)
        .map(BorderCrossingId::new)
        .map_err(|_| SchemaError::InvalidEncoding)
}

/// Determinism class D0–D4 (§36.2, §12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Determinism {
    D0,
    D1,
    D2,
    D3,
    D4,
}

impl Determinism {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.push(match self {
            Self::D0 => 0,
            Self::D1 => 1,
            Self::D2 => 2,
            Self::D3 => 3,
            Self::D4 => 4,
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::D0),
            1 => Ok(Self::D1),
            2 => Ok(Self::D2),
            3 => Ok(Self::D3),
            4 => Ok(Self::D4),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Corporate registry or STB docket legal-entity reference (§12.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LegalEntityRef(pub String);

/// Geographic projection region selector (§15, §12.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Region(pub String);

/// Identifiability class tag carried by `AttrState::Latent` (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdClass(pub u8);

// ------------------------------------------------------------ Rights graph (§12.5)

/// Dated value paired with its four-clock [`NetTime`] (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timed<T> {
    pub value: T,
    pub time: NetTime,
}

impl<T> Timed<T> {
    pub(crate) fn write(&self, out: &mut Vec<u8>, fv: impl FnOnce(&T, &mut Vec<u8>)) {
        fv(&self.value, out);
        self.time.write(out);
    }

    pub(crate) fn read<'a>(
        r: &mut Reader<'a>,
        fv: impl FnOnce(&mut Reader<'a>) -> Result<T, SchemaError>,
    ) -> Result<Self, SchemaError> {
        Ok(Self {
            value: fv(r)?,
            time: NetTime::read(r)?,
        })
    }
}

/// Reporting mark as filed in its source namespace and vintage (§12.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReportingMark(pub String);

/// Corporate / legal relationship between two distinct parties (never identity; §12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PartyRelation {
    ParentOf(PartyId),
    SubsidiaryOf(PartyId),
    SuccessorOf(PartyId),
    AffiliateOf(PartyId),
}

impl PartyRelation {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        match self {
            Self::ParentOf(p) => {
                out.push(0);
                out.extend_from_slice(&p.to_bytes());
            }
            Self::SubsidiaryOf(p) => {
                out.push(1);
                out.extend_from_slice(&p.to_bytes());
            }
            Self::SuccessorOf(p) => {
                out.push(2);
                out.extend_from_slice(&p.to_bytes());
            }
            Self::AffiliateOf(p) => {
                out.push(3);
                out.extend_from_slice(&p.to_bytes());
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::ParentOf(r.party_id()?)),
            1 => Ok(Self::SubsidiaryOf(r.party_id()?)),
            2 => Ok(Self::SuccessorOf(r.party_id()?)),
            3 => Ok(Self::AffiliateOf(r.party_id()?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Legal party record in Roadbed's rights graph (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Party {
    pub id: PartyId,
    pub country: Jurisdiction,
    pub names: Vec<Timed<String>>,
    pub marks: Vec<Timed<ReportingMark>>,
    pub relations: Vec<Timed<PartyRelation>>,
    pub legal_entity: Option<LegalEntityRef>,
}

impl Party {
    const TAG: &'static [u8] = b"frr.net.party.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        out.extend_from_slice(&self.id.to_bytes());
        out.push(self.country.code());
        wire::put_vec(&mut out, &self.names, |t, b| {
            t.write(b, |s, buf| wire::put_str(buf, s));
        });
        wire::put_vec(&mut out, &self.marks, |t, b| {
            t.write(b, |m, buf| wire::put_str(buf, &m.0));
        });
        wire::put_vec(&mut out, &self.relations, |t, b| {
            t.write(b, |rel, buf| rel.write(buf));
        });
        wire::put_opt(&mut out, self.legal_entity.as_ref(), |e, b| {
            wire::put_str(b, &e.0);
        });
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let id = r.party_id()?;
        let country = read_jurisdiction(&mut r)?;
        let names = r.vec(1, |rd| Timed::read(rd, Reader::string))?;
        let marks = r.vec(1, |rd| Timed::read(rd, |d| Ok(ReportingMark(d.string()?))))?;
        let relations = r.vec(1, |rd| Timed::read(rd, PartyRelation::read))?;
        let legal_entity = r.opt(|rd| Ok(LegalEntityRef(rd.string()?)))?;
        r.finish()?;
        Ok(Self {
            id,
            country,
            names,
            marks,
            relations,
            legal_entity,
        })
    }
}

/// Dated reporting-mark-to-legal-party assertion (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkAlias {
    pub mark: ReportingMark,
    pub party: PartyId,
    pub time: NetTime,
    pub evidence: ClaimId,
}

impl MarkAlias {
    const TAG: &'static [u8] = b"frr.net.mark_alias.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        wire::put_str(&mut out, &self.mark.0);
        out.extend_from_slice(&self.party.to_bytes());
        self.time.write(&mut out);
        out.extend_from_slice(&self.evidence.to_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let mark = ReportingMark(r.string()?);
        let party = r.party_id()?;
        let time = NetTime::read(&mut r)?;
        let evidence = r.claim_id()?;
        r.finish()?;
        Ok(Self {
            mark,
            party,
            time,
            evidence,
        })
    }
}

/// Corporate/brand grouping only (never identity or succession; §12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupRollup {
    pub group: PartyId,
    pub members: Vec<Timed<PartyId>>,
    pub evidence: ClaimId,
}

impl GroupRollup {
    const TAG: &'static [u8] = b"frr.net.group_rollup.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        out.extend_from_slice(&self.group.to_bytes());
        wire::put_vec(&mut out, &self.members, |t, b| {
            t.write(b, |p, buf| buf.extend_from_slice(&p.to_bytes()));
        });
        out.extend_from_slice(&self.evidence.to_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let group = r.party_id()?;
        let members = r.vec(1, |rd| Timed::read(rd, Reader::party_id))?;
        let evidence = r.claim_id()?;
        r.finish()?;
        Ok(Self {
            group,
            members,
            evidence,
        })
    }
}

/// Role a party may play on a physical span (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    Own,
    Maintain,
    Dispatch,
    Operate,
}

impl Role {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.push(match self {
            Self::Own => 0,
            Self::Maintain => 1,
            Self::Dispatch => 2,
            Self::Operate => 3,
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Own),
            1 => Ok(Self::Maintain),
            2 => Ok(Self::Dispatch),
            3 => Ok(Self::Operate),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Known role set vs disjunctive `AnyOf` role set (NARN `RROWNER` maps to
/// `AnyOf { Own, Maintain, Dispatch }`; `Operate` requires its own evidence; §12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoleSet {
    Known(BTreeSet<Role>),
    AnyOf(BTreeSet<Role>),
}

impl RoleSet {
    pub fn from_narn_rrowner() -> Self {
        Self::AnyOf(BTreeSet::from([Role::Own, Role::Maintain, Role::Dispatch]))
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Known(roles) => {
                out.push(0);
                wire::put_set(out, roles, |role, b| role.write(b));
            }
            Self::AnyOf(roles) => {
                out.push(1);
                wire::put_set(out, roles, |role, b| role.write(b));
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Known(r.set(1, Role::read)?)),
            1 => Ok(Self::AnyOf(r.set(1, Role::read)?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Full legal/operational right forms across US, Canada, and Mexico (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RightKind {
    Fee,
    Easement,
    StructureOnOthersLand,
    Lease,
    TrackageRights { scope: TrScope },
    Haulage,
    Concession,
    Assignment,
    Interswitching,
    ReciprocalSwitching,
    Role(RoleSet),
}

impl RightKind {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Fee => out.push(0),
            Self::Easement => out.push(1),
            Self::StructureOnOthersLand => out.push(2),
            Self::Lease => out.push(3),
            Self::TrackageRights { scope } => {
                out.push(4);
                out.push(match scope {
                    TrScope::Overhead => 0,
                    TrScope::Local => 1,
                    TrScope::Unspecified => 2,
                });
            }
            Self::Haulage => out.push(5),
            Self::Concession => out.push(6),
            Self::Assignment => out.push(7),
            Self::Interswitching => out.push(8),
            Self::ReciprocalSwitching => out.push(9),
            Self::Role(roles) => {
                out.push(10);
                roles.write(out);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Fee),
            1 => Ok(Self::Easement),
            2 => Ok(Self::StructureOnOthersLand),
            3 => Ok(Self::Lease),
            4 => {
                let scope = match r.byte()? {
                    0 => TrScope::Overhead,
                    1 => TrScope::Local,
                    2 => TrScope::Unspecified,
                    _ => return Err(SchemaError::InvalidEncoding),
                };
                Ok(Self::TrackageRights { scope })
            }
            5 => Ok(Self::Haulage),
            6 => Ok(Self::Concession),
            7 => Ok(Self::Assignment),
            8 => Ok(Self::Interswitching),
            9 => Ok(Self::ReciprocalSwitching),
            10 => Ok(Self::Role(RoleSet::read(r)?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Instrument-level restriction placed on a [`Right`] (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Restriction {
    TrafficClass {
        allowed: Vec<String>,
    },
    Direction {
        with_increasing_s: bool,
    },
    LocalServiceOnly {
        industries: BTreeSet<FacilityId>,
    },
    EndpointRelation {
        basis: EndpointBasis,
        origin: PointRef,
        destination: PointRef,
    },
    InterchangeOnly {
        at: Vec<InterchangeId>,
    },
}

impl Restriction {
    /// Bind the ordered restrictions evaluated for a traversal, using the
    /// same encoding as their parent right, including the endpoint basis.
    pub fn scope_digest(restrictions: &[Self]) -> ContentHash {
        let mut bytes = b"frr.net.right-restrictions.v1\0".to_vec();
        wire::put_vec(&mut bytes, restrictions, Self::write);
        ContentHash::hash(&bytes)
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::TrafficClass { allowed } => {
                out.push(0);
                wire::put_vec(out, allowed, |s, b| wire::put_str(b, s));
            }
            Self::Direction { with_increasing_s } => {
                out.push(1);
                wire::put_bool(out, *with_increasing_s);
            }
            Self::LocalServiceOnly { industries } => {
                out.push(2);
                wire::put_set(out, industries, |f, b| b.extend_from_slice(&f.to_bytes()));
            }
            Self::EndpointRelation {
                basis,
                origin,
                destination,
            } => {
                out.push(3);
                out.push(match basis {
                    EndpointBasis::OperatingLeg => 0,
                    EndpointBasis::Shipment => 1,
                });
                origin.write(out);
                destination.write(out);
            }
            Self::InterchangeOnly { at } => {
                out.push(4);
                wire::put_vec(out, at, |id, b| b.extend_from_slice(&id.to_bytes()));
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::TrafficClass {
                allowed: r.vec(1, Reader::string)?,
            }),
            1 => Ok(Self::Direction {
                with_increasing_s: r.bool()?,
            }),
            2 => Ok(Self::LocalServiceOnly {
                industries: r.set(16, |rd| Ok(FacilityId::new(rd.u128()?)))?,
            }),
            3 => {
                let basis = match r.byte()? {
                    0 => EndpointBasis::OperatingLeg,
                    1 => EndpointBasis::Shipment,
                    _ => return Err(SchemaError::InvalidEncoding),
                };
                let origin = PointRef::read(r)?;
                let destination = PointRef::read(r)?;
                Ok(Self::EndpointRelation {
                    basis,
                    origin,
                    destination,
                })
            }
            4 => Ok(Self::InterchangeOnly {
                at: r.vec(4, Reader::interchange_id)?,
            }),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Dated operating/ownership/access right over versioned spans (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Right {
    pub id: RightId,
    pub holder: PartyId,
    pub grantor: Option<PartyId>,
    pub kind: RightKind,
    pub scope: Vec<SpanRef>,
    pub time: NetTime,
    pub instrument: Option<InstrumentRef>,
    pub restrictions: Vec<Restriction>,
}

impl Right {
    const TAG: &'static [u8] = b"frr.net.right.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        out.extend_from_slice(&self.id.to_bytes());
        out.extend_from_slice(&self.holder.to_bytes());
        wire::put_opt(&mut out, self.grantor.as_ref(), |p, b| {
            b.extend_from_slice(&p.to_bytes());
        });
        self.kind.write(&mut out);
        wire::put_vec(&mut out, &self.scope, |span, b| span.write(b));
        self.time.write(&mut out);
        wire::put_opt(&mut out, self.instrument.as_ref(), |i, b| {
            b.extend_from_slice(i.0.as_bytes());
        });
        wire::put_vec(&mut out, &self.restrictions, Restriction::write);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let id = RightId::new(r.u128()?);
        let holder = r.party_id()?;
        let grantor = r.opt(Reader::party_id)?;
        let kind = RightKind::read(&mut r)?;
        let scope = r.vec(66, SpanRef::read)?;
        let time = NetTime::read(&mut r)?;
        let instrument = r.opt(|rd| Ok(InstrumentRef(rd.digest()?)))?;
        let restrictions = r.vec(1, Restriction::read)?;
        r.finish()?;
        Ok(Self {
            id,
            holder,
            grantor,
            kind,
            scope,
            time,
            instrument,
            restrictions,
        })
    }

    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}

/// Classification of an interchange point (border crossings are separate facilities; §12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum InterchangeKind {
    Junction,
    InterchangeYard,
    InterswitchingZone,
}

impl InterchangeKind {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.push(match self {
            Self::Junction => 0,
            Self::InterchangeYard => 1,
            Self::InterswitchingZone => 2,
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Junction),
            1 => Ok(Self::InterchangeYard),
            2 => Ok(Self::InterswitchingZone),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Evidence state of an interchange point (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HandoffStatus {
    Candidate {
        adjacency: ClaimId,
    },
    Confirmed {
        parties: BTreeSet<PartyId>,
        custody_change: ClaimId,
        scope: Vec<SpanRef>,
        valid: Box<ValidSpan>,
        evidence: Vec<ClaimId>,
    },
}

impl HandoffStatus {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Candidate { adjacency } => {
                out.push(0);
                out.extend_from_slice(&adjacency.to_bytes());
            }
            Self::Confirmed {
                parties,
                custody_change,
                scope,
                valid,
                evidence,
            } => {
                out.push(1);
                wire::put_set(out, parties, |p, b| b.extend_from_slice(&p.to_bytes()));
                out.extend_from_slice(&custody_change.to_bytes());
                wire::put_vec(out, scope, |s, b| s.write(b));
                valid.write(out);
                wire::put_vec(out, evidence, |c, b| b.extend_from_slice(&c.to_bytes()));
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Candidate {
                adjacency: r.claim_id()?,
            }),
            1 => Ok(Self::Confirmed {
                parties: r.set(8, Reader::party_id)?,
                custody_change: r.claim_id()?,
                scope: r.vec(66, SpanRef::read)?,
                valid: Box::new(ValidSpan::read(r)?),
                evidence: r.vec(32, Reader::claim_id)?,
            }),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Physical/evidenced interchange point between two or more carriers (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interchange {
    pub id: InterchangeId,
    pub facility: FacilityId,
    pub at: PointRef,
    pub parties: BTreeSet<PartyId>,
    pub kind: InterchangeKind,
    pub crossing: Option<BorderCrossingId>,
    pub basis: ClaimId,
    pub status: HandoffStatus,
    pub ca_interchange: Option<ClaimId>,
}

impl Interchange {
    const TAG: &'static [u8] = b"frr.net.interchange.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        out.extend_from_slice(&self.id.to_bytes());
        out.extend_from_slice(&self.facility.to_bytes());
        self.at.write(&mut out);
        wire::put_set(&mut out, &self.parties, |p, b| {
            b.extend_from_slice(&p.to_bytes());
        });
        self.kind.write(&mut out);
        wire::put_opt(&mut out, self.crossing.as_ref(), |c, b| put_crossing(b, *c));
        out.extend_from_slice(&self.basis.to_bytes());
        self.status.write(&mut out);
        wire::put_opt(&mut out, self.ca_interchange.as_ref(), |c, b| {
            b.extend_from_slice(&c.to_bytes());
        });
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let id = r.interchange_id()?;
        let facility = FacilityId::new(r.u128()?);
        let at = PointRef::read(&mut r)?;
        let parties = r.set(8, Reader::party_id)?;
        let kind = InterchangeKind::read(&mut r)?;
        let crossing = r.opt(read_crossing)?;
        let basis = r.claim_id()?;
        let status = HandoffStatus::read(&mut r)?;
        let ca_interchange = r.opt(Reader::claim_id)?;
        r.finish()?;
        Ok(Self {
            id,
            facility,
            at,
            parties,
            kind,
            crossing,
            basis,
            status,
            ca_interchange,
        })
    }
}

/// Dated international border-crossing facility at a border anchor (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BorderCrossing {
    pub id: BorderCrossingId,
    pub facility: FacilityId,
    pub anchor: AnchorId,
    pub jurisdictions: (Jurisdiction, Jurisdiction),
    pub valid: ValidSpan,
    pub evidence: Vec<ClaimId>,
}

impl BorderCrossing {
    const TAG: &'static [u8] = b"frr.net.border_crossing.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        put_crossing(&mut out, self.id);
        out.extend_from_slice(&self.facility.to_bytes());
        out.extend_from_slice(&self.anchor.to_bytes());
        out.push(self.jurisdictions.0.code());
        out.push(self.jurisdictions.1.code());
        self.valid.write(&mut out);
        wire::put_vec(&mut out, &self.evidence, |c, b| {
            b.extend_from_slice(&c.to_bytes());
        });
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let id = read_crossing(&mut r)?;
        let facility = FacilityId::new(r.u128()?);
        let anchor = AnchorId::from_bytes(r.array::<16>()?);
        let j0 = read_jurisdiction(&mut r)?;
        let j1 = read_jurisdiction(&mut r)?;
        let valid = ValidSpan::read(&mut r)?;
        let evidence = r.vec(32, Reader::claim_id)?;
        r.finish()?;
        Ok(Self {
            id,
            facility,
            anchor,
            jurisdictions: (j0, j1),
            valid,
            evidence,
        })
    }
}

/// Physical facility classification (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FacilityKind {
    Yard,
    IntermodalTerminal,
    Transload,
    Industry,
    Port,
    Station,
    Bridge,
    Tunnel,
    GradeCrossing,
    Interchange,
    BorderCrossing,
    Shop,
    Fueling,
    MilepostMarker,
}

// ------------------------------------------------------------ Lineage (§12.5)

/// NARN `NET` classification codes verbatim from the data dictionary, plus
/// `Unconfirmed(String)` for undocumented codes such as `F` (§12.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NetClass {
    Main,
    PassingSiding,
    Yard,
    MinorIndustrialLead,
    MajorIndustrialLead,
    OutOfService,
    Abandoned,
    AbandonedRemoved,
    Trail,
    Unconfirmed(String),
}

impl NetClass {
    pub fn from_narn_code(code: &str) -> Self {
        match code {
            "M" => Self::Main,
            "S" => Self::PassingSiding,
            "Y" => Self::Yard,
            "O" => Self::MinorIndustrialLead,
            "I" => Self::MajorIndustrialLead,
            "X" => Self::OutOfService,
            "A" => Self::Abandoned,
            "R" => Self::AbandonedRemoved,
            "T" => Self::Trail,
            other => Self::Unconfirmed(other.to_owned()),
        }
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Main => out.push(0),
            Self::PassingSiding => out.push(1),
            Self::Yard => out.push(2),
            Self::MinorIndustrialLead => out.push(3),
            Self::MajorIndustrialLead => out.push(4),
            Self::OutOfService => out.push(5),
            Self::Abandoned => out.push(6),
            Self::AbandonedRemoved => out.push(7),
            Self::Trail => out.push(8),
            Self::Unconfirmed(raw) => {
                out.push(9);
                wire::put_str(out, raw);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Main),
            1 => Ok(Self::PassingSiding),
            2 => Ok(Self::Yard),
            3 => Ok(Self::MinorIndustrialLead),
            4 => Ok(Self::MajorIndustrialLead),
            5 => Ok(Self::OutOfService),
            6 => Ok(Self::Abandoned),
            7 => Ok(Self::AbandonedRemoved),
            8 => Ok(Self::Trail),
            9 => Ok(Self::Unconfirmed(r.string()?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Carrier lineage transition kind across releases (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineageKind {
    Persist,
    Reclassify {
        from_net: NetClass,
        to_net: NetClass,
    },
    Split {
        children: Vec<LinkId>,
    },
    Merge {
        parents: Vec<LinkId>,
    },
    Realign {
        hausdorff_mm: u32,
    },
    Rekey {
        old: SourceKey,
        new: SourceKey,
    },
    NewJunction {
        at: AnchorId,
    },
    Retire,
    Revive,
}

impl LineageKind {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Persist => out.push(0),
            Self::Reclassify { from_net, to_net } => {
                out.push(1);
                from_net.write(out);
                to_net.write(out);
            }
            Self::Split { children } => {
                out.push(2);
                wire::put_vec(out, children, |id, b| b.extend_from_slice(&id.to_bytes()));
            }
            Self::Merge { parents } => {
                out.push(3);
                wire::put_vec(out, parents, |id, b| b.extend_from_slice(&id.to_bytes()));
            }
            Self::Realign { hausdorff_mm } => {
                out.push(4);
                wire::put_u32(out, *hausdorff_mm);
            }
            Self::Rekey { old, new } => {
                out.push(5);
                old.write(out);
                new.write(out);
            }
            Self::NewJunction { at } => {
                out.push(6);
                out.extend_from_slice(&at.to_bytes());
            }
            Self::Retire => out.push(7),
            Self::Revive => out.push(8),
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Persist),
            1 => Ok(Self::Reclassify {
                from_net: NetClass::read(r)?,
                to_net: NetClass::read(r)?,
            }),
            2 => Ok(Self::Split {
                children: r.vec(16, |rd| Ok(LinkId::from_bytes(rd.array::<16>()?)))?,
            }),
            3 => Ok(Self::Merge {
                parents: r.vec(16, |rd| Ok(LinkId::from_bytes(rd.array::<16>()?)))?,
            }),
            4 => Ok(Self::Realign {
                hausdorff_mm: r.u32()?,
            }),
            5 => Ok(Self::Rekey {
                old: SourceKey::read(r)?,
                new: SourceKey::read(r)?,
            }),
            6 => Ok(Self::NewJunction {
                at: AnchorId::from_bytes(r.array::<16>()?),
            }),
            7 => Ok(Self::Retire),
            8 => Ok(Self::Revive),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Evidence backing a [`LineageEvent`] (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineageEvidence {
    Auto {
        coverage_milli: u16,
        hausdorff_mm: u32,
    },
    Attested {
        who: AttestationRef,
        session_lane: LicenceLane,
    },
}

impl LineageEvidence {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Auto {
                coverage_milli,
                hausdorff_mm,
            } => {
                out.push(0);
                wire::put_u16(out, *coverage_milli);
                wire::put_u32(out, *hausdorff_mm);
            }
            Self::Attested { who, session_lane } => {
                out.push(1);
                out.extend_from_slice(&who.to_bytes());
                wire::put_licence_lane(out, *session_lane);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Auto {
                coverage_milli: r.u16()?,
                hausdorff_mm: r.u32()?,
            }),
            1 => {
                let digest = r.digest()?;
                let version = r.u32()?;
                let session_lane = r.licence_lane()?;
                Ok(Self::Attested {
                    who: AttestationRef::new(digest, version),
                    session_lane,
                })
            }
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Recorded lineage event for one link across a release transition (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineageEvent {
    pub link: LinkId,
    pub kind: LineageKind,
    pub release: ReleaseId,
    pub time: NetTime,
    pub evidence: LineageEvidence,
}

impl LineageEvent {
    const TAG: &'static [u8] = b"frr.net.lineage_event.v1\0";

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.link.to_bytes());
        self.kind.write(out);
        self.release.write(out);
        self.time.write(out);
        self.evidence.write(out);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            link: LinkId::from_bytes(r.array::<16>()?),
            kind: LineageKind::read(r)?,
            release: ReleaseId::read(r)?,
            time: NetTime::read(r)?,
            evidence: LineageEvidence::read(r)?,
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

// ------------------------------------------------------------ Hidden attributes (§12.5)

/// Identifiability regime for a hidden network attribute (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Identifiability {
    Direct,
    Contracting {
        kappa_milli: u16,
        holdout: HoldoutId,
    },
    NonIdentifiable {
        kappa_milli: u16,
    },
}

/// Conflict tolerance per attribute (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tol<T> {
    pub abs: T,
    pub rel_ppm: u32,
}

/// Knowledge/inference state of a single network attribute (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttrState<T> {
    Observed {
        claims: Vec<ClaimId>,
        fused: T,
    },
    Conflicted {
        claims: Vec<ClaimId>,
        tolerance: Tol<T>,
    },
    Constrained {
        constraints: Vec<ConstraintId>,
    },
    Latent {
        spec: SpecHash,
        class: IdClass,
        constraints: Vec<ConstraintId>,
    },
    NotObservable {
        reason: String,
    },
    NotApplicable,
}

// ------------------------------------------------------------ Projections, Ledger, Projector (§12.5)

/// Projection view mode (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Record,
    NarnParity(ReleaseId),
    Realization { spec: SpecHash, r: u32 },
}

impl ViewMode {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Record => out.push(0),
            Self::NarnParity(rel) => {
                out.push(1);
                rel.write(out);
            }
            Self::Realization { spec, r } => {
                out.push(2);
                out.extend_from_slice(spec.0.as_bytes());
                wire::put_u32(out, *r);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Record),
            1 => Ok(Self::NarnParity(ReleaseId::read(r)?)),
            2 => Ok(Self::Realization {
                spec: SpecHash(r.digest()?),
                r: r.u32()?,
            }),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Subject valid-time selection predicate (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetSelection {
    AsKnown,
    ValidAt { t: CivilInstant },
    SourceRelease(ReleaseId),
}

impl NetSelection {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::AsKnown => out.push(0),
            Self::ValidAt { t } => {
                out.push(1);
                wire::put_civil_instant(out, t);
            }
            Self::SourceRelease(rel) => {
                out.push(2);
                rel.write(out);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::AsKnown),
            1 => Ok(Self::ValidAt {
                t: r.civil_instant()?,
            }),
            2 => Ok(Self::SourceRelease(ReleaseId::read(r)?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Sorted set of requested attribute keys (§12.5).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttrSet(pub BTreeSet<AttrKey>);

impl AttrSet {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_set(out, &self.0, AttrKey::write);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self(r.set(1, AttrKey::read)?))
    }
}

/// Request driving [`Projector::project`] (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionRequest {
    pub level: Level,
    pub mode: ViewMode,
    pub as_of: AsOf,
    pub selection: NetSelection,
    pub region: Region,
    pub attrs: AttrSet,
    pub lane_ceiling: LicenceLane,
    pub det: Determinism,
}

impl ProjectionRequest {
    const TAG: &'static [u8] = b"frr.net.projection_request.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        out.push(match self.level {
            Level::Macro => 0,
            Level::Meso => 1,
            Level::Micro => 2,
        });
        self.mode.write(&mut out);
        wire::put_json_canonical(&mut out, &self.as_of);
        self.selection.write(&mut out);
        wire::put_str(&mut out, &self.region.0);
        self.attrs.write(&mut out);
        wire::put_licence_lane(&mut out, self.lane_ceiling);
        self.det.write(&mut out);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let level = match r.byte()? {
            0 => Level::Macro,
            1 => Level::Meso,
            2 => Level::Micro,
            _ => return Err(SchemaError::InvalidEncoding),
        };
        let mode = ViewMode::read(&mut r)?;
        let as_of = r.json_canonical()?;
        let selection = NetSelection::read(&mut r)?;
        let region = Region(r.string()?);
        let attrs = AttrSet::read(&mut r)?;
        let lane_ceiling = r.licence_lane()?;
        let det = Determinism::read(&mut r)?;
        r.finish()?;
        Ok(Self {
            level,
            mode,
            as_of,
            selection,
            region,
            attrs,
            lane_ceiling,
            det,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Staleness {
    pub oldest_input: CivilDate,
    pub stale_sources: Vec<(SrcId, u32)>,
}

impl Staleness {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_civil_date(out, self.oldest_input);
        let mut sorted = self.stale_sources.clone();
        sorted.sort();
        wire::put_vec(out, &sorted, |(src, days), b| {
            wire::put_src_id(b, src);
            wire::put_u32(b, *days);
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        let oldest_input = r.civil_date()?;
        let stale_sources = r.vec(5, |rd| Ok((rd.src_id()?, rd.u32()?)))?;
        if !stale_sources.windows(2).all(|w| w[0] <= w[1]) {
            return Err(SchemaError::InvalidEncoding);
        }
        Ok(Self {
            oldest_input,
            stale_sources,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    pub anchors: u64,
    pub links: u64,
    pub claims: u64,
    pub refused: u64,
}

impl Counts {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_u64(out, self.anchors);
        wire::put_u64(out, self.links);
        wire::put_u64(out, self.claims);
        wire::put_u64(out, self.refused);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            anchors: r.u64()?,
            links: r.u64()?,
            claims: r.u64()?,
            refused: r.u64()?,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConservationReport {
    pub source_mm: u64,
    pub projected_mm: u64,
    pub unexplained_mm: u64,
    pub within_tolerance: bool,
}

impl ConservationReport {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_u64(out, self.source_mm);
        wire::put_u64(out, self.projected_mm);
        wire::put_u64(out, self.unexplained_mm);
        wire::put_bool(out, self.within_tolerance);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            source_mm: r.u64()?,
            projected_mm: r.u64()?,
            unexplained_mm: r.u64()?,
            within_tolerance: r.bool()?,
        })
    }
}

/// Carrier coverage computed from the projected carrier (interval UNION, never a sum; §12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarrierCoverage {
    pub source_arc_mm: u64,
    pub covered_mm: u64,
    pub uncovered: Vec<(SourceKey, SourceMeasureRange)>,
    pub overlaps: Vec<(SourceKey, SourceMeasureRange, u8)>,
    pub by_parent: BTreeMap<SrcId, (u64, u64)>,
    pub routed_mm: u64,
    pub closed_components: u32,
    pub self_loops: u32,
    pub parallel_pairs: u32,
}

impl CarrierCoverage {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_u64(out, self.source_arc_mm);
        wire::put_u64(out, self.covered_mm);
        let mut unc = self.uncovered.clone();
        unc.sort();
        wire::put_vec(out, &unc, |(sk, range), b| {
            sk.write(b);
            range.write(b);
        });
        let mut ov = self.overlaps.clone();
        ov.sort();
        wire::put_vec(out, &ov, |(sk, range, mult), b| {
            sk.write(b);
            range.write(b);
            b.push(*mult);
        });
        wire::put_map(
            out,
            &self.by_parent,
            |src, b| wire::put_src_id(b, src),
            |(cov, src), b| {
                wire::put_u64(b, *cov);
                wire::put_u64(b, *src);
            },
        );
        wire::put_u64(out, self.routed_mm);
        wire::put_u32(out, self.closed_components);
        wire::put_u32(out, self.self_loops);
        wire::put_u32(out, self.parallel_pairs);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        let source_arc_mm = r.u64()?;
        let covered_mm = r.u64()?;
        let uncovered = r.vec(1, |rd| {
            Ok((SourceKey::read(rd)?, SourceMeasureRange::read(rd)?))
        })?;
        if !uncovered.windows(2).all(|w| w[0] <= w[1]) {
            return Err(SchemaError::InvalidEncoding);
        }
        let overlaps = r.vec(1, |rd| {
            Ok((
                SourceKey::read(rd)?,
                SourceMeasureRange::read(rd)?,
                rd.byte()?,
            ))
        })?;
        if !overlaps.windows(2).all(|w| w[0] <= w[1]) {
            return Err(SchemaError::InvalidEncoding);
        }
        Ok(Self {
            source_arc_mm,
            covered_mm,
            uncovered,
            overlaps,
            by_parent: r.map(1, Reader::src_id, |rd| Ok((rd.u64()?, rd.u64()?)))?,
            routed_mm: r.u64()?,
            closed_components: r.u32()?,
            self_loops: r.u32()?,
            parallel_pairs: r.u32()?,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LinkedObject {
    Crossing,
    Milepost,
    Bridge,
    Yard,
}

impl LinkedObject {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.push(match self {
            Self::Crossing => 0,
            Self::Milepost => 1,
            Self::Bridge => 2,
            Self::Yard => 3,
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Crossing),
            1 => Ok(Self::Milepost),
            2 => Ok(Self::Bridge),
            3 => Ok(Self::Yard),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ExclusionReason {
    NoGeometry,
    OutOfScopeTrack,
    Closed,
    OutsideRegion,
    DuplicateSourceRow,
    Sentinel,
}

impl ExclusionReason {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.push(match self {
            Self::NoGeometry => 0,
            Self::OutOfScopeTrack => 1,
            Self::Closed => 2,
            Self::OutsideRegion => 3,
            Self::DuplicateSourceRow => 4,
            Self::Sentinel => 5,
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::NoGeometry),
            1 => Ok(Self::OutOfScopeTrack),
            2 => Ok(Self::Closed),
            3 => Ok(Self::OutsideRegion),
            4 => Ok(Self::DuplicateSourceRow),
            5 => Ok(Self::Sentinel),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrecisionAudit {
    pub manifest: HoldoutId,
    pub reference: SrcId,
    pub drawn: u32,
    pub correct: u32,
    pub wrong_link: u32,
    pub wrong_track: u32,
    pub unresolved: u32,
}

impl PrecisionAudit {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(self.manifest.0.as_bytes());
        wire::put_src_id(out, &self.reference);
        wire::put_u32(out, self.drawn);
        wire::put_u32(out, self.correct);
        wire::put_u32(out, self.wrong_link);
        wire::put_u32(out, self.wrong_track);
        wire::put_u32(out, self.unresolved);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            manifest: HoldoutId(r.digest()?),
            reference: r.src_id()?,
            drawn: r.u32()?,
            correct: r.u32()?,
            wrong_link: r.u32()?,
            wrong_track: r.u32()?,
            unresolved: r.u32()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkageDenominators {
    pub object: LinkedObject,
    pub enumerated: u32,
    pub eligible: u32,
    pub uniquely_linked: u32,
    pub ambiguous: u32,
    pub unmatched: u32,
    pub excluded: Vec<(ExclusionReason, u32)>,
    pub precision: Option<PrecisionAudit>,
}

impl LinkageDenominators {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        self.object.write(out);
        wire::put_u32(out, self.enumerated);
        wire::put_u32(out, self.eligible);
        wire::put_u32(out, self.uniquely_linked);
        wire::put_u32(out, self.ambiguous);
        wire::put_u32(out, self.unmatched);
        let mut sorted = self.excluded.clone();
        sorted.sort();
        wire::put_vec(out, &sorted, |(reason, count), b| {
            reason.write(b);
            wire::put_u32(b, *count);
        });
        wire::put_opt(out, self.precision.as_ref(), PrecisionAudit::write);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        let object = LinkedObject::read(r)?;
        let enumerated = r.u32()?;
        let eligible = r.u32()?;
        let uniquely_linked = r.u32()?;
        let ambiguous = r.u32()?;
        let unmatched = r.u32()?;
        let excluded = r.vec(5, |rd| Ok((ExclusionReason::read(rd)?, rd.u32()?)))?;
        if !excluded.windows(2).all(|w| w[0] <= w[1]) {
            return Err(SchemaError::InvalidEncoding);
        }
        let precision = r.opt(PrecisionAudit::read)?;
        Ok(Self {
            object,
            enumerated,
            eligible,
            uniquely_linked,
            ambiguous,
            unmatched,
            excluded,
            precision,
        })
    }
}

/// Complete §12.5 projection receipt binding request, twin version, evidence cut,
/// inputs, taint, colour floor, staleness, counts, coverage, conservation, linkage,
/// disjoint [`TopologyLineage`], and coherence verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionReceipt {
    pub request: Sha256,
    pub twin_version: TwinVersion,
    pub snapshots: Vec<SnapshotId>,
    pub recipes: Vec<RecipeRef>,
    pub evidence_cut: EvidenceCutId,
    pub admitted_inputs: InputManifestRef,
    pub attestations: Vec<AttestationRef>,
    pub merkle_root: Sha256,
    pub taint: Taint,
    pub color_floor: EvidenceColour,
    pub staleness: Staleness,
    pub counts: Counts,
    pub coverage: CarrierCoverage,
    pub conservation: ConservationReport,
    pub det: Determinism,
    pub linkage: Vec<LinkageDenominators>,
    pub topology_lineage: TopologyLineage,
    pub coherence: CoherenceReceiptRef,
}

impl ProjectionReceipt {
    const TAG: &'static [u8] = b"frr.net.projection_receipt.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        wire::put_sha256(&mut out, self.request);
        self.twin_version.write(&mut out);
        let mut snaps = self.snapshots.clone();
        snaps.sort();
        snaps.dedup();
        wire::put_vec(&mut out, &snaps, |s, b| wire::put_snapshot(b, *s));
        let mut recipes = self.recipes.clone();
        recipes.sort();
        recipes.dedup();
        wire::put_vec(&mut out, &recipes, |r, b| {
            b.extend_from_slice(&r.to_bytes())
        });
        out.extend_from_slice(&self.evidence_cut.to_bytes());
        out.extend_from_slice(self.admitted_inputs.0.as_bytes());
        let mut atts = self.attestations.clone();
        atts.sort();
        atts.dedup();
        wire::put_vec(&mut out, &atts, |a, b| b.extend_from_slice(&a.to_bytes()));
        wire::put_sha256(&mut out, self.merkle_root);
        wire::put_taint(&mut out, &self.taint);
        wire::put_json_canonical(&mut out, &self.color_floor);
        self.staleness.write(&mut out);
        self.counts.write(&mut out);
        self.coverage.write(&mut out);
        self.conservation.write(&mut out);
        self.det.write(&mut out);
        wire::put_vec(&mut out, &self.linkage, LinkageDenominators::write);
        wire::put_bytes(&mut out, &self.topology_lineage.canonical_bytes());
        out.extend_from_slice(self.coherence.0.as_bytes());
        out
    }

    /// Normalize every set-valued vector field into its canonical sorted form.
    pub fn into_canonical(mut self) -> Self {
        self.snapshots.sort();
        self.snapshots.dedup();
        self.recipes.sort();
        self.recipes.dedup();
        self.attestations.sort();
        self.attestations.dedup();
        self.staleness.stale_sources.sort();
        self.coverage.uncovered.sort();
        self.coverage.overlaps.sort();
        for link in &mut self.linkage {
            link.excluded.sort();
        }
        if let TopologyLineage::RealAdjacency { snapshots } = &mut self.topology_lineage {
            snapshots.sort();
            snapshots.dedup();
        }
        self
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let request = r.sha256()?;
        let twin_version = TwinVersion::read(&mut r)?;
        let snapshots = r.vec(32, Reader::snapshot)?;
        if !snapshots.windows(2).all(|w| w[0] < w[1]) {
            return Err(SchemaError::InvalidEncoding);
        }
        let recipes = r.vec(36, |rd| Ok(RecipeRef::new(rd.digest()?, rd.u32()?)))?;
        if !recipes.windows(2).all(|w| w[0] < w[1]) {
            return Err(SchemaError::InvalidEncoding);
        }
        let evidence_cut = r.evidence_cut_id()?;
        let admitted_inputs = InputManifestRef(r.digest()?);
        let attestations = r.vec(36, |rd| Ok(AttestationRef::new(rd.digest()?, rd.u32()?)))?;
        if !attestations.windows(2).all(|w| w[0] < w[1]) {
            return Err(SchemaError::InvalidEncoding);
        }
        let merkle_root = r.sha256()?;
        let taint = r.taint()?;
        let color_floor = r.json_canonical()?;
        let staleness = Staleness::read(&mut r)?;
        let counts = Counts::read(&mut r)?;
        let coverage = CarrierCoverage::read(&mut r)?;
        let conservation = ConservationReport::read(&mut r)?;
        let det = Determinism::read(&mut r)?;
        let linkage = r.vec(1, LinkageDenominators::read)?;
        let lineage_bytes = r.bytes()?;
        let topology_lineage = TopologyLineage::from_bytes(lineage_bytes)?;
        let coherence = CoherenceReceiptRef(r.digest()?);
        r.finish()?;
        Ok(Self {
            request,
            twin_version,
            snapshots,
            recipes,
            evidence_cut,
            admitted_inputs,
            attestations,
            merkle_root,
            taint,
            color_floor,
            staleness,
            counts,
            coverage,
            conservation,
            det,
            linkage,
            topology_lineage,
            coherence,
        })
    }

    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}

/// Pure Roadbed claim-ledger container (§12.5, OR2-01).
/// Append-only admission, A3 valid-time lint, and evidence-cut reads are
/// supplied by `frr-net` (BD-0036) via trait implementations on this type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledger {
    claims: BTreeMap<ClaimId, NetClaim>,
    lineage: Vec<LineageEvent>,
    version: TwinVersion,
}

impl Ledger {
    const TAG: &'static [u8] = b"frr.net.ledger.v1\0";

    pub fn empty(root: ContentHash) -> Self {
        Self {
            claims: BTreeMap::new(),
            lineage: Vec::new(),
            version: TwinVersion { seq: 0, root },
        }
    }

    pub fn from_parts(
        claims: BTreeMap<ClaimId, NetClaim>,
        lineage: Vec<LineageEvent>,
        version: TwinVersion,
    ) -> Self {
        Self {
            claims,
            lineage,
            version,
        }
    }

    pub fn claims_map(&self) -> &BTreeMap<ClaimId, NetClaim> {
        &self.claims
    }

    pub fn claims_map_mut(&mut self) -> &mut BTreeMap<ClaimId, NetClaim> {
        &mut self.claims
    }

    pub fn lineage(&self) -> &[LineageEvent] {
        &self.lineage
    }

    pub fn lineage_mut(&mut self) -> &mut Vec<LineageEvent> {
        &mut self.lineage
    }

    pub const fn version(&self) -> TwinVersion {
        self.version
    }

    pub fn set_version(&mut self, version: TwinVersion) {
        self.version = version;
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        wire::put_map(
            &mut out,
            &self.claims,
            |cid, b| b.extend_from_slice(&cid.to_bytes()),
            NetClaim::write,
        );
        wire::put_vec(&mut out, &self.lineage, LineageEvent::write);
        self.version.write(&mut out);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let claims = r.map(32, Reader::claim_id, NetClaim::read)?;
        let lineage = r.vec(1, LineageEvent::read)?;
        let version = TwinVersion::read(&mut r)?;
        r.finish()?;
        Ok(Self {
            claims,
            lineage,
            version,
        })
    }
}

/// Pure projector contract implemented by `frr-net` (BD-0036) and generated-world
/// projectors (§12.5).
pub trait Projector {
    fn project(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
    ) -> Result<(Graph, ProjectionReceipt), Box<Refusal>>;
}

// ------------------------------------------------------------ Capital overlays (§12.5)

/// Stable logical key inside one [`InfraSpec`] (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProposalKey(pub u32);

/// Endpoint attachment of a proposed span or unit (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProposedEnd {
    Existing(PointRef),
    Proposed(ProposalKey),
}

impl ProposedEnd {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Existing(pt) => {
                out.push(0);
                pt.write(out);
            }
            Self::Proposed(key) => {
                out.push(1);
                wire::put_u32(out, key.0);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Existing(PointRef::read(r)?)),
            1 => Ok(Self::Proposed(ProposalKey(r.u32()?))),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProposedSpan {
    pub key: ProposalKey,
    pub from: ProposedEnd,
    pub to: ProposedEnd,
    pub length: Mm,
    pub track: TrackSlot,
    pub design: ContentHash,
}

impl ProposedSpan {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_u32(out, self.key.0);
        self.from.write(out);
        self.to.write(out);
        wire::put_u64(out, self.length.get());
        self.track.write(out);
        out.extend_from_slice(self.design.as_bytes());
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            key: ProposalKey(r.u32()?),
            from: ProposedEnd::read(r)?,
            to: ProposedEnd::read(r)?,
            length: Mm::new(r.u64()?),
            track: TrackSlot::read(r)?,
            design: r.digest()?,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnitKind {
    Turnout,
    Crossover,
    Signal,
    Bridge,
    YardTrack,
}

impl UnitKind {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.push(match self {
            Self::Turnout => 0,
            Self::Crossover => 1,
            Self::Signal => 2,
            Self::Bridge => 3,
            Self::YardTrack => 4,
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Turnout),
            1 => Ok(Self::Crossover),
            2 => Ok(Self::Signal),
            3 => Ok(Self::Bridge),
            4 => Ok(Self::YardTrack),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProposedUnit {
    pub key: ProposalKey,
    pub kind: UnitKind,
    pub at: ProposedEnd,
}

impl ProposedUnit {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_u32(out, self.key.0);
        self.kind.write(out);
        self.at.write(out);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            key: ProposalKey(r.u32()?),
            kind: UnitKind::read(r)?,
            at: ProposedEnd::read(r)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProposedRight {
    pub holder: PartyId,
    pub grantor: Option<PartyId>,
    pub kind: RightKind,
    pub proposed: Vec<ProposalKey>,
    pub existing: Vec<SpanRef>,
    pub restrictions: Vec<Restriction>,
}

impl ProposedRight {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.holder.to_bytes());
        wire::put_opt(out, self.grantor.as_ref(), |p, b| {
            b.extend_from_slice(&p.to_bytes());
        });
        self.kind.write(out);
        wire::put_vec(out, &self.proposed, |k, b| wire::put_u32(b, k.0));
        wire::put_vec(out, &self.existing, |s, b| s.write(b));
        wire::put_vec(out, &self.restrictions, Restriction::write);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            holder: r.party_id()?,
            grantor: r.opt(Reader::party_id)?,
            kind: RightKind::read(r)?,
            proposed: r.vec(4, |rd| Ok(ProposalKey(rd.u32()?)))?,
            existing: r.vec(66, SpanRef::read)?,
            restrictions: r.vec(1, Restriction::read)?,
        })
    }
}

/// Dated capital-project proposal overlaid on a pinned [`ProjectionReceipt`].
/// Never writes the ledger, mints no ledger `LinkId`, never enters `ViewMode::Record` (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfraSpec {
    pub base: ContentHash,
    pub project: CapitalProjectRef,
    pub spans: Vec<ProposedSpan>,
    pub units: Vec<ProposedUnit>,
    pub rights: Vec<ProposedRight>,
    pub in_service: CivilDate,
}

impl InfraSpec {
    const TAG: &'static [u8] = b"frr.net.infra_spec.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        out.extend_from_slice(self.base.as_bytes());
        out.extend_from_slice(&self.project.to_bytes());
        wire::put_vec(&mut out, &self.spans, ProposedSpan::write);
        wire::put_vec(&mut out, &self.units, ProposedUnit::write);
        wire::put_vec(&mut out, &self.rights, ProposedRight::write);
        wire::put_civil_date(&mut out, self.in_service);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let base = r.digest()?;
        let project = r.capital_project_ref()?;
        let spans = r.vec(1, ProposedSpan::read)?;
        let units = r.vec(1, ProposedUnit::read)?;
        let rights = r.vec(1, ProposedRight::read)?;
        let in_service = r.civil_date()?;
        r.finish()?;
        Ok(Self {
            base,
            project,
            spans,
            units,
            rights,
            in_service,
        })
    }

    pub fn spec_ref(&self) -> InfraSpecRef {
        InfraSpecRef(ContentHash::hash(&self.canonical_bytes()))
    }
}

/// Result of applying an [`InfraSpec`] to a pinned `(Graph, ProjectionReceipt)` (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlaidProjection {
    pub graph: Graph,
    pub base: ContentHash,
    pub overlay: InfraSpecRef,
}

impl OverlaidProjection {
    const TAG: &'static [u8] = b"frr.net.overlaid_projection.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        wire::put_bytes(&mut out, &self.graph.canonical_bytes());
        out.extend_from_slice(self.base.as_bytes());
        out.extend_from_slice(self.overlay.0.as_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let graph = Graph::from_bytes(r.bytes()?)?;
        let base = r.digest()?;
        let overlay = InfraSpecRef(r.digest()?);
        r.finish()?;
        Ok(Self {
            graph,
            base,
            overlay,
        })
    }
}

/// Capital-overlay application contract (consumer behavior in BD-0199; §12.5).
pub trait Overlay {
    fn apply(
        &self,
        base: &(Graph, ProjectionReceipt),
        spec: &InfraSpec,
    ) -> Result<OverlaidProjection, Box<Refusal>>;
}
