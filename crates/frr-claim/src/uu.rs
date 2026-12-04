//! Known-unknown (`KuKind`), unknown-unknown residual terms (`UuTerm`),
//! `KILL-EPI-4` reference-class auditability enforcement, and
//! `InvestigationCase` (BD-0019.2; plan §9.3–§9.4).

use frr_core::digest::ContentHash;
use frr_core::ids::ClaimId;
use frr_core::time::{SourceArtifactRef, UtcMillis};
use serde::{Deserialize, Serialize};

use crate::claim::ClaimRefusal;
use crate::encode::{put_claim_id, put_option, put_slice, put_u8, put_utc_millis};
use crate::scope::{
    DispositionRef, FamilyRef, FlipWitnessRef, HypothesisRef, HypothesisSetRef, OwnerRef,
    ParameterSetRef, PopulationRef, ProbeRef, RefClassRef, RobustnessRef, Support, VariationRef,
};
use crate::value::Probability;

/// Known-unknown uncertainty decomposition (§9.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "ref", rename_all = "snake_case")]
pub enum KuKind {
    Aleatory(VariationRef),
    Parametric(ParameterSetRef),
    Structural(HypothesisSetRef),
}

/// Auditable reference-class record required by `KILL-EPI-4` (§9.4) before
/// admitting [`UuTerm::ReferenceClass`] or [`UuTerm::CatchAll`].
///
/// Documents all five mandatory audit fields for the decision's support:
/// `population`, `inclusion`, `denominator`, `source`, and `transfer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefClassAudit {
    reference_class: RefClassRef,
    decision_support: Support,
    population: Option<PopulationRef>,
    inclusion: Option<ContentHash>,
    denominator: Option<ContentHash>,
    source: Option<SourceArtifactRef>,
    transfer: Option<ContentHash>,
}

impl RefClassAudit {
    pub const fn new(
        reference_class: RefClassRef,
        decision_support: Support,
        population: Option<PopulationRef>,
        inclusion: Option<ContentHash>,
        denominator: Option<ContentHash>,
        source: Option<SourceArtifactRef>,
        transfer: Option<ContentHash>,
    ) -> Self {
        Self {
            reference_class,
            decision_support,
            population,
            inclusion,
            denominator,
            source,
            transfer,
        }
    }

    pub const fn reference_class(&self) -> RefClassRef {
        self.reference_class
    }

    pub const fn decision_support(&self) -> &Support {
        &self.decision_support
    }

    /// True only when all five `KILL-EPI-4` audit fields are populated and the
    /// audited support matches `target_support`.
    pub fn is_auditable_for(&self, basis: RefClassRef, target_support: &Support) -> bool {
        self.reference_class == basis
            && &self.decision_support == target_support
            && self.population.is_some()
            && self.inclusion.is_some()
            && self.denominator.is_some()
            && self.source.is_some()
            && self.transfer.is_some()
    }

    /// Names the first missing or mismatched `KILL-EPI-4` audit requirement, if any.
    pub fn audit_gap(&self, basis: RefClassRef, target_support: &Support) -> Option<&'static str> {
        if self.reference_class != basis {
            return Some("reference class identity mismatch");
        }
        if &self.decision_support != target_support {
            return Some("reference class does not match the decision's support");
        }
        if self.population.is_none() {
            return Some("missing population audit field");
        }
        if self.inclusion.is_none() {
            return Some("missing inclusion audit field");
        }
        if self.denominator.is_none() {
            return Some("missing denominator audit field");
        }
        if self.source.is_none() {
            return Some("missing source audit field");
        }
        if self.transfer.is_none() {
            return Some("missing transfer audit field");
        }
        None
    }
}

/// Residual unknown-unknown term carried by decision-facing Claims (§9.3).
///
/// A decision-facing Claim must carry **exactly one** admissible `UuTerm`.
/// `ReferenceClass` and `CatchAll` are gated by `KILL-EPI-4`: if the reference
/// class cannot be audited for the decision's support, construction is refused
/// and the caller must replace the term with [`UuTerm::kill_epi_4_fallback_flip_margin`]
/// (or a decision interval), leaving probability unstated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UuTerm {
    ReferenceClass {
        basis: RefClassRef,
        epsilon: Probability,
        contamination: FamilyRef,
    },
    CatchAll {
        set: HypothesisSetRef,
        floor: Probability,
        basis: RefClassRef,
    },
    FlipMargin {
        witness: FlipWitnessRef,
    },
    DecisionIrrelevant {
        witness: RobustnessRef,
    },
}

impl UuTerm {
    /// Checked constructor for [`UuTerm::ReferenceClass`] enforcing `KILL-EPI-4`.
    pub fn reference_class(
        basis: RefClassRef,
        epsilon: Probability,
        contamination: FamilyRef,
        decision_support: &Support,
        audit: Option<&RefClassAudit>,
    ) -> Result<Self, ClaimRefusal> {
        verify_kill_epi_4(basis, decision_support, audit)?;
        Ok(Self::ReferenceClass {
            basis,
            epsilon,
            contamination,
        })
    }

    /// Checked constructor for [`UuTerm::CatchAll`] enforcing `KILL-EPI-4`.
    pub fn catch_all(
        set: HypothesisSetRef,
        floor: Probability,
        basis: RefClassRef,
        decision_support: &Support,
        audit: Option<&RefClassAudit>,
    ) -> Result<Self, ClaimRefusal> {
        verify_kill_epi_4(basis, decision_support, audit)?;
        Ok(Self::CatchAll { set, floor, basis })
    }

    /// Documented `KILL-EPI-4` replacement path: substitutes a native-unit
    /// flip margin with no probability rendered.
    pub const fn kill_epi_4_fallback_flip_margin(witness: FlipWitnessRef) -> Self {
        Self::FlipMargin { witness }
    }

    pub const fn flip_margin(witness: FlipWitnessRef) -> Self {
        Self::FlipMargin { witness }
    }

    pub const fn decision_irrelevant(witness: RobustnessRef) -> Self {
        Self::DecisionIrrelevant { witness }
    }

    /// Returns the rendered probability if this term carries one.
    /// Always `None` for `FlipMargin` and `DecisionIrrelevant` (`KILL-EPI-4`).
    pub const fn rendered_probability(&self) -> Option<Probability> {
        match self {
            Self::ReferenceClass { epsilon, .. } => Some(*epsilon),
            Self::CatchAll { floor, .. } => Some(*floor),
            Self::FlipMargin { .. } | Self::DecisionIrrelevant { .. } => None,
        }
    }

    /// Reference class requiring `KILL-EPI-4` audit, if any.
    pub const fn audited_basis(&self) -> Option<RefClassRef> {
        match self {
            Self::ReferenceClass { basis, .. } | Self::CatchAll { basis, .. } => Some(*basis),
            Self::FlipMargin { .. } | Self::DecisionIrrelevant { .. } => None,
        }
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::ReferenceClass {
                basis,
                epsilon,
                contamination,
            } => {
                put_u8(out, 0);
                basis.encode_canonical(out);
                epsilon.encode_canonical(out);
                contamination.encode_canonical(out);
            }
            Self::CatchAll { set, floor, basis } => {
                put_u8(out, 1);
                set.encode_canonical(out);
                floor.encode_canonical(out);
                basis.encode_canonical(out);
            }
            Self::FlipMargin { witness } => {
                put_u8(out, 2);
                witness.encode_canonical(out);
            }
            Self::DecisionIrrelevant { witness } => {
                put_u8(out, 3);
                witness.encode_canonical(out);
            }
        }
    }
}

pub(crate) fn verify_kill_epi_4(
    basis: RefClassRef,
    decision_support: &Support,
    audit: Option<&RefClassAudit>,
) -> Result<(), ClaimRefusal> {
    let Some(record) = audit else {
        return Err(ClaimRefusal::pending_cv6(
            "KILL-EPI-4: reference class has no audit record for the decision's support; replace with UuTerm::FlipMargin and leave probability unstated",
        ));
    };
    if let Some(gap) = record.audit_gap(basis, decision_support) {
        return Err(ClaimRefusal::pending_cv6(format!(
            "KILL-EPI-4: reference class cannot be audited for the decision's support ({gap}); replace with UuTerm::FlipMargin and leave probability unstated"
        )));
    }
    Ok(())
}

/// Structured investigation case opened on a trigger Claim (§9.3, GB-EPI-4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InvestigationCase {
    trigger: ClaimId,
    affected: Vec<ClaimId>,
    competing_explanations: Vec<HypothesisRef>,
    candidate_probes: Vec<ProbeRef>,
    owner: OwnerRef,
    review_by: UtcMillis,
    disposition: Option<DispositionRef>,
}

impl InvestigationCase {
    pub fn new(
        trigger: ClaimId,
        affected: Vec<ClaimId>,
        competing_explanations: Vec<HypothesisRef>,
        candidate_probes: Vec<ProbeRef>,
        owner: OwnerRef,
        review_by: UtcMillis,
        disposition: Option<DispositionRef>,
    ) -> Self {
        Self {
            trigger,
            affected,
            competing_explanations,
            candidate_probes,
            owner,
            review_by,
            disposition,
        }
    }

    pub const fn trigger(&self) -> ClaimId {
        self.trigger
    }

    pub fn affected(&self) -> &[ClaimId] {
        &self.affected
    }

    pub fn competing_explanations(&self) -> &[HypothesisRef] {
        &self.competing_explanations
    }

    pub fn candidate_probes(&self) -> &[ProbeRef] {
        &self.candidate_probes
    }

    pub const fn owner(&self) -> OwnerRef {
        self.owner
    }

    pub const fn review_by(&self) -> UtcMillis {
        self.review_by
    }

    pub const fn disposition(&self) -> Option<DispositionRef> {
        self.disposition
    }

    pub fn to_canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        put_claim_id(&mut out, self.trigger);
        put_slice(&mut out, &self.affected, |o, c| put_claim_id(o, *c));
        put_slice(&mut out, &self.competing_explanations, |o, h| {
            h.encode_canonical(o);
        });
        put_slice(&mut out, &self.candidate_probes, |o, p| {
            p.encode_canonical(o);
        });
        self.owner.encode_canonical(&mut out);
        put_utc_millis(&mut out, self.review_by);
        put_option(&mut out, self.disposition.as_ref(), |o, d| {
            d.encode_canonical(o);
        });
        out
    }
}
