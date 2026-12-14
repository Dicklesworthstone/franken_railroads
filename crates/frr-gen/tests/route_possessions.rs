//! Maintenance protection shares actual track and turnout capacity with trains.
use frr_core::{
    ContentHash,
    key::{Sha256, SnapshotId},
    quantity::Mm,
    time::Tick,
};
use frr_gen::movement::{
    admission::{AdmissionError, ProtectedTrack, RouteCalendar, RouteResource},
    corridor::Passage,
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};

fn passage(from: u64, to: u64, enter: i64, exit: i64, clear: i64) -> Passage {
    let from = AnchorId::new(u128::from(from));
    let to = AnchorId::new(u128::from(to));
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([73; 32])),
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
                geometry_version: GeometryVersionId::new(ContentHash::hash(
                    b"route-possession fixture",
                )),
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

fn protected(passage: Passage) -> ProtectedTrack {
    ProtectedTrack {
        span: passage.span,
        from: passage.from,
        to: passage.to,
    }
}

fn reversed(track: ProtectedTrack) -> ProtectedTrack {
    ProtectedTrack {
        from: track.to,
        to: track.from,
        ..track
    }
}

fn shifted(path: &[Passage], delay: i64) -> Vec<Passage> {
    path.iter()
        .map(|passage| Passage {
            enter: Tick::new(passage.enter.get() + delay),
            exit: Tick::new(passage.exit.get() + delay),
            clear: Tick::new(passage.clear.get() + delay),
            ..*passage
        })
        .collect()
}

fn rejected(
    calendar: &mut RouteCalendar,
    tracks: &[ProtectedTrack],
    start: i64,
    end: i64,
) -> AdmissionError {
    let before = calendar.clone();
    let error = calendar
        .protect(tracks, Tick::new(start), Tick::new(end))
        .expect_err("invalid protection must be refused");
    assert_eq!(
        *calendar, before,
        "refusal changed track, turnout or geometry state"
    );
    assert_eq!(calendar.digest(), before.digest());
    error
}

#[test]
fn late_release_delays_the_whole_route_without_changing_its_motion() {
    let route = [passage(1, 2, 110, 120, 125), passage(2, 3, 120, 130, 135)];
    let track = protected(route[0]);
    let mut advertised = RouteCalendar::default();
    advertised
        .protect(&[track], Tick::new(100), Tick::new(150))
        .unwrap();
    let original = advertised.preview(&route, Tick::new(110)).unwrap();
    assert_eq!(original.departure, Tick::new(150));

    // The adapter supplies actual protection through release. The advertised
    // end cannot free the track during the overrun.
    let mut actual = RouteCalendar::default();
    actual
        .protect(&[track], Tick::new(100), Tick::new(190))
        .unwrap();
    let before = actual.clone();
    let proposal = actual.preview(&route, Tick::new(110)).unwrap();
    assert_eq!(actual, before, "negotiating a hold cannot spend capacity");
    assert_eq!(proposal.departure, Tick::new(190));
    assert_eq!(proposal.delay_ms, 80);
    assert_eq!(proposal.passages, shifted(&route, 80));
    assert_ne!(proposal.input, original.input);
    assert!(matches!(
        actual.reserve(&shifted(&route, 79)),
        Err(AdmissionError::Conflict {
            resource: RouteResource::Track { .. },
            ..
        })
    ));
    assert_eq!(
        actual, before,
        "one-tick-early entry must leave no reservation"
    );
    assert_eq!(actual.admit(&route, Tick::new(110)).unwrap(), proposal);
    eprintln!(
        "release at 190 extends a promised 150 release; all motion intervals shift together by 80 milliseconds"
    );
}

#[test]
fn both_protected_endpoints_hold_adjacent_routes_without_sharing_a_track() {
    let work = protected(passage(8, 9, 0, 10, 20));
    let mut protected_calendar = RouteCalendar::default();
    protected_calendar
        .protect(&[work], Tick::ZERO, Tick::new(50))
        .unwrap();
    for anchor in [8, 9] {
        let route = [
            passage(1, anchor, 10, 20, 25),
            passage(anchor, 2, 20, 30, 35),
        ];
        assert!(
            route
                .iter()
                .all(|row| row.span.link().link != work.span.link().link)
        );
        let mut calendar = protected_calendar.clone();
        assert!(matches!(
            calendar.reserve(&route),
            Err(AdmissionError::Conflict { resource: RouteResource::Turnout(found), .. })
                if found == AnchorId::new(u128::from(anchor))
        ));
        assert_eq!(calendar, protected_calendar);
        let admission = calendar.admit(&route, Tick::new(10)).unwrap();
        assert_eq!(admission.departure, Tick::new(40));
        assert_eq!(admission.delay_ms, 30);
        assert_eq!(admission.passages, shifted(&route, 30));
        assert_eq!(admission.passages[1].enter, Tick::new(50));
        assert!(matches!(
            protected_calendar.clone().reserve(&shifted(&route, 29)),
            Err(AdmissionError::Conflict {
                resource: RouteResource::Turnout(_),
                ..
            })
        ));
    }
    eprintln!(
        "both endpoint turnouts hold disjoint routes; approach is allowed but shared-boundary entry waits for release"
    );
}

#[test]
fn rear_clearance_at_grant_and_entry_at_release_are_both_legal() {
    let before = [passage(1, 2, 0, 10, 20)];
    let after = [passage(2, 1, 40, 50, 60)];
    let work = protected(before[0]);
    let mut train_first = RouteCalendar::default();
    train_first.reserve(&before).unwrap();
    train_first
        .protect(&[work], Tick::new(20), Tick::new(40))
        .unwrap();
    train_first.reserve(&after).unwrap();

    let mut work_first = RouteCalendar::default();
    work_first
        .protect(&[work], Tick::new(20), Tick::new(40))
        .unwrap();
    work_first.reserve(&after).unwrap();
    work_first.reserve(&before).unwrap();
    assert_eq!(train_first, work_first);
    assert_eq!(train_first.digest(), work_first.digest());

    for route in [[passage(1, 2, 0, 10, 21)], [passage(2, 1, 39, 50, 60)]] {
        let mut calendar = RouteCalendar::default();
        calendar
            .protect(&[work], Tick::new(20), Tick::new(40))
            .unwrap();
        let original = calendar.clone();
        assert!(matches!(
            calendar.reserve(&route),
            Err(AdmissionError::Conflict { .. })
        ));
        assert_eq!(calendar, original);
    }
    eprintln!(
        "half-open protection admits clearance at grant and entry at release; one millisecond of overlap is refused"
    );
}

#[test]
fn invalid_protection_and_late_track_conflict_leave_every_resource_untouched() {
    let held = protected(passage(3, 4, 0, 10, 20));
    let free = protected(passage(10, 11, 0, 10, 20));
    let mut calendar = RouteCalendar::default();
    calendar
        .protect(&[held], Tick::new(20), Tick::new(40))
        .unwrap();
    for (tracks, start, end) in [
        (vec![], 10, 20),
        (vec![free], 10, 10),
        (vec![free], 10, 9),
        (vec![free, free], 10, 20),
        (
            vec![
                free,
                ProtectedTrack {
                    to: held.from,
                    ..held
                },
            ],
            10,
            20,
        ),
    ] {
        assert_eq!(
            rejected(&mut calendar, &tracks, start, end),
            AdmissionError::InvalidProtection
        );
    }
    let partial = ProtectedTrack {
        span: SpanRef::linear(
            held.span.link(),
            Mm::new(1),
            Mm::new(1_000),
            held.span.track(),
        )
        .unwrap(),
        ..held
    };
    assert_eq!(
        rejected(&mut calendar, &[free, partial], 10, 20),
        AdmissionError::InvalidProtection
    );
    assert!(matches!(
        rejected(&mut calendar, &[free, held], 30, 50),
        AdmissionError::Conflict {
            resource: RouteResource::Track { link, track },
            proposed: (start, end),
            reserved: (held_start, held_end),
        } if link == held.span.link().link
            && track == held.span.track()
            && (start, end) == (Tick::new(30), Tick::new(50))
            && (held_start, held_end) == (Tick::new(20), Tick::new(40))
    ));
    calendar
        .protect(&[free], Tick::new(30), Tick::new(50))
        .unwrap();
    eprintln!(
        "invalid declarations and a later occupied track are atomic refusals; earlier free resources remain available"
    );
}

#[test]
fn protection_conflicting_only_with_a_train_turnout_is_atomic() {
    let train = [passage(1, 9, 10, 20, 25), passage(9, 2, 20, 30, 35)];
    let free = protected(passage(6, 7, 0, 10, 20));
    let work = protected(passage(8, 9, 0, 10, 20));
    let mut calendar = RouteCalendar::default();
    calendar.reserve(&train).unwrap();
    assert!(matches!(
        rejected(&mut calendar, &[free, work], 15, 30),
        AdmissionError::Conflict { resource: RouteResource::Turnout(anchor), .. }
            if anchor == AnchorId::new(9)
    ));
    calendar
        .protect(&[free], Tick::new(15), Tick::new(30))
        .unwrap();
    calendar
        .protect(&[work], Tick::new(25), Tick::new(30))
        .unwrap();
    eprintln!(
        "train turnout use refuses an otherwise free work package atomically; work may start exactly when that boundary clears"
    );
}

#[test]
fn changed_geometry_and_mixed_revisions_inside_one_package_are_atomic() {
    let track = protected(passage(1, 2, 0, 10, 20));
    let free = protected(passage(6, 7, 0, 10, 20));
    let changed = ProtectedTrack {
        span: SpanRef::linear(
            LinkVersionRef {
                geometry_version: GeometryVersionId::new(ContentHash::hash(b"revised")),
                ..track.span.link()
            },
            Mm::ZERO,
            track.span.length(),
            track.span.track(),
        )
        .unwrap(),
        ..track
    };
    let mut calendar = RouteCalendar::default();
    calendar
        .protect(&[track], Tick::ZERO, Tick::new(20))
        .unwrap();
    assert_eq!(
        rejected(&mut calendar, &[free, changed], 30, 40),
        AdmissionError::GeometryMismatch(track.span.link().link)
    );
    assert_eq!(
        rejected(
            &mut calendar,
            &[
                free,
                ProtectedTrack {
                    to: AnchorId::new(99),
                    ..track
                }
            ],
            30,
            40,
        ),
        AdmissionError::TrackMismatch {
            link: track.span.link().link,
            track: track.span.track()
        }
    );

    // Different slots still belong to one physical link revision. Consulting
    // only geometry present before this package would miss this mismatch.
    let changed_second_slot = ProtectedTrack {
        span: SpanRef::linear(
            changed.span.link(),
            Mm::ZERO,
            changed.span.length(),
            TrackSlot::Main(2),
        )
        .unwrap(),
        ..changed
    };
    let mut empty = RouteCalendar::default();
    assert_eq!(
        rejected(&mut empty, &[free, track, changed_second_slot], 30, 40),
        AdmissionError::GeometryMismatch(track.span.link().link)
    );
    empty
        .protect(&[free, track], Tick::new(30), Tick::new(40))
        .unwrap();
    eprintln!(
        "known geometry changes, relabelled endpoints and mixed revisions inside a new multi-track protection are atomic refusals"
    );
}

#[test]
fn endpoint_orientation_does_not_change_track_identity_or_train_admission() {
    let route = passage(1, 2, 10, 20, 25);
    let track = protected(route);
    let mut forward = RouteCalendar::default();
    let mut reverse = RouteCalendar::default();
    forward
        .protect(&[track], Tick::ZERO, Tick::new(40))
        .unwrap();
    reverse
        .protect(&[reversed(track)], Tick::ZERO, Tick::new(40))
        .unwrap();
    assert_eq!(forward, reverse);
    assert_eq!(forward.digest(), reverse.digest());
    for candidate in [
        route,
        Passage {
            from: route.to,
            to: route.from,
            ..route
        },
    ] {
        let left = forward.preview(&[candidate], Tick::new(10)).unwrap();
        let right = reverse.preview(&[candidate], Tick::new(10)).unwrap();
        assert_eq!(left, right);
        assert_eq!(left.departure, Tick::new(40));
    }
    eprintln!(
        "opposite endpoint orientation denotes the same protected track and permits both train directions at release"
    );
}

#[test]
fn package_and_track_order_preserve_the_calendar_and_earliest_departure() {
    let route = [passage(1, 2, 0, 5, 15), passage(2, 3, 5, 10, 20)];
    let a = protected(route[0]);
    let b = protected(route[1]);
    let isolated = protected(passage(8, 9, 0, 10, 20));
    let packages = [
        (vec![a, b], 10, 30),
        (vec![a], 30, 50),
        (vec![a], 50, 70),
        (vec![isolated], 0, 100),
    ];
    let mut left = RouteCalendar::default();
    let mut right = RouteCalendar::default();
    for (tracks, start, end) in &packages {
        left.protect(tracks, Tick::new(*start), Tick::new(*end))
            .unwrap();
    }
    for (tracks, start, end) in packages.iter().rev() {
        let permuted = tracks
            .iter()
            .rev()
            .copied()
            .map(reversed)
            .collect::<Vec<_>>();
        right
            .protect(&permuted, Tick::new(*start), Tick::new(*end))
            .unwrap();
    }
    assert_eq!(left, right);
    assert_eq!(left.digest(), right.digest());
    let first = left.admit(&route, Tick::ZERO).unwrap();
    let second = right.admit(&route, Tick::ZERO).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.departure, Tick::new(70));
    assert_eq!(first.passages, shifted(&route, 70));
    assert_eq!(left, right);
    assert_eq!(left.digest(), right.digest());
    eprintln!(
        "package order, track order and endpoint orientation preserve reservations and the earliest departure through consecutive work intervals"
    );
}
