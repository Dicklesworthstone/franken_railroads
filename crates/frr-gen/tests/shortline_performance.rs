use frr_core::quantity::Rational;
use frr_gen::performance::{Makeup, PerformanceError, RailCondition, ShortlinePerformance};

const TRAIN: Makeup = Makeup {
    loaded_cars: 20,
    empty_cars: 0,
    locomotives: 2,
    powered_locomotives: 2,
};

#[test]
fn davis_integer_units() {
    use frr_gen::performance::VehicleClass::{EmptyCar, LoadedCar, Locomotive};
    let model = ShortlinePerformance::load().unwrap();
    let engine = Makeup {
        loaded_cars: 0,
        empty_cars: 0,
        locomotives: 1,
        powered_locomotives: 1,
    };
    let resistance = |train, speed| {
        model
            .balance(train, 8, RailCondition::Dry, 0, speed)
            .unwrap()
            .davis_resistance_mn
    };
    for (class, mass, coefficients) in [
        (LoadedCar, 120_000, [1_100_000, 20_000, 1_600]),
        (EmptyCar, 30_000, [450_000, 6_000, 2_400]),
        (Locomotive, 180_000, [1_800_000, 35_000, 6_000]),
    ] {
        assert_eq!(model.vehicle_mass_kg(class).get(), mass);
        let train = match class {
            LoadedCar => Makeup {
                loaded_cars: 1,
                ..engine
            },
            EmptyCar => Makeup {
                empty_cars: 1,
                ..engine
            },
            Locomotive => engine,
        };
        // Recover the three coefficients from forces evaluated at 0, 1 and
        // 2 m/s, subtracting the engine's drag for the unpowered vehicles.
        let [f0, f1, f2] = [0, 1000, 2000].map(|v| {
            let total = resistance(train, v);
            let row = if class == Locomotive {
                total
            } else {
                total.checked_sub(resistance(engine, v)).unwrap()
            };
            assert_eq!(row.den.get(), 1);
            row.num
        });
        let twice_c = f2 - 2 * f1 + f0;
        assert_eq!(twice_c % 2, 0);
        let c = twice_c / 2;
        assert_eq!([f0, f1 - f0 - c, c], coefficients, "{class:?}");
        eprintln!("{class:?} {mass} kg, Davis mN coefficients {coefficients:?}");
    }
}

#[test]
fn db_taper_3_to_10_kmh() {
    let model = ShortlinePerformance::load().unwrap();
    for (tenths, expected) in [
        (20, 0),
        (30, 0),
        (65, 125_000_000),
        (100, 250_000_000),
        (200, 250_000_000),
        (360, 180_000_000),
    ] {
        let speed = Rational::new(tenths, 10).unwrap();
        assert_eq!(
            model.dynamic_brake_at_kmh(speed).unwrap(),
            Rational::from_integer(expected),
            "{speed:?}"
        );
    }
    for speed in [
        0, 833, 834, 1_805, 1_806, 2_777, 2_778, 7_199, 7_200, 7_201, 29_166,
    ] {
        let exact = Rational::new(i128::from(speed) * 36, 10_000).unwrap();
        assert_eq!(
            model.dynamic_brake_mn(speed),
            model.dynamic_brake_at_kmh(exact)
        );
    }
    assert!(
        model
            .dynamic_brake_at_kmh(Rational::from_integer(-1))
            .is_err()
    );
    assert_eq!(
        model
            .dynamic_brake_at_kmh(Rational::from_integer(105))
            .unwrap(),
        Rational::new(1_800_000 * 3600, 105).unwrap()
    );
    assert_eq!(
        model.dynamic_brake_mn(29_167),
        Err(PerformanceError::SpeedAboveCardLimit)
    );
    eprintln!(
        "Checked exact taper knots, midpoint, constant effort, power limit, live grid and speed cap."
    );
}

#[test]
fn shortline_ruling_grade_keeps_mass_when_a_unit_is_isolated() {
    let model = ShortlinePerformance::load().unwrap();
    for (powered, equilibrium) in [(2, 11080), (1, 5642)] {
        let makeup = Makeup {
            powered_locomotives: powered,
            ..TRAIN
        };
        let eval = |speed| {
            model
                .balance(makeup, 8, RailCondition::Dry, 12000, speed)
                .unwrap()
        };
        let duty = eval(11000);
        assert_eq!(duty.gross_mass.get(), 2_760_000);
        assert_eq!(duty.grade_force_mn, Rational::from_integer(324_796_248));
        assert_eq!(duty.davis_resistance_mn, Rational::from_integer(36_094_000));
        assert_eq!(
            duty.tractive_effort_mn,
            Rational::new(i128::from(powered) * 2_000_000_000, 11).unwrap()
        );
        assert_eq!(duty.net_force_mn > Rational::ZERO, powered == 2);
        assert_eq!(
            model
                .sustaining_speed_mm_s(makeup, 8, RailCondition::Dry, 12000)
                .unwrap(),
            Some(equilibrium)
        );
        assert!(eval(equilibrium).net_force_mn >= Rational::ZERO);
        assert!(eval(equilibrium + 1).net_force_mn < Rational::ZERO);
    }
}

#[test]
fn traction_and_brake_follow_the_card_at_their_crossovers() {
    let model = ShortlinePerformance::load().unwrap();
    let loco = Makeup {
        loaded_cars: 0,
        empty_cars: 0,
        locomotives: 1,
        powered_locomotives: 1,
    };
    let at_rest = |rail| {
        model
            .balance(loco, 1, rail, 0, 0)
            .unwrap()
            .tractive_effort_mn
    };
    assert_eq!(
        at_rest(RailCondition::Dry),
        Rational::from_integer(400_000_000)
    );
    assert_eq!(
        at_rest(RailCondition::Wet),
        Rational::from_integer(353_039_400)
    );
    assert_eq!(
        at_rest(RailCondition::LowAdhesion),
        Rational::from_integer(211_823_640)
    );
    assert_eq!(model.dynamic_brake_mn(833).unwrap(), Rational::ZERO);
    assert_eq!(
        model.dynamic_brake_mn(2000).unwrap(),
        Rational::from_integer(150_000_000)
    );
    assert_eq!(
        model.dynamic_brake_mn(2778).unwrap(),
        Rational::from_integer(250_000_000)
    );
    assert_eq!(
        model.dynamic_brake_mn(10000).unwrap(),
        Rational::from_integer(180_000_000)
    );
    assert_eq!(
        model
            .sustaining_speed_mm_s(loco, 8, RailCondition::Dry, 0)
            .unwrap(),
        Some(29166)
    );
    assert_eq!(
        model
            .sustaining_speed_mm_s(TRAIN, 0, RailCondition::Dry, 12000)
            .unwrap(),
        None
    );
    let descent = model
        .balance(TRAIN, 0, RailCondition::Dry, -12000, 11000)
        .unwrap();
    assert_eq!(descent.tractive_effort_mn, Rational::ZERO);
    assert!(descent.net_force_mn > Rational::ZERO);
}

#[test]
fn rejects_substituted_cards_and_impossible_operation() {
    let davis = include_str!("../cards/davis-sl1-v1.toml");
    let tedb = include_str!("../cards/tedb-sl1-v1.toml");
    assert!(matches!(
        ShortlinePerformance::from_card_bytes(&format!("{davis} "), tedb),
        Err(PerformanceError::CardMismatch("davis:sl1-synthetic/v1"))
    ));
    assert!(matches!(
        ShortlinePerformance::from_card_bytes(davis, &format!("{tedb} ")),
        Err(PerformanceError::CardMismatch("tedb:sl1-synthetic/v1"))
    ));
    let model = ShortlinePerformance::load().unwrap();
    assert!(matches!(
        model.balance(TRAIN, 9, RailCondition::Dry, 0, 0),
        Err(PerformanceError::InvalidNotch)
    ));
    assert!(matches!(
        model.dynamic_brake_mn(29167),
        Err(PerformanceError::SpeedAboveCardLimit)
    ));
    assert!(matches!(
        model.balance(
            Makeup {
                powered_locomotives: 3,
                ..TRAIN
            },
            1,
            RailCondition::Dry,
            0,
            0
        ),
        Err(PerformanceError::InvalidMakeup)
    ));
}
