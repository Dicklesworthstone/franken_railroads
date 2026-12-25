//! BD-0102.1. Physical identity survives a change in map projection.
//! Queries pin both a recorded ledger prefix and the civil time of the event.
//! This crate consumes the parser-free Roadbed schema and Gauge clocks only.
#![forbid(unsafe_code)]

pub mod brake;
mod coverage;
pub mod influence;
pub mod rating;
mod registry;
pub mod work;

pub use brake::{
    BrakeEquipmentCondition, ControlValveClass, CylinderCondition, EcpCapability, HandBrakeState,
    LeakageEvidence,
};
pub use coverage::exact_coverage;
pub use frr_core::{
    ContentHash,
    ids::ClaimRef,
    key::{AssetId, CompletedWorkId, InstallationId, PartyId, WorkAttemptId},
    lane::{SrcId, Taint},
    time::UtcMillis,
};
pub use frr_net_schema::{SpanRef, TimeBound, TwinVersion as TwinVersionRef, ValidWindow};
pub use registry::{AssetRegistry, AssetRegistryView};
pub use work::{MowCategory, PropertyUnit};

pub type ValidInterval = ValidWindow;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct MappingVersionId(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct RightsClaimRef(pub ClaimRef);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordTime {
    pub ledger_position: u64,
    pub anchor: ContentHash,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum AssetKind {
    Rail = 0,
    Weld,
    TieCohort,
    Fastening,
    Ballast,
    Subgrade,
    Turnout,
    Frog,
    Bridge,
    Culvert,
    Signal,
    PtcWayside,
    GradeCrossing,
    FreightCar,
    Locomotive,
    Wheel,
    Bearing,
    Brake,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Asset {
    pub id: AssetId,
    pub kind: AssetKind,
    pub parent: Option<AssetId>,
    pub installed: Option<InstallationId>,
    pub physical_spec: Option<ClaimRef>,
    pub responsibility: Option<RightsClaimRef>,
    pub valid: ValidInterval,
    pub recorded_at: RecordTime,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpanMapping {
    pub id: MappingVersionId,
    pub asset: AssetId,
    pub installation: Option<InstallationId>,
    pub network_version: TwinVersionRef,
    pub coverage: Vec<MappedSpan>,
    pub valid: ValidInterval,
    pub recorded_at: RecordTime,
    pub evidence: Vec<ClaimRef>,
    pub lineage: MappingLineage,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MappedSpan {
    pub span: SpanRef,
    pub role: SpanRole,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum SpanRole {
    InstalledOn,
    SupportedByAsset,
    ServedByAsset,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MappingLineage {
    Initial,
    Remapped {
        prior: MappingVersionId,
    },
    Split {
        parents: Vec<MappingVersionId>,
    },
    Renewal {
        retired: Vec<InstallationId>,
        work: CompletedWorkId,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AssetVersion {
    pub asset: AssetId,
    pub revision: u32,
    pub record: Asset,
    pub installation: Option<InstallationId>,
    pub mapping: Option<MappingVersionId>,
    pub valid: ValidInterval,
    pub recorded_at: RecordTime,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AssetVersionRef {
    pub asset: AssetId,
    pub revision: u32,
    pub digest: ContentHash,
}

impl From<AssetVersionRef> for frr_claim::AssetVersionRef {
    fn from(value: AssetVersionRef) -> Self {
        Self::new(value.digest, value.revision)
    }
}

/// A locator points to evidence. It is never used to mint the physical key.
/// A specification can lack a grade or inspection even when the site is known.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Evidence {
    pub claim: ClaimRef,
    pub source: SrcId,
    pub locator: Option<String>,
    pub first_known: UtcMillis,
    pub published: Option<UtcMillis>,
    pub taint: Taint,
    pub grade: Option<ClaimRef>,
    pub condition: Option<ClaimRef>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Parties {
    pub owner: Option<PartyId>,
    pub operator: Option<PartyId>,
    pub maintainer: Option<PartyId>,
    pub payer: Option<PartyId>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DatedRights {
    pub claim: RightsClaimRef,
    pub valid: ValidInterval,
    pub parties: Parties,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Provenance {
    pub taint: Taint,
    pub lic9_quarantined: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RegistryError {
    UnknownAsset(AssetId),
    ReusedAsset(AssetId),
    ReusedInstallation(InstallationId),
    ReusedMapping(MappingVersionId),
    MissingEvidence(ClaimRef),
    ConflictingEvidence(ClaimRef),
    InvalidCut,
    InvalidInterval,
    UncertainValidity(AssetId),
    InvalidParent,
    InvalidLineage,
    MappingMismatch,
    MissingInstallation,
    EmptyCoverage,
    IncompatibleMeasure,
    Gap,
    Overlap,
    RevisionOverflow,
}

impl std::fmt::Display for RegistryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "asset registry: {self:?}")
    }
}
impl std::error::Error for RegistryError {}

pub type Result<T> = std::result::Result<T, RegistryError>;

impl AssetVersion {
    /// Versioned wire format. Big-endian IDs and clocks, explicit option tags,
    /// no debug formatting, native struct layout or unpinned map iteration.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        fn opt<const N: usize>(out: &mut Vec<u8>, bytes: Option<[u8; N]>) {
            out.push(u8::from(bytes.is_some()));
            if let Some(b) = bytes {
                out.extend_from_slice(&b);
            }
        }
        fn window(out: &mut Vec<u8>, valid: ValidInterval) {
            for bound in [valid.start(), valid.end()] {
                match bound {
                    TimeBound::Exact(t) => {
                        out.push(0);
                        out.extend(t.to_bytes());
                    }
                    TimeBound::Between {
                        not_before,
                        not_after,
                    } => {
                        out.push(1);
                        out.extend(not_before.to_bytes());
                        out.extend(not_after.to_bytes());
                    }
                    TimeBound::NotBefore(t) => {
                        out.push(2);
                        out.extend(t.to_bytes());
                    }
                    TimeBound::NotAfter(t) => {
                        out.push(3);
                        out.extend(t.to_bytes());
                    }
                    TimeBound::Open => out.push(4),
                    TimeBound::Unbounded { witness } => {
                        out.push(5);
                        out.extend(witness.to_bytes());
                    }
                }
            }
        }
        fn stamp(out: &mut Vec<u8>, time: RecordTime) {
            out.extend(time.ledger_position.to_be_bytes());
            out.extend(time.anchor.to_bytes());
        }
        let mut out = b"frr.assets.version.v1\0".to_vec();
        out.extend(self.asset.to_bytes());
        out.extend(self.revision.to_be_bytes());
        let r = self.record;
        out.extend(r.id.to_bytes());
        out.push(r.kind as u8);
        opt(&mut out, r.parent.map(AssetId::to_bytes));
        opt(&mut out, r.installed.map(InstallationId::to_bytes));
        opt(&mut out, r.physical_spec.map(ClaimRef::to_bytes));
        opt(&mut out, r.responsibility.map(|c| c.0.to_bytes()));
        window(&mut out, r.valid);
        stamp(&mut out, r.recorded_at);
        opt(&mut out, self.installation.map(InstallationId::to_bytes));
        opt(&mut out, self.mapping.map(|m| m.0.to_be_bytes()));
        window(&mut out, self.valid);
        stamp(&mut out, self.recorded_at);
        out
    }

    pub fn reference(&self) -> AssetVersionRef {
        AssetVersionRef {
            asset: self.asset,
            revision: self.revision,
            digest: ContentHash::hash(&self.canonical_bytes()),
        }
    }
}
