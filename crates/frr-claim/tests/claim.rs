//! BD-0019.2 Claim model tests (`crates/frr-claim/tests/claim.rs`):
//! Tests 1, 2, 7, 8, 11, 12, 13, 14, 15, 18, and 19.
//! (Test 3 and Test 2's compile-fail parts are verified by `cargo test --doc -p frr-claim`.)

mod common;

use common::{MemoryEvidenceReader, base_leaf_request, default_clocks, default_scope, h};
use frr_claim::Mode;
use frr_claim::claim::{
    CanonicalClaim, Claim, DeriveRequest, ROW_DIGEST_FAILURE_CODE, ROW_INCOMPATIBLE_QUANTITY_BASIS,
    ROW_INVALID_SUPPORT_OPERATION, ROW_STALE_ANCHOR_CODE, ROW_UNSUPPORTED_SHARED_TRACK_CODE,
    build_registered_refusal,
};
use frr_claim::proj::{self, PresenceMask};
use frr_claim::provenance::{GuardReceiptSet, GuardWitness, Provenance};
use frr_claim::scope::{
    About, AccessScopeRef, Additivity, AggregateRef, AttestationRef, Availability, BoundWitnessRef,
    CalibrationStatus, CategoryRef, DistributionRef, EstimandRef, EvidenceClass, EvidenceColour,
    FlipWitnessRef, GaugeEnvelope, GuardId, GuardRevisionRef, IdentificationFailureRef,
    IdentificationRef, IdentificationSearchRef, MeasureRef, PeriodRef, Plane, PopulationRef,
    PriorSensitivityRef, ProjectionRuleRef, QualificationRef, ReadSetRef, Reality,
    RealizationSpaceRef, RecipeRef, RoleBinding, ScenarioSpecRef, ScopeKey, ScoreReceiptRef,
    SpanSetVersionRef, SpatialSupport, Support, ValidityDomainRef, VerificationRef, VintageRef,
    WitnessRef,
};
use frr_claim::uu::UuTerm;
use frr_claim::value::{
    ClaimValue, CoverageLevel, DomainRule, IdentifiabilityCrosswalk, IdentifiabilityVerdict,
    IntervalKind, KnowledgeState, Probability, RegionSemantics, SensitivityDomain,
};
use frr_core::digest::Blake3;
use frr_core::gauge_wire::CheckReceiptRef;
use frr_core::ids::{AnchorRef, ClaimId, EvidenceCutId, UnitRef};
use frr_core::lane::{AttributionId, Taint};
use frr_core::refusal::{self, RefusalCode};
use frr_core::time::{Bound, Bounds, UtcMillis};
use std::collections::BTreeSet;

fn base_derive_request(
    parents: &[&Claim<i64>],
    cut: EvidenceCutId,
    used: ReadSetRef,
    prod_access: ReadSetRef,
    unit: UnitRef,
    space: SpatialSupport,
) -> DeriveRequest<i64> {
    let support = Support::new(
        space,
        PeriodRef::from_digest(h(11)),
        PopulationRef::from_digest(h(12)),
    );
    DeriveRequest {
        scope: ScopeKey::new(
            EstimandRef::from_digest(h(2)),
            support,
            VintageRef::from_digest(h(13)),
            RoleBinding::NotEvidenceForFitOrScore,
        ),
        plane: Plane::Belief,
        clocks: default_clocks(1_700_000_000_000, 50),
        unit,
        additivity: Additivity::Extensive {
            measure: MeasureRef::from_digest(h(61)),
        },
        knowledge: KnowledgeState::Identified(IdentificationRef::from_digest(h(63))),
        availability: Availability::Current,
        value: ClaimValue::Exact(100),
        provenance: Provenance::new(
            parents.iter().map(|p| p.id()).collect(),
            Vec::new(),
            Some(RecipeRef::from_digest(h(69))),
            cut,
            used,
            prod_access,
            Vec::new(),
        ),
        access: AccessScopeRef::from_digest(h(65)),
        authority: AttestationRef::from_digest(h(66)),
        decision_facing: false,
        uncertainty: Vec::new(),
        calibration: CalibrationStatus::Unearned,
        checks: Vec::new(),
        validity_domain: ValidityDomainRef::from_digest(h(67)),
        guards: GuardReceiptSet::default(),
        refusal_codes: Vec::new(),
        supersedes: None,
        scope_qualification: None,
    }
}

fn county_aggregate_space(seed: u8) -> SpatialSupport {
    SpatialSupport::Aggregate(AggregateRef::from_digest(h(seed)))
}

/// Test 1 (`claim_id_deterministic`): constructing the same body twice produces
/// byte-equal canonical bytes and equal `ClaimId`; flipping ANY ONE of the 22
/// fields yields a different `ClaimId` (or fails canonical ID verification for
/// field 22, `id` itself).
#[test]
fn claim_id_deterministic() {
    let (mut reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let base_req = base_leaf_request(cut, used, prod_access, src_a);
    let c1 = Claim::source_leaf(base_req.clone(), &reader).expect("construct base claim 1");
    let c2 = Claim::source_leaf(base_req.clone(), &reader).expect("construct base claim 2");
    assert_eq!(c1.canonical().body(), c2.canonical().body());
    assert_eq!(c1.id(), c2.id());
    c1.verify_id().expect("base claim verifies its own id");

    // Flip each of the 21 body fields one at a time and assert a distinct ClaimId.
    let mut mutations: Vec<(&'static str, Claim<i64>)> = Vec::new();

    // Field 1: scope
    let mut r = base_req.clone();
    r.scope = default_scope(201);
    reader
        .estimand_abouts
        .insert(EstimandRef::from_digest(h(201)), About::Record);
    mutations.push(("scope", Claim::source_leaf(r, &reader).unwrap()));

    // Field 2: plane
    let mut r = base_req.clone();
    r.plane = Plane::Belief;
    mutations.push(("plane", Claim::source_leaf(r, &reader).unwrap()));

    // Field 3: clocks
    let mut r = base_req.clone();
    r.clocks = default_clocks(1_700_000_000_500, 50);
    mutations.push(("clocks", Claim::source_leaf(r, &reader).unwrap()));

    // Field 4: unit
    let mut r = base_req.clone();
    r.unit = UnitRef::from_digest(h(202));
    mutations.push(("unit", Claim::source_leaf(r, &reader).unwrap()));

    // Field 5: additivity
    let mut r = base_req.clone();
    r.additivity = Additivity::NonAdditive;
    mutations.push(("additivity", Claim::source_leaf(r, &reader).unwrap()));

    // Field 6: class
    let mut r = base_req.clone();
    r.class = EvidenceClass::Reported;
    mutations.push(("class", Claim::source_leaf(r, &reader).unwrap()));

    // Field 7: colour
    let mut r = base_req.clone();
    r.colour = EvidenceColour::Estimated;
    mutations.push(("colour", Claim::source_leaf(r, &reader).unwrap()));

    // Field 8: knowledge
    let mut r = base_req.clone();
    r.knowledge = KnowledgeState::Bounded(BoundWitnessRef::from_digest(h(203)));
    mutations.push(("knowledge", Claim::source_leaf(r, &reader).unwrap()));

    // Field 9: availability
    let mut r = base_req.clone();
    r.availability = Availability::Stale;
    mutations.push(("availability", Claim::source_leaf(r, &reader).unwrap()));

    // Field 10: value
    let mut r = base_req.clone();
    r.value = ClaimValue::Exact(43);
    mutations.push(("value", Claim::source_leaf(r, &reader).unwrap()));

    // Field 11: provenance
    let mut r = base_req.clone();
    r.provenance = Provenance::new(
        Vec::new(),
        vec![src_a],
        Some(RecipeRef::from_digest(h(204))),
        cut,
        used,
        prod_access,
        vec![WitnessRef::from_digest(h(205))],
    );
    mutations.push(("provenance", Claim::source_leaf(r, &reader).unwrap()));

    // Field 12: licence (via declared_taint)
    let mut r = base_req.clone();
    let mut attrs = BTreeSet::new();
    attrs.insert(AttributionId::new(h(206)));
    r.declared_taint = Taint::new(attrs, false, BTreeSet::new());
    mutations.push(("licence", Claim::source_leaf(r, &reader).unwrap()));

    // Field 13: access
    let mut r = base_req.clone();
    r.access = AccessScopeRef::from_digest(h(207));
    mutations.push(("access", Claim::source_leaf(r, &reader).unwrap()));

    // Field 14: authority
    let mut r = base_req.clone();
    r.authority = AttestationRef::from_digest(h(208));
    mutations.push(("authority", Claim::source_leaf(r, &reader).unwrap()));

    // Field 15: uncertainty
    let mut r = base_req.clone();
    r.uncertainty = vec![UuTerm::flip_margin(FlipWitnessRef::from_digest(h(209)))];
    mutations.push(("uncertainty", Claim::source_leaf(r, &reader).unwrap()));

    // Field 16: calibration
    let mut r = base_req.clone();
    r.calibration = CalibrationStatus::Descriptive {
        scores: ScoreReceiptRef::from_digest(h(210)),
    };
    mutations.push(("calibration", Claim::source_leaf(r, &reader).unwrap()));

    // Field 17: checks
    let mut r = base_req.clone();
    r.checks = vec![CheckReceiptRef::new(h(211))];
    mutations.push(("checks", Claim::source_leaf(r, &reader).unwrap()));

    // Field 18: validity_domain
    let mut r = base_req.clone();
    r.validity_domain = ValidityDomainRef::from_digest(h(212));
    mutations.push(("validity_domain", Claim::source_leaf(r, &reader).unwrap()));

    // Field 19: guards
    let mut r = base_req.clone();
    r.guards = GuardReceiptSet::new(vec![GuardWitness::new(
        GuardId::from_digest(h(213)),
        GuardRevisionRef::from_digest(h(214)),
        h(215),
        None,
    )]);
    mutations.push(("guards", Claim::source_leaf(r, &reader).unwrap()));

    // Field 20: refusal_codes
    let mut r = base_req.clone();
    r.refusal_codes = vec![RefusalCode::from_registered(201).expect("RC-201 registered")];
    mutations.push(("refusal_codes", Claim::source_leaf(r, &reader).unwrap()));

    // Field 21: supersedes
    let mut r = base_req.clone();
    r.supersedes = Some(c1.id());
    mutations.push(("supersedes", Claim::source_leaf(r, &reader).unwrap()));

    assert_eq!(mutations.len(), 21);
    let mut all_ids = BTreeSet::new();
    all_ids.insert(c1.id());
    for (field_name, mutated) in &mutations {
        assert_ne!(
            mutated.id(),
            c1.id(),
            "flipping field `{field_name}` must change ClaimId"
        );
        assert!(
            all_ids.insert(mutated.id()),
            "field `{field_name}` collided with another mutated ClaimId"
        );
    }

    // Field 22: `id` itself — tampering `id` in CanonicalClaim JSON fails digest verification (RC-525).
    let tampered_json = serde_json::json!({
        "id": ClaimId::from_digest(h(255)),
        "body": c1.canonical().body(),
    });
    let tampered: CanonicalClaim =
        serde_json::from_value(tampered_json).expect("deserialize tampered canonical claim");
    let err = tampered
        .verify_digest()
        .expect_err("tampered ClaimId must fail verification");
    assert_eq!(
        err.code().map(RefusalCode::raw),
        Some(ROW_DIGEST_FAILURE_CODE)
    );
    eprintln!(
        "[test 1 claim_id_deterministic] verified determinism + all 22 fields change ClaimId / fail verification"
    );
}

/// Test 2 (`body_immutable_supersedes_only`): runtime revision check showing a
/// correction carries `supersedes: Some(old.id())`, receives a distinct `ClaimId`,
/// and leaves `old` byte-identical. (No-&mut compile-fail check lives in doctests.)
#[test]
fn body_immutable_supersedes_only() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let req1 = base_leaf_request(cut, used, prod_access, src_a);
    let old = Claim::source_leaf(req1.clone(), &reader).expect("construct original claim");
    let old_bytes_before = old.canonical().body().to_vec();
    let old_id_before = old.id();

    let mut req2 = req1;
    req2.value = ClaimValue::Exact(99);
    req2.supersedes = Some(old.id());
    let revised = Claim::source_leaf(req2, &reader).expect("construct superseding claim");

    assert_eq!(revised.supersedes(), Some(old_id_before));
    assert_ne!(revised.id(), old_id_before);
    assert_eq!(old.id(), old_id_before);
    assert_eq!(old.canonical().body(), old_bytes_before.as_slice());
    eprintln!(
        "[test 2 body_immutable_supersedes_only] old={} unchanged; revised={} supersedes old",
        old.id().digest(),
        revised.id().digest()
    );
}

/// Test 7 (`refused_has_no_number`): a `ClaimValue::Refused(RC-202)` has no
/// numeric payload in its canonical body, `proj::encode` sets zero numeric
/// presence bits, and carries `RC-202`.
#[test]
fn refused_has_no_number() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let row_202 =
        refusal::row(RefusalCode::from_registered(ROW_UNSUPPORTED_SHARED_TRACK_CODE).unwrap())
            .expect("RC-202 in compiled catalogue");
    let refusal_202 = build_registered_refusal(
        row_202,
        "shared track attribution unsupported on segment S-7",
        "frr-claim::shared_track",
    );

    let mut req = base_leaf_request(cut, used, prod_access, src_a);
    req.value = ClaimValue::Refused(refusal_202);
    let claim = Claim::source_leaf(req, &reader).expect("construct refused claim");

    assert!(claim.refusal_codes().contains(&row_202.code));
    assert!(matches!(claim.value(), ClaimValue::Refused(r) if r.code == row_202.code));

    let shape = proj::encode(&claim);
    proj::conforms(&shape).expect("Refused FixedShape must conform");
    assert!(!shape.presence().has_any_numeric());
    assert!(shape.point().is_none());
    assert!(shape.interval_lo().is_none());
    assert!(shape.interval_hi().is_none());
    assert!(shape.quantiles().is_empty());
    assert!(shape.summary().is_none());
    assert_eq!(shape.refusal_code(), Some(row_202.code));
    eprintln!(
        "[test 7 refused_has_no_number] RC-202 refused claim carries code with zero numeric bits (mask=0x{:x})",
        shape.presence().bits()
    );
}

/// Test 8 (`world_claim_not_verified`): an `About::World` Claim with colour
/// `Verified` is refused with CV-6 wording; the identical Claim with
/// `About::Record` constructs cleanly.
#[test]
fn world_claim_not_verified() {
    let (mut reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let world_est = EstimandRef::from_digest(h(80));
    let record_est = EstimandRef::from_digest(h(81));
    reader.estimand_abouts.insert(world_est, About::World);
    reader.estimand_abouts.insert(record_est, About::Record);

    let mut world_req = base_leaf_request(cut, used, prod_access, src_a);
    world_req.scope = default_scope(80);
    world_req.colour = EvidenceColour::Verified {
        witness: VerificationRef::from_digest(h(82)),
    };
    let err = Claim::source_leaf(world_req.clone(), &reader)
        .expect_err("About::World claim with Verified colour must be refused");
    assert!(
        err.cv6_note().is_some(),
        "expected CV-6 refusal, got {err:?}"
    );

    // About::World with Validated is admissible.
    let mut world_validated = world_req.clone();
    world_validated.colour = EvidenceColour::Validated {
        receipt: QualificationRef::from_digest(h(83)),
    };
    let ok_world = Claim::source_leaf(world_validated, &reader)
        .expect("About::World claim with Validated colour constructs");
    assert!(matches!(
        ok_world.colour(),
        EvidenceColour::Validated { .. }
    ));

    // Same Verified claim with About::Record constructs cleanly.
    let mut record_req = world_req;
    record_req.scope = default_scope(81);
    let ok_rec = Claim::source_leaf(record_req, &reader)
        .expect("About::Record claim with Verified colour constructs");
    assert!(matches!(ok_rec.colour(), EvidenceColour::Verified { .. }));
    eprintln!(
        "[test 8 world_claim_not_verified] About::World Verified refused ({err}); About::Record Verified ok"
    );
}

/// Test 11 (`identifiability_crosswalk`): verifies the fixed §21 -> §8.2
/// crosswalk across `Identified`, `Partial` (with and without a registered
/// prior), `Unidentified` (retaining `equivalent_pair`), and `Unresolved`
/// (retaining any checked outer bound).
#[test]
fn identifiability_crosswalk() {
    let cert = IdentificationRef::from_digest(h(110));
    let c_id = IdentifiabilityCrosswalk::from_verdict(IdentifiabilityVerdict::Identified {
        certificate: cert,
    });
    assert_eq!(c_id.knowledge(), KnowledgeState::Identified(cert));

    let bound_w = BoundWitnessRef::from_digest(h(111));
    let c_partial_no_prior =
        IdentifiabilityCrosswalk::from_verdict(IdentifiabilityVerdict::Partial {
            witness: bound_w,
            registered_prior: None,
        });
    assert_eq!(
        c_partial_no_prior.knowledge(),
        KnowledgeState::Bounded(bound_w)
    );
    assert_eq!(c_partial_no_prior.outer_bound(), Some(bound_w));

    let prior = PriorSensitivityRef::from_digest(h(112));
    let c_partial_prior = IdentifiabilityCrosswalk::from_verdict(IdentifiabilityVerdict::Partial {
        witness: bound_w,
        registered_prior: Some(prior),
    });
    assert_eq!(
        c_partial_prior.knowledge(),
        KnowledgeState::PriorAssisted(prior)
    );
    assert_eq!(c_partial_prior.outer_bound(), Some(bound_w));

    let fail_ref = IdentificationFailureRef::from_digest(h(113));
    let pair = (h(114), h(115));
    let c_unid = IdentifiabilityCrosswalk::from_verdict(IdentifiabilityVerdict::Unidentified {
        failure: fail_ref,
        equivalent_pair: pair,
    });
    assert_eq!(c_unid.knowledge(), KnowledgeState::Unidentified(fail_ref));
    assert_eq!(c_unid.equivalent_pair(), Some(pair));

    let search = IdentificationSearchRef::from_digest(h(116));
    let c_unres = IdentifiabilityCrosswalk::from_verdict(IdentifiabilityVerdict::Unresolved {
        search,
        outer_bound: Some(bound_w),
    });
    assert_eq!(c_unres.knowledge(), KnowledgeState::Unresolved(search));
    assert_eq!(c_unres.outer_bound(), Some(bound_w));
    eprintln!(
        "[test 11 identifiability_crosswalk] all 5 crosswalk mappings verified with witnesses retained"
    );
}

/// Test 12 (`projected_keeps_basis_and_rule`): a `ClaimValue::Projected` keeps
/// `policy` and `basis`, and `proj::encode` fills the point slot and records
/// the projection rule.
#[test]
fn projected_keeps_basis_and_rule() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let basis_claim =
        Claim::source_leaf(base_leaf_request(cut, used, prod_access, src_a), &reader).unwrap();
    let policy = ProjectionRuleRef::from_digest(h(120));

    let mut req = base_leaf_request(cut, used, prod_access, src_a);
    req.value = ClaimValue::Projected {
        value: 77,
        policy,
        basis: basis_claim.id(),
    };
    let projected = Claim::source_leaf(req, &reader).expect("construct projected claim");

    match projected.value() {
        ClaimValue::Projected {
            value,
            policy: p,
            basis,
        } => {
            assert_eq!(*value, 77);
            assert_eq!(*p, policy);
            assert_eq!(*basis, basis_claim.id());
        }
        other => panic!("expected Projected, got {other:?}"),
    }

    let shape = proj::encode(&projected);
    proj::conforms(&shape).expect("Projected shape must conform");
    assert!(shape.presence().has(PresenceMask::BIT_POINT));
    assert!(shape.presence().has(PresenceMask::BIT_PROJECTION_RULE));
    assert_eq!(shape.point(), Some(77));
    assert_eq!(shape.projection_rule(), Some(policy));
    eprintln!(
        "[test 12 projected_keeps_basis_and_rule] Projected keeps policy & basis and encodes point+rule"
    );
}

/// Test 13 (`quantity_basis_mismatch_150`): deriving a sum over `kg` and `t·km`
/// inputs fails with refusal row `"Incompatible quantity basis"` (`RC-150`).
#[test]
fn quantity_basis_mismatch_150() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let unit_kg = UnitRef::from_digest(Blake3::hash(b"unit:kg"));
    let unit_tkm = UnitRef::from_digest(Blake3::hash(b"unit:ton_km"));

    let mut r_kg = base_leaf_request(cut, used, prod_access, src_a);
    r_kg.unit = unit_kg;
    let c_kg = Claim::source_leaf(r_kg, &reader).unwrap();

    let mut r_tkm = base_leaf_request(cut, used, prod_access, src_a);
    r_tkm.unit = unit_tkm;
    r_tkm.additivity = Additivity::Extensive {
        measure: MeasureRef::from_digest(h(131)),
    };
    let c_tkm = Claim::source_leaf(r_tkm, &reader).unwrap();

    let derive_req = base_derive_request(
        &[&c_kg, &c_tkm],
        cut,
        used,
        prod_access,
        unit_kg,
        *c_kg.scope().support().space(),
    );
    let err = Claim::derive(derive_req, &[&c_kg, &c_tkm], &reader)
        .expect_err("combining kg and t·km must refuse with RC-150");
    assert_eq!(err.row_name(), Some(ROW_INCOMPATIBLE_QUANTITY_BASIS));
    let row = err.row().expect("RC-150 row present in compiled catalogue");
    assert!(
        row.meaning.starts_with(ROW_INCOMPATIBLE_QUANTITY_BASIS),
        "unexpected row meaning: {}",
        row.meaning
    );
    assert_eq!(row.code.raw(), 150);
    assert_eq!(row.exit, Some(refusal::ExitCode(3)));
    eprintln!("[test 13 quantity_basis_mismatch_150] refused cleanly: {err}");
}

/// Test 14 (`support_operation_invalid_151`): deriving a county aggregate from
/// a span set with no registered membership basis fails with refusal row
/// `"Invalid support operation"` (`RC-151`).
#[test]
fn support_operation_invalid_151() {
    let (mut reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    reader.admit_all_supports = false;

    let mut r_span = base_leaf_request(cut, used, prod_access, src_a);
    let span_support = Support::new(
        SpatialSupport::Spans(SpanSetVersionRef::from_digest(h(140))),
        r_span.scope.support().target_period(),
        r_span.scope.support().population(),
    );
    r_span.scope = frr_claim::scope::ScopeKey::new(
        r_span.scope.estimand(),
        span_support,
        r_span.scope.vintage(),
        *r_span.scope.role(),
    );
    let c_span = Claim::source_leaf(r_span, &reader).unwrap();

    let county = county_aggregate_space(141);
    let derive_req = base_derive_request(&[&c_span], cut, used, prod_access, c_span.unit(), county);
    let err = Claim::derive(derive_req, &[&c_span], &reader)
        .expect_err("county aggregate without membership basis must fail with RC-151");
    assert_eq!(err.row_name(), Some(ROW_INVALID_SUPPORT_OPERATION));
    let row = err.row().expect("RC-151 row present in compiled catalogue");
    assert!(row.meaning.starts_with(ROW_INVALID_SUPPORT_OPERATION));
    assert_eq!(row.code.raw(), 151);
    assert_eq!(row.exit, Some(refusal::ExitCode(3)));

    // Control: once the county membership basis is admitted, derivation succeeds.
    reader.admitted_support_targets.insert(county);
    let ok_req = base_derive_request(&[&c_span], cut, used, prod_access, c_span.unit(), county);
    let derived =
        Claim::derive(ok_req, &[&c_span], &reader).expect("admitted county aggregate succeeds");
    assert_eq!(derived.class(), EvidenceClass::Derived);
    eprintln!(
        "[test 14 support_operation_invalid_151] unadmitted refused ({err}); admitted control ok"
    );
}

/// Test 15 (`digest_mismatch_rc525` and `stale_anchor_rc608`): an input whose
/// recomputed digest differs fails with `RC-525` (exit 8); an anchor older than
/// the resolved cut's anchor fails with `RC-608` (exit 6).
#[test]
fn digest_mismatch_rc525_and_stale_anchor_rc608() {
    // 1. Digest mismatch -> RC-525.
    let (mut reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    reader.recomputed_digests.insert(src_a, h(250));
    let req = base_leaf_request(cut, used, prod_access, src_a);
    let err_525 = Claim::source_leaf(req, &reader)
        .expect_err("mismatched source digest must fail with RC-525");
    assert_eq!(
        err_525.code().map(RefusalCode::raw),
        Some(ROW_DIGEST_FAILURE_CODE)
    );
    assert_eq!(
        err_525.row().and_then(|r| r.exit),
        Some(refusal::ExitCode(8))
    );

    // 2. Stale anchor -> RC-608.
    let (mut reader2, cut2, used2, prod_access2, src_a2) = MemoryEvidenceReader::standard();
    let stale_anchor = AnchorRef::from_digest(h(51));
    reader2
        .anchor_times
        .insert(stale_anchor, UtcMillis::new(1_699_999_000_000));
    let mut stale_req = base_leaf_request(cut2, used2, prod_access2, src_a2);
    stale_req.clocks = default_clocks(1_700_000_000_000, 51);
    let err_608 = Claim::source_leaf(stale_req, &reader2)
        .expect_err("anchor older than resolved cut must fail with RC-608");
    assert_eq!(
        err_608.code().map(RefusalCode::raw),
        Some(ROW_STALE_ANCHOR_CODE)
    );
    assert_eq!(
        err_608.row().and_then(|r| r.exit),
        Some(refusal::ExitCode(6))
    );

    // 3. Page anchor helper -> RC-616 (exit 6).
    let err_616 = Claim::<i64>::stale_page_anchor_refusal("cursor expired");
    assert_eq!(err_616.code().map(RefusalCode::raw), Some(616));
    assert_eq!(
        err_616.row().and_then(|r| r.exit),
        Some(refusal::ExitCode(6))
    );
    eprintln!("[test 15] RC-525 ({err_525}), RC-608 ({err_608}), RC-616 ({err_616}) verified");
}

/// Test 18 (`checked_levels`): `CoverageLevel` rejects `0` and `1`;
/// `Probability` rejects `-0.01` and `1.01`.
#[test]
fn checked_levels() {
    assert!(CoverageLevel::from_decimal_str("0").is_err());
    assert!(CoverageLevel::from_decimal_str("0.0").is_err());
    assert!(CoverageLevel::from_decimal_str("1").is_err());
    assert!(CoverageLevel::from_decimal_str("1.0").is_err());
    assert!(CoverageLevel::from_decimal_str("-0.1").is_err());
    assert!(CoverageLevel::from_decimal_str("1.5").is_err());
    assert!(CoverageLevel::from_ratio(0, 100).is_err());
    assert!(CoverageLevel::from_ratio(100, 100).is_err());
    assert!(CoverageLevel::from_ppm(0).is_err());
    assert!(CoverageLevel::from_ppm(1_000_000).is_err());
    assert_eq!(
        CoverageLevel::from_decimal_str("0.80").unwrap().ppm(),
        800_000
    );
    assert_eq!(
        CoverageLevel::from_decimal_str("0.95").unwrap().ppm(),
        950_000
    );
    assert_eq!(CoverageLevel::from_ratio(19, 20).unwrap().ppm(), 950_000);

    assert!(Probability::from_decimal_str("-0.01").is_err());
    assert!(Probability::from_decimal_str("1.01").is_err());
    assert!(Probability::from_ratio(-1, 100).is_err());
    assert!(Probability::from_ratio(101, 100).is_err());
    assert!(Probability::from_ppm(1_000_001).is_err());
    assert!(Probability::from_decimal_str("NaN").is_err());
    assert_eq!(
        Probability::from_decimal_str("0").unwrap(),
        Probability::ZERO
    );
    assert_eq!(
        Probability::from_decimal_str("1").unwrap(),
        Probability::ONE
    );
    assert_eq!(
        Probability::from_decimal_str("0.25").unwrap().ppm(),
        250_000
    );
    assert_eq!(Probability::from_ratio(1, 4).unwrap().ppm(), 250_000);

    // Also confirm GaugeEnvelope defaults to Reality::NoClaim (CF-05).
    let env = GaugeEnvelope::new(
        Mode::Replay,
        AnchorRef::from_digest(h(1)),
        None,
        vec![],
        None,
    );
    assert_eq!(env.reality(), &Reality::NoClaim);
    eprintln!("[test 18 checked_levels] CoverageLevel (0,1) and Probability [0,1] bounds verified");
}

/// Test 19 (`isa_stable_ids`): a fixed deterministic corpus of 12 Claims across
/// all `ClaimValue` variants yields fixed ISA-independent BLAKE3 `ClaimId`s
/// identical across `x86_64` and `aarch64`.
#[test]
fn isa_stable_ids() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let row_201 = refusal::row(RefusalCode::from_registered(201).unwrap()).unwrap();
    let base = base_leaf_request(cut, used, prod_access, src_a);

    let sensitivity = IntervalKind::CertifiedEnclosure {
        region: RegionSemantics::Sensitivity(SensitivityDomain::new(
            DomainRule::Registered {
                spec: ScenarioSpecRef::from_digest(h(190)),
            },
            frr_claim::scope::MethodCardId::from_digest(h(191)),
        )),
    };
    let credible = IntervalKind::Credible(CoverageLevel::from_ppm(800_000).unwrap());

    let mut corpus: Vec<Claim<i64>> = Vec::with_capacity(12);
    // 1. Exact(0)
    let mut r = base.clone();
    r.value = ClaimValue::Exact(0);
    corpus.push(Claim::source_leaf(r, &reader).unwrap());
    // 2. Exact(-1_000_000_000_000)
    let mut r = base.clone();
    r.value = ClaimValue::Exact(-1_000_000_000_000);
    corpus.push(Claim::source_leaf(r, &reader).unwrap());
    // 3. Exact(i64::MAX)
    let mut r = base.clone();
    r.value = ClaimValue::Exact(i64::MAX);
    corpus.push(Claim::source_leaf(r, &reader).unwrap());
    // 4. Interval (CertifiedEnclosure / Sensitivity)
    let mut r = base.clone();
    r.value = ClaimValue::Interval {
        ends: Bounds::new(Bound::Closed(10), Bound::Closed(20)).unwrap(),
        kind: sensitivity,
    };
    corpus.push(Claim::source_leaf(r, &reader).unwrap());
    // 5. Interval (Credible 0.80)
    let mut r = base.clone();
    r.value = ClaimValue::Interval {
        ends: Bounds::new(Bound::Closed(10), Bound::Closed(20)).unwrap(),
        kind: credible,
    };
    corpus.push(Claim::source_leaf(r, &reader).unwrap());
    // 6. Quantiles {0.1, 0.5, 0.9}
    let mut r = base.clone();
    r.value = ClaimValue::Quantiles(vec![
        (CoverageLevel::from_ppm(100_000).unwrap(), 10),
        (CoverageLevel::from_ppm(500_000).unwrap(), 50),
        (CoverageLevel::from_ppm(900_000).unwrap(), 90),
    ]);
    corpus.push(Claim::source_leaf(r, &reader).unwrap());
    // 7. Distribution
    let mut r = base.clone();
    r.value = ClaimValue::Distribution(DistributionRef::from_digest(h(192)));
    corpus.push(Claim::source_leaf(r, &reader).unwrap());
    // 8. Ensemble
    let mut r = base.clone();
    r.value = ClaimValue::Ensemble {
        index: RealizationSpaceRef::from_digest(h(193)),
        artifact: h(194),
    };
    corpus.push(Claim::source_leaf(r, &reader).unwrap());
    // 9. Category
    let mut r = base.clone();
    r.value = ClaimValue::Category(CategoryRef::from_digest(h(195)));
    corpus.push(Claim::source_leaf(r, &reader).unwrap());
    // 10. Projected
    let mut r = base.clone();
    r.value = ClaimValue::Projected {
        value: 55,
        policy: ProjectionRuleRef::from_digest(h(196)),
        basis: corpus[0].id(),
    };
    corpus.push(Claim::source_leaf(r, &reader).unwrap());
    // 11. StateOnly
    let mut r = base.clone();
    r.value = ClaimValue::StateOnly;
    corpus.push(Claim::source_leaf(r, &reader).unwrap());
    // 12. Refused(RC-201)
    let mut r = base.clone();
    r.value = ClaimValue::Refused(build_registered_refusal(
        row_201,
        "unidentified functional",
        "frr-claim::identifiability",
    ));
    corpus.push(Claim::source_leaf(r, &reader).unwrap());

    // Exact x86_64 BLAKE3 ClaimIds pinned so both x86_64 and aarch64 assert
    // bit-for-bit identical canonical ClaimId derivation (BD-0019.2 test 19).
    let expected_x86_64_ids: [&str; 12] = [
        "ec7468762c2392cad2a11f253c66746ea291b1f890722e9777b7771d84df61c0",
        "837c2cc9f488c1d34195e6efbdc70fac7b54f9af638bad107b28aa6ca5f9049f",
        "16e43c433de1cac2a0e66718b549bc16fe616f2819a791e7961642c7f04a8c43",
        "614878eba68cedf9541815a8e30d67182c8c6b33c69d41029dda775abf45d9f3",
        "5459e890b3dd2929b8d45006056f1182d4351afc6f93b476e81e7369990446fe",
        "691b2b9442a56c2490e684afff2b9e86e21cb37b0f95dae820fe8c0a31e84c29",
        "8d641089b0eb7dd1602d616fe2bdce5fcf936aa4a881691791694a73b7e1483e",
        "a2c62f4772a57b73b92b225e59bfc5fd503436b0c77ac91ca4843f0cc90d0596",
        "16dd49d736caf13767160c26d79f878b96f23fd38c7282ee7d663650d1836485",
        "4fa83169e13aa4d7768bebf1b9243901a66e25b27dd3b363c5479b464c875cfb",
        "8b230cef9686871cf6145024b105bd01e919083b5552fb12fe04c4a46d0cdbca",
        "2fb27c3cc8891bc76e818e0ac6c75dd950c4a20b610118b5f2c93dc53b6d7046",
    ];

    assert_eq!(corpus.len(), 12);
    let mut unique = BTreeSet::new();
    for (idx, claim) in corpus.iter().enumerate() {
        claim
            .verify_id()
            .expect("claim id matches canonical BLAKE3");
        let recomputed = ClaimId::from_digest(Blake3::hash(claim.canonical().body()));
        assert_eq!(claim.id(), recomputed, "corpus[{idx}] id mismatch");
        assert_eq!(
            claim.id().digest().to_string(),
            expected_x86_64_ids[idx],
            "corpus[{idx}] diverged from x86_64 reference ClaimId on arch={}",
            std::env::consts::ARCH
        );
        assert!(unique.insert(claim.id()), "corpus[{idx}] collided");
        // Verify JSON round-trip preserves exact canonical bytes & ClaimId.
        let json = serde_json::to_string(claim).expect("serialize claim");
        let back: Claim<i64> = serde_json::from_str(&json).expect("deserialize claim");
        assert_eq!(back.id(), claim.id());
        assert_eq!(back.canonical().body(), claim.canonical().body());
        eprintln!("[test 19 corpus[{idx:02}]] id={}", claim.id().digest());
    }
}

/// BD-0021.1: the derivation constructor applies NL-5 (a required `Stale` parent survives into the
/// output) and NL-4 (a parent's qualification receipt never propagates to the derived Claim).
#[test]
fn derive_applies_nl4_nl5() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let receipt = QualificationRef::new(h(250), 1);
    let mut leaf = base_leaf_request(cut, used, prod_access, src_a);
    leaf.availability = Availability::Stale;
    leaf.calibration = CalibrationStatus::Qualified { receipt };
    let parent = Claim::source_leaf(leaf, &reader).expect("stale qualified leaf");
    let space = *parent.scope().support().space();
    let mut req = base_derive_request(&[&parent], cut, used, prod_access, parent.unit(), space);
    req.availability = Availability::Current;
    req.calibration = CalibrationStatus::Qualified { receipt };
    let derived = Claim::derive(req, &[&parent], &reader).expect("derivation over a stale parent");
    assert_eq!(
        derived.availability(),
        Availability::Stale,
        "NL-5: the stale dependency survives"
    );
    assert_eq!(
        derived.calibration(),
        CalibrationStatus::Unearned,
        "NL-4: the parent's receipt does not propagate"
    );

    // Control: a current, unqualified parent leaves the requested labels alone.
    let fresh =
        Claim::source_leaf(base_leaf_request(cut, used, prod_access, src_a), &reader).unwrap();
    let ok = base_derive_request(
        &[&fresh],
        cut,
        used,
        prod_access,
        fresh.unit(),
        *fresh.scope().support().space(),
    );
    assert_eq!(
        Claim::derive(ok, &[&fresh], &reader)
            .unwrap()
            .availability(),
        Availability::Current
    );
}

/// A declared parent that never entered the closure would escape both the
/// inherited licence and the evidence-colour calculation.
#[test]
fn derive_binds_the_complete_parent_list() {
    let (reader, cut, used, access, src) = MemoryEvidenceReader::standard();
    let leaf = base_leaf_request(cut, used, access, src);
    let a = Claim::source_leaf(leaf.clone(), &reader).unwrap();
    let mut other = leaf;
    other.value = ClaimValue::Exact(43);
    let b = Claim::source_leaf(other, &reader).unwrap();
    let request = |parents: &[&Claim<i64>]| {
        base_derive_request(
            parents,
            cut,
            used,
            access,
            a.unit(),
            *a.scope().support().space(),
        )
    };
    for ids in [vec![&a, &b], vec![&a, &a], vec![&b]] {
        let err = Claim::derive(request(&ids), &[&a], &reader).unwrap_err();
        assert_eq!(
            err.row_name(),
            Some(frr_claim::ROW_INFORMATION_CUT_INELIGIBLE)
        );
    }
    let implicit = Claim::derive(request(&[]), &[&a], &reader).unwrap();
    assert_eq!(implicit.provenance().parents(), &[a.id()]);
    let explicit = Claim::derive(request(&[&b, &a]), &[&a, &b], &reader).unwrap();
    assert_eq!(explicit.provenance().parents(), &[b.id(), a.id()]);
    let mut body = serde_json::to_value(&a).unwrap();
    body["id"] = serde_json::to_value(b.id()).unwrap();
    let substituted: Claim<i64> = serde_json::from_value(body).unwrap();
    let err = Claim::derive(request(&[&b]), &[&substituted], &reader).unwrap_err();
    assert_eq!(err.code().unwrap().raw(), ROW_DIGEST_FAILURE_CODE);
    eprintln!("only the supplied parents enter the closure, each with a verified body");
}

/// County fuel to freight work changes the unit. It can be an uncertain
/// estimate on the same cohort, never an exact sum or a lane upgrade.
#[test]
fn scale_estimate_preserves_parent_restrictions() {
    let (mut reader, cut, used, access, src) = MemoryEvidenceReader::standard();
    let mut leaf = base_leaf_request(cut, used, access, src);
    leaf.declared_taint = Taint::new(BTreeSet::new(), true, BTreeSet::new());
    leaf.availability = Availability::Stale;
    let parent = Claim::source_leaf(leaf, &reader).unwrap();
    let mut q = base_derive_request(
        &[&parent],
        cut,
        used,
        access,
        UnitRef::from_digest(h(177)),
        *parent.scope().support().space(),
    );
    reader
        .estimand_abouts
        .insert(q.scope.estimand(), About::World);
    q.plane = parent.plane();
    q.knowledge = KnowledgeState::Bounded(BoundWitnessRef::from_digest(h(181)));
    q.value = ClaimValue::Interval {
        ends: Bounds::new(Bound::Closed(8), Bound::Closed(12)).unwrap(),
        kind: IntervalKind::FeasibleSet {
            region: RegionSemantics::Sensitivity(SensitivityDomain::new(
                DomainRule::Registered {
                    spec: ScenarioSpecRef::from_digest(h(180)),
                },
                frr_claim::scope::MethodCardId::from_digest(h(179)),
            )),
        },
    };
    let apply = |request| Claim::estimate_from(request, &parent, &reader);
    assert_eq!(
        apply(q.clone()).unwrap_err().code().unwrap().raw(),
        151,
        "no scale witness"
    );
    q.provenance = Provenance::new(
        vec![parent.id()],
        vec![src],
        Some(RecipeRef::from_digest(h(69))),
        cut,
        used,
        access,
        vec![WitnessRef::from_digest(h(178))],
    );
    assert_eq!(
        Claim::derive(q.clone(), &[&parent], &reader)
            .unwrap_err()
            .code()
            .unwrap()
            .raw(),
        150
    );
    let estimate = apply(q.clone()).unwrap();
    estimate.verify_id().unwrap();
    assert_eq!(estimate.availability(), Availability::Stale);
    assert_eq!(estimate.class(), EvidenceClass::Estimated);
    assert_eq!(estimate.colour(), EvidenceColour::Estimated);
    assert!(estimate.licence().taint().share_alike());
    assert_eq!(estimate.provenance().parents(), &[parent.id()]);
    let mut wrong = q.clone();
    wrong.scope = ScopeKey::new(
        q.scope.estimand(),
        *q.scope.support(),
        VintageRef::from_digest(h(99)),
        *q.scope.role(),
    );
    assert_eq!(apply(wrong).unwrap_err().code().unwrap().raw(), 151);
    let mut qualified = q.clone();
    qualified.scope_qualification = Some(QualificationRef::from_digest(h(75)));
    assert_eq!(apply(qualified).unwrap_err().code().unwrap().raw(), 151);
    q.value = ClaimValue::Exact(10);
    assert_eq!(apply(q).unwrap_err().code().unwrap().raw(), 151);
    eprintln!(
        "estimated scale inherits ShareAlike and stale, exact or qualified conversions denied"
    );
}
