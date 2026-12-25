//! Single shared declarations for release intake and reconciliation (§29.6).
//! The non-exhaustive records have no public literal, deserializer or default.
//! They are unsigned. Intake must re-derive the binding before any send.
use crate::{
    AfeId, AltId, ArtifactDigest, BeliefRev, CalibRef, CapRowId, CardRef, ClaimRef, ClassSlot,
    CompanyId, ConnectorKey, DecisionCardRef, DelegationEpoch, DelegationId, DelegationRef, DeskId,
    DestinationRef, Digest, DoaRowRef, EffectClass, EffectId, EligibilityRef, ExposureClaimKind,
    IdemKey, InterventionMode, IssuerId, KillSwitchRef, LaneRef, Mode, Money, OfficerRef, Rational,
    RcCode, RegisteredOperationId, ReviewerPolicyRef, RoleRef, Rung, SchemaId, SetRef, Signature,
    StandingBasis, Target, UtcMillis, VolumeBand,
};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct EffectDraft {
    pub id: EffectId,
    pub class: EffectClass, /* derived from `operation`; re-derived at release intake */
    pub desk: DeskId,
    pub company: CompanyId,
    pub operation: RegisteredOperationId,
    pub payload_digest: Digest,
    pub cites: Vec<ClaimRef>,
    pub card: DecisionCardRef,
    pub alternative: AltId, // the frozen D7 §24.3 card and its chosen alternative
    pub afe: Option<AfeId>, // the frozen AFE revision (D7 §25.3)
    pub route: DraftRoute,  // the concrete destination, resolved at preparation (§29.7 step 2)
    pub artifact: ArtifactDigest,
    pub reversibility: Reversibility,
    pub exposure: ExposureEstimate, // per-effect ℓ from the class's exposure model (§29.7); agent-side. The
    // ExposureBoundReceipt is never a draft field: frr-release obtains it (§29.7 step 5)
    pub actor_checks: ActorCheckRecord, // the 4xx results the ProposalValidator computed, and on which cut
    pub review: ReviewBundle,           // the bytes frr-release renders for review (§29.5)
    pub expires_at: UtcMillis,
    pub idem: IdemKey,
    pub matrix: Digest,
}
// An EffectDraft is unsigned; frrd holds no key (PO-AUTH-10). frr-release accepts it only from frrd's registered
// service identity, re-derives class, slot and route, and treats ℓ, the 4xx record and the review bundle as claims.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftRoute {
    RecommendationOnly {
        target: Target,
    }, // no connector enabled (§29.9 two switches); never releasable (RC-308)
    Bound {
        target: Target,
        destination: DestinationRef,
        connector_config: Digest,
        registry_head: Digest,
    },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewBundle {
    // what the human reviews, built by frrd and covered by the draft digest
    pub card_text: String, // canonical render of the §24 card
    pub claims: Vec<ClaimSummary>,
    pub exposure_basis: ExposureBasis, // §29.7 exposure trust
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimSummary {
    pub claim: ClaimRef,
    pub text: String, /* value, interval, units, colour and as-of */
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExposureBasis {
    FloorBounded,
    AgentComputed,
    MeterBounded(ExposureClaimKind),
} // MeterBounded when an
// ExposureBoundReceipt sets the charge (§29.7)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActorCheckRecord {
    // what frr-release can check about 4xx safety without a model crate (§29.7 step 4)
    pub predicates: Vec<(RcCode, CheckResult)>, // the operation row's complete generated roster (OperationRow.roster)
    pub cut: BeliefRev, // the recipient's BeliefCut revision the checks ran on (§27.8)
    pub inputs: Vec<Digest>, // the delivered records read, e.g. the timekeeping behind RC-402
    pub validator: Digest, // the ProposalValidator and rule-pack build
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckResult {
    Pass,
    Refused(RcCode),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseAuthority {
    HumanApproval(HumanAuthorityToken),
    MultiPartyApproval(Vec<HumanAuthorityToken>), // one token per role the DoA row requires (§29.5)
    Standing(DelegationRef),
}
/// First-party macaroon, minted interactively by a named human inside frr-release (§29.10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HumanAuthorityToken {
    pub effect_digest: Digest,
    pub company: CompanyId,
    pub role: RoleRef,
    pub destination: DestinationRef, // signed target binding, checked against the canonical draft
    pub expires_at: UtcMillis,       // ≤ 15 min (mining §31.3)
    pub issuer: IssuerId,
    pub nonce: Nonce, // single use, keyed by (issuer, signed nonce), consumed with the SendIntent
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nonce(pub u128); // a 128-bit signed approval nonce
/// A delegation-of-authority row in registries/doa.toml, signed by the partner officer. DoaRowRef is its digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoaRow {
    pub company: CompanyId,
    pub revision: u32,
    pub operations: Vec<RegisteredOperationId>,
    pub slot: ClassSlot,
    pub signers: Vec<RoleRef>, // every listed role signs once (§29.5 multi-party sign-off)
    pub holders: Vec<(RoleRef, OfficerRef)>, // the role source: which named humans hold each role
    pub per_effect_max: Money,
    pub cap_rows: Vec<CapRowId>, // shared outstanding caps; rolling or lifetime rows where claimed (§29.7)
    pub granted_by: OfficerRef,
    pub evidence: Vec<Digest>, // e.g. a board resolution for tier-2 caps
    pub valid_from: UtcMillis,
    pub valid_until: UtcMillis,
    pub signature: Signature,
}
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct StandingDelegation {
    pub id: DelegationId,
    pub epoch: DelegationEpoch, // rises on every grant, renewal or revocation
    pub company: CompanyId,
    pub desk: DeskId,
    pub slot: ClassSlot, // Ec(Ec2CommercialMinor) or Ec4Approved only (PO-AUTH-4)
    pub rung: Rung,      // R4Delegated or R5DelegatedTier2
    pub artifact: ArtifactDigest, // strong pin required (RC-846)
    pub caveats: Vec<Caveat>,
    pub cap: ExposureCap,
    pub granted_by: OfficerRef,
    pub doa_row: DoaRowRef,
    pub expires_at: UtcMillis,              // ≤ 7 days, renewable (TARGET)
    pub t_detect: Duration, // declared 95th-percentile detection time, registered with the campaign
    pub monitors: Vec<MonitorSpec>, // the five §29.8 monitors
    pub kill: KillSwitchRef, // any officer; revocation propagates before the next release
    pub intervention: InterventionMode, // StandingRelease, always
    pub reviewer_policy: ReviewerPolicyRef, // post-release review, auto-acceptance and override or rollback rights
    pub eligibility: EligibilityRef,
    pub volume: VolumeBand,
    pub basis: StandingBasis,
    pub exposure_claim: ExposureClaimKind, // DeterministicBound or CalibratedRiskLimit; never BudgetEstimate
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Caveat {
    MaxPerEffect(Money),
    Rate { n: u32, per_s: u32 },
    PriceBand { lane: LaneRef, lo: RateQ, hi: RateQ },
    Customers(SetRef),
    ReversibleWithin(Duration),
    CalibratedTwin(CalibRef),
    ModeIs(Mode),
    TargetIs(Target),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonitorSpec {
    pub statistic: SchemaId,
    pub window: Option<Duration>, /* None: since grant */
    pub threshold: Rational,
    pub max_age: Duration,
} // freshness bound
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExposureCap {
    pub row: CapRowId,
    pub cap: Money,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExposureEstimate {
    pub l: Money,
    pub card: CardRef, /* the §22 exposure-model card */
    pub basis: ExposureBasis,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reversibility {
    Reversible,
    ReversibleWithin(Duration),
    Irreversible,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateQ(pub Rational); // an exact rate quantity
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FenceToken {
    pub epoch: DelegationEpoch,
    pub target_ref: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendIntent {
    // persisted by begin_send; route, payload and key never change (§29.7 step 6)
    pub effect: EffectId,
    pub payload_digest: Digest,
    pub route: DraftRoute,
    pub key: ConnectorKey,
    pub fence: FenceToken,
    pub attempts: u32, // the latest durable connector attempt number
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendOutcome {
    Applied(TargetReceipt),
    NotApplied {
        evidence: Digest,
    }, // definitive: no earlier attempt can still apply; closes the logical effect
    Retryable {
        through_attempt: u32,
        evidence: Digest,
    }, // authoritative non-application through that attempt
    Unknown, // includes a negative lookup without definitive evidence
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetReceipt {
    pub key: ConnectorKey,
    pub destination: DestinationRef,
    pub target_ref: String,
    pub at: UtcMillis,
    pub evidence: Digest,
}
