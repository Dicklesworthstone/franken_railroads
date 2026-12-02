use frr_core::{
    ContentHash,
    key::{Sha256, SnapshotId},
    quantity::Mm,
    time::Tick,
};
use frr_gen::{
    GeneratedLink, GeneratedTopology, LinkKind,
    movement::{
        corridor::{Passage, Timetable, Train},
        verify::{Direction, VerificationError, verify_timetable},
    },
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, Graph, Level, LinkBirthKey, LinkIdRegistry, LinkVersionRef,
    SidingKey, SpanRef, TopologyLineage, TrackKey, TrackSlot,
};

fn train(length: u64) -> Train {
    Train {
        length: Mm::new(length),
        ready: Tick::ZERO,
        speed_mm_per_s: 1_000,
    }
}

/// The two terminal-to-terminal paths have disjoint tracks and one shared
/// internal anchor. Each train reaches that crossing after two 1000 mm links.
/// East runs 0-1-2-5-7. West runs 7-3-2-4-0, using siding 3-2.
/// This isolates the switch from any shared-track overlap detector.
fn crossing() -> (GeneratedTopology, Timetable) {
    let mut ids = LinkIdRegistry::default();
    let mut links = Vec::new();
    let mut spans = Vec::new();
    let mut passages = Vec::new();
    let track = |row| match row {
        0 => TrackSlot::Yard(TrackKey(1)),
        3 => TrackSlot::Corridor,
        5 => TrackSlot::Siding(SidingKey(1)),
        _ => TrackSlot::Main(1),
    };
    let kind = |row| match row {
        0 => LinkKind::YardLead,
        3 => LinkKind::InterchangeLead,
        5 => LinkKind::PassingSiding,
        _ => LinkKind::Main,
    };
    for (row, (a, b)) in [
        (0, 1),
        (1, 2),
        (2, 5),
        (5, 7),
        (7, 3),
        (3, 2),
        (2, 4),
        (4, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let from = AnchorId::new(a);
        let to = AnchorId::new(b);
        let length = Mm::new(1_000);
        let birth = LinkBirthKey::generated(
            SnapshotId(Sha256([71; 32])),
            from,
            to,
            row as u64,
            Mm::ZERO,
            length,
        )
        .unwrap();
        let id = ids.mint(&birth).unwrap();
        let reference = LinkVersionRef {
            link: id,
            geometry_version: GeometryVersionId::new(ContentHash::hash(
                b"crossing coordinate system",
            )),
        };
        let span = SpanRef::linear(reference, Mm::ZERO, length, track(row)).unwrap();
        links.push(GeneratedLink {
            id,
            from,
            to,
            length,
            kind: kind(row),
            track: track(row),
            spur_approach: None,
        });
        spans.push(span);
        let enter = (row % 4) as i64 * 1_000;
        passages.push(Passage {
            span,
            from,
            to,
            enter: Tick::new(enter),
            exit: Tick::new(enter + 1_000),
            clear: Tick::new(enter + 1_100),
        });
    }
    let timetable = Timetable {
        east: passages[..4].to_vec(),
        west: passages[4..].to_vec(),
        siding: links[5].id,
        east_uses_siding: false,
    };
    let graph = Graph::new(
        Level::Meso,
        [0, 1, 2, 3, 4, 5, 7].map(AnchorId::new).to_vec(),
        links.iter().map(|l| (l.id, l.from, l.to)).collect(),
        spans,
    )
    .unwrap();
    links.sort_unstable_by_key(|link| link.id);
    let topology = GeneratedTopology {
        card: "fixture:four-leg-crossing/v1",
        seed: 0,
        graph,
        lineage: TopologyLineage::Generated {
            grammar: ContentHash::hash(b"four-leg-crossing/v1"),
            parameters: ContentHash::hash(b"1000 mm links"),
        },
        yard: AnchorId::new(0),
        interchange: AnchorId::new(7),
        customers: Vec::new(),
        links,
    };
    (topology, timetable)
}

fn shift(path: &mut [Passage], milliseconds: i64) {
    for passage in path {
        passage.enter = Tick::new(passage.enter.get() + milliseconds);
        passage.exit = Tick::new(passage.exit.get() + milliseconds);
        passage.clear = Tick::new(passage.clear.get() + milliseconds);
    }
}

#[test]
fn crossing_rejects_switch_overlap_with_disjoint_tracks_and_accepts_boundary_touch() {
    let (topology, timetable) = crossing();
    assert!(timetable.east.iter().all(|e| {
        timetable
            .west
            .iter()
            .all(|w| e.span.link().link != w.span.link().link)
    }));
    assert_eq!(
        verify_timetable(&topology, train(100), train(100), &timetable),
        Err(VerificationError::TurnoutConflict {
            anchor: AnchorId::new(2),
            east: 1,
            west: 1
        }),
    );

    let mut touching = timetable.clone();
    shift(&mut touching.west, 100);
    assert_eq!(touching.east[1].clear, touching.west[2].enter);
    assert_eq!(
        verify_timetable(&topology, train(100), train(100), &touching),
        Ok(())
    );

    let mut one_millisecond_overlap = timetable;
    shift(&mut one_millisecond_overlap.west, 99);
    assert_eq!(
        verify_timetable(&topology, train(100), train(100), &one_millisecond_overlap),
        Err(VerificationError::TurnoutConflict {
            anchor: AnchorId::new(2),
            east: 1,
            west: 1
        }),
    );
}

#[test]
fn rear_exactly_at_a_held_boundary_clears_on_head_arrival() {
    let (topology, mut timetable) = crossing();
    // A 1000 mm eastbound train stops at anchor 2 from tick 2000 to 3000.
    // Its rear clears anchor 1 when its head arrives at 2, before the hold.
    // Later rear clearances follow that same head trajectory after the hold.
    for (passage, (enter, exit, clear)) in timetable.east.iter_mut().zip([
        (0, 1000, 2000),
        (1000, 2000, 4000),
        (3000, 4000, 5000),
        (4000, 5000, 6000),
    ]) {
        passage.enter = Tick::new(enter);
        passage.exit = Tick::new(exit);
        passage.clear = Tick::new(clear);
    }
    shift(&mut timetable.west, 10_000);
    assert_eq!(
        verify_timetable(&topology, train(1000), train(100), &timetable),
        Ok(())
    );

    timetable.east[0].clear = Tick::new(3000);
    assert_eq!(
        verify_timetable(&topology, train(1000), train(100), &timetable),
        Err(VerificationError::RearClearance {
            direction: Direction::East,
            passage: 0,
            expected: Tick::new(2000),
            actual: Tick::new(3000),
        }),
    );
}
