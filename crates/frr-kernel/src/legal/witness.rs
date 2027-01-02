//! Facts retained by the two independent monitors. All distances use
//! increasing unit chainage, even on a reverse move.
use super::*;
use frr_assets::HandBrakeState;
use frr_core::{
    Blake3,
    key::{ConsistRevision, LawVersionId},
    timing::{BoundUse, TableKey},
};
use frr_crew::hos::EmployeeRef;
use frr_net_schema::{GradeSupport, ProfileDigest};
use frr_yard::{event::BrakeTestReceiptRef, maneuver::SwitchRef};

pub type CardDigest = Blake3;
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub struct SecurementId(pub u64);

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SeparationWitness {
    pub unit: UnitId,
    pub mover: TrainKey,
    pub holders: Vec<OccupiedInterval>,
    pub envelope: StoppingEnvelope,
    pub visibility: VisibilityBasis,
    pub fouling: Vec<FoulingLimit>,
    pub basis: SeparationBasis,
    pub cut: EventKey,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct StoppingEnvelope {
    pub max_mm_s: u32,
    pub stop_mm: u64,
    pub bound: (TableKey, BoundUse),
}
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub enum VisibilityBasis {
    RangeOfVision {
        range_mm: u64,
        fraction_milli: u16,
        source: EventKey,
    },
    Declared {
        range_mm: u64,
        card: CardDigest,
    },
    #[default]
    Unknown,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct FoulingLimit {
    pub turnout: SwitchRef,
    pub unit: UnitId,
    pub at_mm: u64,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum SeparationBasis {
    Intervals,
    AdmittedAbstraction { card: CardDigest, support: Blake3 },
    Serialized,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct CouplingAuthorization {
    pub mover: TrainKey,
    pub target: EntityKey,
    pub joining_mm_s: u32,
    pub approach: StoppingEnvelope,
    pub grant: GrantId,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct OccupiedInterval {
    pub unit: UnitId,
    pub holder: EntityKey,
    pub from_mm: u64,
    pub to_mm: u64,
    pub moving: bool,
    pub as_of: EventKey,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SecurementProof {
    pub id: SecurementId,
    pub consist: ConsistRevision,
    pub site: OccupiedInterval,
    pub grade: GradeEnvelope,
    pub means: Vec<SecuringMeans>,
    pub verification: Option<SecurementVerification>,
    pub air: AirState,
    pub rules: Vec<LawVersionId>,
    pub adequacy: HoldingAdequacy,
    pub committed: EventKey,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct GradeEnvelope {
    pub profile: ProfileDigest,
    pub max_grade_ppm: i32,
    pub support: GradeSupport,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum SecuringMeans {
    HandBrake {
        car: EntityKey,
        state: HandBrakeState,
    },
    LocomotiveHandBrake {
        loco: EntityKey,
    },
    Alternative {
        kind: u16,
        rule: LawVersionId,
    },
}
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SecurementVerification {
    pub procedure: LawVersionId,
    pub by: Vec<EmployeeRef>,
    pub at: EventKey,
    pub air_released_hold: bool,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum AirState {
    ConnectedToAir { source: EntityKey },
    PipeVented,
    EmergencyIsolated,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum HoldingAdequacy {
    Modelled {
        required_n: u64,
        provided_n: u64,
        card: CardDigest,
    },
    NotModelled,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum SecurementInvalidation {
    ConsistChanged,
    Moved,
    MeansChanged { car: EntityKey },
    GradeChanged,
    AirChanged,
    ConditionChanged,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct SecurementRelease {
    pub proof: SecurementId,
    pub at: EventKey,
    pub charged: PneumaticChargeEvidence,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum PneumaticChargeEvidence {
    State { digest: Blake3 },
    Test(BrakeTestReceiptRef),
    ConnectedSource { source: EntityKey },
}
