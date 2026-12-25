#![cfg(test)]
use super::*;
use asupersync::{
    lab::{LabConfig, LabRuntime},
    types::Budget,
};
use std::collections::BTreeSet;

fn reference() -> Vec<Commit> {
    let mut replay = MovementReplay::new(script(&plan(50, 1).worlds[0])).unwrap();
    let mut log = Vec::new();
    while let Some(key) = replay.step().unwrap() {
        log.push((key, replay.report().trace));
    }
    assert_eq!(replay.report().pending, 0);
    assert!(log.len() > 3);
    log
}

/// Return the first offending index. A matching hash says nothing about
/// whether the ordered commit stream was delivered exactly once.
fn strict(log: &[Commit]) -> Result<(), usize> {
    match log.windows(2).position(|pair| pair[0].0 >= pair[1].0) {
        None => Ok(()),
        Some(i) => Err(i + 1),
    }
}

#[test]
fn committed_keys_strictly_increase() {
    let ordered = reference();
    assert_eq!(strict(&ordered), Ok(()));
    let mut recommitted = Vec::new();
    for (i, &event) in ordered.iter().enumerate() {
        recommitted.push(event);
        if i == 1 {
            recommitted.push(event);
        }
    }
    assert_eq!(recommitted.last().unwrap().1, ordered.last().unwrap().1);
    assert_eq!(strict(&recommitted), Err(2));
    eprintln!(
        "same final digest, duplicate key {:?} detected at commit 2",
        ordered[1].0
    );
}

fn replay(seed: u64, deadline: u64, watchers: usize) -> (Vec<Commit>, u64) {
    let mut lab = LabRuntime::new(LabConfig::new(seed).max_steps(10_000));
    lab.advance_time(seed * 1_000_000);
    let start = lab.now().as_nanos() / 1_000_000;
    assert_eq!(start, seed);
    let root = lab.state.create_root_region(Budget::INFINITE);
    let (tx, initial) = watch::channel(None::<Commit>);
    drop(initial);
    let mut subscriptions = Vec::new();
    for _ in 0..watchers {
        let mut watch = tx.subscribe();
        let (id, handle) = lab
            .state
            .create_task(root, Budget::INFINITE, async move {
                let mut observed = Vec::new();
                while !watch.is_closed() || watch.has_changed() {
                    if watch.has_changed() {
                        observed.push(watch.borrow_and_update_clone().expect("published commit"));
                    }
                    yield_now().await;
                }
                observed
            })
            .unwrap();
        subscriptions.push(handle);
        lab.scheduler.lock().schedule(id, Budget::INFINITE.priority);
    }
    assert_eq!(tx.receiver_count(), watchers);
    let (noise, mut background) = lab
        .state
        .create_task(root, Budget::INFINITE, async move {
            for _ in 0..(4 + seed % 7) {
                yield_now().await;
            }
        })
        .unwrap();
    let (id, mut world) = lab
        .state
        .create_task(root, Budget::INFINITE, run(start, deadline, tx))
        .unwrap();
    {
        let mut sched = lab.scheduler.lock();
        sched.schedule(noise, Budget::INFINITE.priority);
        sched.schedule(id, Budget::INFINITE.priority);
    }
    let report = lab.run_until_quiescent_with_report();
    assert!(
        report.quiescent,
        "lab stalled for {seed}/{deadline}/{watchers}"
    );
    background.try_join().unwrap().unwrap();
    let commits = world.try_join().unwrap().unwrap();
    for mut task in subscriptions {
        let seen = task.try_join().unwrap().unwrap();
        // Watches can coalesce updates. Every delivery must be a committed
        // event, in order, ending at the last event before retirement.
        assert_eq!(strict(&seen), Ok(()));
        assert_eq!(seen.last(), commits.last());
        assert!(seen.iter().all(|event| commits.contains(event)));
    }
    let schedule = report.trace_certificate.schedule_hash;
    eprintln!(
        "lab seed={seed} deadline={deadline} subscriptions={watchers} schedule={schedule} commits={} final={:?}",
        commits.len(),
        commits.last()
    );
    (commits, schedule)
}

#[test]
fn po_rt4_replay_invariance() {
    let expected = reference();
    let mut schedules = BTreeSet::new();
    for seed in [11, 97, 2026] {
        for deadline in [100_000, 3] {
            for watchers in [0, 2] {
                let (committed, schedule) = replay(seed, deadline, watchers);
                assert_eq!(
                    strict(&committed),
                    Ok(()),
                    "committed keys must grow independently of digest"
                );
                let prefix = if deadline == 3 {
                    &expected[..3]
                } else {
                    &expected[..]
                };
                assert_eq!(committed.len(), prefix.len());
                assert_eq!(
                    committed.last().unwrap().1,
                    prefix.last().unwrap().1,
                    "world digest changed for {seed}/{deadline}/{watchers}"
                );
                assert_eq!(
                    committed, prefix,
                    "first differing key or prefix digest for {seed}/{deadline}/{watchers}"
                );
                if watchers == 0 && deadline == 100_000 {
                    schedules.insert(schedule);
                }
            }
        }
    }
    assert_eq!(
        schedules.len(),
        3,
        "the three runs must actually vary scheduler dispatches"
    );
}
