//! A real locomotive-only trip supplies the same named engine to later freight.
use super::*;
use frr_kernel::entity::CarLocation;

fn positioning() -> (MovementScript, ReplayOptions, ReplayGuards) {
    let (mut script, mut options, mut power) = fixture();
    script
        .roster
        .release(key(2, 1), RailroadId::new_checked(1))
        .unwrap();
    script.roster.assemble_locomotive_only(key(2, 1)).unwrap();
    script.runs[0].steps[0].clear = Tick::new(12_000);
    script.runs[1].steps[0].enter = Tick::new(17_000);
    script.runs[1].steps[0].exit = Tick::new(27_000);
    script.runs[1].steps[0].clear = Tick::new(30_000);
    let light = &mut options.departures.as_mut().unwrap()[0];
    light.cars.clear();
    light.car_mass = Kg::ZERO;
    light.car_length = Mm::ZERO;
    power.duties[0].occupied = window(0, 12_000);
    power.duties[1].occupied = window(17_000, 30_000);
    let mut equipment = equipment(&script, &power);
    equipment.assignments[0].proposed.vehicles.truncate(1);
    equipment.assignments[0].truth.vehicles.truncate(1);
    let crews = crew_plan(&script);
    (
        script,
        options,
        ReplayGuards {
            equipment: Some(equipment),
            crews: Some(crews),
            power: Some(power),
            fuel: None,
        },
    )
}

#[test]
fn positioned_engine_supplies_freight_after_actual_clearance_and_turnaround_across_restore() {
    let (script, options, guards) = positioning();
    let make =
        || MovementReplay::with_guards(script.clone(), options.clone(), guards.clone()).unwrap();
    let mut full = make();
    full.run(20).unwrap();
    assert_eq!(full.report().events, 6);
    assert_eq!(full.report().cars, 2);
    assert_eq!(full.report().car_mm.get(), 10_000);
    assert_eq!(full.report().kg_mm.get(), 110_000_000);
    assert_eq!(full.report().distance_mm, 20_000);
    assert_eq!(full.observations().count(), 6);
    assert_eq!(full.usage().count(), 2);
    assert_eq!(
        full.arrivals().map(|row| row.car).collect::<Vec<_>>(),
        vec![key(3, 2)]
    );
    assert_eq!(
        full.departures().map(|row| row.car).collect::<Vec<_>>(),
        vec![key(3, 2)]
    );
    assert_eq!(
        full.roster().location(key(3, 1)),
        Some(CarLocation::External(RailroadId::new_checked(1)))
    );
    assert_eq!(only_unit(&full).last_train, Some(key(2, 2)));
    assert_eq!(only_unit(&full).at, AnchorId::new(1));
    assert_eq!(only_unit(&full).available_at, Tick::new(35_000));
    assert_eq!(full.crew_coverage()[0].engineer, key(8, 1));
    assert_eq!(full.crew_coverage()[1].engineer, key(8, 3));

    let mut prefix = make();
    for committed in 0..=6 {
        let checkpoint = prefix.checkpoint();
        let mut resumed = MovementReplay::restore_with_guards(
            script.clone(),
            options.clone(),
            guards.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(resumed.report().events, committed);
        assert_eq!(
            resumed.power_state().unwrap(),
            prefix.power_state().unwrap()
        );
        assert!(resumed.roster().is_locomotive_only(key(2, 1)));
        resumed.run(20).unwrap();
        assert_eq!(resumed.checkpoint().bytes(), full.checkpoint().bytes());
        if committed < 6 {
            prefix.step().unwrap();
        }
    }
    let mut boundary = make();
    boundary.run_until(Tick::new(11_999), 20).unwrap();
    assert_eq!(only_unit(&boundary).train, Some(key(2, 1)));
    assert_eq!(only_unit(&boundary).at, AnchorId::new(1));
    boundary.run_until(Tick::new(12_000), 20).unwrap();
    assert_eq!(only_unit(&boundary).train, None);
    assert_eq!(only_unit(&boundary).at, AnchorId::new(2));
    assert_eq!(only_unit(&boundary).available_at, Tick::new(17_000));
    boundary.run_until(Tick::new(16_999), 20).unwrap();
    assert_eq!(only_unit(&boundary).train, None);
    boundary.run_until(Tick::new(17_000), 20).unwrap();
    assert_eq!(only_unit(&boundary).train, Some(key(2, 2)));
    eprintln!(
        "the same engine travels light, consumes track and crew, releases only at actual rear clearance, turns, then carries genuine freight; every checkpoint preserves custody and counts no fictional car"
    );
}

#[test]
fn locomotive_only_movement_requires_an_exact_positive_departure_manifest() {
    let (script, options, _) = positioning();
    assert!(matches!(
        MovementReplay::new(script.clone()),
        Err(MovementError::Script(
            "locomotive-only movement requires an admitted departure consist"
        ))
    ));
    for plant in 0..7 {
        let mut changed = options.clone();
        let departure = &mut changed.departures.as_mut().unwrap()[0];
        match plant {
            0 => departure.locomotive_mass = Kg::ZERO,
            1 => departure.locomotive_length = Mm::ZERO,
            2 => departure.speed_mm_per_s = 0,
            3 => departure.cars.push(key(3, 1)),
            4 => departure.car_mass = Kg::new(1),
            5 => departure.car_length = Mm::new(1),
            _ => departure.train = key(2, 99),
        }
        assert!(
            MovementReplay::with_options(script.clone(), changed).is_err(),
            "manifest plant {plant}"
        );
    }
    eprintln!(
        "an explicit car-free identity never admits an absent, zero-size or freight-bearing movement manifest"
    );
}

#[test]
fn positioning_cannot_teleport_power_or_shorten_its_turnaround() {
    let (script, options, guards) = positioning();
    for plant in 0..3 {
        let mut guards = guards.clone();
        let power = guards.power.as_mut().unwrap();
        match plant {
            0 => power.fleet[0].at = AnchorId::new(2),
            1 => power.duties[0].turnaround = DurationMs::new(5_001),
            _ => power.fleet[0].serviceable = false,
        }
        assert!(
            matches!(
                MovementReplay::with_guards(script.clone(), options.clone(), guards),
                Err(MovementError::PowerProposal(_))
            ),
            "power plant {plant}"
        );
    }
    eprintln!(
        "positioning still requires power at its actual origin and serviceable, and the following freight cannot begin one millisecond before turnaround"
    );
}

#[test]
fn positioning_rechecks_actual_named_crew_and_equipment_before_acquiring_power() {
    let (script, options, guards) = positioning();
    for plant in 0..2 {
        let mut guards = guards.clone();
        if plant == 0 {
            let crew = guards.crews.as_mut().unwrap();
            let mut actual = crew.employees.clone();
            actual[0].operating_carriers = vec![RailroadId::new_checked(2)];
            crew.actual_employees = Some(actual);
        } else {
            guards.equipment.as_mut().unwrap().assignments[0]
                .truth
                .vehicles[0]
                .entity = key(7, 2);
        }
        let mut replay =
            MovementReplay::with_guards(script.clone(), options.clone(), guards).unwrap();
        let checkpoint = replay.checkpoint();
        let power = replay.power_state().unwrap();
        let error = replay.step().unwrap_err();
        if plant == 0 {
            assert!(matches!(error, MovementError::CrewEntry { .. }));
        } else {
            assert!(matches!(error, MovementError::EquipmentEntry(_)));
        }
        assert_eq!(replay.checkpoint().bytes(), checkpoint.bytes());
        assert_eq!(replay.power_state().unwrap(), power);
        assert_eq!(replay.observations().count(), 0);
        assert_eq!(replay.usage().count(), 0);
    }
    eprintln!(
        "a positioning train obeys actual operator authorization and locomotive identity checks; refused entry preserves the complete committed state"
    );
}
