//! Four-clock network time records and `NetClaim` / `Realized<T>` boundary types
//! (§12.5, C-B1-01, PO-NET-5, BD-0327).
//!
//! - [`NetClaim`] exposes `color`, `state`, and `taint` read-only (computed by
//!   Gauge/Roadbed; never written by a recipe).
//! - [`Realized<T>`] has deliberately NO `From` conversion into [`NetClaim`]
//!   (`PO-NET-5` type-level enforcement, BD-0327 case 9).

use frr_claim::{
    Additivity, CanonicalQuantity, ClaimValue, EvidenceClass, EvidenceColour, KnowledgeState,
    Provenance, Support, ValidWindow,
};
use frr_core::{
    ContentHash,
    ids::ClaimId,
    key::PartyId,
    lane::{LicenceLane, SrcId, Taint},
    time::{CivilDate, UtcMillis, witness::RecordStamp},
};
use serde::{Deserialize, Serialize};

use crate::{
    AnchorId, LrsId, PointRef, ReleaseId, SchemaError, SpanRef,
    rights::{FacilityId, RightId},
    wire::{self, Reader},
};

macro_rules! digest_handle {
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

digest_handle!(
    /// Content-addressed reference to a governing instrument (STB/CTA decision, concession title).
    InstrumentRef
);
digest_handle!(
    /// Content address of a dated territorial definition. Distinct from a display name.
    #[derive(Serialize, Deserialize)]
    #[serde(transparent)]
    RegionRef
);
digest_handle!(
    /// Content-addressed reference to a registered reporting-lag characterization.
    LagBoundId
);
digest_handle!(
    /// Content-addressed reference to a source contract establishing observation witness semantics.
    SourceContractRef
);

/// Half-open UTC-millisecond observation interval `[start, end]` with `start <= end` (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Interval {
    pub start: UtcMillis,
    pub end: UtcMillis,
}

impl Interval {
    pub fn new(start: UtcMillis, end: UtcMillis) -> Result<Self, SchemaError> {
        if start > end {
            return Err(SchemaError::InvalidInterval);
        }
        Ok(Self { start, end })
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_utc_millis(out, self.start);
        wire::put_utc_millis(out, self.end);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Self::new(r.utc_millis()?, r.utc_millis()?)
    }
}

/// Dated observation witness for one persistent state under a source contract (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObsWitness {
    pub window: Interval,
    pub claim: ClaimId,
    pub contract: SourceContractRef,
}

impl ObsWitness {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        self.window.write(out);
        out.extend_from_slice(&self.claim.to_bytes());
        out.extend_from_slice(self.contract.0.as_bytes());
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            window: Interval::read(r)?,
            claim: r.claim_id()?,
            contract: SourceContractRef(r.digest()?),
        })
    }
}

/// Basis supporting one endpoint of a [`ValidSpan`] (C-B1-01, §12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ValidBasis {
    Instrument(InstrumentRef),
    LagBounded {
        old: ObsWitness,
        new: ObsWitness,
        lag: LagBoundId,
    },
    AssertedCurrent {
        new: ObsWitness,
    },
    Unknown,
}

impl ValidBasis {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Instrument(iref) => {
                out.push(0);
                out.extend_from_slice(iref.0.as_bytes());
            }
            Self::LagBounded { old, new, lag } => {
                out.push(1);
                old.write(out);
                new.write(out);
                out.extend_from_slice(lag.0.as_bytes());
            }
            Self::AssertedCurrent { new } => {
                out.push(2);
                new.write(out);
            }
            Self::Unknown => out.push(3),
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Instrument(InstrumentRef(r.digest()?))),
            1 => Ok(Self::LagBounded {
                old: ObsWitness::read(r)?,
                new: ObsWitness::read(r)?,
                lag: LagBoundId(r.digest()?),
            }),
            2 => Ok(Self::AssertedCurrent {
                new: ObsWitness::read(r)?,
            }),
            3 => Ok(Self::Unknown),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Valid-time span with an independent basis per endpoint (§12.5, r6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ValidSpan {
    pub window: ValidWindow,
    pub start_basis: ValidBasis,
    pub end_basis: ValidBasis,
}

impl ValidSpan {
    const TAG: &'static [u8] = b"frr.net.valid_span.v1\0";

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_valid_window(out, self.window);
        self.start_basis.write(out);
        self.end_basis.write(out);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            window: r.valid_window()?,
            start_basis: ValidBasis::read(r)?,
            end_basis: ValidBasis::read(r)?,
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

/// Publication bracket and retrieval custody metadata — the sole home for
/// publication brackets (§12.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FirstKnown {
    pub last_without: Option<ReleaseId>,
    pub first_with: ReleaseId,
    pub retrieved_at: UtcMillis,
    pub reconstructed: bool,
}

impl FirstKnown {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_opt(out, self.last_without.as_ref(), ReleaseId::write);
        self.first_with.write(out);
        wire::put_utc_millis(out, self.retrieved_at);
        wire::put_bool(out, self.reconstructed);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            last_without: r.opt(ReleaseId::read)?,
            first_with: ReleaseId::read(r)?,
            retrieved_at: r.utc_millis()?,
            reconstructed: r.bool()?,
        })
    }
}

/// Four-clock timestamp bundle for a Roadbed claim (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetTime {
    pub valid: ValidSpan,
    pub first_known: FirstKnown,
    pub published: Option<CivilDate>,
    pub recorded: RecordStamp,
}

impl NetTime {
    const TAG: &'static [u8] = b"frr.net.time.v1\0";

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        self.valid.write(out);
        self.first_known.write(out);
        wire::put_opt(out, self.published.as_ref(), |d, b| {
            wire::put_civil_date(b, *d)
        });
        wire::put_record_stamp(out, self.recorded);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            valid: ValidSpan::read(r)?,
            first_known: FirstKnown::read(r)?,
            published: r.opt(Reader::civil_date)?,
            recorded: r.record_stamp()?,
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

/// Classification of observed physical/rights change for reporting lag (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ChangeKind {
    OwnerChange,
    RightsChange,
    StatusChange,
    NewArc,
}

impl ChangeKind {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.push(match self {
            Self::OwnerChange => 0,
            Self::RightsChange => 1,
            Self::StatusChange => 2,
            Self::NewArc => 3,
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::OwnerChange),
            1 => Ok(Self::RightsChange),
            2 => Ok(Self::StatusChange),
            3 => Ok(Self::NewArc),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Distinction between a justified enclosing lag bound and a statistical estimate (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LagAssurance {
    Enclosing {
        justification: ClaimId,
    },
    StatisticalEstimate {
        quantile_milli: u16,
        n: u32,
        censored: u32,
    },
}

impl LagAssurance {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Enclosing { justification } => {
                out.push(0);
                out.extend_from_slice(&justification.to_bytes());
            }
            Self::StatisticalEstimate {
                quantile_milli,
                n,
                censored,
            } => {
                out.push(1);
                wire::put_u16(out, *quantile_milli);
                wire::put_u32(out, *n);
                wire::put_u32(out, *censored);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Enclosing {
                justification: r.claim_id()?,
            }),
            1 => Ok(Self::StatisticalEstimate {
                quantile_milli: r.u16()?,
                n: r.u32()?,
                censored: r.u32()?,
            }),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Reporting-lag characterization per `(source, change kind)` (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LagBound {
    pub id: LagBoundId,
    pub source: SrcId,
    pub change: ChangeKind,
    pub pairs: u32,
    pub bound_days: u32,
    pub assurance: LagAssurance,
    pub study: ClaimId,
}

impl LagBound {
    const TAG: &'static [u8] = b"frr.net.lag_bound.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        out.extend_from_slice(self.id.0.as_bytes());
        wire::put_src_id(&mut out, &self.source);
        self.change.write(&mut out);
        wire::put_u32(&mut out, self.pairs);
        wire::put_u32(&mut out, self.bound_days);
        self.assurance.write(&mut out);
        out.extend_from_slice(&self.study.to_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let id = LagBoundId(r.digest()?);
        let source = r.src_id()?;
        let change = ChangeKind::read(&mut r)?;
        let pairs = r.u32()?;
        let bound_days = r.u32()?;
        let assurance = LagAssurance::read(&mut r)?;
        let study = r.claim_id()?;
        r.finish()?;
        Ok(Self {
            id,
            source,
            change,
            pairs,
            bound_days,
            assurance,
            study,
        })
    }
}

/// Reporting month `1..=12` (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YearMonth {
    year: u16,
    month: u8,
}

impl YearMonth {
    pub fn new(year: u16, month: u8) -> Result<Self, SchemaError> {
        if !(1..=12).contains(&month) {
            return Err(SchemaError::InvalidEncoding);
        }
        Ok(Self { year, month })
    }

    pub const fn year(self) -> u16 {
        self.year
    }

    pub const fn month(self) -> u8 {
        self.month
    }

    pub(crate) fn write(self, out: &mut Vec<u8>) {
        wire::put_u16(out, self.year);
        out.push(self.month);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Self::new(r.u16()?, r.byte()?)
    }
}

/// Aggregate reporting support domains (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AggSupport {
    CountyPartyMonth {
        fips: u32,
        party: PartyId,
        month: YearMonth,
    },
    CarrierYear {
        party: PartyId,
        year: u16,
    },
    StatePartyYear {
        state: u8,
        party: PartyId,
        year: u16,
    },
    BeaRegionPair(u16, u16),
    Subdivision(LrsId),
}

impl AggSupport {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::CountyPartyMonth { fips, party, month } => {
                out.push(0);
                wire::put_u32(out, *fips);
                out.extend_from_slice(&party.to_bytes());
                month.write(out);
            }
            Self::CarrierYear { party, year } => {
                out.push(1);
                out.extend_from_slice(&party.to_bytes());
                wire::put_u16(out, *year);
            }
            Self::StatePartyYear { state, party, year } => {
                out.push(2);
                out.push(*state);
                out.extend_from_slice(&party.to_bytes());
                wire::put_u16(out, *year);
            }
            Self::BeaRegionPair(a, b) => {
                out.push(3);
                wire::put_u16(out, *a);
                wire::put_u16(out, *b);
            }
            Self::Subdivision(lrs) => {
                out.push(4);
                out.extend_from_slice(&lrs.to_bytes());
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::CountyPartyMonth {
                fips: r.u32()?,
                party: r.party_id()?,
                month: YearMonth::read(r)?,
            }),
            1 => Ok(Self::CarrierYear {
                party: r.party_id()?,
                year: r.u16()?,
            }),
            2 => Ok(Self::StatePartyYear {
                state: r.byte()?,
                party: r.party_id()?,
                year: r.u16()?,
            }),
            3 => Ok(Self::BeaRegionPair(r.u16()?, r.u16()?)),
            4 => Ok(Self::Subdivision(LrsId::from_bytes(r.array::<16>()?))),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Subject addressed by a Roadbed [`NetClaim`] (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    Span(SpanRef),
    Point(PointRef),
    Anchor(AnchorId),
    Facility(FacilityId),
    Party(PartyId),
    Right(RightId),
    Lrs(LrsId),
    Aggregate(AggSupport),
}

impl Subject {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Span(s) => {
                out.push(0);
                s.write(out);
            }
            Self::Point(p) => {
                out.push(1);
                p.write(out);
            }
            Self::Anchor(a) => {
                out.push(2);
                out.extend_from_slice(&a.to_bytes());
            }
            Self::Facility(f) => {
                out.push(3);
                out.extend_from_slice(&f.to_bytes());
            }
            Self::Party(p) => {
                out.push(4);
                out.extend_from_slice(&p.to_bytes());
            }
            Self::Right(r) => {
                out.push(5);
                out.extend_from_slice(&r.to_bytes());
            }
            Self::Lrs(l) => {
                out.push(6);
                out.extend_from_slice(&l.to_bytes());
            }
            Self::Aggregate(agg) => {
                out.push(7);
                agg.write(out);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Span(SpanRef::read(r)?)),
            1 => Ok(Self::Point(PointRef::read(r)?)),
            2 => Ok(Self::Anchor(AnchorId::from_bytes(r.array::<16>()?))),
            3 => Ok(Self::Facility(FacilityId::new(r.u128()?))),
            4 => Ok(Self::Party(r.party_id()?)),
            5 => Ok(Self::Right(RightId::new(r.u128()?))),
            6 => Ok(Self::Lrs(LrsId::from_bytes(r.array::<16>()?))),
            7 => Ok(Self::Aggregate(AggSupport::read(r)?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Canonical attribute key name addressed by [`NetClaim`] and `AttrSet` (§12.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AttrKey(String);

impl AttrKey {
    pub fn new(name: impl Into<String>) -> Result<Self, SchemaError> {
        let s = name.into();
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

/// Waybill admissibility status carried by [`NetClaim`] (§11.3, §12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Admissibility {
    Admitted(LicenceLane),
    Quarantined { reason: String },
    Rejected { reason: String },
}

impl Admissibility {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Admitted(lane) => {
                out.push(0);
                wire::put_licence_lane(out, *lane);
            }
            Self::Quarantined { reason } => {
                out.push(1);
                wire::put_str(out, reason);
            }
            Self::Rejected { reason } => {
                out.push(2);
                wire::put_str(out, reason);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Admitted(r.licence_lane()?)),
            1 => Ok(Self::Quarantined {
                reason: r.string()?,
            }),
            2 => Ok(Self::Rejected {
                reason: r.string()?,
            }),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Canonical Roadbed claim scalar/value payload (zero floats, zero money; `ID-40`, `MF-1`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum NetValue {
    Uint(u64),
    Int(i64),
    Mm(u64),
    Bool(bool),
    Text(String),
    Hash(ContentHash),
}

impl CanonicalQuantity for NetValue {
    fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Uint(v) => {
                out.push(0);
                wire::put_u64(out, *v);
            }
            Self::Int(v) => {
                out.push(1);
                wire::put_i64(out, *v);
            }
            Self::Mm(v) => {
                out.push(2);
                wire::put_u64(out, *v);
            }
            Self::Bool(v) => {
                out.push(3);
                wire::put_bool(out, *v);
            }
            Self::Text(s) => {
                out.push(4);
                wire::put_str(out, s);
            }
            Self::Hash(h) => {
                out.push(5);
                out.extend_from_slice(h.as_bytes());
            }
        }
    }

    fn proj_scalar_i128(&self) -> i128 {
        match self {
            Self::Uint(v) | Self::Mm(v) => i128::from(*v),
            Self::Int(v) => i128::from(*v),
            Self::Bool(v) => i128::from(u8::from(*v)),
            Self::Text(s) => i128::try_from(s.len()).unwrap_or(0),
            Self::Hash(_) => 0,
        }
    }
}

/// Roadbed claim record (§12.5).
///
/// `color`, `state`, and `taint` are COMPUTED (§8, `LIC-3`) and deliberately
/// exposed read-only with no public setters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetClaim {
    pub id: ClaimId,
    pub subject: Subject,
    pub attr: AttrKey,
    pub value: ClaimValue<NetValue>,
    pub support: Support,
    pub additivity: Additivity,
    pub evidence: EvidenceClass,
    color: EvidenceColour,
    state: KnowledgeState,
    taint: Taint,
    pub admissibility: Admissibility,
    pub time: NetTime,
    pub provenance: Provenance,
    pub supersedes: Option<ClaimId>,
}

/// Inputs required to construct a [`NetClaim`] while keeping computed
/// `color`, `state`, and `taint` read-only after creation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetClaimSpec {
    pub id: ClaimId,
    pub subject: Subject,
    pub attr: AttrKey,
    pub value: ClaimValue<NetValue>,
    pub support: Support,
    pub additivity: Additivity,
    pub evidence: EvidenceClass,
    pub color: EvidenceColour,
    pub state: KnowledgeState,
    pub taint: Taint,
    pub admissibility: Admissibility,
    pub time: NetTime,
    pub provenance: Provenance,
    pub supersedes: Option<ClaimId>,
}

impl NetClaim {
    const TAG: &'static [u8] = b"frr.net.claim.v1\0";

    /// Construct a [`NetClaim`] from validated Gauge-computed fields.
    pub fn from_computed(spec: NetClaimSpec) -> Self {
        Self {
            id: spec.id,
            subject: spec.subject,
            attr: spec.attr,
            value: spec.value,
            support: spec.support,
            additivity: spec.additivity,
            evidence: spec.evidence,
            color: spec.color,
            state: spec.state,
            taint: spec.taint,
            admissibility: spec.admissibility,
            time: spec.time,
            provenance: spec.provenance,
            supersedes: spec.supersedes,
        }
    }

    pub const fn color(&self) -> EvidenceColour {
        self.color
    }

    pub fn state(&self) -> &KnowledgeState {
        &self.state
    }

    pub fn taint(&self) -> &Taint {
        &self.taint
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.id.to_bytes());
        self.subject.write(out);
        self.attr.write(out);
        wire::put_json_canonical(out, &self.value);
        wire::put_json_canonical(out, &self.support);
        wire::put_json_canonical(out, &self.additivity);
        wire::put_json_canonical(out, &self.evidence);
        wire::put_json_canonical(out, &self.color);
        wire::put_json_canonical(out, &self.state);
        wire::put_taint(out, &self.taint);
        self.admissibility.write(out);
        self.time.write(out);
        wire::put_json_canonical(out, &self.provenance);
        wire::put_opt(out, self.supersedes.as_ref(), |cid, b| {
            b.extend_from_slice(&cid.to_bytes());
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            id: r.claim_id()?,
            subject: Subject::read(r)?,
            attr: AttrKey::read(r)?,
            value: r.json_canonical()?,
            support: r.json_canonical()?,
            additivity: r.json_canonical()?,
            evidence: r.json_canonical()?,
            color: r.json_canonical()?,
            state: r.json_canonical()?,
            taint: r.taint()?,
            admissibility: Admissibility::read(r)?,
            time: NetTime::read(r)?,
            provenance: r.json_canonical()?,
            supersedes: r.opt(Reader::claim_id)?,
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

    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}

/// Realized synthetic/posterior sample value (§13, `PO-NET-5`).
///
/// Deliberately implements NO `From<Realized<T>>` into [`NetClaim`] so
/// simulated realizations can never leak into the Roadbed claim ledger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Realized<T> {
    pub realization_index: u32,
    pub spec_hash: ContentHash,
    pub value: T,
}

impl<T> Realized<T> {
    pub const fn new(realization_index: u32, spec_hash: ContentHash, value: T) -> Self {
        Self {
            realization_index,
            spec_hash,
            value,
        }
    }
}
