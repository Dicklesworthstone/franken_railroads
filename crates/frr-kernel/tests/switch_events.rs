//! Private Yard event dispatch on a short local freight consist.
use frr_core::{
    ContentHash, Digest,
    key::{EntityKey, EntityKindRegistry, RailroadId},
    quantity::{Kg, Mm},
    time::{ScenarioEpoch, UtcMillis},
};
use frr_kernel::{
    KernelFault, Phase, Tick,
    entity::{Car, CarLocation, Consist, EntityRoster, SwitchWork},
    frontier::FrontierLimits,
    scheduler::{Payload, Request, Scheduler, SchedulerConfig},
};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
}

fn fixture() -> (Scheduler<SwitchWork>, EntityKey, SwitchWork) {
    let custodian = RailroadId::new_checked(7);
    let train = key(2, 1);
    let cars = [1, 2, 3].map(|serial| Car {
        key: key(3, serial),
        tare: Kg::new(20_000),
        load: Kg::ZERO,
        length: Mm::new(12_000),
    });
    let roster = EntityRoster::new(
        cars,
        [Consist {
            train,
            cars: vec![cars[0].key, cars[1].key],
        }],
        [(cars[2].key, custodian)],
    )
    .unwrap();
    let work = SwitchWork {
        train,
        after: Some(cars[0].key),
        set_out: vec![cars[1].key],
        pick_up: vec![cars[2].key],
        custodian,
    };
    let binding = SchedulerConfig::new(
        ContentHash::hash(b"local"),
        ScenarioEpoch::new(UtcMillis::new(0), Digest::hash(b"calendar")),
        FrontierLimits::DEFAULT,
        [],
    )
    .unwrap();
    let roster_key = key(2, 100);
    (
        Scheduler::new(binding, [(roster_key, roster.encode())]).unwrap(),
        roster_key,
        work,
    )
}

#[test]
fn switch_cut_commits_at_yard_and_replays_after_pause() {
    let (mut world, roster, work) = fixture();
    let req = |tick, work: SwitchWork| Request {
        at: Tick::new(tick),
        phase: Phase::Yard,
        target: work.train,
        payload: work,
    };
    let reverse = SwitchWork {
        set_out: work.pick_up.clone(),
        pick_up: work.set_out.clone(),
        ..work.clone()
    };
    let start = world.record(roster).unwrap().to_vec();
    world
        .enqueue(
            world.frontier(),
            key(2, 90),
            vec![req(10, work.clone()), req(20, reverse)],
        )
        .unwrap();
    let before = world.checkpoint();
    let rejected = world.dispatch(
        |v, tx| SwitchWork::prepare(roster, v, tx),
        |v, _| Err(KernelFault::InvariantBreach { po: 3, at: v.key() }),
    );
    assert!(matches!(rejected, Err(KernelFault::InvariantBreach { .. })));
    assert_eq!(
        world.checkpoint(),
        before,
        "validator rejection must retain both cuts and all car locations"
    );

    world
        .dispatch(|v, tx| SwitchWork::prepare(roster, v, tx), |_, _| Ok(()))
        .unwrap();
    let changed = EntityRoster::restore(world.record(roster).unwrap()).unwrap();
    assert_eq!(
        changed.location(work.pick_up[0]),
        Some(CarLocation::Train(work.train))
    );
    assert_eq!(
        changed.location(work.set_out[0]),
        Some(CarLocation::External(work.custodian))
    );
    let cut = world.checkpoint();
    let mut replay =
        Scheduler::<SwitchWork>::restore(world.config().clone(), cut.bytes(), cut.digest())
            .unwrap();
    for engine in [&mut world, &mut replay] {
        engine
            .dispatch(|v, tx| SwitchWork::prepare(roster, v, tx), |_, _| Ok(()))
            .unwrap();
        assert_eq!(engine.record(roster), Some(start.as_slice()));
    }
    assert_eq!(world.checkpoint(), replay.checkpoint());
}

#[test]
fn switch_wire_rejects_truncated_extended_and_foreign_records() {
    let (_, _, work) = fixture();
    let bytes = work.encode();
    assert_eq!(SwitchWork::decode(&bytes), Ok(work));
    for end in 0..bytes.len() {
        assert!(
            SwitchWork::decode(&bytes[..end]).is_err(),
            "truncated at {end}"
        );
    }
    let mut changed = bytes;
    changed.push(0);
    assert!(SwitchWork::decode(&changed).is_err());
    changed.pop();
    changed[0] = 1;
    assert!(SwitchWork::decode(&changed).is_err());
}

#[test]
fn switch_requires_its_target_train_and_yard_phase() {
    let (original, roster, work) = fixture();
    for (target, phase) in [(key(2, 4), Phase::Yard), (work.train, Phase::Movement)] {
        let mut world = original.clone();
        world
            .enqueue(
                world.frontier(),
                key(2, 90),
                vec![Request {
                    at: Tick::new(0),
                    target,
                    phase,
                    payload: work.clone(),
                }],
            )
            .unwrap();
        let before = world.checkpoint();
        assert!(
            world
                .dispatch(|v, tx| SwitchWork::prepare(roster, v, tx), |_, _| Ok(()))
                .is_err()
        );
        assert_eq!(world.checkpoint(), before);
    }
}
