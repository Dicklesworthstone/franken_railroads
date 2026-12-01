use frr_core::{
    ContentHash,
    key::{Sha256, SnapshotId},
    quantity::Mm,
    time::Tick,
};
use frr_gen::{
    generate_topology,
    movement::corridor::{Corridor, MeetError, Passage, Train},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, Graph, Level, LinkBirthKey, LinkId, LinkIdRegistry,
    LinkVersionRef, SidingKey, SpanRef, TrackSlot,
};

fn train(length: u64, ready: i64) -> Train {
    Train {
        length: Mm::new(length),
        ready: Tick::new(ready),
        speed_mm_per_s: 1000,
    }
}

// A--1000--B--900--C--1000--D. Siding B-C has 1000 mm rail.
fn fixture() -> (Graph, Vec<LinkId>, LinkId) {
    let mut ids = LinkIdRegistry::default();
    let mut edges = Vec::new();
    let mut spans = Vec::new();
    let mut links = Vec::new();
    for (i, (a, b, mm)) in [(0, 1, 1000), (1, 2, 900), (2, 3, 1000), (1, 2, 1000)]
        .into_iter()
        .enumerate()
    {
        let (a, b) = (AnchorId::new(a), AnchorId::new(b));
        let len = Mm::new(mm);
        let key =
            LinkBirthKey::generated(SnapshotId(Sha256([4; 32])), a, b, i as u64, Mm::ZERO, len)
                .unwrap();
        let id = ids.mint(&key).unwrap();
        edges.push((id, a, b));
        let link = LinkVersionRef {
            link: id,
            geometry_version: GeometryVersionId::new(ContentHash::hash(b"fixture")),
        };
        let track = if i == 3 {
            TrackSlot::Siding(SidingKey(1))
        } else {
            TrackSlot::Main(1)
        };
        spans.push(SpanRef::linear(link, Mm::ZERO, len, track).unwrap());
        links.push(id);
    }
    let graph = Graph::new(
        Level::Meso,
        (0..4).map(AnchorId::new).collect(),
        edges,
        spans,
    )
    .unwrap();
    let siding = links.pop().unwrap();
    (graph, links, siding)
}

fn no_conflict(east: &[Passage], west: &[Passage]) {
    for a in east {
        for b in west
            .iter()
            .filter(|b| a.span.link().link == b.span.link().link)
        {
            assert!(
                a.clear <= b.enter || b.clear <= a.enter,
                "rear occupancy overlaps: {a:?} and {b:?}"
            );
        }
    }
    for route in [east, west] {
        for link in route {
            assert!(link.enter < link.exit && link.exit <= link.clear);
        }
        for pair in route.windows(2) {
            assert_eq!(pair[0].to, pair[1].from);
            assert!(pair[0].exit <= pair[1].enter);
        }
    }
}

#[test]
fn meet_waits_for_both_rears_and_preserves_direction() {
    let (graph, main, siding) = fixture();
    let corridor =
        Corridor::new(&graph, AnchorId::new(0), &main, &[(siding, Mm::new(400))]).unwrap();
    let table = corridor.schedule(train(400, 0), train(600, 0)).unwrap();
    assert!(table.east_uses_siding);
    assert_eq!(table.siding, siding);
    let times = |p: &Passage| (p.enter.get(), p.exit.get(), p.clear.get());
    assert_eq!(
        table.east.iter().map(times).collect::<Vec<_>>(),
        [(0, 1000, 1400), (1000, 2000, 3900), (3500, 4500, 4900)]
    );
    assert_eq!(
        table.west.iter().map(times).collect::<Vec<_>>(),
        [(0, 1000, 2600), (2000, 2900, 3500), (2900, 3900, 4500)]
    );
    assert_eq!(table.east[1].span.link().link, siding);
    no_conflict(&table.east, &table.west);
    let flipped = corridor
        .schedule(train(600, -1000), train(400, -1000))
        .unwrap();
    assert!(!flipped.east_uses_siding);
    assert_eq!(flipped.west[1].span.link().link, siding);
    assert_eq!(flipped.east.last().unwrap().clear, Tick::new(3500));
    no_conflict(&flipped.east, &flipped.west);
}

#[test]
fn meets_feasible_on_single_track() {
    let (graph, main, siding) = fixture();
    let corridor =
        Corridor::new(&graph, AnchorId::new(0), &main, &[(siding, Mm::new(399))]).unwrap();
    assert_eq!(
        corridor.schedule(train(400, 0), train(600, 0)),
        Err(MeetError::NoFeasibleMeet {
            sidings_examined: 1,
            shorter: Mm::new(400)
        })
    );
    let corridor =
        Corridor::new(&graph, AnchorId::new(0), &main, &[(siding, Mm::new(1000))]).unwrap();
    let equal = corridor
        .schedule(train(1000, 0), train(1000, 2000))
        .unwrap();
    assert!(equal.east_uses_siding);
    no_conflict(&equal.east, &equal.west);
    // The through train's tail may span multiple links when its head exits.
    let long = corridor.schedule(train(1000, 0), train(5000, 0)).unwrap();
    no_conflict(&long.east, &long.west);
}

#[test]
fn discontinuities_capacity_and_tick_overflow_refused() {
    let (graph, main, siding) = fixture();
    assert!(matches!(
        Corridor::new(&graph, AnchorId::new(0), &[main[0], main[2]], &[]),
        Err(MeetError::InvalidRoute)
    ));
    assert!(
        matches!(Corridor::new(&graph,AnchorId::new(0), &main, &[(siding,Mm::new(1001))]), Err(MeetError::InvalidSiding(id)) if id == siding)
    );
    let corridor =
        Corridor::new(&graph, AnchorId::new(0), &main, &[(siding, Mm::new(500))]).unwrap();
    assert_eq!(
        corridor.schedule(train(1, i64::MAX), train(1, 0)),
        Err(MeetError::Overflow)
    );
    assert_eq!(
        corridor.schedule(
            train(1, 0),
            Train {
                speed_mm_per_s: 0,
                ..train(1, 0)
            }
        ),
        Err(MeetError::InvalidTrain)
    );
}

#[test]
fn built_in_corridors_are_conflict_free_and_repeatable() {
    for card in ["shortline-mini/v1", "shortline/v1"] {
        for seed in [0, 100, u64::MAX] {
            let world = generate_topology(card, seed).unwrap();
            let corridor = Corridor::from_generated(&world).unwrap();
            for (e, w) in [
                (train(350_000, -1500), train(900_000, 0)),
                (train(1_300_000, 15000), train(500_000, -9000)),
            ] {
                let table = corridor.schedule(e, w).unwrap();
                assert_eq!(table, corridor.schedule(e, w).unwrap());
                assert_eq!(
                    (table.east[0].from, table.west[0].from),
                    (world.yard, world.interchange)
                );
                assert_eq!(
                    (table.east.last().unwrap().to, table.west.last().unwrap().to),
                    (world.interchange, world.yard)
                );
                no_conflict(&table.east, &table.west);
            }
        }
    }
}

#[test]
fn failed_setup_is_counted_before_resampling() {
    let (graph, main, siding) = fixture();
    let corridor =
        Corridor::new(&graph, AnchorId::new(0), &main, &[(siding, Mm::new(400))]).unwrap();
    let too_long = (train(900, 0), train(401, 0));
    let fits = (train(400, 0), train(600, 0));
    let invalid = (train(0, 0), train(700, 0));
    let attempt = corridor.schedule_attempts(&[too_long, too_long, fits, invalid]);
    let expected = MeetError::NoFeasibleMeet {
        sidings_examined: 1,
        shorter: Mm::new(401),
    };
    assert_eq!(attempt.failures, vec![expected.clone(); 2]);
    assert_eq!(
        attempt.selected,
        Some(corridor.schedule(fits.0, fits.1).unwrap())
    );
    assert_eq!(corridor.schedule_attempts(&[too_long]).selected, None);
    let malformed = corridor.schedule_attempts(&[too_long, invalid, fits]);
    assert_eq!(malformed.failures, [expected, MeetError::InvalidTrain]);
    assert_eq!(malformed.selected, None);
    assert_eq!(attempt.rule, malformed.rule);
}
