//! §13.8. The free space on one route interval and the occupied space of
//! one loaded vehicle share a wire shape. The profile names an input to
//! swept-clearance evaluation. Its content hash is never an admission.
use crate::{
    ClaimId, Measure, SchemaError, SpanRef,
    wire::{self, Reader},
};
use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClearanceProfileRef(pub ContentHash);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvelopeSide {
    RouteFreeSpace,
    VehicleLoaded {
        entity: EntityKey,
        lading_revision: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvelopeBasis {
    Static,
    Kinematic { allowances: ContentHash },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurveGeometry {
    pub radius_mm: u64,
    pub superelevation_mm: u32,
    pub rail_centres_mm: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearanceStatus {
    Authoritative,
    ScenarioEnvelope { card: ContentHash },
    Estimated,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClearanceProfile {
    pub side: EnvelopeSide,
    pub basis: EnvelopeBasis,
    /// Counter-clockwise lateral and vertical coordinates in millimetres
    /// relative to track centre and top of rail. Preserve vertex order.
    pub outline: Vec<(i32, i32)>,
    pub support: Option<(SpanRef, Measure, Measure)>,
    /// A tangent interval has no curvature.
    pub curve: Option<CurveGeometry>,
    pub evidence: Vec<ClaimId>,
    pub status: ClearanceStatus,
}

impl ClearanceProfile {
    const TAG: &'static [u8] = b"frr.clearance-profile.v1\0";

    /// Exact interval identity includes the track slot and geometry revision.
    /// The planner separately validates the polygon, sweep and tolerance.
    pub fn supports_route(&self, span: SpanRef, card: ContentHash) -> bool {
        self.side == EnvelopeSide::RouteFreeSpace
            && self.status == ClearanceStatus::ScenarioEnvelope { card }
            && self.support == Some((span, span.start(), span.end()))
            && self
                .curve
                .is_none_or(|c| c.radius_mm > 0 && c.rail_centres_mm > 0)
    }

    pub fn supports_load(
        &self,
        entity: EntityKey,
        lading_revision: u32,
        card: ContentHash,
    ) -> bool {
        self.side
            == EnvelopeSide::VehicleLoaded {
                entity,
                lading_revision,
            }
            && self.status == ClearanceStatus::ScenarioEnvelope { card }
            && matches!(self.basis, EnvelopeBasis::Kinematic { .. })
            && self.support.is_none()
            && self.curve.is_none()
    }

    pub fn reference(&self) -> ClearanceProfileRef {
        ClearanceProfileRef(ContentHash::hash(&self.canonical_bytes()))
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        match self.side {
            EnvelopeSide::RouteFreeSpace => out.push(0),
            EnvelopeSide::VehicleLoaded {
                entity,
                lading_revision,
            } => {
                out.push(1);
                out.extend_from_slice(&entity.to_bytes());
                wire::put_u32(&mut out, lading_revision);
            }
        }
        match self.basis {
            EnvelopeBasis::Static => out.push(0),
            EnvelopeBasis::Kinematic { allowances } => {
                out.push(1);
                out.extend_from_slice(allowances.as_bytes());
            }
        }
        wire::put_vec(&mut out, &self.outline, |(x, z), b| {
            b.extend_from_slice(&x.to_be_bytes());
            b.extend_from_slice(&z.to_be_bytes());
        });
        wire::put_opt(&mut out, self.support.as_ref(), |(span, s0, s1), b| {
            span.write(b);
            s0.write(b);
            s1.write(b);
        });
        wire::put_opt(&mut out, self.curve.as_ref(), |c, b| {
            wire::put_u64(b, c.radius_mm);
            wire::put_u32(b, c.superelevation_mm);
            wire::put_u32(b, c.rail_centres_mm);
        });
        wire::put_vec(&mut out, &self.evidence, |c, b| {
            b.extend_from_slice(&c.to_bytes())
        });
        match self.status {
            ClearanceStatus::Authoritative => out.push(0),
            ClearanceStatus::ScenarioEnvelope { card } => {
                out.push(1);
                out.extend_from_slice(card.as_bytes());
            }
            ClearanceStatus::Estimated => out.push(2),
            ClearanceStatus::Unknown => out.push(3),
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        use SchemaError::InvalidEncoding;
        let mut r = Reader::new(bytes, Self::TAG)?;
        let side = match r.byte()? {
            0 => EnvelopeSide::RouteFreeSpace,
            1 => {
                let registry = EntityKindRegistry::built_in().map_err(|_| InvalidEncoding)?;
                let entity = EntityKey::from_bytes(&r.array::<8>()?, registry)
                    .map_err(|_| InvalidEncoding)?;
                EnvelopeSide::VehicleLoaded {
                    entity,
                    lading_revision: r.u32()?,
                }
            }
            _ => return Err(InvalidEncoding),
        };
        let basis = match r.byte()? {
            0 => EnvelopeBasis::Static,
            1 => EnvelopeBasis::Kinematic {
                allowances: r.digest()?,
            },
            _ => return Err(InvalidEncoding),
        };
        let outline = r.vec(8, |r| {
            Ok((
                i32::from_be_bytes(r.array()?),
                i32::from_be_bytes(r.array()?),
            ))
        })?;
        let support = r.opt(|r| Ok((SpanRef::read(r)?, Measure::read(r)?, Measure::read(r)?)))?;
        let curve = r.opt(|r| {
            Ok(CurveGeometry {
                radius_mm: r.u64()?,
                superelevation_mm: r.u32()?,
                rail_centres_mm: r.u32()?,
            })
        })?;
        let evidence = r.vec(32, Reader::claim_id)?;
        let status = match r.byte()? {
            0 => ClearanceStatus::Authoritative,
            1 => ClearanceStatus::ScenarioEnvelope { card: r.digest()? },
            2 => ClearanceStatus::Estimated,
            3 => ClearanceStatus::Unknown,
            _ => return Err(InvalidEncoding),
        };
        r.finish()?;
        Ok(Self {
            side,
            basis,
            outline,
            support,
            curve,
            evidence,
            status,
        })
    }
}
