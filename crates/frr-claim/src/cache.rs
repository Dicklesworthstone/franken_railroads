//! Current-use [`GuardCache`] with two-sided stability intervals and the
//! trusted [`UseService`] driver (BD-0019.4; plan §8.2, §8.6).
//!
//! Cache invariants:
//! - Full current-use key binds Claim, `EvidenceCutId`, authenticated principal
//!   & capability scope, `UsePurpose`, expected `ScopeKey`, `requested_lane`,
//!   `delivery`, `permissions`, `dependency_heads`, `qualification_ledger`, and
//!   the guard-set revision.
//! - A cached success is reused **only** when the key matches AND the requested
//!   `evaluated_at` lies inside the two-sided intersection of every guard's
//!   `stable_during` interval.
//! - Refusals and guards with `stable_during: None` are **never** cached.
//! - A cache hit rebuilds [`UseAssessment`] carrying the actual `evaluated_at`.
//! - Results are independent of request arrival order and match the uncached
//!   guard reference.
//! - Historical replay (`UseContext::Historical`) bypasses the current-use
//!   cache and reproduces its recorded [`UseAssessment`] after authorization
//!   checks, surviving later monitor suspensions or dependency replacements.

use std::collections::BTreeMap;

use frr_core::digest::{Blake3, ContentHash};
use frr_core::ids::{AnchorRef, ClaimId, EvidenceCutId, PrincipalRef};
use frr_core::lane::LicenceLane;
use frr_core::refusal::Refusal;
use frr_core::time::{Bound, Bounds, DeliveryCursor, UtcMillis};

use crate::claim::{
    ROW_ACCESS_BOUNDARY_CODE, ROW_CROSS_COMPANY_WALL_CODE, ROW_INVALID_SUPPORT_OPERATION,
    ROW_LICENCE_LANE_BLOCKED_CODE, ROW_STALE_ANCHOR_CODE, registered_refusal_by_code,
    registered_refusal_by_name,
};
use crate::cut::ROW_INFORMATION_CUT_INELIGIBLE;
use crate::guard::{
    AnchorDeliveryVintageGuard, ClaimGuard, ClaimUse, CurrentUseView,
    IdentifiabilityUncertaintyGuard, LicenceWallDisclosureGuard, SupportArithmeticGuard,
    UseAssessment, UseContext, UsePurpose, lane_permits, principal_safe_wall_refusal,
};
use crate::provenance::{EvidenceRead, GuardWitness};
use crate::scope::{
    AccessScopeRef, AssessmentRef, Availability, CurrentUseViewRef, LedgerPositionRef,
    PermissionRevisionRef, QualificationStateRef, RedactionRef, ScopeKey,
};

/// Canonical key for the current-use [`GuardCache`] (§8.2).
///
/// Every revision, principal, purpose, scope, lane, cut, delivery cursor,
/// dependency head, and guard-set revision participates in equality so no two
/// distinct use contexts can cross-reuse an entry.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct CurrentUseCacheKey {
    claim: ClaimId,
    cut: EvidenceCutId,
    principal: PrincipalRef,
    capabilities: AccessScopeRef,
    purpose: UsePurpose,
    expected_scope_digest: ContentHash,
    requested_lane: LicenceLane,
    delivery_bytes: Option<Vec<u8>>,
    permissions: PermissionRevisionRef,
    dependency_heads: AnchorRef,
    qualification_ledger: LedgerPositionRef,
    guard_set_revision: ContentHash,
}

impl CurrentUseCacheKey {
    fn new(
        claim: ClaimId,
        use_at: &ClaimUse,
        view: &CurrentUseView,
        guard_set_revision: ContentHash,
    ) -> Self {
        let mut scope_bytes = Vec::with_capacity(128);
        use_at.expected_scope().encode_canonical(&mut scope_bytes);
        Self {
            claim,
            cut: use_at.cut(),
            principal: view.principal(),
            capabilities: view.capabilities(),
            purpose: view.purpose(),
            expected_scope_digest: Blake3::hash(&scope_bytes),
            requested_lane: use_at.requested_lane(),
            delivery_bytes: view.delivery().map(DeliveryCursor::to_bytes),
            permissions: view.permissions(),
            dependency_heads: view.dependency_heads(),
            qualification_ledger: view.qualification_ledger(),
            guard_set_revision,
        }
    }
}

/// Cached successful evaluation bound to its exact two-sided stability
/// intersection.
#[derive(Debug, Clone)]
struct CachedSuccess {
    stable_during: Bounds<UtcMillis>,
    template: UseAssessment,
}

/// Check whether `instant` lies inside two-sided interval `bounds`.
pub fn bounds_contains(bounds: Bounds<UtcMillis>, instant: UtcMillis) -> bool {
    let lower_ok = match bounds.lower() {
        Bound::Unbounded => true,
        Bound::Closed(lo) => instant >= *lo,
        Bound::Open(lo) => instant > *lo,
    };
    let upper_ok = match bounds.upper() {
        Bound::Unbounded => true,
        Bound::Closed(hi) => instant <= *hi,
        Bound::Open(hi) => instant < *hi,
    };
    lower_ok && upper_ok
}

/// Compute the stricter (greater) of two lower bounds.
fn max_lower(a: Bound<UtcMillis>, b: Bound<UtcMillis>) -> Bound<UtcMillis> {
    match (a, b) {
        (Bound::Unbounded, other) | (other, Bound::Unbounded) => other,
        (Bound::Closed(x), Bound::Closed(y)) => Bound::Closed(x.max(y)),
        (Bound::Open(x), Bound::Open(y)) => Bound::Open(x.max(y)),
        (Bound::Closed(c), Bound::Open(o)) | (Bound::Open(o), Bound::Closed(c)) => {
            if c > o {
                Bound::Closed(c)
            } else {
                // At c == o, Open(o) is strictly tighter than Closed(c).
                Bound::Open(o)
            }
        }
    }
}

/// Compute the stricter (lesser) of two upper bounds.
fn min_upper(a: Bound<UtcMillis>, b: Bound<UtcMillis>) -> Bound<UtcMillis> {
    match (a, b) {
        (Bound::Unbounded, other) | (other, Bound::Unbounded) => other,
        (Bound::Closed(x), Bound::Closed(y)) => Bound::Closed(x.min(y)),
        (Bound::Open(x), Bound::Open(y)) => Bound::Open(x.min(y)),
        (Bound::Closed(c), Bound::Open(o)) | (Bound::Open(o), Bound::Closed(c)) => {
            if c < o {
                Bound::Closed(c)
            } else {
                // At c == o, Open(o) is strictly tighter than Closed(c).
                Bound::Open(o)
            }
        }
    }
}

/// Compute the two-sided intersection of two stability intervals; returns
/// `None` if the intersection is empty.
pub fn intersect_stability(
    a: Bounds<UtcMillis>,
    b: Bounds<UtcMillis>,
) -> Option<Bounds<UtcMillis>> {
    let lower = max_lower(*a.lower(), *b.lower());
    let upper = min_upper(*a.upper(), *b.upper());
    let empty = match (lower, upper) {
        (Bound::Closed(lo), Bound::Closed(hi)) => lo > hi,
        (Bound::Closed(lo), Bound::Open(hi))
        | (Bound::Open(lo), Bound::Closed(hi))
        | (Bound::Open(lo), Bound::Open(hi)) => lo >= hi,
        _ => false,
    };
    if empty {
        return None;
    }
    Bounds::new(lower, upper).ok()
}

/// Compute the common two-sided stability intersection over all guard witnesses.
/// Returns `None` if **any** guard returned `stable_during: None` (point-only /
/// unknown stability horizon) or if the intersection is empty.
pub fn common_stability_interval(witnesses: &[GuardWitness]) -> Option<Bounds<UtcMillis>> {
    let mut acc = Bounds::new(Bound::Unbounded, Bound::Unbounded).ok()?;
    for w in witnesses {
        let interval = w.stable_during()?;
        acc = intersect_stability(acc, interval)?;
    }
    Some(acc)
}

/// In-memory current-use cache keyed by full [`CurrentUseCacheKey`] and gated
/// by two-sided stability intervals (§8.2, BD-0019.4).
#[derive(Debug, Default, Clone)]
pub struct GuardCache {
    entries: BTreeMap<CurrentUseCacheKey, Vec<CachedSuccess>>,
    hits: u64,
    misses: u64,
}

impl GuardCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub const fn hits(&self) -> u64 {
        self.hits
    }

    pub const fn misses(&self) -> u64 {
        self.misses
    }

    pub fn entry_count(&self) -> usize {
        self.entries.values().map(Vec::len).sum()
    }

    fn lookup(
        &mut self,
        key: &CurrentUseCacheKey,
        evaluated_at: UtcMillis,
        use_at: &ClaimUse,
    ) -> Option<UseAssessment> {
        if let Some(bucket) = self.entries.get(key) {
            for cached in bucket {
                if bounds_contains(cached.stable_during, evaluated_at) {
                    self.hits += 1;
                    return Some(cached.template.rebuild_for_use(use_at.clone()));
                }
            }
        }
        self.misses += 1;
        None
    }

    fn insert(
        &mut self,
        key: CurrentUseCacheKey,
        stable_during: Bounds<UtcMillis>,
        template: UseAssessment,
    ) {
        let bucket = self.entries.entry(key).or_default();
        if !bucket.iter().any(|e| e.stable_during == stable_during) {
            bucket.push(CachedSuccess {
                stable_during,
                template,
            });
        }
    }
}

/// Trusted use-time service driver: the sole public constructor of [`ClaimUse`]
/// and orchestrator of §8.3 guard rows (1)–(4), extra guards, and [`GuardCache`]
/// (BD-0019.4).
pub struct UseService {
    guards: Vec<Box<dyn ClaimGuard>>,
    guard_set_revision: ContentHash,
    cache: Option<GuardCache>,
}

impl UseService {
    /// Construct a `UseService` running built-in §8.3 guard rows (1)–(4) with
    /// caching enabled.
    pub fn new_cached() -> Self {
        Self::with_guards(Self::builtin_guards(), true)
    }

    /// Construct an uncached reference `UseService` running built-in §8.3
    /// guard rows (1)–(4) fresh on every call.
    pub fn new_uncached() -> Self {
        Self::with_guards(Self::builtin_guards(), false)
    }

    /// Construct a `UseService` with built-in rows (1)–(4) plus extra custom
    /// guards (e.g., counting, point-only, or domain-specific guards).
    pub fn with_extra_guards(extra: Vec<Box<dyn ClaimGuard>>, cached: bool) -> Self {
        let mut guards = Self::builtin_guards();
        guards.extend(extra);
        Self::with_guards(guards, cached)
    }

    /// Construct a `UseService` with an explicit guard pipeline.
    pub fn with_guards(guards: Vec<Box<dyn ClaimGuard>>, cached: bool) -> Self {
        let mut rev_input = b"frr.claim.use_service.guards.v1\0".to_vec();
        rev_input.extend_from_slice(&(guards.len() as u64).to_be_bytes());
        let guard_set_revision = Blake3::hash(&rev_input);
        Self {
            guards,
            guard_set_revision,
            cache: cached.then(GuardCache::new),
        }
    }

    fn builtin_guards() -> Vec<Box<dyn ClaimGuard>> {
        vec![
            Box::new(AnchorDeliveryVintageGuard),
            Box::new(SupportArithmeticGuard),
            Box::new(IdentifiabilityUncertaintyGuard),
            Box::new(LicenceWallDisclosureGuard),
        ]
    }

    /// Inspect cache telemetry when caching is enabled.
    pub fn cache(&self) -> Option<&GuardCache> {
        self.cache.as_ref()
    }

    /// Build a trusted current-use [`ClaimUse`] bound to an already-resolved
    /// [`EvidenceCutId`], trusted [`CurrentUseViewRef`], and `evaluated_at`.
    pub fn build_current_use(
        cut: EvidenceCutId,
        principal: PrincipalRef,
        purpose: UsePurpose,
        expected_scope: ScopeKey,
        requested_lane: LicenceLane,
        view: CurrentUseViewRef,
        evaluated_at: UtcMillis,
    ) -> ClaimUse {
        ClaimUse::new_trusted(
            cut,
            principal,
            purpose,
            expected_scope,
            requested_lane,
            UseContext::Current { view, evaluated_at },
        )
    }

    /// Build a trusted historical-replay [`ClaimUse`] bound to an
    /// already-resolved [`EvidenceCutId`] and recorded [`AssessmentRef`].
    pub fn build_historical_use(
        cut: EvidenceCutId,
        principal: PrincipalRef,
        purpose: UsePurpose,
        expected_scope: ScopeKey,
        requested_lane: LicenceLane,
        assessment: AssessmentRef,
    ) -> ClaimUse {
        ClaimUse::new_trusted(
            cut,
            principal,
            purpose,
            expected_scope,
            requested_lane,
            UseContext::Historical { assessment },
        )
    }

    /// Assess whether `claim` may be used under `use_at`, using [`GuardCache`]
    /// for eligible current uses and replaying recorded assessments verbatim
    /// for historical uses (BD-0019.4).
    pub fn assess(
        &mut self,
        claim: ClaimId,
        use_at: &ClaimUse,
        evidence: &dyn EvidenceRead,
    ) -> Result<UseAssessment, Box<Refusal>> {
        match use_at.context() {
            UseContext::Historical { assessment } => {
                // Historical replay is never eligible as a current decision
                // input or effect reference (§8.2).
                if matches!(
                    use_at.purpose(),
                    UsePurpose::DecisionInput | UsePurpose::EffectReference
                ) {
                    return Err(registered_refusal_by_code(
                        ROW_ACCESS_BOUNDARY_CODE,
                        "historical UseAssessment is never eligible as a current decision input or effect reference",
                        "frr-claim::use_service::historical_purpose",
                    ));
                }
                let recorded = evidence.assessment(*assessment)?;
                if recorded.claim() != claim {
                    return Err(registered_refusal_by_code(
                        ROW_ACCESS_BOUNDARY_CODE,
                        "recorded historical UseAssessment references a different ClaimId",
                        "frr-claim::use_service::historical_claim",
                    ));
                }
                if recorded.use_at().cut() != use_at.cut() {
                    return Err(registered_refusal_by_name(
                        ROW_INFORMATION_CUT_INELIGIBLE,
                        "historical replay EvidenceCutId disagrees with recorded UseAssessment cut",
                        "frr-claim::use_service::historical_cut",
                    ));
                }
                if recorded.use_at().expected_scope() != use_at.expected_scope() {
                    return Err(registered_refusal_by_name(
                        ROW_INVALID_SUPPORT_OPERATION,
                        "historical replay expected_scope disagrees with recorded UseAssessment scope",
                        "frr-claim::use_service::historical_scope",
                    ));
                }
                if !lane_permits(recorded.use_at().requested_lane(), use_at.requested_lane()) {
                    let code = if recorded.use_at().requested_lane() == LicenceLane::Private {
                        ROW_CROSS_COMPANY_WALL_CODE
                    } else {
                        ROW_LICENCE_LANE_BLOCKED_CODE
                    };
                    return Err(principal_safe_wall_refusal(code, 1));
                }
                // Retrieval authorization check against current principal.
                if !evidence.historical_retrieval_authorized(use_at.principal(), *assessment) {
                    return Err(registered_refusal_by_code(
                        ROW_ACCESS_BOUNDARY_CODE,
                        "current principal is not authorized to retrieve this historical UseAssessment",
                        "frr-claim::use_service::historical_authz",
                    ));
                }
                Ok(recorded)
            }
            UseContext::Current { view, evaluated_at } => {
                // Resolve current view up front so the cache key binds every
                // trusted revision (permissions, delivery, dependency heads,
                // qualification ledger, capabilities).
                let current_view = evidence.current_view(*view)?;

                // Validate trusted current view binding & freshness BEFORE
                // consulting the cache so a caller replaying a superseded
                // CurrentUseViewRef or older dependency_heads anchor can NEVER
                // receive a warm cache hit (BD-0019.4 test 8).
                if current_view.principal() != use_at.principal()
                    || current_view.purpose() != use_at.purpose()
                {
                    return Err(registered_refusal_by_code(
                        ROW_ACCESS_BOUNDARY_CODE,
                        "CurrentUseView principal or purpose disagrees with ClaimUse",
                        "frr-claim::use_service::view_binding",
                    ));
                }
                if let Some(trusted_ref) =
                    evidence.trusted_current_view(use_at.principal(), use_at.purpose())
                    && trusted_ref != *view
                {
                    return Err(registered_refusal_by_code(
                        ROW_STALE_ANCHOR_CODE,
                        "superseded CurrentUseViewRef rejected before cache lookup",
                        "frr-claim::use_service::caller_view",
                    ));
                }
                if let Some(trusted_head) =
                    evidence.trusted_dependency_head(use_at.principal(), use_at.purpose())
                    && let (Some(supplied_ts), Some(trusted_ts)) = (
                        evidence.anchor_time(current_view.dependency_heads()),
                        evidence.anchor_time(trusted_head),
                    )
                    && supplied_ts < trusted_ts
                {
                    return Err(registered_refusal_by_code(
                        ROW_STALE_ANCHOR_CODE,
                        "supplied dependency_heads anchor is older than trusted current anchor",
                        "frr-claim::use_service::caller_anchor",
                    ));
                }

                // MF-2 (BD-0020 test 11): a scoped grant the visibility relation has withdrawn is
                // refused before the cache lookup, so a warm hit cannot outlive the withdrawal.
                if evidence.actor_grant_withdrawn(use_at.principal(), use_at.cut()) {
                    return Err(registered_refusal_by_code(
                        ROW_ACCESS_BOUNDARY_CODE,
                        "the visibility relation withdrew this principal's scoped grant",
                        "frr-claim::use_service::grant_withdrawn",
                    ));
                }

                let cache_key =
                    CurrentUseCacheKey::new(claim, use_at, &current_view, self.guard_set_revision);

                if let Some(cache) = self.cache.as_mut()
                    && let Some(hit) = cache.lookup(&cache_key, *evaluated_at, use_at)
                {
                    return Ok(hit);
                }

                // Run every guard fresh. Any refusal short-circuits and is
                // NEVER cached (BD-0019.4 test 6).
                let mut witnesses = Vec::with_capacity(self.guards.len());
                for guard in &self.guards {
                    let witness = guard.check(claim, use_at, evidence)?;
                    witnesses.push(witness);
                }

                let meta = evidence.claim_guard_meta(claim);
                let freshness = meta
                    .as_ref()
                    .map_or(Availability::Current, |m| m.availability);
                let redaction = meta.as_ref().map_or_else(
                    || RedactionRef::new(Blake3::hash(b"default_redaction"), 1),
                    |m| m.redaction,
                );
                let qualification = meta.as_ref().map_or_else(
                    || QualificationStateRef::new(Blake3::hash(b"default_qualification"), 1),
                    |m| m.qualification_state,
                );

                let assessment = UseAssessment::new(
                    claim,
                    use_at.clone(),
                    freshness,
                    redaction,
                    qualification,
                    witnesses,
                );

                // Cache ONLY if every guard provided a stability interval AND
                // their two-sided intersection contains `evaluated_at` (tests 1–5).
                if let Some(cache) = self.cache.as_mut()
                    && let Some(common) = common_stability_interval(assessment.witnesses())
                    && bounds_contains(common, *evaluated_at)
                {
                    cache.insert(cache_key, common, assessment.clone());
                }

                Ok(assessment)
            }
        }
    }
}
