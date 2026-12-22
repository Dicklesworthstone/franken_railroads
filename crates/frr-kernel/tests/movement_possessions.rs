//! Actual track protection, work, overruns and release share the movement kernel.
//! Tests exercise live reservations and replay prefixes, including the races
//! that a calendar-only implementation would silently accept.

use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId},
    quantity::{Kg, Mm},
    time::{ScenarioEpoch, Tick, TickInterval, UtcMillis},
};
use frr_kernel::{
    authority::{AuthorityError, PhysicalAuthority, Reservation, UnitClaim, UnitSpec},
    entity::{Car, Consist, EntityRoster},
    movement::{
        MovementError, MovementReplay, MovementScript, PossessionStage, ReplayOptions, RunStep,
        ScheduledPossession, TrackResource, TrainRun,
    },
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
}

fn unit(number: u32) -> UnitId {
    UnitId::new_checked(number)
}

fn resource(number: u32, from: u128, to: u128) -> TrackResource {
    let from = AnchorId::new(from);
    let to = AnchorId::new(to);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([23; 32])),
        from,
        to,
        u64::from(number),
        Mm::ZERO,
        Mm::new(10_000),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(ContentHash::hash(&number.to_be_bytes())),
    };
    TrackResource {
        unit: unit(number),
        span: SpanRef::linear(link, Mm::ZERO, Mm::new(10_000), TrackSlot::Main(1)).unwrap(),
        from,
        to,
    }
}

fn step(resource: &TrackResource, enter: i64, exit: i64, clear: i64) -> RunStep {
    RunStep {
        unit: resource.unit,
        from: resource.from,
        to: resource.to,
        enter: Tick::new(enter),
        exit: Tick::new(exit),
        clear: Tick::new(clear),
    }
}

fn script(two_trains: bool) -> MovementScript {
    let resources = vec![resource(1, 1, 2), resource(2, 2, 3), resource(3, 2, 4)];
    let count = if two_trains { 2 } else { 1 };
    let cars = (1..=count).map(|serial| Car {
        key: key(3, serial),
        tare: Kg::new(100),
        load: Kg::ZERO,
        length: Mm::new(1_000),
    });
    let consists = (1..=count).map(|serial| Consist {
        train: key(2, serial),
        cars: vec![key(3, serial)],
    });
    let mut runs = vec![TrainRun {
        train: key(2, 1),
        railroad: RailroadId::new_checked(1),
        steps: vec![
            step(&resources[0], 0, 10, 12),
            step(&resources[1], 10, 20, 22),
        ],
    }];
    if two_trains {
        runs.push(TrainRun {
            train: key(2, 2),
            railroad: RailroadId::new_checked(1),
            steps: vec![
                step(&resources[0], 30, 40, 42),
                step(&resources[1], 40, 50, 52),
            ],
        });
    }
    MovementScript {
        input: ContentHash::hash(b"actual synthetic possession fixture"),
        epoch: ScenarioEpoch::new(UtcMillis::new(0), ContentHash::hash(b"possession clock")),
        resources,
        roster: EntityRoster::new(cars, consists, []).unwrap(),
        runs,
    }
}

fn work() -> ScheduledPossession {
    ScheduledPossession {
        id: key(4, 1),
        units: vec![unit(1)],
        requested: TickInterval::new(Tick::new(12), Tick::new(23)).unwrap(),
        grant_at: Tick::new(12),
        work_start: Tick::new(15),
        work_complete: Tick::new(25),
        release_at: Tick::new(30),
    }
}

fn options(possessions: Vec<ScheduledPossession>) -> ReplayOptions {
    ReplayOptions {
        possessions,
        ..Default::default()
    }
}

fn events(replay: &MovementReplay) -> Vec<(u64, PossessionStage, i64)> {
    replay
        .possession_events()
        .map(|event| {
            (
                event.possession.id.serial(),
                event.stage,
                event.committed_by.t.get(),
            )
        })
        .collect()
}

#[test]
fn possession_authority_is_atomic_exclusive_and_restorable() {
    let specs = vec![
        UnitSpec {
            id: unit(1),
            capacity: 2,
            clear_length: Mm::new(100),
            segment: None,
            conflicts: vec![unit(2)],
        },
        UnitSpec {
            id: unit(2),
            capacity: 2,
            clear_length: Mm::new(100),
            segment: None,
            conflicts: vec![],
        },
        UnitSpec {
            id: unit(3),
            capacity: 1,
            clear_length: Mm::new(100),
            segment: None,
            conflicts: vec![],
        },
    ];
    let mut authority = PhysicalAuthority::new(specs.clone(), vec![]).unwrap();
    let train = |n, u| Reservation {
        train: key(2, n),
        length: Mm::new(10),
        route: vec![UnitClaim {
            unit: unit(u),
            standing: false,
        }],
        directions: vec![],
    };
    let existing = authority.reserve(train(1, 3)).unwrap();
    authority.enter(existing, unit(3), key(2, 1)).unwrap();
    let before = authority.canonical_bytes();
    assert_eq!(
        authority.grant_possession(key(4, 1), &[unit(1), unit(3)]),
        Err(AuthorityError::PossessionOccupied(unit(3)))
    );
    assert_eq!(
        authority.canonical_bytes(),
        before,
        "a late conflict must not acquire the first unit"
    );
    assert_eq!(authority.possession_holder(unit(1)), None);

    authority.grant_possession(key(4, 1), &[unit(1)]).unwrap();
    let protected = authority.canonical_bytes();
    for (n, u) in [(2, 1), (3, 2)] {
        assert!(
            matches!(
                authority.reserve(train(n, u)),
                Err(AuthorityError::PossessionConflict { .. })
            ),
            "work excludes all capacity and symmetric conflicting units"
        );
        assert_eq!(authority.canonical_bytes(), protected);
    }
    assert!(matches!(
        authority.release_possession(key(4, 2)),
        Err(AuthorityError::UnknownPossession(_))
    ));
    assert_eq!(
        authority.canonical_bytes(),
        protected,
        "another release cannot remove this protection"
    );
    let restored = PhysicalAuthority::from_bytes(&protected, specs, vec![]).unwrap();
    assert_eq!(
        restored, authority,
        "active protection survives authority encoding"
    );
    authority.release_possession(key(4, 1)).unwrap();
    assert_eq!(authority.possession_holder(unit(1)), None);
    assert!(
        authority
            .canonical_bytes()
            .starts_with(b"frr.kernel.physical-authority.v1\0"),
        "no-possession states retain the existing wire format"
    );
    authority.reserve(train(2, 1)).unwrap();
    authority.tail_clear(existing, unit(3), key(2, 1)).unwrap();
    eprintln!(
        "atomic possession scope, exclusive capacity, symmetric conflicts and wire restore checked"
    );
}

#[test]
fn possession_lifecycle_overrun_prefix_and_restore() {
    use PossessionStage::*;
    let input = script(true);
    let program = options(vec![work()]);
    let mut replay = MovementReplay::with_options(input.clone(), program.clone()).unwrap();
    replay.run_until(Tick::new(11), u64::MAX).unwrap();
    assert!(events(&replay).is_empty());
    replay.run_until(Tick::new(12), u64::MAX).unwrap();
    assert_eq!(
        events(&replay),
        vec![(1, Proposed, 12), (1, Granted, 12)],
        "grant can use a track only after its same-tick actual tail release"
    );
    assert_eq!(replay.possession_holder(unit(1)).unwrap(), Some(key(4, 1)));
    replay.run_until(Tick::new(14), u64::MAX).unwrap();
    assert!(
        !events(&replay)
            .iter()
            .any(|(_, stage, _)| *stage == WorkStarted)
    );
    replay.run_until(Tick::new(23), u64::MAX).unwrap();
    assert_eq!(
        events(&replay),
        vec![
            (1, Proposed, 12),
            (1, Granted, 12),
            (1, WorkStarted, 15),
            (1, Overrun, 23),
        ]
    );
    assert_eq!(
        replay.possession_holder(unit(1)).unwrap(),
        Some(key(4, 1)),
        "the requested end never releases an overrun"
    );
    let checkpoint = replay.checkpoint();
    let mut resumed = MovementReplay::restore_with_options(
        input.clone(),
        program.clone(),
        checkpoint.bytes(),
        checkpoint.digest(),
    )
    .unwrap();
    replay.run_until(Tick::new(29), u64::MAX).unwrap();
    assert!(events(&replay).contains(&(1, WorkCompleted, 25)));
    assert!(
        !events(&replay)
            .iter()
            .any(|(_, stage, _)| *stage == Released)
    );
    assert_eq!(
        replay.possession_holder(unit(1)).unwrap(),
        Some(key(4, 1)),
        "completed work keeps protection during clearance"
    );
    replay.run_until(Tick::new(30), u64::MAX).unwrap();
    assert_eq!(replay.possession_holder(unit(1)).unwrap(), None);
    assert_eq!(
        replay.departures().filter(|d| d.train == key(2, 2)).count(),
        1,
        "actual release precedes same-tick train entry"
    );
    let finished = replay.run(u64::MAX).unwrap();
    let resumed_report = resumed.run(u64::MAX).unwrap();
    assert_eq!(finished, resumed_report);
    assert_eq!(replay.checkpoint(), resumed.checkpoint());
    assert_eq!(events(&replay), events(&resumed));
    assert_eq!(
        finished.cars, 2,
        "work does not manufacture a train or a car"
    );
    assert_eq!(finished.distance_mm, 40_000);
    assert_eq!(
        replay.usage().len(),
        4,
        "only actual train passages accrue train distance"
    );
    let mut changed = program;
    changed.possessions[0].release_at = Tick::new(31);
    assert!(
        MovementReplay::restore_with_options(
            input,
            changed,
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .is_err(),
        "restore must bind the exact actual release and protection"
    );
    eprintln!("actual grant/setup/work/completion/overrun/release, prefixes and resume checked");
}

#[test]
fn possession_grant_rechecks_actual_tail_without_partial_effects() {
    let mut input = script(false);
    input.runs[0].steps.truncate(1);
    input.runs[0].steps[0].clear = Tick::new(13);
    let mut replay = MovementReplay::with_options(input, options(vec![work()])).unwrap();
    replay.run_until(Tick::new(11), u64::MAX).unwrap();
    replay.step().unwrap(); // proposal at 12; the late tail is still on the track
    let before = replay.checkpoint();
    assert!(matches!(
        replay.step(),
        Err(MovementError::Authority(
            AuthorityError::PossessionOccupied(_)
        ))
    ));
    assert_eq!(
        replay.checkpoint(),
        before,
        "failed grant cannot publish resources or work"
    );
    assert_eq!(replay.possession_holder(unit(1)).unwrap(), None);
    assert_eq!(events(&replay), vec![(1, PossessionStage::Proposed, 12)]);
    eprintln!("late actual tail clearance prevents possession grant atomically");
}

#[test]
fn possession_grant_and_entry_protect_endpoint_turnouts() {
    let mut input = script(false);
    input.runs[0].steps[0].clear = Tick::new(15);
    input.runs[0].steps[1].clear = Tick::new(25);
    let mut possession = work();
    possession.units = vec![unit(3)]; // no train uses this spur, but its turnout is locked
    let mut replay =
        MovementReplay::with_options(input.clone(), options(vec![possession.clone()])).unwrap();
    replay.run_until(Tick::new(11), u64::MAX).unwrap();
    replay.step().unwrap();
    let before = replay.checkpoint();
    let error = replay.step().unwrap_err().to_string();
    assert!(error.contains("actual turnout tail clearance"), "{error}");
    assert_eq!(replay.checkpoint(), before);
    assert_eq!(replay.possession_holder(unit(3)).unwrap(), None);

    possession.requested = TickInterval::new(Tick::new(15), Tick::new(20)).unwrap();
    possession.grant_at = Tick::new(15);
    possession.work_start = Tick::new(15);
    possession.work_complete = Tick::new(18);
    possession.release_at = Tick::new(19);
    let mut released_lock = MovementReplay::with_options(input, options(vec![possession])).unwrap();
    released_lock.run(u64::MAX).unwrap();
    assert!(events(&released_lock).contains(&(1, PossessionStage::Granted, 15)));

    let mut input = script(false);
    input.runs[0].steps = vec![
        step(&input.resources[0], 0, 10, 15),
        step(&input.resources[1], 10, 20, 25),
    ];
    let mut possession = work();
    possession.units = vec![unit(3)];
    possession.requested = TickInterval::new(Tick::new(5), Tick::new(20)).unwrap();
    possession.grant_at = Tick::new(5);
    possession.work_start = Tick::new(5);
    possession.work_complete = Tick::new(18);
    possession.release_at = Tick::new(20);
    let mut entry = MovementReplay::with_options(input, options(vec![possession])).unwrap();
    entry.run_until(Tick::new(9), u64::MAX).unwrap();
    let error = entry
        .run_until(Tick::new(10), u64::MAX)
        .unwrap_err()
        .to_string();
    assert!(error.contains("possession turnout protection"), "{error}");
    assert_eq!(entry.possession_holder(unit(3)).unwrap(), Some(key(4, 1)));
    eprintln!("unused spur possession cannot overlap or admit an adjacent locked turnout");
}

#[test]
fn possession_entry_fence_covers_setup_overrun_and_same_tick_grant() {
    let mut input = script(true);
    input.runs[1].steps = vec![
        step(&input.resources[0], 25, 35, 37),
        step(&input.resources[1], 35, 45, 47),
    ];
    let mut replay = MovementReplay::with_options(input, options(vec![work()])).unwrap();
    replay.run_until(Tick::new(24), u64::MAX).unwrap();
    replay.step().unwrap(); // completed work at 25 still retains its clearance protection
    let before = replay.checkpoint();
    let error = replay.step().unwrap_err().to_string();
    assert!(
        error.contains("train entry conflicts with track possession"),
        "{error}"
    );
    assert_eq!(replay.checkpoint(), before);
    assert_eq!(replay.possession_holder(unit(1)).unwrap(), Some(key(4, 1)));

    let mut input = script(false);
    input.runs[0].steps = vec![
        step(&input.resources[0], 12, 22, 24),
        step(&input.resources[1], 22, 32, 34),
    ];
    let mut replay = MovementReplay::with_options(input, options(vec![work()])).unwrap();
    replay.step().unwrap(); // proposal precedes both the new entry and grant at 12
    let before = replay.checkpoint();
    let error = replay.step().unwrap_err().to_string();
    assert!(
        error.contains("train entry conflicts with track possession"),
        "{error}"
    );
    assert_eq!(replay.checkpoint(), before);
    assert_eq!(
        events(&replay),
        vec![(1, PossessionStage::Proposed, 12)],
        "the entry cannot steal a same-tick planned grant"
    );
    eprintln!("entry during setup/overrun/clearance or before a same-tick grant is refused");
}

#[test]
fn adjacent_possessions_allow_zero_setup_and_clearance_and_keep_identity() {
    let mut input = script(false);
    input.runs.clear();
    let mut first = work();
    first.units = vec![unit(2), unit(1)];
    first.requested = TickInterval::new(Tick::new(1), Tick::new(10)).unwrap();
    first.grant_at = Tick::new(1);
    first.work_start = Tick::new(1);
    first.work_complete = Tick::new(10);
    first.release_at = Tick::new(10);
    let mut second = first.clone();
    second.id = key(4, 2);
    second.requested = TickInterval::new(Tick::new(10), Tick::new(20)).unwrap();
    second.grant_at = Tick::new(10);
    second.work_start = Tick::new(10);
    second.work_complete = Tick::new(20);
    second.release_at = Tick::new(20);
    let mut replay =
        MovementReplay::with_options(input.clone(), options(vec![first.clone(), second.clone()]))
            .unwrap();
    // Same-tick stages from two programs interleave with the first release.
    // A cursor must never include even the next event at this same tick.
    let mut stepped =
        MovementReplay::with_options(input.clone(), options(vec![first.clone(), second.clone()]))
            .unwrap();
    let mut seen = Vec::new();
    for _ in 0..7 {
        let key = stepped.step().unwrap().unwrap();
        let fresh: Vec<_> = stepped
            .possession_events_since(seen.len())
            .map(|e| e.committed_by)
            .collect();
        assert_eq!(fresh, [key]);
        seen.extend(fresh);
        assert!(seen.is_sorted());
        assert_eq!(stepped.possession_events_since(seen.len()).count(), 0);
    }
    replay.run_until(Tick::new(10), u64::MAX).unwrap();
    assert_eq!(seen.last().unwrap().t, Tick::new(10));
    assert_eq!(replay.possession_events().count(), 8);
    stepped.step().unwrap().unwrap();
    assert_eq!(stepped.checkpoint(), replay.checkpoint());
    assert_eq!(replay.possession_holder(unit(1)).unwrap(), Some(second.id));
    assert_eq!(replay.possession_holder(unit(2)).unwrap(), Some(second.id));
    let checkpoint = replay.checkpoint();
    first.units.reverse();
    let mut reordered = MovementReplay::restore_with_options(
        input,
        options(vec![second, first]),
        checkpoint.bytes(),
        checkpoint.digest(),
    )
    .unwrap();
    replay.run(u64::MAX).unwrap();
    reordered.run(u64::MAX).unwrap();
    assert_eq!(
        reordered
            .possession_events_since(seen.len())
            .map(|e| e.committed_by)
            .collect::<Vec<_>>(),
        replay
            .possession_events()
            .skip(seen.len())
            .map(|e| e.committed_by)
            .collect::<Vec<_>>()
    );
    assert_eq!(replay.checkpoint(), reordered.checkpoint());
    assert_eq!(events(&replay), events(&reordered));
    assert_eq!(replay.possession_holder(unit(1)).unwrap(), None);
    assert_eq!(
        events(&replay)
            .iter()
            .filter(|(_, stage, _)| *stage == PossessionStage::WorkCompleted)
            .count(),
        2
    );
    eprintln!("adjacent work, zero setup/clearance and canonical input ordering checked");
}

#[test]
fn malformed_and_overlapping_possessions_do_not_publish_work() {
    for mutation in 0..10 {
        let mut possession = work();
        match mutation {
            0 => possession.id = key(2, 1),
            1 => possession.units.clear(),
            2 => possession.units.push(unit(1)),
            3 => possession.units.push(unit(99)),
            4 => possession.grant_at = Tick::new(11),
            5 => possession.grant_at = possession.requested.end,
            6 => possession.work_start = Tick::new(11),
            7 => possession.work_complete = possession.work_start,
            8 => possession.release_at = Tick::new(24),
            9 => possession.requested.end = possession.requested.start,
            _ => unreachable!(),
        }
        assert!(
            MovementReplay::with_options(script(false), options(vec![possession])).is_err(),
            "invalid possession mutation {mutation} accepted"
        );
    }
    assert!(
        MovementReplay::with_options(script(false), options(vec![work(), work()])).is_err(),
        "a possession identity cannot be reused"
    );
    let mut input = script(false);
    input.runs.clear();
    let first = work();
    let mut second = first.clone();
    second.id = key(4, 2);
    second.units = vec![unit(3)]; // disjoint tracks, shared protected turnout
    second.grant_at = Tick::new(13);
    let mut replay = MovementReplay::with_options(input, options(vec![first, second])).unwrap();
    replay.run_until(Tick::new(12), u64::MAX).unwrap();
    let before = replay.checkpoint();
    let error = replay.step().unwrap_err().to_string();
    assert!(error.contains("overlaps active work"), "{error}");
    assert_eq!(replay.checkpoint(), before);
    assert_eq!(replay.possession_holder(unit(1)).unwrap(), Some(key(4, 1)));
    assert_eq!(replay.possession_holder(unit(3)).unwrap(), None);
    eprintln!("identity, scope, lifecycle and overlapping-work mutations checked");
}
