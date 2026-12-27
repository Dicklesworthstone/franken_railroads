use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::{
        BlockId, EntityKey, EntityKind, EntityKindRegistry, InterchangeId, RailroadId, ShipmentId,
        YardId,
    },
    quantity::DurationMs,
    service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol, WeekTime},
    time::*,
};
use frr_plan::{
    check::{
        connections::{AmbiguityRule, Boarding, PickupStop, SameTickOrder, expand_pickups},
        itinerary::*,
    },
    schema::{PlanVersionRef, ServicePromiseId},
};
use frr_plan_solve::itinerary::{Gap, SearchFault, earliest_itinerary};

const MIN: i64 = 60_000;
fn at(minute: i64) -> Tick {
    Tick::new(minute * MIN)
}
fn plan(version: u32) -> PlanVersionRef {
    PlanVersionRef {
        plan: PlanId::new(7),
        version,
        digest: Digest::hash(&version.to_be_bytes()),
    }
}
fn car(n: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKind::new_checked(3, EntityKindRegistry::built_in().unwrap()).unwrap(),
        n,
    )
    .unwrap()
}

fn clock() -> (CivilDate, PinnedZoneRules, OperatingCalendar, ScenarioEpoch) {
    let date = CivilDate::new(2026, 11, 30).unwrap();
    let zero = date.start_of_day().unwrap();
    let zone = ZoneRulesId::new("Fixture/Freight").unwrap();
    let table = ZoneRules::new(
        zone.clone(),
        UtcMillis::new(zero.get() - 3 * 86_400_000),
        UtcMillis::new(zero.get() + 3 * 86_400_000),
        0,
        vec![],
    )
    .unwrap();
    let rules = PinnedZoneRules::new(Digest::hash(b"synthetic itinerary"), vec![table]).unwrap();
    let cal = OperatingCalendar::new(
        zone,
        rules.revision(),
        LocalTime::new(0, 0, 0, 0).unwrap(),
        LocalResolution::RequireOffset,
    );
    let epoch = ScenarioEpoch::new(zero, cal.digest());
    (date, rules, cal, epoch)
}

fn movement(
    symbol: u32,
    version: u32,
    carrier: u32,
    from: u32,
    to: u32,
    depart: i64,
    arrive: i64,
) -> CarryingLeg {
    let issuer = plan(version);
    let run = ServiceRun {
        plan: issuer.plan,
        version,
        service: ServiceSymbol::new(symbol),
        date: ServiceDate::new(0),
        section: 1,
    };
    let (date, rules, cal, epoch) = clock();
    let block = BlockId::new_checked(symbol);
    let weekly = |m| WeekTime::new(u32::try_from(at(m).get()).unwrap()).unwrap();
    let patterns = [
        PickupStop {
            departure: weekly(depart),
            pickups: vec![block],
            cutoffs: vec![(block, weekly(depart - 10))],
        },
        PickupStop {
            departure: weekly(arrive + 2),
            pickups: vec![],
            cutoffs: vec![],
        },
    ];
    let stops = expand_pickups(
        run,
        &patterns,
        date,
        epoch,
        &rules,
        &cal,
        AmbiguityRule::Refuse,
    )
    .unwrap();
    CarryingLeg {
        plan: issuer,
        board: stops[0].clone(),
        set_out: stops[1].clone(),
        carrier: RailroadId::new_checked(carrier),
        from: YardId::new(from),
        to: YardId::new(to),
        block,
        arrival: at(arrive),
    }
}

fn release() -> ReleasedCar {
    ReleasedCar {
        car: car(20),
        shipment: ShipmentId::new_checked(7),
        origin: YardId::new(1),
        destination: YardId::new(3),
        ready: at(410),
        promise: ServicePromiseId(4),
    }
}
fn cut<'a>(moves: &'a [CarryingLeg], transfers: &'a [Transfer]) -> CheckInput<'a> {
    CheckInput {
        cut: EvidenceCutId::from_digest(Digest::hash(b"synthetic released-car movement rows")),
        release: release(),
        plan: plan(2),
        movements: moves,
        transfers,
        carried: &[],
        ready_orders: &[],
        local: None,
    }
}

#[test]
fn later_direct_wins_when_earlier_departure_misses_connection() {
    let moves = [
        movement(10, 2, 101, 1, 2, 430, 490),
        movement(11, 2, 101, 2, 3, 510, 580),
        movement(12, 2, 101, 1, 3, 480, 610),
    ];
    let mut links = [Transfer {
        inbound: 0,
        outbound: 1,
        standard: DurationMs::new(15 * MIN as u64),
        handoff: None,
    }];
    let result = earliest_itinerary(&cut(&moves, &links), at(412), 3).unwrap();
    assert_eq!(result.trip.legs.len(), 1);
    assert_eq!(result.trip.planned_delivery, at(610));
    assert_eq!(result.trip.legs[0].run, moves[2].board.run());
    assert_eq!(result.receipt.itinerary, result.trip.digest());

    // An independently feasible eight-minute standard catches the faster transfer.
    links[0].standard = DurationMs::new(8 * MIN as u64);
    let inputs = cut(&moves, &links);
    let result = earliest_itinerary(&inputs, at(412), 3).unwrap();
    assert_eq!(result.trip.planned_delivery, at(580));
    assert_eq!(result.trip.legs.len(), 2);
    assert_eq!(
        result.receipt,
        check_itinerary(&result.trip, &inputs, &result.witnesses).unwrap()
    );
}

#[test]
fn missing_handoff_and_late_documentation_cannot_deliver() {
    let moves = [
        movement(10, 2, 101, 1, 2, 430, 490),
        movement(11, 2, 202, 2, 3, 510, 580),
    ];
    let mut links = [Transfer {
        inbound: 0,
        outbound: 1,
        standard: DurationMs::new(5 * MIN as u64),
        handoff: None,
    }];
    let result = earliest_itinerary(&cut(&moves, &links), at(410), 1);
    assert!(matches!(
        result,
        Err(SearchFault::NoItinerary {
            first_gap: Gap::MissingHandoff { .. },
            reachable_movements: 1
        })
    ));
    links[0].handoff = Some(Handoff {
        interchange: InterchangeId::new_checked(15),
        from: moves[0].carrier,
        to: moves[1].carrier,
        eligible_at: at(501),
    });
    assert!(matches!(earliest_itinerary(&cut(&moves,&links),at(410),1),
        Err(SearchFault::NoItinerary { first_gap:Gap::MissedBoarding {cutoff,..},reachable_movements:1 }) if cutoff==at(500)));
    links[0].handoff.as_mut().unwrap().eligible_at = at(499);
    let result = earliest_itinerary(&cut(&moves, &links), at(410), 1).unwrap();
    assert_eq!(
        result.trip.legs[0].handoff,
        Some(InterchangeId::new_checked(15))
    );
    assert_eq!(result.trip.legs[1].cutoff, at(500));
}

#[test]
fn ties_are_stable_across_input_row_order() {
    let a = movement(21, 2, 101, 1, 3, 440, 580);
    let b = movement(20, 2, 101, 1, 3, 450, 580);
    let selected = b.board.run();
    for moves in [[a.clone(), b.clone()], [b, a]] {
        let trip = earliest_itinerary(&cut(&moves, &[]), at(410), 1)
            .unwrap()
            .trip;
        assert_eq!(trip.legs[0].run, selected);
    }
}

#[test]
fn carried_run_and_equal_tick_require_their_respective_evidence() {
    let moves = [movement(13, 1, 101, 1, 3, 420, 570)];
    let mut input = cut(&moves, &[]);
    assert!(matches!(
        earliest_itinerary(&input, at(410), 1),
        Err(SearchFault::NoItinerary { .. })
    ));
    let carry = [CarryDisposition {
        run: moves[0].board.run(),
        issued_by: plan(1),
    }];
    input.carried = &carry;
    assert!(matches!(
        earliest_itinerary(&input, at(410), 1),
        Err(SearchFault::NoItinerary {
            first_gap: Gap::MissedBoarding { .. },
            ..
        })
    ));
    let event = |oseq| frr_core::key::EventKey {
        t: at(410),
        round: 0,
        phase: frr_core::key::Phase::Yard,
        target: car(20),
        origin: car(20),
        oseq,
    };
    let orders = [SameTickOrder {
        car: car(20),
        boarding: Boarding {
            run: moves[0].board.run(),
            stop: 0,
            block: moves[0].block,
        },
        ready_event: event(1),
        close_event: event(2),
    }];
    input.ready_orders = &orders;
    let trip = earliest_itinerary(&input, at(410), 1).unwrap();
    assert_eq!(trip.witnesses[0].carry, Some(0));
    assert_eq!(trip.witnesses[0].same_tick, Some(0));
}

#[test]
fn eligible_local_competes_with_linehaul_and_must_pass_the_checker() {
    let moves = [movement(13, 2, 101, 1, 3, 440, 570)];
    let mut input = cut(&moves, &[]);
    input.local = Some(LocalCompletion {
        service: moves[0].board.run(),
        from: input.release.origin,
        to: input.release.destination,
        window: (at(400), at(600)),
        pickup: at(420),
        delivered: at(570),
    });
    let local = earliest_itinerary(&input, at(410), 1).unwrap();
    assert!(local.trip.legs.is_empty());
    input.local.as_mut().unwrap().window.1 = at(570);
    assert_eq!(
        earliest_itinerary(&input, at(410), 1)
            .unwrap()
            .trip
            .legs
            .len(),
        1
    );
}

#[test]
fn expired_alternative_does_not_hide_an_onward_dead_end() {
    let moves = [
        movement(10, 2, 101, 1, 2, 430, 490),
        movement(11, 2, 101, 2, 3, 480, 520),
        movement(12, 2, 101, 2, 4, 530, 580),
    ];
    let transfers = [
        Transfer {
            inbound: 0,
            outbound: 1,
            standard: DurationMs::new(0),
            handoff: None,
        },
        Transfer {
            inbound: 0,
            outbound: 2,
            standard: DurationMs::new(0),
            handoff: None,
        },
    ];
    assert!(matches!(
        earliest_itinerary(&cut(&moves, &transfers), at(410), 1),
        Err(SearchFault::NoItinerary {
            first_gap: Gap::MissingConnection { yard, after: Some(run) }, reachable_movements: 2,
        }) if yard == YardId::new(4) && run == moves[2].board.run()
    ));
}

#[test]
fn missing_all_origin_trains_reports_the_most_recent_expired_cutoff() {
    let moves = [
        movement(10, 2, 101, 1, 3, 430, 490),
        movement(11, 2, 101, 1, 3, 550, 600),
    ];
    assert!(matches!(
        earliest_itinerary(&cut(&moves, &[]), at(560), 1),
        Err(SearchFault::NoItinerary {
            first_gap: Gap::MissedBoarding { run, cutoff, .. }, reachable_movements: 0,
        }) if cutoff == at(540) && run == moves[1].board.run()
    ));
}

/// Two blocks boarding at different stops of one physical train. The
/// through move and the short move share capacity only on their overlap.
#[test]
fn fleet_books_adjacent_sections_and_never_partially_reserves_a_refused_trip() {
    use frr_plan_solve::booking::*;
    let run = movement(10, 2, 101, 1, 3, 440, 580).board.run();
    let day = CivilDate::new(2026, 11, 30).unwrap();
    let zone = ZoneRulesId::new("Test/Booking").unwrap();
    let rules = PinnedZoneRules::new(
        Digest::hash(b"booking UTC"),
        vec![
            ZoneRules::new(
                zone.clone(),
                UtcMillis::new(i64::MIN),
                UtcMillis::new(i64::MAX),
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
        LocalResolution::RequireOffset,
    );
    let a = BlockId::new_checked(50);
    let b = BlockId::new_checked(51);
    let stop = |minute, blocks: &[BlockId]| {
        let time = |m| WeekTime::new(u32::try_from(at(m).get()).unwrap()).unwrap();
        PickupStop {
            departure: time(minute),
            pickups: blocks.to_vec(),
            cutoffs: blocks.iter().map(|b| (*b, time(minute - 5))).collect(),
        }
    };
    let stops = expand_pickups(
        run,
        &[stop(440, &[a]), stop(500, &[b]), stop(580, &[])],
        day,
        ScenarioEpoch::new(day.start_of_day().unwrap(), calendar.digest()),
        &rules,
        &calendar,
        AmbiguityRule::Refuse,
    )
    .unwrap();
    let leg = |start: usize, end: usize, block| CarryingLeg {
        plan: plan(2),
        board: stops[start].clone(),
        set_out: stops[end].clone(),
        from: YardId::new(1 + start as u32),
        to: YardId::new(1 + end as u32),
        carrier: RailroadId::new_checked(101),
        block,
        arrival: stops[end].departure(),
    };
    let movements = [leg(0, 2, a), leg(1, 2, b), leg(0, 1, a)];
    let rows = [0, 1].map(|from_stop| SectionCapacity {
        section: Section { run, from_stop },
        capacity: 1,
    });
    let request = |id, priority, from, to| BookingRequest {
        priority,
        release: ReleasedCar {
            car: car(id),
            origin: YardId::new(from),
            destination: YardId::new(to),
            ..release()
        },
    };
    let requests = [
        request(31, 1, 1, 2),
        request(30, 1, 1, 3),
        request(32, 0, 2, 3),
    ];
    let cut_id = cut(&movements, &[]).cut;
    let run_batch = |requests: &[BookingRequest], rows: &[SectionCapacity]| {
        book_freight(plan(2), cut_id, &movements, &[], rows, requests, at(410))
    };
    for order in [requests, [requests[1], requests[2], requests[0]]] {
        let batch = run_batch(&order, &rows).unwrap();
        assert_eq!(
            batch
                .bookings
                .iter()
                .map(|d| d.request.release.car)
                .collect::<Vec<_>>(),
            vec![car(32), car(30), car(31)]
        );
        assert!(matches!(
            batch.bookings[0].outcome,
            BookingOutcome::Booked(_)
        ));
        assert!(
            matches!(batch.bookings[1].outcome, BookingOutcome::Capacity { section } if section == rows[1].section)
        );
        assert!(matches!(
            batch.bookings[2].outcome,
            BookingOutcome::Booked(_)
        ));
        for row in rows {
            assert_eq!(batch.utilization[&row.section].booked, 1);
        }
    }
    assert_eq!(
        run_batch(&requests, &rows[..1]).unwrap_err(),
        BookingFault::MissingCapacity(rows[1].section)
    );
    assert_eq!(
        run_batch(&[requests[0]; 2], &rows).unwrap_err(),
        BookingFault::DuplicateCar(car(31))
    );
    assert_eq!(
        run_batch(&requests, &[rows[0]; 2]).unwrap_err(),
        BookingFault::DuplicateCapacity(rows[0].section)
    );
}

#[test]
fn fleet_replans_over_a_later_train_and_preserves_original_witness_indices() {
    use frr_plan_solve::booking::*;
    let movements = [
        movement(10, 2, 101, 1, 3, 440, 570),
        movement(11, 2, 101, 1, 3, 450, 600),
    ];
    let rows = movements.each_ref().map(|leg| SectionCapacity {
        section: Section {
            run: leg.board.run(),
            from_stop: 0,
        },
        capacity: 1,
    });
    let reqs = [1, 2, 3].map(|id| BookingRequest {
        priority: 0,
        release: ReleasedCar {
            car: car(id),
            ..release()
        },
    });
    let batch = book_freight(
        plan(2),
        cut(&movements, &[]).cut,
        &movements,
        &[],
        &rows,
        &reqs,
        at(410),
    )
    .unwrap();
    for (index, decision) in batch.bookings[..2].iter().enumerate() {
        let BookingOutcome::Booked(found) = &decision.outcome else {
            panic!("expected booked route")
        };
        assert_eq!(found.witnesses[0].movement, index);
        let mut input = cut(&movements, &[]);
        input.release = decision.request.release;
        assert_eq!(
            check_itinerary(&found.trip, &input, &found.witnesses).unwrap(),
            found.receipt
        );
    }
    assert!(
        matches!(batch.bookings[2].outcome, BookingOutcome::Capacity { section } if section == rows[0].section)
    );
    let late = book_freight(
        plan(2),
        cut(&movements, &[]).cut,
        &movements,
        &[],
        &rows,
        &reqs,
        at(500),
    )
    .unwrap();
    assert!(
        late.bookings
            .iter()
            .all(|d| matches!(d.outcome, BookingOutcome::NoItinerary { .. }))
    );
}

#[test]
fn dated_solver_binds_local_delivery_to_the_published_stop_and_clock() {
    use frr_core::{
        ids::AnchorRef,
        key::ShipperSiteId,
        rng::{IntQuantileTable, QUANTILE_KNOTS, QuantizerId},
        service::{AssignmentId, AssignmentRef, ServiceDays},
    };
    use frr_plan::{
        check::{
            connections::RunCalendar,
            dated::{CalendarPin, DatedInput, GraphFault, LocalVisit},
        },
        schema::{
            ActivationPolicy, BlockingPlan, EmptyDistributionPolicy, IndustryStop, LocalService,
            OperatingPlanBody, PowerPlan, TrackId,
        },
    };
    use frr_plan_solve::itinerary::{DatedSearchFault, earliest_dated_itinerary};
    let (date, rules, cal, epoch) = clock();
    let clock = CalendarPin {
        calendar: RunCalendar {
            service_date_origin: date,
            epoch,
            rules: &rules,
            calendar: &cal,
        },
        default_rule: AmbiguityRule::Refuse,
        sections: &[],
        changes: &[],
    };
    let release = release();
    let week = |m| WeekTime::new(u32::try_from(at(m).get()).unwrap()).unwrap();
    let knots = vec![500_i64; QUANTILE_KNOTS].into_boxed_slice();
    let law = QuantizerId::LINEAR_4097_FLOOR;
    let hash = IntQuantileTable::content_digest(&knots, law).unwrap();
    let site = ShipperSiteId::new_checked(19);
    let symbol = ServiceSymbol::new(4);
    let body = OperatingPlanBody {
        id: plan(1).plan,
        version: 2,
        valid: (Tick::ZERO, at(1440)),
        expected_incumbent: plan(1),
        world: Digest::hash(b"local industry"),
        activation: ActivationPolicy::AtTick(Tick::ZERO),
        services: vec![],
        blocking: BlockingPlan {
            blocks: vec![],
            rules: vec![],
            carried_by: vec![],
        },
        standards: vec![],
        locals: vec![LocalService {
            home: release.origin,
            symbol,
            days: ServiceDays::new(1).unwrap(),
            on_duty: week(390),
            max_cars: 3,
            assignment: AssignmentRef {
                id: AssignmentId::new(1),
                version: 1,
            },
            stops: vec![IndustryStop {
                customer: site,
                tracks: vec![TrackId::new_checked(1)],
                capacity_mm: 240_000,
                window: (week(400), week(600)),
                switch_time: IntQuantileTable::new(knots, law, hash).unwrap(),
            }],
        }],
        power: PowerPlan {
            cycles: vec![],
            fueling: vec![],
            shop: vec![],
        },
        crew: None,
        empty: EmptyDistributionPolicy {
            pools: vec![],
            horizon_days: 1,
            bucket_ms: at(1),
        },
    };
    let service = ServiceRun {
        plan: body.id,
        version: body.version,
        service: symbol,
        date: ServiceDate::new(0),
        section: 0,
    };
    let mut input = DatedInput {
        cut: cut(&[], &[]).cut,
        anchor: AnchorRef::from_digest(Digest::hash(b"industry state")),
        release,
        offers: &[],
        transfers: &[],
        ready_orders: &[],
        local: Some(LocalVisit {
            site,
            stop: 0,
            completion: LocalCompletion {
                service,
                from: release.origin,
                to: release.destination,
                window: (at(400), at(600)),
                pickup: at(420),
                delivered: at(570),
            },
        }),
    };
    let solve = |input: &DatedInput<'_>| {
        earliest_dated_itinerary(
            &body,
            TickInterval::new(Tick::ZERO, at(1440)).unwrap(),
            &clock,
            input,
            at(410),
            1,
        )
    };
    let result = solve(&input).unwrap();
    assert!(result.trip.trip.legs.is_empty());
    assert_eq!(result.trip.trip.planned_delivery, at(570));
    assert_eq!(result.receipt.checked, result.trip.receipt);
    assert_eq!(result.receipt.checked.issued_by, body.reference());
    input.local.as_mut().unwrap().site = ShipperSiteId::new_checked(20);
    assert_eq!(
        solve(&input).unwrap_err(),
        DatedSearchFault::Graph(GraphFault::InvalidLocal)
    );
    input.local.as_mut().unwrap().site = site;
    input.local.as_mut().unwrap().completion.window.1 = at(601);
    assert_eq!(
        solve(&input).unwrap_err(),
        DatedSearchFault::Graph(GraphFault::InvalidLocal)
    );
    eprintln!(
        "dated solver delivered at 09:30 for the declared siding only and rejected the extended window"
    );
}
