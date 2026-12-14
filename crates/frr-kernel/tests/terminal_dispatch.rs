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

fn forming_fixture() -> Fixture {
    let mut fixture = Fixture::new(1);
    let owner = RailroadId::new_checked(1);
    for train in [2, 3] {
        fixture.script.roster.release(key(2, train), owner).unwrap();
        fixture
            .script
            .roster
            .begin_formation(key(2, train), owner)
            .unwrap();
    }
    fixture.source = MovementReplay::new(fixture.script.clone()).unwrap();
    fixture.source.run(u64::MAX).unwrap();
    fixture.work = TerminalReplay::new(&fixture.source, terminals(1), jobs()).unwrap();
    fixture.work.run(u64::MAX).unwrap();
    (
        fixture.original,
        fixture.original_input,
        fixture.original_causes,
    ) = boarding(
        &fixture.source,
        &fixture.work,
        &fixture.express,
        &[1, 2],
        Tick::new(0),
    );
    (fixture.recovery, _, _) = boarding(
        &fixture.source,
        &fixture.work,
        &fixture.replacement,
        &[2],
        Tick::new(14500),
    );
    fixture
}

#[test]
fn eligible_transfer_forms_a_real_outbound_train_without_initial_freight() {
    let fixture = forming_fixture();
    let before = fixture.source.checkpoint();
    let plan = fixture.compile(false);
    assert_eq!(fixture.source.checkpoint(), before);
    assert_eq!(plan.departures().len(), 1);
    assert_eq!(plan.departures()[0].cars, [key(3, 1)]);
    assert_eq!(plan.departures()[0].car_mass, Kg::new(300));
    assert_eq!(plan.departures()[0].car_length, Mm::new(1000));
    assert!(!plan.roster().is_forming(key(2, 2)));
    assert!(plan.roster().is_forming(key(2, 3)));
    assert_eq!(plan.roster().cars().len(), 4);
    for car in [2, 3, 4] {
        assert_eq!(
            plan.roster().location(key(3, car)),
            Some(CarLocation::External(RailroadId::new_checked(1)))
        );
    }
    let (script, departures) = combined_inputs(&fixture, &plan);
    let mut actual =
        MovementReplay::with_departures(script, plan.switches().to_vec(), departures).unwrap();
    actual.run(u64::MAX).unwrap();
    let delivered = actual
        .arrivals()
        .filter(|a| a.train == key(2, 2))
        .collect::<Vec<_>>();
    assert_eq!(delivered.len(), 1);
    assert_eq!(delivered[0].car, key(3, 1));
    assert!(actual.roster().is_forming(key(2, 3)));
    eprintln!(
        "one eligible transfer supplies the entire outbound consist; missed and unused cars remain conserved outside it"
    );
}

#[test]
fn a_missed_transfer_keeps_its_empty_formation_parked_without_a_departure() {
    let fixture = forming_fixture();
    let compile = |parked: &[ParkedTrain]| {
        compile_dispatch(
            &fixture.source,
            &fixture.work,
            &fixture.yards,
            parked,
            &[fixture.request(2, false)],
        )
    };
    let plan = compile(&fixture.parked).unwrap();
    assert_eq!(plan.dispositions()[0].status, DispatchStatus::Missed);
    assert!(plan.departures().is_empty());
    assert!(plan.roster().is_forming(key(2, 2)));
    assert_eq!(plan.switches().len(), 1);
    assert!(plan.switches()[0].work.pick_up.is_empty());
    let mut parked = fixture.parked.clone();
    parked[0].custodian = RailroadId::new_checked(2);
    assert_eq!(
        compile(&parked).unwrap_err(),
        DispatchError::WrongCustodian(key(2, 2))
    );
    eprintln!(
        "no eligible transfer leaves no freight departure, and a parked formation cannot be claimed by a different carrier"
    );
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
fn mixed_carrier_cuts_preserve_the_inbound_prefix_and_do_not_wait_for_later_confirmation() {
    use frr_core::{
        key::{HandoffAttemptId, HandoffLineageId, InterchangeId},
        service::CustodyOn,
    };
    use frr_kernel::movement::{
        ReplayOptions,
        dispatch::{DispatchHandoff, compile_dispatch_with_handoffs},
        interchange::{HandoffAttempt, HandoffMember, compile_handoffs},
    };
    use frr_plan::{check::itinerary::Handoff, schema::CustodyTrigger};

    let mut fixture = Fixture::new(2);
    fixture.express.carrier = RailroadId::new_checked(2);
    fixture.parked[0].custodian = RailroadId::new_checked(2);
    let agreement = Handoff {
        interchange: InterchangeId::new_checked(15),
        from: RailroadId::new_checked(1),
        to: RailroadId::new_checked(2),
        eligible_at: Tick::new(13_102),
    };
    let admitted = compile_handoffs(
        &fixture.source,
        &fixture.work,
        &fixture.yards,
        &[HandoffAttempt {
            attempt: HandoffAttemptId::new_checked(1),
            trigger: CustodyTrigger {
                interchange: agreement.interchange,
                rule_version: 1,
                on: CustodyOn::PhysicalDelivery,
            },
            from: agreement.from,
            to: agreement.to,
            yard: YardId::new(2),
            offered_at: Tick::new(0),
            acknowledged_at: Tick::new(1),
            cutoff: Tick::new(14_000),
            capacity_cars: 1,
            members: vec![HandoffMember {
                car: key(3, 1),
                inbound: key(2, 1),
                lineage: HandoffLineageId::new_checked(1),
                required_documents: vec![],
                documentation: vec![],
                received_at: Some(Tick::new(100_000)),
            }],
        }],
    )
    .unwrap();
    let mut options = ReplayOptions {
        switches: admitted.switches().to_vec(),
        handoffs: admitted.handoffs().to_vec(),
        ..Default::default()
    };
    let mut source = MovementReplay::with_options(fixture.script.clone(), options.clone()).unwrap();
    source.run(100).unwrap();
    let receipt = source
        .handoff_transfer(key(3, 1), key(2, 1), agreement)
        .unwrap()
        .unwrap();
    assert_eq!(receipt.committed_by.t, Tick::new(13_102));
    assert_eq!(source.report().frontier.unwrap().t, Tick::new(100_000));
    assert_eq!(
        source.roster().location(key(3, 1)),
        Some(CarLocation::External(agreement.to))
    );
    assert_eq!(
        source.roster().location(key(3, 2)),
        Some(CarLocation::Train(key(2, 1)))
    );
    let cut = source.committed_switches().next().unwrap();
    let original_cut = (cut.committed_by, cut.at, cut.work.clone());
    fixture.source = source;
    fixture.work = TerminalReplay::new(&fixture.source, terminals(2), jobs()).unwrap();
    fixture.work.run(100).unwrap();

    let (_, mut input, mut causes) = boarding(
        &fixture.source,
        &fixture.work,
        &fixture.express,
        &[1],
        Tick::new(0),
    );
    input.readiness[0].at = receipt.committed_by.t;
    causes[0].committed_by = receipt.committed_by;
    fixture.original = BoardingReplay::with_causes(input, causes).unwrap();
    fixture.original.run(100).unwrap();
    let plan = compile_dispatch_with_handoffs(
        &fixture.source,
        &fixture.work,
        &fixture.yards,
        &fixture.parked,
        &[fixture.request(1, false), fixture.request(2, true)],
        &[DispatchHandoff {
            car: key(3, 1),
            inbound: key(2, 1),
            handoff: agreement,
        }],
    )
    .unwrap();
    assert!(
        plan.dispositions()
            .iter()
            .all(|row| row.status == DispatchStatus::Scheduled)
    );
    assert_eq!(
        plan.dispositions()[0].pick_up_at,
        Some(Tick::new(13_601)),
        "the car's qualifying delivery, rather than unrelated future confirmation, enables pickup"
    );
    assert_eq!(
        plan.dispositions()[1].set_out_at,
        Some(Tick::new(13_102)),
        "another carrier's committed cut cannot strand the car still on the inbound train"
    );
    assert_eq!(
        plan.switches()
            .iter()
            .filter(|row| row.work.set_out.contains(&key(3, 1)))
            .count(),
        0,
        "the carrier-changing car reuses its real setout"
    );

    let (script, departures) = combined_inputs(&fixture, &plan);
    options.switches.extend_from_slice(plan.switches());
    options.departures = Some(departures);
    let mut full = MovementReplay::with_options(script.clone(), options.clone()).unwrap();
    full.run(100).unwrap();
    assert_eq!(
        full.roster().location(key(3, 1)),
        Some(CarLocation::Train(key(2, 2)))
    );
    assert_eq!(
        full.roster().location(key(3, 2)),
        Some(CarLocation::Train(key(2, 3)))
    );
    assert_eq!(full.custody_transfers().collect::<Vec<_>>(), vec![&receipt]);
    assert!(
        full.committed_switches()
            .any(|row| (row.committed_by, row.at, row.work.clone()) == original_cut)
    );
    assert!(
        full.arrivals()
            .any(|row| row.car == key(3, 1) && row.train == key(2, 2))
    );
    assert!(
        full.arrivals()
            .any(|row| row.car == key(3, 2) && row.train == key(2, 3))
    );
    assert_eq!(
        full.usage().len(),
        3,
        "custody usage must not be decoded as TrainMovement"
    );
    assert_eq!(
        full.observations().len(),
        9,
        "handoff observations must not be decoded as movement boundaries"
    );
    let mut prefix = MovementReplay::with_options(script.clone(), options.clone()).unwrap();
    for _ in 0..=full.report().events {
        let checkpoint = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_options(
            script.clone(),
            options.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        restored.run(100).unwrap();
        assert_eq!(restored.checkpoint(), full.checkpoint());
        assert_eq!(
            restored.custody_transfers().collect::<Vec<_>>(),
            vec![&receipt]
        );
        prefix.step().unwrap();
    }
    eprintln!(
        "mixed receiving carriers execute conserved pickups while retaining old switch and custody identities across every prefix"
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

fn switch_facts(replay: &MovementReplay) -> Vec<(frr_kernel::EventKey, AnchorId, SwitchWork)> {
    replay
        .committed_switches()
        .map(|event| (event.committed_by, event.at, event.work.clone()))
        .collect()
}

fn held_source(fixture: &Fixture, at: i64, custodian: u32) -> MovementReplay {
    let mut source = MovementReplay::with_switches(
        fixture.script.clone(),
        vec![ScheduledSwitch {
            at: Tick::new(at),
            work: SwitchWork {
                train: key(2, 1),
                after: Some(key(3, 1)),
                set_out: vec![key(3, 2)],
                pick_up: vec![],
                custodian: RailroadId::new_checked(custodian),
            },
        }],
    )
    .unwrap();
    source.run(100).unwrap();
    source
}

#[test]
fn committed_switches_locate_actual_cuts_and_survive_prefix_restore() {
    let fixture = Fixture::new(1);
    let plan = fixture.compile(false);
    let (script, departures) = combined_inputs(&fixture, &plan);
    let mut complete = MovementReplay::with_departures(
        script.clone(),
        plan.switches().to_vec(),
        departures.clone(),
    )
    .unwrap();
    complete.run(100).unwrap();
    let all = switch_facts(&complete);
    assert_eq!(all.len(), 3);
    for (event, anchor, work) in &all {
        assert_eq!(*anchor, AnchorId::new(2));
        if work.train == key(2, 1) {
            assert!(event.t > Tick::new(12_100));
            assert!(
                !work.set_out.is_empty(),
                "inbound cuts are at the actual terminal"
            );
        } else {
            assert_eq!(work.train, key(2, 2));
            assert!(event.t < Tick::new(15_000));
            assert!(
                !work.pick_up.is_empty(),
                "outbound work is at its origin, not its destination"
            );
        }
    }
    let mut prefix = MovementReplay::with_departures(
        script.clone(),
        plan.switches().to_vec(),
        departures.clone(),
    )
    .unwrap();
    assert!(
        prefix.committed_switches().next().is_none(),
        "scheduled work is not committed custody"
    );
    for count in 0..=complete.report().events {
        let checkpoint = prefix.checkpoint();
        let restored = MovementReplay::restore_with_departures(
            script.clone(),
            plan.switches().to_vec(),
            departures.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        let expected = all
            .iter()
            .filter(|(event, _, _)| {
                prefix
                    .report()
                    .frontier
                    .is_some_and(|frontier| *event <= frontier)
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            switch_facts(&prefix),
            expected,
            "invented or missing committed cut at prefix {count}"
        );
        assert_eq!(
            switch_facts(&restored),
            expected,
            "restored switch provenance changed at prefix {count}"
        );
        prefix.step().unwrap();
    }
    eprintln!(
        "committed origin/terminal switch anchors and exact keys survive every prefix restore"
    );
}

#[test]
fn a_later_dispatch_picks_up_real_held_custody_without_repeating_setout() {
    let fixture = Fixture::new(1);
    let first = fixture.compile(false);
    let (first_script, first_departures) = combined_inputs(&fixture, &first);
    let mut source = MovementReplay::with_departures(
        first_script.clone(),
        first.switches().to_vec(),
        first_departures.clone(),
    )
    .unwrap();
    source.run(100).unwrap();
    assert_eq!(
        source.roster().location(key(3, 2)),
        Some(CarLocation::External(RailroadId::new_checked(1)))
    );
    let prior = source
        .committed_switches()
        .find(|event| event.work.set_out.contains(&key(3, 2)))
        .unwrap();
    let prior_key = prior.committed_by;
    assert_eq!(prior.at, AnchorId::new(2));
    let original_facts = switch_facts(&source);
    let original_arrivals = source.arrivals().collect::<Vec<_>>();
    let original_departures = source.departures().collect::<Vec<_>>();
    let before = source.checkpoint();
    let mut work = TerminalReplay::new(&source, terminals(1), jobs()).unwrap();
    work.run(100).unwrap();
    let rescue = compile_dispatch(
        &source,
        &work,
        &fixture.yards,
        &fixture.parked[1..],
        &[fixture.request(2, true)],
    )
    .unwrap();
    assert_eq!(
        source.checkpoint(),
        before,
        "planning must leave actual source custody unchanged"
    );
    assert_eq!(
        rescue.switches().len(),
        1,
        "an existing terminal setout is never scheduled twice"
    );
    assert!(rescue.switches()[0].work.set_out.is_empty());
    assert_eq!(rescue.switches()[0].work.pick_up, vec![key(3, 2)]);
    assert_eq!(rescue.dispositions()[0].set_out_by, Some(prior_key));
    assert_eq!(rescue.dispositions()[0].set_out_at, Some(prior_key.t));
    let pickup = rescue.dispositions()[0].pick_up_at.unwrap();
    assert!(
        pickup > source.report().frontier.unwrap().t,
        "new custody cannot backdate into the observed prefix"
    );
    assert!(
        pickup > Tick::new(16_000),
        "the replacement must pass its own committed cutoff"
    );
    assert_eq!(rescue.departures()[0].cars, vec![key(3, 4), key(3, 2)]);
    assert_eq!(rescue.departures()[0].earliest_departure, Tick::new(28_000));

    let restored_source = MovementReplay::restore_with_departures(
        first_script.clone(),
        first.switches().to_vec(),
        first_departures.clone(),
        before.bytes(),
        before.digest(),
    )
    .unwrap();
    let repeated = compile_dispatch(
        &restored_source,
        &work,
        &fixture.yards,
        &fixture.parked[1..],
        &[fixture.request(2, true)],
    )
    .unwrap();
    assert_eq!(repeated.binding_digest(), rescue.binding_digest());
    assert_eq!(repeated.switches(), rescue.switches());
    assert_eq!(repeated.dispositions(), rescue.dispositions());

    let (mut combined, mut departures) = combined_inputs(&fixture, &rescue);
    combined.runs.extend(
        first_script
            .runs
            .iter()
            .filter(|run| run.train != key(2, 1))
            .cloned(),
    );
    departures.extend(
        first_departures
            .iter()
            .filter(|row| row.train != key(2, 1))
            .cloned(),
    );
    let mut switches = first.switches().to_vec();
    switches.extend_from_slice(rescue.switches());
    let mut whole =
        MovementReplay::with_departures(combined.clone(), switches.clone(), departures.clone())
            .unwrap();
    whole.run(100).unwrap();
    for fact in &original_facts {
        assert!(
            switch_facts(&whole).contains(fact),
            "rescue rewrote a previously committed cut"
        );
    }
    for arrival in original_arrivals {
        assert!(whole.arrivals().any(|actual| actual == arrival));
    }
    for departure in original_departures {
        assert!(whole.departures().any(|actual| actual == departure));
    }
    assert_eq!(
        whole.roster().location(key(3, 2)),
        Some(CarLocation::Train(key(2, 3)))
    );
    assert!(
        whole.arrivals().any(|row| row.car == key(3, 2)
            && row.train == key(2, 3)
            && row.at == AnchorId::new(3))
    );
    assert_eq!(
        whole
            .committed_switches()
            .filter(|event| event.work.set_out.contains(&key(3, 2)))
            .count(),
        1
    );
    assert_eq!(
        fixture.original.report().missed,
        1,
        "recovery cannot erase its original missed cutoff"
    );
    let mut prefix =
        MovementReplay::with_departures(combined.clone(), switches.clone(), departures.clone())
            .unwrap();
    for count in 0..=whole.report().events {
        let checkpoint = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_departures(
            combined.clone(),
            switches.clone(),
            departures.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(switch_facts(&restored), switch_facts(&prefix));
        restored.run(100).unwrap();
        assert_eq!(
            restored.checkpoint(),
            whole.checkpoint(),
            "held recovery diverged after prefix {count}"
        );
        prefix.step().unwrap();
    }
    eprintln!(
        "a second dispatch recovers an actually held car, retains one setout, and replays exact custody"
    );
}

#[test]
fn held_custody_requires_the_right_yard_owner_and_completed_work() {
    let fixture = Fixture::new(1);
    let source = held_source(&fixture, 14_101, 1);
    let before = source.checkpoint();
    let valid = compile_dispatch(
        &source,
        &fixture.work,
        &fixture.yards,
        &fixture.parked[1..],
        &[fixture.request(2, true)],
    )
    .unwrap();
    assert_eq!(
        valid.switches().len(),
        1,
        "the real held-custody control must be executable"
    );

    let mut yards = fixture.yards.clone();
    yards[0].anchor = AnchorId::new(2);
    yards[1].anchor = AnchorId::new(1);
    assert!(
        matches!(
            compile_dispatch(
                &source,
                &fixture.work,
                &yards,
                &fixture.parked[1..],
                &[fixture.request(2, true)]
            ),
            Err(DispatchError::WrongOrigin(_))
        ),
        "the same external owner cannot supply a different yard"
    );
    assert_eq!(source.checkpoint(), before);
    let other_owner = held_source(&fixture, 14_101, 2);
    assert!(
        matches!(
            compile_dispatch(
                &other_owner,
                &fixture.work,
                &fixture.yards,
                &fixture.parked[1..],
                &[fixture.request(2, true)]
            ),
            Err(DispatchError::CarAlreadyMoved(_))
        ),
        "a foreign external custodian cannot be picked up as the admitted carrier"
    );
    for at in [13_500, 14_100] {
        let early = held_source(&fixture, at, 1);
        let before = early.checkpoint();
        assert!(
            matches!(
                compile_dispatch(
                    &early,
                    &fixture.work,
                    &fixture.yards,
                    &fixture.parked[1..],
                    &[fixture.request(2, true)]
                ),
                Err(DispatchError::SetoutBeforeWork(_))
            ),
            "setout at {at} cannot prove it followed actual terminal completion at 14100"
        );
        assert_eq!(early.checkpoint(), before);
    }
    eprintln!(
        "wrong-yard/owner and earlier or same-tick unproven work chronology refuse without a partial move"
    );
}

#[test]
fn held_custody_rejects_pending_touches_and_pickup_return_laundering() {
    let fixture = Fixture::new(1);
    let switches = vec![
        ScheduledSwitch {
            at: Tick::new(14_101),
            work: SwitchWork {
                train: key(2, 1),
                after: Some(key(3, 1)),
                set_out: vec![key(3, 2)],
                pick_up: vec![],
                custodian: RailroadId::new_checked(1),
            },
        },
        ScheduledSwitch {
            at: Tick::new(15_000),
            work: SwitchWork {
                train: key(2, 1),
                after: Some(key(3, 1)),
                set_out: vec![],
                pick_up: vec![key(3, 2)],
                custodian: RailroadId::new_checked(1),
            },
        },
        ScheduledSwitch {
            at: Tick::new(15_001),
            work: SwitchWork {
                train: key(2, 1),
                after: Some(key(3, 1)),
                set_out: vec![key(3, 2)],
                pick_up: vec![],
                custodian: RailroadId::new_checked(1),
            },
        },
    ];
    let mut source =
        MovementReplay::with_switches(fixture.script.clone(), switches.clone()).unwrap();
    source.run_until(Tick::new(14_100), 100).unwrap();
    assert!(source.committed_switches().next().is_none());
    assert!(
        matches!(
            compile_dispatch(
                &source,
                &fixture.work,
                &fixture.yards,
                &fixture.parked[1..],
                &[fixture.request(2, true)]
            ),
            Err(DispatchError::SourceChangedAfterArrival(_))
        ),
        "a planned setout must not count as actual external custody"
    );
    source.run_until(Tick::new(14_101), 100).unwrap();
    assert_eq!(
        source.roster().location(key(3, 2)),
        Some(CarLocation::External(RailroadId::new_checked(1)))
    );
    let before = source.checkpoint();
    assert!(
        matches!(
            compile_dispatch(
                &source,
                &fixture.work,
                &fixture.yards,
                &fixture.parked[1..],
                &[fixture.request(2, true)]
            ),
            Err(DispatchError::PendingCarWork(_))
        ),
        "a future retained pickup already owns this car's next custody transition"
    );
    assert_eq!(source.checkpoint(), before);
    source.run(100).unwrap();
    assert_eq!(
        source.roster().location(key(3, 2)),
        Some(CarLocation::External(RailroadId::new_checked(1)))
    );
    let before = source.checkpoint();
    assert!(
        matches!(
            compile_dispatch(
                &source,
                &fixture.work,
                &fixture.yards,
                &fixture.parked[1..],
                &[fixture.request(2, true)]
            ),
            Err(DispatchError::UnprovenTerminalCustody(_))
        ),
        "returning to the same owner, same train and same yard cannot launder an intervening pickup"
    );
    assert_eq!(source.checkpoint(), before);
    eprintln!("future work and a real pickup-return sequence cannot reuse stale terminal custody");
}
