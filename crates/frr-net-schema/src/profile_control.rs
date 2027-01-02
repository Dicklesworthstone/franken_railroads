//! Rail-profile records (§12.7, DR OP-01) and §13.8 control-state types
//! (OR1-09, BD-0327).
//!
//! Homed in `frr-net-schema` so the kernel and generated worlds consume
//! [`RailProfile`], [`ProfileDigest`], [`Step`], and [`ControlState`] without
//! pulling `frr-net`, `frr-infer`, or BD-0305 into the rule-34 closure.

use frr_claim::{MethodCardId, ValidWindow};
use frr_core::{
    ContentHash,
    ids::ClaimId,
    key::{AssetId, Sha256, SnapshotId},
    refusal::RefusalCode,
};

use crate::{
    Measure, SchemaError, SpanRef,
    wire::{self, Reader},
};

/// Piecewise-constant step `[s0, s1)` along a versioned span (§13.8, §12.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step<T> {
    pub s0: Measure,
    pub s1: Measure,
    pub value: T,
}

impl<T> Step<T> {
    pub fn new(s0: Measure, s1: Measure, value: T) -> Result<Self, SchemaError> {
        match (s0, s1) {
            (Measure::Linear { s: a }, Measure::Linear { s: b }) if a < b => {
                Ok(Self { s0, s1, value })
            }
            (Measure::Circular { s: a, period: pa }, Measure::Circular { s: b, period: pb })
                if pa == pb && pa.get() > 0 && a < pa && b <= pa && a != b =>
            {
                Ok(Self { s0, s1, value })
            }
            _ => Err(SchemaError::InvalidInterval),
        }
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>, fv: impl FnOnce(&T, &mut Vec<u8>)) {
        self.s0.write(out);
        self.s1.write(out);
        fv(&self.value, out);
    }

    pub(crate) fn read<'a>(
        r: &mut Reader<'a>,
        fv: impl FnOnce(&mut Reader<'a>) -> Result<T, SchemaError>,
    ) -> Result<Self, SchemaError> {
        let s0 = Measure::read(r)?;
        let s1 = Measure::read(r)?;
        let value = fv(r)?;
        Self::new(s0, s1, value)
    }
}

/// Vertical datum carried by a [`RailProfile`] (§12.7). Mixing two distinct
/// datums without a registered transform is refused with `RC-106`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VerticalDatum {
    Navd88,
    Cgvd2013,
    Cgvd28,
    Other(String),
}

impl VerticalDatum {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Navd88 => out.push(0),
            Self::Cgvd2013 => out.push(1),
            Self::Cgvd28 => out.push(2),
            Self::Other(name) => {
                out.push(3);
                wire::put_str(out, name);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Navd88),
            1 => Ok(Self::Cgvd2013),
            2 => Ok(Self::Cgvd28),
            3 => Ok(Self::Other(r.string()?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Validate joining two vertical datums against registered vertical transforms.
/// Returns `Err(RefusalCode::RC_106)` when datums differ and no registered
/// transform covers the pair (`BD-0327` case 10).
pub fn validate_datum_join(
    left: &VerticalDatum,
    right: &VerticalDatum,
    registered_transforms: &[(VerticalDatum, VerticalDatum)],
) -> Result<(), RefusalCode> {
    if left == right {
        return Ok(());
    }
    let allowed = registered_transforms
        .iter()
        .any(|(a, b)| (a == left && b == right) || (a == right && b == left));
    if allowed {
        Ok(())
    } else {
        Err(RefusalCode::RC_106)
    }
}

/// Spatially correlated vertical profile error model (§12.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CorrelatedError {
    pub sd_mm: u32,
    pub correlation_length_m: u32,
}

impl CorrelatedError {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_u32(out, self.sd_mm);
        wire::put_u32(out, self.correlation_length_m);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            sd_mm: r.u32()?,
            correlation_length_m: r.u32()?,
        })
    }
}

/// Track-carrying structure classification (§12.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StructureKind {
    Bridge,
    Tunnel,
    Culvert,
    Unknown,
}

impl StructureKind {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.push(match self {
            Self::Bridge => 0,
            Self::Tunnel => 1,
            Self::Culvert => 2,
            Self::Unknown => 3,
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Bridge),
            1 => Ok(Self::Tunnel),
            2 => Ok(Self::Culvert),
            3 => Ok(Self::Unknown),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Identity of one non-overlapping structure interval on a versioned span (§12.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructureIntervalRef {
    pub span: SpanRef,
    pub s0: Measure,
    pub s1: Measure,
}

impl StructureIntervalRef {
    pub fn new(span: SpanRef, s0: Measure, s1: Measure) -> Result<Self, SchemaError> {
        match (s0, s1) {
            (Measure::Linear { s: a }, Measure::Linear { s: b }) if a < b => {
                Ok(Self { span, s0, s1 })
            }
            (Measure::Circular { s: a, period: pa }, Measure::Circular { s: b, period: pb })
                if pa == pb && pa.get() > 0 && a < pa && b <= pa && a != b =>
            {
                Ok(Self { span, s0, s1 })
            }
            _ => Err(SchemaError::InvalidInterval),
        }
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        self.span.write(out);
        self.s0.write(out);
        self.s1.write(out);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        let span = SpanRef::read(r)?;
        let s0 = Measure::read(r)?;
        let s1 = Measure::read(r)?;
        Self::new(span, s0, s1)
    }
}

/// Track-carrying structure interval on a [`RailProfile`] (§12.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructureInterval {
    pub key: StructureIntervalRef,
    pub kind: StructureKind,
    pub asset: Option<AssetId>,
    pub evidence: Vec<ClaimId>,
    pub constraint: Option<ContentHash>,
}

impl StructureInterval {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        self.key.write(out);
        self.kind.write(out);
        wire::put_opt(out, self.asset.as_ref(), |a, b| {
            b.extend_from_slice(&a.to_bytes());
        });
        wire::put_vec(out, &self.evidence, |c, b| {
            b.extend_from_slice(&c.to_bytes());
        });
        wire::put_opt(out, self.constraint.as_ref(), |h, b| {
            b.extend_from_slice(h.as_bytes());
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            key: StructureIntervalRef::read(r)?,
            kind: StructureKind::read(r)?,
            asset: r.opt(Reader::asset_id)?,
            evidence: r.vec(32, Reader::claim_id)?,
            constraint: r.opt(Reader::digest)?,
        })
    }
}

/// Support classification along a [`RailProfile`] interval (§12.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileSupport {
    AtGrade { alignment_tol_mm: u32 },
    Structure(Box<StructureInterval>),
    Unsupported { reason: String },
}

/// What a grade value rests on (§15.13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradeSupport {
    /// Reconstructed rail grade. The method and smoothing scale are D3's own,
    /// carried unchanged from the `RailProfile`.
    Reconstructed {
        method: MethodCardId,
        smoothing_m: u32,
    },
    /// No admitted rail grade here, such as terrain-only grade on a structure.
    /// `structure` is the §12.7 key of the structure interval, when there is one.
    UnsupportedInterval {
        structure: Option<StructureIntervalRef>,
    },
}

impl GradeSupport {
    /// D3 §12.7's mapping (CO7-I2-3 (b)). `AtGrade`, and `Structure` with a
    /// `constraint`, are reconstructed. `Unsupported`, and `Structure` without
    /// a constraint, are unsupported intervals.
    pub fn from_profile(support: &ProfileSupport, method: MethodCardId, smoothing_m: u32) -> Self {
        match support {
            ProfileSupport::AtGrade { .. } => Self::Reconstructed {
                method,
                smoothing_m,
            },
            ProfileSupport::Structure(interval) if interval.constraint.is_some() => {
                Self::Reconstructed {
                    method,
                    smoothing_m,
                }
            }
            ProfileSupport::Structure(interval) => Self::UnsupportedInterval {
                structure: Some(interval.key),
            },
            ProfileSupport::Unsupported { .. } => Self::UnsupportedInterval { structure: None },
        }
    }

    pub const fn is_reconstructed(&self) -> bool {
        matches!(self, Self::Reconstructed { .. })
    }
}

impl ProfileSupport {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::AtGrade { alignment_tol_mm } => {
                out.push(0);
                wire::put_u32(out, *alignment_tol_mm);
            }
            Self::Structure(si) => {
                out.push(1);
                si.write(out);
            }
            Self::Unsupported { reason } => {
                out.push(2);
                wire::put_str(out, reason);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::AtGrade {
                alignment_tol_mm: r.u32()?,
            }),
            1 => Ok(Self::Structure(Box::new(StructureInterval::read(r)?))),
            2 => Ok(Self::Unsupported {
                reason: r.string()?,
            }),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Content-addressed BLAKE3 digest of a canonical [`RailProfile`] encoding
/// with domain tag `frr.rail-profile.v1` (OR1-09, §12.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProfileDigest(pub [u8; 32]);

impl ProfileDigest {
    pub const DOMAIN_TAG: &'static [u8] = b"frr.rail-profile.v1";

    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub const fn to_content_hash(self) -> ContentHash {
        ContentHash::from_bytes(self.0)
    }
}

/// Rail vertical alignment and grade functional record (§12.7, DR OP-01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RailProfile {
    pub span: SpanRef,
    pub valid: ValidWindow,
    pub datum: VerticalDatum,
    pub support: Vec<Step<ProfileSupport>>,
    pub method: MethodCardId,
    pub smoothing_m: u32,
    pub error: CorrelatedError,
    pub elevations: ContentHash,
    pub grade: ContentHash,
    pub inputs: Vec<SnapshotId>,
}

impl RailProfile {
    const TAG: &'static [u8] = b"frr.rail-profile.v1\0";

    /// Validate that joining `self` with `other` uses a registered vertical datum
    /// transform (`RC-106` when unregistered, `BD-0327` case 10).
    pub fn validate_join_datum(
        &self,
        other: &Self,
        registered_transforms: &[(VerticalDatum, VerticalDatum)],
    ) -> Result<(), RefusalCode> {
        validate_datum_join(&self.datum, &other.datum, registered_transforms)
    }

    /// Normalize set-valued `inputs` into canonical sorted order.
    pub fn into_canonical(mut self) -> Self {
        self.inputs.sort();
        self.inputs.dedup();
        self
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        self.span.write(&mut out);
        wire::put_valid_window(&mut out, self.valid);
        self.datum.write(&mut out);
        wire::put_vec(&mut out, &self.support, |step, b| {
            step.write(b, ProfileSupport::write);
        });
        out.extend_from_slice(&self.method.to_bytes());
        wire::put_u32(&mut out, self.smoothing_m);
        self.error.write(&mut out);
        out.extend_from_slice(self.elevations.as_bytes());
        out.extend_from_slice(self.grade.as_bytes());
        let mut sorted_inputs = self.inputs.clone();
        sorted_inputs.sort();
        sorted_inputs.dedup();
        wire::put_vec(&mut out, &sorted_inputs, |snap, b| {
            wire::put_snapshot(b, *snap)
        });
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let span = SpanRef::read(&mut r)?;
        let valid = r.valid_window()?;
        let datum = VerticalDatum::read(&mut r)?;
        let support = r.vec(1, |rd| Step::read(rd, ProfileSupport::read))?;
        let method_digest = r.digest()?;
        let method_version = r.u32()?;
        let method = MethodCardId::new(method_digest, method_version);
        let smoothing_m = r.u32()?;
        let error = CorrelatedError::read(&mut r)?;
        let elevations = r.digest()?;
        let grade = r.digest()?;
        let inputs = r.vec(32, Reader::snapshot)?;
        if inputs.windows(2).any(|w| w[0] >= w[1]) {
            return Err(SchemaError::InvalidEncoding);
        }
        r.finish()?;
        Ok(Self {
            span,
            valid,
            datum,
            support,
            method,
            smoothing_m,
            error,
            elevations,
            grade,
            inputs,
        })
    }

    /// Compute the domain-separated BLAKE3 [`ProfileDigest`] (`frr.rail-profile.v1`).
    pub fn profile_digest(&self) -> ProfileDigest {
        let mut buf = ProfileDigest::DOMAIN_TAG.to_vec();
        buf.extend_from_slice(&self.canonical_bytes());
        ProfileDigest(*ContentHash::hash(&buf).as_bytes())
    }
}

// ------------------------------------------------------------ §13.8 ControlState family (OR1-09)

/// Content-addressed reference to a scoped rule receipt (e.g. PTC approval or
/// signal-withdrawal instrument; §13.8). This is SHA-256 over the canonical
/// Rule Book receipt, independent of the network's BLAKE3 object addresses.
///
/// ```compile_fail
/// use frr_net_schema::ScopedRuleReceiptRef;
/// let _ = ScopedRuleReceiptRef::new(frr_core::ContentHash::hash(b"rule"));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScopedRuleReceiptRef(pub Sha256);

impl ScopedRuleReceiptRef {
    pub const fn new(digest: Sha256) -> Self {
        Self(digest)
    }
}

/// Three-valued logic for enforcement/PTC attributes (§13.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tri {
    Yes,
    No,
    Unknown,
}

impl Tri {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.push(match self {
            Self::Yes => 0,
            Self::No => 1,
            Self::Unknown => 2,
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Yes),
            1 => Ok(Self::No),
            2 => Ok(Self::Unknown),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Positive Train Control installation, operational, and approval evidence (§13.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PtcEvidence {
    pub installed: Tri,
    pub operational: Tri,
    pub approved_for: Option<ScopedRuleReceiptRef>,
}

impl PtcEvidence {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        self.installed.write(out);
        self.operational.write(out);
        wire::put_opt(out, self.approved_for.as_ref(), |r, b| {
            b.extend_from_slice(&r.0.to_bytes());
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            installed: Tri::read(r)?,
            operational: Tri::read(r)?,
            approved_for: r.opt(|rd| Ok(ScopedRuleReceiptRef(rd.sha256()?)))?,
        })
    }
}

/// Train-control enforcement dimension (§13.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Enforcement {
    pub ptc: PtcEvidence,
    pub cab_ats_atc: Tri,
}

impl Enforcement {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        self.ptc.write(out);
        self.cab_ats_atc.write(out);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            ptc: PtcEvidence::read(r)?,
            cab_ats_atc: Tri::read(r)?,
        })
    }
}

/// Movement authority regime dimension (§13.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AuthorityRegime {
    SignalIndication,
    TrackWarrant,
    DirectTrafficControl,
    OccupancyControl,
    YardLimits,
    OtherDeclared(u16),
}

impl AuthorityRegime {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        match self {
            Self::SignalIndication => out.push(0),
            Self::TrackWarrant => out.push(1),
            Self::DirectTrafficControl => out.push(2),
            Self::OccupancyControl => out.push(3),
            Self::YardLimits => out.push(4),
            Self::OtherDeclared(code) => {
                out.push(5);
                wire::put_u16(out, code);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::SignalIndication),
            1 => Ok(Self::TrackWarrant),
            2 => Ok(Self::DirectTrafficControl),
            3 => Ok(Self::OccupancyControl),
            4 => Ok(Self::YardLimits),
            5 => Ok(Self::OtherDeclared(r.u16()?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Block occupancy protection dimension (§13.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BlockProtection {
    None,
    Automatic,
    Traffic,
    CabSignal,
}

impl BlockProtection {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.push(match self {
            Self::None => 0,
            Self::Automatic => 1,
            Self::Traffic => 2,
            Self::CabSignal => 3,
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::None),
            1 => Ok(Self::Automatic),
            2 => Ok(Self::Traffic),
            3 => Ok(Self::CabSignal),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Signal presentation dimension (§13.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SignalPresentation {
    None,
    Wayside,
    Cab,
    WaysideAndCab,
}

impl SignalPresentation {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.push(match self {
            Self::None => 0,
            Self::Wayside => 1,
            Self::Cab => 2,
            Self::WaysideAndCab => 3,
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::None),
            1 => Ok(Self::Wayside),
            2 => Ok(Self::Cab),
            3 => Ok(Self::WaysideAndCab),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Interlocking schema dimension (§13.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum InterlockingSchema {
    None,
    ControlledPoints,
    PlantsOnly,
    OtherDeclared(u16),
}

impl InterlockingSchema {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        match self {
            Self::None => out.push(0),
            Self::ControlledPoints => out.push(1),
            Self::PlantsOnly => out.push(2),
            Self::OtherDeclared(code) => {
                out.push(3);
                wire::put_u16(out, code);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::None),
            1 => Ok(Self::ControlledPoints),
            2 => Ok(Self::PlantsOnly),
            3 => Ok(Self::OtherDeclared(r.u16()?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Service status of one control-state dimension (§13.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OperatingStatus {
    InService,
    Degraded {
        instrument: Option<ScopedRuleReceiptRef>,
    },
    OutOfService,
    Unknown,
}

impl OperatingStatus {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        match self {
            Self::InService => out.push(0),
            Self::Degraded { instrument } => {
                out.push(1);
                wire::put_opt(out, instrument.as_ref(), |r, b| {
                    b.extend_from_slice(&r.0.to_bytes());
                });
            }
            Self::OutOfService => out.push(2),
            Self::Unknown => out.push(3),
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::InService),
            1 => Ok(Self::Degraded {
                instrument: r.opt(|rd| Ok(ScopedRuleReceiptRef(rd.sha256()?)))?,
            }),
            2 => Ok(Self::OutOfService),
            3 => Ok(Self::Unknown),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Independent known/unknown wrapper per control-state dimension (§13.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Known<T> {
    Known(T),
    Unknown,
}

impl<T> Known<T> {
    pub(crate) fn write(&self, out: &mut Vec<u8>, fv: impl FnOnce(&T, &mut Vec<u8>)) {
        match self {
            Self::Known(v) => {
                out.push(1);
                fv(v, out);
            }
            Self::Unknown => out.push(0),
        }
    }

    pub(crate) fn read<'a>(
        r: &mut Reader<'a>,
        fv: impl FnOnce(&mut Reader<'a>) -> Result<T, SchemaError>,
    ) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Unknown),
            1 => Ok(Self::Known(fv(r)?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// One factored control-state dimension with status, evidence lineage refs,
/// and validity window (§13.8, OR1-09).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dim<T> {
    pub value: Known<T>,
    pub status: OperatingStatus,
    pub evidence: Vec<ClaimId>,
    pub valid: ValidWindow,
}

impl<T> Dim<T> {
    pub(crate) fn write(&self, out: &mut Vec<u8>, fv: impl FnOnce(&T, &mut Vec<u8>)) {
        self.value.write(out, fv);
        self.status.write(out);
        wire::put_vec(out, &self.evidence, |c, b| {
            b.extend_from_slice(&c.to_bytes());
        });
        wire::put_valid_window(out, self.valid);
    }

    pub(crate) fn read<'a>(
        r: &mut Reader<'a>,
        fv: impl FnOnce(&mut Reader<'a>) -> Result<T, SchemaError>,
    ) -> Result<Self, SchemaError> {
        Ok(Self {
            value: Known::read(r, fv)?,
            status: OperatingStatus::read(r)?,
            evidence: r.vec(32, Reader::claim_id)?,
            valid: r.valid_window()?,
        })
    }
}

/// Factored five-dimension control state (§13.8, DR OP-02, OR1-09).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlState {
    pub authority: Dim<AuthorityRegime>,
    pub protection: Dim<BlockProtection>,
    pub signals: Dim<SignalPresentation>,
    pub interlocking: Dim<InterlockingSchema>,
    pub enforcement: Dim<Enforcement>,
}

impl ControlState {
    const TAG: &'static [u8] = b"frr.net.control_state.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        self.authority.write(&mut out, |v, b| v.write(b));
        self.protection.write(&mut out, |v, b| v.write(b));
        self.signals.write(&mut out, |v, b| v.write(b));
        self.interlocking.write(&mut out, |v, b| v.write(b));
        self.enforcement.write(&mut out, Enforcement::write);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let authority = Dim::read(&mut r, AuthorityRegime::read)?;
        let protection = Dim::read(&mut r, BlockProtection::read)?;
        let signals = Dim::read(&mut r, SignalPresentation::read)?;
        let interlocking = Dim::read(&mut r, InterlockingSchema::read)?;
        let enforcement = Dim::read(&mut r, Enforcement::read)?;
        r.finish()?;
        Ok(Self {
            authority,
            protection,
            signals,
            interlocking,
            enforcement,
        })
    }

    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}

/// Summary dashboard/report projection of a [`ControlState`] (§13.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ControlMethod {
    Ctc,
    Abs,
    CabAtc,
    DarkTwcDtc,
    PtcOnlyDark,
    Composite,
}
