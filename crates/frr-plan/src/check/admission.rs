//! Static feasibility and PO-PLAN-9 receipt binding. A proposal is checked
//! only against its own cut. Failure during evaluator scoring is an outcome.
use super::{
    CheckInput, View, freight,
    registry::{self, Family, Registry, Unit},
    service, traffic,
};
use crate::schema::{
    self, CheckInputDigest, CheckViewRef, CheckerVersion, ConstraintId, ObjRef, OperatingPlanBody,
    PlanVersionRef, ResourceRef, UnitTag,
};
use frr_core::{Digest, key::EntityKey, refusal::RefusalCode, time::Tick};
use serde::{Serialize, Serializer};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
pub enum RepairHint {
    Shift { by: Tick },
    Drop,
    AddCapacity { resource: ResourceRef },
    Reassign,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct PlanViolation {
    #[serde(serialize_with = "constraint_id")]
    pub constraint: ConstraintId,
    pub objects: Vec<EntityKey>,
    pub magnitude: i64,
    pub unit: UnitTag,
    pub repair_hint: Option<RepairHint>,
}

fn constraint_id<S: Serializer>(c: &ConstraintId, s: S) -> Result<S::Ok, S::Error> {
    c.digest().serialize(s)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum CheckFault {
    Registry,
    StaleInput,
    MagnitudeOverflow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Disposition {
    Passed,
    ProposalRefusal,
    InfeasibleOutcome,
    InvalidInput(CheckFault),
}

/// A static check over an exact body and cut. Dated operating-leg,
/// equipment and execution checks retain their own witnesses.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CheckReceipt {
    pub checker: CheckerVersion,
    pub plan: PlanVersionRef,
    pub world: Digest,
    pub input: CheckInputDigest,
    pub expected_incumbent: PlanVersionRef,
    pub activation: Tick,
    pub view: View,
    pub checkpoint: Digest,
    pub passed: bool,
    pub violations: Vec<PlanViolation>,
    pub fault: Option<CheckFault>,
}

impl CheckReceipt {
    pub fn digest(&self) -> Digest {
        Digest::hash(
            &serde_json::to_vec(&("frr.plan.static-check/v1", self))
                .expect("ordered integer check receipt"),
        )
    }

    pub fn disposition(&self) -> Disposition {
        if let Some(fault) = self.fault {
            return Disposition::InvalidInput(fault);
        }
        match (self.passed, self.view) {
            (true, _) => Disposition::Passed,
            (false, View::Belief { .. }) => Disposition::ProposalRefusal,
            (false, View::Truth) => Disposition::InfeasibleOutcome,
        }
    }

    /// Proposal disclosure only. No synchronous signal about evaluator truth.
    pub fn hazmat_refusal(&self) -> Option<RefusalCode> {
        if self.disposition() == Disposition::ProposalRefusal
            && self
                .violations
                .iter()
                .any(|v| v.constraint == Family::HazmatPlacement.constraint())
        {
            RefusalCode::from_registered(405)
        } else {
            None
        }
    }

    /// Preserve the BD-0095.2 wire representation. In particular, a
    /// diagnostic cannot make its own plan digest free of violations.
    pub fn to_schema(&self) -> schema::CheckReceipt {
        let view = CheckViewRef(Digest::hash(
            &serde_json::to_vec(&("frr.plan.view/v1", self.view, self.checkpoint))
                .expect("fixed view reference"),
        ));
        schema::CheckReceipt {
            checker: self.checker,
            plan: self.plan.digest,
            world: self.world,
            input: self.input,
            expected_incumbent: self.expected_incumbent,
            activation: self.activation,
            view,
            passed: self.passed && self.fault.is_none() && self.violations.is_empty(),
            violations: self
                .violations
                .iter()
                .map(PlanViolation::to_schema)
                .collect(),
        }
    }

    /// Recompute with trusted facts, including the live incumbent and the
    /// resolved activation. A self-reported pass cannot authorize publication.
    pub fn for_publication(
        &self,
        body: &OperatingPlanBody,
        input: &CheckInput,
    ) -> Option<schema::CheckReceipt> {
        (self.passed && self.view == View::Truth && *self == check(body, input, View::Truth))
            .then(|| self.to_schema())
    }
}

impl PlanViolation {
    fn to_schema(&self) -> schema::PlanViolation {
        let objects: Vec<_> = self
            .objects
            .iter()
            .map(|k| ObjRef(Digest::hash(&k.to_bytes())))
            .collect();
        let repair_hint = self.repair_hint.and_then(|hint| {
            Some(match hint {
                RepairHint::Shift { by } => schema::RepairHint::Shift { by },
                RepairHint::Drop => schema::RepairHint::Drop(*objects.first()?),
                RepairHint::AddCapacity { resource } => {
                    schema::RepairHint::AddCapacity { resource }
                }
                RepairHint::Reassign => schema::RepairHint::Reassign(*objects.first()?),
            })
        });
        schema::PlanViolation {
            constraint: self.constraint,
            objects,
            magnitude: self.magnitude,
            unit: self.unit,
            repair_hint,
        }
    }
}

pub(super) struct Findings<'a> {
    registry: &'a Registry,
    receipt: &'a mut CheckReceipt,
    constraint: ConstraintId,
}

impl Findings<'_> {
    pub fn add(
        &mut self,
        keys: &[EntityKey],
        magnitude: i128,
        unit: Unit,
        repair: Option<RepairHint>,
    ) {
        let Ok(magnitude) = i64::try_from(magnitude) else {
            self.receipt.fault = Some(CheckFault::MagnitudeOverflow);
            return;
        };
        self.receipt.violations.push(PlanViolation {
            constraint: self.constraint,
            objects: keys.to_vec(),
            magnitude,
            unit: self.registry.unit(unit),
            repair_hint: repair,
        });
    }

    pub fn reassign(&mut self, key: EntityKey) {
        self.add(&[key], 1, Unit::Count, Some(RepairHint::Reassign));
    }
}

fn version() -> CheckerVersion {
    static VERSION: OnceLock<CheckerVersion> = OnceLock::new();
    *VERSION.get_or_init(|| CheckerVersion {
        code_rev: Digest::hash(
            concat!(
                include_str!("admission.rs"),
                include_str!("registry.rs"),
                include_str!("input.rs"),
                include_str!("service.rs"),
                include_str!("traffic.rs"),
                include_str!("freight.rs"),
                include_str!("flow.rs"),
                include_str!("capacity.rs"),
            )
            .as_bytes(),
        ),
        registry: Digest::hash(registry::CONSTRAINTS.as_bytes()),
    })
}

pub fn check(body: &OperatingPlanBody, input: &CheckInput, view: View) -> CheckReceipt {
    let mut receipt = CheckReceipt {
        checker: version(),
        plan: body.reference(),
        world: body.world,
        input: input.digest(),
        expected_incumbent: body.expected_incumbent,
        activation: input.activation,
        view,
        checkpoint: input.checkpoint,
        passed: false,
        violations: Vec::new(),
        fault: None,
    };
    if !input.applies(body, view) {
        receipt.fault = Some(CheckFault::StaleInput);
        return receipt;
    }
    let Ok(registry) = registry::installed() else {
        receipt.fault = Some(CheckFault::Registry);
        return receipt;
    };
    for family in &registry.families {
        let mut findings = Findings {
            registry,
            receipt: &mut receipt,
            constraint: family.constraint(),
        };
        let predicate: fn(&OperatingPlanBody, &CheckInput, &mut Findings<'_>) = match family {
            Family::Rights => service::rights,
            Family::TrainLength => service::length,
            Family::TonnageAndPower => service::mass,
            Family::Blocking => traffic::blocking,
            Family::Connections => service::standards,
            Family::Crew => service::districts,
            Family::Locomotives => service::locomotives,
            Family::Cars => freight::cars,
            Family::HazmatPlacement => freight::hazmat,
            Family::Interchange => freight::interchange,
            Family::Customer => freight::customers,
            Family::Conservation => traffic::conservation,
            Family::DatedResourceOccupancy => traffic::capacity,
        };
        predicate(body, input, &mut findings);
    }
    receipt.violations.sort_by(|a, b| {
        (
            a.constraint,
            &a.objects,
            a.magnitude,
            a.unit.id(),
            a.repair_hint,
        )
            .cmp(&(
                b.constraint,
                &b.objects,
                b.magnitude,
                b.unit.id(),
                b.repair_hint,
            ))
    });
    receipt.passed = receipt.fault.is_none() && receipt.violations.is_empty();
    receipt
}
