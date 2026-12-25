//! Gauge Claim data model, provenance, fixed-shape projection vocabulary, and
//! residual uncertainty terms (`frr-claim`, BD-0019.2; plan §6.2–§6.5,
//! §7.2–§7.3, §8.1–§8.2, §8.6, §9.3–§9.4).
//!
//! Pure deterministic crate (`D0`, `#![forbid(unsafe_code)]`, zero I/O, zero
//! ambient time, zero `asupersync`, zero concrete subsystem imports).

#![forbid(unsafe_code)]

// One immutable accessor convention for Claim and the evidence records it
// exposes. Collections only yield slices, never mutable storage.
macro_rules! read_field {
    ($field:ident: &[$element:ty]) => {
        pub fn $field(&self) -> &[$element] {
            &self.$field
        }
    };
    ($field:ident: &$ty:ty) => {
        pub const fn $field(&self) -> &$ty {
            &self.$field
        }
    };
    ($field:ident: $ty:ty) => {
        pub const fn $field(&self) -> $ty {
            self.$field
        }
    };
}

mod encode;

pub mod cache;
pub mod claim;
pub mod clock;
pub mod cut;
pub mod forecast;
pub mod guard;
pub mod identity;
pub mod lint;
pub mod nl;
pub mod proj;
pub mod promote;
pub mod provenance;
pub mod recipient;
pub mod reduce;
pub mod scope;
pub mod score;
pub mod uu;
pub mod validity;
pub mod value;

pub use cache::{
    GuardCache, UseService, bounds_contains, common_stability_interval, intersect_stability,
};
pub use claim::{
    CanonicalClaim, Claim, ClaimRefusal, DeriveRequest, ROW_DOUBLE_COUNT,
    ROW_INCOMPATIBLE_QUANTITY_BASIS, ROW_INVALID_SUPPORT_OPERATION,
    ROW_MEAN_WITHOUT_LIKE_POPULATION, SourceLeafRequest,
};
pub use clock::{
    ClockError, ClockStamp, EffectiveInstrumentWitness, StateObservationWitness, TickWindow,
    TimeBound, TransitionLagWitness, ValidWindow, Validity,
};
pub use cut::{
    AsOf, AvailabilityWitnessRecord, CutDependency, CutInputManifest, DependencyKind,
    FirstKnownBasis, InformationCut, ROW_HINDCAST_WITHOUT_WITNESS, ROW_INFORMATION_CUT_INELIGIBLE,
    ReleaseEligibility, ResolvedCut, cut_id, release_eligibility, resolve, source_release,
    verify_resolved_cut,
};
pub use frr_core::ids::{ClaimRef, Mode};
pub use guard::{
    AnchorDeliveryVintageGuard, ClaimGuard, ClaimGuardMeta, ClaimUse, CurrentUseView,
    DependencyHeadStatus, EmitClaims, FixtureEvidence, FixtureGateUse, FixtureVerdict, GrantWindow,
    IdentifiabilityUncertaintyGuard, LicenceWallDisclosureGuard, ResolvedCheck,
    SupportArithmeticGuard, UseAssessment, UseContext, UsePurpose, lane_permits,
};
pub use proj::{
    FixedShape, IntervalTag, KnowledgeTag, PresenceMask, RegionTag, RegisteredSummary, ValueTag,
};
pub use promote::{PromotionRequest, QualificationGuard, promote, reality_of};
pub use provenance::{
    EvidenceRead, GuardReceiptSet, GuardWitness, ProducerAccessProof, Provenance,
};
pub use reduce::{
    Containment, Contribution, CountedKey, CountedObject, DisjointnessWitness, Quantity,
    RecipeBody, recipe_digest, reduce_extensive, reduce_ratio,
};
pub use scope::{
    About, AccessScopeRef, Additivity, AggregateRef, AssessmentRef, AssetVersionRef, AssumptionRef,
    AttestationRef, AttributionSet, Availability, BoundWitnessRef, CalibrationRef,
    CalibrationStatus, CategoryRef, CertificateRef, ComponentRef, CurrentUseViewRef, DedupKeyRef,
    DispositionRef, DistributionRef, EligibilityRuleRef, EstimandRef, EvaluationScopeRef,
    EventRuleRef, EvidenceClass, EvidenceColour, EvidenceRole, ExclusionRuleRef, FamilyRef,
    FlipWitnessRef, FunctionalDefinitionId, GaugeEnvelope, GuaranteeKind, GuardId,
    GuardRevisionRef, HypothesisRef, HypothesisSetRef, IdentificationFailureRef, IdentificationRef,
    IdentificationSearchRef, LayerObjectVersionRef, LedgerPositionRef, LicenceScope, MeasureRef,
    MethodCardId, NetSpanVersionRef, OwnerRef, ParameterSetRef, PeriodRef, PermissionRevisionRef,
    Plane, PopulationRef, PriorSensitivityRef, ProbeRef, ProducerRef, ProjectionRuleRef,
    QualificationRef, QualificationStateRef, RailLayer, ReadSetRef, Reality, RealizationSpaceRef,
    RecipeRef, RedactionRef, ReducerRef, RefClassRef, RobustnessRef, RoleBinding, RolePlanRef,
    ScenarioObjectRef, ScenarioSpecRef, ScopeKey, ScoreReceiptRef, SelectionScopeRef,
    SourceSliceRef, SpanSetVersionRef, SpatialSupport, SubjectRef, Support, ValidityDomainRef,
    VariationRef, VerdictRef, VerificationRef, VintageRef, VisibilityRelationRef, WitnessRef,
};
pub use uu::{InvestigationCase, KuKind, RefClassAudit, UuTerm};
pub use validity::{HalfOpenCivil, Membership, covers, valid_at};
pub use value::{
    CanonicalQuantity, ClaimValue, ConfidenceRegion, CoverageLevel, DomainRule,
    IdentifiabilityCrosswalk, IdentifiabilityVerdict, IntervalKind, KnowledgeState, LevelError,
    Probability, RegionConstruction, RegionSemantics, RegionTarget, SensitivityDomain,
};
