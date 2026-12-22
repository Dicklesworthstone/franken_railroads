//! Synthetic fuel uses actual powered head travel and conserved named stocks.
use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId},
    quantity::{DurationMs, Kg, Mm},
    time::{ScenarioEpoch, Tick, TickInterval, UtcMillis},
};
use frr_kernel::{
    Phase,
    entity::{Car, Consist, EntityRoster},
    movement::*,
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};
use frr_plan::power::*;

fn key(kind: u8, serial: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(kind).unwrap(),
        serial,
    )
    .unwrap()
}
fn window(start: i64, end: i64) -> TickInterval {
    TickInterval::new(Tick::new(start), Tick::new(end)).unwrap()
}
fn resource(id: u32, from: u128, to: u128) -> TrackResource {
    let from = AnchorId::new(from);
    let to = AnchorId::new(to);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([45; 32])),
        from,
        to,
        u64::from(id),
        Mm::ZERO,
        Mm::new(10_000),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(ContentHash::hash(&id.to_be_bytes())),
    };
    TrackResource {
        unit: UnitId::new_checked(id),
        span: SpanRef::linear(link, Mm::ZERO, Mm::new(10_000), TrackSlot::Main(1)).unwrap(),
        from,
        to,
    }
}
fn fixture() -> (MovementScript, ReplayOptions, PowerPlan) {
    let resource = resource(1, 1, 2);
    let carrier = RailroadId::new_checked(1);
    let cars = (1..=2).map(|i| Car {
        key: key(3, i),
        tare: Kg::new(600),
        load: Kg::new(400),
        length: Mm::new(1_000),
    });
    let roster = EntityRoster::new(
        cars,
        (1..=2).map(|i| Consist {
            train: key(2, i),
            cars: vec![key(3, i)],
        }),
        [],
    )
    .unwrap();
    let runs = vec![
        TrainRun {
            train: key(2, 1),
            railroad: carrier,
            steps: vec![RunStep {
                unit: resource.unit,
                from: resource.from,
                to: resource.to,
                enter: Tick::ZERO,
                exit: Tick::new(10_000),
                clear: Tick::new(13_000),
            }],
        },
        TrainRun {
            train: key(2, 2),
            railroad: carrier,
            steps: vec![RunStep {
                unit: resource.unit,
                from: resource.to,
                to: resource.from,
                enter: Tick::new(18_000),
                exit: Tick::new(28_000),
                clear: Tick::new(31_000),
            }],
        },
    ];
    let departures = runs
        .iter()
        .enumerate()
        .map(|(i, run)| DepartureConsist {
            train: run.train,
            cars: vec![key(3, i as u64 + 1)],
            car_mass: Kg::new(1_000),
            car_length: Mm::new(1_000),
            locomotive_mass: Kg::new(5_000),
            locomotive_length: Mm::new(2_000),
            speed_mm_per_s: 1_000,
        })
        .collect();
    let duties = runs
        .iter()
        .map(|run| PowerDuty {
            train: run.train,
            carrier,
            from: run.steps[0].from,
            to: run.steps[0].to,
            occupied: TickInterval::new(run.steps[0].enter, run.steps[0].clear).unwrap(),
            locomotives: 1,
            powered: 1,
            turnaround: DurationMs::new(5_000),
        })
        .collect();
    let assignments = runs
        .iter()
        .map(|run| PowerAssignment {
            train: run.train,
            units: vec![PowerUse {
                locomotive: key(7, 1),
                powered: true,
            }],
        })
        .collect();
    let power = PowerPlan {
        fleet: vec![PowerUnit {
            locomotive: key(7, 1),
            carrier,
            at: resource.from,
            available_at: Tick::new(-10_000),
            serviceable: true,
            mass: Kg::new(5_000),
            length: Mm::new(2_000),
        }],
        duties,
        assignments,
    };
    let source = ContentHash::hash(b"declared individual power cycle");
    let script = MovementScript {
        input: source,
        epoch: ScenarioEpoch::new(UtcMillis::new(0), source),
        resources: vec![resource],
        roster,
        runs,
    };
    (
        script,
        ReplayOptions {
            departures: Some(departures),
            ..Default::default()
        },
        power,
    )
}

fn fuel(script: &MovementScript, power: &PowerPlan, opening: u64) -> FuelPlan {
    FuelPlan {
        rates: FuelRateCard {
            id: "synthetic-head-travel".into(),
            version: 1,
            ml_per_hour: [3_600; 9],
        },
        tanks: power
            .fleet
            .iter()
            .map(|unit| FuelTank {
                locomotive: unit.locomotive,
                capacity_ml: 100,
                opening_ml: opening,
            })
            .collect(),
        pads: (1..=2)
            .map(|id| FuelPad {
                id,
                at: AnchorId::new(u128::from(id)),
                capacity_ml: 100,
                opening_ml: 0,
            })
            .collect(),
        supplies: vec![],
        refuels: vec![],
        notches: script
            .runs
            .iter()
            .map(|run| FuelNotch {
                train: run.train,
                notch: 1,
            })
            .collect(),
        meter_at: vec![],
        continuation: None,
    }
}
fn guards(power: PowerPlan, fuel: FuelPlan) -> ReplayGuards {
    ReplayGuards {
        power: Some(power),
        fuel: Some(fuel),
        ..Default::default()
    }
}
fn tank(replay: &MovementReplay) -> FuelTankState {
    replay.fuel_state().unwrap().unwrap().tanks[0]
}
fn consumed(replay: &MovementReplay) -> u64 {
    replay
        .fuel_events()
        .iter()
        .map(|event| match event.kind {
            FuelEventKind::Consumed { millilitres, .. } => millilitres,
            _ => 0,
        })
        .sum()
}
fn assert_atomic_refusal(replay: &mut MovementReplay) -> MovementError {
    let checkpoint = replay.checkpoint();
    let report = replay.report();
    let fuel = replay.fuel_state().unwrap();
    let power = replay.power_state().unwrap();
    let events = replay.fuel_events().to_vec();
    let action_keys = replay.fuel_action_keys().to_vec();
    let error = replay.step().expect_err("invalid next event must refuse");
    assert_eq!(
        replay.checkpoint().bytes(),
        checkpoint.bytes(),
        "failed event changed checkpoint or pending queue"
    );
    assert_eq!(
        replay.report(),
        report,
        "failed fuel event changed movement progress"
    );
    assert_eq!(
        replay.fuel_state().unwrap(),
        fuel,
        "failed event changed fuel stocks"
    );
    assert_eq!(
        replay.power_state().unwrap(),
        power,
        "failed entry acquired or relocated power"
    );
    assert_eq!(
        replay.fuel_events(),
        events,
        "failed event published a quantity fact"
    );
    assert_eq!(
        replay.fuel_action_keys(),
        action_keys,
        "failed action leaked as a commit"
    );
    error
}

#[test]
fn fuel_context_roundtrip() {
    use std::error::Error;
    let locomotive = key(7, 17);
    let train = key(2, 8);
    for (cause, expected) in [
        (
            FuelError::TankShortage {
                locomotive,
                train,
                unit: UnitId::new_checked(42),
                available_ml: 7,
                required_ml: 25,
            },
            "TankShortage locomotive=17 train=8 unit=42 available_ml=7 required_ml=25",
        ),
        (
            FuelError::PadShortage {
                pad: 3,
                available_ml: 4,
                requested_ml: 12,
            },
            "PadShortage pad=3 available_ml=4 requested_ml=12",
        ),
        (
            FuelError::RefuelLocation {
                locomotive,
                pad: 5,
                actual: AnchorId::new(2),
                required: AnchorId::new(6),
            },
            "RefuelLocation locomotive=17 pad=5 actual=2 required=6",
        ),
        (
            FuelError::LocomotiveHeld { locomotive, train },
            "LocomotiveHeld locomotive=17 train=8",
        ),
    ] {
        let error = MovementError::from(cause.clone());
        eprintln!("checking typed source and exact figures in {error}");
        assert_eq!(
            error.source().unwrap().downcast_ref::<FuelError>(),
            Some(&cause)
        );
        assert_eq!(error.to_string(), format!("physical fuel: {expected}"));
    }
}

#[test]
fn nonfuel_is_not_fuel() {
    for error in [
        MovementError::CrewHold {
            train: key(2, 1),
            candidates: vec![],
        },
        MovementError::TurnoutConflict {
            anchor: AnchorId::new(9),
            first_train: key(2, 1),
            first_step: 3,
            second_train: key(2, 2),
            second_step: 4,
        },
    ] {
        eprintln!("checking unrelated refusal {error}");
        assert!(!error.to_string().to_lowercase().contains("fuel"));
    }
}

#[test]
fn shortage_is_atomic() {
    let (script, options, power) = fixture();
    let plan = fuel(&script, &power, 0);
    let guards = guards(power, plan);
    let mut replay =
        MovementReplay::with_guards(script.clone(), options.clone(), guards.clone()).unwrap();
    replay.run_until_with_context(Tick::new(-1), 100).unwrap();
    let saved = replay.checkpoint();
    let mut restored =
        MovementReplay::restore_with_guards(script, options, guards, saved.bytes(), saved.digest())
            .unwrap();
    let mut attempted = None;
    for source in [&mut replay, &mut restored] {
        let failure = source.run_until_with_context(Tick::ZERO, 100).unwrap_err();
        eprintln!("failed movement at unchanged prefix: {failure}");
        assert_eq!(failure.event.t, Tick::ZERO);
        assert_eq!(failure.event.phase, Phase::Movement);
        let single = source.step_with_context().unwrap_err();
        assert_eq!(single.event, failure.event);
        assert_eq!(single.to_string(), failure.to_string());
        if let Some(prior) = attempted.replace(failure.event) {
            assert_eq!(prior, failure.event);
        }
        assert!(
            matches!(*failure.cause, MovementError::Fuel(FuelError::TankShortage {
            locomotive, train, available_ml: 0, required_ml: 10, ..
        }) if locomotive == key(7, 1) && train == key(2, 1))
        );
        assert_eq!(source.checkpoint().bytes(), saved.bytes());
        assert_eq!(tank(source).millilitres, 0);
        assert_eq!(consumed(source), 0);
        assert!(source.fuel_events().is_empty());
        assert_eq!(source.power_state().unwrap().unwrap()[0].train, None);
        assert!(matches!(
            assert_atomic_refusal(source),
            MovementError::Fuel(FuelError::TankShortage { .. })
        ));
    }
}

#[test]
fn burns_only_entered_head_travel_without_overlapping_tail_or_waiting() {
    let (mut script, mut options, mut power) = fixture();
    let onward = resource(2, 2, 3);
    script.runs.truncate(1);
    script.runs[0].steps.push(RunStep {
        unit: onward.unit,
        from: onward.from,
        to: onward.to,
        enter: Tick::new(10_000),
        exit: Tick::new(20_000),
        clear: Tick::new(23_000),
    });
    script.resources.push(onward);
    options.departures.as_mut().unwrap().truncate(1);
    power.duties.truncate(1);
    power.assignments.truncate(1);
    power.duties[0].to = AnchorId::new(3);
    power.duties[0].occupied = window(0, 23_000);
    let mut plan = fuel(&script, &power, 100);
    plan.meter_at = [0, 10_000, 13_000, 20_000, 23_000, 40_000]
        .map(Tick::new)
        .to_vec();
    let mut replay = MovementReplay::with_guards(script, options, guards(power, plan)).unwrap();
    replay.run_until(Tick::new(9_999), 100).unwrap();
    assert_eq!(
        tank(&replay).millilitres,
        100,
        "no future travel is spent at entry"
    );
    assert!(replay.fuel_events().is_empty());
    replay.run_until(Tick::new(10_000), 100).unwrap();
    assert_eq!(tank(&replay).millilitres, 90);
    replay.run_until(Tick::new(13_000), 100).unwrap();
    assert_eq!(tank(&replay).millilitres, 87, "earlier tail adds no burn");
    assert_eq!(
        replay.power_state().unwrap().unwrap()[0].train,
        Some(key(2, 1))
    );
    replay.run(100).unwrap();
    assert_eq!(consumed(&replay), 20);
    assert_eq!(tank(&replay).millilitres, 80);
    assert_eq!(tank(&replay).remainder, 0);
    let intervals: Vec<_> = replay
        .fuel_events()
        .iter()
        .filter_map(|event| match &event.kind {
            FuelEventKind::Consumed {
                interval,
                light_engine,
                ..
            } => {
                assert_eq!(interval.end, event.committed_by.t);
                assert!(!light_engine);
                Some(*interval)
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        intervals,
        vec![
            window(0, 10_000),
            window(10_000, 13_000),
            window(13_000, 20_000)
        ]
    );
    assert_eq!(replay.usage().count(), 2);
    assert_eq!(replay.report().distance_mm, 20_000);
    assert_eq!(replay.report().kg_mm.get(), 120_000_000);
}

#[test]
fn reused_named_engine_needs_real_pad_fuel_after_rear_release() {
    let (script, options, power) = fixture();
    let mut plan = fuel(&script, &power, 10);
    plan.notches[1].notch = 8;
    plan.rates.ml_per_hour[8] = 7_200;
    let mut dry = MovementReplay::with_guards(
        script.clone(),
        options.clone(),
        guards(power.clone(), plan.clone()),
    )
    .unwrap();
    dry.run_until(Tick::new(17_999), 100).unwrap();
    assert_eq!(tank(&dry).millilitres, 0);
    assert!(
        matches!(assert_atomic_refusal(&mut dry), MovementError::Fuel(FuelError::TankShortage { locomotive, train, available_ml: 0, required_ml: 20, .. }) if locomotive == key(7, 1) && train == key(2, 2))
    );
    plan.supplies.push(FuelSupply {
        id: 1,
        pad: 2,
        at: Tick::new(13_000),
        millilitres: 30,
    });
    plan.refuels.push(FuelRefuel {
        id: 1,
        pad: 2,
        locomotive: key(7, 1),
        at: Tick::new(13_000),
        millilitres: 20,
    });
    let mut replay = MovementReplay::with_guards(script, options, guards(power, plan)).unwrap();
    replay.run_until(Tick::new(12_999), 100).unwrap();
    assert_eq!(replay.fuel_state().unwrap().unwrap().pads[1].millilitres, 0);
    assert_eq!(
        replay.power_state().unwrap().unwrap()[0].train,
        Some(key(2, 1))
    );
    replay.run_until(Tick::new(13_000), 100).unwrap();
    assert_eq!(tank(&replay).millilitres, 20);
    assert_eq!(
        replay.fuel_state().unwrap().unwrap().pads[1].millilitres,
        10
    );
    let actual = replay.power_state().unwrap().unwrap()[0];
    assert_eq!(actual.at, AnchorId::new(2));
    assert_eq!(actual.train, None);
    assert_eq!(actual.available_at, Tick::new(18_000));
    assert_eq!(
        replay.fuel_events()[1].committed_by.phase,
        Phase::InfraChange
    );
    assert_eq!(replay.fuel_events()[2].committed_by.phase, Phase::Grant);
    assert!(replay.fuel_events()[1].committed_by < replay.fuel_events()[2].committed_by);
    replay.run(100).unwrap();
    assert_eq!(consumed(&replay), 30);
    assert_eq!(tank(&replay).millilitres, 0);
    assert_eq!(tank(&replay).remainder, 0);
}

#[test]
fn multi_engine_shortage_is_atomic_and_isolated_engines_burn_nothing() {
    let (mut script, mut options, mut power) = fixture();
    let mut second = power.fleet[0];
    second.locomotive = key(7, 2);
    power.fleet.push(second);
    script.runs[0].steps[0].clear = Tick::new(15_000);
    script.runs[1].steps[0].enter = Tick::new(20_000);
    script.runs[1].steps[0].exit = Tick::new(30_000);
    script.runs[1].steps[0].clear = Tick::new(35_000);
    for row in options.departures.as_mut().unwrap() {
        row.locomotive_mass = Kg::new(10_000);
        row.locomotive_length = Mm::new(4_000);
    }
    for (duty, run) in power.duties.iter_mut().zip(&script.runs) {
        duty.occupied = window(run.steps[0].enter.get(), run.steps[0].clear.get());
        duty.locomotives = 2;
        duty.powered = 2;
    }
    for row in &mut power.assignments {
        row.units.push(PowerUse {
            locomotive: key(7, 2),
            powered: true,
        });
    }
    let mut plan = fuel(&script, &power, 20);
    plan.tanks[1].opening_ml = 0;
    let mut blocked = MovementReplay::with_guards(
        script.clone(),
        options.clone(),
        guards(power.clone(), plan.clone()),
    )
    .unwrap();
    assert!(
        matches!(assert_atomic_refusal(&mut blocked), MovementError::Fuel(FuelError::TankShortage { locomotive, .. }) if locomotive == key(7, 2))
    );
    assert!(blocked.fuel_events().is_empty());
    for row in &mut power.assignments {
        row.units[1].powered = false;
    }
    for row in &mut power.duties {
        row.powered = 1;
    }
    let mut isolated = MovementReplay::with_guards(script, options, guards(power, plan)).unwrap();
    isolated.run(100).unwrap();
    assert_eq!(consumed(&isolated), 20);
    assert!(isolated.fuel_events().iter().all(|row| matches!(row.kind, FuelEventKind::Consumed { locomotive, .. } if locomotive == key(7, 1))));
    assert_eq!(
        isolated.fuel_state().unwrap().unwrap().tanks[1].millilitres,
        0
    );
}

#[test]
fn fractional_stock_cannot_be_spent_before_it_exists() {
    let (script, options, power) = fixture();
    let mut plan = fuel(&script, &power, 1);
    plan.rates.ml_per_hour[1] = 361;
    let mut replay = MovementReplay::with_guards(script, options, guards(power, plan)).unwrap();
    assert!(matches!(
        assert_atomic_refusal(&mut replay),
        MovementError::Fuel(FuelError::TankShortage {
            available_ml: 1,
            required_ml: 2,
            ..
        })
    ));
}

#[test]
fn refuel_requires_actual_location_clear_power_and_conserved_capacity() {
    let (script, options, power) = fixture();
    for plant in 0..6 {
        let mut plan = fuel(&script, &power, 50);
        plan.pads[0].opening_ml = 10;
        plan.pads[1].opening_ml = 10;
        let mut at = -1;
        let mut pad = 1;
        match plant {
            0 => pad = 2,
            1 => {
                at = 10_000;
                pad = 2;
            }
            2 => at = 13_000,
            3 => plan.pads[0].opening_ml = 0,
            4 => plan.tanks[0].opening_ml = 100,
            _ => {
                plan.pads[0].opening_ml = 100;
                plan.supplies.push(FuelSupply {
                    id: 1,
                    pad: 1,
                    at: Tick::new(-2),
                    millilitres: 1,
                });
            }
        }
        plan.refuels.push(FuelRefuel {
            id: 1,
            pad,
            locomotive: key(7, 1),
            at: Tick::new(at),
            millilitres: 1,
        });
        let mut replay = MovementReplay::with_guards(
            script.clone(),
            options.clone(),
            guards(power.clone(), plan),
        )
        .unwrap();
        if plant == 1 || plant == 2 {
            replay.run_until(Tick::new(at - 1), 100).unwrap();
        }
        // Reach same-tick movement or release before the Grant refuel.
        if plant == 1 || plant == 2 {
            replay.step().unwrap();
        }
        let error = assert_atomic_refusal(&mut replay);
        assert!(
            match plant {
                0 | 2 => matches!(error, MovementError::Fuel(FuelError::RefuelLocation { .. })),
                1 => matches!(error, MovementError::Fuel(FuelError::LocomotiveHeld { .. })),
                3 => matches!(error, MovementError::Fuel(FuelError::PadShortage { .. })),
                4 => matches!(error, MovementError::Fuel(FuelError::TankCapacity { .. })),
                _ => matches!(error, MovementError::Fuel(FuelError::PadCapacity { .. })),
            },
            "refuel plant {plant}: {error:?}"
        );
    }
}

#[test]
fn departure_cannot_use_a_later_same_tick_refuel() {
    let (script, options, power) = fixture();
    let mut plan = fuel(&script, &power, 0);
    plan.pads[0].opening_ml = 20;
    plan.refuels.push(FuelRefuel {
        id: 1,
        pad: 1,
        locomotive: key(7, 1),
        at: Tick::ZERO,
        millilitres: 20,
    });
    let mut replay = MovementReplay::with_guards(script, options, guards(power, plan)).unwrap();
    assert!(matches!(
        assert_atomic_refusal(&mut replay),
        MovementError::Fuel(FuelError::TankShortage { .. })
    ));
    assert_eq!(replay.report().events, 0);
}

#[test]
fn meters_preserve_carry_across_rates_and_checkpoint_every_actual_prefix() {
    let (script, options, power) = fixture();
    let mut plan = fuel(&script, &power, 10);
    plan.rates.ml_per_hour[1] = 137;
    plan.rates.ml_per_hour[8] = 257;
    plan.notches[1].notch = 8;
    let mut unsplit = MovementReplay::with_guards(
        script.clone(),
        options.clone(),
        guards(power.clone(), plan.clone()),
    )
    .unwrap();
    unsplit.run(100).unwrap();
    assert_eq!(consumed(&unsplit), 1);
    assert_eq!(tank(&unsplit).millilitres, 9);
    assert_eq!(tank(&unsplit).remainder, 340_000);
    plan.meter_at = [
        0, 1, 2_500, 9_999, 10_000, 13_000, 18_000, 18_500, 27_999, 28_000, 31_000,
    ]
    .map(Tick::new)
    .to_vec();
    let guarded = guards(power, plan);
    let make =
        || MovementReplay::with_guards(script.clone(), options.clone(), guarded.clone()).unwrap();
    let mut full = make();
    full.run(100).unwrap();
    assert_eq!(full.fuel_state().unwrap(), unsplit.fuel_state().unwrap());
    assert_eq!(consumed(&full), consumed(&unsplit));
    assert_eq!(full.planned_runs(), script.runs);
    assert_eq!(full.track_resources(), script.resources);
    assert_eq!(
        full.fuel_action_keys()
            .iter()
            .filter(|key| key.phase == Phase::Observe)
            .map(|key| key.t)
            .collect::<Vec<_>>(),
        guarded.fuel.as_ref().unwrap().meter_at,
        "also retain each meter that committed while the engine was idle"
    );
    assert!(
        full.fuel_events()
            .iter()
            .any(|event| matches!(event.kind, FuelEventKind::Consumed { millilitres: 0, .. })),
        "fractional time remains visible before a whole ml accrues"
    );
    let mut observed = make();
    observed.run_until(Tick::new(2_500), 100).unwrap();
    assert_eq!(tank(&observed).millilitres, 10);
    assert_eq!(tank(&observed).remainder, 342_500);
    assert!(
        observed
            .fuel_events()
            .iter()
            .all(|event| event.committed_by.t <= Tick::new(2_500))
    );
    let mut prefix = make();
    loop {
        let cp = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_guards(
            script.clone(),
            options.clone(),
            guarded.clone(),
            cp.bytes(),
            cp.digest(),
        )
        .unwrap();
        assert_eq!(restored.fuel_events(), prefix.fuel_events());
        assert_eq!(restored.fuel_action_keys(), prefix.fuel_action_keys());
        assert_eq!(restored.fuel_state().unwrap(), prefix.fuel_state().unwrap());
        restored.run(100).unwrap();
        assert_eq!(restored.checkpoint().bytes(), full.checkpoint().bytes());
        assert_eq!(restored.fuel_events(), full.fuel_events());
        assert_eq!(restored.fuel_action_keys(), full.fuel_action_keys());
        let mut drift = guarded.clone();
        drift.fuel.as_mut().unwrap().rates.version += 1;
        assert!(
            MovementReplay::restore_with_guards(
                script.clone(),
                options.clone(),
                drift,
                cp.bytes(),
                cp.digest()
            )
            .is_err()
        );
        if prefix.step().unwrap().is_none() {
            break;
        }
    }
}

#[test]
fn fuel_requires_exact_named_fleet_notches_and_unique_schedules() {
    let (script, options, power) = fixture();
    let plan = fuel(&script, &power, 100);
    assert!(matches!(
        MovementReplay::with_guards(
            script.clone(),
            options.clone(),
            ReplayGuards {
                fuel: Some(plan.clone()),
                ..Default::default()
            }
        ),
        Err(MovementError::Fuel(FuelError::NamedPowerRequired))
    ));
    for plant in 0..8 {
        let mut candidate = plan.clone();
        match plant {
            0 => candidate.tanks.clear(),
            1 => candidate.tanks[0].locomotive = key(7, 2),
            2 => candidate.notches.truncate(1),
            3 => candidate.notches[0].notch = 9,
            4 => candidate.meter_at = vec![Tick::ZERO, Tick::ZERO],
            5 => candidate.pads.push(candidate.pads[0]),
            6 => {
                candidate.supplies = vec![
                    FuelSupply {
                        id: 1,
                        pad: 1,
                        at: Tick::new(-2),
                        millilitres: 1,
                    },
                    FuelSupply {
                        id: 1,
                        pad: 1,
                        at: Tick::new(-1),
                        millilitres: 1,
                    },
                ]
            }
            _ => {
                candidate.refuels = vec![
                    FuelRefuel {
                        id: 1,
                        pad: 1,
                        locomotive: key(7, 1),
                        at: Tick::new(-2),
                        millilitres: 1,
                    },
                    FuelRefuel {
                        id: 1,
                        pad: 1,
                        locomotive: key(7, 1),
                        at: Tick::new(-1),
                        millilitres: 1,
                    },
                ]
            }
        }
        assert!(
            matches!(
                MovementReplay::with_guards(
                    script.clone(),
                    options.clone(),
                    guards(power.clone(), candidate)
                ),
                Err(MovementError::Fuel(FuelError::InvalidPlan(_)))
            ),
            "fuel input plant {plant}"
        );
    }
    let mut plain =
        MovementReplay::with_resources(script.clone(), options.clone(), None, Some(power.clone()))
            .unwrap();
    let mut explicit = MovementReplay::with_guards(
        script,
        options,
        ReplayGuards {
            power: Some(power),
            fuel: None,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(plain.checkpoint().bytes(), explicit.checkpoint().bytes());
    plain.run(100).unwrap();
    explicit.run(100).unwrap();
    assert_eq!(plain.checkpoint().bytes(), explicit.checkpoint().bytes());
    assert!(plain.fuel_events().is_empty());
    assert_eq!(plain.fuel_state().unwrap(), None);
}

#[test]
fn locomotive_only_travel_burns_fuel_without_creating_car_usage() {
    let (mut script, mut options, mut power) = fixture();
    script
        .roster
        .release(key(2, 1), RailroadId::new_checked(1))
        .unwrap();
    script.roster.assemble_locomotive_only(key(2, 1)).unwrap();
    script.runs.truncate(1);
    script.runs[0].steps[0].clear = Tick::new(12_000);
    let departures = options.departures.as_mut().unwrap();
    departures.truncate(1);
    departures[0].cars.clear();
    departures[0].car_mass = Kg::ZERO;
    departures[0].car_length = Mm::ZERO;
    power.duties.truncate(1);
    power.duties[0].occupied = window(0, 12_000);
    power.assignments.truncate(1);
    let plan = fuel(&script, &power, 10);
    let mut replay = MovementReplay::with_guards(script, options, guards(power, plan)).unwrap();
    replay.run(100).unwrap();
    assert_eq!(consumed(&replay), 10);
    assert_eq!(replay.report().car_mm.get(), 0);
    assert_eq!(replay.departures().count(), 0);
    assert_eq!(replay.arrivals().count(), 0);
    assert!(matches!(
        replay.fuel_events()[0].kind,
        FuelEventKind::Consumed {
            light_engine: true,
            ..
        }
    ));
}

#[test]
fn authored_row_order_does_not_change_fuel_replay_identity() {
    let (script, options, power) = fixture();
    let mut plan = fuel(&script, &power, 20);
    plan.meter_at = vec![Tick::new(2_500), Tick::new(19_000)];
    plan.supplies = vec![
        FuelSupply {
            id: 2,
            pad: 2,
            at: Tick::new(12_000),
            millilitres: 2,
        },
        FuelSupply {
            id: 1,
            pad: 2,
            at: Tick::new(12_001),
            millilitres: 2,
        },
    ];
    plan.refuels = vec![
        FuelRefuel {
            id: 2,
            pad: 2,
            locomotive: key(7, 1),
            at: Tick::new(13_000),
            millilitres: 1,
        },
        FuelRefuel {
            id: 1,
            pad: 2,
            locomotive: key(7, 1),
            at: Tick::new(13_001),
            millilitres: 1,
        },
    ];
    let mut reversed = plan.clone();
    reversed.pads.reverse();
    reversed.notches.reverse();
    reversed.supplies.reverse();
    reversed.refuels.reverse();
    reversed.meter_at.reverse();
    let mut first =
        MovementReplay::with_guards(script.clone(), options.clone(), guards(power.clone(), plan))
            .unwrap();
    let mut second = MovementReplay::with_guards(script, options, guards(power, reversed)).unwrap();
    assert_eq!(first.checkpoint().bytes(), second.checkpoint().bytes());
    first.run(100).unwrap();
    second.run(100).unwrap();
    assert_eq!(first.checkpoint().bytes(), second.checkpoint().bytes());
    assert_eq!(first.fuel_events(), second.fuel_events());
}

fn fuel_phase_case(extra_meter: bool) -> (MovementReplay, FuelPlan) {
    let (mut script, mut options, mut power) = fixture();
    script.resources.push(resource(2, 3, 4));
    let mut plan = fuel(&script, &power, 10);
    plan.rates.ml_per_hour[1] = 137;
    plan.rates.ml_per_hour[8] = 257;
    plan.notches[1].notch = 8;
    plan.pads[1].opening_ml = 20;
    plan.pads.push(FuelPad {
        id: 3,
        at: AnchorId::new(3),
        capacity_ml: 100,
        opening_ml: 7,
    });
    plan.supplies.push(FuelSupply {
        id: 1,
        pad: 2,
        at: Tick::new(12_500),
        millilitres: 10,
    });
    plan.refuels.push(FuelRefuel {
        id: 1,
        pad: 2,
        locomotive: key(7, 1),
        at: Tick::new(13_000),
        millilitres: 5,
    });
    plan.meter_at = vec![Tick::new(2_500)];
    if extra_meter {
        plan.meter_at.push(Tick::new(5_000));
    }
    let original = plan.clone();
    script.runs.truncate(1);
    options.departures.as_mut().unwrap().truncate(1);
    power.duties.truncate(1);
    power.assignments.truncate(1);
    plan.notches.truncate(1);
    (
        MovementReplay::with_guards(script, options, guards(power, plan)).unwrap(),
        original,
    )
}

fn loaded_fuel_phase(mut plan: FuelPlan) -> (MovementScript, ReplayOptions, ReplayGuards) {
    let (mut script, mut options, mut power) = fixture();
    script.runs.retain(|run| run.train == key(2, 2));
    options
        .departures
        .as_mut()
        .unwrap()
        .retain(|row| row.train == key(2, 2));
    power.duties.retain(|row| row.train == key(2, 2));
    power.assignments.retain(|row| row.train == key(2, 2));
    power.fleet[0].at = AnchorId::new(2);
    power.fleet[0].available_at = Tick::new(18_000);
    plan.notches.retain(|row| row.train == key(2, 2));
    plan.supplies.retain(|row| row.at > Tick::new(13_000));
    plan.refuels.retain(|row| row.at > Tick::new(13_000));
    plan.meter_at.retain(|at| *at > Tick::new(13_000));
    (script, options, guards(power, plan))
}

#[test]
fn continuation_keeps_actual_stocks_fractional_carry_and_original_opening_basis() {
    let (mut empty, mut original) = fuel_phase_case(false);
    empty.run_until(Tick::new(13_000), 100).unwrap();
    let seed = empty.fuel_continuation(Tick::new(13_000)).unwrap();
    assert_eq!(seed.through(), Tick::new(13_000));
    assert_eq!(tank(&empty).millilitres, 15);
    assert_eq!(tank(&empty).remainder, 1_370_000);
    assert_eq!(
        original.tanks[0].opening_ml, 10,
        "carried stock must not replace the monetary lot's opening quantity"
    );
    let (mut control_script, control_options, control_power) = fixture();
    control_script.resources.push(resource(2, 3, 4));
    let mut control = MovementReplay::with_guards(
        control_script,
        control_options,
        guards(control_power, original.clone()),
    )
    .unwrap();
    control.run(100).unwrap();
    original.continuation = Some(seed);
    let (script, options, guarded) = loaded_fuel_phase(original);
    let make =
        || MovementReplay::with_guards(script.clone(), options.clone(), guarded.clone()).unwrap();
    let mut full = make();
    assert_eq!(full.fuel_state().unwrap(), empty.fuel_state().unwrap());
    assert!(
        full.fuel_events().is_empty(),
        "a handoff must not fabricate purchases, transfers or prior burn"
    );
    full.run(100).unwrap();
    assert_eq!(full.fuel_state().unwrap(), control.fuel_state().unwrap());
    assert_eq!(consumed(&empty) + consumed(&full), consumed(&control));
    assert_eq!(tank(&full).millilitres, 14);
    assert_eq!(tank(&full).remainder, 340_000);
    assert_eq!(
        full.fuel_state().unwrap().unwrap().pads[2].millilitres,
        7,
        "unvisited empty-only yard inventory survives the next phase"
    );
    let mut prefix = make();
    loop {
        let saved = prefix.checkpoint();
        let mut resumed = MovementReplay::restore_with_guards(
            script.clone(),
            options.clone(),
            guarded.clone(),
            saved.bytes(),
            saved.digest(),
        )
        .unwrap();
        assert_eq!(resumed.fuel_state().unwrap(), prefix.fuel_state().unwrap());
        resumed.run(100).unwrap();
        assert_eq!(resumed.checkpoint().bytes(), full.checkpoint().bytes());
        assert_eq!(resumed.fuel_events(), full.fuel_events());
        if prefix.step().unwrap().is_none() {
            break;
        }
    }
}

#[test]
fn continuation_requires_committed_release_and_never_skips_boundary_events() {
    let (mut replay, _) = fuel_phase_case(false);
    for until in [-1, 0, 10_000, 12_999] {
        replay.run_until(Tick::new(until), 100).unwrap();
        let before = replay.checkpoint();
        assert!(
            replay.fuel_continuation(Tick::new(until)).is_err(),
            "unreleased prefix {until}"
        );
        assert!(
            replay.fuel_continuation(Tick::new(13_000)).is_err(),
            "pending work cannot be skipped by declaring a later handoff"
        );
        assert_eq!(replay.checkpoint().bytes(), before.bytes());
    }
    replay.run_until(Tick::new(13_000), 100).unwrap();
    assert!(replay.fuel_continuation(Tick::new(12_999)).is_err());
    assert!(replay.fuel_continuation(Tick::new(13_000)).is_ok());

    let (mut script, mut options, mut power) = fixture();
    script.runs.truncate(1);
    options.departures.as_mut().unwrap().truncate(1);
    power.duties.truncate(1);
    power.assignments.truncate(1);
    options.possessions.push(ScheduledPossession {
        id: key(4, 50),
        units: vec![UnitId::new_checked(1)],
        requested: window(40_000, 50_000),
        grant_at: Tick::new(40_000),
        work_start: Tick::new(40_000),
        work_complete: Tick::new(50_000),
        release_at: Tick::new(50_000),
    });
    let plan = fuel(&script, &power, 100);
    let mut with_future_work =
        MovementReplay::with_guards(script, options, guards(power, plan)).unwrap();
    with_future_work.run_until(Tick::new(13_000), 100).unwrap();
    assert!(with_future_work.report().pending > 0);
    assert!(
        with_future_work
            .fuel_continuation(Tick::new(13_000))
            .is_ok(),
        "unrelated future infrastructure work must not prevent a completed fuel handoff"
    );
    assert!(
        with_future_work
            .fuel_continuation(Tick::new(40_000))
            .is_err(),
        "a pending infrastructure event at the declared boundary still must commit"
    );
}

#[test]
fn an_empty_source_can_hand_off_before_tick_zero_without_a_time_shift() {
    let (script, options, power) = fixture();
    let plan = fuel(&script, &power, 100);
    let mut empty_script = script.clone();
    let mut empty_options = options.clone();
    let mut empty_power = power.clone();
    let mut empty_plan = plan.clone();
    empty_script.runs.clear();
    empty_options.departures = Some(vec![]);
    empty_power.duties.clear();
    empty_power.assignments.clear();
    empty_plan.notches.clear();
    let empty =
        MovementReplay::with_guards(empty_script, empty_options, guards(empty_power, empty_plan))
            .unwrap();
    let seed = empty.fuel_continuation(Tick::new(-1)).unwrap();
    let mut plan = plan;
    plan.continuation = Some(seed);
    let mut next = MovementReplay::with_guards(script, options, guards(power, plan)).unwrap();
    assert_eq!(next.step().unwrap().unwrap().t, Tick::ZERO);
    next.run(100).unwrap();
    assert_eq!(consumed(&next), 20);
}

#[test]
fn continuation_rejects_inventory_resets_clock_resets_and_replayed_receipts() {
    let (mut empty, mut original) = fuel_phase_case(false);
    empty.run_until(Tick::new(13_000), 100).unwrap();
    original.continuation = Some(empty.fuel_continuation(Tick::new(13_000)).unwrap());
    let (script, options, guarded) = loaded_fuel_phase(original);
    for plant in 0..11 {
        let mut candidate = guarded.clone();
        let mut script = script.clone();
        let plan = candidate.fuel.as_mut().unwrap();
        match plant {
            0 => plan.tanks[0].opening_ml = 15,
            1 => plan.tanks[0].capacity_ml = 101,
            2 => plan.pads[2].at = AnchorId::new(2),
            3 => plan.rates.version += 1,
            4 => plan.supplies.push(FuelSupply {
                id: 2,
                pad: 2,
                at: Tick::new(13_000),
                millilitres: 1,
            }),
            5 => plan.refuels.push(FuelRefuel {
                id: 2,
                pad: 2,
                locomotive: key(7, 1),
                at: Tick::new(12_999),
                millilitres: 1,
            }),
            6 => plan.meter_at.push(Tick::new(13_000)),
            7 => plan.supplies.push(FuelSupply {
                id: 1,
                pad: 2,
                at: Tick::new(13_001),
                millilitres: 1,
            }),
            8 => plan.refuels.push(FuelRefuel {
                id: 1,
                pad: 2,
                locomotive: key(7, 1),
                at: Tick::new(13_001),
                millilitres: 1,
            }),
            9 => candidate.power.as_mut().unwrap().fleet[0].available_at = Tick::new(17_999),
            _ => script.epoch = ScenarioEpoch::new(UtcMillis::new(1), script.input),
        }
        assert!(
            matches!(
                MovementReplay::with_guards(script, options.clone(), candidate),
                Err(MovementError::Fuel(FuelError::InvalidPlan(_)))
            ),
            "continuation plant {plant} escaped its physical boundary"
        );
    }
    let mut at_departure = guarded;
    at_departure.fuel.as_mut().unwrap().continuation =
        Some(empty.fuel_continuation(Tick::new(18_000)).unwrap());
    assert!(
        matches!(
            MovementReplay::with_guards(script, options, at_departure),
            Err(MovementError::Fuel(FuelError::InvalidPlan(_)))
        ),
        "a new departure at the completed-prefix boundary is not a later event"
    );
}

#[test]
fn equal_closing_stocks_from_different_actual_prefixes_cannot_substitute_in_restore() {
    let (mut first, mut original) = fuel_phase_case(false);
    let (mut other, _) = fuel_phase_case(true);
    first.run_until(Tick::new(13_000), 100).unwrap();
    other.run_until(Tick::new(13_000), 100).unwrap();
    assert_eq!(first.fuel_state().unwrap(), other.fuel_state().unwrap());
    assert_ne!(first.checkpoint().digest(), other.checkpoint().digest());
    original.continuation = Some(first.fuel_continuation(Tick::new(13_000)).unwrap());
    let (script, options, guarded) = loaded_fuel_phase(original);
    let mut loaded =
        MovementReplay::with_guards(script.clone(), options.clone(), guarded.clone()).unwrap();
    loaded.run_until(Tick::new(18_000), 100).unwrap();
    let checkpoint = loaded.checkpoint();
    for replacement in [
        Some(other.fuel_continuation(Tick::new(13_000)).unwrap()),
        None,
    ] {
        let mut changed = guarded.clone();
        changed.fuel.as_mut().unwrap().continuation = replacement;
        assert!(
            MovementReplay::restore_with_guards(
                script.clone(),
                options.clone(),
                changed,
                checkpoint.bytes(),
                checkpoint.digest()
            )
            .is_err(),
            "equal quantities alone cannot authenticate prior replay history"
        );
    }
}
