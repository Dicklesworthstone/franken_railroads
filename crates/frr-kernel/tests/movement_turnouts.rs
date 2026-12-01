//! Route conflicts remain exclusive even when their track units are disjoint.
use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKind, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId},
    quantity::{Kg, Mm},
    time::{ScenarioEpoch, Tick, UtcMillis},
};
use frr_kernel::{
    Phase,
    entity::{Car, Consist, EntityRoster},
    movement::{
        MovementError, MovementReplay, MovementScript, MovementStage, RunStep, TrackResource,
        TrainRun,
    },
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(EntityKind::new_checked(kind, registry).unwrap(), serial).unwrap()
}

fn resource(id: u32, from: u128, to: u128) -> TrackResource {
    let from = AnchorId::new(from);
    let to = AnchorId::new(to);
    let length = Mm::new(10_000);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([31; 32])),
        from,
        to,
        u64::from(id),
        Mm::ZERO,
        length,
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(ContentHash::hash(&id.to_be_bytes())),
    };
    TrackResource {
        unit: UnitId::new_checked(id),
        span: SpanRef::linear(link, Mm::ZERO, length, TrackSlot::Main(1)).unwrap(),
        from,
        to,
    }
}

fn step(resource: &TrackResource, enter: i64, tail_ms: i64) -> RunStep {
    RunStep {
        unit: resource.unit,
        from: resource.from,
        to: resource.to,
        enter: Tick::new(enter),
        exit: Tick::new(enter + 10_000),
        clear: Tick::new(enter + 10_000 + tail_ms),
    }
}

fn roster(first_length: u64) -> EntityRoster {
    EntityRoster::new(
        [first_length, 2_000]
            .into_iter()
            .enumerate()
            .map(|(i, length)| Car {
                key: key(3, i as u64 + 1),
                tare: Kg::new(30_000),
                load: Kg::ZERO,
                length: Mm::new(length),
            }),
        (1..=2).map(|id| Consist {
            train: key(2, id),
            cars: vec![key(3, id)],
        }),
        [],
    )
    .unwrap()
}

/// Two paths over four disjoint track units, crossing only at anchor 2.
/// Both trains are 2 m long, moving at 1 m/s in this synthetic fixture.
fn fixture(second_start: i64) -> MovementScript {
    let resources = vec![
        resource(1, 1, 2),
        resource(2, 2, 3),
        resource(3, 4, 2),
        resource(4, 2, 5),
    ];
    let runs = vec![
        TrainRun {
            train: key(2, 1),
            railroad: RailroadId::new_checked(1),
            steps: vec![
                step(&resources[0], 0, 2_000),
                step(&resources[1], 10_000, 2_000),
            ],
        },
        TrainRun {
            train: key(2, 2),
            railroad: RailroadId::new_checked(1),
            steps: vec![
                step(&resources[2], second_start, 2_000),
                step(&resources[3], second_start + 10_000, 2_000),
            ],
        },
    ];
    MovementScript {
        input: ContentHash::hash(b"disjoint tracks at one internal turnout"),
        epoch: ScenarioEpoch::new(UtcMillis::new(0), ContentHash::hash(b"fixture calendar")),
        resources,
        roster: roster(2_000),
        runs,
    }
}

fn assert_turnout_refused(script: MovementScript) {
    assert!(
        matches!(MovementReplay::new(script), Err(MovementError::TurnoutConflict {
        anchor, first_train, first_step: 1, second_train, second_step: 1,
    }) if anchor == AnchorId::new(2) && first_train == key(2, 1) && second_train == key(2, 2)),
        "distinct track slots must not admit overlapping routes through anchor 2"
    );
}

#[test]
fn turnout_conflict_is_refused_before_any_replay_is_created() {
    for start in [0, 1_000, 1_999] {
        assert_turnout_refused(fixture(start));
    }
    eprintln!(
        "simultaneous and later turnout entries refuse until the first rear clears at 12000 ms"
    );
}

#[test]
fn turnout_conflict_does_not_depend_on_direction_or_input_order() {
    let mut script = fixture(1_000);
    let second = &mut script.runs[1];
    second.steps[0].unit = script.resources[3].unit;
    second.steps[0].from = script.resources[3].to;
    second.steps[0].to = script.resources[3].from;
    second.steps[1].unit = script.resources[2].unit;
    second.steps[1].from = script.resources[2].to;
    second.steps[1].to = script.resources[2].from;
    script.resources.reverse();
    script.runs.reverse();
    assert_turnout_refused(script);
    eprintln!(
        "opposing route conflicts are found with canonically ordered diagnostic train identities"
    );
}

#[test]
fn turnout_is_available_at_actual_rear_release_and_restore_preserves_it() {
    assert_turnout_refused(fixture(1_999));
    let script = fixture(2_000);
    let mut reference = MovementReplay::new(script.clone()).unwrap();
    let report = reference.run(100).unwrap();
    assert_eq!(report.events, 12);
    assert_eq!(report.pending, 0);
    let boundary: Vec<_> = reference
        .observations()
        .filter(|(event, _)| event.t == Tick::new(12_000))
        .collect();
    let released = boundary
        .iter()
        .position(|(event, row)| {
            event.phase == Phase::Release
                && row.train == key(2, 1)
                && row.stage == MovementStage::RearClear
        })
        .unwrap();
    let entered = boundary
        .iter()
        .position(|(_, row)| {
            row.train == key(2, 2) && row.step == 1 && row.stage == MovementStage::Enter
        })
        .unwrap();
    assert!(
        released < entered,
        "same-tick release must precede the other route's head entry"
    );

    let mut prefix = MovementReplay::new(script.clone()).unwrap();
    for _ in 0..=report.events {
        let checkpoint = prefix.checkpoint();
        let mut restored =
            MovementReplay::restore(script.clone(), checkpoint.bytes(), checkpoint.digest())
                .unwrap();
        assert_eq!(restored.run(100).unwrap(), report);
        assert_eq!(restored.checkpoint(), reference.checkpoint());
        prefix.step().unwrap();
    }
    eprintln!(
        "all 13 checkpoint cuts preserve half-open turnout occupancy and the completed trace"
    );
}

#[test]
fn approach_wait_does_not_reserve_turnout_before_outgoing_entry() {
    let mut script = fixture(1_000);
    script.runs[0].steps[0].clear = Tick::new(32_000);
    script.runs[0].steps[1] = step(&script.resources[1], 30_000, 2_000);
    let mut replay = MovementReplay::new(script).unwrap();
    let report = replay.run(100).unwrap();
    assert_eq!(report.events, 12);
    assert_eq!(report.pending, 0);
    eprintln!(
        "a train held behind the turnout from 10000 to 30000 ms lets a disjoint route cross at 11000 ms"
    );
}

#[test]
fn long_train_protects_turnout_after_its_head_enters_later_units() {
    let mut script = fixture(13_000);
    let third = resource(5, 3, 6);
    script.roster = roster(15_000);
    script.runs[0].steps = vec![
        step(&script.resources[0], 0, 15_000),
        step(&script.resources[1], 10_000, 15_000),
        step(&third, 20_000, 15_000),
    ];
    script.resources.push(third);
    assert_turnout_refused(script.clone());
    script.runs[1].steps[0] = step(&script.resources[2], 15_000, 2_000);
    script.runs[1].steps[1] = step(&script.resources[3], 25_000, 2_000);
    let mut replay = MovementReplay::new(script).unwrap();
    assert_eq!(replay.run(100).unwrap().pending, 0);
    eprintln!(
        "long-train tail occupancy protects anchor 2 through 25000 ms even after head entry to a third unit"
    );
}

#[test]
fn distinct_internal_anchors_and_external_terminal_staging_are_independent() {
    let mut script = fixture(0);
    // Both trains depart from and arrive at external terminal staging. Their
    // two-link paths have different internal boundaries and track resources.
    script.resources = vec![
        resource(1, 1, 2),
        resource(2, 2, 6),
        resource(3, 1, 4),
        resource(4, 4, 6),
    ];
    for (i, run) in script.runs.iter_mut().enumerate() {
        run.steps = vec![
            step(&script.resources[i * 2], 0, 2_000),
            step(&script.resources[i * 2 + 1], 10_000, 2_000),
        ];
    }
    let mut replay = MovementReplay::new(script).unwrap();
    assert_eq!(replay.run(100).unwrap().events, 12);
    assert_eq!(replay.report().pending, 0);
    eprintln!(
        "separate internal routes can run together; no turnout occupation is invented at external staging"
    );
}

#[test]
fn restore_rechecks_turnout_admission_for_the_supplied_schedule() {
    let original = MovementReplay::new(fixture(2_000)).unwrap();
    let checkpoint = original.checkpoint();
    assert!(
        matches!(
            MovementReplay::restore(fixture(1_999), checkpoint.bytes(), checkpoint.digest(),),
            Err(MovementError::TurnoutConflict { .. })
        ),
        "a resume request cannot install a newly conflicting timetable"
    );
    eprintln!("restore runs physical turnout admission before accepting a different schedule");
}
