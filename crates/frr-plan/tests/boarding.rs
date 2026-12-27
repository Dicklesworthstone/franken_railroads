use frr_core::{
    Digest,
    key::{BlockId, EntityKey, EntityKind, EntityKindRegistry, EventKey, Phase},
    quantity::DurationMs,
    service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol, WeekTime},
    time::*,
};
use frr_plan::check::connections::*;

const DAY: i64 = 86_400_000;
const MIN: i64 = 60_000;
const MONDAY: i64 = 4; // Unix day four is Monday, 1970-01-05.

fn weekly(day: u32, hour: u32, minute: u32) -> WeekTime {
    WeekTime::new(((24 * day + hour) * 60 + minute) * 60_000).unwrap()
}
fn run() -> ServiceRun {
    ServiceRun {
        plan: PlanId::new(1),
        version: 1,
        service: ServiceSymbol::new(2),
        date: ServiceDate::new(0),
        section: 1,
    }
}
fn block() -> BlockId {
    BlockId::new_checked(3)
}
fn pattern(day: u32, hour: u32, minute: u32, cutoff: WeekTime) -> PickupStop {
    PickupStop {
        departure: weekly(day, hour, minute),
        pickups: vec![block()],
        cutoffs: vec![(block(), cutoff)],
    }
}

struct Calendar {
    rules: PinnedZoneRules,
    cal: OperatingCalendar,
    epoch: ScenarioEpoch,
}
impl Calendar {
    fn new(transitions: Vec<ZoneTransition>, boundary_hour: u8) -> Self {
        let zone = ZoneRulesId::new("Fixture/Station").unwrap();
        let table = ZoneRules::new(
            zone.clone(),
            UtcMillis::new(-10 * DAY),
            UtcMillis::new(35 * DAY),
            0,
            transitions,
        )
        .unwrap();
        let rules =
            PinnedZoneRules::new(Digest::hash(b"synthetic boarding test"), vec![table]).unwrap();
        let cal = OperatingCalendar::new(
            zone,
            rules.revision(),
            LocalTime::new(boundary_hour, 0, 0, 0).unwrap(),
            LocalResolution::EarlierOccurrence,
        );
        let epoch = ScenarioEpoch::new(UtcMillis::new(MONDAY * DAY), cal.digest());
        Self { rules, cal, epoch }
    }

    fn expand(
        &self,
        first_day: i64,
        stops: &[PickupStop],
        ambiguity: AmbiguityRule,
    ) -> Result<Vec<DatedStop>, ExpansionFault> {
        expand_pickups(
            run(),
            stops,
            CivilDate::from_unix_day(first_day).unwrap(),
            self.epoch,
            &self.rules,
            &self.cal,
            ambiguity,
        )
    }
}

#[test]
fn expansion_rejects_missing_duplicate_unexpected_and_late_cutoffs() {
    let calendar = Calendar::new(vec![], 0);
    let expand = |stop| calendar.expand(MONDAY, &[stop], AmbiguityRule::Refuse);
    let stop = pattern(0, 10, 0, weekly(0, 9, 50));
    let mut missing = stop.clone();
    missing.cutoffs.clear();
    assert_eq!(
        expand(missing),
        Err(ExpansionFault::MissingCutoff {
            stop: 0,
            block: block()
        })
    );
    let mut duplicate = stop.clone();
    duplicate.cutoffs.push(duplicate.cutoffs[0]);
    assert_eq!(
        expand(duplicate),
        Err(ExpansionFault::DuplicateCutoff {
            stop: 0,
            block: block()
        })
    );
    let mut extra = stop.clone();
    let other = BlockId::new_checked(4);
    extra.cutoffs.push((other, weekly(0, 9, 50)));
    assert_eq!(
        expand(extra),
        Err(ExpansionFault::UnexpectedCutoff {
            stop: 0,
            block: other
        })
    );
    assert_eq!(
        expand(pattern(0, 10, 0, weekly(0, 10, 1))),
        Err(ExpansionFault::AfterDeparture {
            stop: 0,
            block: block()
        })
    );
}

#[test]
fn sunday_rollover_and_operating_day_boundary_preserve_relative_service_week() {
    let calendar = Calendar::new(vec![], 4);
    let sunday = MONDAY + 6;
    let stops = [
        pattern(6, 23, 30, weekly(6, 23, 0)),
        pattern(0, 2, 0, weekly(0, 1, 30)),
    ];
    let dated = calendar
        .expand(sunday, &stops, AmbiguityRule::Refuse)
        .unwrap();
    assert_eq!(
        dated[0].cutoff(block()),
        Some(Tick::new(6 * DAY + 23 * 60 * MIN))
    );
    assert_eq!(
        dated[1].cutoff(block()),
        Some(Tick::new(7 * DAY + 90 * MIN))
    );
    // A run selected for Tuesday uses its Wednesday 02:00 occurrence under the 04:00 boundary.
    let single = calendar
        .expand(MONDAY + 1, &[stops[1].clone()], AmbiguityRule::Refuse)
        .unwrap();
    assert_eq!(single[0].departure(), Tick::new(2 * DAY + 120 * MIN));
}

#[test]
fn fall_back_uses_pinned_ambiguity_rule_for_pickup() {
    let at = UtcMillis::new((MONDAY + 6) * DAY + 120 * MIN);
    let calendar = Calendar::new(
        vec![ZoneTransition {
            at,
            seconds_east: -3600,
        }],
        0,
    );
    let stop = pattern(6, 3, 0, weekly(6, 1, 30));
    let expand = |ambiguity| calendar.expand(MONDAY + 6, std::slice::from_ref(&stop), ambiguity);
    assert_eq!(
        expand(AmbiguityRule::Refuse),
        Err(ExpansionFault::Calendar(CalendarFault::AmbiguousLocalTime))
    );
    for (rule, minutes) in [
        (AmbiguityRule::EarlierInstant, 90),
        (AmbiguityRule::LaterInstant, 150),
    ] {
        assert_eq!(
            expand(rule).unwrap()[0].cutoff(block()),
            Some(Tick::new(6 * DAY + minutes * MIN))
        );
    }
}

#[test]
fn committed_pickups_keep_both_occurrences_of_the_repeated_hour() {
    let day = MONDAY + 6;
    let date = CivilDate::from_unix_day(day).unwrap();
    let calendar = Calendar::new(
        vec![ZoneTransition {
            at: UtcMillis::new(day * DAY + 120 * MIN),
            seconds_east: -3600,
        }],
        0,
    );
    let tick = |minutes| Tick::new(6 * DAY + minutes * MIN);
    let bind = |stops: &[PickupStop<Tick>]| {
        bind_dated_pickups(
            run(),
            stops,
            date,
            calendar.epoch,
            &calendar.rules,
            &calendar.cal,
        )
    };
    let pattern_at = |departure, cutoff| PickupStop {
        departure: tick(departure),
        pickups: vec![block()],
        cutoffs: vec![(block(), tick(cutoff))],
    };
    // A 20-minute trip from the first 01:50 to the second 01:10.
    let mut stops = [pattern_at(110, 90), pattern_at(130, 125)];
    let weekly = [
        pattern(6, 1, 50, weekly(6, 1, 30)),
        pattern(6, 1, 10, weekly(6, 1, 5)),
    ];
    for rule in [AmbiguityRule::EarlierInstant, AmbiguityRule::LaterInstant] {
        let rows = calendar.expand(day, &weekly, rule).unwrap();
        assert!(rows[1].departure() > tick(130));
    }
    let dated = bind(&stops).unwrap();
    assert_eq!(dated[0].departure(), tick(110));
    assert_eq!(dated[1].departure(), tick(130));
    assert_eq!(dated[1].stop(), 1);
    assert_eq!(dated[0].cutoff(block()), Some(tick(90)));
    assert_eq!(dated[1].cutoff(block()), Some(tick(125)));
    assert_eq!(dated[0].run_day(), dated[1].run_day());
    stops[1] = pattern_at(130, 131);
    assert_eq!(
        bind(&stops),
        Err(ExpansionFault::AfterDeparture {
            stop: 1,
            block: block()
        })
    );
    stops[1] = pattern_at(109, 105);
    assert_eq!(
        bind(&stops),
        Err(ExpansionFault::DepartureReversed { stop: 1 })
    );
    stops[1] = pattern_at(130, 125);
    stops[1].cutoffs.clear();
    assert_eq!(
        bind(&stops),
        Err(ExpansionFault::MissingCutoff {
            stop: 1,
            block: block()
        })
    );
    stops[0] = pattern_at(-1, -2);
    assert_eq!(bind(&stops), Err(ExpansionFault::ServiceDayMismatch));
    stops[0] = pattern_at(110, 90);
    stops[1] = pattern_at(36 * 1440, 125);
    assert_eq!(
        bind(&stops),
        Err(ExpansionFault::Calendar(CalendarFault::OutsideRuleRevision))
    );
    eprintln!(
        "Repeated hour retained both offsets, both pickup cutoffs and the 20-minute order. Reversed, late, incomplete, wrong-day and uncovered inputs refused."
    );
}

fn car() -> EntityKey {
    let kind = EntityKind::new_checked(3, EntityKindRegistry::built_in().unwrap()).unwrap();
    EntityKey::new_checked(kind, 8).unwrap()
}

#[test]
fn connecting_freight_uses_booked_close_and_checks_equal_tick_order() {
    let calendar = Calendar::new(vec![], 0);
    let stops = calendar
        .expand(
            MONDAY,
            &[pattern(0, 10, 0, weekly(0, 9, 50))],
            AmbiguityRule::Refuse,
        )
        .unwrap();
    let stop = &stops[0];
    let boarding = Boarding {
        run: run(),
        stop: 0,
        block: block(),
    };
    let cutoff = Tick::new(590 * MIN);
    let board = |minute: i64, order| {
        check_connection(
            stop,
            boarding,
            car(),
            cutoff,
            CarReadiness::Transfer {
                arrival: Tick::new((540 + minute) * MIN),
                standard: DurationMs::new(15 * MIN as u64),
            },
            None,
            order,
        )
    };
    assert_eq!(
        board(40, None),
        Err(ConnectionFault::Missed {
            ready: Tick::new(595 * MIN),
            cutoff
        })
    );
    assert_eq!(board(30, None), Ok(Tick::new(585 * MIN)));
    assert_eq!(board(35, None), Err(ConnectionFault::UnprovenOrder));
    let event = |oseq| EventKey {
        t: cutoff,
        round: 0,
        phase: Phase::Exogenous,
        target: car(),
        origin: car(),
        oseq,
    };
    let mut witness = SameTickOrder {
        car: car(),
        boarding,
        ready_event: event(1),
        close_event: event(2),
    };
    assert_eq!(board(35, Some(witness)), Ok(cutoff));
    witness.close_event = event(0);
    assert_eq!(
        board(35, Some(witness)),
        Err(ConnectionFault::UnprovenOrder)
    );
    witness.close_event = event(2);
    witness.boarding.stop = 1;
    assert_eq!(
        board(35, Some(witness)),
        Err(ConnectionFault::UnprovenOrder)
    );
    assert_eq!(
        check_connection(
            stop,
            boarding,
            car(),
            stop.departure(),
            CarReadiness::ReadyAt(Tick::ZERO),
            None,
            None
        ),
        Err(ConnectionFault::SubstitutedCutoff { expected: cutoff })
    );
    let late = Tick::new(591 * MIN);
    assert_eq!(
        check_connection(
            stop,
            boarding,
            car(),
            cutoff,
            CarReadiness::ReadyAt(Tick::ZERO),
            Some(late),
            None
        ),
        Err(ConnectionFault::Missed {
            ready: late,
            cutoff
        })
    );
}
