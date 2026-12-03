//! Exhaustive, wildcard-free projections over every shared-vocabulary enum
//! generated from `COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md` (BD-0333.1).
//!
//! Every `match` in this module is exhaustive with zero `_` arms, enforced both
//! by `rustc` (`#![deny(unreachable_patterns)]` + enum exhaustiveness) and by
//! `plan-check contracts gen` (`check_projections_no_wildcard`).
//!
//! Compile-time `const` assertions evaluate every projection function on a
//! witness of every variant and verify that:
//! 1. The witness count equals the generator's `VARIANT_COUNT_*`.
//! 2. All mapped tag ordinals are pairwise distinct and dense in `0..N`.
//!
//! Therefore, changing any arm so two variants collide on an ordinal, or
//! deleting any arm, fails to compile.

use crate::generated::*;

/// Projection schema version for contract checks (§8.2, DR E08).
pub const PROJECTION_SCHEMA_VERSION: u16 = 1;

/// Refusal code when a learned policy artifact's recorded projection version
/// does not match (§8.2, DR E08: RC-620).
pub const PROJECTION_VERSION_MISMATCH_REFUSAL: RefusalCode = RefusalCode(620);

/// Slot-presence bitmask constants for §8.2 fixed-shape `ClaimValue` projections.
pub const SLOT_POINT: u8 = 1 << 0;
pub const SLOT_INTERVAL_ENDS: u8 = 1 << 1;
pub const SLOT_QUANTILES: u8 = 1 << 2;
pub const SLOT_REFUSAL_CODE: u8 = 1 << 3;

/// Compile-time check that every variant maps to a unique ordinal in `0..N`.
pub const fn assert_unique_dense_ordinals<const N: usize>(ordinals: [u8; N]) {
    let mut i = 0;
    while i < N {
        assert!(
            (ordinals[i] as usize) < N,
            "projection ordinal out of dense 0..N range"
        );
        let mut j = i + 1;
        while j < N {
            assert!(
                ordinals[i] != ordinals[j],
                "duplicate projection ordinal: one variant erases another"
            );
            j += 1;
        }
        i += 1;
    }
}

// ------------------------------------------------------------------ §8.2 tags

pub const fn value_tag_ordinal(tag: &ValueTag) -> u8 {
    match tag {
        ValueTag::Exact => ValueTag::Exact as u8,
        ValueTag::Interval => ValueTag::Interval as u8,
        ValueTag::Quantiles => ValueTag::Quantiles as u8,
        ValueTag::Distribution => ValueTag::Distribution as u8,
        ValueTag::Ensemble => ValueTag::Ensemble as u8,
        ValueTag::Category => ValueTag::Category as u8,
        ValueTag::Projected => ValueTag::Projected as u8,
        ValueTag::StateOnly => ValueTag::StateOnly as u8,
        ValueTag::Refused => ValueTag::Refused as u8,
    }
}

pub const fn knowledge_tag_ordinal(tag: &KnowledgeTag) -> u8 {
    match tag {
        KnowledgeTag::Identified => KnowledgeTag::Identified as u8,
        KnowledgeTag::Bounded => KnowledgeTag::Bounded as u8,
        KnowledgeTag::PriorAssisted => KnowledgeTag::PriorAssisted as u8,
        KnowledgeTag::Unidentified => KnowledgeTag::Unidentified as u8,
        KnowledgeTag::Unresolved => KnowledgeTag::Unresolved as u8,
        KnowledgeTag::ScenarioAxis => KnowledgeTag::ScenarioAxis as u8,
    }
}

pub const fn interval_tag_ordinal(tag: &IntervalTag) -> u8 {
    match tag {
        IntervalTag::CertifiedEnclosure => IntervalTag::CertifiedEnclosure as u8,
        IntervalTag::FeasibleSet => IntervalTag::FeasibleSet as u8,
        IntervalTag::Credible => IntervalTag::Credible as u8,
        IntervalTag::Predictive => IntervalTag::Predictive as u8,
        IntervalTag::Conformal => IntervalTag::Conformal as u8,
    }
}

pub const fn region_tag_ordinal(tag: &RegionTag) -> u8 {
    match tag {
        RegionTag::Sensitivity => RegionTag::Sensitivity as u8,
        RegionTag::Confidence => RegionTag::Confidence as u8,
        RegionTag::Probabilistic => RegionTag::Probabilistic as u8,
    }
}

// --------------------------------------------------------- §8.2 value / state

pub const fn claim_value_tag<Q>(value: &ClaimValue<Q>) -> ValueTag {
    match value {
        ClaimValue::Exact(..) => ValueTag::Exact,
        ClaimValue::Interval { .. } => ValueTag::Interval,
        ClaimValue::Quantiles(..) => ValueTag::Quantiles,
        ClaimValue::Distribution(..) => ValueTag::Distribution,
        ClaimValue::Ensemble { .. } => ValueTag::Ensemble,
        ClaimValue::Category(..) => ValueTag::Category,
        ClaimValue::Projected { .. } => ValueTag::Projected,
        ClaimValue::StateOnly => ValueTag::StateOnly,
        ClaimValue::Refused(..) => ValueTag::Refused,
    }
}

pub const fn claim_value_ordinal<Q>(value: &ClaimValue<Q>) -> u8 {
    value_tag_ordinal(&claim_value_tag(value))
}

pub const fn interval_kind_tag(kind: &IntervalKind) -> IntervalTag {
    match kind {
        IntervalKind::CertifiedEnclosure { .. } => IntervalTag::CertifiedEnclosure,
        IntervalKind::FeasibleSet { .. } => IntervalTag::FeasibleSet,
        IntervalKind::Credible(..) => IntervalTag::Credible,
        IntervalKind::Predictive(..) => IntervalTag::Predictive,
        IntervalKind::Conformal { .. } => IntervalTag::Conformal,
    }
}

pub const fn interval_kind_ordinal(kind: &IntervalKind) -> u8 {
    interval_tag_ordinal(&interval_kind_tag(kind))
}

pub const fn interval_kind_region_tag(kind: &IntervalKind) -> Option<RegionTag> {
    match kind {
        IntervalKind::CertifiedEnclosure { region } => Some(region_semantics_tag(region)),
        IntervalKind::FeasibleSet { region } => Some(region_semantics_tag(region)),
        IntervalKind::Credible(..) => None,
        IntervalKind::Predictive(..) => None,
        IntervalKind::Conformal { .. } => None,
    }
}

pub const fn region_semantics_tag(region: &RegionSemantics) -> RegionTag {
    match region {
        RegionSemantics::Sensitivity(..) => RegionTag::Sensitivity,
        RegionSemantics::Confidence(..) => RegionTag::Confidence,
        RegionSemantics::Probabilistic { .. } => RegionTag::Probabilistic,
    }
}

pub const fn region_semantics_ordinal(region: &RegionSemantics) -> u8 {
    region_tag_ordinal(&region_semantics_tag(region))
}

pub const fn domain_rule_ordinal(rule: &DomainRule) -> u8 {
    match rule {
        DomainRule::LikelihoodDrop { .. } => 0,
        DomainRule::Registered { .. } => 1,
    }
}

pub const fn region_target_ordinal(target: &RegionTarget) -> u8 {
    match target {
        RegionTarget::Scalar { .. } => 0,
        RegionTarget::Joint { .. } => 1,
    }
}

pub const fn region_construction_ordinal(construction: &RegionConstruction) -> u8 {
    match construction {
        RegionConstruction::ExactPivot { .. } => 0,
        RegionConstruction::LikelihoodRatio { .. } => 1,
        RegionConstruction::Simulated { .. } => 2,
    }
}

pub const fn knowledge_state_tag(state: &KnowledgeState) -> KnowledgeTag {
    match state {
        KnowledgeState::Identified(..) => KnowledgeTag::Identified,
        KnowledgeState::Bounded(..) => KnowledgeTag::Bounded,
        KnowledgeState::PriorAssisted(..) => KnowledgeTag::PriorAssisted,
        KnowledgeState::Unidentified(..) => KnowledgeTag::Unidentified,
        KnowledgeState::Unresolved(..) => KnowledgeTag::Unresolved,
        KnowledgeState::ScenarioAxis(..) => KnowledgeTag::ScenarioAxis,
    }
}

pub const fn knowledge_state_ordinal(state: &KnowledgeState) -> u8 {
    knowledge_tag_ordinal(&knowledge_state_tag(state))
}

pub const fn additivity_ordinal(additivity: &Additivity) -> u8 {
    match additivity {
        Additivity::Extensive { .. } => 0,
        Additivity::Intensive { .. } => 1,
        Additivity::Categorical => 2,
        Additivity::NonAdditive => 3,
    }
}

pub const fn spatial_support_ordinal(support: &SpatialSupport) -> u8 {
    match support {
        SpatialSupport::Point(..) => 0,
        SpatialSupport::Spans(..) => 1,
        SpatialSupport::Aggregate(..) => 2,
    }
}

// ------------------------------------------------------ §8.3 gauge vocabulary

pub const fn guarantee_kind_ordinal(kind: &GuaranteeKind) -> u8 {
    match kind {
        GuaranteeKind::ExactIdentity => 0,
        GuaranteeKind::DeterministicEnclosure => 1,
        GuaranteeKind::StatisticalCoverage => 2,
        GuaranteeKind::EmpiricalValidation => 3,
        GuaranteeKind::ModelConditional => 4,
        GuaranteeKind::PolicyBound => 5,
    }
}

pub const fn claim_type_ordinal(ct: &ClaimType) -> u8 {
    match ct {
        ClaimType::KnownAnswer => 0,
        ClaimType::Parity => 1,
        ClaimType::ValidatedScoped(..) => 2,
        ClaimType::Reconciliation { .. } => 3,
        ClaimType::Performance => 4,
    }
}

pub const fn public_leg_ordinal(leg: &PublicLeg) -> u8 {
    match leg {
        PublicLeg::Holdout => 0,
        PublicLeg::Prospective => 1,
    }
}

// ------------------------------------------- §32.2 quantity & §32.4 time-scale

pub const fn amount_result_ordinal<T>(amount: &AmountResult<T>) -> u8 {
    match amount {
        AmountResult::Point { .. } => 0,
        AmountResult::Bounded { .. } => 1,
        AmountResult::Unresolved { .. } => 2,
    }
}

pub const fn unresolved_reason_ordinal(reason: &UnresolvedReason) -> u8 {
    match reason {
        UnresolvedReason::Unpaired => 0,
        UnresolvedReason::OutsideSupport => 1,
        UnresolvedReason::Overflow => 2,
        UnresolvedReason::MissingEvidence(..) => 3,
    }
}

pub const fn time_scale_ordinal(scale: &TimeScale) -> u8 {
    match scale {
        TimeScale::PosixMs => 0,
        TimeScale::Utc => 1,
        TimeScale::Smeared { .. } => 2,
        TimeScale::Tai => 3,
    }
}

pub const fn conversion_policy_ordinal(policy: &ConversionPolicy) -> u8 {
    match policy {
        ConversionPolicy::LeapTable { .. } => 0,
        ConversionPolicy::RefuseLeapLabels => 1,
        ConversionPolicy::SmearInverse { .. } => 2,
        ConversionPolicy::NoLeapInSupport { .. } => 3,
    }
}

pub const fn time_label_evidence_ordinal(evidence: &TimeLabelEvidence) -> u8 {
    match evidence {
        TimeLabelEvidence::Ordinary => 0,
        TimeLabelEvidence::LeapSecond { .. } => 1,
    }
}

// ------------------------------------------ r7 cross-owner shared-vocab enums

pub const fn arithmetic_class_ordinal(class: &ArithmeticClass) -> u8 {
    match class {
        ArithmeticClass::ExactInteger => 0,
        ArithmeticClass::ExactRational => 1,
        ArithmeticClass::CertifiedOutwardRounded => 2,
        ArithmeticClass::FloatPerIsa => 3,
        ArithmeticClass::FloatPortable => 4,
    }
}

pub const fn assignment_purpose_ordinal(purpose: &AssignmentPurpose) -> u8 {
    match purpose {
        AssignmentPurpose::Classify => 0,
        AssignmentPurpose::Assemble => 1,
        AssignmentPurpose::Stage { .. } => 2,
        AssignmentPurpose::Rehandle { .. } => 3,
    }
}

pub const fn track_formulation_ordinal(formulation: &TrackFormulation) -> u8 {
    match formulation {
        TrackFormulation::Dated => 0,
        TrackFormulation::OneBlockPerTrackConcurrent => 1,
    }
}

pub const fn intervention_mode_ordinal(mode: &InterventionMode) -> u8 {
    match mode {
        InterventionMode::Simulated => 0,
        InterventionMode::Forecast => 1,
        InterventionMode::Shadow => 2,
        InterventionMode::RecommendationOffer => 3,
        InterventionMode::StandingRelease => 4,
    }
}

pub const fn exposure_claim_kind_ordinal(kind: &ExposureClaimKind) -> u8 {
    match kind {
        ExposureClaimKind::DeterministicBound => 0,
        ExposureClaimKind::CalibratedRiskLimit => 1,
        ExposureClaimKind::BudgetEstimate => 2,
    }
}

pub const fn standing_basis_ordinal(basis: &StandingBasis) -> u8 {
    match basis {
        StandingBasis::Identified { .. } => 0,
        StandingBasis::StandingTrial { .. } => 1,
    }
}

pub const fn diagnostic_status_ordinal(status: &DiagnosticStatus) -> u8 {
    match status {
        DiagnosticStatus::Established => 0,
        DiagnosticStatus::Refuted => 1,
        DiagnosticStatus::Unresolved => 2,
    }
}

pub const fn attribution_convention_ordinal(conv: &AttributionConvention) -> u8 {
    match conv {
        AttributionConvention::OrderedTelescoping { .. } => 0,
        AttributionConvention::Shapley { .. } => 1,
        AttributionConvention::MainEffectsPlusInteraction => 2,
    }
}

pub const fn interaction_treatment_ordinal(treatment: &InteractionTreatment) -> u8 {
    match treatment {
        InteractionTreatment::ExplicitResidual => 0,
        InteractionTreatment::AssignedByConvention => 1,
    }
}

pub const fn regret_channel_ordinal(channel: &RegretChannel) -> u8 {
    match channel {
        RegretChannel::Information => 0,
        RegretChannel::ModelClass => 1,
        RegretChannel::OptimizationBudget => 2,
        RegretChannel::Execution => 3,
        RegretChannel::OtherActors => 4,
    }
}

// ---------------------------------- §8.2 fixed-shape slot-presence projection

/// Type-level slot presence for a `ClaimValue<Q>` (§8.2).
///
/// Enforces:
/// - `point` is filled (`SLOT_POINT`) only for `Exact` and `Projected`;
/// - `interval_ends` is filled (`SLOT_INTERVAL_ENDS`) only for `Interval`, with
///   its two ends and never a midpoint or mean;
/// - `quantile_count` is filled (`SLOT_QUANTILES`) only for `Quantiles` (as-issued
///   levels only, no implied interpolation);
/// - `Category`, `StateOnly`, and `Refused` carry no numeric slot, and `Refused`
///   carries its `refusal_code` (`SLOT_REFUSAL_CODE`);
/// - `Exact(0)` and an absent value differ in `presence_mask`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimValueProjection<Q> {
    pub value_tag: ValueTag,
    pub interval_tag: Option<IntervalTag>,
    pub region_tag: Option<RegionTag>,
    pub presence_mask: u8,
    pub point: Option<Q>,
    pub interval_ends: Option<(Q, Q)>,
    pub quantile_count: Option<usize>,
    pub refusal_code: Option<RefusalCode>,
}

pub fn project_claim_value<Q: Copy>(value: &ClaimValue<Q>) -> ClaimValueProjection<Q> {
    match value {
        ClaimValue::Exact(v) => ClaimValueProjection {
            value_tag: ValueTag::Exact,
            interval_tag: None,
            region_tag: None,
            presence_mask: SLOT_POINT,
            point: Some(*v),
            interval_ends: None,
            quantile_count: None,
            refusal_code: None,
        },
        ClaimValue::Interval { ends, kind } => ClaimValueProjection {
            value_tag: ValueTag::Interval,
            interval_tag: Some(interval_kind_tag(kind)),
            region_tag: interval_kind_region_tag(kind),
            presence_mask: SLOT_INTERVAL_ENDS,
            point: None,
            interval_ends: Some((ends.lo, ends.hi)),
            quantile_count: None,
            refusal_code: None,
        },
        ClaimValue::Quantiles(levels) => ClaimValueProjection {
            value_tag: ValueTag::Quantiles,
            interval_tag: None,
            region_tag: None,
            presence_mask: SLOT_QUANTILES,
            point: None,
            interval_ends: None,
            quantile_count: Some(levels.len()),
            refusal_code: None,
        },
        ClaimValue::Distribution(..) => ClaimValueProjection {
            value_tag: ValueTag::Distribution,
            interval_tag: None,
            region_tag: None,
            presence_mask: 0,
            point: None,
            interval_ends: None,
            quantile_count: None,
            refusal_code: None,
        },
        ClaimValue::Ensemble { .. } => ClaimValueProjection {
            value_tag: ValueTag::Ensemble,
            interval_tag: None,
            region_tag: None,
            presence_mask: 0,
            point: None,
            interval_ends: None,
            quantile_count: None,
            refusal_code: None,
        },
        ClaimValue::Category(..) => ClaimValueProjection {
            value_tag: ValueTag::Category,
            interval_tag: None,
            region_tag: None,
            presence_mask: 0,
            point: None,
            interval_ends: None,
            quantile_count: None,
            refusal_code: None,
        },
        ClaimValue::Projected { value, .. } => ClaimValueProjection {
            value_tag: ValueTag::Projected,
            interval_tag: None,
            region_tag: None,
            presence_mask: SLOT_POINT,
            point: Some(*value),
            interval_ends: None,
            quantile_count: None,
            refusal_code: None,
        },
        ClaimValue::StateOnly => ClaimValueProjection {
            value_tag: ValueTag::StateOnly,
            interval_tag: None,
            region_tag: None,
            presence_mask: 0,
            point: None,
            interval_ends: None,
            quantile_count: None,
            refusal_code: None,
        },
        ClaimValue::Refused(refusal) => ClaimValueProjection {
            value_tag: ValueTag::Refused,
            interval_tag: None,
            region_tag: None,
            presence_mask: SLOT_REFUSAL_CODE,
            point: None,
            interval_ends: None,
            quantile_count: None,
            refusal_code: Some(refusal.code),
        },
    }
}

// --------------------------- Compile-time ordinal uniqueness & count proofs

const fn sample_sensitivity_domain() -> SensitivityDomain {
    SensitivityDomain {
        rule: DomainRule::Registered {
            spec: ScenarioSpecRef(0),
        },
        rationale: MethodCardId(0),
    }
}

const fn sample_confidence_region() -> ConfidenceRegion {
    ConfidenceRegion {
        level: CoverageLevel(950),
        target: RegionTarget::Scalar {
            functional: FunctionalDefinitionId(0),
        },
        construction: RegionConstruction::ExactPivot {
            method: MethodCardId(0),
        },
        assumptions: Vec::new(),
        calibration: CalibrationRef(0),
    }
}

const _: () = {
    assert_unique_dense_ordinals::<VARIANT_COUNT_VALUE_TAG>([
        value_tag_ordinal(&ValueTag::Exact),
        value_tag_ordinal(&ValueTag::Interval),
        value_tag_ordinal(&ValueTag::Quantiles),
        value_tag_ordinal(&ValueTag::Distribution),
        value_tag_ordinal(&ValueTag::Ensemble),
        value_tag_ordinal(&ValueTag::Category),
        value_tag_ordinal(&ValueTag::Projected),
        value_tag_ordinal(&ValueTag::StateOnly),
        value_tag_ordinal(&ValueTag::Refused),
    ]);

    const CLAIM_QUANTILES: &ClaimValue<i64> = &ClaimValue::Quantiles(Vec::new());
    assert_unique_dense_ordinals::<VARIANT_COUNT_CLAIM_VALUE>([
        claim_value_ordinal(&ClaimValue::Exact(0_i64)),
        claim_value_ordinal(&ClaimValue::Interval {
            ends: Bounds { lo: 0_i64, hi: 1 },
            kind: IntervalKind::Credible(CoverageLevel(950)),
        }),
        claim_value_ordinal(CLAIM_QUANTILES),
        claim_value_ordinal(&ClaimValue::<i64>::Distribution(DistributionRef(0))),
        claim_value_ordinal(&ClaimValue::<i64>::Ensemble {
            index: RealizationSpaceRef(0),
            artifact: ContentHash([0; 32]),
        }),
        claim_value_ordinal(&ClaimValue::<i64>::Category(CategoryRef(0))),
        claim_value_ordinal(&ClaimValue::Projected {
            value: 0_i64,
            policy: ProjectionRuleRef(0),
            basis: ClaimId(0),
        }),
        claim_value_ordinal(&ClaimValue::<i64>::StateOnly),
        claim_value_ordinal(&ClaimValue::<i64>::Refused(Refusal {
            code: RefusalCode(620),
        })),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_INTERVAL_TAG>([
        interval_tag_ordinal(&IntervalTag::CertifiedEnclosure),
        interval_tag_ordinal(&IntervalTag::FeasibleSet),
        interval_tag_ordinal(&IntervalTag::Credible),
        interval_tag_ordinal(&IntervalTag::Predictive),
        interval_tag_ordinal(&IntervalTag::Conformal),
    ]);

    const IK_CERT: &IntervalKind = &IntervalKind::CertifiedEnclosure {
        region: RegionSemantics::Sensitivity(sample_sensitivity_domain()),
    };
    const IK_FEAS: &IntervalKind = &IntervalKind::FeasibleSet {
        region: RegionSemantics::Sensitivity(sample_sensitivity_domain()),
    };
    assert_unique_dense_ordinals::<VARIANT_COUNT_INTERVAL_KIND>([
        interval_kind_ordinal(IK_CERT),
        interval_kind_ordinal(IK_FEAS),
        interval_kind_ordinal(&IntervalKind::Credible(CoverageLevel(950))),
        interval_kind_ordinal(&IntervalKind::Predictive(CoverageLevel(950))),
        interval_kind_ordinal(&IntervalKind::Conformal {
            level: CoverageLevel(950),
            calibration: CalibrationRef(0),
        }),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_REGION_TAG>([
        region_tag_ordinal(&RegionTag::Sensitivity),
        region_tag_ordinal(&RegionTag::Confidence),
        region_tag_ordinal(&RegionTag::Probabilistic),
    ]);

    const RS_SENS: &RegionSemantics = &RegionSemantics::Sensitivity(sample_sensitivity_domain());
    const RS_CONF: &RegionSemantics = &RegionSemantics::Confidence(sample_confidence_region());
    assert_unique_dense_ordinals::<VARIANT_COUNT_REGION_SEMANTICS>([
        region_semantics_ordinal(RS_SENS),
        region_semantics_ordinal(RS_CONF),
        region_semantics_ordinal(&RegionSemantics::Probabilistic {
            law: DistributionRef(0),
            level: CoverageLevel(950),
        }),
    ]);

    const DR_DROP: &DomainRule = &DomainRule::LikelihoodDrop {
        max_drop_millinat: 500,
        profile_over: Vec::new(),
    };
    assert_unique_dense_ordinals::<VARIANT_COUNT_DOMAIN_RULE>([
        domain_rule_ordinal(DR_DROP),
        domain_rule_ordinal(&DomainRule::Registered {
            spec: ScenarioSpecRef(0),
        }),
    ]);

    const RT_JOINT: &RegionTarget = &RegionTarget::Joint {
        functionals: Vec::new(),
        selection: SelectionScopeRef(0),
    };
    assert_unique_dense_ordinals::<VARIANT_COUNT_REGION_TARGET>([
        region_target_ordinal(&RegionTarget::Scalar {
            functional: FunctionalDefinitionId(0),
        }),
        region_target_ordinal(RT_JOINT),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_REGION_CONSTRUCTION>([
        region_construction_ordinal(&RegionConstruction::ExactPivot {
            method: MethodCardId(0),
        }),
        region_construction_ordinal(&RegionConstruction::LikelihoodRatio {
            drop_millinat: 500,
            df: 1,
        }),
        region_construction_ordinal(&RegionConstruction::Simulated {
            method: MethodCardId(0),
        }),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_KNOWLEDGE_TAG>([
        knowledge_tag_ordinal(&KnowledgeTag::Identified),
        knowledge_tag_ordinal(&KnowledgeTag::Bounded),
        knowledge_tag_ordinal(&KnowledgeTag::PriorAssisted),
        knowledge_tag_ordinal(&KnowledgeTag::Unidentified),
        knowledge_tag_ordinal(&KnowledgeTag::Unresolved),
        knowledge_tag_ordinal(&KnowledgeTag::ScenarioAxis),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_KNOWLEDGE_STATE>([
        knowledge_state_ordinal(&KnowledgeState::Identified(IdentificationRef(0))),
        knowledge_state_ordinal(&KnowledgeState::Bounded(BoundWitnessRef(0))),
        knowledge_state_ordinal(&KnowledgeState::PriorAssisted(PriorSensitivityRef(0))),
        knowledge_state_ordinal(&KnowledgeState::Unidentified(IdentificationFailureRef(0))),
        knowledge_state_ordinal(&KnowledgeState::Unresolved(IdentificationSearchRef(0))),
        knowledge_state_ordinal(&KnowledgeState::ScenarioAxis(ScenarioSpecRef(0))),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_ADDITIVITY>([
        additivity_ordinal(&Additivity::Extensive {
            measure: MeasureRef(0),
        }),
        additivity_ordinal(&Additivity::Intensive {
            reducer: ReducerRef(0),
        }),
        additivity_ordinal(&Additivity::Categorical),
        additivity_ordinal(&Additivity::NonAdditive),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_SPATIAL_SUPPORT>([
        spatial_support_ordinal(&SpatialSupport::Point(SubjectRef(0))),
        spatial_support_ordinal(&SpatialSupport::Spans(SpanSetVersionRef(0))),
        spatial_support_ordinal(&SpatialSupport::Aggregate(AggregateRef(0))),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_GUARANTEE_KIND>([
        guarantee_kind_ordinal(&GuaranteeKind::ExactIdentity),
        guarantee_kind_ordinal(&GuaranteeKind::DeterministicEnclosure),
        guarantee_kind_ordinal(&GuaranteeKind::StatisticalCoverage),
        guarantee_kind_ordinal(&GuaranteeKind::EmpiricalValidation),
        guarantee_kind_ordinal(&GuaranteeKind::ModelConditional),
        guarantee_kind_ordinal(&GuaranteeKind::PolicyBound),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_AMOUNT_RESULT>([
        amount_result_ordinal(&AmountResult::Point {
            value: 0_i64,
            bounds: None,
        }),
        amount_result_ordinal(&AmountResult::Bounded { lo: 0_i64, hi: 1 }),
        amount_result_ordinal(&AmountResult::<i64>::Unresolved {
            bounds: None,
            reason: UnresolvedReason::Unpaired,
        }),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_UNRESOLVED_REASON>([
        unresolved_reason_ordinal(&UnresolvedReason::Unpaired),
        unresolved_reason_ordinal(&UnresolvedReason::OutsideSupport),
        unresolved_reason_ordinal(&UnresolvedReason::Overflow),
        unresolved_reason_ordinal(&UnresolvedReason::MissingEvidence(RefusalCode(620))),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_TIME_SCALE>([
        time_scale_ordinal(&TimeScale::PosixMs),
        time_scale_ordinal(&TimeScale::Utc),
        time_scale_ordinal(&TimeScale::Smeared {
            function: SmearFunctionId(0),
        }),
        time_scale_ordinal(&TimeScale::Tai),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_CONVERSION_POLICY>([
        conversion_policy_ordinal(&ConversionPolicy::LeapTable {
            table: ContentHash([0; 32]),
        }),
        conversion_policy_ordinal(&ConversionPolicy::RefuseLeapLabels),
        conversion_policy_ordinal(&ConversionPolicy::SmearInverse {
            function: SmearFunctionId(0),
            table: ContentHash([0; 32]),
        }),
        conversion_policy_ordinal(&ConversionPolicy::NoLeapInSupport {
            from: UtcMillis(0),
            to: UtcMillis(1),
        }),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_TIME_LABEL_EVIDENCE>([
        time_label_evidence_ordinal(&TimeLabelEvidence::Ordinary),
        time_label_evidence_ordinal(&TimeLabelEvidence::LeapSecond {
            label: LocalDateTime(0),
        }),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_ARITHMETIC_CLASS>([
        arithmetic_class_ordinal(&ArithmeticClass::ExactInteger),
        arithmetic_class_ordinal(&ArithmeticClass::ExactRational),
        arithmetic_class_ordinal(&ArithmeticClass::CertifiedOutwardRounded),
        arithmetic_class_ordinal(&ArithmeticClass::FloatPerIsa),
        arithmetic_class_ordinal(&ArithmeticClass::FloatPortable),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_ASSIGNMENT_PURPOSE>([
        assignment_purpose_ordinal(&AssignmentPurpose::Classify),
        assignment_purpose_ordinal(&AssignmentPurpose::Assemble),
        assignment_purpose_ordinal(&AssignmentPurpose::Stage { pass: 1 }),
        assignment_purpose_ordinal(&AssignmentPurpose::Rehandle { moves: 1 }),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_TRACK_FORMULATION>([
        track_formulation_ordinal(&TrackFormulation::Dated),
        track_formulation_ordinal(&TrackFormulation::OneBlockPerTrackConcurrent),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_INTERVENTION_MODE>([
        intervention_mode_ordinal(&InterventionMode::Simulated),
        intervention_mode_ordinal(&InterventionMode::Forecast),
        intervention_mode_ordinal(&InterventionMode::Shadow),
        intervention_mode_ordinal(&InterventionMode::RecommendationOffer),
        intervention_mode_ordinal(&InterventionMode::StandingRelease),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_EXPOSURE_CLAIM_KIND>([
        exposure_claim_kind_ordinal(&ExposureClaimKind::DeterministicBound),
        exposure_claim_kind_ordinal(&ExposureClaimKind::CalibratedRiskLimit),
        exposure_claim_kind_ordinal(&ExposureClaimKind::BudgetEstimate),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_STANDING_BASIS>([
        standing_basis_ordinal(&StandingBasis::Identified {
            receipt: Digest([0; 32]),
        }),
        standing_basis_ordinal(&StandingBasis::StandingTrial {
            decision: Digest([0; 32]),
            arm: Digest([0; 32]),
        }),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_DIAGNOSTIC_STATUS>([
        diagnostic_status_ordinal(&DiagnosticStatus::Established),
        diagnostic_status_ordinal(&DiagnosticStatus::Refuted),
        diagnostic_status_ordinal(&DiagnosticStatus::Unresolved),
    ]);

    const AC_TELESCOPE: &AttributionConvention =
        &AttributionConvention::OrderedTelescoping { order: Vec::new() };
    assert_unique_dense_ordinals::<VARIANT_COUNT_ATTRIBUTION_CONVENTION>([
        attribution_convention_ordinal(AC_TELESCOPE),
        attribution_convention_ordinal(&AttributionConvention::Shapley {
            exact: true,
            approx_bound: None,
        }),
        attribution_convention_ordinal(&AttributionConvention::MainEffectsPlusInteraction),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_INTERACTION_TREATMENT>([
        interaction_treatment_ordinal(&InteractionTreatment::ExplicitResidual),
        interaction_treatment_ordinal(&InteractionTreatment::AssignedByConvention),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_REGRET_CHANNEL>([
        regret_channel_ordinal(&RegretChannel::Information),
        regret_channel_ordinal(&RegretChannel::ModelClass),
        regret_channel_ordinal(&RegretChannel::OptimizationBudget),
        regret_channel_ordinal(&RegretChannel::Execution),
        regret_channel_ordinal(&RegretChannel::OtherActors),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_CLAIM_TYPE>([
        claim_type_ordinal(&ClaimType::KnownAnswer),
        claim_type_ordinal(&ClaimType::Parity),
        claim_type_ordinal(&ClaimType::ValidatedScoped(PublicLeg::Holdout)),
        claim_type_ordinal(&ClaimType::Reconciliation {
            partner: PartnerId(1),
        }),
        claim_type_ordinal(&ClaimType::Performance),
    ]);

    assert_unique_dense_ordinals::<VARIANT_COUNT_PUBLIC_LEG>([
        public_leg_ordinal(&PublicLeg::Holdout),
        public_leg_ordinal(&PublicLeg::Prospective),
    ]);
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_shape_tag_ordinals_match_plan_spec() {
        assert_eq!(value_tag_ordinal(&ValueTag::Exact), 0);
        assert_eq!(value_tag_ordinal(&ValueTag::Interval), 1);
        assert_eq!(value_tag_ordinal(&ValueTag::Quantiles), 2);
        assert_eq!(value_tag_ordinal(&ValueTag::Distribution), 3);
        assert_eq!(value_tag_ordinal(&ValueTag::Ensemble), 4);
        assert_eq!(value_tag_ordinal(&ValueTag::Category), 5);
        assert_eq!(value_tag_ordinal(&ValueTag::Projected), 6);
        assert_eq!(value_tag_ordinal(&ValueTag::StateOnly), 7);
        assert_eq!(value_tag_ordinal(&ValueTag::Refused), 8);

        assert_eq!(knowledge_tag_ordinal(&KnowledgeTag::Identified), 0);
        assert_eq!(knowledge_tag_ordinal(&KnowledgeTag::Bounded), 1);
        assert_eq!(knowledge_tag_ordinal(&KnowledgeTag::PriorAssisted), 2);
        assert_eq!(knowledge_tag_ordinal(&KnowledgeTag::Unidentified), 3);
        assert_eq!(knowledge_tag_ordinal(&KnowledgeTag::Unresolved), 4);
        assert_eq!(knowledge_tag_ordinal(&KnowledgeTag::ScenarioAxis), 5);

        assert_eq!(interval_tag_ordinal(&IntervalTag::CertifiedEnclosure), 0);
        assert_eq!(interval_tag_ordinal(&IntervalTag::FeasibleSet), 1);
        assert_eq!(interval_tag_ordinal(&IntervalTag::Credible), 2);
        assert_eq!(interval_tag_ordinal(&IntervalTag::Predictive), 3);
        assert_eq!(interval_tag_ordinal(&IntervalTag::Conformal), 4);

        assert_eq!(region_tag_ordinal(&RegionTag::Sensitivity), 0);
        assert_eq!(region_tag_ordinal(&RegionTag::Confidence), 1);
        assert_eq!(region_tag_ordinal(&RegionTag::Probabilistic), 2);

        assert_eq!(guarantee_kind_ordinal(&GuaranteeKind::ExactIdentity), 0);
        assert_eq!(
            guarantee_kind_ordinal(&GuaranteeKind::DeterministicEnclosure),
            1
        );
        assert_eq!(
            guarantee_kind_ordinal(&GuaranteeKind::StatisticalCoverage),
            2
        );
        assert_eq!(
            guarantee_kind_ordinal(&GuaranteeKind::EmpiricalValidation),
            3
        );
        assert_eq!(guarantee_kind_ordinal(&GuaranteeKind::ModelConditional), 4);
        assert_eq!(guarantee_kind_ordinal(&GuaranteeKind::PolicyBound), 5);

        assert_eq!(claim_type_ordinal(&ClaimType::KnownAnswer), 0);
        assert_eq!(claim_type_ordinal(&ClaimType::Parity), 1);
        assert_eq!(
            claim_type_ordinal(&ClaimType::ValidatedScoped(PublicLeg::Holdout)),
            2
        );
        assert_eq!(
            claim_type_ordinal(&ClaimType::Reconciliation {
                partner: PartnerId(7)
            }),
            3
        );
        assert_eq!(claim_type_ordinal(&ClaimType::Performance), 4);
        assert_eq!(public_leg_ordinal(&PublicLeg::Holdout), 0);
        assert_eq!(public_leg_ordinal(&PublicLeg::Prospective), 1);
    }

    #[test]
    fn claim_value_slot_presence_rules_hold() {
        // Exact(0) sets SLOT_POINT and differs in presence_mask from StateOnly / Category / Refused.
        let exact_zero = project_claim_value(&ClaimValue::Exact(0_i64));
        assert_eq!(exact_zero.value_tag, ValueTag::Exact);
        assert_eq!(exact_zero.presence_mask, SLOT_POINT);
        assert_eq!(exact_zero.point, Some(0));
        assert_eq!(exact_zero.interval_ends, None);
        assert_eq!(exact_zero.refusal_code, None);

        let projected = project_claim_value(&ClaimValue::Projected {
            value: 42_i64,
            policy: ProjectionRuleRef(1),
            basis: ClaimId(2),
        });
        assert_eq!(projected.value_tag, ValueTag::Projected);
        assert_eq!(projected.presence_mask, SLOT_POINT);
        assert_eq!(projected.point, Some(42));
        assert_ne!(
            value_tag_ordinal(&projected.value_tag),
            value_tag_ordinal(&exact_zero.value_tag)
        );

        let interval = project_claim_value(&ClaimValue::Interval {
            ends: Bounds { lo: 10_i64, hi: 20 },
            kind: IntervalKind::FeasibleSet {
                region: RegionSemantics::Sensitivity(sample_sensitivity_domain()),
            },
        });
        assert_eq!(interval.value_tag, ValueTag::Interval);
        assert_eq!(interval.interval_tag, Some(IntervalTag::FeasibleSet));
        assert_eq!(interval.region_tag, Some(RegionTag::Sensitivity));
        assert_eq!(interval.presence_mask, SLOT_INTERVAL_ENDS);
        assert_eq!(interval.point, None);
        assert_eq!(interval.interval_ends, Some((10, 20)));

        let quantiles = project_claim_value(&ClaimValue::Quantiles(vec![
            (CoverageLevel(100), 5_i64),
            (CoverageLevel(500), 15),
            (CoverageLevel(900), 25),
        ]));
        assert_eq!(quantiles.value_tag, ValueTag::Quantiles);
        assert_eq!(quantiles.presence_mask, SLOT_QUANTILES);
        assert_eq!(quantiles.point, None);
        assert_eq!(quantiles.quantile_count, Some(3));

        let category = project_claim_value(&ClaimValue::<i64>::Category(CategoryRef(3)));
        assert_eq!(category.value_tag, ValueTag::Category);
        assert_eq!(category.presence_mask, 0);
        assert_eq!(category.point, None);

        let state_only = project_claim_value(&ClaimValue::<i64>::StateOnly);
        assert_eq!(state_only.value_tag, ValueTag::StateOnly);
        assert_eq!(state_only.presence_mask, 0);
        assert_ne!(state_only.presence_mask, exact_zero.presence_mask);

        let refused = project_claim_value(&ClaimValue::<i64>::Refused(Refusal {
            code: PROJECTION_VERSION_MISMATCH_REFUSAL,
        }));
        assert_eq!(refused.value_tag, ValueTag::Refused);
        assert_eq!(refused.presence_mask, SLOT_REFUSAL_CODE);
        assert_eq!(refused.point, None);
        assert_eq!(refused.refusal_code, Some(RefusalCode(620)));
    }
}
