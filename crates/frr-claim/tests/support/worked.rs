//! Pure builders and request evaluators for the four §8.4 worked Claim
//! fixtures: County GTM, Segment density class, Siding usable length, and
//! Sealed-world kernel KPI (BD-0019.5; plan §8.4, §8.5 `GATE-EPI-3`).
//!
//! Test support, not library code: only `frr-claim`'s own tests build these
//! Claims. A later battery (`BD-0023` PO-EPI-10) can include this file the
//! same way `worked_claims.rs` does. Zero I/O and zero ambient time.

use std::collections::BTreeSet;

use frr_core::digest::{Blake3, ContentHash};
use frr_core::ids::{AnchorRef, ClaimId, EvidenceCutId, Mode, ScenarioEpochId, UnitRef, WorldId};
use frr_core::lane::{LicenceLane, Taint};
use frr_core::quantity::Rational;
use frr_core::refusal::Refusal;
use frr_core::time::witness::RecordStamp;
use frr_core::time::{Bound, Bounds, SimCursor, SourceArtifactRef, Tick, UtcMillis};
use serde::{Deserialize, Serialize};

use frr_claim::claim::{
    Claim, ClaimRefusal, DeriveRequest, ROW_UNIDENTIFIED_CODE, ROW_UNSUPPORTED_SHARED_TRACK_CODE,
    SourceLeafRequest, registered_refusal_by_code,
};
use frr_claim::clock::{ClockStamp, TickWindow, TimeBound, ValidWindow, Validity};
use frr_claim::cut::{AsOf, CutInputManifest, InformationCut, resolve};
use frr_claim::guard::{ClaimGuardMeta, FixtureEvidence};
use frr_claim::proj::{FixedShape, encode as proj_encode};
use frr_claim::provenance::{GuardReceiptSet, ProducerAccessProof, Provenance};
use frr_claim::reduce::{Contribution, DisjointnessWitness, Quantity, reduce_extensive};
use frr_claim::scope::{
    About, AccessScopeRef, Additivity, AggregateRef, AssetVersionRef, AttestationRef, Availability,
    BoundWitnessRef, CalibrationStatus, CategoryRef, EstimandRef, EvidenceClass, EvidenceColour,
    GaugeEnvelope, IdentificationFailureRef, IdentificationRef, MeasureRef, MethodCardId,
    NetSpanVersionRef, PeriodRef, Plane, PopulationRef, QualificationRef, QualificationStateRef,
    ReadSetRef, Reality, RealizationSpaceRef, RecipeRef, RedactionRef, RoleBinding,
    ScenarioSpecRef, ScopeKey, SpatialSupport, SubjectRef, Support, ValidityDomainRef,
    VerificationRef, VintageRef, WitnessRef,
};
use frr_claim::value::{
    ClaimValue, DomainRule, IntervalKind, KnowledgeState, RegionSemantics, SensitivityDomain,
};

/// §39.10 capture record embedded inside each worked Claim fixture file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureRecord {
    pub author: String,
    pub captured_date: String,
    pub construction_method: String,
    pub plan_anchor: String,
    pub hand_computed_expected: String,
    pub illustrative_synthetic: bool,
}

/// Narrower eligible request recorded in each fixture for `GATE-EPI-3` (BD-0168).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NarrowerRequestSpec {
    pub request_id: String,
    pub description: String,
    pub requested_lane: LicenceLane,
    pub expected_eligible: bool,
}

/// Refused stronger request recorded in each fixture for `GATE-EPI-3` (BD-0168).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StrongerRequestSpec {
    pub request_id: String,
    pub description: String,
    pub requested_lane: LicenceLane,
    pub expected_refusal_code: u16,
}

/// Fixture 1 (`county_gtm.json`) schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountyGtmFixture {
    pub schema_version: u32,
    pub fixture_id: String,
    pub capture_record: CaptureRecord,
    pub inputs: CountyGtmInputs,
    pub expected: CountyGtmExpected,
    pub narrower_eligible_request: NarrowerRequestSpec,
    pub stronger_refused_request: StrongerRequestSpec,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountyGtmInputs {
    pub county_fips: String,
    pub scc_code: String,
    pub species: String,
    pub inventory_year: u32,
    pub activity_pattern_vintage: u32,
    pub nei_emissions_short_tons: i64,
    pub fuel_factor_gal_per_short_ton: i64,
    pub derived_fuel_gallons: i64,
    pub fuel_intensity_gal_per_million_gtm: i64,
    pub estimated_million_gtm: i64,
    pub accident_point_audit_present: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountyGtmExpected {
    pub leaf_class: String,
    pub fuel_class: String,
    pub gtm_class: String,
    pub gtm_colour: String,
    pub knowledge: String,
    pub value_tag: String,
    pub additivity: String,
    pub plane: String,
    pub reality: String,
    pub operator_share_refusal_code: u16,
}

/// Constructed outputs for Fixture 1 (County GTM).
#[derive(Debug, Clone)]
pub struct CountyGtmBundle {
    pub nei_leaf: Claim<i64>,
    pub derived_fuel: Claim<i64>,
    pub county_gtm: Claim<i64>,
    pub county_gtm_envelope: GaugeEnvelope,
    pub operator_shares_refused: Claim<i64>,
    pub operator_shares_shape: FixedShape,
    pub inventory_year: u32,
    pub activity_pattern_vintage: u32,
}

/// Fixture 2 (`segment_density.json`) schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SegmentDensityFixture {
    pub schema_version: u32,
    pub fixture_id: String,
    pub capture_record: CaptureRecord,
    pub inputs: SegmentDensityInputs,
    pub expected: SegmentDensityExpected,
    pub narrower_eligible_request: NarrowerRequestSpec,
    pub stronger_refused_request: StrongerRequestSpec,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SegmentDensityInputs {
    pub segment_id: String,
    pub target_year: u32,
    pub convention: String,
    pub bin_edge_mgt: i64,
    pub ensemble_draws_mgt: Vec<i64>,
    pub candidate_classes: Vec<String>,
    pub modal_class: String,
    pub schedule_720_constraint_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SegmentDensityExpected {
    pub class: String,
    pub colour: String,
    pub knowledge: String,
    pub value_tag: String,
    pub additivity: String,
    pub plane: String,
    pub reality: String,
    pub candidate_class_count: usize,
}

/// Constructed outputs for Fixture 2 (Segment density class).
#[derive(Debug, Clone)]
pub struct SegmentDensityBundle {
    pub density_claim: Claim<i64>,
    pub envelope: GaugeEnvelope,
    pub candidate_classes: Vec<CategoryRef>,
    pub cut_id: EvidenceCutId,
}

/// Fixture 3 (`siding_length.json`) schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SidingLengthFixture {
    pub schema_version: u32,
    pub fixture_id: String,
    pub capture_record: CaptureRecord,
    pub inputs: SidingLengthInputs,
    pub expected: SidingLengthExpected,
    pub narrower_eligible_request: NarrowerRequestSpec,
    pub stronger_refused_request: StrongerRequestSpec,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SidingLengthInputs {
    pub siding_id: String,
    pub mapped_geometry_mm: i64,
    pub form71_crossing_obs_mm: i64,
    pub independent_obs_mm: i64,
    pub schedule_700_system_total_track_miles: i64,
    pub class_ii_lower_mm: i64,
    pub class_ii_upper_mm: i64,
    pub sampled_length_mm: i64,
    pub realization_seed: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SidingLengthExpected {
    pub class_ii_knowledge: String,
    pub class_iii_knowledge: String,
    pub sampled_class: String,
    pub sampled_colour: String,
    pub additivity: String,
    pub plane: String,
    pub reality: String,
    pub schedule_700_pool_refusal_code: u16,
}

/// Constructed outputs for Fixture 3 (Siding usable length).
#[derive(Debug, Clone)]
pub struct SidingLengthBundle {
    pub class_ii_claim: Claim<i64>,
    pub class_iii_claim: Claim<i64>,
    pub sampled_claim: Claim<i64>,
    pub realization_key: RealizationSpaceRef,
    pub envelope: GaugeEnvelope,
    pub mapped_contribution: Contribution,
    pub schedule_700_contribution: Contribution,
}

/// Fixture 4 (`kernel_kpi.json`) schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KernelKpiFixture {
    pub schema_version: u32,
    pub fixture_id: String,
    pub capture_record: CaptureRecord,
    pub inputs: KernelKpiInputs,
    pub expected: KernelKpiExpected,
    pub narrower_eligible_request: NarrowerRequestSpec,
    pub stronger_refused_request: StrongerRequestSpec,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KernelKpiInputs {
    pub world_id: u64,
    pub episode_start_ms: i64,
    pub episode_end_ms: i64,
    pub eligible_connections_denominator: i64,
    pub completed_on_time_connections: i64,
    pub actor_report_lag_ms: i64,
    pub actor_reported_connections: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KernelKpiExpected {
    pub class: String,
    pub colour: String,
    pub knowledge: String,
    pub value_tag: String,
    pub additivity: String,
    pub plane: String,
    pub reality: String,
    pub actor_plane: String,
}

/// Constructed outputs for Fixture 4 (Sealed-world kernel KPI).
#[derive(Debug, Clone)]
pub struct KernelKpiBundle {
    pub truth_kpi: Claim<i64>,
    pub truth_envelope: GaugeEnvelope,
    pub actor_report: Claim<i64>,
    pub actor_lag_ms: i64,
}

fn tag_hash(label: &str) -> ContentHash {
    Blake3::hash(label.as_bytes())
}

fn setup_open_cut(
    ev: &mut FixtureEvidence,
    label: &str,
    anchor_ts: UtcMillis,
    sim: Option<SimCursor>,
    eligible_sources: BTreeSet<ContentHash>,
) -> Result<(AnchorRef, EvidenceCutId, ReadSetRef, ReadSetRef), ClaimRefusal> {
    let anchor = AnchorRef::from_digest(tag_hash(&format!("{label}:anchor")));
    let used_rs = ReadSetRef::new(tag_hash(&format!("{label}:used")), 1);
    let prod_rs = ReadSetRef::new(tag_hash(&format!("{label}:prod")), 1);
    ev.insert_anchor(anchor, anchor_ts);
    ev.insert_read_set(used_rs, eligible_sources.clone());
    ev.insert_read_set(prod_rs, eligible_sources.clone());
    ev.insert_producer_proof(ProducerAccessProof::bound(
        prod_rs,
        Taint::default(),
        tag_hash(&format!("{label}:attest")),
    ));
    ev.insert_cut_manifest(
        anchor,
        anchor_ts,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: anchor,
            eligible: used_rs,
            dependencies: vec![],
        },
    );
    let as_of = AsOf::new(anchor, anchor_ts, InformationCut::TwinRecord, sim);
    let (resolved, cut_id) = resolve(&as_of, LicenceLane::Open, None, ev)?;
    ev.insert_resolved_cut(cut_id, resolved, eligible_sources, anchor_ts);
    Ok((anchor, cut_id, used_rs, prod_rs))
}

fn sensitivity_interval(lo: i64, hi: i64, rule_label: &str) -> ClaimValue<i64> {
    let ends = Bounds::new(Bound::Closed(lo), Bound::Closed(hi)).expect("lo <= hi");
    let region = RegionSemantics::Sensitivity(SensitivityDomain::new(
        DomainRule::Registered {
            spec: ScenarioSpecRef::new(tag_hash(rule_label), 1),
        },
        MethodCardId::new(tag_hash(&format!("{rule_label}:card")), 1),
    ));
    ClaimValue::Interval {
        ends,
        kind: IntervalKind::FeasibleSet { region },
    }
}

/// Construct Fixture 1 (County GTM) through `Claim::source_leaf`,
/// `Claim::derive`, `cut::resolve`, and `FixtureEvidence` (BD-0019.5 tests 1–3).
pub fn build_county_gtm(
    spec: &CountyGtmFixture,
    record_stamp: RecordStamp,
    ev: &mut FixtureEvidence,
) -> Result<CountyGtmBundle, ClaimRefusal> {
    let nei_src_hash = tag_hash(&format!(
        "nei:{}:{}:{}:{}",
        spec.inputs.county_fips,
        spec.inputs.scc_code,
        spec.inputs.species,
        spec.inputs.inventory_year
    ));
    let nei_src = SourceArtifactRef::from_digest(nei_src_hash);
    let (anchor, cut_id, used_rs, prod_rs) = setup_open_cut(
        ev,
        "worked:county_gtm",
        record_stamp.first_known_at(),
        None,
        BTreeSet::from([nei_src_hash]),
    )?;
    ev.set_admitted_supports(true);

    let est_nei = EstimandRef::new(tag_hash("est:nei_county_scc_emissions"), 1);
    let est_fuel = EstimandRef::new(tag_hash("est:county_allocated_fuel_gal"), 1);
    let est_gtm = EstimandRef::new(tag_hash("est:county_class1_gtm"), 1);
    let est_shares = EstimandRef::new(tag_hash("est:county_operator_shares"), 1);
    ev.insert_estimand(est_nei, About::Record);
    ev.insert_estimand(est_fuel, About::Record);
    ev.insert_estimand(est_gtm, About::World);
    ev.insert_estimand(est_shares, About::World);

    let county_support = Support::new(
        SpatialSupport::Aggregate(AggregateRef::new(
            tag_hash(&format!("county:{}", spec.inputs.county_fips)),
            1,
        )),
        PeriodRef::new(tag_hash(&format!("year:{}", spec.inputs.inventory_year)), 1),
        PopulationRef::new(tag_hash("pop:class1_freight"), 1),
    );
    let valid_window = ValidWindow::new(
        TimeBound::Exact(UtcMillis::new(1_577_836_800_000)),
        TimeBound::Exact(UtcMillis::new(1_609_459_200_000)),
    )
    .expect("2020 window");
    let clocks = ClockStamp::new(
        Validity::Effective {
            window: valid_window,
            instrument: ClaimId::from_digest(tag_hash("nei:2020:release")),
        },
        record_stamp,
        None,
        None,
    );

    let prov_leaf = Provenance::new(
        vec![],
        vec![nei_src],
        None,
        cut_id,
        used_rs,
        prod_rs,
        vec![],
    );

    // NEI leaf & published-factor allocated fuel share the fuel-equivalent
    // inventory unit basis so `Claim::derive` preserves exact quantity basis.
    let u_gal = UnitRef::from_digest(tag_hash("unit:gallons_fuel_equiv"));
    let u_mgtm = UnitRef::from_digest(tag_hash("unit:million_gtm"));
    let m_fuel = MeasureRef::new(tag_hash("measure:fuel_gallons"), 1);
    let m_gtm = MeasureRef::new(tag_hash("measure:million_gtm"), 1);

    let nei_leaf = Claim::source_leaf(
        SourceLeafRequest {
            scope: ScopeKey::new(
                est_nei,
                county_support,
                VintageRef::new(
                    tag_hash(&format!("nei:inv:{}", spec.inputs.inventory_year)),
                    spec.inputs.inventory_year,
                ),
                RoleBinding::NotEvidenceForFitOrScore,
            ),
            plane: Plane::Truth,
            clocks,
            unit: u_gal,
            additivity: Additivity::Extensive { measure: m_fuel },
            class: EvidenceClass::Reported,
            colour: EvidenceColour::Verified {
                witness: VerificationRef::new(tag_hash("ver:nei_published_row"), 1),
            },
            knowledge: KnowledgeState::Identified(IdentificationRef::new(
                tag_hash("id:nei_row"),
                1,
            )),
            availability: Availability::Current,
            value: ClaimValue::Exact(
                spec.inputs.nei_emissions_short_tons * spec.inputs.fuel_factor_gal_per_short_ton,
            ),
            provenance: prov_leaf,
            declared_taint: Taint::default(),
            access: AccessScopeRef::new(tag_hash("access:public"), 1),
            authority: AttestationRef::new(tag_hash("auth:waybill"), 1),
            decision_facing: false,
            uncertainty: vec![],
            calibration: CalibrationStatus::Unearned,
            checks: vec![],
            validity_domain: ValidityDomainRef::new(tag_hash("vd:county_nei"), 1),
            guards: GuardReceiptSet::default(),
            refusal_codes: vec![],
            supersedes: None,
        },
        ev,
    )?;

    // Derived fuel Claim: records activity_pattern_vintage separately from inventory_year.
    let fuel_vintage = VintageRef::new(
        tag_hash(&format!(
            "nei:activity_vintage:{}:inv_year:{}",
            spec.inputs.activity_pattern_vintage, spec.inputs.inventory_year
        )),
        spec.inputs.activity_pattern_vintage,
    );
    let prov_fuel = Provenance::new(
        vec![nei_leaf.id()],
        vec![nei_src],
        Some(RecipeRef::new(tag_hash("recipe:nei_emissions_to_fuel"), 1)),
        cut_id,
        used_rs,
        prod_rs,
        vec![],
    );
    let derived_fuel = Claim::derive(
        DeriveRequest {
            scope: ScopeKey::new(
                est_fuel,
                county_support,
                fuel_vintage,
                RoleBinding::NotEvidenceForFitOrScore,
            ),
            plane: Plane::Truth,
            clocks,
            unit: u_gal,
            additivity: Additivity::Extensive { measure: m_fuel },
            knowledge: KnowledgeState::Identified(IdentificationRef::new(
                tag_hash("id:published_factor"),
                1,
            )),
            availability: Availability::Current,
            value: ClaimValue::Exact(spec.inputs.derived_fuel_gallons),
            provenance: prov_fuel,
            access: AccessScopeRef::new(tag_hash("access:public"), 1),
            authority: AttestationRef::new(tag_hash("auth:gauge"), 1),
            decision_facing: false,
            uncertainty: vec![],
            calibration: CalibrationStatus::Unearned,
            checks: vec![],
            validity_domain: ValidityDomainRef::new(tag_hash("vd:county_fuel"), 1),
            guards: GuardReceiptSet::default(),
            refusal_codes: vec![],
            supersedes: None,
            scope_qualification: None,
        },
        &[&nei_leaf],
        ev,
    )?;

    // County x year Class I GTM estimate: class Estimated, colour Estimated.
    // Even with an accident-point audit witness present, point support never
    // promotes county-level GTM colour to Validated (test 3).
    let gtm_lo = spec.inputs.estimated_million_gtm - 150;
    let gtm_hi = spec.inputs.estimated_million_gtm + 150;
    let mut gtm_witnesses = vec![WitnessRef::new(tag_hash("wit:fuel_intensity_scale"), 1)];
    if spec.inputs.accident_point_audit_present {
        gtm_witnesses.push(WitnessRef::new(
            tag_hash("wit:accident_point_audit_insufficient_for_county"),
            1,
        ));
    }
    let prov_gtm = Provenance::new(
        vec![derived_fuel.id()],
        vec![nei_src],
        Some(RecipeRef::new(tag_hash("recipe:fuel_to_county_gtm"), 1)),
        cut_id,
        used_rs,
        prod_rs,
        gtm_witnesses,
    );
    let county_gtm = Claim::source_leaf(
        SourceLeafRequest {
            scope: ScopeKey::new(
                est_gtm,
                county_support,
                fuel_vintage,
                RoleBinding::NotEvidenceForFitOrScore,
            ),
            plane: Plane::Truth,
            clocks,
            unit: u_mgtm,
            additivity: Additivity::Extensive { measure: m_gtm },
            class: EvidenceClass::Estimated,
            colour: EvidenceColour::Estimated,
            knowledge: KnowledgeState::Bounded(BoundWitnessRef::new(
                tag_hash("bw:fuel_intensity_transfer"),
                1,
            )),
            availability: Availability::Current,
            value: sensitivity_interval(gtm_lo, gtm_hi, "sens:county_gtm_transfer"),
            provenance: prov_gtm,
            declared_taint: Taint::default(),
            access: AccessScopeRef::new(tag_hash("access:public"), 1),
            authority: AttestationRef::new(tag_hash("auth:gauge"), 1),
            decision_facing: false,
            uncertainty: vec![],
            calibration: CalibrationStatus::Unearned,
            checks: vec![],
            validity_domain: ValidityDomainRef::new(tag_hash("vd:county_gtm"), 1),
            guards: GuardReceiptSet::default(),
            refusal_codes: vec![],
            supersedes: None,
        },
        ev,
    )?;

    // Stronger request: operator shares from NEI county fuel -> Refused RC-202 (NL-12).
    let refusal_202 = *registered_refusal_by_code(
        ROW_UNSUPPORTED_SHARED_TRACK_CODE,
        "NL-12: NEI county fuel never becomes operator shares without independent support",
        "frr-claim::worked::county_gtm::nl12",
    );
    let prov_shares = Provenance::new(
        vec![county_gtm.id()],
        vec![nei_src],
        Some(RecipeRef::new(
            tag_hash("recipe:operator_shares_refused"),
            1,
        )),
        cut_id,
        used_rs,
        prod_rs,
        vec![],
    );
    let operator_shares_refused = Claim::derive(
        DeriveRequest {
            scope: ScopeKey::new(
                est_shares,
                county_support,
                fuel_vintage,
                RoleBinding::NotEvidenceForFitOrScore,
            ),
            plane: Plane::Truth,
            clocks,
            unit: u_mgtm,
            additivity: Additivity::Extensive { measure: m_gtm },
            knowledge: KnowledgeState::Unidentified(IdentificationFailureRef::new(
                tag_hash("unid:nl12_shared_track"),
                1,
            )),
            availability: Availability::Current,
            value: ClaimValue::Refused(refusal_202),
            provenance: prov_shares,
            access: AccessScopeRef::new(tag_hash("access:public"), 1),
            authority: AttestationRef::new(tag_hash("auth:gauge"), 1),
            decision_facing: false,
            uncertainty: vec![],
            calibration: CalibrationStatus::Unearned,
            checks: vec![],
            validity_domain: ValidityDomainRef::new(tag_hash("vd:county_gtm"), 1),
            guards: GuardReceiptSet::default(),
            refusal_codes: vec![],
            supersedes: None,
            scope_qualification: None,
        },
        &[&county_gtm],
        ev,
    )?;
    let operator_shares_shape = proj_encode(&operator_shares_refused);
    let county_gtm_envelope =
        GaugeEnvelope::new(Mode::Replay, anchor, None, vec![county_gtm.id()], None);

    Ok(CountyGtmBundle {
        nei_leaf,
        derived_fuel,
        county_gtm,
        county_gtm_envelope,
        operator_shares_refused,
        operator_shares_shape,
        inventory_year: spec.inputs.inventory_year,
        activity_pattern_vintage: spec.inputs.activity_pattern_vintage,
    })
}

/// Evaluate whether an offered validation audit can promote County GTM from
/// `EvidenceColour::Estimated` to `EvidenceColour::Validated`.
///
/// An accident-point audit (`SpatialSupport::Point(_)`) can check a point or
/// convention, but its support does NOT cover the county aggregate integral
/// (`SpatialSupport::Aggregate(_)`), so it NEVER promotes county-level colour
/// from `Estimated` to `Validated` — even when a receipt is offered (BD-0019.5
/// test 3). Promotion requires BOTH matching county-aggregate spatial support
/// AND an explicit independent scale-and-integral qualification receipt.
pub fn apply_county_gtm_validation_audit(
    gtm: &Claim<i64>,
    audit_support: SpatialSupport,
    independent_scale_and_integral_receipt: Option<QualificationRef>,
) -> EvidenceColour {
    match (
        gtm.colour(),
        gtm.scope().support().space(),
        audit_support,
        independent_scale_and_integral_receipt,
    ) {
        (
            EvidenceColour::Estimated,
            SpatialSupport::Aggregate(target_county),
            SpatialSupport::Aggregate(audited_county),
            Some(receipt),
        ) if *target_county == audited_county => EvidenceColour::Validated { receipt },
        _ => gtm.colour(),
    }
}

/// Construct Fixture 2 (Segment density class) through `Claim::source_leaf`,
/// `cut::resolve`, and `FixtureEvidence` (BD-0019.5 tests 4–5).
pub fn build_segment_density(
    spec: &SegmentDensityFixture,
    record_stamp: RecordStamp,
    ev: &mut FixtureEvidence,
) -> Result<SegmentDensityBundle, ClaimRefusal> {
    let r1_src_hash = tag_hash("r1:schedule720:histogram");
    let r1_src = SourceArtifactRef::from_digest(r1_src_hash);
    let (anchor, cut_id, used_rs, prod_rs) = setup_open_cut(
        ev,
        "worked:segment_density",
        record_stamp.first_known_at(),
        None,
        BTreeSet::from([r1_src_hash]),
    )?;

    let est = EstimandRef::new(tag_hash("est:segment_density_class"), 1);
    ev.insert_estimand(est, About::World);

    let seg_support = Support::new(
        SpatialSupport::Point(SubjectRef::Network(NetSpanVersionRef::new(
            tag_hash(&spec.inputs.segment_id),
            1,
        ))),
        PeriodRef::new(tag_hash(&format!("year:{}", spec.inputs.target_year)), 1),
        PopulationRef::new(tag_hash(&spec.inputs.convention), 1),
    );
    let clocks = ClockStamp::new(Validity::Unknown, record_stamp, None, None);

    let crosses_bin_edge = spec
        .inputs
        .ensemble_draws_mgt
        .iter()
        .any(|&d| d < spec.inputs.bin_edge_mgt)
        && spec
            .inputs
            .ensemble_draws_mgt
            .iter()
            .any(|&d| d >= spec.inputs.bin_edge_mgt);

    let candidate_classes: Vec<CategoryRef> = spec
        .inputs
        .candidate_classes
        .iter()
        .map(|label| CategoryRef::new(tag_hash(&format!("density_bin:{label}")), 1))
        .collect();

    let knowledge = if crosses_bin_edge {
        #[cfg(not(feature = "mut-wc-modal-class-identified"))]
        {
            KnowledgeState::Bounded(BoundWitnessRef::new(tag_hash("bw:bin_edge_crossing"), 1))
        }
        #[cfg(feature = "mut-wc-modal-class-identified")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-wc-modal-class-identified (emitting modal density class '{}' as Identified across bin edge)",
                spec.inputs.modal_class
            );
            KnowledgeState::Identified(IdentificationRef::new(
                tag_hash(&format!("id:modal:{}", spec.inputs.modal_class)),
                1,
            ))
        }
    } else {
        KnowledgeState::Identified(IdentificationRef::new(
            tag_hash(&format!("id:persistent:{}", spec.inputs.modal_class)),
            1,
        ))
    };

    let cat_code = if crosses_bin_edge {
        CategoryRef::new(
            tag_hash(&format!(
                "density_bounded_set:{}",
                spec.inputs.candidate_classes.join("|")
            )),
            1,
        )
    } else {
        CategoryRef::new(
            tag_hash(&format!("density_bin:{}", spec.inputs.modal_class)),
            1,
        )
    };

    let prov = Provenance::new(
        vec![],
        vec![r1_src],
        Some(RecipeRef::new(
            tag_hash("recipe:segment_density_binning"),
            1,
        )),
        cut_id,
        used_rs,
        prod_rs,
        vec![WitnessRef::new(tag_hash("wit:r1_sched720_constraint"), 1)],
    );

    let density_claim = Claim::source_leaf(
        SourceLeafRequest {
            scope: ScopeKey::new(
                est,
                seg_support,
                VintageRef::new(tag_hash("vintage:seg_density_v1"), 1),
                RoleBinding::NotEvidenceForFitOrScore,
            ),
            plane: Plane::Truth,
            clocks,
            unit: UnitRef::from_digest(tag_hash("unit:density_class_bin")),
            additivity: Additivity::Categorical,
            class: EvidenceClass::Estimated,
            colour: EvidenceColour::Estimated,
            knowledge,
            availability: Availability::Current,
            value: ClaimValue::Category(cat_code),
            provenance: prov,
            declared_taint: Taint::default(),
            access: AccessScopeRef::new(tag_hash("access:public"), 1),
            authority: AttestationRef::new(tag_hash("auth:gauge"), 1),
            decision_facing: false,
            uncertainty: vec![],
            calibration: CalibrationStatus::Unearned,
            checks: vec![],
            validity_domain: ValidityDomainRef::new(tag_hash("vd:segment_density"), 1),
            guards: GuardReceiptSet::default(),
            refusal_codes: vec![],
            supersedes: None,
        },
        ev,
    )?;

    ev.insert_claim(
        density_claim.to_canonical(),
        ClaimGuardMeta {
            scope: *density_claim.scope(),
            unit: density_claim.unit(),
            lane: LicenceLane::Open,
            availability: Availability::Current,
            decision_facing: false,
            uu_term_count: 1,
            within_applicability_domain: true,
            od05_public_operator_split: false,
            freshness_window: None,
            redaction: RedactionRef::new(tag_hash("redact:public"), 1),
            qualification_state: QualificationStateRef::new(tag_hash("qual:unearned"), 1),
            expected_unit: None,
        },
    );

    let envelope = GaugeEnvelope::new(Mode::Replay, anchor, None, vec![density_claim.id()], None);
    Ok(SegmentDensityBundle {
        density_claim,
        envelope,
        candidate_classes,
        cut_id,
    })
}

/// Evaluate an OD-05 public-lane request on segment density: class alone is
/// eligible; an operator split on `LicenceLane::Open` refuses `RC-202`
/// (BD-0019.5 tests 5 & 10).
pub fn evaluate_segment_density_request(
    lane: LicenceLane,
    requests_operator_split: bool,
) -> Result<(), Box<Refusal>> {
    if requests_operator_split && lane == LicenceLane::Open {
        return Err(registered_refusal_by_code(
            ROW_UNSUPPORTED_SHARED_TRACK_CODE,
            "OD-05: public segment density defaults to density class only with no operator split",
            "frr-claim::worked::segment_density::od05",
        ));
    }
    Ok(())
}

/// Construct Fixture 3 (Siding usable length) with Class II (`Bounded`),
/// Class III (`ScenarioAxis`), sampled mm (`Synthetic` + realization key), and
/// separate-basis Schedule 700 contribution (BD-0019.5 tests 6–7).
pub fn build_siding_length(
    spec: &SidingLengthFixture,
    record_stamp: RecordStamp,
    ev: &mut FixtureEvidence,
) -> Result<SidingLengthBundle, ClaimRefusal> {
    let map_src = tag_hash("src:mapped_geometry");
    let f71_src = tag_hash("src:form71_crossing_obs");
    let ind_src = tag_hash("src:independent_length_obs");
    let s700_src = tag_hash("src:r1_schedule700_system_total");
    let (anchor, cut_id, used_rs, prod_rs) = setup_open_cut(
        ev,
        "worked:siding_length",
        record_stamp.first_known_at(),
        None,
        BTreeSet::from([map_src, f71_src, ind_src, s700_src]),
    )?;

    let est_c2 = EstimandRef::new(tag_hash("est:siding_usable_length_class_ii"), 1);
    let est_c3 = EstimandRef::new(tag_hash("est:siding_usable_length_class_iii"), 1);
    let est_sample = EstimandRef::new(tag_hash("est:siding_usable_length_sample"), 1);
    ev.insert_estimand(est_c2, About::World);
    ev.insert_estimand(est_c3, About::World);
    ev.insert_estimand(est_sample, About::World);

    let siding_support = Support::new(
        SpatialSupport::Point(SubjectRef::Asset(AssetVersionRef::new(
            tag_hash(&spec.inputs.siding_id),
            1,
        ))),
        PeriodRef::new(tag_hash("period:2025"), 1),
        PopulationRef::new(tag_hash("pop:siding_usable_length"), 1),
    );
    let clocks = ClockStamp::new(Validity::Unknown, record_stamp, None, None);
    let u_mm = UnitRef::from_digest(tag_hash("unit:mm"));
    let m_siding_mm = MeasureRef::new(tag_hash("measure:siding_usable_length_mm"), 1);

    let prov_obs = Provenance::new(
        vec![],
        vec![
            SourceArtifactRef::from_digest(map_src),
            SourceArtifactRef::from_digest(f71_src),
            SourceArtifactRef::from_digest(ind_src),
        ],
        Some(RecipeRef::new(tag_hash("recipe:siding_latent"), 1)),
        cut_id,
        used_rs,
        prod_rs,
        vec![],
    );

    let class_ii_claim = Claim::source_leaf(
        SourceLeafRequest {
            scope: ScopeKey::new(
                est_c2,
                siding_support,
                VintageRef::new(tag_hash("vintage:siding_class_ii"), 1),
                RoleBinding::NotEvidenceForFitOrScore,
            ),
            plane: Plane::Truth,
            clocks,
            unit: u_mm,
            additivity: Additivity::Extensive {
                measure: m_siding_mm,
            },
            class: EvidenceClass::Estimated,
            colour: EvidenceColour::Estimated,
            knowledge: KnowledgeState::Bounded(BoundWitnessRef::new(
                tag_hash("bw:siding_class_ii"),
                1,
            )),
            availability: Availability::Current,
            value: sensitivity_interval(
                spec.inputs.class_ii_lower_mm,
                spec.inputs.class_ii_upper_mm,
                "sens:siding_class_ii",
            ),
            provenance: prov_obs.clone(),
            declared_taint: Taint::default(),
            access: AccessScopeRef::new(tag_hash("access:public"), 1),
            authority: AttestationRef::new(tag_hash("auth:gauge"), 1),
            decision_facing: false,
            uncertainty: vec![],
            calibration: CalibrationStatus::Unearned,
            checks: vec![],
            validity_domain: ValidityDomainRef::new(tag_hash("vd:siding"), 1),
            guards: GuardReceiptSet::default(),
            refusal_codes: vec![],
            supersedes: None,
        },
        ev,
    )?;

    let class_iii_claim = Claim::source_leaf(
        SourceLeafRequest {
            scope: ScopeKey::new(
                est_c3,
                siding_support,
                VintageRef::new(tag_hash("vintage:siding_class_iii"), 1),
                RoleBinding::NotEvidenceForFitOrScore,
            ),
            plane: Plane::Truth,
            clocks,
            unit: u_mm,
            additivity: Additivity::Extensive {
                measure: m_siding_mm,
            },
            class: EvidenceClass::Estimated,
            colour: EvidenceColour::Estimated,
            knowledge: KnowledgeState::ScenarioAxis(ScenarioSpecRef::new(
                tag_hash("scenario:siding_class_iii"),
                1,
            )),
            availability: Availability::Current,
            value: ClaimValue::StateOnly,
            provenance: prov_obs.clone(),
            declared_taint: Taint::default(),
            access: AccessScopeRef::new(tag_hash("access:public"), 1),
            authority: AttestationRef::new(tag_hash("auth:gauge"), 1),
            decision_facing: false,
            uncertainty: vec![],
            calibration: CalibrationStatus::Unearned,
            checks: vec![],
            validity_domain: ValidityDomainRef::new(tag_hash("vd:siding"), 1),
            guards: GuardReceiptSet::default(),
            refusal_codes: vec![],
            supersedes: None,
        },
        ev,
    )?;

    let realization_key = RealizationSpaceRef::new(
        tag_hash(&format!(
            "realization:seed:{}",
            spec.inputs.realization_seed
        )),
        u32::from(spec.inputs.realization_seed),
    );
    #[cfg(not(feature = "mut-wc-sample-as-measured"))]
    let (sampled_class, sampled_colour) = (EvidenceClass::Synthetic, EvidenceColour::Unrated);
    #[cfg(feature = "mut-wc-sample-as-measured")]
    let (sampled_class, sampled_colour) = {
        eprintln!(
            "MUTANT_ACTIVATED: mut-wc-sample-as-measured (promoting sampled siding length {} mm from Synthetic to Measured)",
            spec.inputs.sampled_length_mm
        );
        (EvidenceClass::Measured, EvidenceColour::Estimated)
    };

    let sampled_claim = Claim::source_leaf(
        SourceLeafRequest {
            scope: ScopeKey::new(
                est_sample,
                siding_support,
                VintageRef::new(tag_hash("vintage:siding_sample"), 1),
                RoleBinding::NotEvidenceForFitOrScore,
            ),
            plane: Plane::Truth,
            clocks,
            unit: u_mm,
            additivity: Additivity::Extensive {
                measure: m_siding_mm,
            },
            class: sampled_class,
            colour: sampled_colour,
            knowledge: KnowledgeState::ScenarioAxis(ScenarioSpecRef::new(
                tag_hash("scenario:siding_sample"),
                1,
            )),
            availability: Availability::Current,
            value: ClaimValue::Ensemble {
                index: realization_key,
                artifact: tag_hash(&format!("sample_mm:{}", spec.inputs.sampled_length_mm)),
            },
            provenance: prov_obs,
            declared_taint: Taint::default(),
            access: AccessScopeRef::new(tag_hash("access:public"), 1),
            authority: AttestationRef::new(tag_hash("auth:gauge"), 1),
            decision_facing: false,
            uncertainty: vec![],
            calibration: CalibrationStatus::Unearned,
            checks: vec![],
            validity_domain: ValidityDomainRef::new(tag_hash("vd:siding_sample"), 1),
            guards: GuardReceiptSet::default(),
            refusal_codes: vec![],
            supersedes: None,
        },
        ev,
    )?;

    let mapped_contribution = Contribution {
        claim: class_ii_claim.id(),
        value: Quantity::new(
            Rational::from_integer(i128::from(spec.inputs.mapped_geometry_mm)),
            u_mm,
            m_siding_mm,
        ),
        support: siding_support,
        counted_key: None,
        component: None,
    };
    let schedule_700_contribution = Contribution {
        claim: ClaimId::from_digest(tag_hash("claim:r1_schedule700_system_total")),
        value: Quantity::new(
            Rational::from_integer(i128::from(
                spec.inputs.schedule_700_system_total_track_miles,
            )),
            UnitRef::from_digest(tag_hash("unit:r1_schedule700_track_miles")),
            MeasureRef::new(tag_hash("measure:r1_schedule700_system_miles"), 1),
        ),
        support: Support::new(
            SpatialSupport::Aggregate(AggregateRef::new(tag_hash("carrier:system_total"), 1)),
            PeriodRef::new(tag_hash("period:2025"), 1),
            PopulationRef::new(tag_hash("pop:r1_schedule700"), 1),
        ),
        counted_key: None,
        component: None,
    };

    let envelope = GaugeEnvelope::new(Mode::Replay, anchor, None, vec![class_ii_claim.id()], None);
    Ok(SidingLengthBundle {
        class_ii_claim,
        class_iii_claim,
        sampled_claim,
        realization_key,
        envelope,
        mapped_contribution,
        schedule_700_contribution,
    })
}

/// Evaluate offering a siding Claim as a real operating clearance: a
/// `Synthetic` sampled length is ALWAYS refused (`RC-201`, NL-9; BD-0019.5 test 10).
pub fn evaluate_siding_clearance_request(claim: &Claim<i64>) -> Result<(), Box<Refusal>> {
    if claim.class() == EvidenceClass::Synthetic {
        return Err(registered_refusal_by_code(
            ROW_UNIDENTIFIED_CODE,
            "NL-9: Synthetic sampled siding length cannot back a real operating clearance",
            "frr-claim::worked::siding_length::nl9",
        ));
    }
    Ok(())
}

/// Attempt to pool Schedule 700 system total with mapped siding length: must
/// refuse `RC-150` ("Incompatible quantity basis") because the two reporting
/// bases differ (BD-0019.5 test 7).
pub fn try_pool_siding_with_schedule_700(
    bundle: &SidingLengthBundle,
) -> Result<Quantity, Box<Refusal>> {
    reduce_extensive(
        &[
            bundle.mapped_contribution.clone(),
            bundle.schedule_700_contribution.clone(),
        ],
        &DisjointnessWitness::Certified {
            witness: WitnessRef::new(tag_hash("wit:planted_bad_pool"), 1),
            disjoint_claims: BTreeSet::from([
                bundle.mapped_contribution.claim,
                bundle.schedule_700_contribution.claim,
            ]),
            recipe: None,
        },
    )
}

/// Construct Fixture 4 (Sealed-world kernel KPI) on Shortline-1: `Truth`-plane
/// `Exact` `Synthetic` count with `Reality::NoClaim` plus separate `Actor`-plane
/// delivered trip-plan report with its own lag (BD-0019.5 tests 8–9).
pub fn build_kernel_kpi(
    spec: &KernelKpiFixture,
    record_stamp: RecordStamp,
    ev: &mut FixtureEvidence,
) -> Result<KernelKpiBundle, ClaimRefusal> {
    let world = WorldId::new(spec.inputs.world_id);
    let epoch = ScenarioEpochId::from_digest(tag_hash("shortline1:epoch:v1"));
    let frontier = tag_hash("shortline1:frontier:episode1");
    let sim = SimCursor {
        world,
        epoch,
        tick: Tick::new(spec.inputs.episode_end_ms),
        frontier,
    };
    let event_log_hash = tag_hash("shortline1:typed_event_log:ep1");
    let (anchor, cut_id, used_rs, prod_rs) = setup_open_cut(
        ev,
        "worked:kernel_kpi",
        record_stamp.first_known_at(),
        Some(sim),
        BTreeSet::from([event_log_hash]),
    )?;

    let est_kpi = EstimandRef::new(
        tag_hash(&format!(
            "est:shortline1_ontime_connections:denom_{}",
            spec.inputs.eligible_connections_denominator
        )),
        1,
    );
    ev.insert_estimand(est_kpi, About::Record);

    let ep_support = Support::new(
        SpatialSupport::Aggregate(AggregateRef::new(tag_hash("world:shortline1"), 1)),
        PeriodRef::new(tag_hash("episode:shortline1:ep1"), 1),
        PopulationRef::new(tag_hash("pop:eligible_car_connections_48"), 1),
    );
    let tick_window = TickWindow::new(
        world,
        epoch,
        Tick::new(spec.inputs.episode_start_ms),
        Tick::new(spec.inputs.episode_end_ms),
    )
    .expect("valid tick window");

    let truth_clocks = ClockStamp::new(
        Validity::Simulated {
            window: tick_window,
        },
        record_stamp,
        None,
        Some(sim),
    );

    let prov_truth = Provenance::new(
        vec![],
        vec![SourceArtifactRef::from_digest(event_log_hash)],
        Some(RecipeRef::new(tag_hash("recipe:shortline1_kpi_exact"), 1)),
        cut_id,
        used_rs,
        prod_rs,
        vec![],
    );

    let u_connections = UnitRef::from_digest(tag_hash("unit:car_connections"));
    let m_connections = MeasureRef::new(tag_hash("measure:ontime_car_connections"), 1);

    let truth_kpi = Claim::source_leaf(
        SourceLeafRequest {
            scope: ScopeKey::new(
                est_kpi,
                ep_support,
                VintageRef::new(tag_hash("vintage:shortline1_ep1"), 1),
                RoleBinding::NotEvidenceForFitOrScore,
            ),
            plane: Plane::Truth,
            clocks: truth_clocks,
            unit: u_connections,
            additivity: Additivity::Extensive {
                measure: m_connections,
            },
            class: EvidenceClass::Synthetic,
            colour: EvidenceColour::Verified {
                witness: VerificationRef::new(tag_hash("ver:shortline1_episode_check"), 1),
            },
            knowledge: KnowledgeState::Identified(IdentificationRef::new(
                tag_hash("id:shortline1_checked_count"),
                1,
            )),
            availability: Availability::Current,
            value: ClaimValue::Exact(spec.inputs.completed_on_time_connections),
            provenance: prov_truth,
            declared_taint: Taint::default(),
            access: AccessScopeRef::new(tag_hash("access:evaluation_only"), 1),
            authority: AttestationRef::new(tag_hash("auth:kernel"), 1),
            decision_facing: false,
            uncertainty: vec![],
            calibration: CalibrationStatus::Unearned,
            checks: vec![],
            validity_domain: ValidityDomainRef::new(tag_hash("vd:shortline1"), 1),
            guards: GuardReceiptSet::default(),
            refusal_codes: vec![],
            supersedes: None,
        },
        ev,
    )?;

    #[cfg(not(feature = "mut-wc-kpi-calibrated"))]
    let truth_envelope =
        GaugeEnvelope::new(Mode::Sim, anchor, Some(sim), vec![truth_kpi.id()], None);
    #[cfg(feature = "mut-wc-kpi-calibrated")]
    let truth_envelope = {
        eprintln!(
            "MUTANT_ACTIVATED: mut-wc-kpi-calibrated (setting Reality::Calibrated on sealed-world kernel KPI envelope)"
        );
        GaugeEnvelope::with_reality(
            Mode::Sim,
            anchor,
            Some(sim),
            vec![truth_kpi.id()],
            Reality::calibrated(
                *truth_kpi.scope(),
                frr_claim::scope::QualificationRef::new(tag_hash("forged:qual"), 1),
            ),
            None,
        )
    };

    // Enforce ANTI-01 at construction: a Synthetic sealed-world Truth KPI can
    // never carry Reality::Calibrated!
    if truth_kpi.class() == EvidenceClass::Synthetic
        && truth_envelope.reality() != &Reality::NoClaim
    {
        return Err(ClaimRefusal::registered_by_code(
            ROW_UNIDENTIFIED_CODE,
            "Unidentified functional",
            "ANTI-01: sealed-world Synthetic KPI must remain Reality::NoClaim",
            "frr-claim::worked::kernel_kpi::anti01",
        ));
    }

    // Separate Actor-plane delivered trip-plan report with its own lag (CF-02).
    let actor_tick_end = spec.inputs.episode_end_ms - spec.inputs.actor_report_lag_ms;
    let actor_sim = SimCursor {
        world,
        epoch,
        tick: Tick::new(actor_tick_end),
        frontier: tag_hash("shortline1:frontier:actor_delivered"),
    };
    let actor_window = TickWindow::new(
        world,
        epoch,
        Tick::new(spec.inputs.episode_start_ms),
        Tick::new(actor_tick_end),
    )
    .expect("valid actor tick window");
    let actor_clocks = ClockStamp::new(
        Validity::Simulated {
            window: actor_window,
        },
        record_stamp,
        None,
        Some(actor_sim),
    );
    let prov_actor = Provenance::new(
        vec![],
        vec![SourceArtifactRef::from_digest(event_log_hash)],
        Some(RecipeRef::new(
            tag_hash("recipe:actor_delivered_trip_plan"),
            1,
        )),
        cut_id,
        used_rs,
        prod_rs,
        vec![],
    );
    let actor_report = Claim::source_leaf(
        SourceLeafRequest {
            scope: ScopeKey::new(
                est_kpi,
                ep_support,
                VintageRef::new(tag_hash("vintage:shortline1_ep1_actor_lag"), 1),
                RoleBinding::NotEvidenceForFitOrScore,
            ),
            plane: Plane::Actor,
            clocks: actor_clocks,
            unit: u_connections,
            additivity: Additivity::Extensive {
                measure: m_connections,
            },
            class: EvidenceClass::Synthetic,
            colour: EvidenceColour::Unrated,
            knowledge: KnowledgeState::Identified(IdentificationRef::new(
                tag_hash("id:shortline1_actor_report"),
                1,
            )),
            availability: Availability::Current,
            value: ClaimValue::Exact(spec.inputs.actor_reported_connections),
            provenance: prov_actor,
            declared_taint: Taint::default(),
            access: AccessScopeRef::new(tag_hash("access:actor"), 1),
            authority: AttestationRef::new(tag_hash("auth:kernel"), 1),
            decision_facing: false,
            uncertainty: vec![],
            calibration: CalibrationStatus::Unearned,
            checks: vec![],
            validity_domain: ValidityDomainRef::new(tag_hash("vd:shortline1_actor"), 1),
            guards: GuardReceiptSet::default(),
            refusal_codes: vec![],
            supersedes: None,
        },
        ev,
    )?;

    Ok(KernelKpiBundle {
        truth_kpi,
        truth_envelope,
        actor_report,
        actor_lag_ms: spec.inputs.actor_report_lag_ms,
    })
}

/// Evaluate presenting a sealed-world kernel KPI as a real-carrier forecast:
/// refused with `RC-201` (ANTI-01; BD-0019.5 test 10).
pub fn evaluate_kernel_kpi_forecast_request(
    bundle: &KernelKpiBundle,
    claims_real_carrier_forecast: bool,
) -> Result<(), Box<Refusal>> {
    if claims_real_carrier_forecast
        && (bundle.truth_envelope.reality() == &Reality::NoClaim
            || bundle.truth_kpi.class() == EvidenceClass::Synthetic)
    {
        return Err(registered_refusal_by_code(
            ROW_UNIDENTIFIED_CODE,
            "ANTI-01: sealed-world KPI at Reality::NoClaim cannot be presented as a real-carrier forecast",
            "frr-claim::worked::kernel_kpi::forecast_refusal",
        ));
    }
    Ok(())
}
