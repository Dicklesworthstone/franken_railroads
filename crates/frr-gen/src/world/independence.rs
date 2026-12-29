//! Pre-score BET-7 admission (§14.4). Only the evaluator can freeze a
//! dependency review. Equality checks enforce that review, they cannot
//! establish scientific independence of two different programs.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FamilyWitness {
    pub manifest: FamilyManifest,
    pub disclosure_moments: Digest,
    pub intervention: Digest,
    /// Difference from the control in the intervention's declared units.
    pub response: i64,
}

pub struct Bet7Review {
    pub candidate: FamilyManifest,
    pub use_case: WorldUse,
    pub require_sign_contrast: bool,
    pub families: Vec<FamilyWitness>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct WitnessRefusal {
    pub eligible: usize,
}

fn overlaps(a: &FamilyManifest, b: &FamilyManifest) -> bool {
    a.id == b.id
        || a.implementation == b.implementation
        || a.equations == b.equations
        || (a.fitted_parameters.is_some() && a.fitted_parameters == b.fitted_parameters)
}

impl Evaluator {
    /// The claim commits the task, candidate and review. Never replace a
    /// panel in response to a candidate's proposed enrollment.
    pub fn freeze_bet7(&mut self, claim: Digest, review: Bet7Review) -> Result<(), WorldError> {
        let std::collections::btree_map::Entry::Vacant(entry) = self.reviews.entry(claim) else {
            return Err(invalid("dependency review already frozen"));
        };
        entry.insert(review);
        Ok(())
    }

    /// Count the actual enrollment before testing the sign condition. Do
    /// not count a second occurrence of a family, even under another ID.
    pub fn verify_bet7(
        &self,
        claim: Digest,
        candidate: &FamilyManifest,
        submitted: &[FamilyWitness],
    ) -> Result<usize, WitnessRefusal> {
        let review = self
            .reviews
            .get(&claim)
            .filter(|r| &r.candidate == candidate)
            .ok_or(WitnessRefusal { eligible: 0 })?;
        let mut counted = Vec::<&FamilyWitness>::new();
        for witness in &review.families {
            let m = &witness.manifest;
            if m.independence_review
                .is_some_and(|id| id.digest() != Digest::from_bytes([0; 32]))
                && m.recipe().is_ok()
                && m.eligible_uses.contains(&review.use_case)
                && !overlaps(m, candidate)
                && submitted.contains(witness)
                && !counted.iter().any(|w| overlaps(m, &w.manifest))
            {
                counted.push(witness);
            }
        }
        let eligible = counted.len();
        let contrast = || {
            counted.iter().any(|a| {
                counted.iter().any(|b| {
                    a.intervention == b.intervention
                        && a.disclosure_moments == b.disclosure_moments
                        && a.response < 0
                        && b.response > 0
                })
            })
        };
        if eligible < 2
            || eligible != submitted.len()
            || eligible != review.families.len()
            || (review.require_sign_contrast && !contrast())
        {
            Err(WitnessRefusal { eligible })
        } else {
            Ok(eligible)
        }
    }
}
