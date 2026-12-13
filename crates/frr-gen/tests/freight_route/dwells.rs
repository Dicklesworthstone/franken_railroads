use super::{fixture, train};
use frr_core::{quantity::Mm, time::Tick};
use frr_gen::{
    movement::{
        admission::{AdmissionError, RouteCalendar},
        corridor::{Corridor, MeetError, Passage, RouteDwell, Train},
        freight::{
            FreightRouteError, FreightTrain, schedule_freight_route,
            schedule_freight_route_with_dwells,
        },
    },
    performance::ShortlinePerformance,
};
use frr_net_schema::AnchorId;

fn dwell(at: u128, duration_ms: u64) -> RouteDwell {
    RouteDwell {
        at: AnchorId::new(at),
        duration_ms,
    }
}

fn times(rows: &[Passage]) -> Vec<(i64, i64, i64)> {
    rows.iter()
        .map(|row| (row.enter.get(), row.exit.get(), row.clear.get()))
        .collect()
}

#[test]
fn explicit_stops_keep_the_long_rear_occupied_and_delay_conflicting_traffic() {
    let world = fixture(&[(0, 1, 1000), (1, 2, 900), (2, 3, 1000)]);
    let model = ShortlinePerformance::load().unwrap();
    let supplied = FreightTrain {
        length: Mm::new(1500),
        ready: Tick::ZERO,
        speed_limit_mm_s: 1000,
        ruling_grade_ppm: 0,
        ..train()
    };
    let dwells = [dwell(1, 500), dwell(2, 700)];
    let route = schedule_freight_route_with_dwells(
        &world,
        &model,
        world.yard,
        world.interchange,
        supplied,
        &dwells,
    )
    .unwrap();
    assert_eq!(route.setup.train.speed_mm_per_s, 1000);
    assert_eq!(
        times(&route.passages),
        [(0, 1000, 3700), (1500, 2400, 4600), (3100, 4100, 5600)],
        "the rear occupies both approach links through the second stop",
    );
    assert_eq!(route.distance_mm, 2900);
    assert!(route.passages[0].clear > route.passages[2].enter);
    let reordered = schedule_freight_route_with_dwells(
        &world,
        &model,
        world.yard,
        world.interchange,
        supplied,
        &[dwells[1], dwells[0]],
    )
    .unwrap();
    assert_eq!(
        route, reordered,
        "dwell array order is not a distinct physical program"
    );

    let opponent = Corridor::new(&world.graph, AnchorId::new(1), &route.links[..1], &[])
        .unwrap()
        .schedule_one(Train {
            length: Mm::new(100),
            ready: Tick::new(1200),
            speed_mm_per_s: 1000,
        })
        .unwrap();
    let mut calendar = RouteCalendar::default();
    calendar.reserve(&route.passages).unwrap();
    let before = calendar.clone();
    assert!(matches!(
        calendar.reserve(&opponent),
        Err(AdmissionError::Conflict { .. })
    ));
    assert_eq!(
        calendar, before,
        "a conflicting route spends no reservation"
    );
    let admitted = calendar.admit(&opponent, Tick::new(1200)).unwrap();
    assert_eq!(admitted.departure, Tick::new(3700));
    assert_eq!(times(&admitted.passages), [(3700, 4700, 4800)]);
    eprintln!(
        "two explicit stops retain the 1500mm tail across several links; opposing traffic enters only at actual rear clearance"
    );
}

#[test]
fn exact_boundary_rear_clearance_precedes_the_downstream_dwell() {
    let world = fixture(&[(0, 1, 1000), (1, 2, 900), (2, 3, 1000)]);
    let model = ShortlinePerformance::load().unwrap();
    let supplied = FreightTrain {
        length: Mm::new(900),
        ready: Tick::ZERO,
        speed_limit_mm_s: 1000,
        ruling_grade_ppm: 0,
        ..train()
    };
    let route = schedule_freight_route_with_dwells(
        &world,
        &model,
        world.yard,
        world.interchange,
        supplied,
        &[dwell(1, 500), dwell(2, 700)],
    )
    .unwrap();
    assert_eq!(
        times(&route.passages),
        [(0, 1000, 2400), (1500, 2400, 4000), (3100, 4100, 5000)]
    );
    assert_eq!(route.passages[0].clear, route.passages[1].exit);
    assert!(route.passages[0].clear < route.passages[2].enter);

    let reverse = schedule_freight_route_with_dwells(
        &world,
        &model,
        world.interchange,
        world.yard,
        FreightTrain {
            length: Mm::new(1500),
            ..supplied
        },
        &[dwell(1, 500), dwell(2, 300)],
    )
    .unwrap();
    assert_eq!(
        times(&reverse.passages),
        [(0, 1000, 3300), (1300, 2200, 4200), (2700, 3700, 5200)]
    );
    assert_eq!(reverse.passages[0].from, world.interchange);
    assert_eq!(reverse.passages.last().unwrap().to, world.yard);
    eprintln!(
        "exact endpoint clearance uses arrival before dwell; reverse travel retains the same physical distance rule"
    );
}

#[test]
fn dwell_clearance_preserves_per_link_rounding_for_fractional_travel() {
    let world = fixture(&[(0, 1, 1001), (1, 2, 1001), (2, 3, 1001)]);
    let model = ShortlinePerformance::load().unwrap();
    let route = schedule_freight_route_with_dwells(
        &world,
        &model,
        world.yard,
        world.interchange,
        FreightTrain {
            length: Mm::new(1501),
            ready: Tick::new(100),
            speed_limit_mm_s: 3000,
            ruling_grade_ppm: 0,
            ..train()
        },
        &[dwell(1, 500), dwell(2, 700)],
    )
    .unwrap();
    assert_eq!(
        times(&route.passages),
        [(100, 434, 2135), (934, 1268, 2469), (1968, 2302, 2803)],
        "334ms per full link and 167ms for the 500mm partial link remain separate roundings",
    );
    eprintln!("explicit stops do not collapse per-link rounding or shorten the terminal runout");
}

#[test]
fn invalid_stops_and_overflow_refuse_and_empty_input_preserves_original_identity() {
    let world = fixture(&[(0, 1, 1000), (1, 2, 900), (2, 3, 1000)]);
    let model = ShortlinePerformance::load().unwrap();
    let supplied = FreightTrain {
        length: Mm::new(1500),
        ready: Tick::ZERO,
        speed_limit_mm_s: 1000,
        ruling_grade_ppm: 0,
        ..train()
    };
    let run = |train, dwells: &[RouteDwell]| {
        schedule_freight_route_with_dwells(
            &world,
            &model,
            world.yard,
            world.interchange,
            train,
            dwells,
        )
    };
    let original =
        schedule_freight_route(&world, &model, world.yard, world.interchange, supplied).unwrap();
    assert_eq!(run(supplied, &[]).unwrap(), original);
    for invalid in [
        vec![dwell(0, 1)],
        vec![dwell(3, 1)],
        vec![dwell(99, 1)],
        vec![dwell(1, 0)],
        vec![dwell(1, 1), dwell(1, 2)],
    ] {
        assert!(matches!(
            run(supplied, &invalid),
            Err(FreightRouteError::Motion(MeetError::InvalidDwell { .. }))
        ));
    }
    assert!(matches!(
        run(supplied, &[dwell(1, u64::MAX)]),
        Err(FreightRouteError::Motion(MeetError::Overflow))
    ));
    let near_end = FreightTrain {
        ready: Tick::new(i64::MAX - 5000),
        ..supplied
    };
    assert!(run(near_end, &[]).is_ok());
    assert!(
        matches!(
            run(near_end, &[dwell(1, 1000)]),
            Err(FreightRouteError::Motion(MeetError::Overflow))
        ),
        "rear runout overflow cannot be hidden by representable head travel"
    );
    let one = run(supplied, &[dwell(1, 500)]).unwrap();
    let changed = run(supplied, &[dwell(1, 501)]).unwrap();
    assert_ne!(one.input, original.input);
    assert_ne!(one.input, changed.input);
    eprintln!(
        "stop anchors, positive durations, uniqueness and every clock are checked; empty stops preserve the original route and digest"
    );
}
