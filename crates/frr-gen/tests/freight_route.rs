use frr_core::{
    ContentHash,
    key::{Sha256, SnapshotId},
    quantity::{Kg, Mm},
    time::Tick,
};
use frr_gen::{
    GeneratedLink, GeneratedTopology, LinkKind, generate_topology,
    movement::{
        corridor::{Corridor, MeetError, ServiceTimetable, Train},
        freight::{
            FreightRouteError, FreightSetupError, FreightTrain, schedule_freight_route,
            schedule_freight_services,
        },
    },
    performance::{Makeup, PerformanceError, RailCondition, ShortlinePerformance},
    routes::PhysicalRoutes,
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, Graph, Level, LinkBirthKey, LinkIdRegistry, LinkVersionRef,
    SpanRef, TopologyLineage, TrackSlot,
};

#[path = "freight_route/dwells.rs"]
mod dwells;

fn train() -> FreightTrain {
    FreightTrain {
        makeup: Makeup {
            loaded_cars: 20,
            empty_cars: 0,
            locomotives: 2,
            powered_locomotives: 2,
        },
        length: Mm::new(350_000),
        ready: Tick::ZERO,
        speed_limit_mm_s: 15_000,
        notch: 8,
        rail: RailCondition::Dry,
        ruling_grade_ppm: 12_000,
    }
}

// Small synthetic networks make each distance, orientation and rounded time
// independently calculable. Anchors 0/3 are terminals and 1/2 are customers.
fn fixture(edges: &[(u128, u128, u64)]) -> GeneratedTopology {
    let mut ids = LinkIdRegistry::default();
    let mut links = Vec::new();
    let mut graph_edges = Vec::new();
    let mut spans = Vec::new();
    for (row, &(from, to, length)) in edges.iter().enumerate() {
        let from = AnchorId::new(from);
        let to = AnchorId::new(to);
        let length = Mm::new(length);
        let birth = LinkBirthKey::generated(
            SnapshotId(Sha256([17; 32])),
            from,
            to,
            row as u64,
            Mm::ZERO,
            length,
        )
        .unwrap();
        let id = ids.mint(&birth).unwrap();
        let track = TrackSlot::Main(1);
        let span = SpanRef::linear(
            LinkVersionRef {
                link: id,
                geometry_version: GeometryVersionId::new(ContentHash::hash(
                    b"freight-route hand geometry",
                )),
            },
            Mm::ZERO,
            length,
            track,
        )
        .unwrap();
        links.push(GeneratedLink {
            id,
            from,
            to,
            length,
            kind: LinkKind::Main,
            track,
            spur_approach: None,
        });
        graph_edges.push((id, from, to));
        spans.push(span);
    }
    links.sort_unstable_by_key(|link| link.id);
    GeneratedTopology {
        card: "freight-route-test/v1",
        seed: 0,
        graph: Graph::new(
            Level::Meso,
            (0..4).map(AnchorId::new).collect(),
            graph_edges,
            spans,
        )
        .unwrap(),
        lineage: TopologyLineage::Generated {
            grammar: ContentHash::hash(b"freight-route test grammar"),
            parameters: ContentHash::hash(b"freight-route test parameters"),
        },
        yard: AnchorId::new(0),
        interchange: AnchorId::new(3),
        customers: vec![AnchorId::new(1), AnchorId::new(2)],
        links,
    }
}

fn replace_spans(world: &mut GeneratedTopology, spans: Vec<SpanRef>) {
    world.graph = Graph::new(
        world.graph.level(),
        world.graph.anchors().to_vec(),
        world.graph.edges().to_vec(),
        spans,
    )
    .unwrap();
}

#[test]
fn generated_customer_and_terminal_routes_preserve_real_link_orientation() {
    let model = ShortlinePerformance::load().unwrap();
    for card in ["shortline-mini/v1", "shortline/v1"] {
        let world = generate_topology(card, 42).unwrap();
        let first = world.customers[0];
        let last = *world.customers.last().unwrap();
        for (origin, destination) in [
            (world.yard, first),
            (first, world.yard),
            (world.interchange, last),
            (last, world.interchange),
            (first, last),
            (last, first),
        ] {
            let route =
                schedule_freight_route(&world, &model, origin, destination, train()).unwrap();
            assert_eq!(route.origin, origin);
            assert_eq!(route.destination, destination);
            assert_eq!(route.passages[0].from, origin);
            assert_eq!(route.passages.last().unwrap().to, destination);
            let mut at = origin;
            let mut distance = 0_u128;
            for (id, passage) in route.links.iter().zip(&route.passages) {
                let edge = world.links.iter().find(|link| link.id == *id).unwrap();
                assert_eq!(passage.from, at, "{card}: disconnected passage");
                assert_eq!(passage.span.link().link, *id);
                assert!(
                    (passage.from, passage.to) == (edge.from, edge.to)
                        || (passage.from, passage.to) == (edge.to, edge.from),
                    "{card}: journey invented an edge"
                );
                assert!(passage.enter < passage.exit && passage.exit < passage.clear);
                at = passage.to;
                distance += u128::from(edge.length.get());
            }
            assert_eq!(at, destination);
            assert_eq!(distance, route.distance_mm);
            assert_eq!(route.passages.len(), route.links.len());
            assert_eq!(
                schedule_freight_route(&world, &model, origin, destination, train()).unwrap(),
                route,
                "same generated inputs must replay exactly"
            );
        }
    }
}

#[test]
fn head_rounding_and_long_rear_clearance_follow_each_physical_link() {
    let world = fixture(&[(0, 1, 1_001), (1, 2, 1_001), (2, 3, 1_001), (0, 3, 4_000)]);
    let model = ShortlinePerformance::load().unwrap();
    let supplied = FreightTrain {
        length: Mm::new(1_501),
        ready: Tick::new(100),
        speed_limit_mm_s: 3_000,
        ruling_grade_ppm: 0,
        ..train()
    };
    let route =
        schedule_freight_route(&world, &model, world.yard, world.interchange, supplied).unwrap();
    assert_eq!(
        route.distance_mm, 3_003,
        "the shorter three-link route wins"
    );
    assert_eq!(route.setup.train.speed_mm_per_s, 3_000);
    let times: Vec<_> = route
        .passages
        .iter()
        .map(|p| (p.enter.get(), p.exit.get(), p.clear.get()))
        .collect();
    // Each 1001 mm leg rounds up to 334 ms. At the first rear release,
    // the head is 500 mm into the third leg: 100 + 334 + 334 + 167.
    assert_eq!(
        times,
        [(100, 434, 935), (434, 768, 1_269), (768, 1_102, 1_603)]
    );
    assert_eq!(
        Corridor::new(&world.graph, world.yard, &route.links, &[])
            .unwrap()
            .schedule_one(route.setup.train)
            .unwrap(),
        route.passages
    );
    let shorter = schedule_freight_route(
        &world,
        &model,
        world.yard,
        world.interchange,
        FreightTrain {
            length: Mm::new(100),
            ..supplied
        },
    )
    .unwrap();
    for (long, short) in route.passages.iter().zip(&shorter.passages) {
        assert_eq!((long.enter, long.exit), (short.enter, short.exit));
        assert!(long.clear > short.clear, "train length must hold occupancy");
    }
    assert_eq!(shorter.passages.last().unwrap().clear, Tick::new(1_136));
}

#[test]
fn force_checked_onward_travel_reacts_to_load_power_and_speed_limits() {
    let world = generate_topology("shortline-mini/v1", 42).unwrap();
    let model = ShortlinePerformance::load().unwrap();
    let schedule = |train| {
        schedule_freight_route(&world, &model, world.interchange, world.customers[0], train)
            .unwrap()
    };
    let loaded = schedule(train());
    let mut isolated_train = train();
    isolated_train.makeup.powered_locomotives = 1;
    let isolated = schedule(isolated_train);
    let mut empty_train = train();
    empty_train.makeup.loaded_cars = 0;
    empty_train.makeup.empty_cars = 20;
    let empty = schedule(empty_train);
    let capped = schedule(FreightTrain {
        speed_limit_mm_s: 5_000,
        ..train()
    });
    assert_eq!(loaded.setup.train.speed_mm_per_s, 11_080);
    assert_eq!(isolated.setup.train.speed_mm_per_s, 5_642);
    assert_eq!(capped.setup.train.speed_mm_per_s, 5_000);
    assert_eq!(loaded.setup.gross_mass, Kg::new(2_760_000));
    assert_eq!(loaded.setup.gross_mass, isolated.setup.gross_mass);
    assert!(empty.setup.gross_mass < loaded.setup.gross_mass);
    assert!(empty.setup.train.speed_mm_per_s > loaded.setup.train.speed_mm_per_s);
    for slower in [&isolated, &capped] {
        assert_eq!(loaded.links, slower.links);
        assert!(slower.passages.last().unwrap().clear > loaded.passages.last().unwrap().clear);
    }
    assert!(empty.passages.last().unwrap().exit < loaded.passages.last().unwrap().exit);
}

#[test]
fn equal_distance_paths_have_stable_anchor_ties_independent_of_link_input_order() {
    let world = fixture(&[(0, 1, 1_000), (1, 3, 1_000), (0, 2, 1_000), (2, 3, 1_000)]);
    let model = ShortlinePerformance::load().unwrap();
    let route =
        schedule_freight_route(&world, &model, world.yard, world.interchange, train()).unwrap();
    assert_eq!(route.distance_mm, 2_000);
    assert_eq!(route.passages[0].to, AnchorId::new(1));
    assert_eq!(route.passages[1].from, AnchorId::new(1));
    let mut reordered = world.clone();
    reordered.links.reverse();
    let again = schedule_freight_route(
        &reordered,
        &model,
        reordered.yard,
        reordered.interchange,
        train(),
    )
    .unwrap();
    assert_eq!(again.links, route.links);
    assert_eq!(again.passages, route.passages);
}

#[test]
fn unknown_empty_and_disconnected_routes_are_distinct_refusals() {
    let world = fixture(&[(0, 1, 1_000), (2, 3, 1_000)]);
    let model = ShortlinePerformance::load().unwrap();
    let unknown = AnchorId::new(9);
    for (origin, destination) in [(unknown, world.yard), (world.yard, unknown)] {
        assert_eq!(
            schedule_freight_route(&world, &model, origin, destination, train()),
            Err(FreightRouteError::UnknownAnchor(unknown))
        );
    }
    assert_eq!(
        schedule_freight_route(&world, &model, world.yard, world.yard, train()),
        Err(FreightRouteError::ZeroLengthRoute(world.yard))
    );
    assert_eq!(
        schedule_freight_route(&world, &model, world.yard, world.interchange, train()),
        Err(FreightRouteError::Disconnected {
            origin: world.yard,
            destination: world.interchange,
        })
    );
}

#[test]
fn stale_zero_and_inconsistent_link_metadata_cannot_choose_a_route() {
    let world = fixture(&[(0, 1, 1_001), (1, 2, 1_001), (2, 3, 1_001), (0, 3, 4_000)]);
    let model = ShortlinePerformance::load().unwrap();
    let shortcut = world
        .links
        .iter()
        .position(|link| link.from == world.yard && link.to == world.interchange)
        .unwrap();
    let link = world.links[shortcut].id;
    let check = |bad: &GeneratedTopology| {
        assert!(matches!(
            schedule_freight_route(bad, &model, bad.yard, bad.interchange, train()),
            Err(FreightRouteError::InvalidNetwork { link: Some(id), .. }) if id == link
        ));
    };
    for length in [0, 500] {
        let mut bad = world.clone();
        bad.links[shortcut].length = Mm::new(length);
        check(&bad);
    }
    let mut bad = world.clone();
    bad.links[shortcut].to = world.customers[0];
    check(&bad);
    let mut bad = world.clone();
    bad.links[shortcut].kind = LinkKind::CustomerSpur;
    check(&bad);
    let mut bad = world.clone();
    bad.links[shortcut].track = TrackSlot::Corridor;
    check(&bad);
}

#[test]
fn partial_missing_and_duplicate_geometry_is_rejected_before_motion() {
    let world = fixture(&[(0, 1, 1_001), (1, 2, 1_001), (2, 3, 1_001)]);
    let model = ShortlinePerformance::load().unwrap();
    let check = |bad: &GeneratedTopology| {
        assert!(matches!(
            schedule_freight_route(bad, &model, bad.yard, bad.interchange, train()),
            Err(FreightRouteError::InvalidNetwork { .. })
        ));
    };
    let mut bad = world.clone();
    let mut spans = bad.graph.spans().to_vec();
    spans.pop();
    replace_spans(&mut bad, spans);
    check(&bad);

    let mut bad = world.clone();
    let mut spans = bad.graph.spans().to_vec();
    let original = spans[0];
    spans[0] = SpanRef::linear(
        original.link(),
        Mm::new(1),
        Mm::new(1_002),
        original.track(),
    )
    .unwrap();
    replace_spans(&mut bad, spans);
    check(&bad);

    let mut bad = world.clone();
    let mut spans = bad.graph.spans().to_vec();
    let original = spans[0];
    spans[0] = SpanRef::linear(original.link(), Mm::ZERO, Mm::new(500), original.track()).unwrap();
    spans[1] = SpanRef::linear(
        original.link(),
        Mm::new(500),
        Mm::new(1_001),
        original.track(),
    )
    .unwrap();
    replace_spans(&mut bad, spans);
    check(&bad);

    let mut bad = world.clone();
    bad.links[1] = bad.links[0];
    check(&bad);
}

#[test]
fn unsupported_force_setups_and_tick_overflow_return_typed_errors() {
    let world = fixture(&[(0, 1, 1_000), (1, 2, 1_000), (2, 3, 1_000)]);
    let model = ShortlinePerformance::load().unwrap();
    let base = train();
    for (supplied, expected) in [
        (
            FreightTrain {
                length: Mm::ZERO,
                ..base
            },
            FreightSetupError::InvalidLength,
        ),
        (
            FreightTrain {
                speed_limit_mm_s: 0,
                ..base
            },
            FreightSetupError::ZeroSpeedLimit,
        ),
        (
            FreightTrain {
                ruling_grade_ppm: -1,
                ..base
            },
            FreightSetupError::NegativeRulingGrade,
        ),
        (
            FreightTrain { notch: 9, ..base },
            FreightSetupError::Performance(PerformanceError::InvalidNotch),
        ),
        (
            FreightTrain { notch: 0, ..base },
            FreightSetupError::CannotSustainMovement,
        ),
        (
            FreightTrain {
                makeup: Makeup {
                    powered_locomotives: 3,
                    ..base.makeup
                },
                ..base
            },
            FreightSetupError::Performance(PerformanceError::InvalidMakeup),
        ),
    ] {
        assert_eq!(
            schedule_freight_route(&world, &model, world.yard, world.interchange, supplied),
            Err(FreightRouteError::Setup(expected))
        );
    }
    assert_eq!(
        schedule_freight_route(
            &world,
            &model,
            world.yard,
            world.interchange,
            FreightTrain {
                ready: Tick::new(i64::MAX),
                ..base
            },
        ),
        Err(FreightRouteError::Motion(MeetError::Overflow))
    );
    let path = PhysicalRoutes::from_topology(&world, world.yard)
        .unwrap()
        .path_to(world.interchange)
        .unwrap();
    let corridor = Corridor::new(&world.graph, world.yard, &path.links, &[]).unwrap();
    for (length, speed) in [(0, 1_000), (1_000, 0)] {
        assert_eq!(
            corridor.schedule_one(Train {
                length: Mm::new(length),
                ready: Tick::ZERO,
                speed_mm_per_s: speed,
            }),
            Err(MeetError::InvalidTrain)
        );
    }
}

#[test]
fn input_binding_covers_consist_clock_endpoints_and_geometry_revision() {
    let world = fixture(&[(0, 1, 1_001), (1, 2, 1_001), (2, 3, 1_001)]);
    let model = ShortlinePerformance::load().unwrap();
    let base = FreightTrain {
        speed_limit_mm_s: 3_000,
        ruling_grade_ppm: 0,
        makeup: Makeup {
            loaded_cars: 1,
            ..train().makeup
        },
        ..train()
    };
    let schedule = |supplied| {
        schedule_freight_route(&world, &model, world.yard, world.interchange, supplied).unwrap()
    };
    let before = schedule(base);
    for changed in [
        FreightTrain {
            ready: Tick::new(1),
            ..base
        },
        FreightTrain {
            length: Mm::new(base.length.get() + 1),
            ..base
        },
        FreightTrain {
            speed_limit_mm_s: 3_001,
            ..base
        },
        FreightTrain { notch: 7, ..base },
        FreightTrain {
            rail: RailCondition::Wet,
            ..base
        },
        FreightTrain {
            ruling_grade_ppm: 1,
            ..base
        },
        FreightTrain {
            makeup: Makeup {
                loaded_cars: 2,
                ..base.makeup
            },
            ..base
        },
        FreightTrain {
            makeup: Makeup {
                empty_cars: 1,
                ..base.makeup
            },
            ..base
        },
        FreightTrain {
            makeup: Makeup {
                locomotives: 3,
                ..base.makeup
            },
            ..base
        },
        FreightTrain {
            makeup: Makeup {
                powered_locomotives: 1,
                ..base.makeup
            },
            ..base
        },
    ] {
        assert_ne!(
            before.input,
            schedule(changed).input,
            "unbound input {changed:?}"
        );
    }
    let reverse =
        schedule_freight_route(&world, &model, world.interchange, world.yard, base).unwrap();
    assert_ne!(before.input, reverse.input);
    let mut revised = world.clone();
    let spans = revised
        .graph
        .spans()
        .iter()
        .map(|span| {
            SpanRef::linear(
                LinkVersionRef {
                    geometry_version: GeometryVersionId::new(ContentHash::hash(
                        b"revised geometry",
                    )),
                    ..span.link()
                },
                Mm::ZERO,
                span.length(),
                span.track(),
            )
            .unwrap()
        })
        .collect();
    replace_spans(&mut revised, spans);
    let revised =
        schedule_freight_route(&revised, &model, revised.yard, revised.interchange, base).unwrap();
    assert_eq!(before.links, revised.links);
    assert_eq!(before.setup, revised.setup);
    assert_ne!(
        before.input, revised.input,
        "geometry version must bind the journey"
    );

    // A requested cap still belongs to the input when force, not the cap,
    // governs the selected speed.
    let loaded = schedule(train());
    let higher_limit = schedule(FreightTrain {
        speed_limit_mm_s: 16_000,
        ..train()
    });
    assert_eq!(loaded.setup, higher_limit.setup);
    assert_ne!(loaded.input, higher_limit.input);
}

#[test]
fn generic_terminal_run_matches_the_existing_sequential_service_physics() {
    let world = generate_topology("shortline-mini/v1", 42).unwrap();
    let model = ShortlinePerformance::load().unwrap();
    let east = train();
    let west = FreightTrain {
        ready: Tick::new(100_000_000),
        ..train()
    };
    let pair = schedule_freight_services(&world, &model, east, west).unwrap();
    let ServiceTimetable::Sequential(table) = pair.timetable else {
        panic!("widely separated services must retain sequential behavior");
    };
    let single =
        schedule_freight_route(&world, &model, world.yard, world.interchange, east).unwrap();
    assert_eq!(single.setup, pair.east);
    assert_eq!(single.passages, table.east);
    let reverse =
        schedule_freight_route(&world, &model, world.interchange, world.yard, west).unwrap();
    assert_eq!(reverse.setup, pair.west);
    assert_eq!(reverse.passages, table.west);
}
