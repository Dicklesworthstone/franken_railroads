//! Immutable terminal reservations extend from actual arrivals without rewriting readiness.

use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId, YardId},
    quantity::{DurationMs, Kg, Mm},
    time::{ScenarioEpoch, Tick, UtcMillis},
};
use frr_kernel::{
    entity::{Car, Consist, EntityRoster},
    movement::{MovementReplay, MovementScript, RunStep, TrackResource, TrainRun},
    snapshot::Checkpoint,
    terminal::{
        TerminalCalendar, TerminalCompletion, TerminalError, TerminalJob, TerminalReplay,
        TerminalSpec,
    },
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
}

fn anchor(yard: u32) -> AnchorId {
    AnchorId::new(10_000 + u128::from(yard))
}

fn spec(yard: u32, servers: u16) -> TerminalSpec {
    TerminalSpec {
        yard: YardId::new(yard),
        anchor: anchor(yard),
        servers,
    }
}

fn job(serial: u64, yard: u32, duration: u64) -> TerminalJob {
    TerminalJob {
        car: key(3, serial),
        train: key(2, serial),
        yard: YardId::new(yard),
        duration: DurationMs::new(duration),
    }
}

/// Every row is a real one-car train on its own track, ending at the named yard.
/// Shared terminal endpoints use the movement model's declared off-network staging.
fn script(arrivals: &[(u64, u32, i64)]) -> MovementScript {
    let mut resources = Vec::new();
    let mut runs = Vec::new();
    let mut cars = Vec::new();
    let mut consists = Vec::new();
    for &(serial, yard, at) in arrivals {
        let from = AnchorId::new(100 + u128::from(serial));
        let to = anchor(yard);
        let birth = LinkBirthKey::generated(
            SnapshotId(Sha256([73; 32])),
            from,
            to,
            serial,
            Mm::ZERO,
            Mm::new(10_000),
        )
        .unwrap();
        let link = LinkIdRegistry::default().mint(&birth).unwrap();
        let link = LinkVersionRef {
            link,
            geometry_version: GeometryVersionId::new(ContentHash::hash(&serial.to_be_bytes())),
        };
        let unit = UnitId::new_checked(u32::try_from(serial).unwrap());
        resources.push(TrackResource {
            unit,
            span: SpanRef::linear(link, Mm::ZERO, Mm::new(10_000), TrackSlot::Main(1)).unwrap(),
            from,
            to,
        });
        runs.push(TrainRun {
            train: key(2, serial),
            railroad: RailroadId::new_checked(1),
            steps: vec![RunStep {
                unit,
                from,
                to,
                enter: Tick::new(at - 20),
                exit: Tick::new(at - 5),
                clear: Tick::new(at),
            }],
        });
        cars.push(Car {
            key: key(3, serial),
            tare: Kg::new(100),
            load: Kg::new(200),
            length: Mm::new(1_000),
        });
        consists.push(Consist {
            train: key(2, serial),
            cars: vec![key(3, serial)],
        });
    }
    MovementScript {
        input: ContentHash::hash(b"immutable terminal calendar physical fixture"),
        epoch: ScenarioEpoch::new(UtcMillis::new(0), ContentHash::hash(b"fixed UTC")),
        resources,
        roster: EntityRoster::new(cars, consists, []).unwrap(),
        runs,
    }
}

fn physical(input: &MovementScript, until: i64) -> MovementReplay {
    let mut replay = MovementReplay::new(input.clone()).unwrap();
    replay.run_until(Tick::new(until), 1_000).unwrap();
    replay
}

fn completed(source: &MovementReplay, calendar: &TerminalCalendar) -> TerminalReplay {
    let mut replay = TerminalReplay::with_calendar(source, calendar.clone()).unwrap();
    assert_eq!(replay.run(1_000).unwrap().pending, 0);
    replay
}

fn visit(replay: &TerminalReplay, serial: u64) -> &TerminalCompletion {
    replay.completion(key(3, serial), key(2, serial)).unwrap()
}

fn preserve_visits(before: &TerminalReplay, after: &TerminalReplay) {
    for old in before.starts() {
        assert!(
            after.starts().contains(old),
            "extension rewrote committed start {old:?}"
        );
    }
    for old in before.completions() {
        assert_eq!(
            after.completion(old.arrival.car, old.arrival.train),
            Some(old),
            "extension rewrote a completion already usable by boarding or dispatch"
        );
    }
}

/// Read the already-public canonical checkpoint's terminal observation blobs.
/// Their surrounding source binding and trace may change on a fresh compilation.
fn work_observations(checkpoint: &Checkpoint) -> Vec<Vec<u8>> {
    let tag = b"frr-kernel/terminal-work/v1\0";
    checkpoint
        .bytes()
        .windows(tag.len())
        .enumerate()
        .filter(|(_, bytes)| *bytes == tag)
        .map(|(at, _)| {
            let size = u64::from_be_bytes(
                checkpoint.bytes()[at - 8..at]
                    .try_into()
                    .expect("checkpoint blob length"),
            );
            let size = usize::try_from(size).unwrap();
            checkpoint.bytes()[at..at + size].to_vec()
        })
        .collect()
}

#[test]
fn later_arrivals_wait_for_frozen_work_and_finish_before_equal_tick_starts() {
    let input = script(&[(1, 1, 100), (2, 1, 120), (3, 1, 135)]);
    let prefix = physical(&input, 100);
    assert_eq!(prefix.arrivals().count(), 1);
    let calendar = TerminalCalendar::new(&prefix, vec![spec(1, 1)], vec![job(1, 1, 50)]).unwrap();
    let old = completed(&prefix, &calendar);
    let old_checkpoint = old.checkpoint();
    let full = physical(&input, 1_000);
    assert_eq!(full.arrivals().count(), 3);
    let extended = calendar
        .extend(&full, vec![job(3, 1, 20), job(2, 1, 10)])
        .unwrap();
    let mut replay = TerminalReplay::with_calendar(&full, extended).unwrap();
    let before_release = replay.run_until(Tick::new(149), 1_000).unwrap();
    assert_eq!(
        (
            before_release.events,
            before_release.busy,
            before_release.completed
        ),
        (1, 1, 0),
        "later arrivals cannot use a server reserved until tick 150"
    );
    replay.run_until(Tick::new(150), 1_000).unwrap();
    assert_eq!(visit(&replay, 1), visit(&old, 1));
    let second_start = replay
        .starts()
        .iter()
        .find(|row| row.arrival.car == key(3, 2))
        .unwrap();
    assert_eq!(second_start.event.t, Tick::new(150));
    assert!(
        visit(&replay, 1).completed < second_start.event,
        "the actual finish must release the server before the equal-tick next start"
    );
    replay.run(1_000).unwrap();
    assert_eq!(
        replay
            .completions()
            .iter()
            .map(|row| (
                row.arrival.car.serial(),
                row.started.t.get(),
                row.ready_at().get(),
                row.queued_ms
            ))
            .collect::<Vec<_>>(),
        vec![(1, 100, 150, 0), (2, 150, 160, 30), (3, 160, 180, 25)]
    );
    preserve_visits(&old, &replay);
    assert_eq!(
        completed(&prefix, &calendar).checkpoint(),
        old_checkpoint,
        "extending must leave the original reservation calendar executable unchanged"
    );
    eprintln!(
        "successive physical arrivals share one server; old readiness and equal-tick release order survive"
    );
}

#[test]
fn an_idle_second_server_accepts_later_work_before_an_old_long_job_finishes() {
    let input = script(&[(1, 1, 100), (2, 1, 101), (3, 1, 120), (4, 1, 125)]);
    let prefix = physical(&input, 101);
    let calendar = TerminalCalendar::new(
        &prefix,
        vec![spec(1, 2)],
        vec![job(2, 1, 10), job(1, 1, 100)],
    )
    .unwrap();
    let old = completed(&prefix, &calendar);
    assert_eq!(visit(&old, 1).ready_at(), Tick::new(200));
    assert_eq!(visit(&old, 2).ready_at(), Tick::new(111));
    let full = physical(&input, 1_000);
    let extended = calendar
        .extend(&full, vec![job(4, 1, 5), job(3, 1, 5)])
        .unwrap();
    let mut replay = TerminalReplay::with_calendar(&full, extended).unwrap();
    let overlap = replay.run_until(Tick::new(120), 1_000).unwrap();
    assert_eq!(
        (overlap.started, overlap.completed, overlap.busy),
        (3, 1, 2)
    );
    assert!(replay.completion(key(3, 1), key(2, 1)).is_none());
    let third_start = replay
        .starts()
        .iter()
        .find(|row| row.arrival.car == key(3, 3))
        .unwrap();
    assert_eq!((third_start.server, third_start.event.t.get()), (1, 120));
    replay.run(1_000).unwrap();
    assert_eq!(
        (visit(&replay, 3).queued_ms, visit(&replay, 4).queued_ms),
        (0, 0),
        "a drained previous replay must not postpone an available second server"
    );
    assert_eq!(visit(&replay, 3).ready_at(), Tick::new(125));
    assert_eq!(visit(&replay, 4).started.t, Tick::new(125));
    assert!(visit(&replay, 3).completed < visit(&replay, 4).started);
    preserve_visits(&old, &replay);
    eprintln!("new work at 120 runs beside the old 200 finish without renumbering old EventKeys");
}

#[test]
fn adding_an_earlier_lower_yard_keeps_old_payloads_and_event_identities() {
    let input = script(&[(9, 9, 100), (1, 1, 80)]);
    let full = physical(&input, 1_000);
    let calendar =
        TerminalCalendar::new(&full, vec![spec(9, 1), spec(1, 1)], vec![job(9, 9, 40)]).unwrap();
    let old = completed(&full, &calendar);
    let old_observations = work_observations(&old.checkpoint());
    assert_eq!(old_observations.len(), 2);
    let extended = calendar.extend(&full, vec![job(1, 1, 5)]).unwrap();
    let replay = completed(&full, &extended);
    assert_eq!(visit(&replay, 1).started.t, Tick::new(80));
    assert_eq!(visit(&replay, 1).ready_at(), Tick::new(85));
    preserve_visits(&old, &replay);
    let observations = work_observations(&replay.checkpoint());
    assert_eq!(observations.len(), 4);
    for previous in &old_observations {
        assert!(
            observations.contains(previous),
            "inserting a lower-numbered yard must not renumber a frozen work payload"
        );
    }
    assert_eq!(
        completed(&full, &calendar).checkpoint(),
        old.checkpoint(),
        "the old calendar remains unchanged after a separate pool is admitted"
    );
    eprintln!(
        "independent lower-yard work can precede the old frontier while prior observation bytes stay fixed"
    );
}

#[test]
fn retroactive_duplicate_and_invalid_extensions_leave_the_calendar_unchanged() {
    let input = script(&[(1, 1, 100), (2, 1, 120), (3, 1, 140)]);
    let full = physical(&input, 1_000);
    let calendar =
        TerminalCalendar::new(&full, vec![spec(1, 1), spec(2, 1)], vec![job(2, 1, 20)]).unwrap();
    let original = completed(&full, &calendar).checkpoint();
    assert!(
        matches!(
            calendar.extend(&full, vec![job(1, 1, 1)]),
            Err(TerminalError::RetroactiveJob { car, train, yard })
                if car == key(3, 1) && train == key(2, 1) && yard == YardId::new(1)
        ),
        "an earlier physical arrival cannot be appended behind a later frozen FIFO job"
    );
    assert!(matches!(
        calendar.extend(&full, vec![job(2, 1, 999)]),
        Err(TerminalError::DuplicateJob { .. })
    ));
    assert!(matches!(
        calendar.extend(&full, vec![job(3, 1, 5), job(3, 1, 5)]),
        Err(TerminalError::DuplicateJob { .. })
    ));
    assert!(matches!(
        calendar.extend(&full, vec![job(3, 2, 5)]),
        Err(TerminalError::WrongTerminal { .. })
    ));
    assert!(matches!(
        calendar.extend(&full, vec![job(3, 1, 0)]),
        Err(TerminalError::ZeroWork { .. })
    ));
    assert!(
        calendar.extend(&full, vec![job(3, 1, u64::MAX)]).is_err(),
        "an unrepresentable new finish cannot disturb existing reservations"
    );
    assert_eq!(completed(&full, &calendar).checkpoint(), original);
    let valid = calendar.extend(&full, vec![job(3, 1, 5)]).unwrap();
    assert_eq!(
        visit(&completed(&full, &valid), 3).ready_at(),
        Tick::new(145)
    );
    eprintln!(
        "retroactive FIFO, repeated visits, wrong terminal, zero work and overflow preserve the old calendar"
    );
}

#[test]
fn shared_arrival_events_use_car_identity_at_the_frozen_fifo_boundary() {
    let mut input = script(&[(1, 1, 100)]);
    input.roster = EntityRoster::new(
        (1..=3).map(|serial| Car {
            key: key(3, serial),
            tare: Kg::new(100),
            load: Kg::new(200),
            length: Mm::new(1_000),
        }),
        [Consist {
            train: key(2, 1),
            cars: vec![key(3, 3), key(3, 2), key(3, 1)],
        }],
        [],
    )
    .unwrap();
    let source = physical(&input, 1_000);
    let arrivals = source.arrivals().collect::<Vec<_>>();
    assert_eq!(arrivals.len(), 3);
    assert!(
        arrivals
            .iter()
            .all(|arrival| arrival.committed_by == arrivals[0].committed_by)
    );
    let shared_job = |serial| TerminalJob {
        train: key(2, 1),
        ..job(serial, 1, 10)
    };
    let calendar = TerminalCalendar::new(&source, vec![spec(1, 1)], vec![shared_job(1)]).unwrap();
    let extended = calendar
        .extend(&source, vec![shared_job(3), shared_job(2)])
        .unwrap();
    let replay = completed(&source, &extended);
    assert_eq!(
        replay
            .starts()
            .iter()
            .map(|row| (row.arrival.car.serial(), row.event.t.get()))
            .collect::<Vec<_>>(),
        vec![(1, 100), (2, 110), (3, 120)],
        "equal physical arrival events admit later car IDs in canonical FIFO order"
    );
    let later_car = TerminalCalendar::new(&source, vec![spec(1, 1)], vec![shared_job(2)]).unwrap();
    assert!(
        matches!(
            later_car.extend(&source, vec![shared_job(1)]),
            Err(TerminalError::RetroactiveJob { car, .. }) if car == key(3, 1)
        ),
        "an earlier car in the same arrival event cannot follow a frozen later car"
    );
    eprintln!("canonical car ties admit equal-arrival suffixes and reject retroactive prefixes");
}

#[test]
fn source_prefixes_must_retain_every_old_arrival_in_the_same_epoch() {
    let input = script(&[(1, 1, 100), (2, 1, 120)]);
    let prefix = physical(&input, 100);
    let calendar = TerminalCalendar::new(&prefix, vec![spec(1, 1)], vec![job(1, 1, 10)]).unwrap();
    let original = completed(&prefix, &calendar).checkpoint();
    assert!(matches!(
        calendar.extend(&prefix, vec![job(2, 1, 10)]),
        Err(TerminalError::MissingArrival { .. })
    ));
    let missing = physical(&input, 99);
    assert!(calendar.extend(&missing, Vec::new()).is_err());
    assert!(TerminalReplay::with_calendar(&missing, calendar.clone()).is_err());
    let changed = physical(&script(&[(1, 1, 101), (2, 1, 120)]), 1_000);
    assert!(matches!(
        calendar.extend(&changed, vec![job(2, 1, 10)]),
        Err(TerminalError::ArrivalChanged { car, train })
            if car == key(3, 1) && train == key(2, 1)
    ));
    assert!(TerminalReplay::with_calendar(&changed, calendar.clone()).is_err());
    let mut other_epoch = input.clone();
    other_epoch.epoch =
        ScenarioEpoch::new(UtcMillis::new(86_400_000), input.epoch.calendar_rules());
    let other_epoch = physical(&other_epoch, 1_000);
    assert!(matches!(
        calendar.extend(&other_epoch, vec![job(2, 1, 10)]),
        Err(TerminalError::EpochMismatch)
    ));
    assert!(TerminalReplay::with_calendar(&other_epoch, calendar.clone()).is_err());
    assert_eq!(completed(&prefix, &calendar).checkpoint(), original);
    eprintln!(
        "unfinished arrivals, changed old arrival keys and another epoch cannot supply reserved readiness"
    );
}

#[test]
fn every_extended_calendar_prefix_restores_exactly_and_batches_are_canonical() {
    let input = script(&[(1, 1, 100), (2, 1, 101), (3, 1, 120), (4, 1, 125)]);
    let prefix = physical(&input, 101);
    let calendar = TerminalCalendar::new(
        &prefix,
        vec![spec(1, 2)],
        vec![job(1, 1, 100), job(2, 1, 10)],
    )
    .unwrap();
    let source = physical(&input, 1_000);
    let extended = calendar
        .extend(&source, vec![job(3, 1, 5), job(4, 1, 5)])
        .unwrap();
    let reversed = calendar
        .extend(&source, vec![job(4, 1, 5), job(3, 1, 5)])
        .unwrap();
    let full = completed(&source, &extended);
    assert_eq!(
        completed(&source, &reversed).checkpoint(),
        full.checkpoint(),
        "authored row order cannot choose reservations or event sequences"
    );
    let mut running = TerminalReplay::with_calendar(&source, extended.clone()).unwrap();
    for events in 0..=8 {
        let checkpoint = running.checkpoint();
        let mut restored = TerminalReplay::restore_with_calendar(
            &source,
            extended.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(restored.report().events, events);
        assert_eq!(restored.report(), running.report());
        assert_eq!(restored.starts(), running.starts());
        assert_eq!(restored.completions(), running.completions());
        assert_eq!(restored.checkpoint(), checkpoint);
        restored.run(1_000).unwrap();
        assert_eq!(restored.completions(), full.completions());
        assert_eq!(restored.checkpoint(), full.checkpoint());
        running.step().unwrap();
    }
    let changed = calendar
        .extend(&source, vec![job(3, 1, 6), job(4, 1, 5)])
        .unwrap();
    let checkpoint = full.checkpoint();
    assert!(
        TerminalReplay::restore_with_calendar(
            &source,
            changed,
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .is_err(),
        "a different admitted work duration must not authenticate the old snapshot"
    );
    eprintln!(
        "all nine real execution boundaries restore busy servers, old causes and final bytes exactly"
    );
}

#[test]
fn calendar_restore_still_binds_the_exact_physical_source_with_identical_arrivals() {
    let input = script(&[(1, 1, 100), (2, 1, 120)]);
    let source = physical(&input, 1_000);
    let calendar = TerminalCalendar::new(
        &source,
        vec![spec(1, 1)],
        vec![job(1, 1, 10), job(2, 1, 10)],
    )
    .unwrap();
    let mut replay = TerminalReplay::with_calendar(&source, calendar.clone()).unwrap();
    replay.run(1).unwrap();
    let checkpoint = replay.checkpoint();
    let mut different = input.clone();
    different.input = ContentHash::hash(b"another physical source with identical arrival ticks");
    let different = physical(&different, 1_000);
    assert_eq!(
        source.arrivals().collect::<Vec<_>>(),
        different.arrivals().collect::<Vec<_>>()
    );
    assert!(
        TerminalReplay::restore_with_calendar(
            &different,
            calendar,
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .is_err(),
        "immutable work does not authorize restoring under a substituted source binding"
    );
    eprintln!(
        "equal arrival facts cannot substitute the source input bound by a terminal checkpoint"
    );
}
