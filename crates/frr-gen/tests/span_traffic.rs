use frr_core::{
    ContentHash,
    quantity::{Kg, Mm},
    time::{Tick, TickInterval},
};
use frr_gen::{
    generate_topology,
    movement::{
        corridor::{Corridor, Passage, Train},
        projection::{
            ObservedPassage, ProjectionError, project_observed_traffic, project_span_traffic,
        },
    },
};
use frr_net_schema::{GeometryVersionId, LinkVersionRef, SpanRef};

fn window(start: i64, end: i64) -> TickInterval {
    TickInterval {
        start: Tick::new(start),
        end: Tick::new(end),
    }
}

fn passage(enter: i64, exit: i64, clear: i64) -> Passage {
    let world = generate_topology("shortline-mini/v1", 42).unwrap();
    let span = world.graph.spans()[0];
    let &(_, from, to) = world
        .graph
        .edges()
        .iter()
        .find(|e| e.0 == span.link().link)
        .unwrap();
    Passage {
        span,
        from,
        to,
        enter: Tick::new(enter),
        exit: Tick::new(exit),
        clear: Tick::new(clear),
    }
}

#[test]
fn entries_mass_and_rear_occupation_partition_across_windows() {
    let first = passage(-5, 0, 7);
    let second = Passage {
        from: first.to,
        to: first.from,
        ..passage(7, 12, 15)
    };
    let movements = [(first, Kg::new(100)), (second, Kg::new(300))];
    let intervals = [window(-5, 0), window(0, 7), window(7, 15), window(15, 20)];
    let rows = project_span_traffic(first.span, &intervals, movements).unwrap();
    let counts: Vec<_> = rows
        .iter()
        .map(|r| (r.entries, r.gross_mass.get(), r.train_time.get()))
        .collect();
    assert_eq!(counts, [(1, 100, 5), (0, 0, 7), (1, 300, 8), (0, 0, 0)]);
    let full = project_span_traffic(first.span, &[window(-5, 20)], movements).unwrap();
    assert_eq!(rows.iter().map(|r| r.entries).sum::<u64>(), full[0].entries);
    assert_eq!(
        rows.iter().map(|r| r.gross_mass.get()).sum::<u64>(),
        full[0].gross_mass.get()
    );
    assert_eq!(
        rows.iter().map(|r| r.train_time.get()).sum::<u64>(),
        full[0].train_time.get()
    );

    // An entry in the gap contributes only occupation to the next sample.
    let gapped =
        project_span_traffic(first.span, &[window(-5, 0), window(9, 11)], movements).unwrap();
    assert_eq!((gapped[1].entries, gapped[1].train_time.get()), (0, 2));
}

#[test]
fn projections_from_generated_meets_only_count_the_selected_track() {
    for card in ["shortline-mini/v1", "shortline/v1"] {
        let world = generate_topology(card, 42).unwrap();
        let corridor = Corridor::from_generated(&world).unwrap();
        let train = Train {
            length: Mm::new(200_000),
            ready: Tick::ZERO,
            speed_mm_per_s: 1000,
        };
        let west = Train {
            length: Mm::new(300_000),
            ..train
        };
        let table = corridor.schedule(train, west).unwrap();
        let siding = table
            .east
            .iter()
            .find(|p| p.span.link().link == table.siding)
            .unwrap();
        let windows = [window(0, i64::MAX)];
        let project = |span| {
            table
                .span_traffic(span, &windows, Kg::new(1000), Kg::new(2000))
                .unwrap()
        };
        let rows = project(siding.span);
        assert_eq!(rows[0].entries, 1);
        assert_eq!(rows[0].gross_mass, Kg::new(1000));
        assert_eq!(
            rows[0].train_time.get(),
            siding.clear.get().abs_diff(siding.enter.get())
        );
        let yard = project(table.east[0].span);
        assert_eq!((yard[0].entries, yard[0].gross_mass), (2, Kg::new(3000)));
    }
}

#[test]
fn observed_traffic_clips_an_open_crossing_without_losing_the_entry() {
    let p = passage(10, 15, 30);
    let windows = [
        window(0, 10),
        window(10, 20),
        window(20, 25),
        window(28, 35),
    ];
    let mut observed = ObservedPassage {
        span: p.span,
        enter: p.enter,
        exit: None,
        clear: None,
        mass: Kg::new(800),
    };
    for (cut, times) in [(10, [0, 0, 0, 0]), (12, [0, 2, 0, 0]), (29, [0, 10, 5, 1])] {
        if cut >= 15 {
            observed.exit = Some(p.exit);
        }
        let rows = project_observed_traffic(p.span, &windows, Tick::new(cut), [observed]).unwrap();
        eprintln!("observed through {cut}, expected train-ms {times:?}, got {rows:?}");
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.entries, u64::from(i == 1));
            assert_eq!(row.gross_mass.get(), if i == 1 { 800 } else { 0 });
            assert_eq!(row.train_time.get(), times[i]);
        }
    }
    observed.clear = Some(p.clear);
    assert_eq!(
        project_observed_traffic(p.span, &windows, Tick::new(40), [observed]),
        project_span_traffic(p.span, &windows, [(p, observed.mass)]),
    );
}

#[test]
fn observed_traffic_rejects_undispatched_or_out_of_order_events() {
    let p = passage(10, 15, 30);
    for (cut, exit, clear) in [
        (9, None, None),
        (13, Some(15), None),
        (20, Some(15), Some(30)),
        (30, None, Some(30)),
        (30, Some(10), None),
        (30, Some(15), Some(14)),
    ] {
        let bad = ObservedPassage {
            span: p.span,
            enter: p.enter,
            exit: exit.map(Tick::new),
            clear: clear.map(Tick::new),
            mass: Kg::new(800),
        };
        let result = project_observed_traffic(p.span, &[window(0, 40)], Tick::new(cut), [bad]);
        eprintln!("cut={cut}, exit={exit:?}, clear={clear:?}, expected invalid, got {result:?}");
        assert_eq!(
            result,
            Err(ProjectionError::InvalidPassage {
                link: p.span.link()
            })
        );
    }
}

#[test]
fn rejects_bad_windows_geometry_chronology_and_overflow() {
    let p = passage(i64::MIN, 0, i64::MAX);
    for invalid in [
        vec![window(5, 5)],
        vec![window(10, 5)],
        vec![window(1, 5), window(4, 8)],
    ] {
        let result = project_span_traffic(p.span, &invalid, []);
        assert!(matches!(result, Err(ProjectionError::InvalidWindow { .. })));
    }
    let windows = [window(i64::MIN, i64::MAX)];
    let one = (p, Kg::new(u64::MAX));
    let full = project_span_traffic(p.span, &windows, [one]).unwrap();
    assert_eq!(full[0].train_time.get(), u64::MAX);
    assert_eq!(
        project_span_traffic(p.span, &windows, [one, (p, Kg::ZERO)]),
        Err(ProjectionError::Overflow)
    );
    let short = passage(0, 1, 2);
    assert_eq!(
        project_span_traffic(
            short.span,
            &windows,
            [(short, Kg::new(u64::MAX)), (short, Kg::new(1))]
        ),
        Err(ProjectionError::Overflow)
    );
    let invalid = Passage { exit: p.enter, ..p };
    assert!(matches!(
        project_span_traffic(p.span, &windows, [(invalid, Kg::ZERO)]),
        Err(ProjectionError::InvalidPassage { .. })
    ));
    let other = LinkVersionRef {
        geometry_version: GeometryVersionId::new(ContentHash::hash(b"other revision")),
        ..p.span.link()
    };
    let target = SpanRef::linear(other, Mm::ZERO, p.span.length(), p.span.track()).unwrap();
    assert_eq!(
        project_span_traffic(target, &windows, [one]),
        Err(ProjectionError::GeometryMismatch {
            expected: other,
            found: p.span.link()
        })
    );
}
