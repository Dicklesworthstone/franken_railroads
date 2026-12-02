use frr_core::{
    quantity::{Kg, Mm},
    time::Tick,
};
use frr_gen::{
    generate_topology,
    movement::{
        corridor::{Corridor, MeetError},
        freight::{FreightMeetError, FreightTrain, schedule_freight_meet},
        verify::{Direction, verify_timetable},
    },
    performance::{Makeup, PerformanceError, RailCondition, ShortlinePerformance, VehicleClass},
};

fn train(length: u64) -> FreightTrain {
    FreightTrain {
        makeup: Makeup {
            loaded_cars: 20,
            empty_cars: 0,
            locomotives: 2,
            powered_locomotives: 2,
        },
        length: Mm::new(length),
        ready: Tick::ZERO,
        speed_limit_mm_s: 15_000,
        notch: 8,
        rail: RailCondition::Dry,
        ruling_grade_ppm: 12_000,
    }
}

#[test]
fn isolate_power_retimes_the_opposing_train_and_preserves_gross_tonnage() {
    let world = generate_topology("shortline-mini/v1", 42).unwrap();
    let model = ShortlinePerformance::load().unwrap();
    let east = train(350_000);
    let west = train(450_000);
    let before = schedule_freight_meet(&world, &model, east, west).unwrap();
    let mut isolated = east;
    isolated.makeup.powered_locomotives = 1;
    let after = schedule_freight_meet(&world, &model, isolated, west).unwrap();
    assert_eq!(before.east.train.speed_mm_per_s, 11_080);
    assert_eq!(after.east.train.speed_mm_per_s, 5_642);
    assert_eq!(before.east.gross_mass, Kg::new(2_760_000));
    assert_eq!(before.east.gross_mass, after.east.gross_mass);
    assert_eq!(before.west, after.west);
    assert!(before.timetable.east_uses_siding && after.timetable.east_uses_siding);
    assert!(
        after.timetable.west.last().unwrap().clear > before.timetable.west.last().unwrap().clear
    );
    assert!(
        verify_timetable(
            &world,
            after.east.train,
            after.west.train,
            &before.timetable
        )
        .is_err()
    );
    let rerun = Corridor::from_generated(&world)
        .unwrap()
        .schedule(after.east.train, after.west.train)
        .unwrap();
    assert_eq!(after.timetable, rerun);
}

#[test]
fn switching_changes_the_parked_direction_and_can_exhaust_every_siding() {
    let world = generate_topology("shortline/v1", 7).unwrap();
    let model = ShortlinePerformance::load().unwrap();
    let east = train(350_000);
    let west = train(480_000);
    let before = schedule_freight_meet(&world, &model, east, west).unwrap();
    let mut longer = east;
    longer.length = Mm::new(1_300_000);
    longer.makeup.loaded_cars += 10;
    let after = schedule_freight_meet(&world, &model, longer, west).unwrap();
    assert!(before.timetable.east_uses_siding);
    assert!(!after.timetable.east_uses_siding);
    assert!(after.east.gross_mass > before.east.gross_mass);
    assert!(after.east.train.speed_mm_per_s < before.east.train.speed_mm_per_s);
    assert!(
        after
            .timetable
            .west
            .iter()
            .any(|p| p.span.link().link == after.timetable.siding)
    );
    let too_long = FreightTrain {
        length: longer.length,
        ..west
    };
    assert!(matches!(
        schedule_freight_meet(&world, &model, longer, too_long),
        Err(FreightMeetError::Meet(MeetError::NoFeasibleMeet { .. }))
    ));
}

#[test]
fn speed_limits_mass_classes_and_invalid_operating_conditions() {
    let world = generate_topology("shortline-mini/v1", 3).unwrap();
    let model = ShortlinePerformance::load().unwrap();
    let east = FreightTrain {
        speed_limit_mm_s: 5_000,
        makeup: Makeup {
            loaded_cars: 2,
            empty_cars: 3,
            locomotives: 2,
            powered_locomotives: 1,
        },
        ..train(140_000)
    };
    let west = train(480_000);
    let result = schedule_freight_meet(&world, &model, east, west).unwrap();
    assert_eq!(result.east.train.speed_mm_per_s, 5_000);
    let mass = |class| model.vehicle_mass_kg(class).get();
    let sum = 2 * mass(VehicleClass::LoadedCar)
        + 3 * mass(VehicleClass::EmptyCar)
        + 2 * mass(VehicleClass::Locomotive);
    assert_eq!(result.east.gross_mass, Kg::new(sum));
    assert_eq!(sum, 690_000);

    let stalled = FreightTrain { notch: 0, ..west };
    assert_eq!(
        schedule_freight_meet(&world, &model, east, stalled),
        Err(FreightMeetError::CannotSustainMovement(Direction::West))
    );
    let invalid = FreightTrain { notch: 9, ..east };
    assert_eq!(
        schedule_freight_meet(&world, &model, invalid, west),
        Err(FreightMeetError::Performance {
            direction: Direction::East,
            cause: PerformanceError::InvalidNotch
        })
    );
    let downhill = FreightTrain {
        ruling_grade_ppm: -8000,
        ..west
    };
    assert_eq!(
        schedule_freight_meet(&world, &model, east, downhill),
        Err(FreightMeetError::NegativeRulingGrade(Direction::West))
    );
}
