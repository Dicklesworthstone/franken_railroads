use crate::{common::h, graph::Graph};
use frr_claim::{nl::*, *};

#[test]
fn refused_parent_cannot_be_filled_after_a_hop() {
    let mut g = Graph::new();
    let refused = || {
        ClaimValue::Refused(*claim::registered_refusal_by_code(
            code_of(NlRule::Nl12).unwrap(),
            "no shared-track evidence",
            "NL-12",
        ))
    };
    let source = g.leaf(h(1), refused(), |_| {});
    let valid = g.leaf(h(2), ClaimValue::Exact(11), |_| {});
    let carried = g.derive(&[&source], refused()).unwrap();
    assert_eq!(carried.refusal_codes(), source.refusal_codes());
    assert!(!proj::encode(&carried).presence().has_any_numeric());
    for parents in [[&valid, &carried], [&carried, &valid]] {
        let result = g.derive(&parents, ClaimValue::Exact(0));
        eprintln!(
            "two-hop fill at {}: {:?}",
            carried.id().digest(),
            result.as_ref().map(Claim::id)
        );
        assert_eq!(
            result.err().and_then(|e| e.code()).map(|c| c.raw()),
            code_of(NlRule::Nl6)
        );
    }
}

#[test]
fn synthetic_origin_survives_mixed_parent_hops() {
    let mut g = Graph::new();
    let observed = g.leaf(h(1), ClaimValue::Exact(2), |_| {});
    let sample = g.leaf(h(2), ClaimValue::Exact(3), |r| {
        r.class = EvidenceClass::Synthetic
    });
    let ordinary = g.derive(&[&observed], ClaimValue::Exact(2)).unwrap();
    let mixed = g
        .derive(&[&observed, &sample], ClaimValue::Exact(5))
        .unwrap();
    let next = g.derive(&[&mixed], ClaimValue::Exact(5)).unwrap();
    eprintln!(
        "observed, mixed, next: {:?} {:?} {:?}",
        ordinary.class(),
        mixed.class(),
        next.class()
    );
    assert_eq!(ordinary.class(), EvidenceClass::Derived);
    assert_eq!(mixed.class(), EvidenceClass::Synthetic);
    assert_eq!(proj::encode(&next).class(), EvidenceClass::Synthetic);
}

#[test]
fn requested_redaction_survives_stale_input() {
    let mut g = Graph::new();
    let input = g.leaf(h(1), ClaimValue::Exact(5), |r| {
        r.availability = Availability::Stale
    });
    let mut request = g.request(&[&input], ClaimValue::StateOnly);
    request.availability = Availability::Redacted;
    let result = Claim::derive(request, &[&input], &g.evidence).unwrap();
    eprintln!(
        "request redacted, parent stale, got {:?}",
        result.availability()
    );
    assert_eq!(result.availability(), Availability::Redacted);
}

#[test]
fn role_overlap_includes_slice_itself() {
    let direct = SliceUse {
        slice: h(1),
        lineage: [h(2)].into(),
    };
    let mirror = SliceUse {
        slice: h(3),
        lineage: [h(1)].into(),
    };
    let control = SliceUse {
        slice: h(4),
        lineage: [h(5)].into(),
    };
    assert!(role_overlaps(&[direct.clone(), mirror.clone()], &[control]).is_empty());
    for (a, b) in [(&direct, &mirror), (&mirror, &direct)] {
        eprintln!(
            "direct identifier and mirror lineage: {} {}",
            a.slice, b.slice
        );
        assert_eq!(
            role_overlaps(std::slice::from_ref(a), std::slice::from_ref(b)),
            [b.slice]
        );
    }
}

#[test]
fn renderer_must_bind_the_claim_it_measured() {
    let mut g = Graph::new();
    let first = g.leaf(h(1), ClaimValue::Exact(7), |_| {});
    let second = g.leaf(h(2), ClaimValue::Exact(7), |_| {});
    let source = ClaimView {
        id: first.id(),
        refused: false,
        availability: first.availability(),
        has_redactions: false,
    };
    let mut shown = RenderedProjection {
        claim: first.id(),
        value_shown: true,
        scope_shown: true,
        availability_shown: first.availability(),
        leaked_in_counts: false,
        leaked_in_explanation: false,
        leaked_in_repair_hint: false,
    };
    assert!(check_rendering(&shown, &source).is_empty());
    shown.claim = second.id();
    let findings = check_rendering(&shown, &source);
    eprintln!("same number, different origin: {findings:?}");
    assert!(
        matches!(&findings[..], [f] if f.rule == NlRule::Render && matches!(f.outcome, NlOutcome::Refuse{code,..} if Some(code)==code_of(NlRule::Render)))
    );
}

/// The issued bytes remain immutable. A later assessment may make this
/// projection unusable without invalidating the original observation.
#[test]
fn recipient_does_not_freshen_a_later_assessment() {
    use crate::desk::*;
    use frr_core::lane::Taint;
    let mut ev = FixtureEvidence::new();
    let delivered = cursor(1, 4);
    let ids = [h(40)];
    let key = delivered_cut(&mut ev, delivered, &ids).unwrap();
    let read = members(&mut ev, &ids);
    ev.insert_producer_proof(ProducerAccessProof::bound(read, Taint::default(), h(33)));
    let claim = issue(&mut ev, key, &ids, read).unwrap();
    let original = claim.canonical();
    register(&mut ev, &claim, None);
    let view = View {
        cursor: Some(delivered),
        ..View::standard()
    };
    let request = Request::from_claim(&mut ev, &claim, view).at(0);
    let ok = recipient::project(&claim, &request, &ev).unwrap();
    assert_eq!(ok.features.availability(), Availability::Current);
    let mut metadata = ev.claim_guard_meta(claim.id()).unwrap();
    for assessed in [
        Availability::Stale,
        Availability::Unknown,
        Availability::Conflicted,
        Availability::Redacted,
    ] {
        metadata.availability = assessed;
        ev.insert_claim_meta(claim.id(), metadata.clone());
        let current = UseService::new_uncached()
            .assess(claim.id(), &request, &ev)
            .unwrap();
        assert_eq!(current.freshness(), assessed);
        let report = recipient::project(&claim, &request, &ev);
        eprintln!(
            "issued Current, assessed {assessed:?}, report {:?}",
            report
                .as_ref()
                .map(|p| p.features.availability())
                .map_err(|e| e.code.raw())
        );
        let rejected = report.expect_err("a display may not freshen the assessment");
        assert_eq!(Some(rejected.code.raw()), code_of(NlRule::Render));
        assert_eq!(claim.canonical(), original);
    }
}

/// Using the input's receipt for the output cannot raise colour through
/// the separate qualification field, even when it is also suspended.
#[test]
fn output_standing_requires_an_independent_receipt() {
    let mut g = Graph::new();
    let input = QualificationRef::new(h(180), 1);
    let own = QualificationRef::new(h(181), 1);
    let validated = |receipt| EvidenceColour::Validated { receipt };
    let status = |receipt| CalibrationStatus::Qualified { receipt };
    let one = g.leaf(h(1), ClaimValue::Exact(17), |r| {
        r.colour = EvidenceColour::Estimated
    });
    for (index, inherited) in [
        status(input),
        CalibrationStatus::Suspended {
            receipt: input,
            alarm: one.id(),
        },
    ]
    .into_iter()
    .enumerate()
    {
        let two = g.leaf(
            h(2 + u8::try_from(index).unwrap()),
            ClaimValue::Exact(18),
            |r| {
                r.colour = EvidenceColour::Estimated;
                r.calibration = inherited;
            },
        );
        for refs in [[&one, &two], [&two, &one]] {
            let mut req = g.request(&refs, ClaimValue::Exact(35));
            req.calibration = status(input);
            req.scope_qualification = Some(input);
            let denied = Claim::derive(req.clone(), &refs, &g.evidence).unwrap();
            eprintln!(
                "{inherited:?} reused for sum: {:?}, {:?}",
                denied.colour(),
                denied.calibration()
            );
            assert_eq!(denied.calibration(), CalibrationStatus::Unearned);
            assert_eq!(denied.colour(), EvidenceColour::Estimated);
            req.calibration = status(own);
            req.scope_qualification = Some(own);
            let control = Claim::derive(req, &refs, &g.evidence).unwrap();
            assert_eq!(control.calibration(), status(own));
            assert_eq!(control.colour(), validated(own));
        }
    }
}
