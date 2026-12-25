//! BD-0359. Equipment observations at a fixed inventory cut. Charge, pressure,
//! release history and communication state belong to the pneumatic model.
use crate::{AssetId, CompletedWorkId, InstallationId, RegistryError};
pub use frr_core::service::EvidenceRef;
use frr_core::{key::EventKey, quantity::ReportUnit, service::MechanicalCaseRef};

mod store;
pub use store::{BrakeCatalog, BrakePublication, BrakeStore};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrakeEquipmentCondition {
    pub asset: AssetId,
    pub installation: Option<InstallationId>,
    pub as_of: EventKey,
    pub valve: ControlValveClass,
    pub leakage: LeakageEvidence,
    pub cylinder: CylinderCondition,
    pub hand_brake: HandBrakeState,
    pub ecp: EcpCapability,
    pub last_test: Option<EvidenceRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlValveClass {
    Conventional(u16),
    EcpOverlay,
    EcpStandalone,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeakageEvidence {
    Measured {
        value: i64,
        unit: ReportUnit,
        test: EvidenceRef,
    },
    Class(u8),
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CylinderCondition {
    InLimits { piston_travel_mm: u16 },
    OutOfLimits { piston_travel_mm: u16 },
    Unknown,
}

/// A mechanical finding refers to the controlling case and its inspection.
/// The condition law's latent failure events have separate identities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FindingRef {
    pub case: MechanicalCaseRef,
    pub evidence: EvidenceRef,
}

/// An operative report must carry its hand-brake evidence.
///
/// ```compile_fail,E0063
/// use frr_assets::HandBrakeState;
/// let unsupported = HandBrakeState::Operative {};
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandBrakeState {
    Operative { evidence: EvidenceRef },
    Inoperative { finding: FindingRef },
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EcpCapability {
    None,
    Capable { evidence: EvidenceRef },
    Unknown,
}

/// The air-test input deliberately has no place for a hand-brake result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AirEquipment {
    pub valve: ControlValveClass,
    pub leakage: LeakageEvidence,
    pub cylinder: CylinderCondition,
    pub ecp: EcpCapability,
}

impl AirEquipment {
    pub const UNKNOWN: Self = Self {
        valve: ControlValveClass::Unknown,
        leakage: LeakageEvidence::Unknown,
        cylinder: CylinderCondition::Unknown,
        ecp: EcpCapability::Unknown,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrakeObservation {
    AirTest(AirEquipment),
    HandBrake(HandBrakeState),
    /// One report with both scopes explicitly observed.
    Inspection {
        air: AirEquipment,
        hand_brake: HandBrakeState,
    },
    /// Completed work invalidates prior observations. Retest separately.
    Work(CompletedWorkId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrakeEvent {
    pub asset: AssetId,
    pub installation: Option<InstallationId>,
    pub at: EventKey,
    pub evidence: EvidenceRef,
    pub observation: BrakeObservation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrakeError {
    Inventory(RegistryError),
    ClockOverflow,
    MissingVehicle(AssetId),
    UnregisteredEntity(frr_core::key::EntityKey),
    WrongVehicle(AssetId),
    WrongInstallation(AssetId),
    NonIncreasingKey,
    ReusedEvidence(EvidenceRef),
    EvidenceMismatch,
    UnknownValve(u16),
    InvalidLeakage,
    DispositionMismatch,
    DuplicateVehicle(AssetId),
    MissingCondition(AssetId),
    HandBrakeUnproved(AssetId),
    PneumaticInputUnproved(AssetId),
}

impl BrakeEvent {
    // Project solely from this observation. Reading yesterday's row here
    // would silently extend a partial inspection to unobserved fields.
    fn project(self) -> Result<BrakeEquipmentCondition, BrakeError> {
        let (air, hand_brake) = match self.observation {
            BrakeObservation::AirTest(air) => (air, HandBrakeState::Unknown),
            BrakeObservation::HandBrake(state) => (AirEquipment::UNKNOWN, state),
            BrakeObservation::Inspection { air, hand_brake } => (air, hand_brake),
            BrakeObservation::Work(_) => (AirEquipment::UNKNOWN, HandBrakeState::Unknown),
        };
        if matches!(hand_brake, HandBrakeState::Operative { evidence } if evidence != self.evidence)
            || matches!(hand_brake, HandBrakeState::Inoperative { finding } if finding.evidence != self.evidence)
            || matches!(air.leakage, LeakageEvidence::Measured { test, .. } if test != self.evidence)
            || matches!(air.ecp, EcpCapability::Capable { evidence } if evidence != self.evidence)
        {
            return Err(BrakeError::EvidenceMismatch);
        }
        Ok(BrakeEquipmentCondition {
            asset: self.asset,
            installation: self.installation,
            as_of: self.at,
            valve: air.valve,
            leakage: air.leakage,
            cylinder: air.cylinder,
            hand_brake,
            ecp: air.ecp,
            last_test: (!matches!(self.observation, BrakeObservation::Work(_)))
                .then_some(self.evidence),
        })
    }
}

impl BrakeEquipmentCondition {
    pub fn has_defect(&self) -> bool {
        matches!(self.hand_brake, HandBrakeState::Inoperative { .. })
            || matches!(self.cylinder, CylinderCondition::OutOfLimits { .. })
    }

    fn air_inputs_known(&self) -> bool {
        self.valve != ControlValveClass::Unknown
            && self.leakage != LeakageEvidence::Unknown
            && matches!(self.cylinder, CylinderCondition::InLimits { .. })
            && self.ecp != EcpCapability::Unknown
    }
}
