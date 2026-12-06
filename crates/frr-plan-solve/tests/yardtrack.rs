use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    key::{BlockId, LeadId, TrackEnd, TrackId},
    quantity::{DurationMs, Mm},
    service::{AssignmentId, AssignmentPurpose, BlockTrackAssignment, TrackFormulation},
    time::Tick,
};
use frr_plan::check::blocking_dated::{
    Finding, SwitchWork, TrackLimits, TrackUse, YardLimits, check,
};
use frr_plan_solve::yardtrack::*;

fn block(id: u32) -> BlockId {
    BlockId::new_checked(id)
}
fn track(id: u32) -> TrackId {
    TrackId::new_checked(id)
}
fn lead(id: u32) -> LeadId {
    LeadId::new_checked(id)
}

fn yard() -> YardLimits {
    let limits = TrackLimits {
        clear_length: Mm::new(100),
        access: BTreeSet::from([
            (TrackEnd::A, lead(1)),
            (TrackEnd::B, lead(1)),
            (TrackEnd::A, lead(2)),
            (TrackEnd::B, lead(2)),
        ]),
        co_storage: BTreeSet::new(),
    };
    YardLimits {
        tracks: BTreeMap::from([(track(1), limits.clone()), (track(2), limits)]),
        block_lengths: (1..=8).map(|id| (block(id), Mm::new(50))).collect(),
        switch_time: BTreeMap::from([(lead(1), DurationMs::new(5)), (lead(2), DurationMs::new(5))]),
    }
}

fn option(id: u32, cost: i64) -> TrackOption {
    TrackOption {
        id,
        track: track(id),
        lead: lead(1),
        enter: TrackEnd::B,
        access: TrackEnd::A,
        work: None,
        cost,
    }
}

fn job(id: u32, from: i64, to: i64) -> TrackJob {
    TrackJob {
        id: u64::from(id),
        block: block(id),
        from: Tick::new(from),
        to: Tick::new(to),
        purpose: AssignmentPurpose::Classify,
        cutoff: None,
        options: vec![option(1, 0), option(2, 0)],
    }
}

fn use_for(job: &TrackJob, option: &TrackOption) -> TrackUse {
    TrackUse {
        assignment: BlockTrackAssignment::new(
            job.block,
            option.track,
            job.from,
            job.to,
            job.purpose.clone(),
            option.access,
            option.lead,
            job.cutoff,
        )
        .unwrap(),
        enter: option.enter,
        work: option.work,
    }
}

fn optimal(yard: &YardLimits, fixed: &[TrackUse], jobs: &[TrackJob]) -> TrackPlan {
    let result = assign_tracks(yard, fixed, jobs, 10_000).unwrap();
    eprintln!(
        "yard allocation searched {} nodes: {:?}",
        result.searched_nodes, result.status
    );
    let AllocationStatus::Optimal(plan) = result.status else {
        panic!("expected exact allocation")
    };
    let mut rows = fixed.to_vec();
    rows.extend(plan.selections.iter().map(|s| s.track_use.clone()));
    assert_eq!(
        check(yard, &rows, TrackFormulation::Dated).unwrap(),
        plan.usage
    );
    plan
}

fn option_ids(plan: &TrackPlan) -> Vec<(u64, u32)> {
    plan.selections.iter().map(|s| (s.job, s.option)).collect()
}

#[test]
fn yardtrack_fx_kern_16_reuses_two_tracks_for_four_blocks() {
    let jobs = vec![job(1, 4, 10), job(2, 4, 10), job(3, 12, 18), job(4, 12, 18)];
    let plan = optimal(&yard(), &[], &jobs);
    assert_eq!(option_ids(&plan), [(1, 1), (2, 2), (3, 1), (4, 2)]);
    assert_eq!(plan.total_cost, 0);
    assert_eq!(
        plan.usage.peak_length,
        BTreeMap::from([(track(1), Mm::new(50)), (track(2), Mm::new(50))])
    );
    let rows: Vec<_> = plan
        .selections
        .iter()
        .map(|s| s.track_use.clone())
        .collect();
    assert!(matches!(
        check(&yard(), &rows, TrackFormulation::OneBlockPerTrackConcurrent),
        Err(Finding::StaticBlockLimit {
            blocks: 4,
            tracks: 2
        })
    ));
}

#[test]
fn global_allocation_escapes_the_cheapest_first_track_trap() {
    let mut first = job(1, 0, 10);
    first.options[1].cost = 7;
    let mut second = job(2, 0, 10);
    second.options.truncate(1);
    let plan = optimal(&yard(), &[], &[first, second]);
    assert_eq!(plan.total_cost, 7);
    assert_eq!(option_ids(&plan), [(1, 2), (2, 1)]);
}

#[test]
fn fixed_occupancy_is_never_reassigned_and_releases_before_equal_tick_start() {
    let standing = job(8, 0, 10);
    let fixed = [use_for(&standing, &standing.options[0])];
    let plan = optimal(&yard(), &fixed, &[job(1, 5, 10), job(2, 10, 20)]);
    assert_eq!(option_ids(&plan), [(1, 2), (2, 1)]);
    assert_eq!(fixed[0].assignment.track, track(1));
    assert_eq!(fixed[0].assignment.to(), Tick::new(10));
}

#[test]
fn costorage_needs_space_and_an_exposed_pull_end() {
    let mut yard = yard();
    yard.tracks
        .get_mut(&track(1))
        .unwrap()
        .co_storage
        .insert((block(1), block(2)));
    let mut first = job(1, 0, 8);
    first.options.truncate(1);
    let mut second = job(2, 4, 14);
    // Cheaper stub placement buries block 1. The admitted option preserves
    // the same track capacity but enters at the other end.
    second.options[0].enter = TrackEnd::A;
    second.options[1].track = track(1);
    second.options[1].cost = 4;
    let plan = optimal(&yard, &[], &[first.clone(), second.clone()]);
    assert_eq!(option_ids(&plan), [(1, 1), (2, 2)]);
    assert_eq!(plan.usage.peak_length[&track(1)], Mm::new(100));
    yard.block_lengths.insert(block(2), Mm::new(51));
    let result = assign_tracks(&yard, &[], &[first, second], 100).unwrap();
    assert!(matches!(result.status, AllocationStatus::Infeasible));
    assert!(matches!(
        result.last_conflict.unwrap().finding,
        Finding::TrackFull {
            required_mm: 101,
            ..
        }
    ));
}

#[test]
fn multistage_choices_pay_lead_and_crew_work_before_the_cutoff() {
    let mut first = job(1, 0, 20);
    first.purpose = AssignmentPurpose::Rehandle { moves: 2 };
    first.cutoff = Some(Tick::new(10));
    first.options.truncate(1);
    first.options[0].work = Some(SwitchWork {
        start: Tick::ZERO,
        crew: AssignmentId::new(1),
    });
    let mut second = job(2, 0, 20);
    second.purpose = AssignmentPurpose::Stage { pass: 2 };
    second.cutoff = Some(Tick::new(6));
    second.options[0].track = track(2);
    second.options[0].work = Some(SwitchWork {
        start: Tick::ZERO,
        crew: AssignmentId::new(1),
    });
    second.options[1].lead = lead(2);
    second.options[1].work = Some(SwitchWork {
        start: Tick::ZERO,
        crew: AssignmentId::new(2),
    });
    second.options[1].cost = 3;
    let plan = optimal(&yard(), &[], &[first.clone(), second.clone()]);
    assert_eq!(option_ids(&plan), [(1, 1), (2, 2)]);
    assert_eq!(plan.total_cost, 3);
    assert_eq!(
        plan.usage
            .switching
            .iter()
            .map(|w| (w.moves, w.finish.get()))
            .collect::<Vec<_>>(),
        [(2, 10), (1, 5)]
    );
    second.cutoff = Some(Tick::new(4));
    let result = assign_tracks(&yard(), &[], &[first, second], 100).unwrap();
    assert!(matches!(result.status, AllocationStatus::Infeasible));
    assert!(matches!(
        result.last_conflict.unwrap().finding,
        Finding::WorkOutsideWindow { .. }
    ));
}

#[test]
fn equal_cost_ties_follow_stable_option_ids_not_cheapest_prefix() {
    let mut first = job(1, 0, 10);
    first.options[0].cost = 5;
    let mut second = job(2, 0, 10);
    second.options[1].cost = -5;
    let mut jobs = vec![first, second];
    let plan = optimal(&yard(), &[], &jobs);
    assert_eq!(plan.total_cost, 0);
    assert_eq!(option_ids(&plan), [(1, 1), (2, 2)]);
    jobs.reverse();
    for job in &mut jobs {
        job.options.reverse();
    }
    assert_eq!(option_ids(&optimal(&yard(), &[], &jobs)), option_ids(&plan));
}

#[test]
fn negative_remaining_cost_cannot_be_pruned_by_running_cost() {
    let mut first = job(1, 0, 10);
    first.options[1].cost = 10;
    let mut second = job(2, 0, 10);
    second.options[0].cost = -100;
    let plan = optimal(&yard(), &[], &[first, second]);
    assert_eq!(plan.total_cost, -90);
    assert_eq!(option_ids(&plan), [(1, 2), (2, 1)]);
}

#[test]
fn search_budget_never_turns_unknown_into_infeasible_or_optimal() {
    let jobs = [job(1, 0, 10), job(2, 0, 10)];
    let result = assign_tracks(&yard(), &[], &jobs, 1).unwrap();
    assert_eq!(result.searched_nodes, 1);
    assert!(matches!(
        result.status,
        AllocationStatus::BudgetExhausted { incumbent: None }
    ));
    let result = assign_tracks(&yard(), &[], &jobs, 3).unwrap();
    assert_eq!(result.searched_nodes, 3);
    let AllocationStatus::BudgetExhausted {
        incumbent: Some(plan),
    } = result.status
    else {
        panic!("found one complete allocation but have not checked other equal-cost possibilities")
    };
    assert_eq!(option_ids(&plan), [(1, 1), (2, 2)]);
    let rows: Vec<_> = plan
        .selections
        .iter()
        .map(|s| s.track_use.clone())
        .collect();
    assert!(check(&yard(), &rows, TrackFormulation::Dated).is_ok());
    let jobs: Vec<_> = jobs
        .into_iter()
        .enumerate()
        .map(|(index, mut job)| {
            job.options = vec![job.options[index].clone()];
            job
        })
        .collect();
    let result = assign_tracks(&yard(), &[], &jobs, 2).unwrap();
    assert_eq!(result.searched_nodes, 2);
    assert!(
        matches!(result.status, AllocationStatus::Optimal(_)),
        "finishing at the budget is still complete"
    );
}

#[test]
fn completed_search_and_impossible_models_are_distinct_from_bad_evidence() {
    let jobs = [job(1, 0, 10), job(2, 0, 10), job(3, 0, 10)];
    assert!(matches!(
        assign_tracks(&yard(), &[], &jobs, 100).unwrap().status,
        AllocationStatus::Infeasible
    ));
    let mut bad = job(1, 0, 10);
    bad.options[1].track = track(99);
    assert!(matches!(
        assign_tracks(&yard(), &[], &[bad], 100),
        Err(AllocationFault::InvalidOption(TrackConflict {
            finding: Finding::UnknownTrack(_),
            ..
        }))
    ));
    let mut bad = job(1, 0, 10);
    bad.options[1].id = 1;
    assert_eq!(
        assign_tracks(&yard(), &[], &[bad], 100).unwrap_err(),
        AllocationFault::DuplicateOption { job: 1, option: 1 }
    );
    assert_eq!(
        assign_tracks(&yard(), &[], &[job(1, 0, 10), job(1, 0, 10)], 100).unwrap_err(),
        AllocationFault::DuplicateJob(1)
    );
    assert!(matches!(
        assign_tracks(&yard(), &[], &[], 0),
        Err(AllocationFault::Invalid(_))
    ));
    let empty = optimal(&yard(), &[], &[]);
    assert!(empty.selections.is_empty());
    let mut unavailable = job(1, 0, 10);
    unavailable.options.clear();
    assert!(matches!(
        assign_tracks(&yard(), &[], &[unavailable], 100)
            .unwrap()
            .status,
        AllocationStatus::Infeasible
    ));
}

#[test]
fn invalid_fixed_commitments_and_missing_later_inputs_are_not_infeasibility() {
    let first = job(1, 0, 10);
    let second = job(2, 0, 10);
    let fixed = [
        use_for(&first, &first.options[0]),
        use_for(&second, &second.options[0]),
    ];
    assert!(matches!(
        assign_tracks(&yard(), &fixed, &[], 100),
        Err(AllocationFault::Fixed(Finding::IncompatibleCuts { .. }))
    ));
    let mut first = first;
    first.options.clear();
    let mut second = second;
    second.purpose = AssignmentPurpose::Rehandle { moves: 1 };
    assert!(matches!(
        assign_tracks(&yard(), &[], &[first, second], 1),
        Err(AllocationFault::InvalidOption(TrackConflict {
            finding: Finding::InvalidWork(_),
            ..
        }))
    ));
}

#[test]
fn cost_accumulation_widens_before_adding() {
    let mut jobs = [job(1, 0, 10), job(2, 10, 20)];
    for job in &mut jobs {
        job.options.truncate(1);
        job.options[0].cost = i64::MAX;
    }
    assert_eq!(
        optimal(&yard(), &[], &jobs).total_cost,
        2 * i128::from(i64::MAX)
    );
}

#[test]
fn bounded_search_agrees_with_full_tiny_assignment_enumeration() {
    let mut yard = yard();
    for limits in yard.tracks.values_mut() {
        limits.co_storage = BTreeSet::from([
            (block(1), block(2)),
            (block(1), block(3)),
            (block(2), block(3)),
        ]);
    }
    for seed in 0u32..64 {
        let mut jobs: Vec<_> = (1..=3)
            .map(|id| {
                job(
                    id,
                    i64::from((seed >> id) % 3),
                    5 + i64::from((seed >> (id + 1)) % 4),
                )
            })
            .collect();
        for (i, job) in jobs.iter_mut().enumerate() {
            for (j, option) in job.options.iter_mut().enumerate() {
                option.cost = i64::from((seed + i as u32 * 3 + j as u32 * 5) % 11) - 5;
                if (seed >> (i + j)) & 1 == 0 {
                    option.enter = TrackEnd::A;
                }
            }
        }
        let mut expected = None;
        for mask in 0usize..8 {
            let chosen: Vec<_> = jobs
                .iter()
                .enumerate()
                .map(|(i, j)| &j.options[(mask >> i) & 1])
                .collect();
            let rows: Vec<_> = jobs
                .iter()
                .zip(&chosen)
                .map(|(job, option)| use_for(job, option))
                .collect();
            if check(&yard, &rows, TrackFormulation::Dated).is_err() {
                continue;
            }
            let candidate = (
                chosen.iter().map(|o| i128::from(o.cost)).sum::<i128>(),
                chosen.iter().map(|o| o.id).collect::<Vec<_>>(),
            );
            if expected.as_ref().is_none_or(|best| &candidate < best) {
                expected = Some(candidate);
            }
        }
        let result = assign_tracks(&yard, &[], &jobs, 1_000).unwrap();
        let actual = match result.status {
            AllocationStatus::Optimal(plan) => Some((
                plan.total_cost,
                plan.selections.iter().map(|s| s.option).collect::<Vec<_>>(),
            )),
            AllocationStatus::Infeasible => None,
            AllocationStatus::BudgetExhausted { .. } => panic!("tiny case exhausted budget"),
        };
        assert_eq!(
            actual, expected,
            "seed {seed}: independent full enumeration differs"
        );
    }
    eprintln!("64 tiny yards: all selected costs and ties match exhaustive checker enumeration");
}
