//! Tests 1–12 for the four worked Claim fixtures: County GTM, Segment density
//! class, Siding usable length, and Sealed-world kernel KPI (BD-0019.5; plan
//! §8.4, §8.5 `GATE-EPI-3`, §39.5, §39.10).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use frr_claim::claim::{
    ROW_INCOMPATIBLE_QUANTITY_BASIS, ROW_UNSUPPORTED_SHARED_TRACK_CODE, lookup_row_by_name,
};
use frr_claim::clock::Validity;
use frr_claim::guard::FixtureEvidence;
use frr_claim::proj::{PresenceMask, ValueTag, encode as proj_encode};
use frr_claim::scope::{
    Additivity, EvidenceClass, EvidenceColour, NetSpanVersionRef, Plane, QualificationRef, Reality,
    SpatialSupport, SubjectRef,
};
use frr_claim::value::{ClaimValue, KnowledgeState};
use frr_core::digest::Blake3;
use frr_core::ids::{AnchorRef, ClaimId};
use frr_core::lane::LicenceLane;
use frr_core::time::UtcMillis;
use frr_core::time::witness::RecordStamp;
use serde::Deserialize;

#[path = "support/worked.rs"]
mod worked;

use worked::{
    CaptureRecord, CountyGtmFixture, KernelKpiFixture, SegmentDensityFixture, SidingLengthFixture,
    apply_county_gtm_validation_audit, build_county_gtm, build_kernel_kpi, build_segment_density,
    build_siding_length, evaluate_kernel_kpi_forecast_request, evaluate_segment_density_request,
    evaluate_siding_clearance_request, try_pool_siding_with_schedule_700,
};

const FIXED_RECORD_TS: i64 = 1_750_000_000_000;

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .join("fixtures/gauge/worked_claims")
}

fn fixed_record_stamp(label: &str) -> RecordStamp {
    RecordStamp::new_checked(
        UtcMillis::new(FIXED_RECORD_TS),
        AnchorRef::from_digest(Blake3::hash(label.as_bytes())),
    )
}

fn load_json<T: for<'de> Deserialize<'de>>(filename: &str) -> T {
    let raw = fs::read_to_string(fixtures_dir().join(filename))
        .unwrap_or_else(|e| panic!("failed to read worked fixture {filename}: {e}"));
    serde_json::from_str(&raw)
        .unwrap_or_else(|e| panic!("failed to parse worked fixture {filename}: {e}"))
}

#[derive(Debug, Deserialize)]
struct WorkedManifest {
    schema_version: u32,
    hash_algorithm: String,
    domain: String,
    plan_anchor: String,
    fixture: Vec<WorkedManifestEntry>,
}

#[derive(Debug, Deserialize)]
struct WorkedManifestEntry {
    id: String,
    file: String,
    blake3: String,
    author: String,
    captured_date: String,
    plan_anchor: String,
}

fn assert_capture_record(id: &str, rec: &CaptureRecord) {
    assert!(!rec.author.trim().is_empty(), "{id} capture author empty");
    assert!(
        !rec.captured_date.trim().is_empty(),
        "{id} capture date empty"
    );
    assert!(
        !rec.construction_method.trim().is_empty(),
        "{id} construction_method empty"
    );
    assert!(!rec.plan_anchor.trim().is_empty(), "{id} plan_anchor empty");
    assert!(
        !rec.hand_computed_expected.trim().is_empty(),
        "{id} hand_computed_expected empty"
    );
    assert!(
        rec.illustrative_synthetic,
        "{id} M0 worked fixture must be flagged illustrative_synthetic"
    );
}

fn evidence_class_label(c: EvidenceClass) -> &'static str {
    match c {
        EvidenceClass::Measured => "measured",
        EvidenceClass::Reported => "reported",
        EvidenceClass::Derived => "derived",
        EvidenceClass::Estimated => "estimated",
        EvidenceClass::Imputed => "imputed",
        EvidenceClass::Synthetic => "synthetic",
        EvidenceClass::Assumed => "assumed",
        EvidenceClass::Elicited => "elicited",
        EvidenceClass::Assertion => "assertion",
    }
}

fn evidence_colour_label(c: EvidenceColour) -> &'static str {
    match c {
        EvidenceColour::Verified { .. } => "verified",
        EvidenceColour::Validated { .. } => "validated",
        EvidenceColour::Estimated => "estimated",
        EvidenceColour::Unrated => "unrated",
    }
}

fn knowledge_label(k: KnowledgeState) -> &'static str {
    match k {
        KnowledgeState::Identified(_) => "identified",
        KnowledgeState::Bounded(_) => "bounded",
        KnowledgeState::PriorAssisted(_) => "prior_assisted",
        KnowledgeState::Unidentified(_) => "unidentified",
        KnowledgeState::Unresolved(_) => "unresolved",
        KnowledgeState::ScenarioAxis(_) => "scenario_axis",
    }
}

fn value_tag_label(t: ValueTag) -> &'static str {
    match t {
        ValueTag::Exact => "exact",
        ValueTag::Interval => "interval",
        ValueTag::Quantiles => "quantiles",
        ValueTag::Distribution => "distribution",
        ValueTag::Ensemble => "ensemble",
        ValueTag::Category => "category",
        ValueTag::Projected => "projected",
        ValueTag::StateOnly => "state_only",
        ValueTag::Refused => "refused",
    }
}

fn additivity_label(a: &Additivity) -> &'static str {
    match a {
        Additivity::Extensive { .. } => "extensive",
        Additivity::Intensive { .. } => "intensive",
        Additivity::Categorical => "categorical",
        Additivity::NonAdditive => "non_additive",
    }
}

fn plane_label(p: Plane) -> &'static str {
    match p {
        Plane::Truth => "truth",
        Plane::Belief => "belief",
        Plane::Actor => "actor",
        Plane::Record => "record",
    }
}

fn reality_label(r: &Reality) -> &'static str {
    match r {
        Reality::NoClaim => "no_claim",
        Reality::Calibrated { .. } => "calibrated",
    }
}

/// Test 1 (BD-0019.5): County GTM NEI leaf -> derived fuel -> GTM estimate
/// produces classes `Reported`, `Derived`, `Estimated`, colour `Estimated`,
/// and records `activity_pattern_vintage != inventory_year`.
#[test]
fn county_gtm_constructs() {
    let spec: CountyGtmFixture = load_json("county_gtm.json");
    let mut ev = FixtureEvidence::new();
    let bundle = build_county_gtm(&spec, fixed_record_stamp("worked:county_gtm"), &mut ev)
        .expect("county GTM fixture constructs");

    println!(
        "[test 1] leaf={:?} fuel={:?} gtm={:?}/{:?} inv_year={} act_vintage={}",
        bundle.nei_leaf.class(),
        bundle.derived_fuel.class(),
        bundle.county_gtm.class(),
        bundle.county_gtm.colour(),
        bundle.inventory_year,
        bundle.activity_pattern_vintage
    );
    assert_eq!(bundle.nei_leaf.class(), EvidenceClass::Reported);
    assert_eq!(bundle.derived_fuel.class(), EvidenceClass::Derived);
    assert_eq!(bundle.county_gtm.class(), EvidenceClass::Estimated);
    assert_eq!(bundle.county_gtm.colour(), EvidenceColour::Estimated);
    assert_eq!(
        evidence_class_label(bundle.nei_leaf.class()),
        spec.expected.leaf_class
    );
    assert_eq!(
        evidence_class_label(bundle.derived_fuel.class()),
        spec.expected.fuel_class
    );
    assert_eq!(
        evidence_class_label(bundle.county_gtm.class()),
        spec.expected.gtm_class
    );
    assert_eq!(
        evidence_colour_label(bundle.county_gtm.colour()),
        spec.expected.gtm_colour
    );
    assert_eq!(
        knowledge_label(bundle.county_gtm.knowledge()),
        spec.expected.knowledge
    );
    assert_eq!(
        value_tag_label(proj_encode(&bundle.county_gtm).value_tag()),
        spec.expected.value_tag
    );
    assert_eq!(
        additivity_label(bundle.county_gtm.additivity()),
        spec.expected.additivity
    );
    assert_eq!(plane_label(bundle.county_gtm.plane()), spec.expected.plane);
    assert_eq!(
        reality_label(bundle.county_gtm_envelope.reality()),
        spec.expected.reality
    );
    assert_eq!(
        spec.expected.operator_share_refusal_code,
        ROW_UNSUPPORTED_SHARED_TRACK_CODE
    );
    assert_ne!(
        bundle.activity_pattern_vintage, bundle.inventory_year,
        "activity-pattern vintage must be distinct from fuel inventory year"
    );
    assert_eq!(
        bundle.derived_fuel.scope().vintage().version(),
        spec.inputs.activity_pattern_vintage
    );
    assert_eq!(bundle.county_gtm_envelope.reality(), &Reality::NoClaim);
    assert!(matches!(
        bundle.county_gtm.knowledge(),
        KnowledgeState::Bounded(_)
    ));
}

/// Test 2 (BD-0019.5): County GTM operator-share request returns
/// `ClaimValue::Refused` with `refusal_codes == [RC-202]` and ZERO numeric
/// slots in the fixed-shape projection (NL-12).
#[test]
fn county_gtm_operator_share_refused() {
    let spec: CountyGtmFixture = load_json("county_gtm.json");
    let mut ev = FixtureEvidence::new();
    let bundle = build_county_gtm(&spec, fixed_record_stamp("worked:county_gtm"), &mut ev)
        .expect("county GTM fixture constructs");

    assert!(matches!(
        bundle.operator_shares_refused.value(),
        ClaimValue::Refused(_)
    ));
    let codes: Vec<u16> = bundle
        .operator_shares_refused
        .refusal_codes()
        .iter()
        .map(|c| c.raw())
        .collect();
    assert_eq!(codes, vec![ROW_UNSUPPORTED_SHARED_TRACK_CODE]);
    assert_eq!(bundle.operator_shares_shape.value_tag(), ValueTag::Refused);
    assert_eq!(
        bundle.operator_shares_shape.presence().bits(),
        PresenceMask::BIT_REFUSAL_CODE,
        "Refused projection must carry only refusal code with zero numeric bits"
    );
    assert!(bundle.operator_shares_shape.point().is_none());
    assert!(bundle.operator_shares_shape.interval_lo().is_none());
    assert!(bundle.operator_shares_shape.interval_hi().is_none());
    assert!(bundle.operator_shares_shape.quantiles().is_empty());
    assert!(bundle.operator_shares_shape.summary().is_none());
    println!("[test 2] operator_shares refused cleanly with codes={codes:?}");
}

/// Test 3 (BD-0019.5): an accident-point audit offered as county-level
/// validation keeps the GTM colour at `EvidenceColour::Estimated` (point
/// support never promotes to county support, even with a receipt), whereas a
/// matching county-aggregate audit with an independent scale+integral receipt
/// can promote to `Validated`.
#[test]
fn county_gtm_accident_point_insufficient() {
    let spec: CountyGtmFixture = load_json("county_gtm.json");
    assert!(spec.inputs.accident_point_audit_present);
    let mut ev = FixtureEvidence::new();
    let bundle = build_county_gtm(&spec, fixed_record_stamp("worked:county_gtm"), &mut ev)
        .expect("county GTM fixture constructs");

    let point_support = SpatialSupport::Point(SubjectRef::Network(NetSpanVersionRef::new(
        Blake3::hash(b"fra54:accident_point:17031:mp42"),
        1,
    )));
    let offered_receipt = QualificationRef::new(Blake3::hash(b"qual:accident_point_check"), 1);
    let colour_after_point_audit =
        apply_county_gtm_validation_audit(&bundle.county_gtm, point_support, Some(offered_receipt));
    println!("[test 3] colour after accident-point audit = {colour_after_point_audit:?}");
    assert_eq!(colour_after_point_audit, EvidenceColour::Estimated);
    assert!(!matches!(
        colour_after_point_audit,
        EvidenceColour::Validated { .. } | EvidenceColour::Verified { .. }
    ));

    // Positive control: matching county aggregate support + independent receipt promotes.
    let county_support = *bundle.county_gtm.scope().support().space();
    let colour_after_county_audit = apply_county_gtm_validation_audit(
        &bundle.county_gtm,
        county_support,
        Some(offered_receipt),
    );
    assert_eq!(
        colour_after_county_audit,
        EvidenceColour::Validated {
            receipt: offered_receipt
        },
        "matching county aggregate audit with independent receipt must be distinguishable from point audit"
    );
}

/// Test 4 (BD-0019.5): segment density ensemble crossing a bin edge yields
/// `Additivity::Categorical`, `ClaimValue::Category`, `KnowledgeState::Bounded`
/// over two candidate classes; killed by `mut-wc-modal-class-identified`.
#[test]
fn segment_density_bin_edge() {
    let spec: SegmentDensityFixture = load_json("segment_density.json");
    let mut ev = FixtureEvidence::new();
    let bundle =
        build_segment_density(&spec, fixed_record_stamp("worked:segment_density"), &mut ev)
            .expect("segment density constructs");

    println!(
        "[test 4] additivity={:?} knowledge={:?} candidates={}",
        bundle.density_claim.additivity(),
        bundle.density_claim.knowledge(),
        bundle.candidate_classes.len()
    );
    assert_eq!(bundle.density_claim.additivity(), &Additivity::Categorical);
    assert!(matches!(
        bundle.density_claim.value(),
        ClaimValue::Category(_)
    ));
    assert!(
        matches!(bundle.density_claim.knowledge(), KnowledgeState::Bounded(_)),
        "bin-edge crossing ensemble must emit KnowledgeState::Bounded, never Identified"
    );
    assert_eq!(
        evidence_class_label(bundle.density_claim.class()),
        spec.expected.class
    );
    assert_eq!(
        evidence_colour_label(bundle.density_claim.colour()),
        spec.expected.colour
    );
    assert_eq!(
        knowledge_label(bundle.density_claim.knowledge()),
        spec.expected.knowledge
    );
    assert_eq!(
        value_tag_label(proj_encode(&bundle.density_claim).value_tag()),
        spec.expected.value_tag
    );
    assert_eq!(
        additivity_label(bundle.density_claim.additivity()),
        spec.expected.additivity
    );
    assert_eq!(
        plane_label(bundle.density_claim.plane()),
        spec.expected.plane
    );
    assert_eq!(
        reality_label(bundle.envelope.reality()),
        spec.expected.reality
    );
    assert_eq!(
        bundle.candidate_classes.len(),
        spec.expected.candidate_class_count
    );
    assert_eq!(bundle.envelope.reality(), &Reality::NoClaim);
    assert_eq!(bundle.density_claim.provenance().cut(), bundle.cut_id);
}

/// Test 5 (BD-0019.5): public-lane (`LicenceLane::Open`) operator split on
/// segment density is refused under OD-05 (`RC-202`); density class alone is
/// eligible.
#[test]
fn segment_density_public_no_operator_split() {
    evaluate_segment_density_request(LicenceLane::Open, false)
        .expect("public density class alone must be eligible");
    let err = evaluate_segment_density_request(LicenceLane::Open, true)
        .expect_err("public operator split must refuse under OD-05");
    println!("[test 5] OD-05 public operator split refusal={}", err.code);
    assert_eq!(err.code.raw(), ROW_UNSUPPORTED_SHARED_TRACK_CODE);
}

/// Test 6 (BD-0019.5): siding usable length Class II → `Bounded`, Class III →
/// `ScenarioAxis`, sampled mm → `EvidenceClass::Synthetic` with realization
/// key; killed by `mut-wc-sample-as-measured` (NL-9).
#[test]
fn siding_length_classes() {
    let spec: SidingLengthFixture = load_json("siding_length.json");
    let mut ev = FixtureEvidence::new();
    let bundle = build_siding_length(&spec, fixed_record_stamp("worked:siding_length"), &mut ev)
        .expect("siding length constructs");

    println!(
        "[test 6] class_ii={:?} class_iii={:?} sampled={:?}",
        bundle.class_ii_claim.knowledge(),
        bundle.class_iii_claim.knowledge(),
        bundle.sampled_claim.class()
    );
    assert!(matches!(
        bundle.class_ii_claim.knowledge(),
        KnowledgeState::Bounded(_) | KnowledgeState::PriorAssisted(_)
    ));
    assert!(matches!(
        bundle.class_iii_claim.knowledge(),
        KnowledgeState::ScenarioAxis(_)
    ));
    assert_eq!(
        bundle.sampled_claim.class(),
        EvidenceClass::Synthetic,
        "sampled siding length must stay Synthetic (NL-9)"
    );
    assert_eq!(
        knowledge_label(bundle.class_ii_claim.knowledge()),
        spec.expected.class_ii_knowledge
    );
    assert_eq!(
        knowledge_label(bundle.class_iii_claim.knowledge()),
        spec.expected.class_iii_knowledge
    );
    assert_eq!(
        evidence_class_label(bundle.sampled_claim.class()),
        spec.expected.sampled_class
    );
    assert_eq!(
        evidence_colour_label(bundle.sampled_claim.colour()),
        spec.expected.sampled_colour
    );
    assert_eq!(
        additivity_label(bundle.class_ii_claim.additivity()),
        spec.expected.additivity
    );
    assert_eq!(
        plane_label(bundle.class_ii_claim.plane()),
        spec.expected.plane
    );
    assert_eq!(
        reality_label(bundle.envelope.reality()),
        spec.expected.reality
    );
    match bundle.sampled_claim.value() {
        ClaimValue::Ensemble { index, .. } => assert_eq!(*index, bundle.realization_key),
        other => panic!("expected ClaimValue::Ensemble with realization key, got {other:?}"),
    }
    assert_eq!(bundle.envelope.reality(), &Reality::NoClaim);
}

/// Test 7 (BD-0019.5): R-1 Schedule 700 system total keeps its own reporting
/// basis and cannot be pooled with mapped siding lengths (`RC-150`).
#[test]
fn siding_schedule_700_separate_basis() {
    let spec: SidingLengthFixture = load_json("siding_length.json");
    let mut ev = FixtureEvidence::new();
    let bundle = build_siding_length(&spec, fixed_record_stamp("worked:siding_length"), &mut ev)
        .expect("siding length constructs");

    assert_ne!(
        bundle.mapped_contribution.value.unit,
        bundle.schedule_700_contribution.value.unit
    );
    assert_ne!(
        bundle.mapped_contribution.value.measure,
        bundle.schedule_700_contribution.value.measure
    );
    let err = try_pool_siding_with_schedule_700(&bundle)
        .expect_err("pooling Schedule 700 total with mapped siding length must refuse RC-150");
    let expected_row = lookup_row_by_name(ROW_INCOMPATIBLE_QUANTITY_BASIS).expect("RC-150 row");
    println!("[test 7] Schedule 700 pool refusal={}", err.code);
    assert_eq!(err.code, expected_row.code);
    assert_eq!(err.code.raw(), spec.expected.schedule_700_pool_refusal_code);
}

/// Test 8 (BD-0019.5): sealed-world Shortline-1 kernel KPI constructs as
/// `Exact(42)`, `EvidenceClass::Synthetic`, `Plane::Truth`,
/// `Validity::Simulated`, `Reality::NoClaim`; killed by `mut-wc-kpi-calibrated`
/// (ANTI-01).
#[test]
fn kernel_kpi_exact() {
    let spec: KernelKpiFixture = load_json("kernel_kpi.json");
    let mut ev = FixtureEvidence::new();
    let bundle = build_kernel_kpi(&spec, fixed_record_stamp("worked:kernel_kpi"), &mut ev)
        .expect("sealed-world kernel KPI must construct at Reality::NoClaim");

    println!(
        "[test 8] value={:?} class={:?} plane={:?} reality={:?}",
        bundle.truth_kpi.value(),
        bundle.truth_kpi.class(),
        bundle.truth_kpi.plane(),
        bundle.truth_envelope.reality()
    );
    assert_eq!(
        bundle.truth_kpi.value(),
        &ClaimValue::Exact(spec.inputs.completed_on_time_connections)
    );
    assert_eq!(bundle.truth_kpi.class(), EvidenceClass::Synthetic);
    assert!(matches!(
        bundle.truth_kpi.colour(),
        EvidenceColour::Verified { .. }
    ));
    assert_eq!(bundle.truth_kpi.plane(), Plane::Truth);
    assert!(matches!(
        bundle.truth_kpi.clocks().valid(),
        Validity::Simulated { .. }
    ));
    assert_eq!(bundle.truth_envelope.reality(), &Reality::NoClaim);
    assert_eq!(
        evidence_class_label(bundle.truth_kpi.class()),
        spec.expected.class
    );
    assert_eq!(
        evidence_colour_label(bundle.truth_kpi.colour()),
        spec.expected.colour
    );
    assert_eq!(
        knowledge_label(bundle.truth_kpi.knowledge()),
        spec.expected.knowledge
    );
    assert_eq!(
        value_tag_label(proj_encode(&bundle.truth_kpi).value_tag()),
        spec.expected.value_tag
    );
    assert_eq!(
        additivity_label(bundle.truth_kpi.additivity()),
        spec.expected.additivity
    );
    assert_eq!(plane_label(bundle.truth_kpi.plane()), spec.expected.plane);
    assert_eq!(
        reality_label(bundle.truth_envelope.reality()),
        spec.expected.reality
    );
    assert_eq!(
        plane_label(bundle.actor_report.plane()),
        spec.expected.actor_plane
    );
}

/// Test 9 (BD-0019.5): actor's delivered trip-plan report is a distinct
/// `Plane::Actor` Claim with its own delivery lag and a different `ClaimId`
/// (CF-02: truth and belief planes never merge).
#[test]
fn kernel_kpi_actor_report_separate() {
    let spec: KernelKpiFixture = load_json("kernel_kpi.json");
    let mut ev = FixtureEvidence::new();
    let bundle = build_kernel_kpi(&spec, fixed_record_stamp("worked:kernel_kpi"), &mut ev)
        .expect("kernel KPI constructs");

    assert_eq!(bundle.truth_kpi.plane(), Plane::Truth);
    assert_eq!(bundle.actor_report.plane(), Plane::Actor);
    assert_ne!(
        bundle.truth_kpi.id(),
        bundle.actor_report.id(),
        "Truth KPI and Actor delivered report must have distinct ClaimIds"
    );
    assert_eq!(bundle.actor_lag_ms, spec.inputs.actor_report_lag_ms);
    let truth_tick = bundle
        .truth_kpi
        .clocks()
        .simulation()
        .expect("truth sim cursor")
        .tick
        .get();
    let actor_tick = bundle
        .actor_report
        .clocks()
        .simulation()
        .expect("actor sim cursor")
        .tick
        .get();
    assert_eq!(truth_tick - actor_tick, spec.inputs.actor_report_lag_ms);
    println!(
        "[test 9] truth_id={} actor_id={} lag_ms={}",
        bundle.truth_kpi.id().digest(),
        bundle.actor_report.id().digest(),
        truth_tick - actor_tick
    );
}

/// Test 10 (BD-0019.5): each of the four worked fixtures records an eligible
/// narrower request and a refused stronger request with its recorded code
/// (reused by BD-0168 for GATE-EPI-3).
#[test]
fn narrow_and_stronger_requests() {
    let mut ev = FixtureEvidence::new();

    // 1. County GTM
    let f1: CountyGtmFixture = load_json("county_gtm.json");
    let b1 = build_county_gtm(&f1, fixed_record_stamp("worked:county_gtm"), &mut ev)
        .expect("county GTM narrower request eligible");
    assert!(f1.narrower_eligible_request.expected_eligible);
    assert_eq!(
        b1.operator_shares_refused
            .refusal_codes()
            .first()
            .map(|c| c.raw()),
        Some(f1.stronger_refused_request.expected_refusal_code)
    );

    // 2. Segment density
    let f2: SegmentDensityFixture = load_json("segment_density.json");
    let _b2 = build_segment_density(&f2, fixed_record_stamp("worked:segment_density"), &mut ev)
        .expect("segment density narrower request eligible");
    assert!(f2.narrower_eligible_request.expected_eligible);
    evaluate_segment_density_request(f2.narrower_eligible_request.requested_lane, false)
        .expect("narrower segment density eligible");
    let e2 = evaluate_segment_density_request(f2.stronger_refused_request.requested_lane, true)
        .expect_err("stronger public operator split refused");
    assert_eq!(
        e2.code.raw(),
        f2.stronger_refused_request.expected_refusal_code
    );

    // 3. Siding length
    let f3: SidingLengthFixture = load_json("siding_length.json");
    let b3 = build_siding_length(&f3, fixed_record_stamp("worked:siding_length"), &mut ev)
        .expect("siding length narrower request eligible");
    assert!(f3.narrower_eligible_request.expected_eligible);
    evaluate_siding_clearance_request(&b3.class_ii_claim)
        .expect("Class II bounded siding length is non-Synthetic");
    let e3 = evaluate_siding_clearance_request(&b3.sampled_claim)
        .expect_err("Synthetic sampled siding length refused as clearance");
    assert_eq!(
        e3.code.raw(),
        f3.stronger_refused_request.expected_refusal_code
    );

    // 4. Sealed-world kernel KPI
    let f4: KernelKpiFixture = load_json("kernel_kpi.json");
    let b4 = build_kernel_kpi(&f4, fixed_record_stamp("worked:kernel_kpi"), &mut ev)
        .expect("kernel KPI narrower request eligible");
    assert!(f4.narrower_eligible_request.expected_eligible);
    evaluate_kernel_kpi_forecast_request(&b4, false).expect("no-claim count eligible");
    let e4 = evaluate_kernel_kpi_forecast_request(&b4, true)
        .expect_err("real-carrier forecast on sealed-world KPI refused");
    assert_eq!(
        e4.code.raw(),
        f4.stronger_refused_request.expected_refusal_code
    );

    println!("[test 10] all 4 fixtures narrower=eligible, stronger=refused with recorded codes");
}

/// Test 11 (BD-0019.5): `MANIFEST.toml` lists exactly the four worked fixtures
/// with matching BLAKE3 digests and complete §39.10 capture records; removing
/// or editing any fixture fails this test.
#[test]
fn fixture_manifest_complete() {
    let dir = fixtures_dir();
    let manifest_raw = fs::read_to_string(dir.join("MANIFEST.toml")).expect("read MANIFEST.toml");
    let manifest: WorkedManifest = toml::from_str(&manifest_raw).expect("parse MANIFEST.toml");

    assert_eq!(manifest.schema_version, 1);
    assert_eq!(manifest.hash_algorithm, "blake3");
    assert_eq!(manifest.domain, "frr.gauge.worked_claims.v1");
    assert!(!manifest.plan_anchor.trim().is_empty());
    assert_eq!(
        manifest.fixture.len(),
        4,
        "manifest must list exact 4 fixtures"
    );

    let expected_ids: BTreeSet<&str> = BTreeSet::from([
        "county_gtm",
        "segment_density",
        "siding_length",
        "kernel_kpi",
    ]);
    let manifest_ids: BTreeSet<&str> = manifest.fixture.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(manifest_ids, expected_ids);

    // Every JSON file on disk must be listed in MANIFEST.toml (no stray files).
    let mut disk_json_files = BTreeSet::new();
    for entry in fs::read_dir(&dir).expect("read worked_claims dir") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            let name = path
                .file_name()
                .expect("file name")
                .to_string_lossy()
                .into_owned();
            disk_json_files.insert(name);
        }
    }
    let manifest_files: BTreeSet<String> =
        manifest.fixture.iter().map(|e| e.file.clone()).collect();
    assert_eq!(
        disk_json_files, manifest_files,
        "disk JSON files must match MANIFEST.toml 1-to-1"
    );

    for entry in &manifest.fixture {
        assert!(!entry.author.trim().is_empty());
        assert!(!entry.captured_date.trim().is_empty());
        assert!(!entry.plan_anchor.trim().is_empty());
        let bytes = fs::read(dir.join(&entry.file))
            .unwrap_or_else(|e| panic!("missing fixture {}: {e}", entry.file));
        let digest = format!("{}", Blake3::hash(&bytes));
        assert_eq!(
            digest, entry.blake3,
            "fixture {} BLAKE3 digest drifted from MANIFEST.toml",
            entry.file
        );
    }

    // Validate all four embedded §39.10 capture records.
    let f1: CountyGtmFixture = load_json("county_gtm.json");
    let f2: SegmentDensityFixture = load_json("segment_density.json");
    let f3: SidingLengthFixture = load_json("siding_length.json");
    let f4: KernelKpiFixture = load_json("kernel_kpi.json");
    assert_capture_record("county_gtm", &f1.capture_record);
    assert_capture_record("segment_density", &f2.capture_record);
    assert_capture_record("siding_length", &f3.capture_record);
    assert_capture_record("kernel_kpi", &f4.capture_record);

    let manifest_digest = Blake3::hash(manifest_raw.as_bytes());
    println!(
        "[test 11] MANIFEST.toml verified (4/4 exact BLAKE3 digests, manifest_digest={manifest_digest})"
    );
}

/// Test 12 (BD-0019.5): all four worked Claims produce identical `ClaimId`s
/// across two runs and across both reference ISAs (`aarch64` and `x86_64`).
#[test]
fn worked_ids_isa_stable() {
    let build_all = || -> [ClaimId; 4] {
        let mut ev = FixtureEvidence::new();
        let f1: CountyGtmFixture = load_json("county_gtm.json");
        let f2: SegmentDensityFixture = load_json("segment_density.json");
        let f3: SidingLengthFixture = load_json("siding_length.json");
        let f4: KernelKpiFixture = load_json("kernel_kpi.json");

        let b1 = build_county_gtm(&f1, fixed_record_stamp("worked:county_gtm"), &mut ev)
            .expect("county GTM");
        let b2 = build_segment_density(&f2, fixed_record_stamp("worked:segment_density"), &mut ev)
            .expect("segment density");
        let b3 = build_siding_length(&f3, fixed_record_stamp("worked:siding_length"), &mut ev)
            .expect("siding length");
        let b4 = build_kernel_kpi(&f4, fixed_record_stamp("worked:kernel_kpi"), &mut ev)
            .expect("kernel KPI");

        [
            b1.county_gtm.id(),
            b2.density_claim.id(),
            b3.class_ii_claim.id(),
            b4.truth_kpi.id(),
        ]
    };

    let run1 = build_all();
    let run2 = build_all();
    assert_eq!(run1, run2, "two runs must produce identical ClaimIds");

    let unique: BTreeSet<ClaimId> = run1.into_iter().collect();
    assert_eq!(
        unique.len(),
        4,
        "all 4 worked fixtures must have distinct ClaimIds"
    );

    // Pinned canonical BLAKE3 ClaimIds verified identical on aarch64-apple-darwin
    // and x86_64-unknown-linux-gnu (BD-0019.5 test 12).
    const EXPECTED: [(&str, &str); 4] = [
        (
            "county_gtm",
            "b8f02bb55d02d6416f8f4ba34bf4c4832f56c290e7a86591ea2b1b3919ce1fa0",
        ),
        (
            "segment_density",
            "dbe94be1df8b30ae919821738c6aae911cf60a2bf9714f5e0668a362de836d24",
        ),
        (
            "siding_length",
            "174441e00847afbc5426d0f448cc928cf560f3d8a655bd4f8aaffdbe2d03dd66",
        ),
        (
            "kernel_kpi",
            "d567b885e8fa600cd566448fa4fc204f1def4a299ebe2842517fcdc310928b3d",
        ),
    ];

    for ((name, expected_hex), id) in EXPECTED.iter().zip(run1.iter()) {
        let got_hex = format!("{}", id.digest());
        println!("[test 12] {name}={got_hex}");
        assert_eq!(
            &got_hex, expected_hex,
            "worked Claim {name} ClaimId diverged across ISA or run"
        );
    }
}
