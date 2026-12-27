//! Resolve a single Waybill revision chain at its knowledge anchor (PO-SRC-10).
//! The gate is populated by the service from admitted, linked revisions. Neither
//! the caller nor the publication clock can supply proof of delivery.
use frr_claim::{
    AsOf, ClaimRefusal, EvidenceRead, InformationCut, ROW_HINDCAST_WITHOUT_WITNESS,
    ROW_INFORMATION_CUT_INELIGIBLE,
    cut::{ReplayTarget, actor_eligibility},
};

use crate::{
    admission::{AdmissionReceipt, ReadGate, ReadTarget},
    custody::Interpretation,
};

fn unavailable() -> ClaimRefusal {
    ClaimRefusal::registered_by_name(
        ROW_INFORMATION_CUT_INELIGIBLE,
        "no eligible revision at this cut",
        "frr-src::query",
    )
}

fn unwitnessed() -> ClaimRefusal {
    ClaimRefusal::registered_by_name(
        ROW_HINDCAST_WITHOUT_WITNESS,
        "no availability witness for this archive vintage",
        "frr-src::query",
    )
}

/// Select the last revision **inside** the pinned prefix that was admitted
/// for this use and delivered to the actor. Where admission times tie, the
/// committed predecessor order decides. A later delivery of a correction
/// never invalidates the earlier eligible version.
///
/// For hindcasts, select the witnessed vintage only. Gauge's full cut resolver
/// subsequently verifies the raw input closure and the archive bounds.
pub fn select<'a>(
    gate: &'a ReadGate,
    at: &AsOf,
    scope: &str,
    target: ReadTarget,
    evidence: &dyn EvidenceRead,
) -> Result<&'a (AdmissionReceipt, Interpretation), ClaimRefusal> {
    let mut candidates = gate
        .revisions()
        .iter()
        .rev()
        .skip_while(|(r, _)| r.anchor().committed_at() != at.anchor());
    let actor = match *at.information() {
        InformationCut::Actor {
            principal,
            visibility,
            delivery,
        } => {
            let replay = ReplayTarget {
                world: at.simulation().map(|s| s.world),
                generation: at
                    .simulation()
                    .and_then(|s| evidence.replay_generation(s.world)),
                simulation: at.simulation().is_some(),
            };
            let basis = evidence.actor_visibility_basis(principal, visibility, delivery);
            let permits =
                actor_eligibility(at.information(), &replay, basis.as_ref(), at.cutoff())?;
            Some((visibility, permits))
        }
        InformationCut::PublicHindcast {
            archive,
            availability,
        } => {
            let witness = evidence
                .availability_witness(availability)
                .ok_or_else(unwitnessed)?;
            if archive != at.anchor()
                || witness.archive != archive
                || frr_claim::release_eligibility(witness.released, at.cutoff())
                    != frr_claim::ReleaseEligibility::Eligible
            {
                return Err(unavailable());
            }
            let row = candidates.next().ok_or_else(unavailable)?;
            if !row.0.permits(&row.1, row.1.snapshot, scope, target) {
                return Err(unavailable());
            }
            return Ok(row);
        }
        InformationCut::TwinRecord => None,
    };
    for row in candidates {
        let (receipt, interpretation) = row;
        let anchor = receipt.anchor();
        let committed = evidence
            .anchor_time(anchor.committed_at())
            .ok_or_else(unavailable)?;
        if committed > at.cutoff()
            || anchor.first_known_at() > at.cutoff()
            || !receipt.permits(interpretation, interpretation.snapshot, scope, target)
        {
            continue;
        }
        if let Some((relation, eligibility)) = &actor {
            let datum = receipt.id().0;
            if !evidence
                .datum_visibility(*relation, datum)
                .is_some_and(|d| d.datum == datum && eligibility.admits(&d))
            {
                continue;
            }
        }
        return Ok(row);
    }
    Err(unavailable())
}
