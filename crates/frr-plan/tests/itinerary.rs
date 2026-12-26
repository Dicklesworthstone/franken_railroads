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
        connections::{AmbiguityRule, ConnectionFault, DatedStop, PickupStop, expand_pickups},
        itinerary::*,
    },
    schema::{PlanVersionRef, ServicePromiseId, TripLeg, TripPlan},
};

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

fn dated_stops(run: ServiceRun, block: BlockId, depart: i64, arrive: i64) -> Vec<DatedStop> {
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
        PickupStop {
            departure: weekly(arrive + 2),
            pickups: vec![],
            cutoffs: vec![],
        },
    ];
    expand_pickups(
        run,
        &patterns,
        date,
        epoch,
        &rules,
        &cal,
        AmbiguityRule::Refuse,
    )
    .unwrap()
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
    let block = BlockId::new_checked(symbol);
    let stops = dated_stops(run, block, depart, arrive);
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

struct Fixture {
    trip: TripPlan,
    movements: Vec<CarryingLeg>,
    transfers: Vec<Transfer>,
    witnesses: Vec<LegWitness>,
    release: ReleasedCar,
    carry: Vec<CarryDisposition>,
}
impl Fixture {
    fn new(first_version: u32) -> Self {
        let movements = vec![
            movement(10, first_version, 101, 1, 2, 440, 485),
            movement(20, 2, 202, 2, 3, 515, 600),
        ];
        let handoff = Handoff {
            interchange: InterchangeId::new_checked(13),
            from: movements[0].carrier,
            to: movements[1].carrier,
            eligible_at: at(502),
        };
        let release = ReleasedCar {
            car: car(77),
            shipment: ShipmentId::new_checked(24),
            origin: YardId::new(1),
            destination: YardId::new(3),
            ready: at(410),
            promise: ServicePromiseId(42),
        };
        let legs = movements
            .iter()
            .enumerate()
            .map(|(i, m)| TripLeg {
                yard: m.from,
                run: m.board.run(),
                block: m.block,
                service: m.board.run().service,
                run_day: m.board.run_day(),
                board_at_stop: 0,
                cutoff: m.board.cutoff(m.block).unwrap(),
                planned_depart: m.board.departure(),
                planned_arrive: m.arrival,
                handoff: (i == 0).then_some(handoff.interchange),
            })
            .collect();
        let trip = TripPlan {
            car: release.car,
            shipment: release.shipment,
            legs,
            planned_delivery: at(600),
            built_at: at(414),
            plan: plan(2),
            revision: 1,
            promise: release.promise,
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
        Self {
            trip,
            movements,
            release,
            witnesses,
            carry: vec![],
            transfers: vec![Transfer {
                inbound: 0,
                outbound: 1,
                standard: DurationMs::new(15 * MIN as u64),
                handoff: Some(handoff),
            }],
        }
    }

    fn input(&self) -> CheckInput<'_> {
        CheckInput {
            cut: EvidenceCutId::from_digest(Digest::hash(b"frozen row set")),
            plan: plan(2),
            release: self.release,
            movements: &self.movements,
            transfers: &self.transfers,
            carried: &self.carry,
            ready_orders: &[],
            local: None,
        }
    }
    fn check(&self) -> Result<ItineraryReceipt, ItineraryFault> {
        check_itinerary(&self.trip, &self.input(), &self.witnesses)
    }
}
fn failed(index: usize, cause: LegFault) -> Result<ItineraryReceipt, ItineraryFault> {
    Err(ItineraryFault::Leg { index, cause })
}

#[test]
fn trip_labels_must_match_the_dated_calendar_witness() {
    let mut f = Fixture::new(2);
    f.check().unwrap();
    let leg = f.trip.legs[0].clone();
    f.trip.legs[0].service = ServiceSymbol::new(leg.service.get() + 1);
    assert_eq!(f.check(), failed(0, LegFault::WrongOccurrence));
    f.trip.legs[0] = leg;
    let day = &mut f.trip.legs[0].run_day.0;
    *day = (*day + 1) % 7;
    assert_eq!(f.check(), failed(0, LegFault::WrongOccurrence));
    eprintln!("trip: substituted service symbol and operating weekday refused independently");
}

#[test]
fn checked_two_carrier_itinerary_binds_trip_plan_and_cut() {
    let mut f = Fixture::new(2);
    let receipt = f.check().unwrap();
    assert_eq!(receipt.itinerary, f.trip.digest());
    assert_eq!(receipt.issued_by, plan(2));
    let mut cut = f.input();
    cut.cut = EvidenceCutId::from_digest(Digest::hash(b"next cut"));
    assert_ne!(
        check_itinerary(&f.trip, &cut, &f.witnesses).unwrap(),
        receipt
    );
    f.trip.revision += 1;
    assert_ne!(f.check().unwrap().itinerary, receipt.itinerary);
    f.trip.plan.digest = Digest::hash(b"substituted plan");
    assert_eq!(f.check(), Err(ItineraryFault::WrongPlan));
    f.trip.plan = plan(2);
    f.trip.car = car(76);
    assert_eq!(f.check(), Err(ItineraryFault::WrongRelease));
    f.trip.car = f.release.car;
    f.trip.shipment = ShipmentId::new_checked(79);
    assert_eq!(f.check(), Err(ItineraryFault::WrongRelease));
}

#[test]
fn transfer_must_resolve_for_the_same_carrier_pair_and_boarding() {
    let mut f = Fixture::new(2);
    f.witnesses[1].transfer = None;
    assert_eq!(f.check(), failed(1, LegFault::MissingTransfer));
    f.witnesses[1].transfer = Some(0);
    f.transfers[0].outbound = 0;
    assert_eq!(f.check(), failed(1, LegFault::WrongTransfer));
    f.transfers[0].outbound = 1;
    f.transfers[0].handoff.as_mut().unwrap().to = RailroadId::new_checked(203);
    assert_eq!(f.check(), failed(1, LegFault::InvalidHandoff));
    f.transfers[0].handoff = None;
    f.trip.legs[0].handoff = None;
    assert_eq!(f.check(), failed(1, LegFault::InvalidHandoff));
}

#[test]
fn substituted_cutoff_and_missed_booked_connection_refused_at_leg() {
    let mut f = Fixture::new(2);
    f.trip.legs[1].cutoff = at(515);
    assert_eq!(
        f.check(),
        failed(
            1,
            LegFault::Boarding(ConnectionFault::SubstitutedCutoff { expected: at(505) })
        )
    );
    f.trip.legs[1].cutoff = at(505);
    f.transfers[0].handoff.as_mut().unwrap().eligible_at = at(506);
    let missed = failed(
        1,
        LegFault::Boarding(ConnectionFault::Missed {
            ready: at(506),
            cutoff: at(505),
        }),
    );
    assert_eq!(f.check(), missed);
    f.transfers[0].handoff.as_mut().unwrap().eligible_at = at(490);
    f.transfers[0].standard = DurationMs::new(21 * MIN as u64);
    assert_eq!(f.check(), missed);
}

#[test]
fn itinerary_cannot_jump_yards_retime_a_leg_or_substitute_its_block() {
    let mut f = Fixture::new(2);
    f.trip.legs[1].yard = YardId::new(99);
    assert_eq!(f.check(), failed(1, LegFault::WrongYard));
    f.trip.legs[1].yard = YardId::new(2);
    f.trip.legs[1].planned_arrive = at(580);
    assert_eq!(f.check(), failed(1, LegFault::WrongTimes));
    f.trip.legs[1].planned_arrive = at(600);
    f.trip.legs[1].block = f.movements[0].block;
    assert_eq!(f.check(), failed(1, LegFault::WrongBlock));
    f.trip.legs[1].block = f.movements[1].block;
    f.release.destination = YardId::new(8);
    assert_eq!(f.check(), Err(ItineraryFault::WrongDestination));
}

#[test]
fn carryover_requires_the_exact_dated_run_and_old_plan_digest() {
    let mut f = Fixture::new(1);
    assert_eq!(f.check(), failed(0, LegFault::WrongVersion));
    f.carry.push(CarryDisposition {
        run: f.trip.legs[0].run,
        issued_by: plan(1),
    });
    f.witnesses[0].carry = Some(0);
    assert!(f.check().is_ok());
    f.carry[0].issued_by.digest = Digest::hash(b"different old body");
    assert_eq!(f.check(), failed(0, LegFault::WrongVersion));
}

#[test]
fn empty_trip_requires_dated_local_delivery_within_window() {
    let mut f = Fixture::new(2);
    f.trip.legs.clear();
    f.witnesses.clear();
    assert_eq!(f.check(), Err(ItineraryFault::NoLocalService));
    let mut input = f.input();
    let mut local = LocalCompletion {
        service: f.movements[0].board.run(),
        from: f.release.origin,
        to: f.release.destination,
        window: (at(400), at(601)),
        pickup: at(440),
        delivered: at(600),
    };
    input.local = Some(local);
    assert!(check_itinerary(&f.trip, &input, &[]).is_ok());
    local.window.1 = at(600);
    input.local = Some(local);
    assert_eq!(
        check_itinerary(&f.trip, &input, &[]),
        Err(ItineraryFault::InvalidLocalService)
    );
}

#[test]
fn checked_path_uses_resolved_carrier_and_issuer_but_ignores_row_order() {
    let mut fixture = Fixture::new(1);
    fixture.carry.push(CarryDisposition {
        run: fixture.trip.legs[0].run,
        issued_by: plan(1),
    });
    fixture.witnesses[0].carry = Some(0);
    let first = fixture.check().unwrap();

    fixture.movements.swap(0, 1);
    fixture.witnesses[0].movement = 1;
    fixture.witnesses[1].movement = 0;
    fixture.transfers[0].inbound = 1;
    fixture.transfers[0].outbound = 0;
    assert_eq!(fixture.check().unwrap(), first);

    let new_issuer = Digest::hash(b"alternative admitted carried-run body");
    fixture.movements[1].plan.digest = new_issuer;
    fixture.carry[0].issued_by.digest = new_issuer;
    let reissued = fixture.check().unwrap();
    assert_eq!(first.itinerary, reissued.itinerary);
    assert_ne!(first.checked_path, reissued.checked_path);

    let new_carrier = RailroadId::new_checked(303);
    fixture.movements[1].carrier = new_carrier;
    fixture.transfers[0].handoff.as_mut().unwrap().from = new_carrier;
    let transferred = fixture.check().unwrap();
    assert_eq!(reissued.itinerary, transferred.itinerary);
    assert_ne!(reissued.checked_path, transferred.checked_path);
}

#[test]
fn local_only_checked_path_binds_the_selected_service_and_pickup() {
    let mut fixture = Fixture::new(2);
    fixture.trip.legs.clear();
    let mut input = fixture.input();
    input.local = Some(LocalCompletion {
        service: fixture.movements[0].board.run(),
        from: fixture.release.origin,
        to: fixture.release.destination,
        window: (at(400), at(601)),
        pickup: at(440),
        delivered: at(600),
    });
    let first = check_itinerary(&fixture.trip, &input, &[]).unwrap();
    input.local.as_mut().unwrap().service = fixture.movements[1].board.run();
    let alternative = check_itinerary(&fixture.trip, &input, &[]).unwrap();
    assert_eq!(first.itinerary, alternative.itinerary);
    assert_ne!(first.checked_path, alternative.checked_path);
    input.local.as_mut().unwrap().pickup = at(445);
    let retimed = check_itinerary(&fixture.trip, &input, &[]).unwrap();
    assert_eq!(alternative.itinerary, retimed.itinerary);
    assert_ne!(alternative.checked_path, retimed.checked_path);
}

#[test]
fn checked_path_binds_the_setout_index_even_at_the_same_yard_and_tick() {
    let mut fixture = Fixture::new(2);
    let original = fixture.check().unwrap();
    let movement = &mut fixture.movements[1];
    let stops = dated_stops(movement.board.run(), movement.block, 515, 600);
    assert_eq!(movement.set_out.departure(), stops[2].departure());
    movement.set_out = stops[2].clone();
    let later_call = fixture.check().unwrap();
    assert_eq!(original.itinerary, later_call.itinerary);
    assert_ne!(original.checked_path, later_call.checked_path);
}
