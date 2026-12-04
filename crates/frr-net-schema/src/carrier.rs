//! Junction-anchored carrier records: [`AnchorKind`], [`BorderKind`],
//! [`Polyline`], [`MatchQuality`], [`Footprint`], and [`Link`] (§12.5, BD-0327).
//!
//! Open-lane records carry no field typed to hold a ShareAlike or Private ID
//! (`LIC-2`). `Link` identity is never computed from [`Polyline`] geometry.

use frr_claim::AttestationRef;
use frr_core::{ContentHash, crs::GeoPoint, lane::LicenceLane, quantity::Mm};

use crate::{
    IdContract, Level, LinkId, LinkShape, ReleaseId, SchemaError, SourceKey, SourceMeasureRange,
    wire::{self, Reader},
};

/// Border pairing at an international or sub-national anchor (§12.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BorderKind {
    UsCa,
    UsMx,
    ProvinceState(String),
}

impl BorderKind {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::UsCa => out.push(0),
            Self::UsMx => out.push(1),
            Self::ProvinceState(code) => {
                out.push(2);
                wire::put_str(out, code);
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::UsCa),
            1 => Ok(Self::UsMx),
            2 => Ok(Self::ProvinceState(r.string()?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Structural classification of a carrier anchor (§12.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AnchorKind {
    Junction { degree: u8 },
    Turnout,
    Diamond,
    EndOfTrack,
    Border(BorderKind),
    ConcessionLimit,
    LaneEdge,
    ClosedRepresentative,
    ParallelArcEnd,
}

impl AnchorKind {
    const TAG: &'static [u8] = b"frr.net.anchor_kind.v1\0";

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Junction { degree } => {
                out.push(0);
                out.push(*degree);
            }
            Self::Turnout => out.push(1),
            Self::Diamond => out.push(2),
            Self::EndOfTrack => out.push(3),
            Self::Border(kind) => {
                out.push(4);
                kind.write(out);
            }
            Self::ConcessionLimit => out.push(5),
            Self::LaneEdge => out.push(6),
            Self::ClosedRepresentative => out.push(7),
            Self::ParallelArcEnd => out.push(8),
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Junction { degree: r.byte()? }),
            1 => Ok(Self::Turnout),
            2 => Ok(Self::Diamond),
            3 => Ok(Self::EndOfTrack),
            4 => Ok(Self::Border(BorderKind::read(r)?)),
            5 => Ok(Self::ConcessionLimit),
            6 => Ok(Self::LaneEdge),
            7 => Ok(Self::ClosedRepresentative),
            8 => Ok(Self::ParallelArcEnd),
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

/// Ordered vertices of one geometry version; every [`GeoPoint`] carries its
/// [`frr_core::crs::HorizontalFrame`] (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Polyline {
    pub vertices: Vec<GeoPoint>,
}

impl Polyline {
    const TAG: &'static [u8] = b"frr.net.polyline.v1\0";

    pub fn new(vertices: Vec<GeoPoint>) -> Result<Self, SchemaError> {
        if vertices.len() < 2 {
            return Err(SchemaError::InvalidInterval);
        }
        let frame = vertices[0].frame();
        if vertices.iter().any(|v| v.frame() != frame) {
            return Err(SchemaError::InvalidEncoding);
        }
        Ok(Self { vertices })
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        wire::put_vec(out, &self.vertices, |pt, buf| wire::put_geo_point(buf, *pt));
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        let vertices = r.vec(8, Reader::geo_point)?;
        Self::new(vertices)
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

/// Provenance of how a source arc footprint or point reached its link (§12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MatchQuality {
    Exact,
    Persistent,
    Geometric { hausdorff_mm: u32, frechet_mm: u32 },
    Snapped { d_mm: u32, second_mm: Option<u32> },
    Reviewed { reviewer: AttestationRef },
}

impl MatchQuality {
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Exact => out.push(0),
            Self::Persistent => out.push(1),
            Self::Geometric {
                hausdorff_mm,
                frechet_mm,
            } => {
                out.push(2);
                wire::put_u32(out, *hausdorff_mm);
                wire::put_u32(out, *frechet_mm);
            }
            Self::Snapped { d_mm, second_mm } => {
                out.push(3);
                wire::put_u32(out, *d_mm);
                wire::put_opt(out, second_mm.as_ref(), |v, b| wire::put_u32(b, *v));
            }
            Self::Reviewed { reviewer } => {
                out.push(4);
                out.extend_from_slice(&reviewer.to_bytes());
            }
        }
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        match r.byte()? {
            0 => Ok(Self::Exact),
            1 => Ok(Self::Persistent),
            2 => Ok(Self::Geometric {
                hausdorff_mm: r.u32()?,
                frechet_mm: r.u32()?,
            }),
            3 => Ok(Self::Snapped {
                d_mm: r.u32()?,
                second_mm: r.opt(Reader::u32)?,
            }),
            4 => {
                let digest = r.digest()?;
                let version = r.u32()?;
                Ok(Self::Reviewed {
                    reviewer: AttestationRef::new(digest, version),
                })
            }
            _ => Err(SchemaError::InvalidEncoding),
        }
    }
}

/// Source-arc sub-span landing on a carrier [`Link`] (§12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Footprint {
    pub key: SourceKey,
    pub source_range: SourceMeasureRange,
    pub s0: Mm,
    pub s1: Mm,
    pub reversed: bool,
    pub match_q: MatchQuality,
}

impl Footprint {
    const TAG: &'static [u8] = b"frr.net.footprint.v1\0";

    pub fn new(
        key: SourceKey,
        source_range: SourceMeasureRange,
        s0: Mm,
        s1: Mm,
        reversed: bool,
        match_q: MatchQuality,
    ) -> Result<Self, SchemaError> {
        if s0 >= s1 || source_range.from >= source_range.to {
            return Err(SchemaError::InvalidInterval);
        }
        Ok(Self {
            key,
            source_range,
            s0,
            s1,
            reversed,
            match_q,
        })
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        self.key.write(out);
        self.source_range.write(out);
        wire::put_u64(out, self.s0.get());
        wire::put_u64(out, self.s1.get());
        wire::put_bool(out, self.reversed);
        self.match_q.write(out);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        let key = SourceKey::read(r)?;
        let source_range = SourceMeasureRange::read(r)?;
        let s0 = Mm::new(r.u64()?);
        let s1 = Mm::new(r.u64()?);
        let reversed = r.bool()?;
        let match_q = MatchQuality::read(r)?;
        Self::new(key, source_range, s0, s1, reversed, match_q)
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

/// Junction-anchored physical link carrier (§12.5).
///
/// Carries no field typed to hold a ShareAlike or Private entity ID (`LIC-2`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub id: LinkId,
    pub contract: IdContract,
    pub level: Level,
    pub lane: LicenceLane,
    pub shape: LinkShape,
    pub geom: Polyline,
    pub length: Mm,
    pub footprints: Vec<Footprint>,
    pub lineage_root: LinkId,
    pub parent: Option<LinkId>,
    pub minted: ReleaseId,
}

impl Link {
    const TAG: &'static [u8] = b"frr.net.link.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        out.extend_from_slice(&self.id.to_bytes());
        self.contract.write(&mut out);
        out.push(match self.level {
            Level::Macro => 0,
            Level::Meso => 1,
            Level::Micro => 2,
        });
        wire::put_licence_lane(&mut out, self.lane);
        self.shape.write(&mut out);
        self.geom.write(&mut out);
        wire::put_u64(&mut out, self.length.get());
        wire::put_vec(&mut out, &self.footprints, Footprint::write);
        out.extend_from_slice(&self.lineage_root.to_bytes());
        wire::put_opt(&mut out, self.parent.as_ref(), |p, buf| {
            buf.extend_from_slice(&p.to_bytes());
        });
        self.minted.write(&mut out);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let id = LinkId::from_bytes(r.array::<16>()?);
        let contract = IdContract::read(&mut r)?;
        let level = match r.byte()? {
            0 => Level::Macro,
            1 => Level::Meso,
            2 => Level::Micro,
            _ => return Err(SchemaError::InvalidEncoding),
        };
        let lane = r.licence_lane()?;
        let shape = LinkShape::read(&mut r)?;
        let geom = Polyline::read(&mut r)?;
        let length = Mm::new(r.u64()?);
        let footprints = r.vec(1, Footprint::read)?;
        let lineage_root = LinkId::from_bytes(r.array::<16>()?);
        let parent = r.opt(|rd| Ok(LinkId::from_bytes(rd.array::<16>()?)))?;
        let minted = ReleaseId::read(&mut r)?;
        r.finish()?;
        Ok(Self {
            id,
            contract,
            level,
            lane,
            shape,
            geom,
            length,
            footprints,
            lineage_root,
            parent,
            minted,
        })
    }

    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}
