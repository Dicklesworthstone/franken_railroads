//! An issued plan binds a check to the already-encoded operating inputs.
use super::{
    ActivationPolicy, BlockingPlan, ConnectionStandard, CrewPlanRef, EmptyDistributionPolicy,
    LocalService, PlanId, PlanVersionRef, PowerPlan, ResourceRef, Tick, TrainService,
};
pub use frr_claim::scope::{CalibrationStatus, EvidenceColour};
use frr_core::{Blake3, key::ExecutionReceiptRef, quantity::ReportUnit};
pub use frr_net_schema::ConstraintId;
use serde::{Deserialize, Serialize};

pub type PlanDigest = Blake3;
pub type UnitTag = ReportUnit;
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CheckInputDigest(pub Blake3);
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CheckViewRef(pub Blake3);
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ObjRef(pub Blake3);

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperatingPlan {
    pub body: OperatingPlanBody,
    pub certificate: PlanCertificate,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperatingPlanBody {
    pub id: PlanId,
    pub version: u32,
    pub valid: (Tick, Tick),
    pub world: Blake3,
    pub expected_incumbent: PlanVersionRef,
    pub activation: ActivationPolicy,
    pub services: Vec<TrainService>,
    pub blocking: BlockingPlan,
    pub standards: Vec<ConnectionStandard>,
    pub locals: Vec<LocalService>,
    pub power: PowerPlan,
    pub crew: Option<CrewPlanRef>,
    pub empty: EmptyDistributionPolicy,
}

impl OperatingPlanBody {
    /// Canonical compact JSON, in declaration and sequence order. These
    /// records have no maps. Core service values use their checked byte codec.
    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("operating inputs have only integer and data fields")
    }

    pub fn digest(&self) -> PlanDigest {
        Blake3::hash(&self.to_bytes())
    }

    pub fn reference(&self) -> PlanVersionRef {
        PlanVersionRef {
            plan: self.id,
            version: self.version,
            digest: self.digest(),
        }
    }
}

impl OperatingPlan {
    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("operating plan has only integer and data fields")
    }

    /// Reject alternative spellings and omitted optional fields. A decoded
    /// plan can carry a failed check for diagnostics. Admission is separate.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        let plan: Self = serde_json::from_slice(bytes)?;
        if plan.to_bytes() != bytes {
            return Err(serde::de::Error::custom("noncanonical operating plan"));
        }
        Ok(plan)
    }

    /// Match the issuing checker's receipt to the exact body being replayed.
    /// No feasibility work, calendar resolution or repair occurs here.
    pub fn has_passing_check(&self) -> bool {
        let body = &self.body;
        let certificate = &self.certificate;
        let check = &certificate.check;
        check.passed
            && check.violations.is_empty()
            && check.plan == certificate.plan
            && certificate.plan == body.digest()
            && check.world == body.world
            && check.expected_incumbent == body.expected_incumbent
            && (body.valid.0..body.valid.1).contains(&check.activation)
            && !matches!(body.activation, ActivationPolicy::AtTick(at) if check.activation != at)
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanCertificate {
    pub plan: PlanDigest,
    /// Opaque minor units in the objective's declared currency.
    pub objective: Option<i128>,
    pub bound: Option<CertifiedBound>,
    pub gap_ppm: Option<u32>,
    pub check: CheckReceipt,
    pub execution: Option<ExecutionReceiptRef>,
    pub calibration: CalibrationStatus,
    pub colour: EvidenceColour,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BoundKind {
    NetworkSimplexExact,
    MilpBranchBound,
    PdlpCertifiedDual,
    Lagrangian { iters: u32 },
    ColGenLp,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CertifiedBound {
    pub value: i128,
    pub kind: BoundKind,
    pub witness: Blake3,
    pub model: Blake3,
    pub scope: BoundScope,
    pub direction: BoundDir,
    pub tolerance: NumTol,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BoundScope {
    FullModel,
    Restricted,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BoundDir {
    Lower,
    Upper,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumTol {
    pub abs: i128,
    pub rel_ppm: u32,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckerVersion {
    pub code_rev: Blake3,
    pub registry: Blake3,
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckReceipt {
    pub checker: CheckerVersion,
    pub plan: PlanDigest,
    pub world: Blake3,
    pub input: CheckInputDigest,
    pub expected_incumbent: PlanVersionRef,
    pub activation: Tick,
    pub view: CheckViewRef,
    pub passed: bool,
    pub violations: Vec<PlanViolation>,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanViolation {
    #[serde(with = "constraint")]
    pub constraint: ConstraintId,
    pub objects: Vec<ObjRef>,
    pub magnitude: i64,
    pub unit: UnitTag,
    pub repair_hint: Option<RepairHint>,
}

mod constraint {
    use super::ConstraintId;
    use frr_core::ContentHash;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(id: &ConstraintId, serializer: S) -> Result<S::Ok, S::Error> {
        id.digest().serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<ConstraintId, D::Error> {
        ContentHash::deserialize(d).map(ConstraintId::new)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum RepairHint {
    Shift { by: Tick },
    Drop(ObjRef),
    AddCapacity { resource: ResourceRef },
    Reassign(ObjRef),
}
