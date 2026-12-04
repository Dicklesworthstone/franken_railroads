//! Linear referencing records: [`LrsId`], [`MpUnit`], [`Lrs`],
//! [`LrsRouteRef`], [`LrsCalibration`], [`MpEquation`], and [`LrsFitReport`]
//! (§12.5, §12.6 A6, BD-0327).

use frr_core::{ContentHash, crs::LinearReferenceValue, ids::ClaimId, key::PartyId};

use crate::{
    HoldoutId, PointRef, SchemaError, SpanRef, ValidSpan,
    wire::{self, Reader},
};

/// Milepost system identifier per `(party, subdivision, epoch)`; never a key on its own (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LrsId(u128);

impl LrsId {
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

/// Distinct linear-referencing posting unit: statute miles vs kilometres (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MpUnit {
    StatuteMile,
    Kilometre,
}

impl MpUnit {
    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.push(match self {
            Self::StatuteMile => 0,
            Self::Kilometre => 1,
        });
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::StatuteMile),
            1 => Ok(Self::Kilometre),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Content hash of one [`Lrs`] (id, route, and calibration) at a twin version (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LrsRouteRef(pub ContentHash);

impl LrsRouteRef {
    pub const fn new(digest: ContentHash) -> Self {
        Self(digest)
    }

    pub const fn digest(self) -> ContentHash {
        self.0
    }
}

/// Milepost equation discontinuity along a calibrated route (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MpEquation {
    pub at: PointRef,
    pub back: LinearReferenceValue,
    pub ahead: LinearReferenceValue,
    pub evidence: ClaimId,
}

impl MpEquation {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        self.at.write(out);
        wire::put_lrv(out, &self.back);
        wire::put_lrv(out, &self.ahead);
        out.extend_from_slice(&self.evidence.to_bytes());
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            at: PointRef::read(r)?,
            back: r.lrv()?,
            ahead: r.lrv()?,
            evidence: r.claim_id()?,
        })
    }
}

/// Held-out fit diagnostics for `T-NET-7` with explicit denominators (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LrsFitReport {
    pub eligible_arcs: u32,
    pub monotone_arcs: u32,
    pub heldout: u32,
    pub unplaced: u32,
    pub residual_p90_mm: u64,
    pub planted_equations: u32,
    pub detected_equations: u32,
}

impl LrsFitReport {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_u32(out, self.eligible_arcs);
        wire::put_u32(out, self.monotone_arcs);
        wire::put_u32(out, self.heldout);
        wire::put_u32(out, self.unplaced);
        wire::put_u64(out, self.residual_p90_mm);
        wire::put_u32(out, self.planted_equations);
        wire::put_u32(out, self.detected_equations);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(Self {
            eligible_arcs: r.u32()?,
            monotone_arcs: r.u32()?,
            heldout: r.u32()?,
            unplaced: r.u32()?,
            residual_p90_mm: r.u64()?,
            planted_equations: r.u32()?,
            detected_equations: r.u32()?,
        })
    }
}

/// Fitted monotone piecewise-linear calibration over one [`Lrs`] route (§12.5, §12.6 A6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LrsCalibration {
    pub control: Vec<(LinearReferenceValue, PointRef, ClaimId)>,
    pub pieces: Vec<(LinearReferenceValue, LinearReferenceValue, SpanRef)>,
    pub equations: Vec<MpEquation>,
    pub holdout: HoldoutId,
    pub report: LrsFitReport,
}

impl LrsCalibration {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_vec(out, &self.control, |(lrv, pt, cid), b| {
            wire::put_lrv(b, lrv);
            pt.write(b);
            b.extend_from_slice(&cid.to_bytes());
        });
        wire::put_vec(out, &self.pieces, |(lo, hi, span), b| {
            wire::put_lrv(b, lo);
            wire::put_lrv(b, hi);
            span.write(b);
        });
        wire::put_vec(out, &self.equations, MpEquation::write);
        out.extend_from_slice(self.holdout.0.as_bytes());
        self.report.write(out);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        let control = r.vec(1, |rd| Ok((rd.lrv()?, PointRef::read(rd)?, rd.claim_id()?)))?;
        let pieces = r.vec(1, |rd| Ok((rd.lrv()?, rd.lrv()?, SpanRef::read(rd)?)))?;
        let equations = r.vec(1, MpEquation::read)?;
        let holdout = HoldoutId(r.digest()?);
        let report = LrsFitReport::read(r)?;
        Ok(Self {
            control,
            pieces,
            equations,
            holdout,
            report,
        })
    }
}

/// Linear referencing system over an ordered route of [`SpanRef`]s (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lrs {
    pub id: LrsId,
    pub party: PartyId,
    pub subdivision: String,
    pub unit: MpUnit,
    pub valid: ValidSpan,
    pub route: Vec<SpanRef>,
    pub calibration: Option<LrsCalibration>,
}

impl Lrs {
    const TAG: &'static [u8] = b"frr.net.lrs.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        out.extend_from_slice(&self.id.to_bytes());
        out.extend_from_slice(&self.party.to_bytes());
        wire::put_str(&mut out, &self.subdivision);
        self.unit.write(&mut out);
        self.valid.write(&mut out);
        wire::put_vec(&mut out, &self.route, |span, b| span.write(b));
        wire::put_opt(&mut out, self.calibration.as_ref(), LrsCalibration::write);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let id = LrsId::from_bytes(r.array::<16>()?);
        let party = r.party_id()?;
        let subdivision = r.string()?;
        let unit = MpUnit::read(&mut r)?;
        let valid = ValidSpan::read(&mut r)?;
        let route = r.vec(66, SpanRef::read)?;
        let calibration = r.opt(LrsCalibration::read)?;
        r.finish()?;
        Ok(Self {
            id,
            party,
            subdivision,
            unit,
            valid,
            route,
            calibration,
        })
    }

    pub fn route_ref(&self) -> LrsRouteRef {
        LrsRouteRef(ContentHash::hash(&self.canonical_bytes()))
    }
}
