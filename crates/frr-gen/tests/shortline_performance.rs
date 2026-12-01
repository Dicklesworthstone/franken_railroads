use frr_core::quantity::Rational;
use frr_gen::performance::{Makeup, PerformanceError, RailCondition, ShortlinePerformance};

const TRAIN: Makeup = Makeup {
    loaded_cars: 20,
    empty_cars: 0,
    locomotives: 2,
    powered_locomotives: 2,
};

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
