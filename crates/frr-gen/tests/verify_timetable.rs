use frr_core::{ContentHash, quantity::Mm, time::Tick};
use frr_gen::{
    GeneratedTopology, generate_topology,
    movement::{
        corridor::{Corridor, Timetable, Train},
        verify::{Direction, VerificationError, verify_timetable},
    },
};
use frr_net_schema::{GeometryVersionId, LinkVersionRef, SpanRef, TrackSlot};

fn trains() -> (Train, Train) {
    (
        Train {
            length: Mm::new(350_000),
            ready: Tick::ZERO,
            speed_mm_per_s: 13_007,
        },
        Train {
            length: Mm::new(900_000),
            ready: Tick::ZERO,
            speed_mm_per_s: 9_991,
        },
    )
}

fn fixture() -> (GeneratedTopology, Train, Train, Timetable) {
    let world = generate_topology("shortline-mini/v1", 42).unwrap();
    let (east, west) = trains();
    let table = Corridor::from_generated(&world)
        .unwrap()
        .schedule(east, west)
        .unwrap();
    (world, east, west, table)
}

#[test]
fn accepts_both_directions_odd_rounding_and_tails_across_many_segments() {
    let (east, west) = trains();
    let pairs = [
        (east, west),
        (
            Train {
                ready: Tick::new(-1700),
                ..west
            },
            Train {
                ready: Tick::new(4200),
                ..east
            },
        ),
        (
            east,
            Train {
                length: Mm::new(35_000_000),
                ..west
            },
        ),
        (
            east,
            Train {
                length: east.length,
                ..west
            },
        ),
    ];
    for card in ["shortline-mini/v1", "shortline/v1"] {
        for seed in [0, 42, u64::MAX] {
            let topology = generate_topology(card, seed).unwrap();
            let corridor = Corridor::from_generated(&topology).unwrap();
            for (east, west) in pairs {
                let table = corridor.schedule(east, west).unwrap();
                verify_timetable(&topology, east, west, &table)
                    .unwrap_or_else(|err| panic!("{card} seed {seed}, {east:?}, {west:?}: {err}"));
            }
        }
    }
}

#[test]
fn rejects_incomplete_disconnected_and_impossible_direction_paths() {
    let (topology, east, west, table) = fixture();
    let mut damaged = table.clone();
    damaged.east.clear();
    assert_eq!(
        verify_timetable(&topology, east, west, &damaged),
        Err(VerificationError::EmptyPath {
            direction: Direction::East
        })
    );
    let mut damaged = table.clone();
    damaged.east.remove(0);
    assert_eq!(
        verify_timetable(&topology, east, west, &damaged),
        Err(VerificationError::WrongEndpoints {
            direction: Direction::East
        })
    );
    let mut damaged = table.clone();
    damaged.east.remove(1);
    assert!(matches!(
        verify_timetable(&topology, east, west, &damaged),
        Err(VerificationError::DisconnectedPath {
            direction: Direction::East,
            ..
        })
    ));
    let mut damaged = table.clone();
    damaged.east[1].to = damaged.east[1].from;
    assert!(matches!(
        verify_timetable(&topology, east, west, &damaged),
        Err(VerificationError::DirectionMismatch { .. })
    ));
}

#[test]
fn binds_link_geometry_track_and_full_span_to_network() {
    let (topology, east, west, table) = fixture();
    let original = table.east[0].span;
    let foreign = generate_topology("shortline-mini/v1", 43)
        .unwrap()
        .graph
        .spans()[0];
    let revision = LinkVersionRef {
        geometry_version: GeometryVersionId::new(ContentHash::hash(b"unbound revision")),
        ..original.link()
    };
    let variants = [
        foreign,
        SpanRef::linear(revision, Mm::ZERO, original.length(), original.track()).unwrap(),
        SpanRef::linear(
            original.link(),
            Mm::ZERO,
            original.length(),
            TrackSlot::Main(99),
        )
        .unwrap(),
        SpanRef::linear(
            original.link(),
            Mm::ZERO,
            Mm::new(original.length().get() - 1),
            original.track(),
        )
        .unwrap(),
    ];
    for span in variants {
        let mut damaged = table.clone();
        damaged.east[0].span = span;
        assert!(matches!(
            verify_timetable(&topology, east, west, &damaged),
            Err(VerificationError::UnknownLink { .. } | VerificationError::SpanMismatch { .. })
        ));
    }
    let mut damaged_network = topology.clone();
    damaged_network.links[0].length = Mm::new(damaged_network.links[0].length.get() + 1);
    assert!(matches!(
        verify_timetable(&damaged_network, east, west, &table),
        Err(VerificationError::InvalidNetwork { .. })
    ));
}

#[test]
fn rejects_early_departure_excessive_speed_and_time_reversal() {
    let (topology, east, west, table) = fixture();
    let mut damaged = table.clone();
    damaged.east[0].enter = Tick::new(east.ready.get() - 1);
    assert_eq!(
        verify_timetable(&topology, east, west, &damaged),
        Err(VerificationError::BeforeReady {
            direction: Direction::East
        })
    );
    let mut damaged = table.clone();
    damaged.east[0].exit = Tick::new(damaged.east[0].exit.get() - 1);
    assert!(matches!(
        verify_timetable(&topology, east, west, &damaged),
        Err(VerificationError::TravelTime {
            direction: Direction::East,
            passage: 0,
            ..
        })
    ));
    let mut damaged = table.clone();
    damaged.east[1].enter = Tick::new(damaged.east[0].exit.get() - 1);
    assert!(matches!(
        verify_timetable(&topology, east, west, &damaged),
        Err(VerificationError::TimeOrder { .. })
    ));
}

#[test]
fn rear_clearance_includes_downstream_holds_and_rejects_padding() {
    let (topology, east, west, table) = fixture();
    let mut damaged = table.clone();
    damaged.west[0].clear = damaged.west[0].exit;
    assert!(matches!(
        verify_timetable(&topology, east, west, &damaged),
        Err(VerificationError::RearClearance {
            direction: Direction::West,
            passage: 0,
            ..
        })
    ));
    let mut damaged = table.clone();
    damaged.east[0].clear = Tick::new(damaged.east[0].clear.get() + 1);
    assert!(matches!(
        verify_timetable(&topology, east, west, &damaged),
        Err(VerificationError::RearClearance {
            direction: Direction::East,
            passage: 0,
            ..
        })
    ));

    let mut checked_hold = false;
    for (is_east, path) in [(true, &table.east), (false, &table.west)] {
        if let Some(i) = path
            .windows(2)
            .position(|pair| pair[0].exit < pair[1].enter)
        {
            let mut damaged = table.clone();
            let delay = path[i + 1].enter.get() - path[i].exit.get();
            let damaged_path = if is_east {
                &mut damaged.east
            } else {
                &mut damaged.west
            };
            damaged_path[i].clear = Tick::new(path[i].clear.get() - delay);
            assert!(matches!(
                verify_timetable(&topology, east, west, &damaged),
                Err(VerificationError::RearClearance { .. })
            ));
            checked_hold = true;
        }
    }
    assert!(
        checked_hold,
        "fixture must exercise a rear blocked by the head's hold"
    );
}

#[test]
fn valid_individual_trajectories_cannot_overlap_on_a_shared_track() {
    let (topology, east, west, mut table) = fixture();
    let first = table.east[0];
    let opposing = table.west.iter().find(|p| p.span == first.span).unwrap();
    let shift = opposing.enter.get() - first.enter.get();
    assert!(shift > 0);
    for passage in &mut table.east {
        passage.enter = Tick::new(passage.enter.get() + shift);
        passage.exit = Tick::new(passage.exit.get() + shift);
        passage.clear = Tick::new(passage.clear.get() + shift);
    }
    assert!(matches!(
        verify_timetable(&topology, east, west, &table),
        Err(VerificationError::TrackConflict { .. })
    ));
}

#[test]
fn siding_identity_assignment_and_consist_fit_are_checked() {
    let (topology, east, west, table) = fixture();
    let mut damaged = table.clone();
    damaged.siding = damaged.east[0].span.link().link;
    assert!(matches!(
        verify_timetable(&topology, east, west, &damaged),
        Err(VerificationError::InvalidSiding { .. })
    ));
    let siding = table
        .east
        .iter()
        .find(|p| p.span.link().link == table.siding)
        .unwrap();
    let oversized = Train {
        length: Mm::new(siding.span.length().get() + 1),
        ..east
    };
    assert!(matches!(
        verify_timetable(&topology, oversized, west, &table),
        Err(VerificationError::SidingCapacity {
            direction: Direction::East,
            ..
        })
    ));

    let mut missing = table.clone();
    // Calling the same physical path the through route cannot conceal its siding use.
    missing.east_uses_siding = false;
    let small_west = Train {
        length: east.length,
        ..west
    };
    assert_eq!(
        verify_timetable(&topology, east, small_west, &missing),
        Err(VerificationError::SidingAssignment {
            direction: Direction::East
        })
    );
}

#[test]
fn invalid_train_is_refused_before_arithmetic() {
    let (topology, east, west, table) = fixture();
    for train in [
        Train {
            speed_mm_per_s: 0,
            ..east
        },
        Train {
            length: Mm::ZERO,
            ..east
        },
    ] {
        assert_eq!(
            verify_timetable(&topology, train, west, &table),
            Err(VerificationError::InvalidTrain {
                direction: Direction::East
            })
        );
    }
}
