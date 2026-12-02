use frr_core::{
    ContentHash,
    key::{BlockId, EntityKey, EntityKindRegistry},
    service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol, WeekTime},
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        Tick, UtcMillis, ZoneRules, ZoneRulesId,
    },
};
use frr_kernel::{
    Phase,
    boarding::{
        BoardingDisposition, BoardingError, BoardingInput, BoardingReplay, BoardingRow,
        ReadinessOrder, ScheduledReadiness,
    },
};
use frr_plan::check::connections::{AmbiguityRule, DatedStop, PickupStop, expand_pickups};

const MINUTE: i64 = 60_000;
const CUTOFF: i64 = 590 * MINUTE;

fn car(serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(3).unwrap(), serial).unwrap()
}

fn dated(service: u32, date: i32) -> (ScenarioEpoch, Vec<DatedStop>) {
    dated_with_secondary_cutoff(service, date, 0)
}

fn dated_with_secondary_cutoff(
    service: u32,
    date: i32,
    secondary_ms: u32,
) -> (ScenarioEpoch, Vec<DatedStop>) {
    let zone = ZoneRulesId::new("Fixture/Boarding").unwrap();
    let rules = PinnedZoneRules::new(
        ContentHash::hash(b"synthetic fixed boarding clock"),
        vec![
            ZoneRules::new(
                zone.clone(),
                UtcMillis::new(-864_000_000),
                UtcMillis::new(864_000_000 * 3),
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
        service: ServiceSymbol::new(service),
        date: ServiceDate::new(date),
        section: 0,
    };
    let blocks = [BlockId::new_checked(1), BlockId::new_checked(2)];
    let stops: Vec<_> = [600, 720]
        .into_iter()
        .map(|minutes| PickupStop {
            departure: WeekTime::new(minutes * 60_000).unwrap(),
            pickups: blocks.to_vec(),
            cutoffs: blocks
                .iter()
                .map(|&block| {
                    (
                        block,
                        WeekTime::new(
                            (minutes - 10) * 60_000
                                + if block == blocks[1] { secondary_ms } else { 0 },
                        )
                        .unwrap(),
                    )
                })
                .collect(),
        })
        .collect();
    let stops = expand_pickups(
        run,
        &stops,
        CivilDate::from_unix_day(4).unwrap(),
        epoch,
        &rules,
        &calendar,
        AmbiguityRule::Refuse,
    )
    .unwrap();
    (epoch, stops)
}

fn fixture() -> BoardingInput {
    let (epoch, stops) = dated(1, 0);
    let row = BoardingRow {
        stop: stops[0].clone(),
        block: BlockId::new_checked(1),
        cars: (1..=4).map(car).collect(),
        superseded_at: None,
    };
    let readiness = [
        (1, CUTOFF - 1, ReadinessOrder::BeforeClose),
        (2, CUTOFF, ReadinessOrder::BeforeClose),
        (3, CUTOFF, ReadinessOrder::AfterClose),
        (4, CUTOFF + 1, ReadinessOrder::BeforeClose),
    ]
    .into_iter()
    .map(|(id, at, order)| ScheduledReadiness {
        boarding: row.boarding(),
        car: car(id),
        at: Tick::new(at),
        order,
    })
    .collect();
    BoardingInput {
        input: ContentHash::hash(b"boarding execution fixture"),
        epoch,
        rows: vec![row],
        readiness,
    }
}

#[test]
fn readiness_must_commit_before_close_even_at_the_same_tick() {
    let mut replay = BoardingReplay::new(fixture()).unwrap();
    let report = replay.run(100).unwrap();
    assert_eq!((report.boarded, report.missed, report.closed), (2, 2, 1));
    assert_eq!(report.events, 5);
    let outcomes = replay.outcomes();
    assert_eq!(outcomes[0].disposition, BoardingDisposition::Boarded);
    assert_eq!(outcomes[1].disposition, BoardingDisposition::Boarded);
    assert_eq!(outcomes[2].disposition, BoardingDisposition::Missed);
    assert_eq!(outcomes[3].disposition, BoardingDisposition::Missed);
    let close = replay.closures()[0].event;
    let before = outcomes[1].ready_event.unwrap();
    let after = replay.ready_event(outcomes[2].boarding, car(3)).unwrap();
    assert_eq!((before.t, after.t), (close.t, close.t));
    assert_eq!(
        (before.phase, close.phase, after.phase),
        (Phase::Yard, Phase::Yard, Phase::Yard)
    );
    assert!(
        before < close && close < after,
        "actual committed keys decide same-tick eligibility"
    );
    assert_eq!(
        outcomes[2].ready_event, None,
        "later readiness must not repair the missed attempt"
    );
    eprintln!("two early completions board; same-tick-later and late completions remain misses");
}

#[test]
fn boarding_fixture_0940_0950_1000_uses_cutoff_not_departure() {
    let mut input = fixture();
    input.rows[0].cars = vec![car(1)];
    input.readiness.truncate(1);
    // 09:40 arrival plus the scenario's 15-minute transfer standard.
    input.readiness[0].at = Tick::new((580 + 15) * MINUTE);
    let mut replay = BoardingReplay::new(input).unwrap();
    let at_close = replay.run_until(Tick::new(CUTOFF), 100).unwrap();
    assert_eq!((at_close.missed, at_close.pending), (1, 1));
    assert_eq!(replay.closures()[0].event.t, Tick::new(CUTOFF));
    assert!(replay.readiness().is_empty());
    let original = replay.outcomes()[0];
    replay.run(100).unwrap();
    assert_eq!(replay.outcomes(), &[original]);
    assert_eq!(replay.readiness()[0].event.t, Tick::new(595 * MINUTE));
    assert_eq!(
        replay.report().boarded,
        0,
        "09:55 readiness cannot use the 10:00 departure as cutoff"
    );
}

#[test]
fn boarding_closed_once_per_run_stop_block_in_strict_event_order() {
    let (epoch, stops) = dated(1, 0);
    let rows = stops
        .iter()
        .flat_map(|stop| {
            [1, 2].map(|block| BoardingRow {
                stop: stop.clone(),
                block: BlockId::new_checked(block),
                cars: vec![car(1)],
                superseded_at: None,
            })
        })
        .collect();
    let mut replay = BoardingReplay::new(BoardingInput {
        input: ContentHash::hash(b"two stops two blocks"),
        epoch,
        rows,
        readiness: vec![],
    })
    .unwrap();
    let mut keys = Vec::new();
    while let Some(key) = replay.step().unwrap() {
        keys.push(key);
    }
    assert_eq!(keys.len(), 4);
    assert!(keys.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(replay.closures().len(), 4);
    assert_eq!(replay.report().missed, 4);
    let frozen = replay.checkpoint();
    replay.run(10).unwrap();
    assert_eq!(
        replay.checkpoint(),
        frozen,
        "exhausted replay cannot close twice"
    );
}

#[test]
fn superseded_close_commits_without_boarding_or_miss() {
    let mut input = fixture();
    input.rows[0].superseded_at = Some(Tick::new(CUTOFF));
    let mut replay = BoardingReplay::new(input).unwrap();
    let report = replay.run(100).unwrap();
    assert_eq!(
        (
            report.closed,
            report.boarded,
            report.missed,
            report.superseded
        ),
        (1, 0, 0, 4)
    );
    assert!(replay.closures()[0].superseded);
    assert!(
        replay
            .outcomes()
            .iter()
            .all(|row| row.disposition == BoardingDisposition::Superseded)
    );
}

#[test]
fn cancellation_after_close_cannot_erase_original_outcome() {
    let mut input = fixture();
    input.rows[0].superseded_at = Some(Tick::new(CUTOFF + 2));
    let mut replay = BoardingReplay::new(input).unwrap();
    let at_close = replay.run_until(Tick::new(CUTOFF), 100).unwrap();
    let outcomes = replay.outcomes().to_vec();
    let final_report = replay.run(100).unwrap();
    assert_eq!(
        (at_close.boarded, at_close.missed),
        (final_report.boarded, final_report.missed)
    );
    assert_eq!(replay.outcomes(), outcomes);
    assert_eq!(final_report.superseded, 0);
}

#[test]
fn later_occurrence_does_not_repair_original_miss() {
    let mut input = fixture();
    input.rows[0].cars = vec![car(1)];
    input.readiness.clear();
    let (_, later_stops) = dated(1, 1);
    let later = BoardingRow {
        stop: later_stops[0].clone(),
        block: BlockId::new_checked(1),
        cars: vec![car(1)],
        superseded_at: None,
    };
    input.readiness.push(ScheduledReadiness {
        boarding: later.boarding(),
        car: car(1),
        at: Tick::new(CUTOFF + 1),
        order: ReadinessOrder::BeforeClose,
    });
    input.rows.push(later);
    let mut replay = BoardingReplay::new(input).unwrap();
    replay.run(100).unwrap();
    assert_eq!(replay.outcomes().len(), 2);
    assert_eq!(
        replay.outcomes()[0].disposition,
        BoardingDisposition::Missed
    );
    assert_eq!(
        replay.outcomes()[1].disposition,
        BoardingDisposition::Boarded
    );
    assert_ne!(
        replay.outcomes()[0].boarding.run.date,
        replay.outcomes()[1].boarding.run.date
    );
}

#[test]
fn every_checkpoint_preserves_cutoff_order_and_exact_outcomes() {
    let input = fixture();
    let mut complete = BoardingReplay::new(input.clone()).unwrap();
    complete.run(100).unwrap();
    let expected = complete.checkpoint();
    let mut prefix = BoardingReplay::new(input.clone()).unwrap();
    for events in 0..=5 {
        let checkpoint = prefix.checkpoint();
        let mut restored =
            BoardingReplay::restore(input.clone(), checkpoint.bytes(), checkpoint.digest())
                .unwrap();
        assert_eq!(restored.report().events, events);
        assert_eq!(restored.outcomes(), prefix.outcomes());
        assert_eq!(restored.readiness(), prefix.readiness());
        restored.run(100).unwrap();
        assert_eq!(
            restored.checkpoint(),
            expected,
            "pause after event {events} changed replay"
        );
        assert_eq!(restored.outcomes(), complete.outcomes());
        prefix.step().unwrap();
    }
}

#[test]
fn reordering_input_rows_cars_and_readiness_preserves_identity() {
    let mut input = fixture();
    let (_, stops) = dated(2, 0);
    input.rows.push(BoardingRow {
        stop: stops[1].clone(),
        block: BlockId::new_checked(2),
        cars: vec![car(8), car(7)],
        superseded_at: None,
    });
    let mut permuted = input.clone();
    permuted.rows.reverse();
    permuted.readiness.reverse();
    for row in &mut permuted.rows {
        row.cars.reverse();
    }
    let mut first = BoardingReplay::new(input).unwrap();
    let mut second = BoardingReplay::new(permuted).unwrap();
    assert_eq!(first.input_digest(), second.input_digest());
    first.run(100).unwrap();
    second.run(100).unwrap();
    assert_eq!(first.checkpoint(), second.checkpoint());
}

#[test]
fn restore_refuses_rehashed_semantic_tampering_and_changed_input() {
    let input = fixture();
    let mut replay = BoardingReplay::new(input.clone()).unwrap();
    replay.run(3).unwrap();
    let checkpoint = replay.checkpoint();
    for tag in [
        b"frr-kernel/boarding-state/v1\0".as_slice(),
        b"frr-kernel/boarding-observation/v1\0".as_slice(),
    ] {
        let mut bytes = checkpoint.bytes().to_vec();
        let offset = bytes
            .windows(tag.len())
            .position(|part| part == tag)
            .unwrap()
            + tag.len();
        bytes[offset] ^= 1;
        let digest = ContentHash::hash(&bytes);
        assert!(
            BoardingReplay::restore(input.clone(), &bytes, digest).is_err(),
            "rehashed mutation after {tag:?} was accepted"
        );
    }
    let mut changed = input.clone();
    changed.readiness[0].at = Tick::new(CUTOFF - 2);
    assert!(BoardingReplay::restore(changed, checkpoint.bytes(), checkpoint.digest()).is_err());
    let mut changed = input;
    changed.input = ContentHash::hash(b"different planning cut");
    assert!(BoardingReplay::restore(changed, checkpoint.bytes(), checkpoint.digest()).is_err());
}

#[test]
fn admission_rejects_duplicate_close_car_readiness_and_wrong_source() {
    let input = fixture();
    let mut invalid = input.clone();
    invalid.rows.push(invalid.rows[0].clone());
    assert!(matches!(
        BoardingReplay::new(invalid),
        Err(BoardingError::DuplicateBoarding(_))
    ));
    let mut invalid = input.clone();
    invalid.rows[0].cars.push(car(1));
    assert!(matches!(
        BoardingReplay::new(invalid),
        Err(BoardingError::DuplicateCar { .. })
    ));
    let mut invalid = input.clone();
    invalid.readiness.push(invalid.readiness[0]);
    assert!(matches!(
        BoardingReplay::new(invalid),
        Err(BoardingError::DuplicateReadiness { .. })
    ));
    let mut invalid = input.clone();
    invalid.readiness[0].boarding.stop = 10;
    assert!(matches!(
        BoardingReplay::new(invalid),
        Err(BoardingError::UnknownReadiness { .. })
    ));
    let mut invalid = input.clone();
    invalid.rows[0].block = BlockId::new_checked(30);
    assert!(matches!(
        BoardingReplay::new(invalid),
        Err(BoardingError::MissingCutoff(_))
    ));
    let mut invalid = input;
    let registry = EntityKindRegistry::built_in().unwrap();
    invalid.rows[0].cars[0] = EntityKey::new_checked(registry.kind(2).unwrap(), 1).unwrap();
    assert!(matches!(
        BoardingReplay::new(invalid),
        Err(BoardingError::WrongCarKind(_))
    ));
}

#[test]
fn all_blocks_of_a_run_must_agree_on_cancellation() {
    let mut input = fixture();
    let mut second = input.rows[0].clone();
    second.block = BlockId::new_checked(2);
    second.superseded_at = Some(Tick::new(CUTOFF));
    input.rows.push(second);
    assert!(matches!(
        BoardingReplay::new(input),
        Err(BoardingError::ConflictingSupersession(_))
    ));
}

#[test]
fn tick_and_event_limits_pause_without_fabricated_time() {
    let mut replay = BoardingReplay::new(fixture()).unwrap();
    let initial = replay.checkpoint();
    assert_eq!(
        replay.run_until(Tick::new(CUTOFF - 2), 100).unwrap().events,
        0
    );
    assert_eq!(replay.checkpoint(), initial);
    assert_eq!(replay.run(0).unwrap().events, 0);
    let paused = replay.run_until(Tick::new(CUTOFF), 2).unwrap();
    assert_eq!((paused.events, paused.closed), (2, 0));
    assert_eq!(paused.frontier.unwrap().t, Tick::new(CUTOFF));
    replay.run_until(Tick::new(CUTOFF), 100).unwrap();
    assert_eq!(replay.report().closed, 1);
    assert_eq!(replay.report().pending, 1);
}

#[test]
fn checkpoint_binds_unselected_cutoffs_in_the_dated_stop() {
    let input = fixture();
    let mut replay = BoardingReplay::new(input.clone()).unwrap();
    replay.run(3).unwrap();
    let checkpoint = replay.checkpoint();
    let mut changed = input;
    changed.rows[0].stop = dated_with_secondary_cutoff(1, 0, 1).1[0].clone();
    assert_ne!(
        BoardingReplay::new(changed.clone()).unwrap().input_digest(),
        replay.input_digest()
    );
    assert!(
        BoardingReplay::restore(changed, checkpoint.bytes(), checkpoint.digest()).is_err(),
        "altering another block's cutoff changed a bound source row"
    );
}
