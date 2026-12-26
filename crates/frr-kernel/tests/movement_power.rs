//! Individual units remain held until committed rear clearance, then turn at
//! their actual release anchor. Timings below use 1,000 mm/s, a 10 m route,
//! a 1 m car and a 2 m locomotive: each run clears after 13,000 ms.
use frr_core::{
    ContentHash,
    key::{ConsistRevision, EntityKey, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId},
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
    rights::TravelDirection,
};
use frr_plan::{check::equipment::*, power::*};

#[path = "movement_power/positioning.rs"]
mod positioning;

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
fn only_unit(replay: &MovementReplay) -> LocomotiveState {
    let units = replay.power_state().unwrap().unwrap();
    assert_eq!(units.len(), 1);
    units[0]
}

#[test]
fn power_custody_survives_head_arrival_until_rear_clearance_and_turnaround() {
    let (script, options, power) = fixture();
    let mut replay = MovementReplay::with_resources(script, options, None, Some(power)).unwrap();
    assert_eq!(only_unit(&replay).train, None);
    replay.step().unwrap();
    assert_eq!(only_unit(&replay).train, Some(key(2, 1)));
    replay.step().unwrap();
    assert_eq!(only_unit(&replay).train, Some(key(2, 1)));
    assert_eq!(only_unit(&replay).at, AnchorId::new(1));
    replay.step().unwrap();
    assert_eq!(
        only_unit(&replay),
        LocomotiveState {
            locomotive: key(7, 1),
            at: AnchorId::new(2),
            available_at: Tick::new(18_000),
            train: None,
            last_train: Some(key(2, 1)),
        }
    );
    replay.step().unwrap();
    assert_eq!(only_unit(&replay).train, Some(key(2, 2)));
    let report = replay.run(10).unwrap();
    assert_eq!(report.events, 6);
    assert_eq!(report.kg_mm.get(), 120_000_000);
    assert_eq!(report.car_mm.get(), 20_000);
    assert_eq!(
        only_unit(&replay),
        LocomotiveState {
            locomotive: key(7, 1),
            at: AnchorId::new(1),
            available_at: Tick::new(36_000),
            train: None,
            last_train: Some(key(2, 2)),
        }
    );
}

#[test]
fn release_commits_before_equal_tick_reuse() {
    let (mut script, options, mut power) = fixture();
    power.duties[0].turnaround = DurationMs::ZERO;
    let next = &mut script.runs[1].steps[0];
    next.enter = Tick::new(13_000);
    next.exit = Tick::new(23_000);
    next.clear = Tick::new(26_000);
    power.duties[1].occupied = window(13_000, 26_000);
    let mut replay = MovementReplay::with_resources(script, options, None, Some(power)).unwrap();
    replay.run(2).unwrap();
    let release = replay.step().unwrap().unwrap();
    assert_eq!(release.phase, Phase::Release);
    assert_eq!(only_unit(&replay).train, None);
    let reuse = replay.step().unwrap().unwrap();
    assert_eq!(release.t, reuse.t);
    assert!(release < reuse);
    assert_eq!(only_unit(&replay).train, Some(key(2, 2)));
}

#[test]
fn intermediate_rear_clearance_keeps_the_locomotive_on_the_train() {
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
    let mut replay = MovementReplay::with_resources(script, options, None, Some(power)).unwrap();
    let report = replay.run(4).unwrap();
    assert_eq!(report.frontier.unwrap().t, Tick::new(13_000));
    assert_eq!(only_unit(&replay).train, Some(key(2, 1)));
    assert_eq!(only_unit(&replay).last_train, None);
    replay.run(10).unwrap();
    assert_eq!(only_unit(&replay).train, None);
    assert_eq!(only_unit(&replay).at, AnchorId::new(3));
    assert_eq!(only_unit(&replay).available_at, Tick::new(28_000));
}

#[test]
fn independent_power_plan_must_bind_exact_runs_and_departure_totals() {
    let (script, options, power) = fixture();
    for plant in 0..4 {
        let mut candidate = power.clone();
        let mut options = options.clone();
        match plant {
            0 => candidate.duties[0].occupied.end = Tick::new(12_000),
            1 => {
                candidate.duties[0].to = AnchorId::new(3);
                candidate.duties[1].from = AnchorId::new(3);
            }
            2 => options.departures.as_mut().unwrap()[0].locomotive_mass = Kg::new(5_001),
            _ => {
                candidate.fleet[0].carrier = RailroadId::new_checked(2);
                for duty in &mut candidate.duties {
                    duty.carrier = RailroadId::new_checked(2);
                }
            }
        }
        assert!(
            matches!(
                MovementReplay::with_resources(script.clone(), options, None, Some(candidate)),
                Err(MovementError::PowerBinding { .. })
            ),
            "plant {plant}"
        );
    }
    assert!(matches!(
        MovementReplay::with_resources(script, Default::default(), None, Some(power)),
        Err(MovementError::Script(
            "individual power requires admitted departure consists"
        ))
    ));
}

#[test]
fn checkpoint_replays_custody_at_every_frontier_and_rejects_power_input_drift() {
    let (script, options, power) = fixture();
    let mut full =
        MovementReplay::with_resources(script.clone(), options.clone(), None, Some(power.clone()))
            .unwrap();
    full.run(10).unwrap();
    let expected = full.checkpoint();
    let mut prefix =
        MovementReplay::with_resources(script.clone(), options.clone(), None, Some(power.clone()))
            .unwrap();
    for i in 0..=6 {
        let cp = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_resources(
            script.clone(),
            options.clone(),
            None,
            Some(power.clone()),
            cp.bytes(),
            cp.digest(),
        )
        .unwrap();
        assert_eq!(restored.report().events, i);
        assert_eq!(
            restored.power_state().unwrap(),
            prefix.power_state().unwrap()
        );
        restored.run(10).unwrap();
        assert_eq!(restored.checkpoint().bytes(), expected.bytes());
        assert!(
            MovementReplay::restore_with_options(
                script.clone(),
                options.clone(),
                cp.bytes(),
                cp.digest(),
            )
            .is_err()
        );
        let mut drift = power.clone();
        drift.fleet[0].available_at = Tick::new(-20_000);
        assert!(
            MovementReplay::restore_with_resources(
                script.clone(),
                options.clone(),
                None,
                Some(drift),
                cp.bytes(),
                cp.digest(),
            )
            .is_err()
        );
        if i < 6 {
            prefix.step().unwrap();
        }
    }
}

fn outline(half: i32, top: i32) -> Vec<Point> {
    [(-half, -100), (half, -100), (half, top), (-half, top)]
        .into_iter()
        .map(|(x_mm, z_mm)| Point { x_mm, z_mm })
        .collect()
}
fn equipment(script: &MovementScript, power: &PowerPlan) -> EquipmentPlan {
    let scenario = script.input;
    let assignments = script
        .runs
        .iter()
        .enumerate()
        .map(|(i, run)| {
            let unit = &power.fleet[0];
            let vehicles = vec![
                VehicleBasis {
                    entity: unit.locomotive,
                    lading_revision: 0,
                    kind: EquipmentKind::Locomotive,
                    length_mm: 2_000,
                    truck_centres_mm: 1_600,
                    axles: vec![
                        AxleLoad {
                            offset_mm: 100,
                            mass_kg: 2_500,
                        },
                        AxleLoad {
                            offset_mm: 1_900,
                            mass_kg: 2_500,
                        },
                    ],
                    loaded_outline: outline(400, 1_000),
                },
                VehicleBasis {
                    entity: key(3, i as u64 + 1),
                    lading_revision: 0,
                    kind: EquipmentKind::Car,
                    length_mm: 1_000,
                    truck_centres_mm: 600,
                    axles: vec![
                        AxleLoad {
                            offset_mm: 100,
                            mass_kg: 500,
                        },
                        AxleLoad {
                            offset_mm: 900,
                            mass_kg: 500,
                        },
                    ],
                    loaded_outline: outline(400, 1_000),
                },
            ];
            let step = &run.steps[0];
            let route = vec![EquipmentSpan {
                span: script.resources[0].span,
                occupied: window(step.enter.get(), step.clear.get()),
                restriction_revision: 0,
                restrictions_valid: window(0, 100_000),
                restrictions: vec![],
                rating: StructureRating {
                    revision: 0,
                    evidence: Evidence::ScenarioEnvelope(scenario),
                    valid: window(0, 100_000),
                    form: RatingForm::IndividualEquipmentTable(vec![
                        EquipmentRatingRow {
                            kind: EquipmentKind::Locomotive,
                            length_mm: 1_900..2_100,
                            normal_gross_kg: 6_000,
                            maximum_gross_kg: None,
                            max_axle_kg: None,
                        },
                        EquipmentRatingRow {
                            kind: EquipmentKind::Car,
                            length_mm: 900..1_100,
                            normal_gross_kg: 2_000,
                            maximum_gross_kg: None,
                            max_axle_kg: None,
                        },
                    ]),
                    above_normal: vec![],
                    always: vec![MovementCondition::MaximumSpeedMmS(1_000)],
                },
                clearance: Some(Clearance {
                    evidence: Evidence::ScenarioEnvelope(scenario),
                    outline: outline(1_000, 2_500),
                    tolerance_mm: 0,
                    curve: Curve::Tangent,
                }),
            }];
            let facts = EquipmentFacts {
                consist: ConsistRevision {
                    train: run.train,
                    rev: 0,
                    digest: scenario,
                },
                vehicles,
                route,
                directions: vec![if i == 0 {
                    TravelDirection::Increasing
                } else {
                    TravelDirection::Decreasing
                }],
                scenario,
            };
            EquipmentAssignment {
                proposed: facts.clone(),
                truth: facts,
                speed_mm_s: 1_000,
                granted: Default::default(),
            }
        })
        .collect();
    EquipmentPlan { assignments }
}

#[test]
fn equipment_requires_the_assigned_individual_ids_not_only_equal_totals() {
    let (script, options, power) = fixture();
    let original = equipment(&script, &power);
    let mut valid = MovementReplay::with_resources(
        script.clone(),
        options.clone(),
        Some(original.clone()),
        Some(power.clone()),
    )
    .unwrap();
    assert_eq!(valid.run(10).unwrap().events, 6);
    let mut substituted = original;
    substituted.assignments[0].proposed.vehicles[0].entity = key(7, 2);
    substituted.assignments[0].truth.vehicles[0].entity = key(7, 2);
    assert!(matches!(
        MovementReplay::with_resources(script, options, Some(substituted), Some(power)),
        Err(MovementError::PowerBinding { .. })
    ));
}

#[test]
fn entry_refusal_rolls_back_staged_power_and_preserves_retryable_frontier() {
    let (script, options, power) = fixture();
    let mut equipment = equipment(&script, &power);
    equipment.assignments[0].truth.vehicles[0].entity = key(7, 2);
    let mut replay =
        MovementReplay::with_resources(script, options, Some(equipment), Some(power)).unwrap();
    let cp = replay.checkpoint();
    let report = replay.report();
    let units = replay.power_state().unwrap();
    for _ in 0..2 {
        assert!(matches!(
            replay.step(),
            Err(MovementError::EquipmentEntry(_))
        ));
        assert_eq!(replay.checkpoint().bytes(), cp.bytes());
        assert_eq!(replay.report(), report);
        assert_eq!(replay.power_state().unwrap(), units);
        assert_eq!(replay.observations().len(), 0);
        assert_eq!(replay.usage().len(), 0);
    }
}

fn crew_plan(script: &MovementScript) -> CrewMovementPlan {
    use frr_core::service::{AssignmentId, AssignmentRef};
    use frr_crew::{
        hos::synthetic::{
            ActivityKind, ActivityRecord, DutyHistory, DutyProposal, HistoryBasis, HosRegime,
            StartKind,
        },
        roster::{Certification, CrewJob, Employee, Role, TerritoryQualification},
    };
    let scenario = script.input;
    let valid = window(-100_000, 100_000);
    let employees = (0..4)
        .map(|i| {
            let id = key(8, i + 1);
            let role = if i % 2 == 0 {
                Role::Engineer
            } else {
                Role::Conductor
            };
            Employee {
                id,
                operating_carriers: vec![RailroadId::new_checked(1)],
                terminal: if i < 2 { 1 } else { 2 },
                board_rank: 0,
                certificates: vec![Certification {
                    role,
                    jurisdiction: 7,
                    valid,
                }],
                territories: vec![TerritoryQualification {
                    territory: 9,
                    valid,
                }],
                mark_off: vec![],
                rest_windows: vec![],
                history: DutyHistory {
                    employee: id,
                    basis: HistoryBasis::DeclaredRested { scenario },
                    from: Tick::new(-1_000),
                    through: Tick::new(-1_000),
                    records: vec![],
                },
            }
        })
        .collect();
    let record = |from, to, activity| ActivityRecord {
        from: Tick::new(from),
        to: Tick::new(to),
        activity,
    };
    let calls = script
        .runs
        .iter()
        .enumerate()
        .map(|(i, run)| {
            let first = &run.steps[0];
            let last = run.steps.last().unwrap();
            TrainCrewJob {
                train: run.train,
                job: CrewJob {
                    operating_carrier: run.railroad,
                    id: AssignmentRef {
                        id: AssignmentId::new(i as u32 + 1),
                        version: 1,
                    },
                    origin: first.from.get() as u32,
                    destination: last.to.get() as u32,
                    territories: vec![9],
                    jurisdictions: vec![7],
                    call_at: Tick::new(-1_000),
                    lead_ms: 0,
                    duty: DutyProposal {
                        start: StartKind::Report,
                        suffix: vec![
                            record(
                                -1_000,
                                first.enter.get(),
                                ActivityKind::OtherMandatoryService,
                            ),
                            record(first.enter.get(), last.clear.get(), ActivityKind::Operating),
                            record(
                                last.clear.get(),
                                last.clear.get() + 1_000,
                                ActivityKind::Securement,
                            ),
                            record(
                                last.clear.get() + 1_000,
                                last.clear.get() + 2_000,
                                ActivityKind::AdministrativeHandover,
                            ),
                        ],
                    },
                },
            }
        })
        .collect();
    CrewMovementPlan {
        employees,
        actual_employees: None,
        regimes: vec![HosRegime {
            scenario,
            id: 1,
            version: 1,
            minimum_rest_ms: 5,
            max_tour_duty_ms: 60_000,
            rolling: None,
        }],
        terminals: [(AnchorId::new(1), 1), (AnchorId::new(2), 2)].into(),
        districts: script
            .resources
            .iter()
            .map(|r| {
                (
                    r.unit,
                    CrewDistrict {
                        territory: 9,
                        jurisdiction: 7,
                    },
                )
            })
            .collect(),
        calls,
    }
}

#[test]
fn combined_guards_preserve_named_crew_coverage_and_power_across_restore() {
    let (script, options, power) = fixture();
    let guards = ReplayGuards {
        equipment: Some(equipment(&script, &power)),
        crews: Some(crew_plan(&script)),
        power: Some(power),
        fuel: None,
    };
    let mut replay =
        MovementReplay::with_guards(script.clone(), options.clone(), guards.clone()).unwrap();
    assert_eq!(replay.crew_coverage().len(), 2);
    replay.run(2).unwrap();
    assert_eq!(only_unit(&replay).train, Some(key(2, 1)));
    let cp = replay.checkpoint();
    let mut restored = MovementReplay::restore_with_guards(
        script.clone(),
        options.clone(),
        guards.clone(),
        cp.bytes(),
        cp.digest(),
    )
    .unwrap();
    assert_eq!(restored.crew_coverage().len(), 2);
    assert_eq!(replay.run(10).unwrap(), restored.run(10).unwrap());
    assert_eq!(
        replay.power_state().unwrap(),
        restored.power_state().unwrap()
    );
    let mut missing_crew = guards;
    missing_crew.crews = None;
    assert!(MovementReplay::restore_with_guards(
        script, options, missing_crew, cp.bytes(), cp.digest(),
    ).is_err());
}

#[test]
fn no_failed_reservations() {
    let (script, options, power) = fixture();
    let fuel = FuelPlan {
        rates: FuelRateCard {
            id: "guarded-turn".into(),
            version: 1,
            ml_per_hour: [3600; 9],
        },
        tanks: vec![FuelTank {
            locomotive: power.fleet[0].locomotive,
            capacity_ml: 100,
            opening_ml: 100,
        }],
        pads: vec![],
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
    };
    let mut guards = ReplayGuards {
        equipment: Some(equipment(&script, &power)),
        crews: Some(crew_plan(&script)),
        power: Some(power),
        fuel: Some(fuel),
    };
    let make =
        |guards| MovementReplay::with_crew_duties(script.clone(), options.clone(), guards).unwrap();
    let mut control = make(guards.clone());
    control.run_until(Tick::new(-1), u64::MAX).unwrap();
    let coverage = control.crew_coverage().to_vec();
    let wages = control.crew_duty_journals().unwrap().unwrap();
    assert_eq!(wages.len(), 4);
    assert!(wages.iter().all(|duty| duty.released_by.is_none()));
    control.run(u64::MAX).unwrap();
    assert_eq!(control.usage().len(), 2);
    assert_eq!(only_unit(&control).last_train, Some(key(2, 2)));
    assert_eq!(
        control.fuel_state().unwrap().unwrap().tanks[0].millilitres,
        80
    );
    assert!(
        control
            .crew_duty_journals()
            .unwrap()
            .unwrap()
            .iter()
            .all(|duty| duty.released_by.is_some())
    );

    let crew = guards.crews.as_mut().unwrap();
    let mut truth = crew.employees.clone();
    truth[0].mark_off.push(window(0, 1));
    crew.actual_employees = Some(truth);
    let mut refused = make(guards);
    refused.run_until(Tick::new(-1), u64::MAX).unwrap();
    let before = refused.checkpoint();
    let prefix = refused.report();
    let tank = refused.fuel_state().unwrap().unwrap();
    let engine = only_unit(&refused);
    assert_eq!(refused.crew_coverage(), coverage);
    assert_eq!(refused.crew_duty_journals().unwrap().unwrap(), wages);
    for _ in 0..2 {
        let error = refused.step().unwrap_err();
        eprintln!("actual mark-off at entry: {error}");
        assert!(matches!(error, MovementError::CrewEntry { train, .. } if train == key(2, 1)));
        assert_eq!(refused.checkpoint().bytes(), before.bytes());
        assert_eq!(refused.report(), prefix);
        assert_eq!(refused.crew_coverage(), coverage);
        assert_eq!(refused.crew_duty_journals().unwrap().unwrap(), wages);
        assert_eq!(refused.fuel_state().unwrap().unwrap(), tank);
        assert!(refused.fuel_events().is_empty());
        assert_eq!(only_unit(&refused), engine);
        assert_eq!(refused.usage().len(), 0);
        assert_eq!(refused.observations().len(), 0);
    }
}

#[test]
fn combined_guards_keep_actual_crew_refusal_and_do_not_acquire_power() {
    let (script, options, power) = fixture();
    let mut crew = crew_plan(&script);
    let mut truth = crew.employees.clone();
    truth[0].mark_off.push(window(0, 1));
    crew.actual_employees = Some(truth);
    let guards = ReplayGuards {
        equipment: Some(equipment(&script, &power)),
        crews: Some(crew),
        power: Some(power),
        fuel: None,
    };
    let mut replay = MovementReplay::with_guards(script, options, guards).unwrap();
    assert_eq!(replay.crew_coverage()[0].engineer, key(8, 1));
    let before = replay.checkpoint();
    let units = replay.power_state().unwrap();
    for _ in 0..2 {
        assert!(matches!(
            replay.step(),
            Err(MovementError::CrewEntry { .. })
        ));
        assert_eq!(replay.checkpoint().bytes(), before.bytes());
        assert_eq!(replay.power_state().unwrap(), units);
        assert_eq!(replay.usage().count(), 0);
        assert_eq!(replay.observations().count(), 0);
    }
}
