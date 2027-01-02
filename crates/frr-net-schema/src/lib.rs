//! Parser-free railroad network schema used by Test Track, Roadbed, and Train
//! Sheet (BD-0327; plan §12.5, §12.7, §13.8, OR1-09, OR2-01, DR EX-02).
//!
//! `frr-net` re-exports this crate unchanged as `frr_net::schema`. A graph
//! records physical incidence only; operating rights, legal turns, and
//! historical availability require separate evidence before a train can route.
//!
//! # Compile-time schema invariant proofs (BD-0327)
//!
//! ## Case 4 (`linkid_stable_once_minted`): no `LinkId` constructor from `Polyline`
//!
//! ```compile_fail
//! use frr_net_schema::{LinkId, Polyline};
//!
//! fn mint_from_geom(geom: Polyline) -> LinkId {
//!     LinkId::from(geom)
//! }
//! ```
//!
//! ## Case 6 (`measure_nonnegative`): `Mm` rejects signed `i64` lengths
//!
//! ```compile_fail
//! use frr_core::quantity::Mm;
//!
//! let neg: i64 = -500;
//! let _len = Mm::new(neg);
//! ```
//!
//! ## Case 8 (`open_lane_no_sa_field`): Open-lane `Link` has no ShareAlike ID field (`LIC-2`)
//!
//! ```compile_fail
//! use frr_net_schema::Link;
//!
//! fn access_sa_id(link: &Link) -> u64 {
//!     link.share_alike_id
//! }
//! ```
//!
//! ## Case 9 (`realized_has_no_from`): `Realized<T>` has no `From` into `NetClaim` (`PO-NET-5`)
//!
//! ```compile_fail
//! use frr_core::ContentHash;
//! use frr_net_schema::{NetClaim, Realized};
//!
//! let sample = Realized::new(0, ContentHash::hash(b"spec"), 42u64);
//! let _claim: NetClaim = NetClaim::from(sample);
//! ```
//!
//! ## Read-only computed fields on `NetClaim`: `.color`, `.state`, `.taint` cannot be mutated directly
//!
//! ```compile_fail
//! use frr_claim::EvidenceColour;
//! use frr_net_schema::NetClaim;
//!
//! fn forge_color(claim: &mut NetClaim) {
//!     claim.color = EvidenceColour::Estimated;
//! }
//! ```
//!
//! ## Compiling controls for the negative cases above
//!
//! ```
//! use frr_core::{ContentHash, key::{Sha256, SnapshotId}, quantity::Mm};
//! use frr_net_schema::{AnchorId, LinkBirthKey, LinkIdRegistry, Realized, checked_mm_diff};
//!
//! let mut reg = LinkIdRegistry::default();
//! let bk = LinkBirthKey::generated(
//!     SnapshotId(Sha256([1; 32])),
//!     AnchorId::new(1),
//!     AnchorId::new(2),
//!     7,
//!     Mm::ZERO,
//!     Mm::new(1_000),
//! ).unwrap();
//! let id = reg.mint(&bk).unwrap();
//! assert_eq!(reg.mint(&bk).unwrap(), id);
//! assert_eq!(checked_mm_diff(Mm::new(100), Mm::new(250)).unwrap().get(), -150);
//! let r = Realized::new(1, ContentHash::hash(b"spec"), 99u64);
//! assert_eq!(r.value, 99);
//! ```

mod carrier;
mod clearance;
mod graph;
mod identity;
mod lrs;
pub mod opening;
mod profile_control;
mod records;
pub mod rights;
mod span;
mod time_claim;
mod wire;

use frr_core::{ContentHash, key::SnapshotId};

pub use carrier::{AnchorKind, BorderKind, Footprint, Link, MatchQuality, Polyline};
pub use clearance::{
    ClearanceProfile, ClearanceProfileRef, ClearanceStatus, CurveGeometry, EnvelopeBasis,
    EnvelopeSide,
};
pub use frr_claim::{
    Additivity, AsOf, AttestationRef, ClaimValue, EvidenceClass, EvidenceColour, KnowledgeState,
    LayerObjectVersionRef, MethodCardId, NetSpanVersionRef, Provenance, RecipeRef,
    SpanSetVersionRef, Support, TimeBound, ValidWindow,
};
pub use frr_core::{
    ids::{ClaimId, EvidenceCutId},
    key::{AssetId, CapitalProjectRef, InterchangeId, PartyId},
};
pub use graph::{Graph, Level};
pub use identity::{
    AdrId, AnchorId, IdContract, LinkBirthKey, LinkId, LinkIdRegistry, NativeKey, NetObjectId,
    NetObjectVersion, ReleaseId, SignedMmOffset, SourceKey, SourceMeasureRange, TwinVersion,
    checked_mm_diff,
};
pub use lrs::{Lrs, LrsCalibration, LrsFitReport, LrsId, LrsRouteRef, MpEquation, MpUnit};
pub use profile_control::{
    AuthorityRegime, BlockProtection, ControlMethod, ControlState, CorrelatedError, Dim,
    Enforcement, GradeSupport, InterlockingSchema, Known, OperatingStatus, ProfileDigest,
    ProfileSupport, PtcEvidence, RailProfile, ScopedRuleReceiptRef, SignalPresentation, Step,
    StructureInterval, StructureIntervalRef, StructureKind, Tri, VerticalDatum,
    validate_datum_join,
};
pub use records::{
    AttrSet, AttrState, BorderCrossing, BorderCrossingId, CarrierCoverage, CoherenceReceiptRef,
    ConservationReport, ConstraintId, Counts, Determinism, ExclusionReason, FacilityKind,
    GroupRollup, HandoffStatus, HoldoutId, IdClass, Identifiability, InfraSpec, InfraSpecRef,
    InputManifestRef, Interchange, InterchangeKind, Jurisdiction, Ledger, LegalEntityRef,
    LineageEvent, LineageEvidence, LineageKind, LinkageDenominators, LinkedObject, MarkAlias,
    NetClass, NetSelection, OverlaidProjection, Overlay, Party, PartyRelation, PrecisionAudit,
    ProjectionReceipt, ProjectionRequest, Projector, ProposalKey, ProposedEnd, ProposedRight,
    ProposedSpan, ProposedUnit, Region, ReportingMark, Restriction, Right, RightKind, Role,
    RoleSet, SpecHash, Staleness, Timed, Tol, UnitKind, ViewMode,
};
pub use rights::{EndpointBasis, FacilityId, RightId, TrScope};
pub use span::{
    GeometryVersionId, LinkShape, LinkVersionRef, Measure, Orientation, PointRef, Side, SidingKey,
    SpanRef, SpanSet, SpanSetBasis, TrackKey, TrackSlot,
};
pub use time_claim::{
    Admissibility, AggSupport, AttrKey, ChangeKind, FirstKnown, InstrumentRef, Interval,
    LagAssurance, LagBound, LagBoundId, NetClaim, NetClaimSpec, NetTime, NetValue, ObsWitness,
    Realized, RegionRef, SourceContractRef, Subject, ValidBasis, ValidSpan, YearMonth,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaError {
    InvalidInterval,
    InvalidMeasure,
    DuplicateAnchor(AnchorId),
    DuplicateLink(LinkId),
    MissingAnchor(AnchorId),
    MissingLink(LinkId),
    InconsistentGeometry(LinkId),
    OverlappingSpans(LinkId),
    IdentityCollision(LinkId),
    InvalidEncoding,
}

impl std::fmt::Display for SchemaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "network schema error: {self:?}")
    }
}
impl std::error::Error for SchemaError {}

/// The generator's grammar and parameter card are independent replay inputs
/// (`TopologyLineage`, §12.5, digest row C-05, BD-0327 case 15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TopologyLineage {
    RealAdjacency {
        snapshots: Vec<SnapshotId>,
    },
    Generated {
        grammar: ContentHash,
        parameters: ContentHash,
    },
    ProjectedMeso {
        meso_receipt: ContentHash,
    },
}

impl TopologyLineage {
    const TAG: &'static [u8] = b"frr.net.lineage.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        match self {
            Self::RealAdjacency { snapshots } => {
                out.push(0);
                // The source closure is a set. Multiple uses of one snapshot
                // cannot change the lineage of a projection.
                let snapshots: std::collections::BTreeSet<_> = snapshots.iter().collect();
                wire::count(&mut out, snapshots.len());
                for snapshot in snapshots {
                    out.extend_from_slice(&snapshot.0.to_bytes());
                }
            }
            Self::Generated {
                grammar,
                parameters,
            } => {
                out.push(1);
                out.extend_from_slice(grammar.as_bytes());
                #[cfg(not(feature = "mut-net-lineage-omit-params"))]
                {
                    out.extend_from_slice(parameters.as_bytes());
                }
                #[cfg(feature = "mut-net-lineage-omit-params")]
                {
                    let _ = parameters;
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-net-lineage-omit-params (omitted parameter-card digest from TopologyLineage::Generated canonical encoding)"
                    );
                }
            }
            Self::ProjectedMeso { meso_receipt } => {
                out.push(2);
                out.extend_from_slice(meso_receipt.as_bytes());
            }
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = wire::Reader::new(bytes, Self::TAG)?;
        let result = match r.byte()? {
            0 => {
                let n = r.count(32)?;
                let mut snapshots = Vec::with_capacity(n);
                for _ in 0..n {
                    let snapshot = SnapshotId(frr_core::key::Sha256(r.array()?));
                    if snapshots.last().is_some_and(|prev| *prev >= snapshot) {
                        return Err(SchemaError::InvalidEncoding);
                    }
                    snapshots.push(snapshot);
                }
                Self::RealAdjacency { snapshots }
            }
            1 => Self::Generated {
                grammar: r.digest()?,
                parameters: r.digest()?,
            },
            2 => Self::ProjectedMeso {
                meso_receipt: r.digest()?,
            },
            _ => return Err(SchemaError::InvalidEncoding),
        };
        r.finish()?;
        Ok(result)
    }

    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}
