use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, Sha256, SnapshotId},
    quantity::Mm,
};
use frr_net_schema::*;

fn hash(label: &[u8]) -> ContentHash {
    ContentHash::hash(label)
}
fn interval(track: TrackSlot) -> SpanRef {
    let end = Mm::new(500_000);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([4; 32])),
        AnchorId::new(1),
        AnchorId::new(2),
        1,
        Mm::ZERO,
        end,
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(hash(b"geometry")),
    };
    SpanRef::linear(link, Mm::ZERO, end, track).unwrap()
}
fn round_trip(p: &ClearanceProfile) {
    let mut b = p.canonical_bytes();
    assert_eq!(ClearanceProfile::from_bytes(&b).unwrap(), *p);
    for i in 0..b.len() {
        assert!(
            ClearanceProfile::from_bytes(&b[..i]).is_err(),
            "decoded prefix {i}"
        );
    }
    b.push(0);
    assert!(ClearanceProfile::from_bytes(&b).is_err());
}

#[test]
fn route_identity_binds_geometry_curve_and_scenario() {
    let span = interval(TrackSlot::Industry(TrackKey(1)));
    let card = hash(b"scenario");
    let mut p = ClearanceProfile {
        side: EnvelopeSide::RouteFreeSpace,
        basis: EnvelopeBasis::Static,
        outline: vec![(-2100, 0), (2100, 0), (2100, 6000), (-2100, 6000)],
        support: Some((span, span.start(), span.end())),
        curve: Some(CurveGeometry {
            radius_mm: 175_000,
            superelevation_mm: 100,
            rail_centres_mm: 1500,
        }),
        evidence: vec![ClaimId::from_digest(hash(b"synthetic test"))],
        status: ClearanceStatus::ScenarioEnvelope { card },
    };
    round_trip(&p);
    let original = p.reference();
    assert!(p.supports_route(span, card));
    assert!(!p.supports_route(interval(TrackSlot::Main(1)), card));
    assert!(!p.supports_route(span, hash(b"other")));
    let mut other = p.clone();
    other.outline[0].0 += 1;
    assert_ne!(other.reference(), original);
    other = p.clone();
    other.evidence.clear();
    assert_ne!(other.reference(), original);
    p.curve.as_mut().unwrap().rail_centres_mm = 0;
    assert!(!p.supports_route(span, card));
    assert_ne!(p.reference(), original);
    p.curve = None;
    assert_ne!(p.reference(), original);
    assert!(p.supports_route(span, card));
    p.status = ClearanceStatus::Unknown;
    round_trip(&p);
    assert!(!p.supports_route(span, card));
    eprintln!("short prefixes, other slots, malformed curvature and unscoped clearance refused");
}

#[test]
fn loaded_envelope_binds_the_lading_and_kinematic_allowance() {
    let entity =
        EntityKey::new_checked(EntityKindRegistry::built_in().unwrap().kind(3).unwrap(), 7)
            .unwrap();
    let card = hash(b"load");
    let mut p = ClearanceProfile {
        side: EnvelopeSide::VehicleLoaded {
            entity,
            lading_revision: 5,
        },
        basis: EnvelopeBasis::Kinematic {
            allowances: hash(b"sway"),
        },
        outline: vec![(-1500, 150), (1500, 150), (1500, 4800), (-1500, 4800)],
        support: None,
        curve: None,
        evidence: vec![],
        status: ClearanceStatus::ScenarioEnvelope { card },
    };
    round_trip(&p);
    let id = p.reference();
    assert!(p.supports_load(entity, 5, card));
    assert!(!p.supports_load(entity, 6, card));
    assert!(!p.supports_route(interval(TrackSlot::Main(1)), card));
    p.basis = EnvelopeBasis::Kinematic {
        allowances: hash(b"more sway"),
    };
    assert_ne!(p.reference(), id);
    p.basis = EnvelopeBasis::Static;
    assert!(!p.supports_load(entity, 5, card));
    eprintln!("lading revision, loaded side, and sway allowance are independent clearance inputs");
}
