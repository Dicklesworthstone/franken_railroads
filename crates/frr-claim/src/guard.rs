//! Use-time guards (`ClaimGuard`, `ClaimUse`, `UseContext`, `UseAssessment`,
//! `CurrentUseView`, `ResolvedCheck`, `EmitClaims`), built-in §8.3 guard rows
//! (1)–(4), and the pure in-memory `FixtureEvidence` test port (BD-0019.4;
//! plan §8.2, §8.3, §8.6, §40.2).
//!
//! `ClaimUse` and `UseContext` intentionally do **not** implement
//! `Deserialize`, and `ClaimUse` accepts only an [`EvidenceCutId`], never an
//! unresolved [`crate::cut::AsOf`].
//!
//! # Compile-fail proofs (BD-0019.3 test 10 & BD-0019.4 test 8)
//!
//! Passing an [`crate::cut::AsOf`] where [`ClaimUse`] requires an
//! [`EvidenceCutId`] must fail to compile:
//!
//! ```compile_fail,E0308
//! use frr_claim::cache::UseService;
//! use frr_claim::cut::{AsOf, InformationCut};
//! use frr_claim::guard::UsePurpose;
//! use frr_claim::scope::{
//!     CurrentUseViewRef, EstimandRef, PeriodRef, PopulationRef, RoleBinding, ScopeKey,
//!     SpatialSupport, SubjectRef, Support, VintageRef,
//! };
//! use frr_core::digest::ContentHash;
//! use frr_core::ids::{AnchorRef, PrincipalId, PrincipalKind, PrincipalRef};
//! use frr_core::lane::LicenceLane;
//! use frr_core::time::UtcMillis;
//!
//! let h = ContentHash::from_bytes([1u8; 32]);
//! let as_of = AsOf::new(AnchorRef::from_digest(h), UtcMillis::new(1000), InformationCut::TwinRecord, None);
//! let principal = PrincipalRef { id: PrincipalId::new(1), kind: PrincipalKind::Llm, registry_head: h };
//! let scope = ScopeKey::new(
//!     EstimandRef::new(h, 1),
//!     Support::new(SpatialSupport::Point(SubjectRef::Asset(frr_claim::scope::AssetVersionRef::new(h, 1))), PeriodRef::new(h, 1), PopulationRef::new(h, 1)),
//!     VintageRef::new(h, 1),
//!     RoleBinding::NotEvidenceForFitOrScore,
//! );
//! let _ = UseService::build_current_use(
//!     as_of,
//!     principal,
//!     UsePurpose::Render,
//!     scope,
//!     LicenceLane::Open,
//!     CurrentUseViewRef::new(h, 1),
//!     UtcMillis::new(1000),
//! );
//! ```
//!
//! Attempting to deserialize `UseContext` directly from a caller payload must
//! fail to compile (`UseContext` has no `Deserialize` impl):
//!
//! ```compile_fail,E0277
//! use frr_claim::guard::UseContext;
//! let _: UseContext = serde_json::from_str("{}").unwrap();
//! ```

use std::collections::{BTreeMap, BTreeSet};

use frr_core::digest::{Blake3, ContentHash};
use frr_core::gauge_wire::{CheckReceiptRef, ClaimType};
use frr_core::ids::{AnchorRef, ClaimId, EvidenceCutId, PrincipalRef, UnitRef};
use frr_core::lane::LicenceLane;
use frr_core::refusal::Refusal;
use frr_core::time::{
    AvailabilityWitnessRef, Bound, Bounds, DeliveryCursor, SourceArtifactRef, UtcMillis,
};
use serde::{Deserialize, Serialize};

use crate::claim::{
    CanonicalClaim, ROW_ACCESS_BOUNDARY_CODE, ROW_CROSS_COMPANY_WALL_CODE, ROW_DIGEST_FAILURE_CODE,
    ROW_INCOMPATIBLE_QUANTITY_BASIS, ROW_INVALID_SUPPORT_OPERATION, ROW_LICENCE_LANE_BLOCKED_CODE,
    ROW_QUALIFICATION_MISSING_CODE, ROW_RECEIPT_SCOPE_MISMATCH_CODE, ROW_STALE_ANCHOR_CODE,
    ROW_UNIDENTIFIED_CODE, ROW_UNSUPPORTED_SHARED_TRACK_CODE, ROW_WITHDRAWN_BY_KILL_CODE,
    registered_refusal_by_code, registered_refusal_by_name,
};
use crate::cut::{
    AsOf, AvailabilityWitnessRecord, CutInputManifest, ROW_INFORMATION_CUT_INELIGIBLE, ResolvedCut,
    verify_resolved_cut,
};
use crate::promote::{CheckManifest, QualificationRecord, committed_by, use_ledger};
use crate::provenance::{EvidenceRead, GuardWitness, ProducerAccessProof};
use crate::scope::{
    About, AccessScopeRef, AssessmentRef, Availability, CalibrationStatus, CurrentUseViewRef,
    EstimandRef, EvaluationScopeRef, GuardId, GuardRevisionRef, LedgerPositionRef,
    PermissionRevisionRef, ProducerRef, QualificationStateRef, ReadSetRef, RedactionRef,
    RefClassRef, RolePlanRef, ScopeKey, SpatialSupport, VerdictRef, VisibilityRelationRef,
};
use crate::uu::RefClassAudit;

/// Registered guard identifier for §8.3 Row (1): Anchor, delivery, vintage,
/// freshness, and dependency heads.
pub fn guard_id_anchor_delivery_vintage() -> GuardId {
    GuardId::new(
        Blake3::hash(b"frr.claim.guard.row1.anchor_delivery_vintage"),
        1,
    )
}

/// Registered guard identifier for §8.3 Row (2): Support and arithmetic basis.
pub fn guard_id_support_arithmetic() -> GuardId {
    GuardId::new(Blake3::hash(b"frr.claim.guard.row2.support_arithmetic"), 1)
}

/// Registered guard identifier for §8.3 Row (3): Identifiability, uncertainty,
/// applicability, and exactly-one UU term.
pub fn guard_id_identifiability_uncertainty() -> GuardId {
    GuardId::new(
        Blake3::hash(b"frr.claim.guard.row3.identifiability_uncertainty"),
        1,
    )
}

/// Registered guard identifier for §8.3 Row (4): Licensing, walls, grants, and
/// disclosure policy.
pub fn guard_id_licence_wall_disclosure() -> GuardId {
    GuardId::new(
        Blake3::hash(b"frr.claim.guard.row4.licence_wall_disclosure"),
        1,
    )
}

fn builtin_guard_revision() -> GuardRevisionRef {
    GuardRevisionRef::new(Blake3::hash(b"frr.claim.guard.builtin.rev1"), 1)
}

/// Consumer purpose of a Claim use (§8.2, BD-0019.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsePurpose {
    Render,
    Export,
    DecisionInput,
    EffectReference,
}

/// Trusted evaluation context split between historical replay and current use
/// (§8.2, BD-0019.4).
///
/// Intentionally does **not** implement `Deserialize`: callers never supply a
/// serialized `UseContext` over a request boundary.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(tag = "context_kind", rename_all = "snake_case")]
pub enum UseContext {
    /// Replays a recorded [`UseAssessment`] at its original evidence cut.
    Historical { assessment: AssessmentRef },
    /// Current evaluation bound to committed permission, delivery,
    /// dependency-head, and qualification-ledger revisions at `evaluated_at`.
    Current {
        view: CurrentUseViewRef,
        evaluated_at: UtcMillis,
    },
}

/// Authorized Claim use request consumed by [`ClaimGuard::check`] and
/// [`crate::cache::UseService::assess`] (§8.2, BD-0019.4).
///
/// All fields are private; constructed exclusively through
/// [`crate::cache::UseService`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct ClaimUse {
    cut: EvidenceCutId,
    principal: PrincipalRef,
    purpose: UsePurpose,
    expected_scope: ScopeKey,
    requested_lane: LicenceLane,
    context: UseContext,
}

impl ClaimUse {
    pub(crate) fn new_trusted(
        cut: EvidenceCutId,
        principal: PrincipalRef,
        purpose: UsePurpose,
        expected_scope: ScopeKey,
        requested_lane: LicenceLane,
        context: UseContext,
    ) -> Self {
        Self {
            cut,
            principal,
            purpose,
            expected_scope,
            requested_lane,
            context,
        }
    }

    pub const fn cut(&self) -> EvidenceCutId {
        self.cut
    }

    pub const fn principal(&self) -> PrincipalRef {
        self.principal
    }

    pub const fn purpose(&self) -> UsePurpose {
        self.purpose
    }

    pub const fn expected_scope(&self) -> &ScopeKey {
        &self.expected_scope
    }

    pub const fn requested_lane(&self) -> LicenceLane {
        self.requested_lane
    }

    pub const fn context(&self) -> &UseContext {
        &self.context
    }
}

/// Separate use-time answer referencing an immutable [`ClaimId`] without ever
/// mutating the canonical Claim body (§8.2, BD-0019.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UseAssessment {
    claim: ClaimId,
    use_at: ClaimUse,
    freshness: Availability,
    redaction: RedactionRef,
    qualification: QualificationStateRef,
    witnesses: Vec<GuardWitness>,
}

impl UseAssessment {
    pub fn new(
        claim: ClaimId,
        use_at: ClaimUse,
        freshness: Availability,
        redaction: RedactionRef,
        qualification: QualificationStateRef,
        witnesses: Vec<GuardWitness>,
    ) -> Self {
        Self {
            claim,
            use_at,
            freshness,
            redaction,
            qualification,
            witnesses,
        }
    }

    pub const fn claim(&self) -> ClaimId {
        self.claim
    }

    pub const fn use_at(&self) -> &ClaimUse {
        &self.use_at
    }

    pub const fn freshness(&self) -> Availability {
        self.freshness
    }

    pub const fn redaction(&self) -> RedactionRef {
        self.redaction
    }

    pub const fn qualification(&self) -> QualificationStateRef {
        self.qualification
    }

    pub fn witnesses(&self) -> &[GuardWitness] {
        &self.witnesses
    }

    /// Rebuild a cache-hit assessment carrying the actual `new_use_at` (with
    /// its actual `evaluated_at`) while preserving static witnesses.
    pub(crate) fn rebuild_for_use(&self, new_use_at: ClaimUse) -> Self {
        Self {
            claim: self.claim,
            use_at: new_use_at,
            freshness: self.freshness,
            redaction: self.redaction,
            qualification: self.qualification,
            witnesses: self.witnesses.clone(),
        }
    }
}

/// Trait implemented by any typed artifact citing canonical Claims (§8.2).
pub trait EmitClaims {
    fn claim_refs(&self) -> &[ClaimId];
}

impl EmitClaims for UseAssessment {
    fn claim_refs(&self) -> &[ClaimId] {
        std::slice::from_ref(&self.claim)
    }
}

/// Committed current-use context resolved by the trusted service adapter and
/// supplied as explicit input to Gauge (§8.2, §8.6, BD-0019.4).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurrentUseView {
    principal: PrincipalRef,
    capabilities: AccessScopeRef,
    purpose: UsePurpose,
    delivery: Option<DeliveryCursor>,
    permissions: PermissionRevisionRef,
    dependency_heads: AnchorRef,
    qualification_ledger: LedgerPositionRef,
}

impl CurrentUseView {
    pub const fn new(
        principal: PrincipalRef,
        capabilities: AccessScopeRef,
        purpose: UsePurpose,
        delivery: Option<DeliveryCursor>,
        permissions: PermissionRevisionRef,
        dependency_heads: AnchorRef,
        qualification_ledger: LedgerPositionRef,
    ) -> Self {
        Self {
            principal,
            capabilities,
            purpose,
            delivery,
            permissions,
            dependency_heads,
            qualification_ledger,
        }
    }

    pub const fn principal(&self) -> PrincipalRef {
        self.principal
    }

    pub const fn capabilities(&self) -> AccessScopeRef {
        self.capabilities
    }

    pub const fn purpose(&self) -> UsePurpose {
        self.purpose
    }

    pub const fn delivery(&self) -> Option<DeliveryCursor> {
        self.delivery
    }

    pub const fn permissions(&self) -> PermissionRevisionRef {
        self.permissions
    }

    pub const fn dependency_heads(&self) -> AnchorRef {
        self.dependency_heads
    }

    pub const fn qualification_ledger(&self) -> LedgerPositionRef {
        self.qualification_ledger
    }
}

/// Immutable check record returned by [`EvidenceRead::resolve_check`] (§8.3,
/// plan line 1993; declared once in `frr-claim` per BD-0019.4 polish round 4).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolvedCheck {
    receipt: ContentHash,
    kind: Option<ClaimType>,
    specification: ContentHash,
    producer: ProducerRef,
    evaluated_subject: ContentHash,
    scope: EvaluationScopeRef,
    result: VerdictRef,
}

impl ResolvedCheck {
    pub const fn new(
        receipt: ContentHash,
        kind: Option<ClaimType>,
        specification: ContentHash,
        producer: ProducerRef,
        evaluated_subject: ContentHash,
        scope: EvaluationScopeRef,
        result: VerdictRef,
    ) -> Self {
        Self {
            receipt,
            kind,
            specification,
            producer,
            evaluated_subject,
            scope,
            result,
        }
    }

    pub const fn receipt(&self) -> ContentHash {
        self.receipt
    }

    pub const fn kind(&self) -> Option<ClaimType> {
        self.kind
    }

    pub const fn specification(&self) -> ContentHash {
        self.specification
    }

    pub const fn producer(&self) -> ProducerRef {
        self.producer
    }

    pub const fn evaluated_subject(&self) -> ContentHash {
        self.evaluated_subject
    }

    pub const fn scope(&self) -> EvaluationScopeRef {
        self.scope
    }

    pub const fn result(&self) -> VerdictRef {
        self.result
    }
}

/// Use-time guard trait (§8.2, BD-0019.4).
pub trait ClaimGuard {
    fn check(
        &self,
        claim: ClaimId,
        use_at: &ClaimUse,
        evidence: &dyn EvidenceRead,
    ) -> Result<GuardWitness, Box<Refusal>>;
}

/// Status of a Claim's required dependency closure against a current view's
/// `dependency_heads` (§8.2, BD-0019.4 test 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DependencyHeadStatus {
    Current,
    Stale,
    Conflicted,
}

/// Structured guard-relevant metadata for a registered [`CanonicalClaim`],
/// resolved by [`EvidenceRead`] without requiring `frr-claim` to decode
/// arbitrary subsystem quantity types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimGuardMeta {
    pub scope: ScopeKey,
    pub unit: UnitRef,
    pub lane: LicenceLane,
    pub availability: Availability,
    pub decision_facing: bool,
    /// Number of decision-facing residual uncertainty terms attached (must be
    /// exactly `1` on decision-facing uses per §8.3 Row 3, BD-0019.4 test 11).
    pub uu_term_count: u8,
    pub within_applicability_domain: bool,
    /// True if the Claim requests a public segment-density operator split
    /// disallowed by OD-05's default.
    pub od05_public_operator_split: bool,
    /// Optional freshness window `[fresh_from, fresh_until)` during which the
    /// Claim remains `Availability::Current`.
    pub freshness_window: Option<Bounds<UtcMillis>>,
    /// Principal-specific redaction handle for `UseAssessment`.
    pub redaction: RedactionRef,
    /// Qualification state handle for `UseAssessment`.
    pub qualification_state: QualificationStateRef,
    /// Optional explicit unit expected for `SupportArithmeticGuard` mismatch checks.
    pub expected_unit: Option<UnitRef>,
}

/// Half-open permission grant validity window `[activate_at, expire_at)` for
/// testing two-sided stability bounds (BD-0019.4 tests 2–4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrantWindow {
    pub activate_at: UtcMillis,
    pub expire_at: UtcMillis,
}

impl GrantWindow {
    /// Checked half-open `[activate_at, expire_at)` bounds; returns `None` if
    /// `activate_at >= expire_at` (empty or inverted grant window).
    pub fn checked_bounds(self) -> Option<Bounds<UtcMillis>> {
        if self.activate_at >= self.expire_at {
            return None;
        }
        Bounds::new(Bound::Closed(self.activate_at), Bound::Open(self.expire_at)).ok()
    }

    pub fn bounds(self) -> Bounds<UtcMillis> {
        self.checked_bounds()
            .expect("grant window requires activate_at < expire_at")
    }

    pub fn contains(self, instant: UtcMillis) -> bool {
        instant >= self.activate_at && instant < self.expire_at
    }
}

/// Check whether `requested` export lane is permitted by `source` lane
/// (`Open` <= `ShareAlike` <= `Private`; private data never flows to open/share-alike).
pub fn lane_permits(source: LicenceLane, requested: LicenceLane) -> bool {
    matches!(
        (source, requested),
        (LicenceLane::Open, _)
            | (
                LicenceLane::ShareAlike,
                LicenceLane::ShareAlike | LicenceLane::Private
            )
            | (LicenceLane::Private, LicenceLane::Private)
    )
}

/// Build a principal-safe wall/access refusal that leaks ZERO hidden `ClaimId`
/// bytes, zero partner names, and zero private actuation state (BD-0019.4 test 12).
pub(crate) fn principal_safe_wall_refusal(code: u16, restricted_count: usize) -> Box<Refusal> {
    registered_refusal_by_code(
        code,
        format!(
            "access restricted by licence lane or wall policy ({restricted_count} restricted input(s); request an eligible clean-lane recomputation)"
        ),
        "frr-claim::guard::licence_wall",
    )
}

/// Bind the view before a cache lookup and in standalone guard/port calls.
pub(crate) fn checked_view(
    view: CurrentUseViewRef,
    use_at: &ClaimUse,
    evidence: &dyn EvidenceRead,
) -> Result<CurrentUseView, Box<Refusal>> {
    let current_view = evidence.current_view(view)?;
    if current_view.principal() != use_at.principal() || current_view.purpose() != use_at.purpose()
    {
        return Err(registered_refusal_by_code(
            ROW_ACCESS_BOUNDARY_CODE,
            "CurrentUseView principal or purpose disagrees with ClaimUse",
            "frr-claim::guard::row1::view_binding",
        ));
    }

    // Bind the already-resolved cut to this desk before either a warm or
    // cold use. A current view cannot spend a later delivery revision.
    let cut = evidence.resolved_cut(use_at.cut())?;
    if let crate::InformationCut::Actor {
        principal,
        delivery,
        ..
    } = cut.as_of().information()
    {
        let admitted = match (*delivery, current_view.delivery()) {
            (None, None) => true,
            (Some(needed), Some(held)) => {
                needed.principal == *principal
                    && held.principal == *principal
                    && needed.generation == held.generation
                    && needed.revision <= held.revision
            }
            _ => false,
        };
        if *principal != use_at.principal() || !admitted {
            return Err(registered_refusal_by_name(
                ROW_INFORMATION_CUT_INELIGIBLE,
                "current view does not cover this delivery position",
                "frr-claim::guard::actor_delivery",
            ));
        }
    }

    // Reject caller-selected older view or older dependency-heads anchor (test 8).
    if let Some(trusted_ref) = evidence.trusted_current_view(use_at.principal(), use_at.purpose())
        && trusted_ref != view
    {
        return Err(registered_refusal_by_code(
            ROW_STALE_ANCHOR_CODE,
            "superseded CurrentUseViewRef rejected for current use",
            "frr-claim::guard::row1::caller_view",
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
            "frr-claim::guard::row1::caller_anchor",
        ));
    }
    Ok(current_view)
}

/// Built-in §8.3 Guard Row (1): Anchor, delivery, vintage, freshness,
/// dependency-head staleness, and qualification suspension.
#[derive(Debug, Default, Clone, Copy)]
pub struct AnchorDeliveryVintageGuard;

impl ClaimGuard for AnchorDeliveryVintageGuard {
    fn check(
        &self,
        claim: ClaimId,
        use_at: &ClaimUse,
        evidence: &dyn EvidenceRead,
    ) -> Result<GuardWitness, Box<Refusal>> {
        // 1. Resolve canonical Claim and verify content digest (RC-525).
        let canonical = evidence.claim(claim)?;
        if canonical.id() != claim || canonical.verify_digest().is_err() {
            return Err(registered_refusal_by_code(
                ROW_DIGEST_FAILURE_CODE,
                "canonical Claim digest verification failed",
                "frr-claim::guard::row1::digest",
            ));
        }

        // 2. Resolve EvidenceCutId and verify cut body digest (RC-525).
        let cut = evidence.resolved_cut(use_at.cut())?;
        if verify_resolved_cut(&cut, use_at.cut()).is_err() {
            return Err(registered_refusal_by_code(
                ROW_DIGEST_FAILURE_CODE,
                "resolved evidence cut digest verification failed",
                "frr-claim::guard::row1::cut_digest",
            ));
        }

        let stable_during = match use_at.context() {
            UseContext::Historical { .. } => {
                // Historical replay preserves original cut; never eligible as
                // current decision input or effect preflight (§8.2).
                if matches!(
                    use_at.purpose(),
                    UsePurpose::DecisionInput | UsePurpose::EffectReference
                ) {
                    return Err(registered_refusal_by_code(
                        ROW_ACCESS_BOUNDARY_CODE,
                        "historical UseAssessment is never eligible as a current decision input or effect reference",
                        "frr-claim::guard::row1::historical_purpose",
                    ));
                }
                None
            }
            UseContext::Current { view, evaluated_at } => {
                let current_view = checked_view(*view, use_at, evidence)?;

                // Check dependency heads for applicable replacement/supersession (test 9).
                match evidence.dependency_head_status(
                    claim,
                    current_view.dependency_heads(),
                    current_view.delivery(),
                ) {
                    DependencyHeadStatus::Current => {}
                    DependencyHeadStatus::Stale | DependencyHeadStatus::Conflicted => {
                        return Err(registered_refusal_by_code(
                            ROW_STALE_ANCHOR_CODE,
                            "required dependency was superseded or conflicted at current dependency_heads",
                            "frr-claim::guard::row1::dependency_heads",
                        ));
                    }
                }

                // Check monitor suspension on current qualification ledger (test 7).
                if matches!(
                    evidence.qualification_status(claim, current_view.qualification_ledger()),
                    Some(CalibrationStatus::Suspended { .. })
                ) {
                    return Err(registered_refusal_by_code(
                        ROW_QUALIFICATION_MISSING_CODE,
                        "qualification is Suspended on the current qualification ledger",
                        "frr-claim::guard::row1::qualification_suspended",
                    ));
                }

                // Check report freshness window at evaluated_at (two-sided stability).
                if let Some(meta) = evidence.claim_guard_meta(claim) {
                    if let Some(fresh_bounds) = meta.freshness_window {
                        let in_lower = match fresh_bounds.lower() {
                            Bound::Unbounded => true,
                            Bound::Closed(lo) => *evaluated_at >= *lo,
                            Bound::Open(lo) => *evaluated_at > *lo,
                        };
                        let in_upper = match fresh_bounds.upper() {
                            Bound::Unbounded => true,
                            Bound::Closed(hi) => *evaluated_at <= *hi,
                            Bound::Open(hi) => *evaluated_at < *hi,
                        };
                        if !(in_lower && in_upper) {
                            return Err(registered_refusal_by_code(
                                ROW_STALE_ANCHOR_CODE,
                                "Claim freshness window does not cover evaluated_at",
                                "frr-claim::guard::row1::freshness",
                            ));
                        }
                        Some(fresh_bounds)
                    } else {
                        Some(Bounds::new(Bound::Unbounded, Bound::Unbounded).expect("unbounded"))
                    }
                } else {
                    Some(Bounds::new(Bound::Unbounded, Bound::Unbounded).expect("unbounded"))
                }
            }
        };

        Ok(GuardWitness::new(
            guard_id_anchor_delivery_vintage(),
            builtin_guard_revision(),
            Blake3::hash(b"row1:pass"),
            stable_during,
        ))
    }
}

/// Built-in §8.3 Guard Row (2): Support, scope, and quantity-basis matching.
#[derive(Debug, Default, Clone, Copy)]
pub struct SupportArithmeticGuard;

impl ClaimGuard for SupportArithmeticGuard {
    fn check(
        &self,
        claim: ClaimId,
        use_at: &ClaimUse,
        evidence: &dyn EvidenceRead,
    ) -> Result<GuardWitness, Box<Refusal>> {
        let meta = evidence.claim_guard_meta(claim).ok_or_else(|| {
            registered_refusal_by_name(
                ROW_INFORMATION_CUT_INELIGIBLE,
                "missing ClaimGuardMeta for canonical Claim (fail closed on scope/unit check)",
                "frr-claim::guard::row2::missing_meta",
            )
        })?;
        if let Some(expected_unit) = meta.expected_unit
            && meta.unit != expected_unit
        {
            return Err(registered_refusal_by_name(
                ROW_INCOMPATIBLE_QUANTITY_BASIS,
                "Claim unit disagrees with requested quantity basis",
                "frr-claim::guard::row2::unit",
            ));
        }
        if &meta.scope != use_at.expected_scope() {
            return Err(registered_refusal_by_name(
                ROW_INVALID_SUPPORT_OPERATION,
                "Claim ScopeKey disagrees with ClaimUse expected_scope",
                "frr-claim::guard::row2::scope",
            ));
        }
        Ok(GuardWitness::new(
            guard_id_support_arithmetic(),
            builtin_guard_revision(),
            Blake3::hash(b"row2:pass"),
            Some(Bounds::new(Bound::Unbounded, Bound::Unbounded).expect("unbounded")),
        ))
    }
}

/// Built-in §8.3 Guard Row (3): Identifiability, applicability domain, and
/// exactly-one decision-facing UU term (BD-0019.4 test 11).
#[derive(Debug, Default, Clone, Copy)]
pub struct IdentifiabilityUncertaintyGuard;

impl ClaimGuard for IdentifiabilityUncertaintyGuard {
    fn check(
        &self,
        claim: ClaimId,
        use_at: &ClaimUse,
        evidence: &dyn EvidenceRead,
    ) -> Result<GuardWitness, Box<Refusal>> {
        let meta = evidence.claim_guard_meta(claim).ok_or_else(|| {
            registered_refusal_by_name(
                ROW_INFORMATION_CUT_INELIGIBLE,
                "missing ClaimGuardMeta for canonical Claim (fail closed on UU/applicability check)",
                "frr-claim::guard::row3::missing_meta",
            )
        })?;
        if !meta.within_applicability_domain {
            return Err(registered_refusal_by_code(
                ROW_UNIDENTIFIED_CODE,
                "Claim is outside its registered area of applicability",
                "frr-claim::guard::row3::applicability",
            ));
        }
        let requires_uu = meta.decision_facing
            || matches!(
                use_at.purpose(),
                UsePurpose::DecisionInput | UsePurpose::EffectReference
            );
        if requires_uu && meta.uu_term_count != 1 {
            return Err(registered_refusal_by_code(
                ROW_UNIDENTIFIED_CODE,
                format!(
                    "decision-facing Claim requires exactly one UU term (found {})",
                    meta.uu_term_count
                ),
                "frr-claim::guard::row3::uu_exactly_one",
            ));
        }
        Ok(GuardWitness::new(
            guard_id_identifiability_uncertainty(),
            builtin_guard_revision(),
            Blake3::hash(b"row3:pass"),
            Some(Bounds::new(Bound::Unbounded, Bound::Unbounded).expect("unbounded")),
        ))
    }
}

/// Built-in §8.3 Guard Row (4): Licensing, walls, permission grant activation /
/// expiry windows, OD-05 policy, and principal-safe non-leaking refusals
/// (BD-0019.4 tests 2–4, 12).
#[derive(Debug, Default, Clone, Copy)]
pub struct LicenceWallDisclosureGuard;

impl ClaimGuard for LicenceWallDisclosureGuard {
    fn check(
        &self,
        claim: ClaimId,
        use_at: &ClaimUse,
        evidence: &dyn EvidenceRead,
    ) -> Result<GuardWitness, Box<Refusal>> {
        let cut = evidence.resolved_cut(use_at.cut())?;
        if !lane_permits(cut.lane_ceiling(), use_at.requested_lane()) {
            return Err(principal_safe_wall_refusal(
                ROW_LICENCE_LANE_BLOCKED_CODE,
                1,
            ));
        }

        let meta = evidence.claim_guard_meta(claim).ok_or_else(|| {
            registered_refusal_by_name(
                ROW_INFORMATION_CUT_INELIGIBLE,
                "missing ClaimGuardMeta for canonical Claim (fail closed on licence wall check)",
                "frr-claim::guard::row4::missing_meta",
            )
        })?;
        if !lane_permits(meta.lane, use_at.requested_lane()) {
            // Principal-safe refusal: zero hidden ClaimId or private state (test 12).
            let code = if meta.lane == LicenceLane::Private {
                ROW_CROSS_COMPANY_WALL_CODE
            } else {
                ROW_LICENCE_LANE_BLOCKED_CODE
            };
            return Err(principal_safe_wall_refusal(code, 1));
        }
        if meta.od05_public_operator_split && use_at.requested_lane() == LicenceLane::Open {
            return Err(registered_refusal_by_code(
                ROW_UNSUPPORTED_SHARED_TRACK_CODE,
                "OD-05 default forbids public segment-density operator splits",
                "frr-claim::guard::row4::od05",
            ));
        }

        // Check two-sided grant activation / expiry window for current use.
        let stable_during = match use_at.context() {
            UseContext::Historical { .. } => None,
            UseContext::Current { view, evaluated_at } => {
                let current_view = evidence.current_view(*view)?;
                if let Some(grant) = evidence.permission_grant_window(
                    current_view.permissions(),
                    use_at.principal(),
                    use_at.purpose(),
                    claim,
                ) {
                    let Some(bounds) = grant.checked_bounds() else {
                        return Err(principal_safe_wall_refusal(ROW_ACCESS_BOUNDARY_CODE, 1));
                    };
                    if !grant.contains(*evaluated_at) {
                        return Err(principal_safe_wall_refusal(ROW_ACCESS_BOUNDARY_CODE, 1));
                    }
                    Some(bounds)
                } else {
                    Some(Bounds::new(Bound::Unbounded, Bound::Unbounded).expect("unbounded"))
                }
            }
        };

        Ok(GuardWitness::new(
            guard_id_licence_wall_disclosure(),
            builtin_guard_revision(),
            Blake3::hash(b"row4:pass"),
            stable_during,
        ))
    }
}

/// Pure fixture verdict mirroring §40.2 `GateUseDecision` verdicts (BD-0019.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixtureVerdict {
    Pass,
    Fail,
    KillFired,
    FallbackExercised,
    NotRun,
    NotApplicable,
}

/// Pure `frr-claim`-local fixture record mirroring §40.2 `GateUseDecision`
/// (BD-0019.4 scope (b), test 21).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureGateUse {
    pub decision: ContentHash,
    pub use_spec: ContentHash,
    pub request_subject: ContentHash,
    pub selected: Vec<CheckReceiptRef>,
    pub verdict: FixtureVerdict,
    pub committed_at: LedgerPositionRef,
    pub visible_to: Vec<PrincipalRef>,
}

/// Pure in-memory [`EvidenceRead`] port for BD-0019.4, BD-0019.5, BD-0069, and
/// BD-0070 (zero I/O, zero ambient time).
#[derive(Debug, Default, Clone)]
pub struct FixtureEvidence {
    claims: BTreeMap<ClaimId, CanonicalClaim>,
    claim_meta: BTreeMap<ClaimId, ClaimGuardMeta>,
    resolved_cuts: BTreeMap<EvidenceCutId, ResolvedCut>,
    resolved_cut_eligible: BTreeMap<EvidenceCutId, BTreeSet<ContentHash>>,
    cut_anchor_times: BTreeMap<EvidenceCutId, (AnchorRef, UtcMillis)>,
    anchors: BTreeMap<AnchorRef, UtcMillis>,
    read_sets: BTreeMap<ReadSetRef, BTreeSet<ContentHash>>,
    producer_proofs: BTreeMap<ReadSetRef, ProducerAccessProof>,
    estimands: BTreeMap<EstimandRef, About>,
    recomputed_sources: BTreeMap<SourceArtifactRef, ContentHash>,
    admitted_supports: bool,
    ref_classes: BTreeMap<RefClassRef, RefClassAudit>,
    unbounded_anchors: BTreeMap<ClaimId, AnchorRef>,
    cut_manifests:
        BTreeMap<(AnchorRef, UtcMillis, LicenceLane, Option<RolePlanRef>), CutInputManifest>,
    availability_witnesses: BTreeMap<AvailabilityWitnessRef, AvailabilityWitnessRecord>,
    actor_bases: BTreeMap<(PrincipalRef, VisibilityRelationRef), crate::cut::VisibilityBasisView>,
    deliveries: BTreeMap<(VisibilityRelationRef, ContentHash), crate::cut::DatumVisibility>,
    actor_inputs: BTreeMap<(Vec<u8>, LicenceLane, Option<RolePlanRef>), CutInputManifest>,
    withdrawn_grants: BTreeSet<(PrincipalRef, EvidenceCutId)>,
    source_releases: BTreeMap<ContentHash, ReadSetRef>,
    checks: BTreeMap<CheckReceiptRef, ResolvedCheck>,
    manifests: BTreeMap<CheckReceiptRef, CheckManifest>,
    qualifications: BTreeMap<(ClaimId, LedgerPositionRef), QualificationRecord>,
    exercised_fallbacks: BTreeSet<(ContentHash, ContentHash)>,
    gate_uses: BTreeMap<ContentHash, FixtureGateUse>,
    current_views: BTreeMap<CurrentUseViewRef, CurrentUseView>,
    trusted_views: BTreeMap<(PrincipalRef, UsePurpose), CurrentUseViewRef>,
    trusted_heads: BTreeMap<(PrincipalRef, UsePurpose), AnchorRef>,
    assessments: BTreeMap<AssessmentRef, UseAssessment>,
    historical_ledger_positions: BTreeMap<AssessmentRef, LedgerPositionRef>,
    historical_allowed_principals: BTreeSet<(PrincipalRef, AssessmentRef)>,
    historical_revoked_principals: BTreeSet<(PrincipalRef, AssessmentRef)>,
    dependency_statuses: BTreeMap<(ClaimId, AnchorRef), DependencyHeadStatus>,
    qualification_statuses: BTreeMap<(ClaimId, LedgerPositionRef), CalibrationStatus>,
    grant_windows:
        BTreeMap<(PermissionRevisionRef, PrincipalRef, UsePurpose, ClaimId), GrantWindow>,
}

impl FixtureEvidence {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_claim(&mut self, canonical: CanonicalClaim, meta: ClaimGuardMeta) {
        let id = canonical.id();
        self.claims.insert(id, canonical);
        self.claim_meta.insert(id, meta);
    }

    pub fn insert_canonical_claim(&mut self, canonical: CanonicalClaim) {
        self.claims.insert(canonical.id(), canonical);
    }

    pub fn insert_claim_meta(&mut self, id: ClaimId, meta: ClaimGuardMeta) {
        self.claim_meta.insert(id, meta);
    }

    pub fn insert_resolved_cut(
        &mut self,
        id: EvidenceCutId,
        cut: ResolvedCut,
        eligible_digests: BTreeSet<ContentHash>,
        anchor_time: UtcMillis,
    ) {
        let anchor = cut.as_of().anchor();
        self.anchors.insert(anchor, anchor_time);
        self.cut_anchor_times.insert(id, (anchor, anchor_time));
        self.resolved_cut_eligible.insert(id, eligible_digests);
        self.resolved_cuts.insert(id, cut);
    }

    pub fn insert_anchor(&mut self, anchor: AnchorRef, time: UtcMillis) {
        self.anchors.insert(anchor, time);
    }

    pub fn insert_read_set(&mut self, read_set: ReadSetRef, members: BTreeSet<ContentHash>) {
        self.read_sets.insert(read_set, members);
    }

    pub fn insert_producer_proof(&mut self, proof: ProducerAccessProof) {
        self.producer_proofs.insert(proof.read_set(), proof);
    }

    pub fn insert_estimand(&mut self, estimand: EstimandRef, about: About) {
        self.estimands.insert(estimand, about);
    }

    pub fn set_admitted_supports(&mut self, admitted: bool) {
        self.admitted_supports = admitted;
    }

    pub fn insert_ref_class(&mut self, id: RefClassRef, audit: RefClassAudit) {
        self.ref_classes.insert(id, audit);
    }

    pub fn insert_unbounded_witness(&mut self, witness: ClaimId, anchor: AnchorRef) {
        self.unbounded_anchors.insert(witness, anchor);
    }

    pub fn insert_cut_manifest(
        &mut self,
        anchor: AnchorRef,
        cutoff: UtcMillis,
        lane: LicenceLane,
        roles: Option<RolePlanRef>,
        manifest: CutInputManifest,
    ) {
        self.cut_manifests
            .insert((anchor, cutoff, lane, roles), manifest);
    }

    pub fn insert_availability_witness(
        &mut self,
        id: AvailabilityWitnessRef,
        rec: AvailabilityWitnessRecord,
    ) {
        self.availability_witnesses.insert(id, rec);
    }

    pub fn insert_actor_basis(
        &mut self,
        principal: PrincipalRef,
        relation: VisibilityRelationRef,
        basis: crate::cut::VisibilityBasisView,
    ) {
        self.actor_bases.insert((principal, relation), basis);
    }

    pub fn insert_delivery(
        &mut self,
        relation: VisibilityRelationRef,
        row: crate::cut::DatumVisibility,
    ) {
        self.deliveries.insert((relation, row.datum), row);
    }

    /// Keep the read sets of two desks at the same cutoff separate.
    pub fn insert_actor_inputs(
        &mut self,
        query: &AsOf,
        lane: LicenceLane,
        roles: Option<RolePlanRef>,
        manifest: CutInputManifest,
    ) {
        let mut key = Vec::new();
        query.encode_canonical(&mut key);
        self.actor_inputs.insert((key, lane, roles), manifest);
    }

    /// Records that the visibility relation behind `cut` withdrew `principal`'s scoped grant (MF-2).
    pub fn withdraw_grant(&mut self, principal: PrincipalRef, cut: EvidenceCutId) {
        self.withdrawn_grants.insert((principal, cut));
    }

    pub fn insert_source_release(&mut self, release: ContentHash, read_set: ReadSetRef) {
        self.source_releases.insert(release, read_set);
    }

    pub fn insert_check(&mut self, check_ref: CheckReceiptRef, resolved: ResolvedCheck) {
        self.manifests.remove(&check_ref);
        self.checks.insert(check_ref, resolved);
    }

    /// Supply both immutable receipt and verified execution evidence. A raw
    /// receipt alone is intentionally not resolvable (§40.1 rule 1).
    pub fn insert_verified_check(&mut self, check: ResolvedCheck, manifest: CheckManifest) {
        let key = CheckReceiptRef::new(check.receipt());
        self.insert_check(key, check);
        self.manifests.insert(key, manifest);
    }

    pub fn insert_qualification(
        &mut self,
        claim: ClaimId,
        ledger: LedgerPositionRef,
        record: QualificationRecord,
    ) {
        self.qualifications.insert((claim, ledger), record);
    }

    pub fn register_exercised_fallback(&mut self, use_spec: ContentHash, decision: ContentHash) {
        self.exercised_fallbacks.insert((use_spec, decision));
    }

    pub fn insert_gate_use(&mut self, gate_use: FixtureGateUse) {
        self.gate_uses.insert(gate_use.decision, gate_use);
    }

    pub fn insert_current_view(&mut self, view_ref: CurrentUseViewRef, view: CurrentUseView) {
        self.current_views.insert(view_ref, view);
    }

    pub fn set_trusted_current_view(
        &mut self,
        principal: PrincipalRef,
        purpose: UsePurpose,
        view_ref: CurrentUseViewRef,
    ) {
        self.trusted_views.insert((principal, purpose), view_ref);
    }

    pub fn set_trusted_dependency_head(
        &mut self,
        principal: PrincipalRef,
        purpose: UsePurpose,
        head: AnchorRef,
    ) {
        self.trusted_heads.insert((principal, purpose), head);
    }

    pub fn insert_assessment(
        &mut self,
        id: AssessmentRef,
        assessment: UseAssessment,
        ledger_pos: LedgerPositionRef,
    ) {
        // The recorded view wins over a conflicting position supplied by a
        // fixture loader. Retain the pin even after the current view advances.
        let ledger_pos = match assessment.use_at().context() {
            UseContext::Current { view, .. } => self
                .current_views
                .get(view)
                .map_or(ledger_pos, CurrentUseView::qualification_ledger),
            UseContext::Historical { assessment } => self
                .historical_ledger_positions
                .get(assessment)
                .copied()
                .unwrap_or(ledger_pos),
        };
        self.assessments.insert(id, assessment);
        self.historical_ledger_positions.insert(id, ledger_pos);
    }

    pub fn authorize_historical_retrieval(
        &mut self,
        principal: PrincipalRef,
        assessment: AssessmentRef,
    ) {
        self.historical_revoked_principals
            .remove(&(principal, assessment));
        self.historical_allowed_principals
            .insert((principal, assessment));
    }

    pub fn revoke_historical_retrieval(
        &mut self,
        principal: PrincipalRef,
        assessment: AssessmentRef,
    ) {
        self.historical_allowed_principals
            .remove(&(principal, assessment));
        self.historical_revoked_principals
            .insert((principal, assessment));
    }

    pub fn set_dependency_status(
        &mut self,
        claim: ClaimId,
        head: AnchorRef,
        status: DependencyHeadStatus,
    ) {
        self.dependency_statuses.insert((claim, head), status);
    }

    pub fn set_qualification_status(
        &mut self,
        claim: ClaimId,
        ledger: LedgerPositionRef,
        status: CalibrationStatus,
    ) {
        self.qualification_statuses.insert((claim, ledger), status);
    }

    pub fn set_grant_window(
        &mut self,
        permissions: PermissionRevisionRef,
        principal: PrincipalRef,
        purpose: UsePurpose,
        claim: ClaimId,
        window: GrantWindow,
    ) {
        self.grant_windows
            .insert((permissions, principal, purpose, claim), window);
    }
}

impl EvidenceRead for FixtureEvidence {
    fn actor_grant_withdrawn(&self, principal: PrincipalRef, cut: EvidenceCutId) -> bool {
        self.withdrawn_grants.contains(&(principal, cut))
    }

    fn claim(&self, id: ClaimId) -> Result<CanonicalClaim, Box<Refusal>> {
        self.claims.get(&id).cloned().ok_or_else(|| {
            registered_refusal_by_name(
                ROW_INFORMATION_CUT_INELIGIBLE,
                "Claim not found in FixtureEvidence",
                "frr-claim::fixture::claim",
            )
        })
    }

    fn resolved_cut(&self, id: EvidenceCutId) -> Result<ResolvedCut, Box<Refusal>> {
        self.resolved_cuts.get(&id).cloned().ok_or_else(|| {
            registered_refusal_by_name(
                ROW_INFORMATION_CUT_INELIGIBLE,
                "ResolvedCut not found in FixtureEvidence",
                "frr-claim::fixture::resolved_cut",
            )
        })
    }

    fn qualification_at(
        &self,
        claim: ClaimId,
        ledger: LedgerPositionRef,
    ) -> Option<QualificationRecord> {
        self.qualifications.get(&(claim, ledger)).cloned()
    }

    fn recorded_ledger(&self, assessment: AssessmentRef) -> Option<LedgerPositionRef> {
        self.historical_ledger_positions.get(&assessment).copied()
    }

    fn verified_manifest(&self, check: CheckReceiptRef) -> Option<CheckManifest> {
        self.manifests.get(&check).cloned()
    }

    fn resolve_check(&self, check: &CheckReceiptRef) -> Result<ResolvedCheck, Box<Refusal>> {
        self.checks
            .get(check)
            .filter(|c| {
                c.receipt() == check.receipt()
                    && self.manifests.get(check).is_some_and(|m| m.binds(c))
            })
            .cloned()
            .ok_or_else(|| {
                registered_refusal_by_code(
                    ROW_QUALIFICATION_MISSING_CODE,
                    "check or verified execution manifest unavailable",
                    "frr-claim::fixture::resolve_check",
                )
            })
    }

    fn verify_gate_use(
        &self,
        decision: ContentHash,
        expected_use: ContentHash,
        subject: ContentHash,
        use_at: &ClaimUse,
    ) -> Result<Vec<CheckReceiptRef>, Box<Refusal>> {
        // The actor cannot distinguish an absent decision from an undelivered one.
        let gate_use = self
            .gate_uses
            .get(&decision)
            .filter(|decision| decision.visible_to.contains(&use_at.principal()))
            .ok_or_else(|| principal_safe_wall_refusal(ROW_CROSS_COMPANY_WALL_CODE, 1))?;

        // 2. Ledger-position custody check: decision must be committed by the
        //    requested ledger position.
        let requested_ledger = use_ledger(use_at, self)?;
        #[cfg(feature = "mut-epi-gate-use-newest-head")]
        let requested_ledger =
            if let Some(view) = self.trusted_current_view(use_at.principal(), use_at.purpose()) {
                eprintln!("MUTANT_ACTIVATED: mut-epi-gate-use-newest-head (reading live ledger)");
                self.current_view(view)?.qualification_ledger()
            } else {
                requested_ledger
            };
        if !committed_by(gate_use.committed_at, requested_ledger) {
            return Err(registered_refusal_by_code(
                ROW_STALE_ANCHOR_CODE,
                "GateUseDecision was not committed by the requested qualification ledger position",
                "frr-claim::fixture::gate_use_custody",
            ));
        }

        // 3. Use-specification and subject scope match.
        if gate_use.use_spec != expected_use || gate_use.request_subject != subject {
            return Err(registered_refusal_by_code(
                ROW_RECEIPT_SCOPE_MISMATCH_CODE,
                "GateUseDecision use_spec or request_subject disagrees with requested scope",
                "frr-claim::fixture::gate_use_scope",
            ));
        }

        // 4. Verdict check.
        match gate_use.verdict {
            FixtureVerdict::Pass => Ok(gate_use.selected.clone()),
            FixtureVerdict::FallbackExercised
                if self.exercised_fallbacks.contains(&(expected_use, decision)) =>
            {
                Ok(gate_use.selected.clone())
            }
            FixtureVerdict::KillFired => Err(registered_refusal_by_code(
                ROW_WITHDRAWN_BY_KILL_CODE,
                "GateUseDecision verdict is KillFired",
                "frr-claim::fixture::gate_use_kill",
            )),
            _ => Err(registered_refusal_by_code(
                ROW_QUALIFICATION_MISSING_CODE,
                "GateUseDecision verdict is not Pass",
                "frr-claim::fixture::gate_use_verdict",
            )),
        }
    }

    fn current_view(&self, view: CurrentUseViewRef) -> Result<CurrentUseView, Box<Refusal>> {
        self.current_views.get(&view).cloned().ok_or_else(|| {
            registered_refusal_by_code(
                ROW_STALE_ANCHOR_CODE,
                "CurrentUseView not found in FixtureEvidence",
                "frr-claim::fixture::current_view",
            )
        })
    }

    fn assessment(&self, assessment: AssessmentRef) -> Result<UseAssessment, Box<Refusal>> {
        self.assessments.get(&assessment).cloned().ok_or_else(|| {
            registered_refusal_by_name(
                ROW_INFORMATION_CUT_INELIGIBLE,
                "historical UseAssessment not found in FixtureEvidence",
                "frr-claim::fixture::assessment",
            )
        })
    }

    fn resolved_cut_eligible(&self, cut: EvidenceCutId) -> Option<BTreeSet<ContentHash>> {
        self.resolved_cut_eligible.get(&cut).cloned()
    }

    fn cut_anchor_time(&self, cut: EvidenceCutId) -> Option<(AnchorRef, UtcMillis)> {
        self.cut_anchor_times.get(&cut).copied()
    }

    fn anchor_time(&self, anchor: AnchorRef) -> Option<UtcMillis> {
        self.anchors.get(&anchor).copied()
    }

    fn read_set_members(&self, read_set: ReadSetRef) -> Option<BTreeSet<ContentHash>> {
        self.read_sets.get(&read_set).cloned()
    }

    fn producer_access_proof(&self, producer_access: ReadSetRef) -> Option<ProducerAccessProof> {
        self.producer_proofs.get(&producer_access).cloned()
    }

    fn estimand_about(&self, estimand: EstimandRef) -> Option<About> {
        self.estimands.get(&estimand).copied()
    }

    fn recomputed_source_digest(&self, src: SourceArtifactRef) -> Option<ContentHash> {
        self.recomputed_sources.get(&src).copied()
    }

    fn support_operation_admitted(
        &self,
        _parent_supports: &[SpatialSupport],
        _target: &SpatialSupport,
    ) -> bool {
        self.admitted_supports
    }

    fn ref_class_audit(&self, basis: RefClassRef) -> Option<RefClassAudit> {
        self.ref_classes.get(&basis).cloned()
    }

    fn unbounded_witness_anchor(&self, witness: ClaimId) -> Option<AnchorRef> {
        self.unbounded_anchors.get(&witness).copied()
    }

    fn resolve_cut_inputs(
        &self,
        as_of: &AsOf,
        lane_ceiling: LicenceLane,
        roles: Option<RolePlanRef>,
    ) -> Option<CutInputManifest> {
        if matches!(as_of.information(), crate::InformationCut::Actor { .. }) {
            let mut key = Vec::new();
            as_of.encode_canonical(&mut key);
            return self.actor_inputs.get(&(key, lane_ceiling, roles)).cloned();
        }
        self.cut_manifests
            .get(&(as_of.anchor(), as_of.cutoff(), lane_ceiling, roles))
            .cloned()
    }

    fn availability_witness(
        &self,
        witness: AvailabilityWitnessRef,
    ) -> Option<AvailabilityWitnessRecord> {
        self.availability_witnesses.get(&witness).cloned()
    }

    fn actor_visibility_basis(
        &self,
        principal: PrincipalRef,
        visibility: VisibilityRelationRef,
        _offered: Option<DeliveryCursor>,
    ) -> Option<crate::cut::VisibilityBasisView> {
        self.actor_bases.get(&(principal, visibility)).cloned()
    }

    fn datum_visibility(
        &self,
        relation: VisibilityRelationRef,
        datum: ContentHash,
    ) -> Option<crate::cut::DatumVisibility> {
        self.deliveries.get(&(relation, datum)).cloned()
    }

    fn source_release_read_set(&self, release: ContentHash) -> Option<ReadSetRef> {
        self.source_releases.get(&release).copied()
    }

    fn claim_guard_meta(&self, id: ClaimId) -> Option<ClaimGuardMeta> {
        self.claim_meta.get(&id).cloned()
    }

    fn trusted_current_view(
        &self,
        principal: PrincipalRef,
        purpose: UsePurpose,
    ) -> Option<CurrentUseViewRef> {
        self.trusted_views.get(&(principal, purpose)).copied()
    }

    fn trusted_dependency_head(
        &self,
        principal: PrincipalRef,
        purpose: UsePurpose,
    ) -> Option<AnchorRef> {
        self.trusted_heads.get(&(principal, purpose)).copied()
    }

    fn dependency_head_status(
        &self,
        claim: ClaimId,
        head: AnchorRef,
        _delivery: Option<DeliveryCursor>,
    ) -> DependencyHeadStatus {
        self.dependency_statuses
            .get(&(claim, head))
            .copied()
            .unwrap_or(DependencyHeadStatus::Current)
    }

    fn qualification_status(
        &self,
        claim: ClaimId,
        ledger: LedgerPositionRef,
    ) -> Option<CalibrationStatus> {
        self.qualification_statuses.get(&(claim, ledger)).copied()
    }

    fn permission_grant_window(
        &self,
        permissions: PermissionRevisionRef,
        principal: PrincipalRef,
        purpose: UsePurpose,
        claim: ClaimId,
    ) -> Option<GrantWindow> {
        self.grant_windows
            .get(&(permissions, principal, purpose, claim))
            .copied()
    }

    fn historical_retrieval_authorized(
        &self,
        principal: PrincipalRef,
        assessment: AssessmentRef,
    ) -> bool {
        if self
            .historical_revoked_principals
            .contains(&(principal, assessment))
        {
            return false;
        }
        if self
            .historical_allowed_principals
            .contains(&(principal, assessment))
        {
            return true;
        }
        self.assessments
            .get(&assessment)
            .is_some_and(|recorded| recorded.use_at().principal() == principal)
    }
}
