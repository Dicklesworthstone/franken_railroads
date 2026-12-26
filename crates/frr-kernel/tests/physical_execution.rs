//! Actual departing membership, not cutoff eligibility, makes a connection.
use frr_core::{
    ContentHash,
    ids::EvidenceCutId,
    key::{
        BlockId, EntityKey, EntityKindRegistry, RailroadId, Sha256, ShipmentId, SnapshotId, UnitId,
        YardId,
    },
    quantity::{Kg, Mm},
    service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol, WeekTime},
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        Tick, UtcMillis, ZoneRules, ZoneRulesId,
    },
};
use frr_kernel::{
    Phase,
    boarding::{
        BoardingDisposition, BoardingInput, BoardingReplay, BoardingRow, ReadinessOrder,
        ScheduledReadiness,
    },
    entity::{Car, CarLocation, Consist, EntityRoster, SwitchWork},
    movement::{
        MovementReplay, MovementScript, RunStep, ScheduledSwitch, TrackResource, TrainRun,
        connection::{ConnectionError, TrainServiceBinding, YardAnchorBinding},
        execution::{ExecutionError, ExecutionInput, ExecutionStatus, observe_execution},
    },
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};
use frr_plan::{
    check::{
        connections::{AmbiguityRule, DatedStop, PickupStop, expand_pickups},
        itinerary::{CarryingLeg, CheckInput, LegWitness, ReleasedCar, check_itinerary},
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

fn dated(departure: u32, secondary: u32) -> (ScenarioEpoch, Vec<DatedStop>) {
    let zone = ZoneRulesId::new("Fixture/PhysicalExecution").unwrap();
    let rules = PinnedZoneRules::new(
        ContentHash::hash(b"physical execution UTC"),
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
        service: ServiceSymbol::new(1),
        date: ServiceDate::new(0),
        section: 0,
    };
    let block = BlockId::new_checked(1);
    let extra = BlockId::new_checked(99);
    let stops = vec![
        PickupStop {
            departure: WeekTime::new(departure).unwrap(),
            pickups: vec![block, extra],
            cutoffs: vec![
                (block, WeekTime::new(1_500).unwrap()),
                (extra, WeekTime::new(1_450 + secondary).unwrap()),
            ],
        },
        PickupStop {
            departure: WeekTime::new(2_000).unwrap(),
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

fn track(id: u32, from: u128, to: u128) -> TrackResource {
    let from = AnchorId::new(from);
    let to = AnchorId::new(to);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([31; 32])),
        from,
        to,
        u64::from(id),
        Mm::ZERO,
        Mm::new(10_000),
    )
    .unwrap();
    let link = LinkIdRegistry::default().mint(&birth).unwrap();
    TrackResource {
        unit: UnitId::new_checked(id),
        span: SpanRef::linear(
            LinkVersionRef {
                link,
                geometry_version: GeometryVersionId::new(ContentHash::hash(&id.to_be_bytes())),
            },
            Mm::ZERO,
            Mm::new(10_000),
            TrackSlot::Main(1),
        )
        .unwrap(),
        from,
        to,
    }
}

struct Fixture {
    script: MovementScript,
    trip: TripPlan,
    witnesses: Vec<LegWitness>,
    movements: Vec<CarryingLeg>,
    service: TrainServiceBinding,
    yards: Vec<YardAnchorBinding>,
}
impl Fixture {
    fn input(&self) -> ExecutionInput<'_> {
        ExecutionInput {
            epoch: self.script.epoch.id(),
            service: self.service,
            yards: &self.yards,
            trip: &self.trip,
            witnesses: &self.witnesses,
            movements: &self.movements,
            leg: 0,
            activated_at: self.trip.built_at,
        }
    }
    fn boarding_input(&self, ready: i64) -> BoardingInput {
        let row = BoardingRow {
            stop: self.movements[0].board.clone(),
            block: self.movements[0].block,
            cars: vec![key(3, 1), key(3, 2)],
            superseded_at: None,
        };
        let boarding = row.boarding();
        BoardingInput {
            input: ContentHash::hash(b"actual departure eligibility"),
            epoch: self.script.epoch,
            rows: vec![row],
            readiness: [key(3, 1), key(3, 2)]
                .into_iter()
                .map(|car| ScheduledReadiness {
                    boarding,
                    car,
                    at: Tick::new(ready),
                    order: ReadinessOrder::BeforeClose,
                })
                .collect(),
        }
    }
    fn boarded(&self, ready: i64) -> BoardingReplay {
        let mut replay = BoardingReplay::new(self.boarding_input(ready)).unwrap();
        replay.run(100).unwrap();
        replay
    }
    fn checked(&self) {
        check_itinerary(
            &self.trip,
            &CheckInput {
                cut: EvidenceCutId::from_digest(ContentHash::hash(b"physical execution fixture")),
                plan: self.trip.plan,
                release: ReleasedCar {
                    car: self.trip.car,
                    shipment: self.trip.shipment,
                    promise: self.trip.promise,
                    origin: self.movements[0].from,
                    destination: self.movements[0].to,
                    ready: Tick::ZERO,
                },
                movements: &self.movements,
                transfers: &[],
                carried: &[],
                ready_orders: &[],
                local: None,
            },
            &self.witnesses,
        )
        .expect("the dated leg must independently check before physical execution");
    }
}

fn fixture() -> Fixture {
    let (epoch, stops) = dated(1_600, 0);
    let plan = PlanVersionRef {
        plan: PlanId::new(1),
        version: 1,
        digest: ContentHash::hash(b"physical execution issued plan"),
    };
    let movement = CarryingLeg {
        plan,
        board: stops[0].clone(),
        set_out: stops[1].clone(),
        from: YardId::new(1),
        to: YardId::new(2),
        carrier: RailroadId::new_checked(1),
        block: BlockId::new_checked(1),
        arrival: Tick::new(1_900),
    };
    let trip = TripPlan {
        car: key(3, 1),
        shipment: ShipmentId::new_checked(7),
        legs: vec![TripLeg {
            yard: movement.from,
            run: movement.board.run(),
            block: movement.block,
            service: movement.board.run().service,
            run_day: movement.board.run_day(),
            board_at_stop: movement.board.stop(),
            cutoff: movement.board.cutoff(movement.block).unwrap(),
            planned_depart: movement.board.departure(),
            planned_arrive: movement.arrival,
            handoff: None,
        }],
        planned_delivery: movement.arrival,
        built_at: Tick::ZERO,
        plan,
        revision: 0,
        promise: ServicePromiseId(4),
    };
    let resources = vec![track(1, 11, 22), track(2, 22, 33)];
    let roster = EntityRoster::new(
        (1..=3).map(|serial| Car {
            key: key(3, serial),
            tare: Kg::new(100),
            load: Kg::new(200),
            length: Mm::new(1_000),
        }),
        [Consist {
            train: key(2, 1),
            cars: vec![key(3, 1), key(3, 2)],
        }],
        [(key(3, 3), RailroadId::new_checked(1))],
    )
    .unwrap();
    let steps = resources
        .iter()
        .zip([(1_600, 1_700, 1_710), (1_700, 1_800, 1_810)])
        .map(|(resource, (enter, exit, clear))| RunStep {
            unit: resource.unit,
            from: resource.from,
            to: resource.to,
            enter: Tick::new(enter),
            exit: Tick::new(exit),
            clear: Tick::new(clear),
        })
        .collect();
    let script = MovementScript {
        input: ContentHash::hash(b"actual departure physical fixture"),
        epoch,
        resources,
        roster,
        runs: vec![TrainRun {
            train: key(2, 1),
            railroad: RailroadId::new_checked(1),
            steps,
        }],
    };
    let service = TrainServiceBinding {
        train: key(2, 1),
        run: movement.board.run(),
        board_at_stop: movement.board.stop(),
        set_out_at_stop: movement.set_out.stop(),
    };
    Fixture {
        script,
        trip,
        witnesses: vec![LegWitness {
            movement: 0,
            transfer: None,
            carry: None,
            same_tick: None,
        }],
        movements: vec![movement],
        service,
        yards: vec![
            YardAnchorBinding {
                yard: YardId::new(1),
                anchor: AnchorId::new(11),
            },
            YardAnchorBinding {
                yard: YardId::new(2),
                anchor: AnchorId::new(33),
            },
        ],
    }
}

fn exchange(at: i64, set_out: u64, pick_up: u64) -> ScheduledSwitch {
    ScheduledSwitch {
        at: Tick::new(at),
        work: SwitchWork {
            train: key(2, 1),
            after: None,
            set_out: vec![key(3, set_out)],
            pick_up: vec![key(3, pick_up)],
            custodian: RailroadId::new_checked(1),
        },
    }
}

#[test]
fn unformed_freight_keeps_its_boarding_result_without_inventing_carriage() {
    let mut f = fixture();
    let owner = RailroadId::new_checked(1);
    f.script.roster.release(key(2, 1), owner).unwrap();
    f.script.roster.begin_formation(key(2, 1), owner).unwrap();
    f.script.runs.clear();
    let mut physical = MovementReplay::new(f.script.clone()).unwrap();
    physical.run(100).unwrap();
    let mut boarding = BoardingReplay::new(f.boarding_input(1_501)).unwrap();
    boarding.run_until(Tick::new(1_499), 100).unwrap();
    let pending = observe_execution(&physical, &boarding, f.input()).unwrap();
    assert_eq!(pending.status, ExecutionStatus::AwaitingBoarding);
    assert!(
        pending.connection.is_none() && pending.departure.is_none() && pending.arrival.is_none()
    );
    boarding.run(100).unwrap();
    let missed = observe_execution(&physical, &boarding, f.input()).unwrap();
    assert_eq!(missed.status, ExecutionStatus::Missed);
    assert!(missed.connection.is_none() && missed.departure.is_none() && missed.arrival.is_none());
    let ready = f.boarded(1_400);
    assert_eq!(
        observe_execution(&physical, &ready, f.input())
            .unwrap()
            .status,
        ExecutionStatus::EligibleAwaitingDeparture
    );
    let mut wrong = f.input();
    wrong.service.train = key(2, 99);
    assert!(matches!(
        observe_execution(&physical, &ready, wrong),
        Err(ExecutionError::Connection(ConnectionError::UnknownTrain(_)))
    ));
    let mut foreign = f.script.clone();
    foreign.roster = EntityRoster::new(
        foreign.roster.cars().copied(),
        [],
        (1..=3).map(|id| (key(3, id), owner)),
    )
    .unwrap();
    foreign
        .roster
        .begin_formation(key(2, 1), RailroadId::new_checked(2))
        .unwrap();
    let foreign = MovementReplay::new(foreign).unwrap();
    assert!(matches!(
        observe_execution(&foreign, &ready, f.input()),
        Err(ExecutionError::Connection(
            ConnectionError::WrongCarrier { .. }
        ))
    ));
}

#[test]
fn eligibility_waits_for_actual_departure_and_arrival_waits_for_terminal_tail() {
    let f = fixture();
    f.checked();
    let boarding = f.boarded(1_400);
    let mut physical = MovementReplay::new(f.script.clone()).unwrap();
    physical.run_until(Tick::new(1_599), 100).unwrap();
    let held = observe_execution(&physical, &boarding, f.input()).unwrap();
    assert_eq!(held.status, ExecutionStatus::EligibleAwaitingDeparture);
    assert!(held.connection.is_none() && held.departure.is_none());
    assert_eq!(
        boarding.outcomes()[0].disposition,
        BoardingDisposition::Boarded
    );

    let entered = physical.step().unwrap().unwrap();
    assert_eq!(entered.phase, Phase::Movement);
    let departed = observe_execution(&physical, &boarding, f.input()).unwrap();
    assert_eq!(departed.status, ExecutionStatus::Departed);
    let made = departed.connection.unwrap();
    assert_eq!(made.departure().committed_by, entered);
    assert_eq!(made.departure().at, AnchorId::new(11));
    assert!(made.ready_by() < made.closed_by() && made.closed_by() < entered);
    assert_eq!(physical.departures().count(), 2);
    assert_eq!(
        physical.observations().len(),
        1,
        "no per-car scheduler events"
    );
    assert_eq!(
        physical.usage().len(),
        0,
        "departure does not invent traveled distance"
    );

    physical.run_until(Tick::new(1_800), 100).unwrap();
    let head = observe_execution(&physical, &boarding, f.input()).unwrap();
    assert_eq!(head.status, ExecutionStatus::Departed);
    assert_eq!(head.connection, Some(made));
    assert!(head.arrival.is_none(), "head exit is not terminal arrival");
    assert_eq!(
        physical.departures().count(),
        2,
        "intermediate entry is not a second departure"
    );
    physical.run(100).unwrap();
    let arrived = observe_execution(&physical, &boarding, f.input()).unwrap();
    assert_eq!(arrived.status, ExecutionStatus::Arrived);
    assert_eq!(
        arrived.connection,
        Some(made),
        "arrival cannot rewrite connection credit"
    );
    assert_eq!(arrived.arrival.unwrap().committed_by.t, Tick::new(1_810));
    assert_eq!(arrived.arrival.unwrap().at, AnchorId::new(33));
    assert_eq!(physical.observations().len(), 6);
    assert_eq!(physical.usage().len(), 2);
    assert_eq!(
        physical.roster().location(f.trip.car),
        Some(CarLocation::Train(f.service.train)),
        "arrival remains a physical terminal fact, not fabricated placement"
    );
}

#[test]
fn not_carried_uses_departing_membership_despite_later_same_train_pickup() {
    let f = fixture();
    let boarding = f.boarded(1_400);
    let mut physical = MovementReplay::with_switches(
        f.script.clone(),
        vec![exchange(1_300, 1, 3), exchange(1_810, 3, 1)],
    )
    .unwrap();
    physical.run_until(Tick::new(1_600), 100).unwrap();
    let missed_car = observe_execution(&physical, &boarding, f.input()).unwrap();
    assert_eq!(missed_car.status, ExecutionStatus::NotCarried);
    assert!(missed_car.connection.is_none() && missed_car.departure.is_none());
    let original = physical.departures().collect::<Vec<_>>();
    assert_eq!(
        original.iter().map(|fact| fact.car).collect::<Vec<_>>(),
        vec![key(3, 3), key(3, 2)],
        "first entry must capture the actual predeparture switch"
    );
    physical.run(100).unwrap();
    assert_eq!(
        physical.roster().location(f.trip.car),
        Some(CarLocation::Train(f.service.train))
    );
    assert_eq!(physical.departures().collect::<Vec<_>>(), original);
    let after_pickup = observe_execution(&physical, &boarding, f.input()).unwrap();
    assert_eq!(after_pickup.status, ExecutionStatus::NotCarried);
    assert!(after_pickup.connection.is_none() && after_pickup.arrival.is_none());
}

#[test]
fn later_actual_carriage_and_replacement_identity_do_not_repair_a_missed_close() {
    let f = fixture();
    let mut boarding = f.boarded(1_501);
    let original = boarding.outcomes().to_vec();
    let mut physical = MovementReplay::new(f.script.clone()).unwrap();
    physical.run(100).unwrap();
    let observed = observe_execution(&physical, &boarding, f.input()).unwrap();
    assert_eq!(observed.status, ExecutionStatus::Missed);
    assert!(observed.departure.is_some() && observed.arrival.is_some());
    assert!(
        observed.connection.is_none(),
        "physical carriage alone cannot repair the miss"
    );
    boarding.run(100).unwrap();
    assert_eq!(boarding.outcomes(), original);
    let mut wrong_occurrence = f.input();
    wrong_occurrence.service.run.date = ServiceDate::new(1);
    assert!(matches!(
        observe_execution(&physical, &boarding, wrong_occurrence),
        Err(ExecutionError::Connection(ConnectionError::WrongService))
    ));
    assert_eq!(boarding.outcomes(), original);
}

#[test]
fn superseded_and_unclosed_boardings_earn_no_connection_from_physical_movement() {
    let f = fixture();
    let mut physical = MovementReplay::new(f.script.clone()).unwrap();
    physical.run(100).unwrap();
    let mut boarding = BoardingReplay::new(f.boarding_input(1_400)).unwrap();
    boarding.run_until(Tick::new(1_499), 100).unwrap();
    let pending = observe_execution(&physical, &boarding, f.input()).unwrap();
    assert_eq!(pending.status, ExecutionStatus::AwaitingBoarding);
    assert!(pending.connection.is_none());
    let mut cancelled = f.boarding_input(1_400);
    cancelled.rows[0].superseded_at = Some(Tick::new(1_450));
    let mut boarding = BoardingReplay::new(cancelled).unwrap();
    boarding.run(100).unwrap();
    let observed = observe_execution(&physical, &boarding, f.input()).unwrap();
    assert_eq!(observed.status, ExecutionStatus::Superseded);
    assert!(observed.connection.is_none());
}

#[test]
fn same_tick_movement_before_yard_close_cannot_count_as_a_made_connection() {
    let mut f = fixture();
    let (_, stops) = dated(1_500, 0);
    f.movements[0].board = stops[0].clone();
    f.trip.legs[0].planned_depart = Tick::new(1_500);
    for step in &mut f.script.runs[0].steps {
        step.enter = Tick::new(step.enter.get() - 100);
        step.exit = Tick::new(step.exit.get() - 100);
        step.clear = Tick::new(step.clear.get() - 100);
    }
    f.checked();
    let boarding = f.boarded(1_400);
    let mut physical = MovementReplay::new(f.script.clone()).unwrap();
    physical.step().unwrap();
    assert_eq!(
        physical.departures().next().unwrap().committed_by.t,
        Tick::new(1_500)
    );
    assert!(
        matches!(
            observe_execution(&physical, &boarding, f.input()),
            Err(ExecutionError::DepartureBeforeBoarding { .. })
        ),
        "the Movement phase runs before the same-tick Yard close"
    );
}

#[test]
fn two_cars_on_one_train_receive_distinct_credit_from_the_same_departure_event() {
    let f = fixture();
    let boarding = f.boarded(1_400);
    let mut physical = MovementReplay::new(f.script.clone()).unwrap();
    physical.step().unwrap();
    let first = observe_execution(&physical, &boarding, f.input())
        .unwrap()
        .connection
        .unwrap();
    let mut other = f.trip.clone();
    other.car = key(3, 2);
    let second = observe_execution(
        &physical,
        &boarding,
        ExecutionInput {
            trip: &other,
            ..f.input()
        },
    )
    .unwrap()
    .connection
    .unwrap();
    assert_eq!(
        first.departure().committed_by,
        second.departure().committed_by
    );
    assert_ne!(first.departure().car, second.departure().car);
    assert_ne!(first.binding_digest(), second.binding_digest());
    assert_eq!(physical.report().events, 1);
}

#[test]
fn every_physical_prefix_restores_departures_and_connection_identity() {
    let f = fixture();
    let switches = vec![exchange(1_300, 1, 3), exchange(1_810, 3, 1)];
    let boarding_input = f.boarding_input(1_400);
    let boarding = f.boarded(1_400);
    let board_checkpoint = boarding.checkpoint();
    let boarding = BoardingReplay::restore(
        boarding_input,
        board_checkpoint.bytes(),
        board_checkpoint.digest(),
    )
    .unwrap();
    let mut prefix = MovementReplay::with_switches(f.script.clone(), switches.clone()).unwrap();
    let mut complete = MovementReplay::with_switches(f.script.clone(), switches.clone()).unwrap();
    complete.run(100).unwrap();
    for events in 0..=8 {
        let before = observe_execution(&prefix, &boarding, f.input()).unwrap();
        let checkpoint = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_switches(
            f.script.clone(),
            switches.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(restored.checkpoint(), checkpoint, "prefix {events}");
        assert_eq!(
            restored.departures().collect::<Vec<_>>(),
            prefix.departures().collect::<Vec<_>>()
        );
        assert_eq!(
            observe_execution(&restored, &boarding, f.input()).unwrap(),
            before
        );
        restored.run(100).unwrap();
        assert_eq!(
            restored.checkpoint(),
            complete.checkpoint(),
            "resume prefix {events}"
        );
        assert_eq!(
            restored.departures().collect::<Vec<_>>(),
            complete.departures().collect::<Vec<_>>()
        );
        prefix.step().unwrap();
    }
}

#[test]
fn rehashed_departure_membership_or_origin_does_not_survive_restore() {
    let f = fixture();
    let mut physical = MovementReplay::new(f.script.clone()).unwrap();
    physical.run(100).unwrap();
    let checkpoint = physical.checkpoint();
    let tag = b"frr-kernel/origin-departure/v1\0";
    let start = checkpoint
        .bytes()
        .windows(tag.len())
        .position(|part| part == tag)
        .unwrap()
        + tag.len();
    let mut changed_car = checkpoint.bytes().to_vec();
    changed_car[start + 24..start + 32].copy_from_slice(&key(3, 3).to_bytes());
    assert!(
        MovementReplay::restore(
            f.script.clone(),
            &changed_car,
            ContentHash::hash(&changed_car)
        )
        .is_err(),
        "recomputed envelope digest cannot authorize a forged departing car"
    );
    let mut changed_anchor = checkpoint.bytes().to_vec();
    changed_anchor[start..start + 16].copy_from_slice(&AnchorId::new(99).to_bytes());
    assert!(
        MovementReplay::restore(
            f.script,
            &changed_anchor,
            ContentHash::hash(&changed_anchor)
        )
        .is_err(),
        "departure must retain the physical origin"
    );
}

#[test]
fn checked_execution_binds_full_dated_stop_epoch_carrier_and_issued_trip() {
    let f = fixture();
    let physical = MovementReplay::new(f.script.clone()).unwrap();
    let boarding = f.boarded(1_400);
    let baseline = observe_execution(&physical, &boarding, f.input()).unwrap();

    let mut rows = f.movements.clone();
    rows.insert(0, rows[0].clone());
    let mut witnesses = f.witnesses.clone();
    witnesses[0].movement = 1;
    let reordered = observe_execution(
        &physical,
        &boarding,
        ExecutionInput {
            movements: &rows,
            witnesses: &witnesses,
            ..f.input()
        },
    )
    .unwrap();
    assert_eq!(
        baseline.binding, reordered.binding,
        "semantic rows, not table indices, bind identity"
    );

    let (_, changed_stop) = dated(1_600, 1);
    let mut bad_boarding = f.boarding_input(1_400);
    bad_boarding.rows[0].stop = changed_stop[0].clone();
    let bad_boarding = BoardingReplay::new(bad_boarding).unwrap();
    assert!(
        matches!(
            observe_execution(&physical, &bad_boarding, f.input()),
            Err(ExecutionError::WrongBoardingStop(_))
        ),
        "even an unselected cutoff belongs to the exact admitted dated stop"
    );

    let mut wrong_epoch = f.boarding_input(1_400);
    wrong_epoch.epoch = ScenarioEpoch::new(UtcMillis::new(1), ContentHash::hash(b"wrong epoch"));
    let wrong_epoch = BoardingReplay::new(wrong_epoch).unwrap();
    assert!(matches!(
        observe_execution(&physical, &wrong_epoch, f.input()),
        Err(ExecutionError::BoardingEpoch { .. })
    ));

    let mut wrong_trip = f.trip.clone();
    wrong_trip.plan.version += 1;
    assert!(matches!(
        observe_execution(
            &physical,
            &boarding,
            ExecutionInput {
                trip: &wrong_trip,
                ..f.input()
            }
        ),
        Err(ExecutionError::Connection(
            ConnectionError::InvalidTrip { .. }
        ))
    ));
    let mut wrong_yards = f.yards.clone();
    wrong_yards[0].anchor = AnchorId::new(99);
    assert!(matches!(
        observe_execution(
            &physical,
            &boarding,
            ExecutionInput {
                yards: &wrong_yards,
                ..f.input()
            }
        ),
        Err(ExecutionError::Connection(
            ConnectionError::WrongOrigin { .. }
        ))
    ));
    let mut wrong_carrier = f.script.clone();
    wrong_carrier.runs[0].railroad = RailroadId::new_checked(2);
    let wrong_carrier = MovementReplay::new(wrong_carrier).unwrap();
    assert!(matches!(
        observe_execution(&wrong_carrier, &boarding, f.input()),
        Err(ExecutionError::Connection(
            ConnectionError::WrongCarrier { .. }
        ))
    ));

    assert!(matches!(
        observe_execution(
            &physical,
            &boarding,
            ExecutionInput {
                activated_at: Tick::new(1_501),
                ..f.input()
            }
        ),
        Err(ExecutionError::ActivationAfterClose { .. })
    ));
    let mut later_issue = f.trip.clone();
    later_issue.built_at = Tick::new(100);
    assert!(matches!(
        observe_execution(
            &physical,
            &boarding,
            ExecutionInput {
                trip: &later_issue,
                ..f.input()
            }
        ),
        Err(ExecutionError::ActivationBeforeIssue { .. })
    ));
    let mut early = f.script.clone();
    early.runs[0].steps[0].enter = Tick::new(1_599);
    let early = MovementReplay::new(early).unwrap();
    assert!(matches!(
        observe_execution(&early, &boarding, f.input()),
        Err(ExecutionError::Connection(
            ConnectionError::EarlyDeparture { .. }
        ))
    ));
}

#[test]
fn refused_physical_entry_commits_neither_departure_membership_nor_usage() {
    let mut input = fixture().script;
    input.resources.truncate(1);
    input.runs[0].steps.truncate(1);
    let first = input.runs[0].clone();
    input.runs.push(TrainRun {
        train: key(2, 2),
        ..first
    });
    let cars = input.roster.cars().copied().collect::<Vec<_>>();
    input.roster = EntityRoster::new(
        cars,
        [
            Consist {
                train: key(2, 1),
                cars: vec![key(3, 1)],
            },
            Consist {
                train: key(2, 2),
                cars: vec![key(3, 2)],
            },
        ],
        [(key(3, 3), RailroadId::new_checked(1))],
    )
    .unwrap();
    let mut replay = MovementReplay::new(input).unwrap();
    replay.step().unwrap();
    let checkpoint = replay.checkpoint();
    assert!(
        replay.step().is_err(),
        "second train cannot enter occupied exclusive track"
    );
    assert_eq!(
        replay.checkpoint(),
        checkpoint,
        "refused admission must be atomic"
    );
    assert_eq!(
        replay.departures().map(|fact| fact.car).collect::<Vec<_>>(),
        vec![key(3, 1)]
    );
    assert_eq!(replay.usage().len(), 0);
}
