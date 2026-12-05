use frr_core::{
    ContentHash,
    key::{Sha256, SnapshotId},
    quantity::Mm,
    time::Tick,
};
use frr_gen::{
    generate_topology,
    movement::{
        admission::{AdmissionError, RouteCalendar, RouteResource},
        corridor::Passage,
        freight::{FreightTrain, schedule_freight_route, schedule_freight_services},
    },
    performance::{Makeup, RailCondition, ShortlinePerformance},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};

fn passage(from: u64, to: u64, enter: i64, exit: i64, clear: i64) -> Passage {
    let from = AnchorId::new(u128::from(from));
    let to = AnchorId::new(u128::from(to));
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([62; 32])),
        from,
        to,
        0,
        Mm::ZERO,
        Mm::new(1_000),
    )
    .unwrap();
    let link = LinkIdRegistry::default().mint(&birth).unwrap();
    Passage {
        span: SpanRef::linear(
            LinkVersionRef {
                link,
                geometry_version: GeometryVersionId::new(ContentHash::hash(b"route-slot fixture")),
            },
            Mm::ZERO,
            Mm::new(1_000),
            TrackSlot::Main(1),
        )
        .unwrap(),
        from,
        to,
        enter: Tick::new(enter),
        exit: Tick::new(exit),
        clear: Tick::new(clear),
    }
}

fn shifted(path: &[Passage], delay: i64) -> Vec<Passage> {
    path.iter()
        .map(|p| Passage {
            enter: Tick::new(p.enter.get() + delay),
            exit: Tick::new(p.exit.get() + delay),
            clear: Tick::new(p.clear.get() + delay),
            ..*p
        })
        .collect()
}

// Independent interval enumeration, deliberately sharing no calendar helpers
// or forbidden-departure formula with the implementation.
fn overlaps(a: (Tick, Tick), b: (Tick, Tick)) -> bool {
    a.0 < b.1 && b.0 < a.1
}

fn clashes(a: &[Passage], b: &[Passage]) -> bool {
    let tracks = a.iter().any(|x| {
        b.iter().any(|y| {
            x.span.link().link == y.span.link().link
                && x.span.track() == y.span.track()
                && overlaps((x.enter, x.clear), (y.enter, y.clear))
        })
    });
    let turnouts = a.windows(2).any(|x| {
        b.windows(2).any(|y| {
            x[0].to == y[0].to && overlaps((x[1].enter, x[0].clear), (y[1].enter, y[0].clear))
        })
    });
    tracks || turnouts
}

#[test]
fn waits_for_rear_clearance_and_reuses_the_release_tick() {
    let fixed = [passage(1, 2, 0, 10, 20)];
    let candidate = [passage(2, 1, 10, 20, 30)];
    let mut calendar = RouteCalendar::default();
    calendar.reserve(&fixed).unwrap();
    let result = calendar.admit(&candidate, Tick::new(10)).unwrap();
    assert_eq!(
        result.departure,
        Tick::new(20),
        "head exit does not free the track"
    );
    assert_eq!(result.delay_ms, 10);
    assert_eq!(result.passages, shifted(&candidate, 10));
    assert!(
        !clashes(&result.passages, &fixed),
        "release precedes entry at tick 20"
    );
    assert!(
        clashes(&shifted(&candidate, 9), &fixed),
        "one earlier tick is infeasible"
    );
}

#[test]
fn repeated_previews_preserve_the_calendar_and_match_committed_admission() {
    let fixed = [passage(1, 2, 0, 10, 20)];
    let candidate = [passage(2, 1, 5, 15, 25), passage(1, 3, 15, 25, 35)];
    let mut calendar = RouteCalendar::default();
    calendar.reserve(&fixed).unwrap();
    let before = calendar.clone();
    let before_digest = calendar.digest();

    let proposal = calendar.preview(&candidate, Tick::new(5)).unwrap();
    assert_eq!(proposal.departure, Tick::new(20));
    assert_eq!(proposal.delay_ms, 15);
    assert_eq!(proposal.passages, shifted(&candidate, 15));
    assert!(!clashes(&proposal.passages, &fixed));
    for _ in 0..3 {
        assert_eq!(
            calendar.preview(&candidate, Tick::new(5)).unwrap(),
            proposal,
            "repeated power/track negotiation must see the same unspent slot and input digest"
        );
        assert_eq!(calendar, before, "preview cannot reserve any resource");
        assert_eq!(calendar.digest(), before_digest);
    }

    assert_eq!(
        calendar.admit(&candidate, Tick::new(5)).unwrap(),
        proposal,
        "unchanged calendar must commit the exact preview, including its input binding"
    );
    assert_ne!(calendar.digest(), before_digest);
    assert!(
        matches!(
            calendar.reserve(&proposal.passages),
            Err(AdmissionError::Conflict { .. })
        ),
        "admit must actually reserve the previewed occupation"
    );
}

#[test]
fn discarded_joint_resource_candidate_leaves_its_track_and_turnout_slot_available() {
    let fixed = [passage(6, 9, 0, 10, 20), passage(9, 7, 10, 20, 30)];
    let candidate = [passage(1, 9, 0, 10, 15), passage(9, 2, 10, 20, 25)];
    let mut calendar = RouteCalendar::default();
    calendar.reserve(&fixed).unwrap();
    let before = calendar.clone();
    let first = calendar.preview(&candidate, Tick::ZERO).unwrap();
    assert_eq!(first.departure, Tick::new(10));

    // The first slot cannot be used by this train's other resources. Only the
    // later, jointly feasible proposal is committed to the track calendar.
    let accepted = calendar.preview(&candidate, Tick::new(50)).unwrap();
    assert_eq!(accepted.departure, Tick::new(50));
    assert_eq!(calendar, before, "discarding a proposal needs no rollback");
    assert_eq!(calendar.digest(), before.digest());
    calendar.reserve(&accepted.passages).unwrap();

    let following = calendar.admit(&candidate, Tick::ZERO).unwrap();
    assert_eq!(
        following.departure, first.departure,
        "another train can use the discarded candidate's earlier slot"
    );
    assert_eq!(following.passages, first.passages);
    assert!(!clashes(&following.passages, &fixed));
    assert!(!clashes(&following.passages, &accepted.passages));
}

#[test]
fn stale_preview_is_rechecked_against_new_track_reservations_atomically() {
    let candidate = [passage(1, 2, 0, 10, 15), passage(2, 3, 10, 20, 25)];
    let mut calendar = RouteCalendar::default();
    let stale = calendar.preview(&candidate, Tick::ZERO).unwrap();
    assert_eq!(stale.departure, Tick::ZERO);

    let intervening = [candidate[1]];
    calendar.reserve(&intervening).unwrap();
    let before = calendar.clone();
    assert!(matches!(
        calendar.reserve(&stale.passages),
        Err(AdmissionError::Conflict {
            resource: RouteResource::Track { link, track },
            ..
        }) if link == candidate[1].span.link().link && track == candidate[1].span.track()
    ));
    assert_eq!(calendar, before, "a proposal is not reservation authority");
    assert_eq!(calendar.digest(), before.digest());

    let refreshed = calendar.preview(&candidate, Tick::ZERO).unwrap();
    assert_eq!(refreshed.departure, Tick::new(15));
    assert_ne!(refreshed.input, stale.input);
    assert!(!clashes(&refreshed.passages, &intervening));
    assert!(clashes(&shifted(&candidate, 14), &intervening));
    calendar.reserve(&candidate[..1]).unwrap();
    assert!(
        !clashes(&candidate[..1], &refreshed.passages),
        "failed final reservation must not leak the initially free first track"
    );
}

#[test]
fn stale_preview_is_rechecked_against_new_turnout_reservations() {
    let candidate = [passage(1, 9, 0, 10, 15), passage(9, 2, 10, 20, 25)];
    let intervening = [passage(6, 9, 0, 10, 20), passage(9, 7, 10, 20, 30)];
    let mut calendar = RouteCalendar::default();
    let stale = calendar.preview(&candidate, Tick::ZERO).unwrap();
    calendar.reserve(&intervening).unwrap();
    let before = calendar.clone();

    assert!(matches!(
        calendar.reserve(&stale.passages),
        Err(AdmissionError::Conflict {
            resource: RouteResource::Turnout(anchor),
            ..
        }) if anchor == AnchorId::new(9)
    ));
    assert_eq!(calendar, before);
    assert_eq!(calendar.digest(), before.digest());
    let refreshed = calendar.admit(&candidate, Tick::ZERO).unwrap();
    assert_eq!(refreshed.departure, Tick::new(10));
    assert_ne!(refreshed.input, stale.input);
    assert!(!clashes(&refreshed.passages, &intervening));
    assert!(clashes(&shifted(&candidate, 9), &intervening));
}

#[test]
fn finds_a_gap_before_future_traffic_and_follows_conflicts_on_later_links() {
    let future = [passage(1, 2, 100, 110, 120)];
    let candidate = [passage(1, 2, 0, 10, 20)];
    for (not_before, expected) in [(80, 80), (81, 120)] {
        let mut calendar = RouteCalendar::default();
        calendar.reserve(&future).unwrap();
        assert_eq!(
            calendar
                .admit(&candidate, Tick::new(not_before))
                .unwrap()
                .departure,
            Tick::new(expected),
            "earliest slot must fit the complete rear occupation"
        );
    }
    let a = [passage(1, 2, 0, 3, 7)];
    let b = [passage(2, 3, 18, 22, 30)];
    let candidate = [passage(1, 2, 0, 5, 9), passage(2, 3, 5, 10, 14)];
    let mut calendar = RouteCalendar::default();
    calendar.reserve(&a).unwrap();
    calendar.reserve(&b).unwrap();
    let result = calendar.admit(&candidate, Tick::ZERO).unwrap();
    assert_eq!(
        result.delay_ms, 25,
        "clearing the first conflict exposes the next one"
    );
    assert_eq!(result.passages, shifted(&candidate, 25));
    assert!(!clashes(&result.passages, &a) && !clashes(&result.passages, &b));
    assert!(clashes(&shifted(&candidate, 24), &b));
}

#[test]
fn shared_turnout_delays_routes_whose_tracks_are_disjoint() {
    let fixed = [passage(1, 9, 0, 10, 18), passage(9, 2, 10, 20, 28)];
    let candidate = [passage(3, 9, 0, 10, 15), passage(9, 4, 10, 20, 25)];
    assert!(
        candidate
            .iter()
            .all(|p| fixed.iter().all(|f| p.span != f.span))
    );
    let mut calendar = RouteCalendar::default();
    calendar.reserve(&fixed).unwrap();
    let before = calendar.clone();
    assert!(matches!(calendar.reserve(&candidate),
        Err(AdmissionError::Conflict { resource: RouteResource::Turnout(anchor), .. })
            if anchor == AnchorId::new(9)));
    assert_eq!(calendar, before, "failed turnout reservation is atomic");
    let admitted = calendar.admit(&candidate, Tick::ZERO).unwrap();
    assert_eq!(admitted.delay_ms, 8);
    assert_eq!(admitted.passages[1].enter, fixed[0].clear);
    assert!(!clashes(&admitted.passages, &fixed));
    assert!(clashes(&shifted(&candidate, 7), &fixed));
}

#[test]
fn source_order_is_canonical_and_failed_reservations_leave_no_partial_resources() {
    let a = [passage(1, 2, 0, 10, 20)];
    let b = [passage(3, 4, 30, 40, 50)];
    let mut left = RouteCalendar::default();
    let mut right = RouteCalendar::default();
    for p in [&a, &b] {
        left.reserve(p).unwrap();
    }
    for p in [&b, &a] {
        right.reserve(p).unwrap();
    }
    assert_eq!(left.digest(), right.digest());
    let candidate = [passage(2, 1, 0, 3, 5)];
    assert_eq!(
        left.admit(&candidate, Tick::ZERO).unwrap(),
        right.admit(&candidate, Tick::ZERO).unwrap(),
        "a declaration permutation cannot change departure or input binding"
    );
    assert_eq!(left, right);

    let mut calendar = RouteCalendar::default();
    let fixed = [passage(2, 3, 0, 10, 20)];
    calendar.reserve(&fixed).unwrap();
    let before = calendar.clone();
    let partly_new = [passage(1, 2, 0, 5, 8), passage(2, 3, 5, 15, 25)];
    assert!(matches!(
        calendar.reserve(&partly_new),
        Err(AdmissionError::Conflict { .. })
    ));
    assert_eq!(
        calendar, before,
        "new first track must not leak into failed reservation"
    );
    assert_eq!(calendar.digest(), before.digest());
    calendar.reserve(&partly_new[..1]).unwrap();
}

#[test]
fn repeated_physical_track_under_different_endpoint_labels_is_rejected_atomically() {
    let a = passage(1, 2, 0, 5, 10);
    let mut b = passage(2, 3, 5, 10, 15);
    b.span = a.span;
    let malformed = [a, b];
    let mut calendar = RouteCalendar::default();
    let before = calendar.clone();
    for outcome in [
        calendar.reserve(&malformed),
        calendar.admit(&malformed, Tick::ZERO).map(|_| ()),
    ] {
        assert_eq!(
            outcome,
            Err(AdmissionError::TrackMismatch {
                link: a.span.link().link,
                track: a.span.track(),
            }),
            "one physical track cannot acquire distinct endpoint labels in one path"
        );
    }
    assert_eq!(calendar, before);
    assert_eq!(calendar.digest(), before.digest());
}

#[test]
fn changed_geometry_invalid_chronology_and_overflow_are_atomic() {
    let fixed = [passage(1, 2, 0, 10, 20)];
    let mut calendar = RouteCalendar::default();
    calendar.reserve(&fixed).unwrap();
    let before = calendar.clone();
    let mut revised = fixed[0];
    revised.span = SpanRef::linear(
        LinkVersionRef {
            geometry_version: GeometryVersionId::new(ContentHash::hash(b"different geometry")),
            ..revised.span.link()
        },
        Mm::ZERO,
        revised.span.length(),
        revised.span.track(),
    )
    .unwrap();
    assert_eq!(
        calendar.admit(&[revised], Tick::ZERO),
        Err(AdmissionError::GeometryMismatch(revised.span.link().link))
    );
    assert_eq!(calendar.reserve(&[]), Err(AdmissionError::EmptyRoute));
    let disconnected = [passage(4, 5, 0, 5, 10), passage(6, 7, 5, 10, 15)];
    assert!(matches!(
        calendar.reserve(&disconnected),
        Err(AdmissionError::InvalidPassage { .. })
    ));
    let clears_before_head_moves = [passage(4, 5, 0, 5, 10), passage(5, 6, 10, 15, 20)];
    assert!(matches!(
        calendar.reserve(&clears_before_head_moves),
        Err(AdmissionError::InvalidPassage { .. })
    ));
    assert_eq!(calendar, before);

    let end = i64::MAX;
    let mut calendar = RouteCalendar::default();
    calendar
        .reserve(&[passage(1, 2, end - 10, end - 5, end)])
        .unwrap();
    let before = calendar.clone();
    assert_eq!(
        calendar.admit(&[passage(1, 2, 0, 1, 2)], Tick::new(end - 11)),
        Err(AdmissionError::Overflow),
        "the only free departure has no representable rear release"
    );
    assert_eq!(calendar, before);

    let mut calendar = RouteCalendar::default();
    let earliest = i64::MIN;
    let result = calendar
        .admit(
            &[passage(1, 2, earliest, earliest + 1, earliest + 2)],
            Tick::new(end - 2),
        )
        .unwrap();
    assert_eq!(result.departure, Tick::new(end - 2));
    assert_eq!(
        result.delay_ms,
        u64::MAX - 2,
        "wide delay must not overflow signed subtraction"
    );
    assert_eq!(result.passages[0].clear, Tick::new(end));
}

#[test]
fn admission_matches_independent_small_departure_enumerator() {
    let candidates = [
        vec![passage(1, 2, -2, 0, 3), passage(2, 3, 0, 2, 5)],
        vec![passage(3, 2, -2, 0, 3), passage(2, 1, 0, 2, 5)],
        vec![passage(4, 2, -2, 0, 3), passage(2, 5, 0, 2, 5)],
    ];
    let mut cases = 0;
    for a in -3..=5 {
        for b in 3..=9 {
            let fixed = [
                vec![passage(1, 2, a, a + 2, a + 5)],
                vec![passage(2, 3, b, b + 2, b + 6)],
                vec![passage(6, 2, 1, 4, 7), passage(2, 7, 4, 8, 11)],
            ];
            let mut base = RouteCalendar::default();
            for path in &fixed {
                base.reserve(path).unwrap();
            }
            for candidate in &candidates {
                for not_before in -3..=12 {
                    let expected = (0..80)
                        .find(|&delay| {
                            let shifted = shifted(candidate, delay);
                            shifted[0].enter >= Tick::new(not_before)
                                && fixed.iter().all(|path| !clashes(&shifted, path))
                        })
                        .expect("finite fixture always has a late empty slot");
                    let result = base
                        .clone()
                        .admit(candidate, Tick::new(not_before))
                        .unwrap();
                    assert_eq!(
                        result.delay_ms, expected as u64,
                        "earliest feasible departure differs: a={a}, b={b}, not_before={not_before}, candidate={candidate:?}"
                    );
                    assert_eq!(result.passages, shifted(candidate, expected));
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(
        cases, 3024,
        "fixed exhaustive denominator includes both directions and crossing-only routes"
    );
}

#[test]
fn generated_meet_is_preserved_and_onward_motion_matches_recomputation() {
    let world = generate_topology("shortline-mini/v1", 42).unwrap();
    let model = ShortlinePerformance::load().unwrap();
    let train = FreightTrain {
        makeup: Makeup {
            loaded_cars: 12,
            empty_cars: 0,
            locomotives: 2,
            powered_locomotives: 2,
        },
        length: Mm::new(250_000),
        ready: Tick::ZERO,
        speed_limit_mm_s: 12_000,
        notch: 8,
        rail: RailCondition::Dry,
        ruling_grade_ppm: 12_000,
    };
    let services = schedule_freight_services(
        &world,
        &model,
        train,
        FreightTrain {
            length: Mm::new(350_000),
            ..train
        },
    )
    .unwrap();
    let mut calendar = RouteCalendar::default();
    calendar.reserve(services.timetable.east()).unwrap();
    calendar.reserve(services.timetable.west()).unwrap();
    let route =
        schedule_freight_route(&world, &model, world.interchange, world.customers[0], train)
            .unwrap();
    let result = calendar.admit(&route.passages, Tick::ZERO).unwrap();
    assert!(
        result.delay_ms > 0,
        "onward train competes with incoming corridor traffic"
    );
    let recomputed = schedule_freight_route(
        &world,
        &model,
        world.interchange,
        world.customers[0],
        FreightTrain {
            ready: result.departure,
            ..train
        },
    )
    .unwrap();
    assert_eq!(
        result.passages, recomputed.passages,
        "all force-checked timing survives origin hold"
    );
    assert_eq!(route.setup.gross_mass, recomputed.setup.gross_mass);
    assert_eq!(
        route.setup.train.speed_mm_per_s,
        recomputed.setup.train.speed_mm_per_s
    );
    assert!(!clashes(&result.passages, services.timetable.east()));
    assert!(!clashes(&result.passages, services.timetable.west()));
    assert_ne!(
        route.input, result.input,
        "admission binds the actual calendar and shifted times"
    );
}
