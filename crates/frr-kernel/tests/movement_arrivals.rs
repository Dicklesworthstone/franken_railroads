//! Terminal arrival facts must describe actual carriage at the committed tail.
use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId},
    quantity::{Kg, Mm},
    time::{ScenarioEpoch, Tick, UtcMillis},
};
use frr_kernel::{
    Phase,
    entity::{Car, CarLocation, Consist, EntityRoster, SwitchWork},
    movement::{MovementReplay, MovementScript, RunStep, ScheduledSwitch, TrackResource, TrainRun},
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
        SnapshotId(Sha256([17; 32])),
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

fn script() -> MovementScript {
    let resources = vec![track(1, 1, 2), track(2, 2, 3)];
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
        input: ContentHash::hash(b"terminal car arrival fixture"),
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
fn terminal_arrival_waits_for_the_tail_and_ignores_intermediate_clearance() {
    let mut replay = MovementReplay::new(script()).unwrap();
    assert_eq!(replay.arrivals().count(), 0);
    replay.run(4).unwrap();
    assert_eq!(replay.report().frontier.unwrap().t, Tick::new(115));
    assert_eq!(
        replay.arrivals().count(),
        0,
        "intermediate clearance is not terminal arrival"
    );
    replay.step().unwrap();
    assert_eq!(replay.report().frontier.unwrap().t, Tick::new(130));
    assert_eq!(
        replay.arrivals().count(),
        0,
        "head exit must not make any car available at the terminal"
    );
    let event = replay.step().unwrap().unwrap();
    let arrivals = replay.arrivals().collect::<Vec<_>>();
    assert_eq!(event.t, Tick::new(135));
    assert_eq!(event.phase, Phase::Release);
    assert_eq!(
        arrivals.iter().map(|a| a.car).collect::<Vec<_>>(),
        vec![key(3, 1), key(3, 2)]
    );
    assert!(
        arrivals
            .iter()
            .all(|a| a.train == key(2, 1) && a.at == AnchorId::new(3) && a.committed_by == event)
    );
    assert_eq!(
        replay.observations().len(),
        6,
        "arrival facts add no scheduler event or observation"
    );
    assert_eq!(
        replay.usage().len(),
        2,
        "arrival facts are not movement usage"
    );
    assert_eq!(
        replay.roster().location(key(3, 1)),
        Some(CarLocation::Train(key(2, 1))),
        "terminal arrival is not an invented setout"
    );
    assert_eq!(replay.step().unwrap(), None);
    assert_eq!(
        replay.arrivals().collect::<Vec<_>>(),
        arrivals,
        "arrival is emitted once"
    );

    let mut delayed = script();
    delayed.runs[0].steps[1].clear = Tick::new(145);
    let mut replay = MovementReplay::new(delayed).unwrap();
    replay.run(100).unwrap();
    assert!(
        replay
            .arrivals()
            .all(|a| a.committed_by.t == Tick::new(145)),
        "changing only the tail must change actual arrival despite unchanged head exit"
    );
}

#[test]
fn committed_carriage_survives_same_tick_terminal_setout_and_pickup() {
    let mut replay = MovementReplay::with_switches(script(), vec![exchange(135, 1, 3)]).unwrap();
    replay.run(6).unwrap();
    let arrivals = replay.arrivals().collect::<Vec<_>>();
    assert_eq!(arrivals.len(), 2);
    let work = replay.step().unwrap().unwrap();
    assert_eq!(work.t, Tick::new(135));
    assert_eq!(work.phase, Phase::Yard);
    assert!(
        arrivals.iter().all(|a| a.committed_by < work),
        "tail clearance precedes yard work"
    );
    assert_eq!(
        replay.roster().location(key(3, 1)),
        Some(CarLocation::External(RailroadId::new_checked(1)))
    );
    assert_eq!(
        replay.roster().location(key(3, 3)),
        Some(CarLocation::Train(key(2, 1)))
    );
    assert_eq!(
        replay.arrivals().collect::<Vec<_>>(),
        arrivals,
        "a later pickup cannot acquire the inbound carriage history of the setout car"
    );
    assert!(arrivals.iter().any(|a| a.car == key(3, 1)));
    assert!(arrivals.iter().all(|a| a.car != key(3, 3)));
}

#[test]
fn arrival_membership_uses_the_committed_predeparture_exchange() {
    let mut replay = MovementReplay::with_switches(script(), vec![exchange(90, 1, 3)]).unwrap();
    replay.run(100).unwrap();
    assert_eq!(
        replay.arrivals().map(|a| a.car).collect::<Vec<_>>(),
        vec![key(3, 3), key(3, 2)],
        "the actual departing ordered consist must replace initial roster membership"
    );
    assert_eq!(
        replay.roster().location(key(3, 1)),
        Some(CarLocation::External(RailroadId::new_checked(1)))
    );
}

#[test]
fn every_checkpoint_preserves_arrivals_before_and_after_terminal_switching() {
    let input = script();
    let switches = vec![exchange(90, 1, 3), exchange(135, 3, 1)];
    let mut complete = MovementReplay::with_switches(input.clone(), switches.clone()).unwrap();
    complete.run(100).unwrap();
    let final_checkpoint = complete.checkpoint();
    let final_arrivals = complete.arrivals().collect::<Vec<_>>();
    assert_eq!(
        final_arrivals.iter().map(|a| a.car).collect::<Vec<_>>(),
        vec![key(3, 3), key(3, 2)]
    );
    let mut prefix = MovementReplay::with_switches(input.clone(), switches.clone()).unwrap();
    for completed in 0..=8 {
        let checkpoint = prefix.checkpoint();
        let arrivals = prefix.arrivals().collect::<Vec<_>>();
        let mut restored = MovementReplay::restore_with_switches(
            input.clone(),
            switches.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(restored.report().events, completed);
        assert_eq!(
            restored.checkpoint(),
            checkpoint,
            "restored prefix {completed} must resnapshot identically"
        );
        assert_eq!(
            restored.arrivals().collect::<Vec<_>>(),
            arrivals,
            "restoring prefix {completed} must not add, drop or reassign an arrival"
        );
        restored.run(100).unwrap();
        assert_eq!(restored.arrivals().collect::<Vec<_>>(), final_arrivals);
        assert_eq!(restored.checkpoint(), final_checkpoint);
        prefix.step().unwrap();
    }
}

#[test]
fn rehashed_arrival_membership_and_anchor_tampering_are_refused() {
    let input = script();
    let mut replay = MovementReplay::new(input.clone()).unwrap();
    replay.run(100).unwrap();
    let checkpoint = replay.checkpoint();
    let tag = b"frr-kernel/terminal-arrival/v1\0";
    let at = checkpoint
        .bytes()
        .windows(tag.len())
        .position(|part| part == tag)
        .unwrap()
        + tag.len();
    let mut changed_car = checkpoint.bytes().to_vec();
    changed_car[at + 24..at + 32].copy_from_slice(&key(3, 3).to_bytes());
    assert!(
        MovementReplay::restore(input.clone(), &changed_car, ContentHash::hash(&changed_car))
            .is_err(),
        "a fresh checksum cannot authorize an external car's forged terminal arrival"
    );
    let mut changed_anchor = checkpoint.bytes().to_vec();
    changed_anchor[at..at + 16].copy_from_slice(&AnchorId::new(99).to_bytes());
    assert!(
        MovementReplay::restore(
            input.clone(),
            &changed_anchor,
            ContentHash::hash(&changed_anchor)
        )
        .is_err(),
        "the committed terminal cannot be rewritten under the original physical input"
    );
    let mut changed_input = input;
    changed_input.runs[0].steps[1].clear = Tick::new(145);
    assert!(
        MovementReplay::restore(changed_input, checkpoint.bytes(), checkpoint.digest()).is_err(),
        "a checkpoint is bound to the exact physical arrival schedule"
    );
}
