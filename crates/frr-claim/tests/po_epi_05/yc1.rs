//! PO-YC-1 at the evidence boundary, before a Yard Check report exists.
use crate::{common::h, qualification::*};
use frr_claim::{
    claim::ROW_RECEIPT_SCOPE_MISMATCH_CODE as MISMATCH,
    promote::{CheckManifest, PartnerAdmission, passing_verdict},
    *,
};
use frr_core::{
    gauge_wire::{ClaimType, PublicLeg},
    key::CompartmentId,
    lane::{LicenceLane, PartnerId},
};

#[test]
fn public_score_cannot_become_partner_evidence() {
    let partner = PartnerId::new(7);
    let private = ClaimType::Reconciliation { partner };
    let c = Case::new();
    c.positive();
    for (key, leg) in gate()
        .selected
        .into_iter()
        .zip([PublicLeg::Prospective, PublicLeg::Holdout])
    {
        let m = c.ev.verified_manifest(key).unwrap();
        let resolved = c.ev.resolve_check(&key).unwrap();
        let actual = ClaimType::ValidatedScoped(leg);
        assert_eq!(m.checked_label(&resolved, actual).unwrap(), actual);
        assert_eq!(
            m.decode_label(&resolved, &actual.to_canonical_bytes())
                .unwrap(),
            actual
        );
        let bad = m.checked_label(&resolved, private).unwrap_err();
        let wire = m
            .decode_label(&resolved, &private.to_canonical_bytes())
            .unwrap_err();
        assert_eq!(wire, bad);
        assert_eq!(wire.code.raw(), MISMATCH);
        let mut trailing = actual.to_canonical_bytes();
        trailing.push(0);
        assert_eq!(
            m.decode_label(&resolved, &trailing).unwrap_err().code.raw(),
            MISMATCH
        );
        eprintln!(
            "{leg:?} public score: typed and wire rejected reconciliation with {}",
            wire.code
        );
    }

    // A real private binding in the same test prevents a blanket rejection.
    let bound = PartnerAdmission {
        partner,
        compartment: CompartmentId::new_checked(12),
        agreement_revision: 3,
        admission: h(75),
    };
    let mut m = CheckManifest {
        lane: LicenceLane::Private,
        partner_operating: Some(bound),
        execution_admission: Some(bound),
        ..manifest(scope())
    };
    let resolved = check(0, scope(), m.lane, private, h(80), h(92), passing_verdict());
    assert_eq!(
        m.decode_label(&resolved, &private.to_canonical_bytes())
            .unwrap(),
        private
    );
    m.execution_admission.as_mut().unwrap().compartment = CompartmentId::new_checked(13);
    assert_eq!(
        m.checked_label(&resolved, private).unwrap_err().code.raw(),
        MISMATCH
    );
}

#[test]
fn parity_and_synthetic_scores_never_qualify_world() {
    let (mut c, issued) = Case::with_claim();
    assert_eq!(
        c.ev.estimand_about(issued.scope().estimand()),
        Some(About::World)
    );
    assert_eq!(c.at.purpose(), UsePurpose::Render);
    c.positive();
    let historical = c.replay();
    let original = issued.canonical();
    let parity = ClaimType::Parity;
    c.record.checks[0].kind = parity;
    c.ev.insert_verified_check(
        check(
            0,
            scope(),
            LicenceLane::Open,
            parity,
            h(80),
            h(92),
            passing_verdict(),
        ),
        manifest(scope()),
    );
    c.advance(12);
    c.rejected(MISMATCH);
    assert_eq!(c.ev.claim(c.claim).unwrap(), original);
    assert_eq!(
        UseService::new_uncached()
            .assess(c.claim, &historical, &c.ev)
            .unwrap()
            .claim(),
        c.claim
    );

    for key in gate().selected {
        let mut c = Case::new();
        let resolved = c.ev.resolve_check(&key).unwrap();
        let mut m = c.ev.verified_manifest(key).unwrap();
        m.outcome_class = EvidenceClass::Synthetic;
        c.ev.insert_verified_check(resolved, m);
        c.rejected(MISMATCH);
        assert_eq!(c.ev.claim(c.claim).unwrap(), original);
        eprintln!(
            "synthetic score on leg {} left the World claim unqualified",
            key.receipt()
        );
    }
}
