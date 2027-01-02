use frr_core::{
    ContentHash,
    key::{Sha256, SnapshotId},
    quantity::{Kg, KgMm, Mm},
    time::Tick,
};
use frr_gen::{
    generate_topology,
    movement::{
        corridor::{Corridor, MeetError, SequentialTimetable, ServiceTimetable, Train},
        freight::{FreightMeetError, FreightTrain, schedule_freight_services},
        verify::{Direction, VerificationError, verify_service_timetable},
    },
    performance::{Makeup, RailCondition, ShortlinePerformance},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, Graph, Level, LinkBirthKey, LinkIdRegistry, LinkVersionRef,
    SpanRef, TrackSlot,
};

fn train(length: u64, ready: i64) -> Train {
    Train {
        length: Mm::new(length),
        ready: Tick::new(ready),
        speed_mm_per_s: 10_000,
    }
}

fn single_track() -> Corridor {
    let origin = AnchorId::new(1);
    let destination = AnchorId::new(2);
    let length = Mm::new(1_000);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([6; 32])),
        origin,
        destination,
        1,
        Mm::ZERO,
        length,
    )
    .unwrap();
    let id = LinkIdRegistry::default().mint(&birth).unwrap();
    let span = SpanRef::linear(
        LinkVersionRef {
            link: id,
            geometry_version: GeometryVersionId::new(ContentHash::hash(b"one main track")),
        },
        Mm::ZERO,
        length,
        TrackSlot::Main(1),
    )
    .unwrap();
    let graph = Graph::new(
        Level::Meso,
        vec![origin, destination],
        vec![(id, origin, destination)],
        vec![span],
    )
    .unwrap();
    Corridor::new(&graph, origin, &[id], &[]).unwrap()
}

#[test]
fn sequential_services_need_no_siding_and_reuse_the_track_at_exact_rear_release() {
    let corridor = single_track();
    let east = Train {
        speed_mm_per_s: 1_000,
        ..train(100, 0)
    };
    let west = Train {
        speed_mm_per_s: 1_000,
        ..train(100, 1_100)
    };
    let ServiceTimetable::Sequential(table) = corridor.schedule_services(east, west).unwrap()
    else {
        panic!("disjoint terminal runs must not invent a passing siding");
    };
    let a = table.east[0];
    let b = table.west[0];
    assert_eq!(
        (a.enter.get(), a.exit.get(), a.clear.get()),
        (0, 1_000, 1_100)
    );
    assert_eq!(
        (b.enter.get(), b.exit.get(), b.clear.get()),
        (1_100, 2_100, 2_200)
    );
    assert_eq!(a.span, b.span);
    assert_eq!((a.from, a.to), (b.to, b.from));

    assert!(
        matches!(
            corridor.schedule(east, west),
            Err(MeetError::NoFeasibleMeet {
                sidings_examined: 0,
                ..
            })
        ),
        "the old passing-meet API retains its meaning"
    );
    let too_early = Train {
        ready: Tick::new(1_000),
        ..west
    };
    assert!(
        matches!(
            corridor.schedule_services(east, too_early),
            Err(MeetError::NoFeasibleMeet {
                sidings_examined: 0,
                ..
            })
        ),
        "head arrival alone does not free the track for an opposing train"
    );
}

#[test]
fn widely_separated_services_take_the_mainline_without_meet_holds_in_either_order() {
    let world = generate_topology("shortline-mini/v1", 42).unwrap();
    let corridor = Corridor::from_generated(&world).unwrap();
    for (east, west) in [
        (train(350_000, 0), train(450_000, 10_800_000)),
        (train(350_000, 10_800_000), train(450_000, 0)),
    ] {
        let table = corridor.schedule_services(east, west).unwrap();
        assert!(matches!(table, ServiceTimetable::Sequential(_)));
        assert!(table.meet().is_none());
        verify_service_timetable(&world, east, west, &table).unwrap();
        for (path, supplied) in [(table.east(), east), (table.west(), west)] {
            assert_eq!(
                path[0].enter, supplied.ready,
                "departure is not delayed into a manufactured meet"
            );
            for pair in path.windows(2) {
                assert_eq!(pair[0].exit, pair[1].enter);
            }
            assert!(
                path.iter()
                    .all(|p| !matches!(p.span.track(), TrackSlot::Siding(_)))
            );
            let end = path.last().unwrap();
            let tail_ms = (u128::from(supplied.length.get()) * 1000)
                .div_ceil(u128::from(supplied.speed_mm_per_s));
            assert_eq!(
                i128::from(end.clear.get()) - i128::from(end.exit.get()),
                tail_ms as i128
            );
        }
        assert_eq!(corridor.schedule_services(east, west).unwrap(), table);
    }
}

#[test]
fn a_real_overlap_keeps_the_existing_meet_and_siding_policy() {
    let world = generate_topology("shortline-mini/v1", 42).unwrap();
    let corridor = Corridor::from_generated(&world).unwrap();
    let east = train(350_000, 0);
    let west = train(450_000, 0);
    let prior = corridor.schedule(east, west).unwrap();
    let new = corridor.schedule_services(east, west).unwrap();
    assert_eq!(new, ServiceTimetable::Meet(prior.clone()));
    assert_eq!(new.meet(), Some(&prior));
    verify_service_timetable(&world, east, west, &new).unwrap();
}

#[test]
fn exact_terminal_clearance_selects_sequential_and_one_millisecond_earlier_needs_a_meet() {
    let world = generate_topology("shortline-mini/v1", 7).unwrap();
    let corridor = Corridor::from_generated(&world).unwrap();
    let east = train(350_000, 0);
    let late = train(450_000, 10_800_000);
    let free = corridor.schedule_services(east, late).unwrap();
    let clear = free.east().last().unwrap().clear;
    let exact = Train {
        ready: clear,
        ..late
    };
    let table = corridor.schedule_services(east, exact).unwrap();
    assert!(matches!(table, ServiceTimetable::Sequential(_)));
    verify_service_timetable(&world, east, exact, &table).unwrap();
    let early = Train {
        ready: Tick::new(clear.get() - 1),
        ..late
    };
    let table = corridor.schedule_services(east, early).unwrap();
    assert!(matches!(table, ServiceTimetable::Meet(_)));
    verify_service_timetable(&world, east, early, &table).unwrap();
}

#[test]
fn sequential_verifier_rejects_bad_rears_overlapping_paths_and_disguised_siding_use() {
    let world = generate_topology("shortline-mini/v1", 42).unwrap();
    let corridor = Corridor::from_generated(&world).unwrap();
    let east = train(350_000, 0);
    let west = train(450_000, 10_800_000);
    let ServiceTimetable::Sequential(table) = corridor.schedule_services(east, west).unwrap()
    else {
        panic!("fixture is separated");
    };
    let mut damaged = table.clone();
    damaged.east[0].clear = damaged.east[0].exit;
    assert!(matches!(
        verify_service_timetable(&world, east, west, &ServiceTimetable::Sequential(damaged)),
        Err(VerificationError::RearClearance {
            direction: Direction::East,
            ..
        })
    ));

    let mut damaged = table.clone();
    for passage in &mut damaged.west {
        passage.enter = Tick::new(passage.enter.get() - west.ready.get());
        passage.exit = Tick::new(passage.exit.get() - west.ready.get());
        passage.clear = Tick::new(passage.clear.get() - west.ready.get());
    }
    let simultaneous = Train {
        ready: Tick::ZERO,
        ..west
    };
    assert!(
        matches!(
            verify_service_timetable(
                &world,
                east,
                simultaneous,
                &ServiceTimetable::Sequential(damaged)
            ),
            Err(VerificationError::TrackConflict { .. }),
        ),
        "a claimed sequential variant cannot suppress physical mutual exclusion"
    );

    let meet = corridor.schedule(east, simultaneous).unwrap();
    let disguised = ServiceTimetable::Sequential(SequentialTimetable {
        east: meet.east,
        west: meet.west,
    });
    assert!(
        matches!(
            verify_service_timetable(&world, east, simultaneous, &disguised),
            Err(VerificationError::NonMainline { .. }),
        ),
        "a passing path cannot be relabelled as a mainline-only run"
    );

    let mut damaged = table;
    damaged.east.remove(0);
    assert_eq!(
        verify_service_timetable(&world, east, west, &ServiceTimetable::Sequential(damaged)),
        Err(VerificationError::WrongEndpoints {
            direction: Direction::East
        }),
    );
}

#[test]
fn sequential_accounting_charges_both_actual_mainline_paths_without_siding_distance() {
    let world = generate_topology("shortline-mini/v1", 42).unwrap();
    let table = Corridor::from_generated(&world)
        .unwrap()
        .schedule_services(train(350_000, 0), train(450_000, 10_800_000))
        .unwrap();
    let east_mm: u64 = table.east().iter().map(|p| p.span.length().get()).sum();
    let west_mm: u64 = table.west().iter().map(|p| p.span.length().get()).sum();
    assert_eq!(east_mm, west_mm);
    let totals = table
        .totals_by_coverage(world.mileage_supports(1), Kg::new(100), Kg::new(200))
        .unwrap();
    assert_eq!(
        totals[&1].mass_distance,
        KgMm::new(i128::from(east_mm) * 300)
    );
    let cuts: Vec<_> = world
        .mileage_supports(1)
        .into_iter()
        .map(|(cut, _)| cut)
        .collect();
    assert_eq!(
        table
            .totals_by_support(&cuts, Kg::new(100), Kg::new(200))
            .unwrap()[&1]
            .mass_distance,
        totals[&1].mass_distance,
    );
    // The short line has no surveyed geography. Even an unknown state
    // must survive both accounting paths without a numeric sentinel.
    let key = frr_net_schema::opening::StateKey {
        country: "US",
        state: None,
    };
    let sections = world.mileage_supports(key);
    let classified = table
        .totals_by_coverage(sections.iter().copied(), Kg::new(100), Kg::new(200))
        .unwrap();
    assert_eq!(classified[&key], totals[&1]);
    let all: Vec<_> = sections.into_iter().map(|(cut, _)| cut).collect();
    let whole = table
        .totals_by_support(&all, Kg::new(100), Kg::new(200))
        .unwrap();
    assert_eq!(whole[&key].mass_distance, totals[&1].mass_distance);
    assert_eq!(whole[&key].route_length, totals[&1].track_length);
    eprintln!(
        "both scheduled services retain the unknown state key and the original exact gross exposure"
    );
}

#[test]
fn freight_services_reuse_the_pinned_force_model_before_selecting_a_no_meet_route() {
    let world = generate_topology("shortline-mini/v1", 42).unwrap();
    let model = ShortlinePerformance::load().unwrap();
    let east = FreightTrain {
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
    };
    let west = FreightTrain {
        length: Mm::new(450_000),
        ready: Tick::new(10_800_000),
        ..east
    };
    let result = schedule_freight_services(&world, &model, east, west).unwrap();
    assert!(matches!(result.timetable, ServiceTimetable::Sequential(_)));
    assert_eq!(result.east.train.speed_mm_per_s, 11_080);
    assert_eq!(result.east.gross_mass, Kg::new(2_760_000));
    assert_eq!(result.timetable.west()[0].enter, west.ready);
    let stalled = FreightTrain { notch: 0, ..west };
    assert_eq!(
        schedule_freight_services(&world, &model, east, stalled),
        Err(FreightMeetError::CannotSustainMovement(Direction::West)),
        "a disjoint route cannot admit a train that cannot move",
    );
}

#[test]
fn zero_length_zero_speed_and_tick_overflow_are_still_refused() {
    let corridor = single_track();
    assert_eq!(
        corridor.schedule_services(train(0, 0), train(100, 10_000)),
        Err(MeetError::InvalidTrain)
    );
    assert_eq!(
        corridor.schedule_services(
            Train {
                speed_mm_per_s: 0,
                ..train(100, 0)
            },
            train(100, 10_000),
        ),
        Err(MeetError::InvalidTrain)
    );
    assert_eq!(
        corridor.schedule_services(train(100, i64::MAX), train(100, 0)),
        Err(MeetError::Overflow)
    );
}
