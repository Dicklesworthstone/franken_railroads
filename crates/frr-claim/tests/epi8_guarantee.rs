//! PO-EPI-8. The guarantee comes from the issued value and resolved evidence.
mod common;
mod epi8;
#[path = "support/qualification.rs"]
mod qualification;

use common::h;
use epi8::{claim, expected, fixture, leaf, rc620, vector};
use frr_claim::{promote::*, *};
use frr_core::exposure::ExposureClaimKind;
use qualification::{Case, head};

#[test]
fn interval_coerced_to_point_fails() {
    let enclosure = vector("sensitivity");
    let mut planted = serde_json::to_value(&enclosure).unwrap();
    // Keep the mask consistent. A mask-only checker would accept this midpoint.
    planted["point"] = 11.into();
    planted["presence"] = (enclosure.presence().bits() | PresenceMask::BIT_POINT).into();
    let point: FixedShape = serde_json::from_value(planted).unwrap();
    assert_eq!(point.point(), Some(11));
    assert!(point.presence().has(PresenceMask::BIT_POINT));
    rc620(proj::conforms(&point).expect_err("claimed a point for an interval"));
    proj::conforms(&enclosure).unwrap();
}

#[test]
fn sensitivity_with_confidence_wording_fails() {
    let d = fixture();
    assert_eq!(d.drop_millinat, 500);
    let kind = headline_guarantee(&derive_guarantee(&claim("sensitivity"), &[]));
    assert_eq!(kind, GuaranteeKind::DeterministicEnclosure);
    let rule = permitted_wording(kind);
    assert!(rule.allows(&d.wording["domain"]));
    for text in [
        "95% confidence",
        &d.wording["confidence"],
        "Lies within this range at 95% CONFIDENCE",
    ] {
        eprintln!("sensitivity, reject {text}");
        assert!(!rule.allows(text), "misleading coverage: {text}");
    }
    assert!(
        permitted_wording(GuaranteeKind::StatisticalCoverage).allows("with level 0.95 confidence")
    );
}

#[test]
fn reservation_loss_wording_fails() {
    let d = fixture();
    let bound = claim("reservation");
    let kinds = derive_guarantee(&bound, &[]);
    assert_eq!(kinds, [GuaranteeKind::PolicyBound]);
    assert!(proj::encode(&bound).policy_bound());
    let rule = permitted_wording(headline_guarantee(&kinds));
    assert!(rule.allows(&d.wording["reserved"]));
    let mixed = format!("{} and {}", d.wording["reserved"], d.wording["loss"]);
    for text in [
        &d.wording["loss"],
        &mixed,
        &mixed.replace("cannot lose", "CANNOT  \n lose"),
    ] {
        eprintln!("reservation, reject {text:?}");
        assert!(
            !rule.allows(text),
            "reservation has no loss guarantee: {text}"
        );
    }
    // Equal guard counts must not erase which one enforces a reservation.
    let other = leaf(|r| {
        r.colour = EvidenceColour::Estimated;
        r.value = ClaimValue::Exact(50);
        r.guards = GuardReceiptSet::new(vec![GuardWitness::new(
            GuardId::from_digest(h(12)),
            GuardRevisionRef::from_digest(h(88)),
            h(89),
            None,
        )]);
    });
    let (x, y) = (proj::encode(&bound), proj::encode(&other));
    assert_eq!(x.guard_count(), y.guard_count());
    assert!(!y.policy_bound());
    assert_ne!(x.to_feature_bytes(), y.to_feature_bytes());
}

fn assert_bases(name: &str, actual: &[GuaranteeKind]) {
    let expected: Vec<&str> = expected()["guarantees"][name]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry.as_str().unwrap())
        .collect();
    eprintln!("{name} guarantee bases {actual:?}");
    assert_eq!(
        actual
            .iter()
            .map(|kind| format!("{kind:?}"))
            .collect::<Vec<_>>(),
        expected
    );
}

#[test]
fn kinds_by_row() {
    use GuaranteeKind::*;
    for name in [
        "exact_zero",
        "sensitivity",
        "confidence",
        "conformal",
        "credible",
        "reservation",
        "prior_sensitivity",
    ] {
        let bases = derive_guarantee(&claim(name), &[]);
        assert_bases(name, &bases);
        if name == "prior_sensitivity" {
            let headline = expected()["guarantees"]["headline"].as_str().unwrap();
            assert_eq!(format!("{:?}", headline_guarantee(&bases)), headline);
            assert_eq!(
                headline_guarantee(&[ModelConditional, DeterministicEnclosure]),
                ModelConditional
            );
        }
    }
    // The exact same Claim, cut and Shortline receipts used by BD-0069/0070.
    let (mut case, issued) = Case::with_claim();
    case.positive();
    assert_eq!(issued.id(), case.claim);
    let checks = issued
        .checks()
        .iter()
        .map(|r| case.ev.resolve_check(r).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(checks.len(), 2);
    assert_bases("scored", &derive_guarantee(&issued, &checks));
    assert_bases("unqualified", &derive_guarantee(&issued, &[]));
    let past = case.replay();
    assert_eq!(
        reality_of(&[case.claim], None, &past, &case.ev),
        Reality::calibrated(qualification::scope(), case.record.receipt)
    );
    let mut unpromoted = Case::new();
    unpromoted.ev.set_qualification_status(
        unpromoted.claim,
        head(11),
        CalibrationStatus::Descriptive {
            scores: ScoreReceiptRef::from_digest(h(45)),
        },
    );
    unpromoted.rejected(claim::ROW_QUALIFICATION_MISSING_CODE);
    let wrong_scope = qualification::check(
        0,
        common::default_scope(1),
        issued.licence().lane(),
        case.record.checks[0].kind,
        h(80),
        h(92),
        passing_verdict(),
    );
    assert_bases("unqualified", &derive_guarantee(&issued, &[wrong_scope]));
    let synthetic = leaf(|r| r.class = EvidenceClass::Synthetic);
    assert_eq!(
        derive_guarantee(&synthetic, &[]),
        [ExactIdentity, ModelConditional]
    );
}

#[test]
fn exposure_receipt_kinds() {
    use ExposureClaimKind::*;
    use GuaranteeKind::*;
    let calibration = Some(CalibrationRef::from_digest(h(11)));
    for (kind, cert, basis) in [
        (DeterministicBound, None, DeterministicEnclosure),
        (CalibratedRiskLimit, calibration, StatisticalCoverage),
        (CalibratedRiskLimit, None, ModelConditional),
        (BudgetEstimate, None, ModelConditional),
        (BudgetEstimate, calibration, ModelConditional),
    ] {
        eprintln!("exposure {kind:?}, calibration {cert:?} -> {basis:?}");
        assert_eq!(guarantee_of_exposure(kind, cert), [basis]);
    }
    let loss = realized_loss_guarantees(DeterministicBound, None);
    assert_eq!(loss, [DeterministicEnclosure, ModelConditional]);
    assert_eq!(headline_guarantee(&loss), ModelConditional);
    assert_eq!(derive_guarantee(&claim("reservation"), &[]), [PolicyBound]);
}
