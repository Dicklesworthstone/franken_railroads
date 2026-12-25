//! Delivered-report materialization at a principal's resolved cut (BD-0070).
use crate::{claim::ROW_CROSS_COMPANY_WALL_CODE, guard::principal_safe_wall_refusal, *};
use frr_core::{ContentHash, refusal::Refusal, time::UtcMillis};

/// The continuation is an equality key, never authorization to bypass a fresh assessment.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct RecipientProjection {
    pub body: CanonicalClaim,
    pub features: FixedShape,
    pub assessment: UseAssessment,
    pub observed_at: UtcMillis,
    pub continuation: ContentHash,
}

/// Recheck the actor's actual read set before the values can cross into
/// either a report or a fitted comparator. Fail closed before disclosure.
pub(crate) fn delivered_inputs<Q: CanonicalQuantity>(
    claim: &Claim<Q>,
    body: &CanonicalClaim,
    at: &ClaimUse,
    cut: &ResolvedCut,
    ev: &dyn EvidenceRead,
) -> Option<std::collections::BTreeSet<ContentHash>> {
    let p = claim.provenance();
    let InformationCut::Actor { principal, .. } = cut.as_of().information() else {
        return None;
    };
    let (_, checked) = resolve(cut.as_of(), cut.lane_ceiling(), cut.roles(), ev).ok()?;
    let allowed = ev.read_set_members(cut.eligible())?;
    let used = ev.read_set_members(p.used_inputs())?;
    let matches = checked == at.cut()
        && p.cut() == checked
        && *principal == at.principal()
        && claim.scope() == at.expected_scope()
        && lane_permits(claim.licence().lane(), at.requested_lane())
        && used.is_subset(&allowed)
        && p.sources().iter().all(|s| used.contains(&s.digest()))
        && p.parents().iter().all(|c| used.contains(&c.digest()))
        && body.verify_digest().is_ok()
        && ev.claim(claim.id()).ok()?.eq(body);
    matches.then_some(used)
}

/// Only an already actor-scoped Claim may be rendered. Never re-label a truth
/// Claim by substituting the actor's cut. Recheck the actual read set and the
/// current permissions, then replace the internal view reference with one
/// derived solely from the delivered record.
pub fn project<Q: CanonicalQuantity>(
    claim: &Claim<Q>,
    at: &ClaimUse,
    ev: &dyn EvidenceRead,
) -> Result<RecipientProjection, Box<Refusal>> {
    let wall = || principal_safe_wall_refusal(ROW_CROSS_COMPANY_WALL_CODE, 1);
    let UseContext::Current { view, evaluated_at } = *at.context() else {
        return Err(wall());
    };
    let cut = ev.resolved_cut(at.cut()).map_err(|_| wall())?;
    let current = guard::checked_view(view, at, ev).map_err(|_| wall())?;
    #[cfg(feature = "mut-epi-truth-code")]
    let wall = || {
        eprintln!("MUTANT_ACTIVATED: mut-epi-truth-code (internal head selects refusal)");
        if current.dependency_heads() != cut.as_of().anchor() {
            principal_safe_wall_refusal(claim::ROW_STALE_ANCHOR_CODE, 1)
        } else {
            wall()
        }
    };
    let InformationCut::Actor {
        principal,
        delivery,
        ..
    } = cut.as_of().information()
    else {
        return Err(wall());
    };
    if current.delivery() != *delivery
        || ev.trusted_current_view(*principal, at.purpose()) != Some(view)
        || !matches!(at.purpose(), UsePurpose::Render | UsePurpose::Export)
    {
        return Err(wall());
    }
    let body = claim.canonical();
    delivered_inputs(claim, &body, at, &cut, ev).ok_or_else(wall)?;
    let assessed = UseService::new_uncached()
        .assess(claim.id(), at, ev)
        .map_err(|_| wall())?;
    let observed_at = cut.as_of().cutoff();
    #[cfg(feature = "mut-epi-truth-trigger")]
    let observed_at = {
        eprintln!("MUTANT_ACTIVATED: mut-epi-truth-trigger (trigger on internal commit)");
        ev.anchor_time(current.dependency_heads())
            .unwrap_or(observed_at)
    };
    let mut key = b"frr.claim.recipient.v1\0".to_vec();
    key.extend(at.cut().to_bytes());
    key.extend(claim.id().to_bytes());
    key.extend(assessed.redaction().to_bytes());
    key.extend(assessed.qualification().to_bytes());
    encode::put_licence_lane(&mut key, at.requested_lane());
    key.push(u8::from(at.purpose() == UsePurpose::Export));
    #[cfg(feature = "mut-epi-hidden-digest")]
    {
        eprintln!("MUTANT_ACTIVATED: mut-epi-hidden-digest (including internal dependency head)");
        key.extend(current.dependency_heads().to_bytes());
    }
    let continuation = ContentHash::hash(&key);
    let visible = UseService::build_current_use(
        at.cut(),
        *principal,
        at.purpose(),
        *at.expected_scope(),
        at.requested_lane(),
        CurrentUseViewRef::from_digest(continuation),
        evaluated_at,
    );
    let features = proj::encode_at(claim, observed_at).map_err(|_| wall())?;
    nl::Display {
        claim: body.id(),
        scope: Some(at.expected_scope()),
        features: &features,
        observed_at: Some(observed_at),
        count: None,
        explanation: None,
        repair_hint: None,
    }
    .checked(claim, Some(&assessed))?;
    Ok(RecipientProjection {
        body,
        features,
        assessment: assessed.rebuild_for_use(visible),
        observed_at,
        continuation,
    })
}
