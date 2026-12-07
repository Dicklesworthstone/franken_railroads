use frr_core::{ContentHash, quantity::Rational};
use frr_gen::profile::{ProfileError, ShortlineProfile};
use frr_net_schema::{Measure, ProfileDigest, ProfileSupport, StructureKind};

#[test]
fn profile_bounds_and_directional_grade() {
    let profile = ShortlineProfile::load().unwrap();
    assert_eq!(profile.length_mm(), 96_560_640);
    assert_eq!(
        profile.max_uphill_grade_ppm(0, profile.length_mm()),
        Ok(12000)
    );
    assert_eq!(
        profile.max_uphill_grade_ppm(profile.length_mm(), 0),
        Ok(15000)
    );
    for s in (4_000_000..8_000_000).step_by(100_000) {
        assert_eq!(profile.sample(s).unwrap().grade_ppm, 12000);
    }
    assert_eq!(profile.sample(5_500_000).unwrap().curve_radius_m, Some(450));
    assert_eq!(profile.max_uphill_grade_ppm(0, 4_000_000), Ok(0));
    assert_eq!(
        profile.max_uphill_grade_ppm(4_000_000, 4_000_001),
        Ok(12000)
    );
    assert_eq!(profile.max_uphill_grade_ppm(4_000_001, 4_000_000), Ok(0));
    assert_eq!(profile.max_uphill_grade_ppm(20_000_000, 20_400_000), Ok(0));
    assert_eq!(
        profile.max_uphill_grade_ppm(20_400_000, 20_000_000),
        Ok(15000)
    );
    assert_eq!(profile.max_uphill_grade_ppm(20_400_000, 20_400_000), Ok(0));
    assert_eq!(profile.sample(profile.length_mm()).unwrap().grade_ppm, 0);
    assert!(matches!(
        profile.sample(profile.length_mm() + 1),
        Err(ProfileError::OutsideSpine { .. })
    ));
    assert!(matches!(
        profile.max_uphill_grade_ppm(u64::MAX, u64::MAX),
        Err(ProfileError::OutsideSpine { .. })
    ));
}

#[test]
fn profile_elevation_integrates_every_cell_and_the_clipped_terminal_cell() {
    let profile = ShortlineProfile::load().unwrap();
    let mut elevation = Rational::ZERO;
    for s in (0..profile.length_mm()).step_by(100_000) {
        let sample = profile.sample(s).unwrap();
        assert_eq!(sample.rail_mm, elevation, "integrated height at {s} mm");
        assert!(sample.curve_radius_m.is_none_or(|radius| radius >= 300));
        let length = (profile.length_mm() - s).min(100_000);
        let rise =
            Rational::new(i128::from(sample.grade_ppm) * i128::from(length), 1_000_000).unwrap();
        elevation = elevation.checked_add(rise).unwrap();
    }
    assert_eq!(
        profile.sample(profile.length_mm()).unwrap().rail_mm,
        elevation
    );
    // Away from a grid point the exact rail height can be a fraction of a mm.
    assert_eq!(
        profile.sample(4_000_001).unwrap().rail_mm,
        Rational::new(3, 250).unwrap()
    );
}

#[test]
fn level_bridge_declared_over_a_twenty_metre_valley() {
    let profile = ShortlineProfile::load().unwrap();
    let support = &profile.rail_profile().support;
    let ProfileSupport::Structure(bridge) = &support[1].value else {
        panic!("bridge section must carry structural support");
    };
    assert_eq!(bridge.kind, StructureKind::Bridge);
    assert_eq!(bridge.key.span, profile.rail_profile().span);
    let (Measure::Linear { s: start }, Measure::Linear { s: end }) = (bridge.key.s0, bridge.key.s1)
    else {
        panic!("expected linear bridge chainage");
    };
    assert_eq!((start.get(), end.get()), (10_000_000, 10_400_000));
    for (delta, terrain) in [
        (0, 48000),
        (100000, 38000),
        (200000, 28000),
        (300000, 38000),
        (400000, 48000),
    ] {
        let sample = profile.sample(start.get() + delta).unwrap();
        assert_eq!(sample.rail_mm, Rational::from_integer(48000));
        assert_eq!(sample.terrain_mm, Rational::from_integer(terrain));
        assert_eq!(sample.grade_ppm, 0);
    }
}

#[test]
fn canonical_profile_digest_and_card_substitution() {
    let profile = ShortlineProfile::load().unwrap();
    let record = profile.rail_profile();
    let mut bytes = ProfileDigest::DOMAIN_TAG.to_vec();
    bytes.extend_from_slice(&record.canonical_bytes());
    assert_eq!(
        record.profile_digest().to_content_hash(),
        ContentHash::hash(&bytes)
    );
    assert_eq!(
        frr_net_schema::RailProfile::from_bytes(&record.canonical_bytes()).unwrap(),
        *record
    );
    let card = include_str!("../cards/profile-sl1-v1.toml");
    let altered = card.replacen("28000", "28001", 1);
    assert_ne!(card, altered);
    assert!(matches!(
        ShortlineProfile::from_card_bytes(&altered),
        Err(ProfileError::CardMismatch)
    ));
}
