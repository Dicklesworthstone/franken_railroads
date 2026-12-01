//! FX-KERN-16, plan-side witnesses for dated yard assignment.
use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    key::{BlockId, LeadId, TrackEnd, TrackId},
    quantity::{DurationMs, Mm},
    service::{AssignmentId, AssignmentPurpose, BlockTrackAssignment, TrackFormulation},
    time::Tick,
};
use frr_plan::check::blocking_dated::*;

fn block(n: u32) -> BlockId {
    BlockId::new_checked(n)
}
fn track(n: u32) -> TrackId {
    TrackId::new_checked(n)
}
fn lead(n: u32) -> LeadId {
    LeadId::new_checked(n)
}

fn yard() -> YardLimits {
    let access = BTreeSet::from([
        (TrackEnd::A, lead(1)),
        (TrackEnd::B, lead(1)),
        (TrackEnd::A, lead(2)),
        (TrackEnd::B, lead(2)),
    ]);
    let limits = TrackLimits {
        clear_length: Mm::new(100),
        access,
        co_storage: BTreeSet::new(),
    };
    YardLimits {
        tracks: BTreeMap::from([(track(1), limits.clone()), (track(2), limits)]),
        block_lengths: (1..=4).map(|i| (block(i), Mm::new(50))).collect(),
        switch_time: BTreeMap::from([(lead(1), DurationMs::new(5)), (lead(2), DurationMs::new(5))]),
    }
}

fn row(b: u32, t: u32, start: i64, end: i64) -> TrackUse {
    TrackUse {
        assignment: BlockTrackAssignment::new(
            block(b),
            track(t),
            Tick::new(start),
            Tick::new(end),
            AssignmentPurpose::Classify,
            TrackEnd::A,
            lead(1),
            None,
        )
        .unwrap(),
        enter: TrackEnd::B,
        work: None,
    }
}

#[test]
fn dated_disjoint_windows_pass() {
    let rows = [
        row(1, 1, 4, 10),
        row(2, 2, 4, 10),
        row(3, 1, 12, 18),
        row(4, 2, 12, 18),
    ];
    let usage = check(&yard(), &rows, TrackFormulation::Dated).unwrap();
    assert_eq!(
        usage.peak_length,
        BTreeMap::from([(track(1), Mm::new(50)), (track(2), Mm::new(50))])
    );
    assert_eq!(
        check(&yard(), &rows, TrackFormulation::OneBlockPerTrackConcurrent),
        Err(Finding::StaticBlockLimit {
            blocks: 4,
            tracks: 2
        })
    );
}

#[test]
fn end_of_occupancy_frees_block_and_space_at_same_tick() {
    let rows = [row(1, 2, 10, 20), row(2, 1, 10, 20), row(1, 1, 0, 10)];
    assert!(check(&yard(), &rows, TrackFormulation::Dated).is_ok());
    let overlap = [row(1, 1, 0, 11), row(1, 2, 10, 20)];
    assert_eq!(
        check(&yard(), &overlap, TrackFormulation::Dated),
        Err(Finding::DoublePlaced {
            block: block(1),
            at: Tick::new(10)
        })
    );
}

#[test]
fn dated_overlap_and_costorage_require_length_and_exposed_pull_end() {
    let mut yard = yard();
    let mut rows = [row(1, 1, 0, 8), row(2, 1, 4, 14)];
    let overlap = Finding::IncompatibleCuts {
        track: track(1),
        cuts: (block(1), block(2)),
        from: Tick::new(4),
        to: Tick::new(8),
    };
    assert_eq!(
        check(&yard, &rows, TrackFormulation::Dated),
        Err(overlap.clone())
    );
    yard.tracks
        .get_mut(&track(1))
        .unwrap()
        .co_storage
        .insert((block(1), block(2)));
    let usage = check(&yard, &rows, TrackFormulation::Dated).unwrap();
    assert_eq!(usage.peak_length[&track(1)], Mm::new(100));
    assert_eq!(
        check(&yard, &rows, TrackFormulation::OneBlockPerTrackConcurrent),
        Err(overlap)
    );
    rows[1].enter = TrackEnd::A;
    assert_eq!(
        check(&yard, &rows, TrackFormulation::Dated),
        Err(Finding::BuriedCut {
            track: track(1),
            block: block(1),
            obstructing: block(2),
            at: Tick::new(8)
        })
    );
    yard.block_lengths.insert(block(1), Mm::new(51));
    assert_eq!(
        check(&yard, &rows, TrackFormulation::Dated),
        Err(Finding::TrackFull {
            track: track(1),
            at: Tick::new(4),
            required_mm: 101,
            available: Mm::new(100)
        })
    );
}

fn rehandle(b: u32, t: u32, l: u32, crew: u32, start: i64, cutoff: i64) -> TrackUse {
    TrackUse {
        assignment: BlockTrackAssignment::new(
            block(b),
            track(t),
            Tick::ZERO,
            Tick::new(30),
            AssignmentPurpose::Rehandle { moves: 2 },
            TrackEnd::A,
            lead(l),
            Some(Tick::new(cutoff)),
        )
        .unwrap(),
        enter: TrackEnd::B,
        work: Some(SwitchWork {
            start: Tick::new(start),
            crew: AssignmentId::new(crew),
        }),
    }
}

#[test]
fn dated_rehandle_pays_explicit_crew_and_lead_and_meets_cutoff() {
    let a = rehandle(1, 1, 1, 9, 0, 12);
    let b = rehandle(2, 2, 1, 9, 10, 20);
    let usage = check(&yard(), &[a.clone(), b], TrackFormulation::Dated).unwrap();
    assert_eq!(
        usage
            .switching
            .iter()
            .map(|w| (w.moves, w.start.get(), w.finish.get()))
            .collect::<Vec<_>>(),
        [(2, 0, 10), (2, 10, 20)]
    );
    for (l, crew, expected) in [
        (
            1,
            8,
            Finding::LeadBusy {
                lead: lead(1),
                at: Tick::new(9),
            },
        ),
        (
            2,
            9,
            Finding::CrewBusy {
                crew: AssignmentId::new(9),
                at: Tick::new(9),
            },
        ),
    ] {
        let b = rehandle(2, 2, l, crew, 9, 20);
        assert_eq!(
            check(&yard(), &[a.clone(), b], TrackFormulation::Dated),
            Err(expected)
        );
    }
    let b = rehandle(2, 2, 2, 8, 10, 19);
    assert_eq!(
        check(&yard(), &[a, b], TrackFormulation::Dated),
        Err(Finding::WorkOutsideWindow {
            block: block(2),
            finish: Tick::new(20),
            deadline: Tick::new(19)
        })
    );
}

#[test]
fn stage_requires_booking_and_usable_lead() {
    let mut stage = row(1, 1, 0, 9);
    stage.assignment.purpose = AssignmentPurpose::Stage { pass: 2 };
    assert_eq!(
        check(&yard(), &[stage.clone()], TrackFormulation::Dated),
        Err(Finding::InvalidWork(block(1)))
    );
    stage.work = Some(SwitchWork {
        start: Tick::ZERO,
        crew: AssignmentId::new(3),
    });
    let usage = check(&yard(), &[stage.clone()], TrackFormulation::Dated).unwrap();
    assert_eq!(usage.switching[0].finish, Tick::new(5));
    let mut yard = yard();
    yard.tracks
        .get_mut(&track(1))
        .unwrap()
        .access
        .remove(&(TrackEnd::A, lead(1)));
    assert_eq!(
        check(&yard, &[stage], TrackFormulation::Dated),
        Err(Finding::Inaccessible {
            track: track(1),
            end: TrackEnd::A,
            lead: lead(1)
        })
    );
}
