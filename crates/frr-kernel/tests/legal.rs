//! BD-0108.1. Independent candidates and committed decisions over real ledgers.
#[path = "legal/control.rs"]
mod control_cases;
#[path = "legal/fixtures.rs"]
mod fixtures;
#[path = "../../frr-micro/tests/support/shortline.rs"]
mod shortline;
#[path = "legal/resources.rs"]
mod resources;
#[path = "legal/rights.rs"]
mod rights_cases;
use fixtures::*;
use frr_claim::EvidenceColour;
use frr_core::time::UtcMillis;
use frr_kernel::{authority::*, legal::*};
use frr_net_schema::{
    AuthorityRegime, BlockProtection, ControlState, Known, SignalPresentation, Tri,
};

#[test]
fn control_state_consumer_fixture() {
    let base = control();
    let mut warrant = base.clone();
    warrant.authority = dim(AuthorityRegime::TrackWarrant);
    warrant.protection = dim(BlockProtection::Automatic);
    let mut ocs = warrant.clone();
    ocs.authority = dim(AuthorityRegime::OccupancyControl);
    let mut cab = base.clone();
    cab.signals = dim(SignalPresentation::Cab);
    cab.protection = dim(BlockProtection::CabSignal);
    let mut dark = warrant.clone();
    dark.signals = dim(SignalPresentation::None);
    dark.protection = dim(BlockProtection::None);
    let mut failed = base.clone();
    let Known::Known(mut value) = failed.enforcement.value else {
        panic!()
    };
    value.ptc.operational = Tri::No;
    failed.enforcement = dim(value);
    let mut compiled = Vec::new();
    for (i, state) in [warrant, cab, ocs, dark, failed, base]
        .into_iter()
        .enumerate()
    {
        let bytes = state.canonical_bytes();
        let mut unit = track(8).unit;
        unit.control = ControlState::from_bytes(&bytes).unwrap();
        assert_eq!(unit.control, state);
        assert_eq!(unit.control.canonical_bytes(), bytes);
        unit.refresh_projection([
            EvidenceColour::Estimated,
            EvidenceColour::Unrated,
            EvidenceColour::Estimated,
            EvidenceColour::Estimated,
            EvidenceColour::Estimated,
        ]);
        assert_eq!(unit.method_colour, EvidenceColour::Unrated);
        let rule = unit
            .compile_control(UtcMillis::new(20), UtcMillis::new(500))
            .unwrap();
        eprintln!("case {i}: {:?} -> {rule:?}", unit.method);
        if i == 0 {
            assert_eq!(
                rule.authority,
                AuthorityRegime::TrackWarrant,
                "ABS protection cannot issue authority"
            );
            assert_eq!(rule.protection, BlockProtection::Automatic);
        }
        if i == 2 {
            assert_eq!(rule.authority, AuthorityRegime::OccupancyControl);
        }
        if i == 3 {
            assert_eq!(rule.signals, SignalPresentation::None);
        }
        if i == 5 {
            assert_eq!(rule.authority, AuthorityRegime::SignalIndication);
        }
        assert_eq!(
            rule.path,
            if i == 4 {
                EnforcementPath::Degraded
            } else {
                EnforcementPath::Active
            }
        );
        assert!(!compiled.contains(&rule));
        compiled.push(rule);
        unit.method = MethodOfOperation::OtherDeclared(8);
        unit.ptc = PtcTerritory::Unknown;
        assert_eq!(
            unit.compile_control(UtcMillis::new(20), UtcMillis::new(500)),
            Ok(rule)
        );
    }
    assert_eq!(compiled.len(), 6);
}

#[test]
fn a_matching_unit_number_cannot_substitute_another_control_book() {
    let mut w = world();
    let r = ask(&mut w, 1, &[10]);
    let mut tracks = (1..=12).map(track).collect::<Vec<_>>();
    tracks[9].unit.method = MethodOfOperation::OtherDeclared(11);
    tracks[9].unit.ptc = PtcTerritory::Unknown;
    let display = rules(tracks.clone());
    let view = w.view(at(10)).unwrap();
    let same = legal_set(&view, std::slice::from_ref(&r), &display);
    assert_eq!(same, legal_set(&view, std::slice::from_ref(&r), w.rules()));
    tracks[9].unit.control.authority = dim(AuthorityRegime::TrackWarrant);
    let other = rules(tracks);
    let mismatch = legal_set(&view, std::slice::from_ref(&r), &other);
    assert_eq!(mismatch.refused, [(r.id(), PrivateReason::WrongBinding)]);
    assert_ne!(mismatch.view_digest, same.view_digest);
    eprintln!(
        "same capacity, same slots, changed control regime refused; projection-only change leaves rules intact"
    );
}

#[test]
fn legal_set_pure() {
    let mut a = world();
    let mut b = AuthorityWorld::new(rules((1..=12).rev().map(track).collect()));
    let a1 = ask(&mut a, 1, &[7]);
    let a2 = ask(&mut a, 2, &[7]);
    let b1 = ask(&mut b, 1, &[7]);
    let b2 = ask(&mut b, 2, &[7]);
    let before = a.clone();
    let preview = set(&a, 20, &[a1.clone(), a2.clone()]);
    assert_eq!(preview, set(&a, 20, &[a1.clone(), a2]));
    assert_eq!(preview, set(&b, 20, &[b2.clone(), b1.clone()]));
    assert_eq!(a, before);
    let first = a.reserve(at(20), &a1).unwrap();
    assert_eq!(first.id, first.choice.reservation.unwrap().grant);
    b.set_limit(at(15), b1.train, None).unwrap();
    let changed = set(&b, 20, &[b1, b2]);
    assert_ne!(preview.view_digest, changed.view_digest);
    assert_eq!(changed.grants.len(), 1);
    eprintln!(
        "canonical two-candidate view {:?}, removed PTC limit {:?}",
        preview.view_digest, changed.view_digest
    );
}
