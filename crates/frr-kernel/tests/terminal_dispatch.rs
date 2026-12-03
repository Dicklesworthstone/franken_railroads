//! Actual terminal work drives conserved setouts, pickups and onward manifests.
use frr_core::{
    ContentHash,
    key::{BlockId, EntityKey, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId, YardId},
    quantity::{DurationMs, Kg, Mm},
    service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol, WeekTime},
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        Tick, UtcMillis, ZoneRules, ZoneRulesId,
    },
};
use frr_kernel::{
    boarding::{
        BoardingInput, BoardingReplay, BoardingRow, ReadinessCause, ReadinessOrder,
        ScheduledReadiness,
    },
    entity::{Car, CarLocation, Consist, EntityRoster, SwitchWork},
    movement::{
        DepartureConsist, MovementReplay, MovementScript, RunStep, ScheduledSwitch, TrackResource,
        TrainRun,
        connection::{TrainServiceBinding, YardAnchorBinding},
        dispatch::{
            DispatchError, DispatchPlan, DispatchRequest, DispatchStatus, ParkedTrain,
            compile_dispatch,
        },
    },
    terminal::{TerminalJob, TerminalReplay, TerminalSpec},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};
use frr_plan::{
    check::{
        connections::{AmbiguityRule, PickupStop, expand_pickups},
        itinerary::CarryingLeg,
    },
    schema::PlanVersionRef,
};

fn key(kind: u8, serial: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(kind).unwrap(),
        serial,
    )
    .unwrap()
}

fn dated(symbol: u32, cutoff: u32, depart: u32, arrive: u32) -> (ScenarioEpoch, CarryingLeg) {
    let zone = ZoneRulesId::new("Fixture/TerminalDispatch").unwrap();
    let rules = PinnedZoneRules::new(
        ContentHash::hash(b"terminal dispatch UTC"),
        vec![
            ZoneRules::new(
                zone.clone(),
                UtcMillis::new(0),
                UtcMillis::new(864_000_000),
                0,
                vec![],
            )
            .unwrap(),
        ],
    )
    .unwrap();
    let calendar = OperatingCalendar::new(
        zone,
        rules.revision(),
        LocalTime::new(0, 0, 0, 0).unwrap(),
        LocalResolution::EarlierOccurrence,
    );
    let epoch = ScenarioEpoch::new(UtcMillis::new(4 * 86_400_000), calendar.digest());
    let run = ServiceRun {
        plan: PlanId::new(1),
        version: 1,
        service: ServiceSymbol::new(symbol),
        date: ServiceDate::new(0),
        section: 0,
    };
    let block = BlockId::new_checked(symbol);
    let stops = expand_pickups(
        run,
        &[
            PickupStop {
                departure: WeekTime::new(depart).unwrap(),
                pickups: vec![block],
                cutoffs: vec![(block, WeekTime::new(cutoff).unwrap())],
            },
            PickupStop {
                departure: WeekTime::new(arrive).unwrap(),
                pickups: vec![],
                cutoffs: vec![],
            },
        ],
        CivilDate::from_unix_day(4).unwrap(),
        epoch,
        &rules,
        &calendar,
        AmbiguityRule::Refuse,
    )
    .unwrap();
    (
        epoch,
        CarryingLeg {
            plan: PlanVersionRef {
                plan: run.plan,
                version: run.version,
                digest: ContentHash::hash(b"dispatch plan"),
            },
            board: stops[0].clone(),
            set_out: stops[1].clone(),
            from: YardId::new(2),
            to: YardId::new(3),
            carrier: RailroadId::new_checked(1),
            block,
            arrival: Tick::new(i64::from(arrive)),
        },
    )
}

fn track(id: u32, from: u128, to: u128) -> TrackResource {
    let from = AnchorId::new(from);
    let to = AnchorId::new(to);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([51; 32])),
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

fn script(epoch: ScenarioEpoch) -> MovementScript {
    let cars = (1..=4).map(|serial| Car {
        key: key(3, serial),
        tare: Kg::new(100),
        load: Kg::new(200),
        length: Mm::new(1_000),
    });
    let roster = EntityRoster::new(
        cars,
        [
            Consist {
                train: key(2, 1),
                cars: vec![key(3, 1), key(3, 2)],
            },
            Consist {
                train: key(2, 2),
                cars: vec![key(3, 3)],
            },
            Consist {
                train: key(2, 3),
                cars: vec![key(3, 4)],
            },
        ],
        [],
    )
    .unwrap();
    MovementScript {
        input: ContentHash::hash(b"dispatch physical source"),
        epoch,
        roster,
        resources: vec![track(1, 1, 2), track(2, 2, 3)],
        runs: vec![TrainRun {
            train: key(2, 1),
            railroad: RailroadId::new_checked(1),
            steps: vec![RunStep {
                unit: UnitId::new_checked(1),
                from: AnchorId::new(1),
                to: AnchorId::new(2),
                enter: Tick::new(100),
                exit: Tick::new(10_100),
                clear: Tick::new(12_100),
            }],
        }],
    }
}

fn terminals(servers: u16) -> Vec<TerminalSpec> {
    vec![TerminalSpec {
        yard: YardId::new(2),
        anchor: AnchorId::new(2),
        servers,
    }]
}
fn jobs() -> Vec<TerminalJob> {
    [1, 2]
        .into_iter()
        .map(|car| TerminalJob {
            car: key(3, car),
            train: key(2, 1),
            yard: YardId::new(2),
            duration: DurationMs::new(1_000),
        })
        .collect()
}

fn boarding(
    source: &MovementReplay,
    work: &TerminalReplay,
    movement: &CarryingLeg,
    cars: &[u64],
    activated_at: Tick,
) -> (BoardingReplay, BoardingInput, Vec<ReadinessCause>) {
    let row = BoardingRow {
        stop: movement.board.clone(),
        block: movement.block,
        cars: cars.iter().map(|&car| key(3, car)).collect(),
        superseded_at: None,
    };
    let mut readiness = Vec::new();
    let mut causes = Vec::new();
    for &car in &row.cars {
        let completion = work.completion(car, key(2, 1)).unwrap();
        readiness.push(ScheduledReadiness {
            boarding: row.boarding(),
            car,
            at: completion.ready_at().max(activated_at),
            order: ReadinessOrder::BeforeClose,
        });
        causes.push(ReadinessCause {
            boarding: row.boarding(),
            car,
            committed_by: completion.completed,
        });
    }
    let input = BoardingInput {
        input: ContentHash::hash(b"dispatch boarding inputs"),
        epoch: source.epoch(),
        rows: vec![row],
        readiness,
    };
    let mut replay = BoardingReplay::with_causes(input.clone(), causes.clone()).unwrap();
    assert_eq!(replay.run(100).unwrap().pending, 0);
    (replay, input, causes)
}

struct Fixture {
    script: MovementScript,
    source: MovementReplay,
    work: TerminalReplay,
    original: BoardingReplay,
    original_input: BoardingInput,
    original_causes: Vec<ReadinessCause>,
    recovery: BoardingReplay,
    express: CarryingLeg,
    replacement: CarryingLeg,
    yards: Vec<YardAnchorBinding>,
    parked: Vec<ParkedTrain>,
}

impl Fixture {
    fn new(servers: u16) -> Self {
        let (epoch, express) = dated(1, 13_600, 15_000, 25_000);
        let (_, replacement) = dated(2, 16_000, 28_000, 38_000);
        let script = script(epoch);
        let mut source = MovementReplay::new(script.clone()).unwrap();
        assert_eq!(source.run(100).unwrap().pending, 0);
        let mut work = TerminalReplay::new(&source, terminals(servers), jobs()).unwrap();
        assert_eq!(work.run(100).unwrap().completed, 2);
        let (original, original_input, original_causes) =
            boarding(&source, &work, &express, &[1, 2], Tick::new(0));
        let (recovery, _, _) = boarding(&source, &work, &replacement, &[2], Tick::new(14_500));
        Self {
            script,
            source,
            work,
            original,
            original_input,
            original_causes,
            recovery,
            express,
            replacement,
            yards: (1..=3)
                .map(|yard| YardAnchorBinding {
                    yard: YardId::new(yard),
                    anchor: AnchorId::new(u128::from(yard)),
                })
                .collect(),
            parked: [2, 3]
                .into_iter()
                .map(|train| ParkedTrain {
                    train: key(2, train),
                    yard: YardId::new(2),
                    custodian: RailroadId::new_checked(1),
                })
                .collect(),
        }
    }

    fn request(&self, car: u64, replacement: bool) -> DispatchRequest<'_> {
        let (movement, boarding, train, activated_at) = if replacement {
            (&self.replacement, &self.recovery, 3, Tick::new(14_500))
        } else {
            (&self.express, &self.original, 2, Tick::new(0))
        };
        DispatchRequest {
            car: key(3, car),
            inbound: key(2, 1),
            movement: movement.clone(),
            activated_at,
            boarding,
            target: TrainServiceBinding {
                train: key(2, train),
                run: movement.board.run(),
                board_at_stop: 0,
                set_out_at_stop: 1,
            },
        }
    }

    fn compile(&self, recovery: bool) -> DispatchPlan {
        compile_dispatch(
            &self.source,
            &self.work,
            &self.yards,
            &self.parked,
            &[self.request(1, false), self.request(2, recovery)],
        )
        .unwrap()
    }
}

fn combined_inputs(
    fixture: &Fixture,
    plan: &DispatchPlan,
) -> (MovementScript, Vec<DepartureConsist>) {
    let mut script = fixture.script.clone();
    let mut departures = vec![DepartureConsist {
        train: key(2, 1),
        cars: vec![key(3, 1), key(3, 2)],
        car_mass: Kg::new(600),
        car_length: Mm::new(2_000),
        locomotive_mass: Kg::ZERO,
        locomotive_length: Mm::ZERO,
        speed_mm_per_s: 1_000,
    }];
    for row in plan.departures() {
        let depart = row.earliest_departure.get();
        script.runs.push(TrainRun {
            train: row.service.train,
            railroad: row.carrier,
            steps: vec![RunStep {
                unit: UnitId::new_checked(2),
                from: AnchorId::new(2),
                to: AnchorId::new(3),
                enter: Tick::new(depart),
                exit: Tick::new(depart + 10_000),
                clear: Tick::new(depart + 10_000 + i64::try_from(row.car_length.get()).unwrap()),
            }],
        });
        departures.push(DepartureConsist {
            train: row.service.train,
            cars: row.cars.clone(),
            car_mass: row.car_mass,
            car_length: row.car_length,
            locomotive_mass: Kg::ZERO,
            locomotive_length: Mm::ZERO,
            speed_mm_per_s: 1_000,
        });
    }
    (script, departures)
}

#[test]
fn completed_cars_are_set_out_then_only_eligible_cars_are_loaded() {
    let fixture = Fixture::new(1);
    let before = fixture.source.checkpoint();
    let plan = fixture.compile(false);
    assert_eq!(plan.switches().len(), 3);
    assert_eq!(plan.dispositions()[0].status, DispatchStatus::Scheduled);
    assert_eq!(plan.dispositions()[1].status, DispatchStatus::Missed);
    assert_eq!(plan.dispositions()[0].set_out_at, Some(Tick::new(13_101)));
    assert_eq!(plan.dispositions()[0].pick_up_at, Some(Tick::new(13_601)));
    assert_eq!(plan.dispositions()[1].set_out_at, Some(Tick::new(14_101)));
    assert_eq!(plan.dispositions()[1].pick_up_at, None);
    assert_eq!(
        plan.roster().location(key(3, 1)),
        Some(CarLocation::Train(key(2, 2)))
    );
    assert_eq!(
        plan.roster().location(key(3, 2)),
        Some(CarLocation::External(RailroadId::new_checked(1)))
    );
    assert_eq!(plan.departures()[0].cars, vec![key(3, 3), key(3, 1)]);
    assert_eq!(
        (
            plan.departures()[0].car_mass,
            plan.departures()[0].car_length
        ),
        (Kg::new(600), Mm::new(2_000))
    );
    assert_eq!(
        plan.switches()[2].work.after,
        None,
        "the second setout must use the new head after the first car left"
    );
    assert!(
        plan.roster().consist(key(2, 1)).is_none(),
        "setting out the last car retires the inbound consist"
    );
    assert_eq!(
        fixture.source.checkpoint(),
        before,
        "compilation must not mutate physical truth"
    );
}

#[test]
fn recovery_uses_its_own_close_without_rewriting_the_original_miss() {
    let fixture = Fixture::new(1);
    let original = fixture.original.checkpoint();
    let recovery = fixture.recovery.checkpoint();
    let plan = fixture.compile(true);
    assert_eq!(plan.switches().len(), 4);
    assert_eq!(fixture.original.report().missed, 1);
    assert_eq!(fixture.original.checkpoint(), original);
    assert_eq!(fixture.recovery.checkpoint(), recovery);
    assert!(
        plan.dispositions()
            .iter()
            .all(|row| row.status == DispatchStatus::Scheduled)
    );
    assert_eq!(plan.dispositions()[1].set_out_at, Some(Tick::new(14_101)));
    assert_eq!(plan.dispositions()[1].pick_up_at, Some(Tick::new(16_001)));
    assert_eq!(plan.departures()[1].cars, vec![key(3, 4), key(3, 2)]);
    assert_eq!(plan.departures()[1].earliest_departure, Tick::new(28_000));
}

#[test]
fn simultaneous_setouts_and_input_permutations_preserve_cuts_and_manifests() {
    let fixture = Fixture::new(2);
    let first = fixture.compile(false);
    assert_eq!(first.dispositions()[0].set_out_at, Some(Tick::new(13_101)));
    assert_eq!(first.dispositions()[1].set_out_at, Some(Tick::new(13_102)));
    assert_eq!(
        first.departures()[0].cars,
        vec![key(3, 3), key(3, 1), key(3, 2)]
    );
    let mut yards = fixture.yards.clone();
    yards.reverse();
    let mut parked = fixture.parked.clone();
    parked.reverse();
    let second = compile_dispatch(
        &fixture.source,
        &fixture.work,
        &yards,
        &parked,
        &[fixture.request(2, false), fixture.request(1, false)],
    )
    .unwrap();
    assert_eq!(first.switches(), second.switches());
    assert_eq!(first.departures(), second.departures());
    assert_eq!(first.dispositions(), second.dispositions());
    assert_eq!(first.roster().encode(), second.roster().encode());
    assert_eq!(first.binding_digest(), second.binding_digest());
}

#[test]
fn compiled_transfers_execute_and_every_prefix_restores_carriage() {
    let fixture = Fixture::new(1);
    let plan = fixture.compile(true);
    let (script, departures) = combined_inputs(&fixture, &plan);
    let mut complete = MovementReplay::with_departures(
        script.clone(),
        plan.switches().to_vec(),
        departures.clone(),
    )
    .unwrap();
    complete.run_until(Tick::new(13_100), 100).unwrap();
    assert_eq!(
        complete.roster().location(key(3, 1)),
        Some(CarLocation::Train(key(2, 1)))
    );
    complete.run_until(Tick::new(13_101), 100).unwrap();
    assert_eq!(
        complete.roster().location(key(3, 1)),
        Some(CarLocation::External(RailroadId::new_checked(1)))
    );
    complete.run_until(Tick::new(13_601), 100).unwrap();
    assert_eq!(
        complete.roster().location(key(3, 1)),
        Some(CarLocation::Train(key(2, 2)))
    );
    assert!(
        !complete
            .departures()
            .any(|row| row.car == key(3, 1) && row.train == key(2, 2)),
        "loading a parked train must not fabricate actual departure"
    );
    complete.run(100).unwrap();
    assert_eq!(complete.roster().encode(), plan.roster().encode());
    let car1 = complete
        .departures()
        .find(|row| row.car == key(3, 1) && row.train == key(2, 2))
        .unwrap();
    let car2 = complete
        .departures()
        .find(|row| row.car == key(3, 2) && row.train == key(2, 3))
        .unwrap();
    assert_eq!(car1.committed_by.t, Tick::new(15_000));
    assert_eq!(car2.committed_by.t, Tick::new(28_000));
    assert!(
        complete.arrivals().any(|row| row.car == key(3, 2)
            && row.train == key(2, 3)
            && row.at == AnchorId::new(3))
    );
    let mut prefix = MovementReplay::with_departures(
        script.clone(),
        plan.switches().to_vec(),
        departures.clone(),
    )
    .unwrap();
    for count in 0..=complete.report().events {
        let checkpoint = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_departures(
            script.clone(),
            plan.switches().to_vec(),
            departures.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(restored.checkpoint(), checkpoint);
        assert_eq!(restored.roster().encode(), prefix.roster().encode());
        assert_eq!(
            restored.departures().collect::<Vec<_>>(),
            prefix.departures().collect::<Vec<_>>()
        );
        restored.run(100).unwrap();
        assert_eq!(
            restored.checkpoint(),
            complete.checkpoint(),
            "physical custody diverged after prefix {count}"
        );
        prefix.step().unwrap();
    }
    let without_pickup: Vec<_> = plan
        .switches()
        .iter()
        .filter(|row| row.work.pick_up.is_empty())
        .cloned()
        .collect();
    assert!(
        MovementReplay::with_departures(script, without_pickup, departures).is_err(),
        "a departure manifest cannot claim cars that its real switches never picked up"
    );
}

#[test]
fn pending_work_and_pending_closes_cannot_load_a_car() {
    let fixture = Fixture::new(1);
    let pending_work = TerminalReplay::new(&fixture.source, terminals(1), jobs()).unwrap();
    let plan = compile_dispatch(
        &fixture.source,
        &pending_work,
        &fixture.yards,
        &fixture.parked,
        &[fixture.request(1, false)],
    )
    .unwrap();
    assert_eq!(plan.dispositions()[0].status, DispatchStatus::AwaitingWork);
    assert!(plan.switches().is_empty());
    let pending_board = BoardingReplay::with_causes(
        fixture.original_input.clone(),
        fixture.original_causes.clone(),
    )
    .unwrap();
    let mut request = fixture.request(1, false);
    request.boarding = &pending_board;
    let plan = compile_dispatch(
        &fixture.source,
        &fixture.work,
        &fixture.yards,
        &fixture.parked,
        &[request],
    )
    .unwrap();
    assert_eq!(
        plan.dispositions()[0].status,
        DispatchStatus::AwaitingBoarding
    );
    assert_eq!(plan.switches().len(), 1);
    assert!(plan.switches()[0].work.pick_up.is_empty());
    assert_eq!(
        plan.roster().location(key(3, 1)),
        Some(CarLocation::External(RailroadId::new_checked(1)))
    );
}

#[test]
fn identity_custody_and_target_mismatches_refuse_atomically() {
    let fixture = Fixture::new(1);
    let before = fixture.source.checkpoint();
    assert!(matches!(
        compile_dispatch(
            &fixture.source,
            &fixture.work,
            &fixture.yards,
            &fixture.parked,
            &[fixture.request(1, false), fixture.request(1, false)]
        ),
        Err(DispatchError::DuplicateCar(_))
    ));
    let mut parked = fixture.parked.clone();
    parked[0].yard = YardId::new(1);
    assert!(matches!(
        compile_dispatch(
            &fixture.source,
            &fixture.work,
            &fixture.yards,
            &parked,
            &[fixture.request(1, false)]
        ),
        Err(DispatchError::WrongParkedYard(_))
    ));
    parked[0] = fixture.parked[0];
    parked[0].custodian = RailroadId::new_checked(2);
    assert!(matches!(
        compile_dispatch(
            &fixture.source,
            &fixture.work,
            &fixture.yards,
            &parked,
            &[fixture.request(1, false)]
        ),
        Err(DispatchError::WrongCustodian(_))
    ));
    let mut crossing = fixture.request(1, false);
    crossing.movement.carrier = RailroadId::new_checked(2);
    assert!(
        matches!(
            compile_dispatch(
                &fixture.source,
                &fixture.work,
                &fixture.yards,
                &parked,
                &[crossing]
            ),
            Err(DispatchError::UnsupportedHandoff { .. })
        ),
        "cutoff eligibility alone cannot authorize a change of physical custodian"
    );
    let mut yards = fixture.yards.clone();
    yards[1].anchor = AnchorId::new(99);
    assert!(matches!(
        compile_dispatch(
            &fixture.source,
            &fixture.work,
            &yards,
            &fixture.parked,
            &[fixture.request(1, false)]
        ),
        Err(DispatchError::WrongOrigin(_))
    ));
    let mut request = fixture.request(1, false);
    request.target.run.date = ServiceDate::new(1);
    assert!(matches!(
        compile_dispatch(
            &fixture.source,
            &fixture.work,
            &fixture.yards,
            &fixture.parked,
            &[request]
        ),
        Err(DispatchError::WrongService(_))
    ));
    let mut parked = fixture.parked.clone();
    parked[0].train = key(2, 1);
    assert!(matches!(
        compile_dispatch(
            &fixture.source,
            &fixture.work,
            &fixture.yards,
            &parked,
            &[fixture.request(1, false)]
        ),
        Err(DispatchError::TargetNotParked(_))
    ));
    assert_eq!(
        fixture.source.checkpoint(),
        before,
        "refusal must not partially move an earlier valid request"
    );
}

#[test]
fn forged_early_readiness_and_late_adoption_cannot_dispatch() {
    let fixture = Fixture::new(1);
    let mut input = fixture.original_input.clone();
    input.readiness[0].at = Tick::new(13_000);
    let mut forged = BoardingReplay::new(input).unwrap();
    forged.run(100).unwrap();
    assert_eq!(
        forged.report().boarded,
        1,
        "the adversarial authored input really claims eligibility"
    );
    let mut request = fixture.request(1, false);
    request.boarding = &forged;
    assert!(matches!(
        compile_dispatch(
            &fixture.source,
            &fixture.work,
            &fixture.yards,
            &fixture.parked,
            &[request]
        ),
        Err(DispatchError::ReadinessBeforeWork(_))
    ));
    let mut request = fixture.request(1, false);
    request.activated_at = Tick::new(13_601);
    assert!(matches!(
        compile_dispatch(
            &fixture.source,
            &fixture.work,
            &fixture.yards,
            &fixture.parked,
            &[request]
        ),
        Err(DispatchError::ActivationAfterClose(_))
    ));
}

#[test]
fn source_arrival_and_postarrival_membership_cannot_be_substituted() {
    let fixture = Fixture::new(1);
    let mut changed = fixture.script.clone();
    changed.runs[0].steps[0].clear = Tick::new(12_101);
    let mut changed = MovementReplay::new(changed).unwrap();
    changed.run(100).unwrap();
    assert!(matches!(
        compile_dispatch(
            &changed,
            &fixture.work,
            &fixture.yards,
            &fixture.parked,
            &[fixture.request(1, false)]
        ),
        Err(DispatchError::WorkFromAnotherArrival(_))
    ));
    let visit = ScheduledSwitch {
        at: Tick::new(12_500),
        work: SwitchWork {
            train: key(2, 1),
            after: Some(key(3, 1)),
            set_out: vec![key(3, 2)],
            pick_up: vec![],
            custodian: RailroadId::new_checked(2),
        },
    };
    let mut changed = MovementReplay::with_switches(fixture.script.clone(), vec![visit]).unwrap();
    changed.run(100).unwrap();
    assert!(
        matches!(
            compile_dispatch(
                &changed,
                &fixture.work,
                &fixture.yards,
                &fixture.parked,
                &[fixture.request(1, false)]
            ),
            Err(DispatchError::SourceChangedAfterArrival(_))
        ),
        "a postarrival source cut cannot be mistaken for unchanged arrival membership"
    );
    let unseen = MovementReplay::new(fixture.script.clone()).unwrap();
    assert!(matches!(
        compile_dispatch(
            &unseen,
            &fixture.work,
            &fixture.yards,
            &fixture.parked,
            &[fixture.request(1, false)]
        ),
        Err(DispatchError::WorkFromAnotherArrival(_))
    ));
}

#[test]
fn restored_sources_recompile_identically_and_issue_tick_is_bound() {
    let fixture = Fixture::new(1);
    let first = fixture.compile(false);
    let cp = fixture.source.checkpoint();
    let source = MovementReplay::restore(fixture.script.clone(), cp.bytes(), cp.digest()).unwrap();
    let cp = fixture.work.checkpoint();
    let work =
        TerminalReplay::restore(&source, terminals(1), jobs(), cp.bytes(), cp.digest()).unwrap();
    let cp = fixture.original.checkpoint();
    let restored_boarding = BoardingReplay::restore_with_causes(
        fixture.original_input.clone(),
        fixture.original_causes.clone(),
        cp.bytes(),
        cp.digest(),
    )
    .unwrap();
    let mut requests = vec![fixture.request(1, false), fixture.request(2, false)];
    for request in &mut requests {
        request.boarding = &restored_boarding;
    }
    let restored =
        compile_dispatch(&source, &work, &fixture.yards, &fixture.parked, &requests).unwrap();
    assert_eq!(restored.switches(), first.switches());
    assert_eq!(restored.departures(), first.departures());
    assert_eq!(restored.binding_digest(), first.binding_digest());
    requests[0].activated_at = Tick::new(1);
    let changed =
        compile_dispatch(&source, &work, &fixture.yards, &fixture.parked, &requests).unwrap();
    assert_eq!(
        changed.switches(),
        first.switches(),
        "the close still dominates the small issue-time change"
    );
    assert_ne!(
        changed.binding_digest(),
        first.binding_digest(),
        "a caller's issue tick must remain bound even when the derived switch times agree"
    );
}

#[test]
fn pickup_at_planned_departure_requires_a_later_physical_first_entry() {
    let fixture = Fixture::new(1);
    let (_, movement) = dated(1, 13_600, 13_600, 25_000);
    let (board, _, _) = boarding(
        &fixture.source,
        &fixture.work,
        &movement,
        &[1],
        Tick::new(0),
    );
    let mut request = fixture.request(1, false);
    request.movement = movement;
    request.boarding = &board;
    let plan = compile_dispatch(
        &fixture.source,
        &fixture.work,
        &fixture.yards,
        &fixture.parked,
        &[request],
    )
    .unwrap();
    assert_eq!(plan.dispositions()[0].pick_up_at, Some(Tick::new(13_601)));
    assert_eq!(
        plan.departures()[0].earliest_departure,
        Tick::new(13_602),
        "Movement precedes Yard within a tick, so a same-tick entry cannot use the pickup"
    );
}
