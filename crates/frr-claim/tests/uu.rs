//! BD-0019.2 Unknown-unknown (`UuTerm`) & `KILL-EPI-4` tests
//! (`crates/frr-claim/tests/uu.rs`): Tests 9 and 10.

mod common;

use common::{MemoryEvidenceReader, base_leaf_request, default_support, h};
use frr_claim::claim::Claim;
use frr_claim::scope::{FamilyRef, FlipWitnessRef, PopulationRef, RefClassRef, RobustnessRef};
use frr_claim::uu::{RefClassAudit, UuTerm};
use frr_claim::value::Probability;
use frr_core::time::SourceArtifactRef;

/// Test 9 (`uu_term_exactly_one_on_decision_facing`): a decision-facing Claim
/// with zero UU terms or two UU terms is refused; with one `FlipMargin` it
/// constructs; a non-decision Claim with zero UU terms constructs cleanly.
#[test]
fn uu_term_exactly_one_on_decision_facing() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();

    // 1. Decision-facing with zero terms -> refused.
    let mut r0 = base_leaf_request(cut, used, prod_access, src_a);
    r0.decision_facing = true;
    r0.uncertainty = Vec::new();
    let err0 = Claim::source_leaf(r0, &reader)
        .expect_err("decision-facing Claim with 0 UuTerms must be refused");
    assert!(err0.cv6_note().is_some());

    // 2. Decision-facing with two terms -> refused.
    let mut r2 = base_leaf_request(cut, used, prod_access, src_a);
    r2.decision_facing = true;
    r2.uncertainty = vec![
        UuTerm::flip_margin(FlipWitnessRef::from_digest(h(91))),
        UuTerm::decision_irrelevant(RobustnessRef::from_digest(h(92))),
    ];
    let err2 = Claim::source_leaf(r2, &reader)
        .expect_err("decision-facing Claim with 2 UuTerms must be refused");
    assert!(err2.cv6_note().is_some());

    // 3. Decision-facing with exactly one FlipMargin -> constructs.
    let mut r1 = base_leaf_request(cut, used, prod_access, src_a);
    r1.decision_facing = true;
    let flip = UuTerm::flip_margin(FlipWitnessRef::from_digest(h(93)));
    r1.uncertainty = vec![flip];
    let c1 = Claim::source_leaf(r1, &reader)
        .expect("decision-facing Claim with 1 FlipMargin constructs");
    assert_eq!(c1.uncertainty(), Some(&flip));

    // 4. Non-decision Claim with zero terms -> constructs.
    let mut r_non = base_leaf_request(cut, used, prod_access, src_a);
    r_non.decision_facing = false;
    r_non.uncertainty = Vec::new();
    let c_non =
        Claim::source_leaf(r_non, &reader).expect("non-decision Claim with 0 UuTerms constructs");
    assert_eq!(c_non.uncertainty(), None);
    eprintln!(
        "[test 9 uu_term_exactly_one_on_decision_facing] 0-term refused ({err0}); 2-term refused ({err2}); 1-term & non-decision ok"
    );
}

/// Test 10 (`kill_epi_4_unauditable_reference_class`): a `ReferenceClass` term
/// whose `RefClassRef` lacks a `denominator` for the decision's support is
/// refused under `KILL-EPI-4`, and the documented replacement path builds a
/// `FlipMargin` term with no probability rendered.
#[test]
fn kill_epi_4_unauditable_reference_class() {
    let (mut reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let basis = RefClassRef::from_digest(h(100));
    let support = default_support();
    let eps = Probability::from_decimal_str("0.05").unwrap();
    let family = FamilyRef::from_digest(h(101));

    // Audit record missing `denominator` for the decision's support.
    let missing_denom_audit = RefClassAudit::new(
        basis,
        support,
        Some(PopulationRef::from_digest(h(102))),
        Some(h(103)),
        None, // missing denominator!
        Some(SourceArtifactRef::from_digest(h(104))),
        Some(h(105)),
    );
    reader.ref_class_audits.insert(basis, missing_denom_audit);

    // 1. Checked UuTerm constructor refuses unauditable reference class.
    let ctor_err =
        UuTerm::reference_class(basis, eps, family, &support, Some(&missing_denom_audit))
            .expect_err("KILL-EPI-4 must refuse ReferenceClass missing denominator");
    assert!(
        ctor_err.to_string().contains("KILL-EPI-4") && ctor_err.to_string().contains("denominator"),
        "expected KILL-EPI-4 denominator error, got {ctor_err}"
    );

    // 2. Even if someone constructs the enum variant directly and hands it to
    //    Claim::source_leaf, the Claim constructor also enforces KILL-EPI-4.
    let mut bad_req = base_leaf_request(cut, used, prod_access, src_a);
    bad_req.decision_facing = true;
    bad_req.uncertainty = vec![UuTerm::ReferenceClass {
        basis,
        epsilon: eps,
        contamination: family,
    }];
    let claim_err = Claim::source_leaf(bad_req, &reader)
        .expect_err("Claim::source_leaf must also enforce KILL-EPI-4");
    assert!(claim_err.to_string().contains("KILL-EPI-4"));

    // 3. Documented KILL-EPI-4 replacement path: UuTerm::FlipMargin with NO probability rendered.
    let fallback = UuTerm::kill_epi_4_fallback_flip_margin(FlipWitnessRef::from_digest(h(106)));
    assert_eq!(fallback.rendered_probability(), None);
    let mut ok_req = base_leaf_request(cut, used, prod_access, src_a);
    ok_req.decision_facing = true;
    ok_req.uncertainty = vec![fallback];
    let ok_claim = Claim::source_leaf(ok_req, &reader)
        .expect("KILL-EPI-4 replacement FlipMargin constructs cleanly");
    assert_eq!(
        ok_claim
            .uncertainty()
            .and_then(UuTerm::rendered_probability),
        None
    );

    // 4. Positive control: once all 5 audit fields (including denominator) are
    //    present for the decision's support, ReferenceClass constructs cleanly.
    let complete_audit = RefClassAudit::new(
        basis,
        support,
        Some(PopulationRef::from_digest(h(102))),
        Some(h(103)),
        Some(h(107)),
        Some(SourceArtifactRef::from_digest(h(104))),
        Some(h(105)),
    );
    reader.ref_class_audits.insert(basis, complete_audit);
    let audited_term = UuTerm::reference_class(basis, eps, family, &support, Some(&complete_audit))
        .expect("fully audited ReferenceClass constructs");
    let mut audited_req = base_leaf_request(cut, used, prod_access, src_a);
    audited_req.decision_facing = true;
    audited_req.uncertainty = vec![audited_term];
    let audited_claim = Claim::source_leaf(audited_req, &reader)
        .expect("fully audited ReferenceClass Claim constructs");
    assert_eq!(
        audited_claim
            .uncertainty()
            .and_then(UuTerm::rendered_probability),
        Some(eps)
    );
    eprintln!(
        "[test 10 kill_epi_4_unauditable_reference_class] unauditable refused ({claim_err}); FlipMargin fallback renders None; fully audited control ok"
    );
}
