//! Standing-release prerequisites. No proof is inferred from a nonempty
//! digest. The release service supplies independently resolved scope and
//! meter records, authenticates them and rechecks them at begin_send.
use super::*;
use crate::{
    Caveat, CompanyId, DelegationId, DeskId, DoaRowRef, EligibilityRef, ExposureBoundReceipt,
    ExposureCap, InterventionMode, KillSwitchRef, MonitorSpec, OfficerRef, ReviewerPolicyRef,
    StandingBasis, StandingDelegation, UtcMillis, VolumeBand,
};
use frr_core::ids::PrincipalRef;
use std::time::Duration;

/// §29.7 uses a partial coverage relation. The numeric risk level is checked
/// against the meter's registered level by BD-0257.
pub fn claim_kind_covers(receipt: ExposureClaimKind, delegation: ExposureClaimKind) -> bool {
    #[cfg(feature = "mut-authz-derived-ord-compare")]
    {
        eprintln!("MUTANT_ACTIVATED: mut-authz-derived-ord-compare (declaration order)");
        receipt >= delegation
    }
    #[cfg(not(feature = "mut-authz-derived-ord-compare"))]
    {
        use ExposureClaimKind::*;
        match (receipt, delegation) {
            (DeterministicBound, DeterministicBound | CalibratedRiskLimit)
            | (CalibratedRiskLimit, CalibratedRiskLimit) => true,
            (CalibratedRiskLimit, DeterministicBound)
            | (BudgetEstimate, _)
            | (_, BudgetEstimate) => false,
        }
    }
}

/// Scope resolved from the identified receipt or registered trial arm.
#[derive(Debug, Clone)]
pub struct BasisScope {
    pub basis: StandingBasis,
    pub artifact: ArtifactDigest,
    pub desk: DeskId,
    pub operation: RegisteredOperationId,
    pub support: Digest,
    pub intervention: InterventionMode,
    pub reviewer_policy: ReviewerPolicyRef,
    pub eligibility: EligibilityRef,
    pub volume: VolumeBand,
    pub cap: ExposureCap,
    pub claim: ExposureClaimKind,
}

#[derive(Debug, Clone)]
pub struct GrantTerms {
    pub id: DelegationId,
    pub epoch: DelegationEpoch,
    pub company: CompanyId,
    pub desk: DeskId,
    pub artifact: ArtifactDigest,
    pub caveats: Vec<Caveat>,
    pub cap: ExposureCap,
    pub granted_by: OfficerRef,
    pub doa_row: DoaRowRef,
    pub expires_at: UtcMillis,
    pub t_detect: Duration,
    pub monitors: Vec<MonitorSpec>,
    pub kill: KillSwitchRef,
    pub reviewer_policy: ReviewerPolicyRef,
    pub eligibility: EligibilityRef,
    pub volume: VolumeBand,
    pub basis: StandingBasis,
    pub exposure_claim: ExposureClaimKind,
}

/// Inputs pinned at intake, distinct from the fields inside the receipt.
#[derive(Debug, Clone, Copy)]
pub struct StandingEvidence<'a> {
    pub tier_two: Option<TierTwoApproval<'a>>,
    pub scope: Option<&'a BasisScope>,
    pub receipt: Option<&'a ExposureBoundReceipt>,
    pub portfolio: Digest,
    pub support: Digest,
    pub producer: PrincipalRef,
    pub model: ArtifactDigest,
    pub now: UtcMillis,
}

/// The service resolves the signed DoA row and verifies its board resolution.
/// At R5 even a valid resolution for another row cannot raise this cap.
#[derive(Debug, Clone, Copy)]
pub struct TierTwoApproval<'a> {
    pub reference: DoaRowRef,
    pub row: &'a crate::DoaRow,
    pub resolution: Digest,
}

impl TierTwoApproval<'_> {
    fn covers(
        self,
        grant: &GrantTerms,
        operation: RegisteredOperationId,
        slot: ClassSlot,
        now: UtcMillis,
        amount: crate::Money,
    ) -> bool {
        let r = self.row;
        self.reference == grant.doa_row
            && r.company == grant.company
            && r.slot == slot
            && r.operations.contains(&operation)
            && r.cap_rows.contains(&grant.cap.row)
            && r.granted_by == grant.granted_by
            && r.evidence.contains(&self.resolution)
            && r.valid_from <= now
            && now < r.valid_until
            && r.per_effect_max.currency() == amount.currency()
            && r.per_effect_max.minor() >= amount.minor().max(0)
    }
}

impl BasisScope {
    fn covers(
        &self,
        grant: &GrantTerms,
        operation: RegisteredOperationId,
        support: Digest,
    ) -> bool {
        self.basis == grant.basis
            && self.artifact == grant.artifact
            && self.desk == grant.desk
            && self.operation == operation
            && self.support == support
            && self.intervention == InterventionMode::StandingRelease
            && self.reviewer_policy == grant.reviewer_policy
            && self.eligibility == grant.eligibility
            && self.volume.lo_per_day <= grant.volume.lo_per_day
            && grant.volume.lo_per_day <= grant.volume.hi_per_day
            && grant.volume.hi_per_day <= self.volume.hi_per_day
            && self.cap.row == grant.cap.row
            && self.cap.cap.currency() == grant.cap.cap.currency()
            && self.cap.cap.minor() >= grant.cap.cap.minor()
            && self.claim == grant.exposure_claim
    }
}

impl GrantTerms {
    // §29.8 fixes the five statistic schemas. Numerical targets are
    // registered per campaign and need not equal the illustrative defaults.
    fn has_monitors(&self) -> bool {
        const REQUIRED: [&str; 5] = [
            "mon.drift",
            "mon.override",
            "mon.refusal",
            "mon.complaint",
            "mon.feed",
        ];
        !self.t_detect.is_zero()
            && self.monitors.len() == REQUIRED.len()
            && REQUIRED.iter().all(|&name| {
                self.monitors.iter().any(|spec| {
                    spec.statistic.name() == name
                        && spec.statistic.version() == 1
                        && !spec.max_age.is_zero()
                        && match name {
                            "mon.override" | "mon.refusal" | "mon.complaint" => {
                                spec.window.is_some_and(|d| !d.is_zero())
                            }
                            "mon.drift" => spec.window.is_none(),
                            _ => spec.window.is_none_or(|d| !d.is_zero()),
                        }
                })
            })
    }
}

impl PolicyMatrix {
    /// Check both T-cell requirements against resolved records. Even a zero
    /// payload floor and agent estimate require an eligible meter receipt.
    pub(super) fn standing_requirements(
        &self,
        q: &AuthQuery,
        input: OperationInput<'_>,
        grant: &GrantTerms,
        evidence: StandingEvidence<'_>,
    ) -> Result<(AuthQuery, Requirements), RcCode> {
        let (bound, req) = self.bind_effect(q, input, ReleaseType::Standing)?;
        if !req.standing_basis
            || !req.exposure_receipt
            || q.desk.get() != u32::from(grant.desk.tag())
        {
            return Err(rc(308));
        }
        if q.delegation != (DelegationState::Live { epoch: grant.epoch })
            || evidence.now >= grant.expires_at
        {
            return Err(rc(310));
        }
        if !grant.has_monitors() {
            return Err(rc(334));
        }
        if !evidence
            .scope
            .is_some_and(|s| s.covers(grant, input.operation, evidence.support))
        {
            return Err(rc(322));
        }
        let receipt = evidence.receipt.ok_or_else(|| rc(321))?;
        if !claim_kind_covers(receipt.kind, grant.exposure_claim)
            || receipt.payload != Digest::hash(input.payload)
            || receipt.portfolio != evidence.portfolio
            || receipt.support != evidence.support
            || receipt.model_version != evidence.model
            || receipt.producer != evidence.producer
            || receipt.expiry <= evidence.now
            || receipt.horizon.0 > evidence.now
            || receipt.horizon.1 <= evidence.now
            || (receipt.kind == ExposureClaimKind::CalibratedRiskLimit) != receipt.level.is_some()
            || receipt
                .level
                .is_some_and(|p| p <= crate::Rational::ZERO || p >= crate::Rational::ONE)
            || receipt.effect_bound.currency() != receipt.joint_bound.currency()
            || (receipt.effect_bound.minor() < 0 && receipt.composition.is_none())
            || receipt.joint_bound.minor() < 0
            || (bound.slot == SLOTS[3]
                && self
                    .policy
                    .od03
                    .is_none_or(|od| od.bounded_exposure_model != evidence.model))
        {
            return Err(rc(321));
        }
        if bound.rung == Rung::R5DelegatedTier2
            && !evidence.tier_two.is_some_and(|approval| {
                approval.covers(
                    grant,
                    input.operation,
                    bound.slot,
                    evidence.now,
                    receipt.effect_bound,
                )
            })
        {
            return Err(rc(308));
        }
        // Reject contradictions visible here. The release service rechecks
        // the live counter, terms, customer, calibration and rollback window.
        for caveat in &grant.caveats {
            let consistent = match caveat {
                Caveat::ModeIs(mode) => *mode == bound.mode,
                Caveat::TargetIs(target) => *target == bound.target,
                Caveat::MaxPerEffect(max) => {
                    max.currency() == receipt.effect_bound.currency()
                        && max.minor() >= receipt.effect_bound.minor().max(0)
                }
                Caveat::PriceBand { lo, hi, .. } => lo.0 <= hi.0,
                Caveat::Rate { n, per_s } => *n > 0 && *per_s > 0,
                Caveat::ReversibleWithin(window) => !window.is_zero(),
                Caveat::Customers(_) | Caveat::CalibratedTwin(_) => true,
            };
            if !consistent {
                return Err(rc(305));
            }
        }
        if grant.cap.cap.currency() != receipt.joint_bound.currency()
            || receipt
                .joint_bound
                .minor()
                .max(receipt.effect_bound.minor())
                > grant.cap.cap.minor()
        {
            return Err(rc(309));
        }
        Ok((bound, req))
    }

    pub(super) fn checked_standing(
        &self,
        q: &AuthQuery,
        input: OperationInput<'_>,
        grant: GrantTerms,
        evidence: StandingEvidence<'_>,
    ) -> Result<StandingDelegation, RcCode> {
        let (bound, _) = self.standing_requirements(q, input, &grant, evidence)?;
        Ok(StandingDelegation {
            id: grant.id,
            epoch: grant.epoch,
            company: grant.company,
            desk: grant.desk,
            slot: bound.slot,
            rung: q.rung,
            artifact: grant.artifact,
            caveats: grant.caveats,
            cap: grant.cap,
            granted_by: grant.granted_by,
            doa_row: grant.doa_row,
            expires_at: grant.expires_at,
            t_detect: grant.t_detect,
            monitors: grant.monitors,
            kill: grant.kill,
            intervention: InterventionMode::StandingRelease,
            reviewer_policy: grant.reviewer_policy,
            eligibility: grant.eligibility,
            volume: grant.volume,
            basis: grant.basis,
            exposure_claim: grant.exposure_claim,
        })
    }
}
