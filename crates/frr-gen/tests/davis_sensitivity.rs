use frr_core::quantity::Rational;
use frr_gen::performance::{
    DavisScale::{Higher, Lower, Nominal},
    DavisSensitivity, Makeup, PerformanceError, RailCondition, ShortlinePerformance,
};
use std::collections::BTreeSet;

const MAKEUP: Makeup = Makeup {
    loaded_cars: 1,
    empty_cars: 1,
    locomotives: 1,
    powered_locomotives: 1,
};

#[test]
fn davis_scaling_matches_individual_terms_and_commits_each_joint_case() {
    let base = ShortlinePerformance::load().unwrap().card_digests();
    let mut distinct = BTreeSet::new();
    let factors = [(Lower, 7), (Nominal, 10), (Higher, 13)];
    for (a, fa) in factors {
        for (b, fb) in factors {
            for (c, fc) in factors {
                let model =
                    ShortlinePerformance::load_sensitivity(DavisSensitivity::Scale { a, b, c })
                        .unwrap();
                let [davis, tedb] = model.card_digests();
                assert!(distinct.insert(davis));
                assert_eq!(tedb, base[1]);
                assert_eq!(davis == base[0], [fa, fb, fc] == [10; 3]);
                let balance = model
                    .balance(MAKEUP, 8, RailCondition::Dry, 0, 10000)
                    .unwrap();
                // Three distinct rows at 10 m/s: A = 3350 N, Bv = 610 N, Cv² = 1000 N.
                assert_eq!(
                    balance.davis_resistance_mn,
                    Rational::from_integer(335_000 * fa + 61_000 * fb + 100_000 * fc)
                );
                assert_eq!(balance.gross_mass.get(), 330_000);
            }
        }
    }
    assert_eq!(distinct.len(), 27);
    eprintln!("All 27 nominal, individual and joint Davis scale triples have distinct identities.");
}

#[test]
fn davis_negative_b_case_present() {
    let base = ShortlinePerformance::load().unwrap();
    let sensitivity =
        ShortlinePerformance::load_sensitivity(DavisSensitivity::OneNegativeBLoadedCar).unwrap();
    assert_ne!(sensitivity.card_digests()[0], base.card_digests()[0]);
    let original = Makeup {
        loaded_cars: 19,
        empty_cars: 0,
        ..MAKEUP
    };
    let with_car = Makeup {
        loaded_cars: 20,
        ..original
    };
    let at_duty = |model: &ShortlinePerformance, train| {
        model
            .balance(train, 8, RailCondition::Dry, 12000, 10000)
            .unwrap()
    };
    let before = at_duty(&base, original);
    let after = at_duty(&sensitivity, with_car);
    for speed in [1_000, 10_000, 20_000] {
        let resistance = |m: &ShortlinePerformance, t| {
            m.balance(t, 8, RailCondition::Dry, 12_000, speed)
                .unwrap()
                .davis_resistance_mn
        };
        let extra = resistance(&sensitivity, with_car)
            .checked_sub(resistance(&base, original))
            .unwrap();
        let v = i128::from(speed / 1000);
        assert_eq!(
            extra,
            Rational::from_integer(1_100_000 - 5000 * v + 1600 * v * v)
        );
    }
    eprintln!("Extra loaded car with B = -5 N s/m at 1, 10 and 20 m/s.");
    // Added car, 10 m/s: 1100 - 5*10 + 1.6*100 = 1210 N.
    assert_eq!(
        after
            .davis_resistance_mn
            .checked_sub(before.davis_resistance_mn)
            .unwrap(),
        Rational::from_integer(1_210_000)
    );
    assert_eq!(after.gross_mass.get() - before.gross_mass.get(), 120_000);
    let root = sensitivity
        .sustaining_speed_mm_s(with_car, 8, RailCondition::Dry, 12000)
        .unwrap()
        .unwrap();
    for (speed, feasible) in [(root, true), (root + 1, false)] {
        let force = sensitivity
            .balance(with_car, 8, RailCondition::Dry, 12000, speed)
            .unwrap()
            .net_force_mn;
        assert_eq!(force >= Rational::ZERO, feasible);
    }
    assert!(matches!(
        sensitivity.balance(
            Makeup {
                loaded_cars: 0,
                ..MAKEUP
            },
            8,
            RailCondition::Dry,
            0,
            0
        ),
        Err(PerformanceError::InvalidMakeup)
    ));
}
