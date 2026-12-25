#![cfg(test)]
//! PO-RT-4. Both the world runner and its reference use actual movement
//! commits. Only the runtime's polling cost is a controlled lab fixture.
use crate::{
    clock::DeadlineDuration,
    job::{
        ReserveRequest, SliceDispatchConfig, SliceDispatcher, SliceLedger, SliceRunStatus,
        WorldRunner, WorldSliceOutcome, WorldWork,
    },
    sweep::fixtures::{cells, plan, script},
};
use asupersync::{channel::watch, runtime::yield_now};
use frr_core::{Digest, ids::SnapshotRef, key::EventKey};
use frr_kernel::movement::{MovementReplay, MovementScript};
use frr_store::memory::MemoryStore;
use std::cell::RefCell;

type Commit = (EventKey, Digest);

#[derive(Default)]
struct History {
    commits: Vec<Commit>,
    checkpoint: Option<(Vec<u8>, Digest)>,
}

struct TrainSheet {
    inputs: MovementScript,
    history: RefCell<History>,
    published: watch::Sender<Option<Commit>>,
}
impl WorldRunner for TrainSheet {
    fn run_slice(
        &self,
        work: WorldWork,
        limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        assert!(!work.has_grant());
        assert_eq!(work.input_root, self.inputs.input);
        let mut history = self.history.borrow_mut();
        let mut replay = match history.checkpoint.take() {
            Some((bytes, digest)) => {
                assert_eq!(work.resume, Some(SnapshotRef::from_digest(digest)));
                MovementReplay::restore(self.inputs.clone(), &bytes, digest).unwrap()
            }
            None => {
                assert!(work.resume.is_none());
                MovementReplay::new(self.inputs.clone()).unwrap()
            }
        };
        let mut events = 0;
        while events < limit && !stop() {
            let key = replay.step().unwrap().expect("nonempty movement frontier");
            let report = replay.report();
            assert_eq!(report.frontier, Some(key));
            let commit = (key, report.trace);
            history.commits.push(commit);
            self.published.send(Some(commit)).unwrap();
            events += 1;
            if report.pending == 0 {
                return WorldSliceOutcome::Finished {
                    events,
                    output_root: report.trace,
                };
            }
        }
        let checkpoint = replay.checkpoint();
        let resume = SnapshotRef::from_digest(checkpoint.digest());
        history.checkpoint = Some((checkpoint.bytes().to_vec(), checkpoint.digest()));
        if events < limit {
            WorldSliceOutcome::Stopped { events, resume }
        } else {
            WorldSliceOutcome::Yielded { events, resume }
        }
    }
}

/// The deadline can only stop new work at an event boundary. One millisecond
/// per poll makes 3 ms fall inside the second two-event slice.
async fn run(
    start_ms: u64,
    deadline_ms: u64,
    published: watch::Sender<Option<Commit>>,
) -> Vec<Commit> {
    let mut p = plan(50, 1);
    p.limits.wall_limit_ms = deadline_ms;
    let world = &p.worlds[0];
    let inputs = script(world);
    #[cfg(feature = "mut-rt4-deadline-advances-tick")]
    let inputs = {
        use frr_core::time::Tick;
        let mut leaked = inputs;
        for step in &mut leaked.runs[0].steps {
            for tick in [&mut step.enter, &mut step.exit, &mut step.clear] {
                *tick = Tick::new(tick.get() + i64::try_from(start_ms).unwrap());
            }
        }
        eprintln!("MUTANT_ACTIVATED: mut-rt4-deadline-advances-tick");
        leaked
    };
    let runner = TrainSheet {
        inputs,
        history: RefCell::default(),
        published,
    };
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cells().slices);
    let mut dispatcher = SliceDispatcher::new(p.limits, cells().slices, 1024);
    let mut elapsed = 0;
    let mut resume = None;
    loop {
        yield_now().await;
        let (grant, _) = ledger
            .reserve_slice(
                &mut store,
                ReserveRequest {
                    run: Digest::hash(b"lab/movement"),
                    initial_cap: p.limits.events_per_world,
                    requested_events: 2,
                    caller_resume: resume,
                    now_monotonic_ms: start_ms + elapsed,
                    run_expiry_ms: start_ms + deadline_ms,
                },
            )
            .unwrap();
        let report = dispatcher
            .dispatch_slice(
                &mut store,
                &runner,
                WorldWork::new(world.address, world.input_root, resume, grant),
                SliceDispatchConfig {
                    quantum: 2,
                    working_bytes: 4096,
                    result_bytes: 1024,
                },
                || {
                    let poll = DeadlineDuration::from_millis(elapsed);
                    elapsed += 1;
                    poll
                },
                |_| {},
            )
            .unwrap();
        assert_eq!(
            report.settled.consumed_total,
            runner.history.borrow().commits.len() as u64
        );
        match report.outcome {
            WorldSliceOutcome::Yielded { resume: next, .. } => resume = Some(next),
            WorldSliceOutcome::Stopped { events, .. } => {
                assert_eq!(
                    (deadline_ms, events, report.settled.consumed_total),
                    (3, 1, 3)
                );
                assert!(matches!(
                    report.settled.status,
                    SliceRunStatus::Stopped {
                        wall_expired: true,
                        ..
                    }
                ));
                break;
            }
            WorldSliceOutcome::Finished { output_root, .. } => {
                assert!(elapsed < deadline_ms);
                assert_eq!(
                    runner.history.borrow().commits.last().unwrap().1,
                    output_root
                );
                break;
            }
            other => panic!("movement lab failed {other:?}"),
        }
    }
    runner.history.into_inner().commits
}

#[cfg(test)]
mod tests;
