//! Real physical arrivals feed a constrained terminal queue, including restore.

use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId, YardId},
    quantity::{DurationMs, Kg, Mm},
    time::{ScenarioEpoch, Tick, UtcMillis},
};
use frr_kernel::{
    Phase,
    entity::{Car, Consist, EntityRoster},
    movement::{MovementReplay, MovementScript, RunStep, TrackResource, TrainRun},
    terminal::{TerminalError, TerminalJob, TerminalReplay, TerminalSpec},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
}

fn track(id: u32, from: u128, to: u128) -> TrackResource {
    let from = AnchorId::new(from);
    let to = AnchorId::new(to);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([29; 32])),
        from,
        to,
        u64::from(id),
        Mm::ZERO,
        Mm::new(10_000),
    )
    .unwrap();
    let link = LinkIdRegistry::default().mint(&birth).unwrap();
    let link = LinkVersionRef {
        link,
        geometry_version: GeometryVersionId::new(ContentHash::hash(&id.to_be_bytes())),
    };
    TrackResource {
        unit: UnitId::new_checked(id),
        span: SpanRef::linear(link, Mm::ZERO, Mm::new(10_000), TrackSlot::Main(1)).unwrap(),
        from,
        to,
    }
}

fn cars() -> Vec<Car> {
    (1..=4)
        .map(|serial| Car {
            key: key(3, serial),
            tare: Kg::new(100),
            load: Kg::new(200),
            length: Mm::new(1_000),
        })
        .collect()
}

fn script() -> MovementScript {
    let resources = vec![track(1, 1, 2), track(2, 2, 3)];
    let roster = EntityRoster::new(
        cars(),
        [Consist {
            train: key(2, 1),
            cars: vec![key(3, 3), key(3, 1), key(3, 2)],
        }],
        [(key(3, 4), RailroadId::new_checked(1))],
    )
    .unwrap();
    let steps = resources
        .iter()
        .zip([(100, 110, 115), (110, 130, 135)])
        .map(|(resource, (enter, exit, clear))| RunStep {
            unit: resource.unit,
            from: resource.from,
            to: resource.to,
            enter: Tick::new(enter),
            exit: Tick::new(exit),
            clear: Tick::new(clear),
        })
        .collect();
    MovementScript {
        input: ContentHash::hash(b"terminal queue physical fixture"),
        epoch: ScenarioEpoch::new(UtcMillis::new(0), ContentHash::hash(b"fixed UTC")),
        resources,
        roster,
        runs: vec![TrainRun {
            train: key(2, 1),
            railroad: RailroadId::new_checked(1),
            steps,
        }],
    }
}

fn source(input: MovementScript) -> MovementReplay {
    let mut replay = MovementReplay::new(input).unwrap();
    assert_eq!(
        replay.run(100).unwrap().pending,
        0,
        "physical fixture must actually finish"
    );
    replay
}

fn terminals(servers: u16) -> Vec<TerminalSpec> {
    vec![TerminalSpec {
        yard: YardId::new(1),
        anchor: AnchorId::new(3),
        servers,
    }]
}

fn jobs(durations: &[u64]) -> Vec<TerminalJob> {
    durations
        .iter()
        .enumerate()
        .map(|(index, &duration)| TerminalJob {
            car: key(3, index as u64 + 1),
            train: key(2, 1),
            yard: YardId::new(1),
            duration: DurationMs::new(duration),
        })
        .collect()
}

#[test]
fn work_begins_after_committed_tail_clear_and_finishes_release_the_server() {
    let mut physical = MovementReplay::new(script()).unwrap();
    physical.run(5).unwrap();
    assert!(physical.arrivals().next().is_none());
    assert!(
        matches!(
            TerminalReplay::new(&physical, terminals(1), jobs(&[10])),
            Err(TerminalError::MissingArrival { .. })
        ),
        "head exit supplies no actual arrival"
    );
    physical.step().unwrap();
    let mut replay = TerminalReplay::new(&physical, terminals(1), jobs(&[10, 10, 10])).unwrap();
    assert_eq!(replay.epoch(), physical.epoch());
    assert_eq!(replay.run_until(Tick::new(134), 100).unwrap().events, 0);
    assert!(replay.starts().is_empty());
    assert!(replay.completions().is_empty());
    let first = replay.run_until(Tick::new(135), 100).unwrap();
    assert_eq!(
        (first.events, first.started, first.completed, first.busy),
        (1, 1, 0, 1)
    );
    let start = replay.starts()[0];
    assert_eq!(
        start.arrival.car,
        key(3, 1),
        "equal-arrival FIFO uses car identity, not consist/input order"
    );
    assert_eq!(start.event.phase, Phase::Yard);
    assert!(
        start.event > start.arrival.committed_by,
        "work must be causally after actual rear clearance"
    );
    assert_eq!(replay.run_until(Tick::new(144), 100).unwrap(), first);
    assert!(
        replay.completion(key(3, 1), key(2, 1)).is_none(),
        "planned finish is not committed readiness"
    );
    let next = replay.run_until(Tick::new(145), 100).unwrap();
    assert_eq!(
        (next.events, next.started, next.completed, next.busy),
        (3, 2, 1, 1)
    );
    let completion = replay.completion(key(3, 1), key(2, 1)).unwrap();
    assert_eq!(completion.ready_at(), Tick::new(145));
    assert!(
        completion.completed < replay.starts()[1].event,
        "a server is released before the next equal-tick job starts"
    );
    let report = replay.run(100).unwrap();
    assert_eq!((report.events, report.pending, report.busy), (6, 0, 0));
    assert_eq!(
        replay
            .completions()
            .iter()
            .map(|c| (c.arrival.car.serial(), c.ready_at().get(), c.queued_ms))
            .collect::<Vec<_>>(),
        vec![(1, 145, 0), (2, 155, 10), (3, 165, 20)]
    );
    for completion in replay.completions() {
        assert_eq!(
            completion.queued_ms + completion.work_ms,
            (completion.completed.t.get() - completion.arrival.committed_by.t.get()) as u64,
            "all elapsed time must be queueing or executable work"
        );
    }
    let final_checkpoint = replay.checkpoint();
    assert_eq!(replay.step().unwrap(), None);
    assert_eq!(
        replay.checkpoint(),
        final_checkpoint,
        "finished work cannot run twice"
    );
}

#[test]
fn a_second_server_removes_only_the_capacity_wait() {
    let physical = source(script());
    let mut one = TerminalReplay::new(&physical, terminals(1), jobs(&[10, 10, 10])).unwrap();
    let mut two = TerminalReplay::new(&physical, terminals(2), jobs(&[10, 10, 10])).unwrap();
    one.run(100).unwrap();
    two.run(100).unwrap();
    let car2_one = one.completion(key(3, 2), key(2, 1)).unwrap();
    let car2_two = two.completion(key(3, 2), key(2, 1)).unwrap();
    assert_eq!(car2_one.arrival, car2_two.arrival);
    assert_eq!(
        (car2_one.ready_at(), car2_one.queued_ms),
        (Tick::new(155), 10)
    );
    assert_eq!(
        (car2_two.ready_at(), car2_two.queued_ms),
        (Tick::new(145), 0)
    );
    assert_eq!(
        two.starts()
            .iter()
            .map(|start| (start.arrival.car.serial(), start.server))
            .collect::<Vec<_>>(),
        vec![(1, 0), (2, 1), (3, 0)]
    );
    assert_eq!(
        two.completion(key(3, 3), key(2, 1)).unwrap().ready_at(),
        Tick::new(155)
    );
    assert_ne!(
        one.input_digest(),
        two.input_digest(),
        "capacity belongs to the replay binding"
    );
}

fn two_trains(terminal: u128) -> MovementScript {
    let mut input = script();
    input.roster = EntityRoster::new(
        cars(),
        [
            Consist {
                train: key(2, 1),
                cars: vec![key(3, 2)],
            },
            Consist {
                train: key(2, 2),
                cars: vec![key(3, 1)],
            },
        ],
        [
            (key(3, 3), RailroadId::new_checked(1)),
            (key(3, 4), RailroadId::new_checked(1)),
        ],
    )
    .unwrap();
    let next = track(3, 4, terminal);
    input.runs.push(TrainRun {
        train: key(2, 2),
        railroad: RailroadId::new_checked(1),
        steps: vec![RunStep {
            unit: next.unit,
            from: next.from,
            to: next.to,
            enter: Tick::new(140),
            exit: Tick::new(150),
            clear: Tick::new(155),
        }],
    });
    input.resources.push(next);
    input
}

#[test]
fn earlier_arrival_precedes_a_lower_car_number_and_independent_yards_do_not_queue_together() {
    let work = vec![
        TerminalJob {
            car: key(3, 1),
            train: key(2, 2),
            yard: YardId::new(1),
            duration: DurationMs::new(30),
        },
        TerminalJob {
            car: key(3, 2),
            train: key(2, 1),
            yard: YardId::new(1),
            duration: DurationMs::new(30),
        },
    ];
    let physical = source(two_trains(3));
    let mut replay = TerminalReplay::new(&physical, terminals(1), work.clone()).unwrap();
    replay.run(100).unwrap();
    assert_eq!(
        replay
            .starts()
            .iter()
            .map(|s| (s.arrival.car.serial(), s.event.t.get()))
            .collect::<Vec<_>>(),
        vec![(2, 135), (1, 165)],
        "arrival event must rank ahead of car identity"
    );
    assert_eq!(
        replay.completion(key(3, 1), key(2, 2)).unwrap().ready_at(),
        Tick::new(195)
    );

    let physical = source(two_trains(5));
    let mut separate = work;
    separate[0].yard = YardId::new(2);
    let mut specs = terminals(1);
    specs.push(TerminalSpec {
        yard: YardId::new(2),
        anchor: AnchorId::new(5),
        servers: 1,
    });
    let mut replay = TerminalReplay::new(&physical, specs, separate).unwrap();
    replay.run(100).unwrap();
    assert_eq!(
        replay.completion(key(3, 1), key(2, 2)).unwrap().started.t,
        Tick::new(155),
        "a different yard has its own resource pool"
    );
}

#[test]
fn input_permutations_preserve_fifo_and_short_work_cannot_jump_the_queue() {
    let physical = source(script());
    let mut spec = terminals(1);
    spec.push(TerminalSpec {
        yard: YardId::new(2),
        anchor: AnchorId::new(99),
        servers: 2,
    });
    let work = jobs(&[30, 1, 1]);
    let mut first = TerminalReplay::new(&physical, spec.clone(), work.clone()).unwrap();
    spec.reverse();
    let mut second =
        TerminalReplay::new(&physical, spec, work.into_iter().rev().collect()).unwrap();
    assert_eq!(first.input_digest(), second.input_digest());
    assert_eq!(first.checkpoint(), second.checkpoint());
    first.run(100).unwrap();
    second.run(100).unwrap();
    assert_eq!(first.completions(), second.completions());
    assert_eq!(first.checkpoint(), second.checkpoint());
    assert_eq!(
        first
            .completions()
            .iter()
            .map(|c| (c.arrival.car.serial(), c.ready_at().get()))
            .collect::<Vec<_>>(),
        vec![(1, 165), (2, 166), (3, 167)],
        "one-millisecond jobs must wait behind the earlier FIFO job"
    );
}

#[test]
fn every_checkpoint_reconstructs_busy_servers_and_finishes_identically() {
    let physical = source(script());
    let spec = terminals(2);
    let work = jobs(&[20, 10, 5]);
    let mut full = TerminalReplay::new(&physical, spec.clone(), work.clone()).unwrap();
    full.run(100).unwrap();
    let mut prefix = TerminalReplay::new(&physical, spec.clone(), work.clone()).unwrap();
    for completed in 0..=6 {
        let checkpoint = prefix.checkpoint();
        let mut restored = TerminalReplay::restore(
            &physical,
            spec.clone(),
            work.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(restored.report().events, completed);
        assert_eq!(restored.report(), prefix.report());
        assert_eq!(restored.starts(), prefix.starts());
        assert_eq!(restored.completions(), prefix.completions());
        assert_eq!(
            restored.checkpoint(),
            checkpoint,
            "prefix {completed} must resnapshot without drift"
        );
        restored.run(100).unwrap();
        assert_eq!(restored.completions(), full.completions());
        assert_eq!(restored.checkpoint(), full.checkpoint());
        prefix.step().unwrap();
    }
}

#[test]
fn source_and_work_changes_are_rejected_even_with_identical_arrival_ticks() {
    let physical = source(script());
    let mut replay = TerminalReplay::new(&physical, terminals(1), jobs(&[10, 10])).unwrap();
    replay.run(1).unwrap();
    let checkpoint = replay.checkpoint();
    assert!(
        TerminalReplay::restore(
            &physical,
            terminals(2),
            jobs(&[10, 10]),
            checkpoint.bytes(),
            checkpoint.digest()
        )
        .is_err(),
        "a different server pool cannot reuse old queued work"
    );
    assert!(
        TerminalReplay::restore(
            &physical,
            terminals(1),
            jobs(&[10, 11]),
            checkpoint.bytes(),
            checkpoint.digest()
        )
        .is_err(),
        "a changed pending duration must be bound before it commits"
    );
    let mut changed = script();
    changed.input = ContentHash::hash(b"different physical source, same times");
    let changed = source(changed);
    assert_eq!(
        changed.arrivals().collect::<Vec<_>>(),
        physical.arrivals().collect::<Vec<_>>()
    );
    assert!(
        TerminalReplay::restore(
            &changed,
            terminals(1),
            jobs(&[10, 10]),
            checkpoint.bytes(),
            checkpoint.digest()
        )
        .is_err(),
        "same timestamps and cars cannot substitute another admitted physical source"
    );
    let mut changed = script();
    changed.epoch = ScenarioEpoch::new(UtcMillis::new(86_400_000), changed.epoch.calendar_rules());
    let changed = source(changed);
    assert!(
        TerminalReplay::restore(
            &changed,
            terminals(1),
            jobs(&[10, 10]),
            checkpoint.bytes(),
            checkpoint.digest()
        )
        .is_err(),
        "numeric ticks in another epoch are different physical facts"
    );
}

#[test]
fn malformed_jobs_and_unrepresentable_finishes_leave_the_physical_source_unchanged() {
    let physical = source(script());
    let before = physical.checkpoint();
    assert!(matches!(
        TerminalReplay::new(&physical, terminals(0), jobs(&[10])),
        Err(TerminalError::NoServers(_))
    ));
    let mut duplicated = terminals(1);
    duplicated.push(duplicated[0]);
    assert!(matches!(
        TerminalReplay::new(&physical, duplicated, jobs(&[10])),
        Err(TerminalError::DuplicateTerminal(_))
    ));
    let mut work = jobs(&[10]);
    work.push(work[0]);
    assert!(matches!(
        TerminalReplay::new(&physical, terminals(1), work),
        Err(TerminalError::DuplicateJob { .. })
    ));
    assert!(matches!(
        TerminalReplay::new(&physical, terminals(1), jobs(&[0])),
        Err(TerminalError::ZeroWork { .. })
    ));
    assert!(matches!(
        TerminalReplay::new(&physical, terminals(1), jobs(&[u64::MAX])),
        Err(TerminalError::Overflow)
    ));
    assert!(
        matches!(TerminalReplay::new(&physical, terminals(1), jobs(&[10, 10, 10, 10])),
        Err(TerminalError::MissingArrival { car, .. }) if car == key(3, 4)),
        "an external car never arrived on this train"
    );
    let mut work = jobs(&[10]);
    work[0].yard = YardId::new(99);
    assert!(matches!(
        TerminalReplay::new(&physical, terminals(1), work),
        Err(TerminalError::UnknownTerminal(_))
    ));
    let mut spec = terminals(1);
    spec[0].anchor = AnchorId::new(77);
    assert!(matches!(
        TerminalReplay::new(&physical, spec, jobs(&[10])),
        Err(TerminalError::WrongTerminal { .. })
    ));
    assert_eq!(
        physical.checkpoint(),
        before,
        "terminal admission must never mutate physical truth"
    );
}

#[test]
fn rehashed_occupancy_and_work_observations_cannot_change_the_reachable_state() {
    let physical = source(script());
    let mut replay = TerminalReplay::new(&physical, terminals(1), jobs(&[10, 10])).unwrap();
    replay.run(1).unwrap();
    let checkpoint = replay.checkpoint();
    let pool_tag = b"frr-kernel/terminal-pool/v1\0";
    let pool = checkpoint
        .bytes()
        .windows(pool_tag.len())
        .position(|part| part == pool_tag)
        .unwrap()
        + pool_tag.len();
    let mut occupancy = checkpoint.bytes().to_vec();
    occupancy[pool + 9..pool + 13].copy_from_slice(&1_u32.to_be_bytes());
    assert!(
        matches!(
            TerminalReplay::restore(
                &physical,
                terminals(1),
                jobs(&[10, 10]),
                &occupancy,
                ContentHash::hash(&occupancy)
            ),
            Err(TerminalError::Snapshot)
        ),
        "opaque occupied-server records must be replayed, not trusted after rehashing"
    );
    let tag = b"frr-kernel/terminal-work/v1\0";
    let work = checkpoint
        .bytes()
        .windows(tag.len())
        .position(|part| part == tag)
        .unwrap()
        + tag.len();
    let mut observation = checkpoint.bytes().to_vec();
    observation[work + 6..work + 14].copy_from_slice(&key(3, 4).to_bytes());
    assert!(
        matches!(
            TerminalReplay::restore(
                &physical,
                terminals(1),
                jobs(&[10, 10]),
                &observation,
                ContentHash::hash(&observation)
            ),
            Err(TerminalError::Snapshot)
        ),
        "a forged work record must not create readiness for an external car"
    );
}
