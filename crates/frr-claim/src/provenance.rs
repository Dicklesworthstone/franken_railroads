//! Provenance records, guard witness sets, LIC-3 producer-access proofs, and
//! the pure `EvidenceRead` resolution port (BD-0019.2; plan §8.2, §8.6, §11.3).
//!
//! `Provenance` records three independent digests:
//! - `cut`: eligible inputs for the recipe, principal, role, and cutoff;
//! - `used_inputs`: inputs actually consumed (must satisfy `used_inputs ⊆ cut`);
//! - `producer_access`: the session's trusted LIC-3 read set bound by Waybill's
//!   adapter (joined into output taint even for unused readable inputs; an
//!   unproved `producer_access` set can never earn an `Open` Claim).

use std::collections::BTreeSet;

use frr_core::digest::ContentHash;
use frr_core::gauge_wire::CheckReceiptRef;
use frr_core::ids::{AnchorRef, ClaimId, EvidenceCutId, PrincipalRef};
use frr_core::lane::{LicenceLane, Taint};
use frr_core::refusal::Refusal;
use frr_core::time::{
    AvailabilityWitnessRef, Bounds, DeliveryCursor, SourceArtifactRef, UtcMillis,
};
use serde::{Deserialize, Serialize};

use crate::claim::{
    CanonicalClaim, ClaimRefusal, ROW_QUALIFICATION_MISSING_CODE, ROW_STALE_ANCHOR_CODE,
    registered_refusal_by_code, registered_refusal_by_name,
};
use crate::cut::{
    AsOf, AvailabilityWitnessRecord, CutInputManifest, ROW_INFORMATION_CUT_INELIGIBLE, ResolvedCut,
};
use crate::encode::{
    put_bounds_utc, put_claim_id, put_cut_id, put_hash, put_option, put_slice, put_source_artifact,
};
use crate::guard::{
    ClaimGuardMeta, ClaimUse, CurrentUseView, DependencyHeadStatus, GrantWindow, ResolvedCheck,
    UseAssessment, UsePurpose,
};
use crate::scope::{
    About, AssessmentRef, CalibrationStatus, CurrentUseViewRef, EstimandRef, GuardId,
    GuardRevisionRef, LedgerPositionRef, PermissionRevisionRef, ReadSetRef, RecipeRef, RefClassRef,
    RolePlanRef, SpatialSupport, VisibilityRelationRef, WitnessRef,
};
use crate::uu::RefClassAudit;

/// Witness produced by a registered §8.3 or `G-<AREA>-n` guard (§8.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuardWitness {
    guard: GuardId,
    revision: GuardRevisionRef,
    outcome: ContentHash,
    stable_during: Option<Bounds<UtcMillis>>,
}

impl GuardWitness {
    pub const fn new(
        guard: GuardId,
        revision: GuardRevisionRef,
        outcome: ContentHash,
        stable_during: Option<Bounds<UtcMillis>>,
    ) -> Self {
        Self {
            guard,
            revision,
            outcome,
            stable_during,
        }
    }

    read_field!(guard: GuardId);
    read_field!(revision: GuardRevisionRef);
    read_field!(outcome: ContentHash);
    read_field!(stable_during: Option<Bounds<UtcMillis>>);

    /// Full canonical byte key (including `stable_during`) so [`GuardReceiptSet`]
    /// is 100% ISA- and insertion-order-independent even when two witnesses share
    /// `(guard, revision, outcome)`.
    fn canonical_sort_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(128);
        self.encode_canonical(&mut out);
        out
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        self.guard.encode_canonical(out);
        self.revision.encode_canonical(out);
        put_hash(out, self.outcome);
        put_option(out, self.stable_during.as_ref(), |o, b| {
            put_bounds_utc(o, *b);
        });
    }
}

/// Canonically ordered set of [`GuardWitness`] entries attached to a Claim (§8.6).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuardReceiptSet {
    witnesses: Vec<GuardWitness>,
}

impl GuardReceiptSet {
    pub fn new(mut witnesses: Vec<GuardWitness>) -> Self {
        witnesses.sort_by_cached_key(GuardWitness::canonical_sort_bytes);
        witnesses.dedup();
        Self { witnesses }
    }

    read_field!(witnesses: &[GuardWitness]);

    pub fn is_empty(&self) -> bool {
        self.witnesses.is_empty()
    }

    pub fn len(&self) -> usize {
        self.witnesses.len()
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_slice(out, &self.witnesses, |o, w| w.encode_canonical(o));
    }
}

/// Waybill-adapter-bound LIC-3 proof of what a producer session could read (§8.2, §11.3).
///
/// The `taint` covers **every** readable input in the session's `producer_access`
/// read set, including inputs the query excluded or the producer did not use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProducerAccessProof {
    read_set: ReadSetRef,
    taint: Taint,
    adapter_attestation: ContentHash,
}

impl ProducerAccessProof {
    pub fn bound(read_set: ReadSetRef, taint: Taint, adapter_attestation: ContentHash) -> Self {
        Self {
            read_set,
            taint,
            adapter_attestation,
        }
    }

    read_field!(read_set: ReadSetRef);
    read_field!(taint: &Taint);
    read_field!(adapter_attestation: ContentHash);
}

/// Full immutable provenance closure carried by every [`crate::claim::Claim`] (§8.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    parents: Vec<ClaimId>,
    sources: Vec<SourceArtifactRef>,
    transformation: Option<RecipeRef>,
    cut: EvidenceCutId,
    used_inputs: ReadSetRef,
    producer_access: ReadSetRef,
    witnesses: Vec<WitnessRef>,
}

impl Provenance {
    pub fn new(
        parents: Vec<ClaimId>,
        sources: Vec<SourceArtifactRef>,
        transformation: Option<RecipeRef>,
        cut: EvidenceCutId,
        used_inputs: ReadSetRef,
        producer_access: ReadSetRef,
        witnesses: Vec<WitnessRef>,
    ) -> Self {
        Self {
            parents,
            sources,
            transformation,
            cut,
            used_inputs,
            producer_access,
            witnesses,
        }
    }

    /// Keep the caller's wire order, but require exactly the supplied
    /// parents, including multiplicities. An omitted list is filled in.
    pub(crate) fn bind_parents(mut self, mut supplied: Vec<ClaimId>) -> Result<Self, ClaimRefusal> {
        if self.parents.is_empty() {
            self.parents = supplied;
        } else if self.parents != supplied {
            let mut declared = self.parents.clone();
            declared.sort_unstable();
            supplied.sort_unstable();
            if declared != supplied {
                return Err(ClaimRefusal::registered_by_name(
                    ROW_INFORMATION_CUT_INELIGIBLE,
                    "declared parents differ from the supplied Claim closure",
                    "frr-claim::provenance::parents",
                ));
            }
        }
        Ok(self)
    }

    read_field!(parents: &[ClaimId]);
    read_field!(sources: &[SourceArtifactRef]);
    read_field!(transformation: Option<RecipeRef>);
    read_field!(cut: EvidenceCutId);
    read_field!(used_inputs: ReadSetRef);
    read_field!(producer_access: ReadSetRef);
    read_field!(witnesses: &[WitnessRef]);

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_slice(out, &self.parents, |o, p| put_claim_id(o, *p));
        put_slice(out, &self.sources, |o, s| put_source_artifact(o, *s));
        put_option(out, self.transformation.as_ref(), |o, t| {
            t.encode_canonical(o);
        });
        put_cut_id(out, self.cut);
        self.used_inputs.encode_canonical(out);
        self.producer_access.encode_canonical(out);
        put_slice(out, &self.witnesses, |o, w| w.encode_canonical(o));
    }
}

/// Pure, I/O-free resolution port through which `frr-claim` resolves opaque
/// versioned references during Claim construction and derivation (§8.2).
///
/// `frr-claim` imports no concrete subsystem type; Waybill, Roadbed, and test
/// harnesses implement this trait.
pub trait EvidenceRead {
    /// Set of eligible input artifact digests admitted by `cut`.
    fn resolved_cut_eligible(&self, cut: EvidenceCutId) -> Option<BTreeSet<ContentHash>>;

    /// Anchor commit timestamp (UTC ms) bound to `cut`, for staleness checks (`RC-608`).
    fn cut_anchor_time(&self, cut: EvidenceCutId) -> Option<(AnchorRef, UtcMillis)>;

    /// Commit timestamp (UTC ms) of an arbitrary `AnchorRef`, for staleness checks (`RC-608`).
    fn anchor_time(&self, anchor: AnchorRef) -> Option<UtcMillis>;

    /// Member digests for an eligible, consumed or producer-access read set.
    fn read_set_members(&self, read_set: ReadSetRef) -> Option<BTreeSet<ContentHash>>;

    /// Waybill-adapter-bound LIC-3 proof for `producer_access`.
    /// Returning `None` means the producer's session access is unproved and
    /// therefore cannot earn an `Open` Claim.
    fn producer_access_proof(&self, producer_access: ReadSetRef) -> Option<ProducerAccessProof>;

    /// Declared `About` (`Record`, `Rule`, or `World`) of an `EstimandRef`.
    fn estimand_about(&self, estimand: EstimandRef) -> Option<About>;

    /// Recomputed content digest of a referenced source artifact (`RC-525` if it
    /// disagrees with `src.digest()`). Returning `None` indicates the digest is
    /// unverified / matches by default when the store has no separate override.
    fn recomputed_source_digest(&self, src: SourceArtifactRef) -> Option<ContentHash>;

    /// Whether deriving `target` spatial support from `parent_supports` has a
    /// registered membership / overlap basis (`RC-151` when `false`).
    fn support_operation_admitted(
        &self,
        parent_supports: &[SpatialSupport],
        target: &SpatialSupport,
    ) -> bool;

    /// Auditable reference-class record for `KILL-EPI-4` (§9.4).
    fn ref_class_audit(&self, basis: RefClassRef) -> Option<RefClassAudit>;

    /// Anchor at which an `Unbounded { witness }` validity endpoint is attested
    /// (§6.3, BD-0019.3 test 4).
    fn unbounded_witness_anchor(&self, _witness: ClaimId) -> Option<AnchorRef> {
        None
    }

    /// Committed input manifest for resolving an [`AsOf`] cut under
    /// `lane_ceiling` and optional `roles` (§6.3, BD-0019.3).
    fn resolve_cut_inputs(
        &self,
        _as_of: &AsOf,
        _lane_ceiling: LicenceLane,
        _roles: Option<RolePlanRef>,
    ) -> Option<CutInputManifest> {
        None
    }

    /// Availability witness record backing a `PublicHindcast` cut (§6.3,
    /// BD-0019.3 tests 8 and 11).
    fn availability_witness(
        &self,
        _witness: AvailabilityWitnessRef,
    ) -> Option<AvailabilityWitnessRecord> {
        None
    }

    /// The principal's visibility basis projected from the frozen §11 relation `visibility`
    /// (MF-2, §6.3, BD-0020), given the delivery cursor the cut offers. `None` (the default)
    /// establishes no actor eligibility.
    fn actor_visibility_basis(
        &self,
        _principal: PrincipalRef,
        _visibility: VisibilityRelationRef,
        _offered: Option<DeliveryCursor>,
    ) -> Option<crate::cut::VisibilityBasisView> {
        None
    }

    /// The version of a datum recorded in this frozen visibility relation.
    /// An offered cursor alone proves nothing about a particular dependency.
    fn datum_visibility(
        &self,
        _relation: VisibilityRelationRef,
        _datum: ContentHash,
    ) -> Option<crate::cut::DatumVisibility> {
        None
    }

    /// The generation of simulated world `world` that a replay targets (§27); `None` leaves a
    /// simulated actor cut ineligible.
    fn replay_generation(
        &self,
        _world: frr_core::ids::WorldId,
    ) -> Option<frr_core::ids::WorldGeneration> {
        None
    }

    /// Whether the visibility relation behind `cut` has withdrawn `principal`'s scoped grant (MF-2;
    /// a withdrawn principal is refused on warm and cold paths alike, BD-0020 test 11).
    fn actor_grant_withdrawn(&self, _principal: PrincipalRef, _cut: EvidenceCutId) -> bool {
        false
    }

    /// Immutable read set addressed by a `SourceRelease` digest (§6.3,
    /// BD-0019.3 test 14).
    fn source_release_read_set(&self, _release: ContentHash) -> Option<ReadSetRef> {
        None
    }

    /// Optional recomputed digest for verifying `SourceRelease` integrity
    /// (`RC-525` on mismatch).
    fn recomputed_release_digest(&self, _release: ContentHash) -> Option<ContentHash> {
        None
    }

    // --- Verbatim §8.6 EvidenceRead port methods (BD-0019.4) ---

    /// Resolve a canonical Claim by its content-addressed [`ClaimId`] (§8.6).
    fn claim(&self, _id: ClaimId) -> Result<CanonicalClaim, Box<Refusal>> {
        Err(registered_refusal_by_name(
            ROW_INFORMATION_CUT_INELIGIBLE,
            "Claim resolution not implemented by this EvidenceRead adapter",
            "frr-claim::evidence_read::claim",
        ))
    }

    /// Resolve a pinned [`ResolvedCut`] from its [`EvidenceCutId`] (§6.3, §8.6).
    fn resolved_cut(&self, _id: EvidenceCutId) -> Result<ResolvedCut, Box<Refusal>> {
        Err(registered_refusal_by_name(
            ROW_INFORMATION_CUT_INELIGIBLE,
            "ResolvedCut resolution not implemented by this EvidenceRead adapter",
            "frr-claim::evidence_read::resolved_cut",
        ))
    }

    /// Resolve an immutable §40.2 check receipt from its [`CheckReceiptRef`] (§8.3, §8.6).
    fn resolve_check(&self, _check: &CheckReceiptRef) -> Result<ResolvedCheck, Box<Refusal>> {
        Err(registered_refusal_by_code(
            ROW_QUALIFICATION_MISSING_CODE,
            "CheckReceiptRef resolution not implemented by this EvidenceRead adapter",
            "frr-claim::evidence_read::resolve_check",
        ))
    }

    /// Registered qualification and binding inputs as of this committed position.
    /// Absence never admits promotion, even for an otherwise readable Claim.
    fn qualification_at(
        &self,
        _claim: ClaimId,
        _ledger: LedgerPositionRef,
    ) -> Option<crate::promote::QualificationRecord> {
        None
    }

    /// Execution and scope facts from the verified manifest of this exact receipt.
    fn verified_manifest(&self, _check: CheckReceiptRef) -> Option<crate::promote::CheckManifest> {
        None
    }

    fn recorded_ledger(&self, _assessment: AssessmentRef) -> Option<LedgerPositionRef> {
        None
    }

    /// Verify a §40.2 `GateUseDecision` against `expected_use`, `subject`, and
    /// `use_at` custody/visibility, returning its selected check receipts (§8.6).
    fn verify_gate_use(
        &self,
        _decision: ContentHash,
        _expected_use: ContentHash,
        _subject: ContentHash,
        _use_at: &ClaimUse,
    ) -> Result<Vec<CheckReceiptRef>, Box<Refusal>> {
        Err(registered_refusal_by_code(
            ROW_QUALIFICATION_MISSING_CODE,
            "GateUseDecision verification not implemented by this EvidenceRead adapter",
            "frr-claim::evidence_read::verify_gate_use",
        ))
    }

    /// Resolve a trusted [`CurrentUseView`] from its [`CurrentUseViewRef`] (§8.6).
    fn current_view(&self, _view: CurrentUseViewRef) -> Result<CurrentUseView, Box<Refusal>> {
        Err(registered_refusal_by_code(
            ROW_STALE_ANCHOR_CODE,
            "CurrentUseView resolution not implemented by this EvidenceRead adapter",
            "frr-claim::evidence_read::current_view",
        ))
    }

    /// Resolve a recorded historical [`UseAssessment`] from its [`AssessmentRef`] (§8.6).
    fn assessment(&self, _assessment: AssessmentRef) -> Result<UseAssessment, Box<Refusal>> {
        Err(registered_refusal_by_name(
            ROW_INFORMATION_CUT_INELIGIBLE,
            "UseAssessment resolution not implemented by this EvidenceRead adapter",
            "frr-claim::evidence_read::assessment",
        ))
    }

    // --- Guard evaluation metadata hooks (BD-0019.4) ---

    /// Structured guard metadata for a registered [`ClaimId`].
    fn claim_guard_meta(&self, _id: ClaimId) -> Option<ClaimGuardMeta> {
        None
    }

    /// Latest trusted [`CurrentUseViewRef`] for `(principal, purpose)` to
    /// reject caller-selected stale views (BD-0019.4 test 8).
    fn trusted_current_view(
        &self,
        _principal: PrincipalRef,
        _purpose: UsePurpose,
    ) -> Option<CurrentUseViewRef> {
        None
    }

    /// Latest trusted `dependency_heads` anchor for `(principal, purpose)`.
    fn trusted_dependency_head(
        &self,
        _principal: PrincipalRef,
        _purpose: UsePurpose,
    ) -> Option<AnchorRef> {
        None
    }

    /// Check whether `claim`'s required dependencies remain `Current` against
    /// `head` under optional `delivery` cursor (BD-0019.4 test 9).
    fn dependency_head_status(
        &self,
        _claim: ClaimId,
        _head: AnchorRef,
        _delivery: Option<DeliveryCursor>,
    ) -> DependencyHeadStatus {
        DependencyHeadStatus::Current
    }

    /// Check whether `claim`'s qualification is active or `Suspended` at
    /// `ledger` position (BD-0019.4 test 7).
    fn qualification_status(
        &self,
        _claim: ClaimId,
        _ledger: LedgerPositionRef,
    ) -> Option<CalibrationStatus> {
        None
    }

    /// Half-open permission grant window `[activate_at, expire_at)` for
    /// `(permissions, principal, purpose, claim)` (BD-0019.4 tests 2–4).
    fn permission_grant_window(
        &self,
        _permissions: PermissionRevisionRef,
        _principal: PrincipalRef,
        _purpose: UsePurpose,
        _claim: ClaimId,
    ) -> Option<GrantWindow> {
        None
    }

    /// Whether `principal` is currently authorized to retrieve historical
    /// `assessment` (§8.2). Fails closed (`false`) by default; adapters must
    /// explicitly authorize owning or permitted principals.
    fn historical_retrieval_authorized(
        &self,
        _principal: PrincipalRef,
        _assessment: AssessmentRef,
    ) -> bool {
        false
    }
}
