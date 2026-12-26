//! Connect actual physical carriage to the checked dated itinerary and cutoff.
use frr_core::{
    ContentHash,
    ids::EvidenceCutId,
    key::{
        BlockId, EntityKey, EntityKindRegistry, InterchangeId, RailroadId, Sha256, ShipmentId,
        SnapshotId, UnitId, YardId,
    },
    quantity::{DurationMs, Kg, Mm},
    service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol, WeekTime},
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        Tick, UtcMillis, ZoneRules, ZoneRulesId,
    },
};
use frr_kernel::{
    boarding::{BoardingDisposition, BoardingInput, BoardingReplay, BoardingRow, ReadinessOrder},
    entity::{Car, Consist, EntityRoster, SwitchWork},
    movement::{
        MovementReplay, MovementScript, RunStep, ScheduledSwitch, TrackResource, TrainRun,
        connection::{
            BoundConnection, ConnectionError, ConnectionInput, TrainServiceBinding,
            YardAnchorBinding, bind_connection,
        },
    },
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};
use frr_plan::{
    check::{
        connections::{AmbiguityRule, DatedStop, PickupStop, expand_pickups},
        itinerary::{
            CarryingLeg, CheckInput, Handoff, LegWitness, ReleasedCar, Transfer, check_itinerary,
        },
    },
    schema::{PlanVersionRef, ServicePromiseId, TripLeg, TripPlan},
};

fn key(kind: u8, serial: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(kind).unwrap(),
        serial,
    )
    .unwrap()
}

fn dated(
    symbol: u32,
    departure: u32,
    set_out: u32,
    cutoff: u32,
    secondary: u32,
) -> (ScenarioEpoch, Vec<DatedStop>) {
    let zone = ZoneRulesId::new("Fixture/PhysicalConnection").unwrap();
    let rules = PinnedZoneRules::new(
        ContentHash::hash(b"physical connection UTC"),
        vec![
            ZoneRules::new(
                zone.clone(),
                UtcMillis::new(-864_000_000),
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
    let extra = BlockId::new_checked(99);
    let stops = vec![
        PickupStop {
            departure: WeekTime::new(departure).unwrap(),
            pickups: vec![block, extra],
            cutoffs: vec![
                (block, WeekTime::new(cutoff).unwrap()),
                (extra, WeekTime::new(cutoff - 10 + secondary).unwrap()),
            ],
        },
        PickupStop {
            departure: WeekTime::new(set_out).unwrap(),
            pickups: vec![],
            cutoffs: vec![],
        },
    ];
    (
        epoch,
        expand_pickups(
            run,
            &stops,
            CivilDate::from_unix_day(4).unwrap(),
            epoch,
            &rules,
            &calendar,
            AmbiguityRule::Refuse,
        )
        .unwrap(),
    )
}

struct Fixture {
    script: MovementScript,
    trip: TripPlan,
    witnesses: Vec<LegWitness>,
    movements: Vec<CarryingLeg>,
    transfers: Vec<Transfer>,
    service: TrainServiceBinding,
    yards: Vec<YardAnchorBinding>,
}

impl Fixture {
    fn input(&self) -> ConnectionInput<'_> {
        ConnectionInput {
            epoch: self.script.epoch.id(),
            service: self.service,
            yards: &self.yards,
            trip: &self.trip,
            witnesses: &self.witnesses,
            movements: &self.movements,
            transfers: &self.transfers,
            leg: 1,
        }
    }
    fn checked(&self) {
        let input = CheckInput {
            cut: EvidenceCutId::from_digest(ContentHash::hash(
                b"checked physical connection fixture",
            )),
            plan: self.trip.plan,
            release: ReleasedCar {
                car: self.trip.car,
                shipment: self.trip.shipment,
                promise: self.trip.promise,
                origin: YardId::new_checked(1),
                destination: YardId::new_checked(3),
                ready: Tick::ZERO,
            },
            movements: &self.movements,
            transfers: &self.transfers,
            carried: &[],
            ready_orders: &[],
            local: None,
        };
        check_itinerary(&self.trip, &input, &self.witnesses)
            .expect("nominal itinerary independently checks before physical execution");
    }
    fn complete(&self) -> MovementReplay {
        let mut replay = MovementReplay::new(self.script.clone()).unwrap();
        replay.run(100).unwrap();
        replay
    }
    fn bound(&self, replay: &MovementReplay) -> BoundConnection {
        bind_connection(replay, self.input()).unwrap().unwrap()
    }
    fn board(&self, binding: BoundConnection, work: Tick, order: ReadinessOrder) -> BoardingReplay {
        BoardingReplay::new(BoardingInput {
            input: binding.binding_digest(),
            epoch: self.script.epoch,
            rows: vec![BoardingRow {
                stop: self.movements[1].board.clone(),
                block: self.movements[1].block,
                cars: vec![self.trip.car],
                superseded_at: None,
            }],
            readiness: vec![binding.readiness(work, order).unwrap()],
        })
        .unwrap()
    }
}

fn fixture() -> Fixture {
    let (epoch, incoming) = dated(1, 1_000, 1_300, 900, 0);
    let (_, outgoing) = dated(2, 1_600, 2_000, 1_500, 0);
    let plan = PlanVersionRef {
        plan: PlanId::new(1),
        version: 1,
        digest: ContentHash::hash(b"issued fixture plan"),
    };
    let movements = vec![
        CarryingLeg {
            plan,
            board: incoming[0].clone(),
            set_out: incoming[1].clone(),
            from: YardId::new_checked(1),
            to: YardId::new_checked(2),
            carrier: RailroadId::new_checked(1),
            block: BlockId::new_checked(1),
            arrival: Tick::new(1_250),
        },
        CarryingLeg {
            plan,
            board: outgoing[0].clone(),
            set_out: outgoing[1].clone(),
            from: YardId::new_checked(2),
            to: YardId::new_checked(3),
            carrier: RailroadId::new_checked(1),
            block: BlockId::new_checked(2),
            arrival: Tick::new(1_900),
        },
    ];
    let trip = TripPlan {
        car: key(3, 20),
        shipment: ShipmentId::new_checked(7),
        legs: movements
            .iter()
            .map(|m| TripLeg {
                yard: m.from,
                run: m.board.run(),
                block: m.block,
                service: m.board.run().service,
                run_day: m.board.run_day(),
                board_at_stop: m.board.stop(),
                cutoff: m.board.cutoff(m.block).unwrap(),
                planned_depart: m.board.departure(),
                planned_arrive: m.arrival,
                handoff: None,
            })
            .collect(),
        planned_delivery: Tick::new(1_900),
        built_at: Tick::ZERO,
        plan,
        revision: 0,
        promise: ServicePromiseId(4),
    };
    let witnesses = vec![
        LegWitness {
            movement: 0,
            transfer: None,
            carry: None,
            same_tick: None,
        },
        LegWitness {
            movement: 1,
            transfer: Some(0),
            carry: None,
            same_tick: None,
        },
    ];
    let transfers = vec![Transfer {
        inbound: 0,
        outbound: 1,
        standard: DurationMs::new(200),
        handoff: None,
    }];
    let from = AnchorId::new(11);
    let to = AnchorId::new(22);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([27; 32])),
        from,
        to,
        1,
        Mm::ZERO,
        Mm::new(10_000),
    )
    .unwrap();
    let link = LinkIdRegistry::default().mint(&birth).unwrap();
    let resource = TrackResource {
        unit: UnitId::new_checked(1),
        from,
        to,
        span: SpanRef::linear(
            LinkVersionRef {
                link,
                geometry_version: GeometryVersionId::new(ContentHash::hash(b"connection geometry")),
            },
            Mm::ZERO,
            Mm::new(10_000),
            TrackSlot::Main(1),
        )
        .unwrap(),
    };
    let roster = EntityRoster::new(
        (20..=22).map(|serial| Car {
            key: key(3, serial),
            tare: Kg::new(100),
            load: Kg::new(200),
            length: Mm::new(1_000),
        }),
        [Consist {
            train: key(2, 1),
            cars: vec![key(3, 20), key(3, 21)],
        }],
        [(key(3, 22), RailroadId::new_checked(1))],
    )
    .unwrap();
    let script = MovementScript {
        input: ContentHash::hash(b"physical source for connection"),
        epoch,
        resources: vec![resource],
        roster,
        runs: vec![TrainRun {
            train: key(2, 1),
            railroad: RailroadId::new_checked(1),
            steps: vec![RunStep {
                unit: UnitId::new_checked(1),
                from,
                to,
                enter: Tick::new(1_000),
                exit: Tick::new(1_250),
                clear: Tick::new(1_350),
            }],
        }],
    };
    let service = TrainServiceBinding {
        train: key(2, 1),
        run: incoming[0].run(),
        board_at_stop: 0,
        set_out_at_stop: 1,
    };
    let yards = vec![
        YardAnchorBinding {
            yard: YardId::new_checked(1),
            anchor: from,
        },
        YardAnchorBinding {
            yard: YardId::new_checked(2),
            anchor: to,
        },
    ];
    Fixture {
        script,
        trip,
        witnesses,
        movements,
        transfers,
        service,
        yards,
    }
}

#[test]
fn actual_tail_arrival_turns_a_checked_planned_connection_into_a_committed_miss() {
    let f = fixture();
    f.checked();
    let mut source = MovementReplay::new(f.script.clone()).unwrap();
    source.run_until(Tick::new(1_250), 100).unwrap();
    assert!(
        bind_connection(&source, f.input()).unwrap().is_none(),
        "head arrival must not create transfer readiness"
    );
    source.run_until(Tick::new(1_350), 100).unwrap();
    let binding = f.bound(&source);
    assert_eq!(binding.arrival().committed_by.t, Tick::new(1_350));
    assert_eq!(binding.yard(), YardId::new_checked(2));
    assert_eq!(binding.minimum_ready_at(), Tick::new(1_550));
    let mut boarding = f.board(binding, Tick::new(1_350), ReadinessOrder::BeforeClose);
    assert_eq!(
        boarding.run_until(Tick::new(1_500), 100).unwrap().missed,
        1,
        "physical tail plus transfer standard crosses the pinned cutoff despite nominal feasibility"
    );
    boarding.run(100).unwrap();
    assert_eq!(
        boarding.outcomes()[0].disposition,
        BoardingDisposition::Missed
    );

    let mut earlier = fixture();
    earlier.script.runs[0].steps[0].clear = Tick::new(1_290);
    let source = earlier.complete();
    let binding = earlier.bound(&source);
    assert_eq!(binding.minimum_ready_at(), Tick::new(1_490));
    let mut boarding = earlier.board(binding, Tick::new(1_290), ReadinessOrder::BeforeClose);
    assert_eq!(
        boarding.run(100).unwrap().boarded,
        1,
        "an earlier actual arrival makes this connection eligible"
    );
}

#[test]
fn terminal_completion_and_carrier_handoff_remain_readiness_lower_bounds() {
    let mut f = fixture();
    f.transfers[0].standard = DurationMs::ZERO;
    f.movements[1].carrier = RailroadId::new_checked(2);
    f.trip.legs[0].handoff = Some(InterchangeId::new_checked(7));
    f.transfers[0].handoff = Some(Handoff {
        interchange: InterchangeId::new_checked(7),
        from: RailroadId::new_checked(1),
        to: RailroadId::new_checked(2),
        eligible_at: Tick::new(1_400),
    });
    f.checked();
    let source = f.complete();
    let binding = f.bound(&source);
    assert_eq!(binding.minimum_ready_at(), Tick::new(1_400));
    assert_eq!(
        binding
            .readiness(Tick::new(1_360), ReadinessOrder::BeforeClose)
            .unwrap()
            .at,
        Tick::new(1_400)
    );
    assert_eq!(
        binding
            .readiness(Tick::new(1_600), ReadinessOrder::BeforeClose)
            .unwrap()
            .at,
        Tick::new(1_600)
    );
    assert!(matches!(
        binding.readiness(Tick::new(1_349), ReadinessOrder::BeforeClose),
        Err(ConnectionError::WorkBeforeArrival { .. })
    ));
    f.transfers[0].handoff.as_mut().unwrap().to = RailroadId::new_checked(3);
    assert_eq!(
        bind_connection(&source, f.input()),
        Err(ConnectionError::WrongHandoff),
        "wrong-carrier handoff must not become a time-only constraint"
    );
}

#[test]
fn physical_binding_rejects_forged_service_and_operating_day() {
    let f = fixture();
    let source = f.complete();
    bind_connection(&source, f.input()).unwrap();
    for index in 0..2 {
        for change_day in [false, true] {
            let mut trip = f.trip.clone();
            let leg = &mut trip.legs[index];
            if change_day {
                leg.run_day.0 = (leg.run_day.0 + 1) % 7;
            } else {
                leg.service = ServiceSymbol::new(leg.service.get() + 1);
            }
            assert_eq!(trip.digest(), f.trip.digest());
            assert!(
                matches!(
                    bind_connection(&source, ConnectionInput { trip: &trip, ..f.input() }),
                    Err(ConnectionError::InvalidTrip { leg, field: "service occurrence" }) if leg == index
                ),
                "forged projection reached physical binding: leg {index}, change_day {change_day}"
            );
        }
    }
    eprintln!("both legs require consistent service labels even at the original trip digest");
}

#[test]
fn dated_service_plan_cutoff_and_both_physical_endpoints_are_checked() {
    let f = fixture();
    let source = f.complete();
    let wrong_epoch = ScenarioEpoch::new(UtcMillis::new(0), ContentHash::hash(b"other epoch")).id();
    assert!(matches!(
        bind_connection(
            &source,
            ConnectionInput {
                epoch: wrong_epoch,
                ..f.input()
            }
        ),
        Err(ConnectionError::EpochMismatch { .. })
    ));
    let mut service = f.service;
    service.run.date = ServiceDate::new(1);
    assert_eq!(
        bind_connection(
            &source,
            ConnectionInput {
                service,
                ..f.input()
            }
        ),
        Err(ConnectionError::WrongService)
    );
    service = f.service;
    service.set_out_at_stop = 2;
    assert_eq!(
        bind_connection(
            &source,
            ConnectionInput {
                service,
                ..f.input()
            }
        ),
        Err(ConnectionError::WrongService)
    );
    service = f.service;
    service.train = key(2, 99);
    assert!(matches!(
        bind_connection(
            &source,
            ConnectionInput {
                service,
                ..f.input()
            }
        ),
        Err(ConnectionError::UnknownTrain(_))
    ));
    let mut yards = f.yards.clone();
    yards[0].anchor = AnchorId::new(99);
    assert!(matches!(
        bind_connection(
            &source,
            ConnectionInput {
                yards: &yards,
                ..f.input()
            }
        ),
        Err(ConnectionError::WrongOrigin { .. })
    ));
    yards = f.yards.clone();
    yards[1].anchor = AnchorId::new(99);
    assert!(matches!(
        bind_connection(
            &source,
            ConnectionInput {
                yards: &yards,
                ..f.input()
            }
        ),
        Err(ConnectionError::WrongTerminal { .. })
    ));
    let mut trip = f.trip.clone();
    trip.plan.digest = ContentHash::hash(b"substituted same-number plan");
    assert!(matches!(
        bind_connection(
            &source,
            ConnectionInput {
                trip: &trip,
                ..f.input()
            }
        ),
        Err(ConnectionError::InvalidTrip {
            field: "issuing plan",
            ..
        })
    ));
    trip = f.trip.clone();
    trip.legs[1].cutoff = trip.legs[1].planned_depart;
    assert!(matches!(
        bind_connection(
            &source,
            ConnectionInput {
                trip: &trip,
                ..f.input()
            }
        ),
        Err(ConnectionError::InvalidTrip {
            field: "cutoff",
            ..
        })
    ));
    let mut transfers = f.transfers.clone();
    transfers[0].inbound = 1;
    assert_eq!(
        bind_connection(
            &source,
            ConnectionInput {
                transfers: &transfers,
                ..f.input()
            }
        ),
        Err(ConnectionError::WrongTransfer)
    );
}

#[test]
fn wrong_carrier_and_departure_before_the_issued_trip_cannot_supply_arrival() {
    let f = fixture();
    let mut script = f.script.clone();
    script.runs[0].railroad = RailroadId::new_checked(2);
    let mut source = MovementReplay::new(script).unwrap();
    source.run(100).unwrap();
    assert!(matches!(
        bind_connection(&source, f.input()),
        Err(ConnectionError::WrongCarrier { .. })
    ));
    let mut script = f.script.clone();
    script.runs[0].steps[0].enter = Tick::new(900);
    let mut source = MovementReplay::new(script).unwrap();
    source.run(100).unwrap();
    assert!(
        matches!(bind_connection(&source, f.input()), Err(ConnectionError::EarlyDeparture { earliest, actual })
        if earliest == Tick::new(1_000) && actual == Tick::new(900))
    );
    let source = f.complete();
    let mut trip = f.trip.clone();
    trip.built_at = Tick::new(1_001);
    assert!(matches!(
        bind_connection(
            &source,
            ConnectionInput {
                trip: &trip,
                ..f.input()
            }
        ),
        Err(ConnectionError::EarlyDeparture { .. })
    ));
}

#[test]
fn completed_train_without_requested_car_refuses_even_after_its_entire_consist_is_set_out() {
    let f = fixture();
    let switches = vec![ScheduledSwitch {
        at: Tick::new(1_350),
        work: SwitchWork {
            train: f.service.train,
            after: None,
            set_out: vec![key(3, 20), key(3, 21)],
            pick_up: vec![],
            custodian: RailroadId::new_checked(1),
        },
    }];
    let mut source = MovementReplay::with_switches(f.script.clone(), switches.clone()).unwrap();
    source.run(100).unwrap();
    assert!(
        source.roster().consist(f.service.train).is_none(),
        "terminal setout can retire the now-empty train"
    );
    let binding = f.bound(&source);
    assert_eq!(
        binding.arrival().car,
        key(3, 20),
        "historical actual carriage survives full setout"
    );
    let mut trip = f.trip.clone();
    trip.car = key(3, 22);
    assert_eq!(
        bind_connection(
            &source,
            ConnectionInput {
                trip: &trip,
                ..f.input()
            }
        ),
        Err(ConnectionError::NotCarried {
            train: f.service.train,
            car: key(3, 22)
        }),
        "an uncarried car is a refusal, not an indefinitely pending arrival"
    );
    trip.car = key(3, 99);
    assert_eq!(
        bind_connection(
            &source,
            ConnectionInput {
                trip: &trip,
                ..f.input()
            }
        ),
        Err(ConnectionError::UnknownCar(key(3, 99)))
    );
    let checkpoint = source.checkpoint();
    let restored = MovementReplay::restore_with_switches(
        f.script.clone(),
        switches,
        checkpoint.bytes(),
        checkpoint.digest(),
    )
    .unwrap();
    assert_eq!(f.bound(&restored), binding);
}

#[test]
fn physical_horizon_is_inclusive_and_restore_preserves_connection_identity() {
    let f = fixture();
    let mut source = MovementReplay::new(f.script.clone()).unwrap();
    assert_eq!(source.epoch(), f.script.epoch);
    let before = source.run_until(Tick::new(999), 100).unwrap();
    assert_eq!(before.events, 0);
    assert!(
        before.frontier.is_none(),
        "observation horizon must not fabricate a physical frontier"
    );
    assert_eq!(source.run_until(Tick::new(1_000), 0).unwrap().events, 0);
    assert_eq!(source.run_until(Tick::new(1_000), 100).unwrap().events, 1);
    let saved = source.checkpoint();
    let mut restored =
        MovementReplay::restore(f.script.clone(), saved.bytes(), saved.digest()).unwrap();
    assert_eq!(restored.run_until(Tick::new(1_349), 100).unwrap().events, 2);
    assert!(bind_connection(&restored, f.input()).unwrap().is_none());
    assert_eq!(restored.run_until(Tick::new(1_350), 1).unwrap().events, 3);
    let reference = f.complete();
    assert_eq!(f.bound(&restored), f.bound(&reference));
    assert_eq!(restored.checkpoint(), reference.checkpoint());
    assert_eq!(
        restored
            .run_until(Tick::new(9_999), 100)
            .unwrap()
            .frontier
            .unwrap()
            .t,
        Tick::new(1_350)
    );

    let mut prefix = MovementReplay::new(f.script.clone()).unwrap();
    for completed in 0..=3 {
        let checkpoint = prefix.checkpoint();
        let mut copy =
            MovementReplay::restore(f.script.clone(), checkpoint.bytes(), checkpoint.digest())
                .unwrap();
        assert_eq!(
            bind_connection(&copy, f.input()),
            bind_connection(&prefix, f.input()),
            "prefix {completed} must expose the same actual connection"
        );
        copy.run(100).unwrap();
        assert_eq!(f.bound(&copy), f.bound(&reference));
        prefix.step().unwrap();
    }
}

#[test]
fn resolved_evidence_and_yard_order_are_canonical_but_all_stop_cutoffs_are_bound() {
    let f = fixture();
    let source = f.complete();
    let expected = f.bound(&source);
    let mut yards = f.yards.clone();
    yards.reverse();
    assert_eq!(
        bind_connection(
            &source,
            ConnectionInput {
                yards: &yards,
                ..f.input()
            }
        )
        .unwrap()
        .unwrap(),
        expected
    );
    let mut movements = f.movements.clone();
    movements.reverse();
    let mut witnesses = f.witnesses.clone();
    witnesses[0].movement = 1;
    witnesses[1].movement = 0;
    let mut transfers = f.transfers.clone();
    transfers[0].inbound = 1;
    transfers[0].outbound = 0;
    let reordered = bind_connection(
        &source,
        ConnectionInput {
            movements: &movements,
            witnesses: &witnesses,
            transfers: &transfers,
            ..f.input()
        },
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        reordered, expected,
        "indices must not replace resolved evidence in the binding"
    );
    let (_, changed) = dated(1, 1_000, 1_300, 900, 1);
    let mut movements = f.movements.clone();
    movements[0].board = changed[0].clone();
    let altered = bind_connection(
        &source,
        ConnectionInput {
            movements: &movements,
            ..f.input()
        },
    )
    .unwrap()
    .unwrap();
    assert_ne!(
        altered.binding_digest(),
        expected.binding_digest(),
        "unselected cutoff rows cannot be substituted under the same claimed plan digest"
    );
    let mut repeated = f.yards.clone();
    repeated.push(repeated[0]);
    assert!(matches!(
        bind_connection(
            &source,
            ConnectionInput {
                yards: &repeated,
                ..f.input()
            }
        ),
        Err(ConnectionError::DuplicateYard(_))
    ));
    repeated = f.yards.clone();
    repeated[1].anchor = repeated[0].anchor;
    assert!(matches!(
        bind_connection(
            &source,
            ConnectionInput {
                yards: &repeated,
                ..f.input()
            }
        ),
        Err(ConnectionError::DuplicateAnchor(_))
    ));
}

#[test]
fn physical_connection_preserves_explicit_same_tick_boarding_order() {
    let mut f = fixture();
    f.transfers[0].standard = DurationMs::new(100);
    f.checked();
    let source = f.complete();
    let first = f.bound(&source);
    let mut trip = f.trip.clone();
    trip.car = key(3, 21);
    let second = bind_connection(
        &source,
        ConnectionInput {
            trip: &trip,
            ..f.input()
        },
    )
    .unwrap()
    .unwrap();
    let mut replay = BoardingReplay::new(BoardingInput {
        input: ContentHash::hash(b"physical connection same-tick ordering"),
        epoch: f.script.epoch,
        rows: vec![BoardingRow {
            stop: f.movements[1].board.clone(),
            block: f.movements[1].block,
            cars: vec![key(3, 20), key(3, 21)],
            superseded_at: None,
        }],
        readiness: vec![
            first
                .readiness(Tick::new(1_500), ReadinessOrder::BeforeClose)
                .unwrap(),
            second
                .readiness(Tick::new(1_500), ReadinessOrder::AfterClose)
                .unwrap(),
        ],
    })
    .unwrap();
    let report = replay.run(100).unwrap();
    assert_eq!((report.boarded, report.missed), (1, 1));
    assert_eq!(
        replay.outcomes()[0].close_event,
        replay.outcomes()[1].close_event
    );
    assert_eq!(
        replay.outcomes()[1].disposition,
        BoardingDisposition::Missed
    );
}

#[test]
fn overflowing_transfer_time_is_a_typed_failure() {
    let mut f = fixture();
    let source = f.complete();
    f.transfers[0].standard = DurationMs::new(u64::MAX);
    assert_eq!(
        bind_connection(&source, f.input()),
        Err(ConnectionError::TimeOverflow)
    );
}
