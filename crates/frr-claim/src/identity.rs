//! Gauge checks the version links and support supplied by identity owners.
//! Roadbed and Rule Book determine the operative instruments and predicates.
use crate::*;
use frr_core::{ContentHash, money::Jurisdiction, time::SourceArtifactRef};

fn mismatch() -> ClaimRefusal {
    ClaimRefusal::registered_by_name(
        ROW_INVALID_SUPPORT_OPERATION,
        "unresolved, closed or mismatched subject or instrument",
        "frr-claim::identity",
    )
}

/// The owner's live projection must resolve uniquely to the *same version*.
/// A split or succession needs a new Claim even if names and geometry agree.
pub fn require_subject<Q: CanonicalQuantity>(
    claim: &Claim<Q>,
    targets: &[SubjectRef],
    component_open: bool,
) -> Result<(), ClaimRefusal> {
    let (true, [target], SpatialSupport::Point(subject)) =
        (component_open, targets, claim.scope().support().space())
    else {
        return Err(mismatch());
    };
    #[cfg(feature = "mut-epi-retarget-by-name")]
    if let (SubjectRef::Scenario(a), SubjectRef::Scenario(b)) = (subject, target)
        && a.digest() == b.digest()
        && a.version() != b.version()
    {
        eprintln!("MUTANT_ACTIVATED: mut-epi-retarget-by-name (reuse a retired scenario version)");
        return Ok(());
    }
    if subject != target {
        return Err(mismatch());
    }
    claim.verify_id()
}

/// Required citations projected by the instrument owner, independently of
/// the candidate Claim. The holder and each predicate have distinct witnesses.
#[derive(Debug, Clone, Copy)]
pub struct AccessSupport<'a> {
    pub jurisdiction: Option<Jurisdiction>,
    pub instrument: SourceArtifactRef,
    pub span: NetSpanVersionRef,
    pub activity: EstimandRef,
    pub holder: WitnessRef,
    pub predicates: &'a [WitnessRef],
    pub outcome: CategoryRef,
}

impl AccessSupport<'_> {
    /// Bind the title to its supplied jurisdiction. Never infer a legal
    /// regime from a connected span.
    pub fn vintage(&self) -> Result<VintageRef, ClaimRefusal> {
        let jurisdiction = self.jurisdiction;
        #[cfg(feature = "mut-epi-default-us")]
        let jurisdiction = jurisdiction.or_else(|| {
            eprintln!("MUTANT_ACTIVATED: mut-epi-default-us (imputed jurisdiction)");
            Some(Jurisdiction::Us)
        });
        let mut bytes = b"frr.claim.access.v1\0".to_vec();
        bytes.push(jurisdiction.ok_or_else(mismatch)?.code());
        bytes.extend(self.instrument.digest().as_bytes());
        Ok(VintageRef::from_digest(ContentHash::hash(&bytes)))
    }

    pub fn verify<Q: CanonicalQuantity>(&self, claim: &Claim<Q>) -> Result<(), ClaimRefusal> {
        require_subject(claim, &[SubjectRef::Network(self.span)], true)?;
        let proof = claim.provenance();
        let cited = proof.witnesses();
        if claim.scope().estimand() != self.activity
            || claim.scope().vintage() != self.vintage()?
            || !matches!(claim.value(),ClaimValue::Category(id) if *id == self.outcome)
            || !proof.sources().contains(&self.instrument)
            || !cited.contains(&self.holder)
            || self.predicates.is_empty()
            || self.predicates.iter().enumerate().any(|(i, w)| {
                *w == self.holder || self.predicates[..i].contains(w) || !cited.contains(w)
            })
        {
            return Err(mismatch());
        }
        Ok(())
    }
}
