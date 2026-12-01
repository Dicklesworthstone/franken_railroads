use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKind, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId},
    quantity::{CarMm, Kg, KgMm, Mm},
    time::{ScenarioEpoch, Tick, UtcMillis},
};
use frr_kernel::{
    entity::{Car, Consist, EntityRoster},
    movement::{MovementError, MovementReplay, MovementScript, MovementStage, RunStep, TrackResource, TrainRun},
    Phase,
};
use frr_net_schema::{AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(EntityKind::new_checked(kind, registry).unwrap(), serial).unwrap()
}

fn resource(id: u32, from: u128, to: u128, length: u64) -> TrackResource {
    let from = AnchorId::new(from);
    let to = AnchorId::new(to);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([7; 32])), from, to, u64::from(id), Mm::ZERO, Mm::new(length),
    ).unwrap();
    let link = LinkIdRegistry::default().mint(&birth).unwrap();
    let link = LinkVersionRef { link, geometry_version: GeometryVersionId::new(ContentHash::hash(&id.to_be_bytes())) };
    TrackResource {
        unit: UnitId::new_checked(id),
        span: SpanRef::linear(link, Mm::ZERO, Mm::new(length), TrackSlot::Main(1)).unwrap(),
        from, to,
    }
}

fn step(resource: &TrackResource, enter: i64, exit: i64, clear: i64) -> RunStep {
    RunStep { unit: resource.unit, from: resource.from, to: resource.to,
        enter: Tick::new(enter), exit: Tick::new(exit), clear: Tick::new(clear) }
}

fn script() -> MovementScript {
    let resources = vec![resource(1, 1, 2, 10_000), resource(2, 2, 3, 20_000)];
    let cars = [
        Car { key: key(3,1), tare: Kg::new(100), load: Kg::new(200), length: Mm::new(1_000) },
        Car { key: key(3,2), tare: Kg::new(300), load: Kg::new(400), length: Mm::new(1_000) },
        Car { key: key(3,3), tare: Kg::new(1_000), load: Kg::new(1_000), length: Mm::new(1_000) },
    ];
    let roster = EntityRoster::new(cars, [
        Consist { train: key(2,1), cars: vec![key(3,1),key(3,2)] },
        Consist { train: key(2,2), cars: vec![key(3,3)] },
    ], []).unwrap();
    let mut reverse = step(&resources[0],15,25,30);
    std::mem::swap(&mut reverse.from, &mut reverse.to);
    let runs = vec![
        TrainRun { train: key(2,1), railroad: RailroadId::new_checked(1),
            steps: vec![step(&resources[0],0,10,15),step(&resources[1],10,30,35)] },
        TrainRun { train: key(2,2), railroad: RailroadId::new_checked(2), steps: vec![reverse] },
    ];
    MovementScript {
        input: ContentHash::hash(b"two-train movement fixture"),
        epoch: ScenarioEpoch::new(UtcMillis::new(0),ContentHash::hash(b"pinned calendar")),
        resources, roster, runs,
    }
}

#[test]
fn real_car_mass_distance_and_usage_commit_once_at_head_exit() {
    let mut replay = MovementReplay::new(script()).unwrap();
    assert_eq!(replay.run(0).unwrap().events, 0);
    assert_eq!(replay.step().unwrap().unwrap().phase, Phase::Movement);
    assert_eq!(replay.usage().len(), 0);
    let report = replay.run(100).unwrap();
    assert_eq!(report.events, 9);
    assert_eq!(report.pending, 0);
    assert_eq!(report.cars, 3);
    assert_eq!(report.kg_mm, KgMm::new(50_000_000));
    assert_eq!(report.distance_mm, 40_000);
    assert_eq!(report.car_mm, CarMm::new(70_000));
    let usage = replay.usage().collect::<Vec<_>>();
    assert_eq!(usage.len(), 3);
    assert_eq!(usage[0].1.train,key(2,1));
    assert_eq!(usage[0].1.gross_kg,1_000);
    assert_eq!(usage[0].1.mm,10_000);
    assert_eq!(usage.iter().filter(|(_,u)| u.train == key(2,2)).count(),1);
    assert!(usage.iter().all(|(event,_)| event.phase == Phase::Movement));
    assert_eq!(replay.step().unwrap(),None);
    assert_eq!(replay.report(),report);
}

#[test]
fn rear_clear_at_boundary_precedes_next_head_entry() {
    let mut replay = MovementReplay::new(script()).unwrap();
    replay.run(100).unwrap();
    let at_boundary = replay.observations().filter(|(key,_)| key.t == Tick::new(15)).collect::<Vec<_>>();
    assert_eq!(at_boundary.len(),2);
    assert_eq!(at_boundary[0].1.stage,MovementStage::RearClear);
    assert_eq!(at_boundary[0].0.phase,Phase::Release);
    assert_eq!(at_boundary[1].1.stage,MovementStage::Enter);
    assert_eq!(at_boundary[1].0.target,key(2,2));
}

#[test]
fn conflicting_entry_preserves_pending_event_authority_and_outputs() {
    let mut input = script();
    input.runs[1].steps[0].enter = Tick::new(14);
    let mut replay = MovementReplay::new(input).unwrap();
    replay.run(3).unwrap();
    let before = replay.checkpoint();
    let report = replay.report();
    for _ in 0..2 {
        assert!(matches!(replay.step(),Err(MovementError::Authority(_))));
        assert_eq!(replay.checkpoint().bytes(),before.bytes());
        assert_eq!(replay.report(),report);
    }
}

#[test]
fn every_checkpoint_reconstructs_progress_and_finishes_identically() {
    let input = script();
    let mut reference = MovementReplay::new(input.clone()).unwrap();
    reference.run(100).unwrap();
    let expected = reference.checkpoint();
    let mut prefix = MovementReplay::new(input.clone()).unwrap();
    for completed in 0..=9 {
        let checkpoint = prefix.checkpoint();
        let mut restored = MovementReplay::restore(input.clone(),checkpoint.bytes(),checkpoint.digest()).unwrap();
        assert_eq!(restored.report().events,completed);
        restored.run(100).unwrap();
        assert_eq!(restored.checkpoint().bytes(),expected.bytes());
        prefix.step().unwrap();
    }
}

#[test]
fn restore_refuses_semantically_tampered_state_even_with_new_digest() {
    let input = script();
    let mut replay = MovementReplay::new(input.clone()).unwrap();
    replay.run(3).unwrap();
    let checkpoint = replay.checkpoint();
    let mut bytes = checkpoint.bytes().to_vec();
    let tag = b"frr-kernel/physical-movement-state/v1\0";
    let offset = bytes.windows(tag.len()).position(|part| part == tag).unwrap() + tag.len();
    bytes[offset..offset+8].copy_from_slice(&0_u64.to_be_bytes());
    let altered = ContentHash::hash(&bytes);
    assert!(MovementReplay::restore(input.clone(),&bytes,altered).is_err());
    assert!(MovementReplay::restore(input.clone(),checkpoint.bytes(),ContentHash::hash(b"wrong")).is_err());
    let mut changed = input;
    changed.input = ContentHash::hash(b"other input");
    assert!(MovementReplay::restore(changed,checkpoint.bytes(),checkpoint.digest()).is_err());
}

#[test]
fn input_order_preserves_canonical_script_and_trace() {
    let input = script();
    let mut reordered = input.clone();
    reordered.resources.reverse();
    reordered.runs.reverse();
    let mut a = MovementReplay::new(input).unwrap();
    let mut b = MovementReplay::new(reordered).unwrap();
    assert_eq!(a.script_digest(),b.script_digest());
    a.run(100).unwrap();
    b.run(100).unwrap();
    assert_eq!(a.checkpoint().bytes(),b.checkpoint().bytes());
}

#[test]
fn rejects_unknown_resources_disconnected_routes_and_invalid_timing() {
    let mut input = script();
    input.runs[0].steps[0].unit = UnitId::new_checked(99);
    assert!(MovementReplay::new(input).is_err());
    let mut input = script();
    input.runs[0].steps[1].from = AnchorId::new(99);
    assert!(MovementReplay::new(input).is_err());
    let mut input = script();
    input.runs[0].steps[1].enter = Tick::new(9);
    assert!(MovementReplay::new(input).is_err());
    let mut input = script();
    input.runs[0].steps[0].clear = input.runs[0].steps[0].exit;
    assert!(MovementReplay::new(input).is_err());
    let mut input = script();
    input.runs[0].steps[1].clear = Tick::new(14);
    assert!(MovementReplay::new(input).is_err());
    let mut input = script();
    input.runs.push(input.runs[0].clone());
    assert!(MovementReplay::new(input).is_err());
    let mut input = script();
    input.runs[0].train = key(2,99);
    assert!(MovementReplay::new(input).is_err());
}

#[test]
fn refuses_two_resource_ids_for_the_same_physical_span() {
    let mut input = script();
    let mut alias = input.resources[0].clone();
    alias.unit = UnitId::new_checked(10);
    input.resources.push(alias);
    assert!(MovementReplay::new(input).is_err());
}

#[test]
fn held_head_cannot_free_its_occupied_approach() {
    for next_entry in [15, 100] {
        let mut input = script();
        input.runs[0].steps[1].enter = Tick::new(next_entry);
        input.runs[0].steps[1].exit = Tick::new(next_entry + 20);
        input.runs[0].steps[1].clear = Tick::new(next_entry + 25);
        assert!(matches!(
            MovementReplay::new(input),
            Err(MovementError::Script("rear clears before onward head movement"))
        ), "accepted release at 15 before onward head entry at {next_entry}");
    }
    eprintln!("a held head retains its approach, including at the same tick");
}

fn switching_script() -> (MovementScript, frr_kernel::movement::ScheduledSwitch) {
    use frr_kernel::{entity::SwitchWork, movement::ScheduledSwitch};
    let mut input = script();
    let owner = RailroadId::new_checked(7);
    for id in [4, 5] {
        input.roster.add_car(Car {
            key: key(3, id), tare: Kg::new(500), load: Kg::new(100),
            length: Mm::new(500),
        }, owner).unwrap();
    }
    let switch = ScheduledSwitch {
        at: Tick::new(-1),
        work: SwitchWork {
            train: key(2, 1), after: Some(key(3, 1)),
            set_out: vec![key(3, 2)], pick_up: vec![key(3, 4), key(3, 5)],
            custodian: owner,
        },
    };
    (input, switch)
}

#[test]
fn yard_cut_changes_moving_mass_and_car_count_and_replays_through_final_setout() {
    let (input, departure) = switching_script();
    let mut terminal = departure.clone();
    terminal.at = Tick::new(35); // Final rear clear commits in Release, before Yard.
    terminal.work.after = None;
    terminal.work.set_out = vec![key(3, 1), key(3, 4), key(3, 5)];
    terminal.work.pick_up.clear();
    let visits = vec![terminal, departure];
    let mut reference = MovementReplay::with_switches(input.clone(), visits.clone()).unwrap();
    let binding = reference.script_digest();
    let report = reference.run(100).unwrap();
    assert_eq!(report.events, 11);
    assert_eq!(report.kg_mm, KgMm::new(65_000_000)); // 1,500 × 30,000 + 2,000 × 10,000
    assert_eq!(report.car_mm, CarMm::new(100_000));
    assert_eq!(report.cars, 5);
    assert!(reference.roster().consist(key(2, 1)).is_none());
    assert_eq!(reference.roster().verify(), Ok(()));
    assert_eq!(reference.script_digest(), binding);
    assert_eq!(reference.observations().len(), 9);
    assert_eq!(reference.usage().filter(|(_, u)| u.train == key(2, 1) && u.gross_kg == 1_500).count(), 2);
    let mut prefix = MovementReplay::with_switches(input.clone(), visits.clone()).unwrap();
    for _ in 0..=report.events {
        let cut = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_switches(
            input.clone(), visits.clone(), cut.bytes(), cut.digest(),
        ).unwrap();
        restored.run(100).unwrap();
        assert_eq!(restored.checkpoint(), reference.checkpoint());
        assert_eq!(restored.roster(), reference.roster());
        prefix.step().unwrap();
    }
}

#[test]
fn yard_work_cannot_change_admitted_clearance_length_or_switch_a_train_on_the_line() {
    let (input, mut visit) = switching_script();
    for at in [0, 14, 30, 34] {
        visit.at = Tick::new(at);
        assert!(matches!(MovementReplay::with_switches(input.clone(), vec![visit.clone()]),
            Err(MovementError::Script("yard work requires a clear train"))));
    }
    visit.at = Tick::new(-1);
    visit.work.set_out.clear(); // length increases by 1,000 mm
    let mut world = MovementReplay::with_switches(input.clone(), vec![visit.clone()]).unwrap();
    let before = world.checkpoint();
    assert!(matches!(world.step(), Err(MovementError::Script("predeparture cut changes admitted train length"))));
    assert_eq!(world.checkpoint(), before);
    assert_eq!(world.roster(), &input.roster);
    visit.work.pick_up.clear();
    visit.work.set_out = vec![key(3, 1), key(3, 2)];
    visit.work.after = None;
    let mut world = MovementReplay::with_switches(input, vec![visit]).unwrap();
    assert!(matches!(world.step(), Err(MovementError::Script("predeparture cut changes admitted train length"))));
}
