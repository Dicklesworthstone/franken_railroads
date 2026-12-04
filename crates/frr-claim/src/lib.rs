//! Gauge Claim data model, provenance, fixed-shape projection vocabulary, and
//! residual uncertainty terms (`frr-claim`, BD-0019.2; plan §6.2–§6.5,
//! §7.2–§7.3, §8.1–§8.2, §8.6, §9.3–§9.4).
//!
//! Pure deterministic crate (`D0`, `#![forbid(unsafe_code)]`, zero I/O, zero
//! ambient time, zero `asupersync`, zero concrete subsystem imports).

#![forbid(unsafe_code)]

mod encode;

pub mod claim;
pub mod clock;
pub mod cut;
pub mod proj;
pub mod provenance;
pub mod scope;
pub mod uu;
pub mod validity;
pub mod value;

pub use claim::{CanonicalClaim, Claim, ClaimRefusal, DeriveRequest, SourceLeafRequest};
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
pub use frr_core::ids::Mode;
pub use proj::{
    FixedShape, IntervalTag, KnowledgeTag, PresenceMask, RegionTag, RegisteredSummary, ValueTag,
};
pub use provenance::{
    EvidenceRead, GuardReceiptSet, GuardWitness, ProducerAccessProof, Provenance,
};
pub use scope::{
    About, AccessScopeRef, Additivity, AggregateRef, AssetVersionRef, AssumptionRef,
    AttestationRef, AttributionSet, Availability, BoundWitnessRef, CalibrationRef,
    CalibrationStatus, CategoryRef, CertificateRef, DispositionRef, DistributionRef, EstimandRef,
    EvidenceClass, EvidenceColour, EvidenceRole, FamilyRef, FlipWitnessRef, FunctionalDefinitionId,
    GaugeEnvelope, GuaranteeKind, GuardId, GuardRevisionRef, HypothesisRef, HypothesisSetRef,
    IdentificationFailureRef, IdentificationRef, IdentificationSearchRef, LayerObjectVersionRef,
    LicenceScope, MeasureRef, MethodCardId, NetSpanVersionRef, OwnerRef, ParameterSetRef,
    PeriodRef, Plane, PopulationRef, PriorSensitivityRef, ProbeRef, ProjectionRuleRef,
    QualificationRef, RailLayer, ReadSetRef, Reality, RealizationSpaceRef, RecipeRef, ReducerRef,
    RefClassRef, RobustnessRef, RoleBinding, RolePlanRef, ScenarioObjectRef, ScenarioSpecRef,
    ScopeKey, ScoreReceiptRef, SelectionScopeRef, SourceSliceRef, SpanSetVersionRef,
    SpatialSupport, SubjectRef, Support, ValidityDomainRef, VariationRef, VerificationRef,
    VintageRef, VisibilityRelationRef, WitnessRef,
};
pub use uu::{InvestigationCase, KuKind, RefClassAudit, UuTerm};
pub use validity::{HalfOpenCivil, Membership, covers, valid_at};
pub use value::{
    CanonicalQuantity, ClaimValue, ConfidenceRegion, CoverageLevel, DomainRule,
    IdentifiabilityCrosswalk, IdentifiabilityVerdict, IntervalKind, KnowledgeState, LevelError,
    Probability, RegionConstruction, RegionSemantics, RegionTarget, SensitivityDomain,
};
