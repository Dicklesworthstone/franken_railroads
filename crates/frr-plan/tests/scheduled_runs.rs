use frr_core::{
    Digest,
    key::BlockId,
    service::{PlanId, ServiceDate, ServiceDays, ServiceRun, ServiceSymbol, WeekTime},
    time::{
        CalendarFault, CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules,
        ScenarioEpoch, Tick, TickInterval, UtcMillis, ZoneRules, ZoneRulesId, ZoneTransition,
    },
};
use frr_plan::{check::connections::*, schema::PlanVersionRef};
use std::collections::BTreeMap;

const DAY: i64 = 86_400_000;
const HOUR: i64 = 3_600_000;
const MONDAY: i64 = 4;

struct Calendar {
    rules: PinnedZoneRules,
    calendar: OperatingCalendar,
    epoch: ScenarioEpoch,
}

impl Calendar {
    fn new(boundary: u8, transitions: Vec<ZoneTransition>) -> Self {
        let zone = ZoneRulesId::new("Fixture/Division").unwrap();
        let table = ZoneRules::new(
            zone.clone(),
            UtcMillis::new(-30 * DAY),
            UtcMillis::new(35 * DAY),
            0,
            transitions,
        )
        .unwrap();
        let rules =
            PinnedZoneRules::new(Digest::hash(b"synthetic weekly schedule"), vec![table]).unwrap();
        let calendar = OperatingCalendar::new(
            zone,
            rules.revision(),
            LocalTime::new(boundary, 0, 0, 0).unwrap(),
            LocalResolution::EarlierOccurrence,
        );
        let epoch = ScenarioEpoch::new(UtcMillis::new(MONDAY * DAY), calendar.digest());
        Self {
            rules,
            calendar,
            epoch,
        }
    }

    fn expand(
        &self,
        services: &[WeeklyService],
        start: i64,
        end: i64,
    ) -> Result<Vec<RunOccurrence>, ExpansionFault> {
        let pin = RunCalendar {
            service_date_origin: CivilDate::from_unix_day(MONDAY).unwrap(),
            epoch: self.epoch,
            rules: &self.rules,
            calendar: &self.calendar,
        };
        expand_runs(
            services,
            plan(),
            TickInterval {
                start: Tick::new(start),
                end: Tick::new(end),
            },
            &pin,
        )
    }
}

fn plan() -> PlanVersionRef {
    PlanVersionRef {
        plan: PlanId::new(25),
        version: 2,
        digest: Digest::hash(b"issued operating plan"),
    }
}

fn stop(day: i64, depart_hour: i64, cutoff: Option<(i64, i64)>) -> PickupStop {
    let label = |day, hour| WeekTime::new((day * DAY + hour * HOUR) as u32).unwrap();
    let block = BlockId::new_checked(7);
    PickupStop {
        departure: label(day, depart_hour),
        pickups: cutoff.iter().map(|_| block).collect(),
        cutoffs: cutoff
            .into_iter()
            .map(|(day, hour)| (block, label(day, hour)))
            .collect(),
    }
}

fn service(symbol: u32, days: u8, stops: Vec<PickupStop>) -> WeeklyService {
    WeeklyService {
        symbol: ServiceSymbol::new(symbol),
        section: 1,
        days: ServiceDays::new(days).unwrap(),
        stops,
        local_time_rule: AmbiguityRule::Refuse,
        contingencies: None,
    }
}

#[test]
fn repeated_runs_respect_operating_weekdays_and_half_open_boundaries() {
    let clock = Calendar::new(4, vec![]);
    // The signed service-date origin is Monday. Monday/Wednesday 02:00 means
    // Tuesday/Thursday civil time under this 04:00 operating boundary.
    let early = service(5, 0b101, vec![stop(0, 2, None)]);
    let range = (-6 * DAY + 2 * HOUR, 8 * DAY + 2 * HOUR);
    let runs = clock.expand(&[early], range.0, range.1).unwrap();
    let actual: Vec<_> = runs
        .iter()
        .map(|r| (r.run.date.get(), r.stops[0].departure().get()))
        .collect();
    assert_eq!(
        actual,
        [
            (-7, -6 * DAY + 2 * HOUR),
            (-5, -4 * DAY + 2 * HOUR),
            (0, DAY + 2 * HOUR),
            (2, 3 * DAY + 2 * HOUR),
        ]
    );
    assert!(
        runs.iter()
            .all(|r| r.issued_by == plan() && r.calendar == clock.calendar.digest())
    );
}

#[test]
fn planning_horizon_keeps_in_transit_runs_and_cutoffs_before_the_service_date() {
    let clock = Calendar::new(0, vec![]);
    let overnight = service(
        11,
        1 << 6,
        vec![stop(6, 23, Some((6, 22))), stop(0, 2, Some((0, 1)))],
    );
    let runs = clock.expand(&[overnight], 7 * DAY, 7 * DAY + 1).unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].run.date, ServiceDate::new(6));
    assert_eq!(
        runs[0].stops[1].cutoff(BlockId::new_checked(7)),
        Some(Tick::new(7 * DAY + HOUR))
    );

    let early_booking = service(12, 1 << 2, vec![stop(2, 8, Some((1, 17)))]);
    let open = DAY + 17 * HOUR;
    assert!(
        clock
            .expand(std::slice::from_ref(&early_booking), open - 1, open)
            .unwrap()
            .is_empty()
    );
    let available = clock.expand(&[early_booking], open, open + 1).unwrap();
    assert_eq!(available[0].run.date, ServiceDate::new(2));
    assert_eq!(
        available[0].stops[0].departure(),
        Tick::new(2 * DAY + 8 * HOUR)
    );
}

#[test]
fn occurrence_order_and_conflicting_run_identity_are_checked_across_sections() {
    let clock = Calendar::new(0, vec![]);
    let left = service(9, 1, vec![stop(0, 12, None)]);
    let mut right = left.clone();
    right.section = 2;
    let a = clock
        .expand(&[right.clone(), left.clone()], 0, DAY)
        .unwrap();
    let b = clock.expand(&[left.clone(), right], 0, DAY).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.iter().map(|r| r.run.section).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(
        clock.expand(&[left.clone(), left], 0, DAY),
        Err(ExpansionFault::DuplicateRun(a[0].run))
    );
}

#[test]
fn conditional_occurrence_carries_its_dated_release_and_fallback() {
    let clock = Calendar::new(0, vec![]);
    let mut unit = service(14, 1, vec![stop(0, 7, None)]);
    let fallback = ServiceRun {
        plan: plan().plan,
        version: 2,
        service: ServiceSymbol::new(15),
        date: ServiceDate::new(1),
        section: 1,
    };
    let conditional = Contingency {
        release: Digest::hash(b"synthetic carload threshold at day zero"),
        fallback: Some(fallback),
    };
    unit.contingencies = Some(BTreeMap::from([(ServiceDate::new(0), conditional)]));
    assert_eq!(
        clock.expand(&[unit.clone()], 0, DAY).unwrap()[0].contingent,
        Some(conditional)
    );
    let error = clock.expand(&[unit], 0, 8 * DAY).unwrap_err();
    assert!(
        matches!(error, ExpansionFault::MissingContingency(run) if run.date == ServiceDate::new(7))
    );
}

#[test]
fn fall_back_rule_controls_which_occurrence_intersects_a_narrow_horizon() {
    let sunday = 6 * DAY;
    let clock = Calendar::new(
        0,
        vec![ZoneTransition {
            at: UtcMillis::new(MONDAY * DAY + sunday + 2 * HOUR),
            seconds_east: -3600,
        }],
    );
    let mut repeated = service(3, 1 << 6, vec![stop(6, 1, None)]);
    let narrow = (sunday + 2 * HOUR, sunday + 2 * HOUR + 1);
    assert_eq!(
        clock.expand(&[repeated.clone()], narrow.0, narrow.1),
        Err(ExpansionFault::Calendar(CalendarFault::AmbiguousLocalTime))
    );
    repeated.local_time_rule = AmbiguityRule::EarlierInstant;
    assert!(
        clock
            .expand(&[repeated.clone()], narrow.0, narrow.1)
            .unwrap()
            .is_empty()
    );
    repeated.local_time_rule = AmbiguityRule::LaterInstant;
    let runs = clock.expand(&[repeated], narrow.0, narrow.1).unwrap();
    assert_eq!(runs[0].stops[0].departure(), Tick::new(narrow.0));
    assert_eq!(runs[0].local_time_rule, AmbiguityRule::LaterInstant);
}

#[test]
fn expanded_dates_require_an_ordered_horizon_and_covered_rules() {
    let clock = Calendar::new(0, vec![]);
    assert_eq!(clock.expand(&[], 1, 0), Err(ExpansionFault::InvalidHorizon));
    assert_eq!(clock.expand(&[], 0, 0).unwrap(), []);
    assert_eq!(
        clock.expand(&[], 0, 36 * DAY),
        Err(ExpansionFault::Calendar(CalendarFault::OutsideRuleRevision))
    );
}

#[test]
fn dated_extras_and_annulments_change_only_the_named_operating_run() {
    let clock = Calendar::new(0, vec![]);
    let pin = RunCalendar {
        service_date_origin: CivilDate::from_unix_day(MONDAY).unwrap(),
        epoch: clock.epoch,
        rules: &clock.rules,
        calendar: &clock.calendar,
    };
    let mut train = service(9, 1, vec![stop(0, 10, None)]);
    let run = |day| ServiceRun {
        plan: plan().plan,
        version: plan().version,
        service: train.symbol,
        date: ServiceDate::new(day),
        section: train.section,
    };
    let annul = DatedChange {
        run: run(0),
        change: CalendarChange::Annul,
    };
    let extra = DatedChange {
        run: run(1),
        change: CalendarChange::Extra,
    };
    let horizon = TickInterval::new(Tick::new(0), Tick::new(9 * DAY)).unwrap();
    let expand = |train: &WeeklyService, rows: &[DatedChange]| {
        expand_changed_runs(std::slice::from_ref(train), rows, plan(), horizon, &pin)
    };
    let runs = expand(&train, &[extra, annul]).unwrap();
    assert_eq!(
        runs.iter().map(|r| r.run.date.get()).collect::<Vec<_>>(),
        [1, 7]
    );
    assert_eq!(runs[0].stops[0].departure().get(), DAY + 10 * HOUR);
    assert_eq!(
        expand(&train, &[extra, extra]),
        Err(ExpansionFault::DuplicateChange(extra.run))
    );
    assert_eq!(
        expand(
            &train,
            &[DatedChange {
                change: CalendarChange::Extra,
                ..annul
            }]
        ),
        Err(ExpansionFault::UnchangedServiceDay(annul.run))
    );
    train.days = ServiceDays::new(0).unwrap();
    assert_eq!(expand(&train, &[extra]).unwrap().len(), 1);
    train.contingencies = Some(BTreeMap::new());
    assert_eq!(
        expand(&train, &[extra]),
        Err(ExpansionFault::MissingContingency(extra.run))
    );
}

#[test]
fn authored_pickups_reach_the_dated_witness_on_the_operating_weekday() {
    use frr_plan::schema::{self, NodeRef, ServiceKind, StopPlan, StopWork, TrainService, YardId};

    let clock = Calendar::new(4, vec![]);
    let pickup = stop(0, 2, Some((0, 1)));
    let block = pickup.pickups[0];
    let mut train = TrainService {
        symbol: ServiceSymbol::new(12),
        kind: ServiceKind::Scheduled,
        days: 5,
        route: vec![],
        stops: vec![
            StopPlan::new(
                NodeRef::Yard(YardId::new_checked(3)),
                None,
                pickup.departure,
                vec![StopWork::Inspect, StopWork::PickUp(block)],
                pickup.cutoffs,
            )
            .unwrap(),
        ],
        max_length_mm: 850000,
        max_gross_kg: 8000000,
        min_hp_per_ton_milli: 750,
        blocks: vec![],
        crew_districts: vec![],
    };
    let expand =
        |train: &TrainService| WeeklyService::from_schema(train, 2, AmbiguityRule::Refuse, None);
    let runs = clock
        .expand(&[expand(&train).unwrap()], 0, 4 * DAY)
        .unwrap();
    assert_eq!(runs.len(), 2);
    for (occurrence, day) in runs.iter().zip([0_u8, 2]) {
        let witness = schema::RunOccurrence::from(occurrence);
        assert_eq!(witness.run.service, train.symbol);
        assert_eq!(witness.run.date.get(), i32::from(day));
        assert_eq!(witness.run.section, 2);
        assert_eq!(witness.calendar, clock.calendar.digest());
        assert_eq!(witness.local_time_rule, AmbiguityRule::Refuse);
        assert_eq!(occurrence.stops[0].run_day(), schema::DayIndex(day));
        assert_eq!(
            witness.boarding_cutoffs,
            [(0, block, Tick::new((i64::from(day) + 1) * DAY + HOUR))]
        );
    }
    train.days = 128;
    assert!(matches!(
        expand(&train),
        Err(ExpansionFault::InvalidServiceDays)
    ));
    train.days = 1;
    train.stops[0].boarding_cutoffs.clear();
    assert_eq!(
        clock.expand(&[expand(&train).unwrap()], 0, 4 * DAY),
        Err(ExpansionFault::MissingCutoff { stop: 0, block })
    );
    eprintln!("Monday and Wednesday pickups retain operating weekday through civil midnight");
}
