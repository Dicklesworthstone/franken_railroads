//! A feeder's actual cars form the next train without an initial filler car.
use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId},
    quantity::{CarMm, Kg, KgMm, Mm},
    time::{ScenarioEpoch, Tick, UtcMillis},
};
use frr_kernel::{
    entity::{Car, CarLocation, Consist, EntityRoster, SwitchWork},
    movement::{
        DepartureConsist, MovementReplay, MovementScript, RunStep, ScheduledSwitch, TrackResource,
        TrainRun,
    },
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};

fn key(kind: u8, serial: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(kind).unwrap(),
        serial,
    )
    .unwrap()
}

fn track(id: u32, from: u128, to: u128, length: u64) -> TrackResource {
    let from = AnchorId::new(from);
    let to = AnchorId::new(to);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([37; 32])),
        from,
        to,
        u64::from(id),
        Mm::ZERO,
        Mm::new(length),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(ContentHash::hash(&id.to_be_bytes())),
    };
    TrackResource {
        unit: UnitId::new_checked(id),
        span: SpanRef::linear(link, Mm::ZERO, Mm::new(length), TrackSlot::Main(1)).unwrap(),
        from,
        to,
    }
}

fn fixture() -> (MovementScript, Vec<ScheduledSwitch>, Vec<DepartureConsist>) {
    let owner = RailroadId::new_checked(1);
    let car = Car {
        key: key(3, 1),
        tare: Kg::new(100),
        load: Kg::new(200),
        length: Mm::new(1000),
    };
    let mut roster = EntityRoster::new(
        [car],
        [Consist {
            train: key(2, 1),
            cars: vec![car.key],
        }],
        [],
    )
    .unwrap();
    roster.begin_formation(key(2, 2), owner).unwrap();
    let resources = vec![track(1, 1, 2, 10_000), track(2, 2, 3, 20_000)];
    let runs = resources
        .iter()
        .zip([(100, 10100, 12100), (15000, 35000, 37000)])
        .enumerate()
        .map(|(index, (track, (enter, exit, clear)))| TrainRun {
            train: key(2, index as u64 + 1),
            railroad: owner,
            steps: vec![RunStep {
                unit: track.unit,
                from: track.from,
                to: track.to,
                enter: Tick::new(enter),
                exit: Tick::new(exit),
                clear: Tick::new(clear),
            }],
        })
        .collect();
    let moves = [
        (1, 12101, vec![car.key], vec![]),
        (2, 12102, vec![], vec![car.key]),
        (2, 37001, vec![car.key], vec![]),
    ]
    .into_iter()
    .map(|(train, at, set_out, pick_up)| ScheduledSwitch {
        at: Tick::new(at),
        work: SwitchWork {
            train: key(2, train),
            after: None,
            set_out,
            pick_up,
            custodian: owner,
        },
    })
    .collect();
    let departures = [1, 2]
        .into_iter()
        .map(|train| DepartureConsist {
            train: key(2, train),
            cars: vec![car.key],
            car_mass: Kg::new(300),
            car_length: Mm::new(1000),
            locomotive_mass: Kg::new(200),
            locomotive_length: Mm::new(1000),
            speed_mm_per_s: 1000,
        })
        .collect();
    (
        MovementScript {
            input: ContentHash::hash(b"feeder-to-empty-formation"),
            epoch: ScenarioEpoch::new(UtcMillis::new(0), ContentHash::hash(b"UTC")),
            resources,
            roster,
            runs,
        },
        moves,
        departures,
    )
}

#[test]
fn feeder_cars_form_the_next_train_only_after_the_committed_setout_and_pickup() {
    let (script, switches, departures) = fixture();
    let mut replay = MovementReplay::with_departures(script, switches, departures).unwrap();
    assert!(replay.roster().is_forming(key(2, 2)));
    replay.run_until(Tick::new(12100), u64::MAX).unwrap();
    assert_eq!(replay.arrivals().count(), 1);
    assert_eq!(
        replay.roster().location(key(3, 1)),
        Some(CarLocation::Train(key(2, 1)))
    );
    assert!(replay.roster().is_forming(key(2, 2)));
    replay.run_until(Tick::new(12101), u64::MAX).unwrap();
    assert!(replay.roster().consist(key(2, 1)).is_none());
    assert_eq!(
        replay.roster().location(key(3, 1)),
        Some(CarLocation::External(RailroadId::new_checked(1)))
    );
    assert!(replay.roster().is_forming(key(2, 2)));
    replay.run_until(Tick::new(12102), u64::MAX).unwrap();
    assert!(!replay.roster().is_forming(key(2, 2)));
    assert_eq!(
        replay.roster().consist(key(2, 2)).unwrap().cars,
        [key(3, 1)]
    );
    assert_eq!(
        replay.departures().count(),
        1,
        "pickup alone must not report the second departure"
    );
    let cuts = replay.committed_switches().collect::<Vec<_>>();
    assert_eq!(cuts.len(), 2);
    assert_eq!(cuts[0].at, AnchorId::new(2));
    assert_eq!(cuts[1].at, AnchorId::new(2));
    assert!(cuts[0].committed_by < cuts[1].committed_by);
    let report = replay.run(u64::MAX).unwrap();
    assert_eq!(report.cars, 1);
    assert_eq!(report.car_mm, CarMm::new(30_000));
    assert_eq!(report.kg_mm, KgMm::new(15_000_000));
    let arrivals = replay.arrivals().collect::<Vec<_>>();
    assert_eq!(arrivals.len(), 2);
    assert_eq!(arrivals[1].at, AnchorId::new(3));
    assert_eq!(arrivals[1].train, key(2, 2));
    assert_eq!(arrivals[1].car, key(3, 1));
    assert_eq!(
        replay.roster().location(key(3, 1)),
        Some(CarLocation::External(RailroadId::new_checked(1)))
    );
    assert_eq!(replay.roster().verify(), Ok(()));
    eprintln!(
        "one physical car contributes exactly one car's distance on both trains, with a real setout and pickup between them"
    );
}

#[test]
fn formation_resume_preserves_every_transfer_boundary() {
    let (script, switches, departures) = fixture();
    let fresh = || {
        MovementReplay::with_departures(script.clone(), switches.clone(), departures.clone())
            .unwrap()
    };
    let mut full = fresh();
    full.run(u64::MAX).unwrap();
    for at in [99, 12100, 12101, 12102, 15000, 37000, 37001] {
        let mut interrupted = fresh();
        interrupted.run_until(Tick::new(at), u64::MAX).unwrap();
        let snapshot = interrupted.checkpoint();
        let mut restored = MovementReplay::restore_with_departures(
            script.clone(),
            switches.clone(),
            departures.clone(),
            snapshot.bytes(),
            snapshot.digest(),
        )
        .unwrap();
        assert_eq!(restored.roster(), interrupted.roster());
        assert_eq!(restored.roster().is_forming(key(2, 2)), at < 12102);
        restored.run(u64::MAX).unwrap();
        assert_eq!(restored.checkpoint(), full.checkpoint(), "resume at {at}");
        assert_eq!(
            restored.arrivals().collect::<Vec<_>>(),
            full.arrivals().collect::<Vec<_>>()
        );
    }
    eprintln!(
        "pending formation, arrived feeder, external custody, formed receiver and final setout all restore the uninterrupted physical trace"
    );
}

#[test]
fn unformed_trains_cannot_move_or_borrow_an_inbound_car_before_setout() {
    let (script, switches, departures) = fixture();
    let error = MovementReplay::new(script.clone()).err().unwrap();
    assert!(
        error
            .to_string()
            .contains("forming freight movement requires")
    );
    let mut without_pickup = switches.clone();
    without_pickup.retain(|s| s.work.pick_up.is_empty());
    let error = MovementReplay::with_departures(script.clone(), without_pickup, departures.clone())
        .err()
        .unwrap();
    assert!(
        error
            .to_string()
            .contains("formation has no committed pickup")
    );
    let mut premature = switches.clone();
    premature[1].at = Tick::new(12100);
    let error = MovementReplay::with_departures(script.clone(), premature, departures.clone())
        .err()
        .unwrap();
    assert!(error.to_string().contains("LocationMismatch"), "{error}");

    let mut false_empty = departures.clone();
    false_empty[1].cars.clear();
    false_empty[1].car_mass = Kg::ZERO;
    false_empty[1].car_length = Mm::ZERO;
    let mut empty_script = script.clone();
    empty_script.runs[1].steps[0].clear = Tick::new(36000);
    let error =
        MovementReplay::with_departures(empty_script, vec![switches[0].clone()], false_empty)
            .err()
            .unwrap();
    assert!(
        error
            .to_string()
            .contains("formation has no committed pickup"),
        "{error}"
    );

    let mut wrong_mass = departures;
    wrong_mass[1].car_mass = Kg::new(301);
    let error = MovementReplay::with_departures(script, switches, wrong_mass)
        .err()
        .unwrap();
    assert!(error.to_string().contains("departure consist differs"));
    eprintln!(
        "forming trains need actual cars before entry; a locomotive complement, a premature pickup or invented departure mass supplies no permission"
    );
}
