//! BD-0043.3 (`frr-wiw.1.3`) unit tests 1–9 for `frr_runtime::job` (admitted world-job path).

use core::num::NonZeroUsize;
use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use frr_core::Digest;
use frr_core::ids::{CellId, SnapshotRef, WorldId};
use frr_core::refusal::{ExitCode, RefusalCode};
use frr_runtime::clock::DeadlineDuration;
use frr_runtime::job::{
    ByteAccountSnapshot, JobReceipt, RegisteredRefusalCode, ReserveRequest, SliceDispatchConfig,
    SliceDispatcher, SliceGroupRequest, SliceJobError, SliceLedger, SliceRunStatus, SweepLimits,
    WorldAddr, WorldRunner, WorldSliceOutcome, WorldWork,
};
use frr_store::memory::MemoryStore;

fn job_cell() -> CellId {
    CellId::from_digest(Digest::hash(b"cell-slice-ledger"))
}

fn limits(events_per_world: u64, wall_limit_ms: u64) -> SweepLimits {
    SweepLimits {
        active_worlds: NonZeroUsize::new(2).unwrap(),
        queued_worlds: 4,
        retained_results: 8,
        working_bytes: 64 * 1024,
        events_per_world,
        wall_limit_ms,
    }
}

fn snap(tag: &[u8]) -> SnapshotRef {
    SnapshotRef::from_digest(Digest::hash(tag))
}

struct CountingRunner {
    finish_at_events: u64,
    observed_has_grant: AtomicBool,
    observed_event_limit: AtomicU64,
    total_events_run: AtomicU64,
}

impl CountingRunner {
    fn new(finish_at_events: u64) -> Self {
        Self {
            finish_at_events,
            observed_has_grant: AtomicBool::new(false),
            observed_event_limit: AtomicU64::new(0),
            total_events_run: AtomicU64::new(0),
        }
    }
}

impl WorldRunner for CountingRunner {
    fn run_slice(
        &self,
        work: WorldWork,
        event_limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        if work.has_grant() {
            self.observed_has_grant.store(true, Ordering::SeqCst);
        }
        self.observed_event_limit
            .store(event_limit, Ordering::SeqCst);

        let mut ran = 0u64;
        while ran < event_limit {
            if stop() {
                let prev = self.total_events_run.fetch_add(ran, Ordering::SeqCst) + ran;
                let cp = snap(&prev.to_be_bytes());
                return WorldSliceOutcome::Stopped {
                    events: ran,
                    resume: cp,
                };
            }
            ran += 1;
            let cumulative = self.total_events_run.load(Ordering::SeqCst) + ran;
            if cumulative >= self.finish_at_events {
                self.total_events_run.fetch_add(ran, Ordering::SeqCst);
                let out_root = Digest::hash(&cumulative.to_be_bytes());
                return WorldSliceOutcome::Finished {
                    events: ran,
                    output_root: out_root,
                };
            }
        }
        let cumulative = self.total_events_run.fetch_add(ran, Ordering::SeqCst) + ran;
        WorldSliceOutcome::Yielded {
            events: ran,
            resume: snap(&cumulative.to_be_bytes()),
        }
    }
}

// ------------------------------------------------------------ Test 1: reserve_before_dispatch

#[test]
fn reserve_before_dispatch() {
    let cell = job_cell();
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cell);
    let run = Digest::hash(b"run-reserve-before-dispatch");

    // Request quantum=3 against remaining=2 -> durable reservation MUST be min(3, 2) = 2
    // BEFORE the runner executes.
    let (grant, _commit) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 2,
                requested_events: 3,
                caller_resume: None,
                now_monotonic_ms: 10,
                run_expiry_ms: 1_000,
            },
        )
        .expect("reserve succeeds");
    assert_eq!(grant.reserved_events, 2);
    assert_eq!(grant.generation, 1);

    // Inspect store BEFORE invoking any runner: durable Reserved(2) is already committed.
    let pre_dispatch = ledger
        .load_run(&store, run)
        .expect("reservation must be durable before dispatch");
    assert_eq!(
        pre_dispatch.status,
        SliceRunStatus::Reserved {
            reserved_events: 2,
            resume: None,
        }
    );

    // Dispatch with quantum=3: runner receives event_limit = min(3, 2) = 2.
    let runner = CountingRunner::new(100);
    let mut dispatcher = SliceDispatcher::new(limits(2, 5_000), cell, 64 * 1024);
    let work = WorldWork::new(
        WorldAddr::new(WorldId::new(1)),
        Digest::hash(b"input-1"),
        None,
        grant,
    );
    let report = dispatcher
        .dispatch_slice(
            &mut store,
            &runner,
            work,
            SliceDispatchConfig {
                quantum: 3,
                working_bytes: 1_024,
                result_bytes: 0,
            },
            || DeadlineDuration::ZERO,
            |_| {},
        )
        .expect("dispatch succeeds");
    assert_eq!(runner.observed_event_limit.load(Ordering::SeqCst), 2);
    assert_eq!(report.settled.consumed_total, 2);
    assert_eq!(report.settled.remaining_events, 0);
    eprintln!(
        "reserve_before_dispatch: verified durable Reserved(min(3,2)=2) committed before runner call"
    );
}

// ------------------------------------------------------------ Test 2: settle_and_fence

#[test]
fn settle_and_fence() {
    let cell = job_cell();
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cell);
    let run = Digest::hash(b"run-settle-fence");

    let (grant1, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 10,
                requested_events: 4,
                caller_resume: None,
                now_monotonic_ms: 10,
                run_expiry_ms: 1_000,
            },
        )
        .unwrap();
    assert_eq!(grant1.generation, 1);

    let cp1 = snap(b"cp-after-2");
    let out1 = WorldSliceOutcome::Yielded {
        events: 2,
        resume: cp1,
    };
    let (settled1, _, _) = ledger
        .settle_slice(&mut store, &grant1, &out1, false)
        .expect("settle gen 1");
    assert_eq!(settled1.consumed_total, 2);
    assert_eq!(settled1.remaining_events, 8);

    // Reserve generation 2 from verified checkpoint cp1.
    let (grant2, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 10,
                requested_events: 4,
                caller_resume: Some(cp1),
                now_monotonic_ms: 20,
                run_expiry_ms: 1_000,
            },
        )
        .expect("gen 2 reserved");
    assert_eq!(grant2.generation, 2);

    // A stale return carrying old generation 1 MUST be rejected (cannot spend a second grant).
    let stale_err = ledger
        .settle_slice(&mut store, &grant1, &out1, false)
        .expect_err("stale generation 1 return must be rejected");
    assert_eq!(
        stale_err,
        SliceJobError::StaleGeneration {
            expected: 2,
            supplied: 1,
        }
    );
    eprintln!(
        "settle_and_fence: verified settlement to 2, generation 2 fenced, stale gen 1 rejected"
    );
}

// ------------------------------------------------------------ Test 3: indeterminate_consumes_reservation

#[test]
fn indeterminate_consumes_reservation() {
    let cell = job_cell();
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cell);
    let run = Digest::hash(b"run-indeterminate");

    // Reserve 5 out of 6 total events.
    let (grant, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 6,
                requested_events: 5,
                caller_resume: None,
                now_monotonic_ms: 10,
                run_expiry_ms: 1_000,
            },
        )
        .unwrap();
    assert_eq!(grant.reserved_events, 5);

    // Runner returns Failed { events: None } -> full reservation (5) is consumed!
    let failed = WorldSliceOutcome::failed(RefusalCode::RC_610, None).unwrap();
    let (settled, receipt, _) = ledger
        .settle_slice(&mut store, &grant, &failed, false)
        .expect("indeterminate failure settles cleanly");
    assert_eq!(settled.consumed_total, 5);
    assert_eq!(settled.remaining_events, 1);
    assert!(matches!(
        settled.status,
        SliceRunStatus::Failed {
            consumed_events: 5,
            indeterminate: true,
            ..
        }
    ));
    assert!(matches!(receipt, JobReceipt::Failed { .. }));

    // Next continuation can reserve at most the 1 remaining event (never re-spending the 5).
    let (next_grant, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 6,
                requested_events: 5,
                caller_resume: None,
                now_monotonic_ms: 20,
                run_expiry_ms: 1_000,
            },
        )
        .unwrap();
    assert_eq!(next_grant.reserved_events, 1);
    eprintln!(
        "indeterminate_consumes_reservation: verified Failed(events=None) consumes full reservation"
    );
}

// ------------------------------------------------------------ Test 4: caller_checkpoint_refused

#[test]
fn caller_checkpoint_refused() {
    let cell = job_cell();
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cell);
    let run = Digest::hash(b"run-checkpoint-guard");

    let (grant1, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 10,
                requested_events: 3,
                caller_resume: None,
                now_monotonic_ms: 10,
                run_expiry_ms: 1_000,
            },
        )
        .unwrap();
    let verified_cp = snap(b"verified-cp-1");
    ledger
        .settle_slice(
            &mut store,
            &grant1,
            &WorldSliceOutcome::Yielded {
                events: 3,
                resume: verified_cp,
            },
            false,
        )
        .unwrap();

    // Caller tries to rewind using an arbitrary checkpoint not equal to `verified_cp`.
    let forged_cp = snap(b"caller-forged-cp");
    let err = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 10,
                requested_events: 3,
                caller_resume: Some(forged_cp),
                now_monotonic_ms: 20,
                run_expiry_ms: 1_000,
            },
        )
        .expect_err("caller-supplied checkpoint must be refused");
    assert_eq!(
        err,
        SliceJobError::CheckpointMismatch {
            expected: Some(verified_cp),
            supplied: Some(forged_cp),
        }
    );

    // Also verify dispatch refuses a `WorldWork` whose `resume` differs from `grant.resume`.
    let (grant2, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 10,
                requested_events: 3,
                caller_resume: Some(verified_cp),
                now_monotonic_ms: 21,
                run_expiry_ms: 1_000,
            },
        )
        .unwrap();
    let mut dispatcher = SliceDispatcher::new(limits(10, 5_000), cell, 64 * 1024);
    let bad_work = WorldWork::new(
        WorldAddr::new(WorldId::new(2)),
        Digest::hash(b"input-2"),
        Some(forged_cp),
        grant2,
    );
    let runner = CountingRunner::new(100);
    let dispatch_err = dispatcher
        .dispatch_slice(
            &mut store,
            &runner,
            bad_work,
            SliceDispatchConfig {
                quantum: 3,
                working_bytes: 1_024,
                result_bytes: 0,
            },
            || DeadlineDuration::ZERO,
            |_| {},
        )
        .expect_err("mismatched WorldWork.resume vs grant.resume must be refused");
    assert_eq!(
        dispatch_err,
        SliceJobError::CheckpointMismatch {
            expected: Some(verified_cp),
            supplied: Some(forged_cp),
        }
    );
    eprintln!(
        "caller_checkpoint_refused: verified forged checkpoints cannot reserve or spend a grant"
    );
}

// ------------------------------------------------------------ Test 5: wall_allowance_monotonic

#[test]
fn wall_allowance_monotonic() {
    let cell = job_cell();
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cell);
    let run = Digest::hash(b"run-wall-monotonic");

    let (grant, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 100,
                requested_events: 50,
                caller_resume: None,
                now_monotonic_ms: 0,
                run_expiry_ms: 10_000,
            },
        )
        .unwrap();

    // Monotonic elapsed clock crosses `wall_limit_ms = 50` on the 4th event check.
    let mut dispatcher = SliceDispatcher::new(limits(100, 50), cell, 64 * 1024);
    let runner = CountingRunner::new(100);
    let work = WorldWork::new(
        WorldAddr::new(WorldId::new(3)),
        Digest::hash(b"input-3"),
        None,
        grant,
    );
    let polls = Cell::new(0u64);
    let report = dispatcher
        .dispatch_slice(
            &mut store,
            &runner,
            work,
            SliceDispatchConfig {
                quantum: 50,
                working_bytes: 2_048,
                result_bytes: 0,
            },
            || {
                let p = polls.get();
                polls.set(p + 1);
                // 0, 20, 40, 60 ms -> expires on poll 3 (after 3 events).
                DeadlineDuration::from_millis(p * 20)
            },
            |_| {},
        )
        .expect("wall-expired slice drains cleanly");

    assert!(matches!(
        report.outcome,
        WorldSliceOutcome::Stopped { events: 3, .. }
    ));
    let retained_cp = match report.receipt {
        JobReceipt::Cancelled {
            last_safe_snapshot: Some(cp),
        } => cp,
        other => panic!("expected Cancelled with retained snapshot, got {other:?}"),
    };
    assert!(matches!(
        report.settled.status,
        SliceRunStatus::Stopped {
            checkpoint,
            last_consumed: 3,
            wall_expired: true,
        } if checkpoint == retained_cp
    ));
    assert_eq!(dispatcher.byte_accounts().snapshot().working_bytes, 0);

    // Separately budgeted continuation can pick up from `retained_cp`.
    let (cont_grant, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 100,
                requested_events: 10,
                caller_resume: Some(retained_cp),
                now_monotonic_ms: 100,
                run_expiry_ms: 10_000,
            },
        )
        .expect("continuation from retained checkpoint succeeds");
    assert_eq!(cont_grant.resume, Some(retained_cp));
    assert_eq!(cont_grant.generation, 2);
    eprintln!(
        "wall_allowance_monotonic: verified monotonic wall expiry ends admission and retains checkpoint"
    );
}

// ------------------------------------------------------------ Test 6: bytes_transfer_atomic

#[test]
fn bytes_transfer_atomic() {
    let cell = job_cell();
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cell);
    let run = Digest::hash(b"run-bytes-atomic");

    let (grant, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 10,
                requested_events: 10,
                caller_resume: None,
                now_monotonic_ms: 0,
                run_expiry_ms: 10_000,
            },
        )
        .unwrap();

    let mut dispatcher = SliceDispatcher::new(limits(10, 5_000), cell, 64 * 1024);
    let runner = CountingRunner::new(4);
    let work = WorldWork::new(
        WorldAddr::new(WorldId::new(4)),
        Digest::hash(b"input-4"),
        None,
        grant,
    );

    let mut trace: Vec<ByteAccountSnapshot> = Vec::new();
    let report = dispatcher
        .dispatch_slice(
            &mut store,
            &runner,
            work,
            SliceDispatchConfig {
                quantum: 10,
                working_bytes: 8_192,
                result_bytes: 2_048,
            },
            || DeadlineDuration::ZERO,
            |snap| trace.push(snap),
        )
        .expect("slice finishes cleanly");

    assert!(matches!(report.outcome, WorldSliceOutcome::Finished { .. }));
    assert!(
        trace.len() >= 2,
        "expected reserve and atomic transfer snapshots, saw {trace:?}"
    );
    assert_eq!(
        trace[0],
        ByteAccountSnapshot {
            working_bytes: 8_192,
            retained_result_bytes: 0,
        }
    );
    // CRITICAL PO-RT-1 invariant (kills mut-rt-release-before-transfer):
    // NO intermediate observation may ever show both accounts at zero!
    for (idx, snap) in trace.iter().enumerate() {
        assert!(
            snap.working_bytes + snap.retained_result_bytes > 0,
            "uncharged byte window observed at step {idx}: {snap:?} (trace={trace:?})"
        );
    }
    assert_eq!(
        *trace.last().unwrap(),
        ByteAccountSnapshot {
            working_bytes: 0,
            retained_result_bytes: 2_048,
        }
    );
    eprintln!("bytes_transfer_atomic: verified atomic working->retained transfer across {trace:?}");
}

// ------------------------------------------------------------ Test 7: persist_per_slice

#[test]
fn persist_per_slice() {
    let cell = job_cell();
    let mut store = MemoryStore::new();
    let run = Digest::hash(b"run-persist-per-slice");
    let mut dispatcher = SliceDispatcher::new(limits(50_000, 60_000), cell, 64 * 1024);
    let runner = CountingRunner::new(50_000);

    // 5 slices of 10,000 events = 50,000 events total.
    let report = dispatcher
        .run_slice_group(
            &mut store,
            &runner,
            SliceGroupRequest {
                run,
                address: WorldAddr::new(WorldId::new(5)),
                input_root: Digest::hash(b"input-50k"),
                initial_resume: None,
                slice_quantum: 10_000,
                group_slices: 5,
                now_monotonic_ms: 0,
                run_expiry_ms: 60_000,
                working_bytes: 4_096,
                result_bytes: 1_024,
            },
            || DeadlineDuration::ZERO,
        )
        .expect("5-slice 50k-event group succeeds");

    assert_eq!(report.slices_executed, 5);
    assert_eq!(report.settled.consumed_total, 50_000);
    assert_eq!(report.settled.remaining_events, 0);
    assert!(matches!(report.outcome, WorldSliceOutcome::Finished { .. }));
    assert!(
        report.ledger_writes <= 5,
        "ledger writes ({}) must be <= slices (5), never per event (50,000)",
        report.ledger_writes
    );
    eprintln!(
        "persist_per_slice: verified 5 slices x 10,000 events = 50,000 events persisted in {} ledger writes (<= 5)",
        report.ledger_writes
    );
}

// ------------------------------------------------------------ Test 8: grant_stripped

#[test]
fn grant_stripped() {
    let cell = job_cell();
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cell);
    let run = Digest::hash(b"run-grant-stripped");

    let (grant, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 10,
                requested_events: 5,
                caller_resume: None,
                now_monotonic_ms: 0,
                run_expiry_ms: 5_000,
            },
        )
        .unwrap();
    let work = WorldWork::new(
        WorldAddr::new(WorldId::new(8)),
        Digest::hash(b"input-8"),
        None,
        grant,
    );
    assert!(work.has_grant());

    let runner = CountingRunner::new(5);
    let mut dispatcher = SliceDispatcher::new(limits(10, 5_000), cell, 64 * 1024);
    dispatcher
        .dispatch_slice(
            &mut store,
            &runner,
            work,
            SliceDispatchConfig {
                quantum: 5,
                working_bytes: 1_024,
                result_bytes: 512,
            },
            || DeadlineDuration::ZERO,
            |_| {},
        )
        .expect("dispatch strips grant");

    assert!(
        !runner.observed_has_grant.load(Ordering::SeqCst),
        "no WorldSliceGrant field may ever reach WorldRunner::run_slice"
    );
    eprintln!("grant_stripped: verified WorldSliceGrant stripped before invoking WorldRunner");
}

// ------------------------------------------------------------ Test 9: failed_code_registered

#[test]
fn failed_code_registered() {
    // Unregistered code in valid family range (e.g. 899) MUST be refused at construction.
    let unregistered = RefusalCode::new_in_family_range(899).unwrap();
    assert_eq!(
        RegisteredRefusalCode::new(unregistered),
        Err(SliceJobError::UnregisteredRefusalCode(unregistered))
    );
    assert_eq!(
        WorldSliceOutcome::failed(unregistered, Some(1)),
        Err(SliceJobError::UnregisteredRefusalCode(unregistered))
    );

    // Registered code (RC-610, exit 3) constructs cleanly with its exit class.
    let ok = WorldSliceOutcome::failed(RefusalCode::RC_610, Some(1))
        .expect("registered RC-610 constructs cleanly");
    match ok {
        WorldSliceOutcome::Failed { code, events } => {
            assert_eq!(code.code(), RefusalCode::RC_610);
            assert_eq!(code.exit(), Some(ExitCode::REFUSAL));
            assert_eq!(events, Some(1));
        }
        other => panic!("expected Failed, got {other:?}"),
    }
    eprintln!(
        "failed_code_registered: verified unregistered RC-899 rejected and registered RC-610 preserves exit class"
    );
}

// ------------------------------------------------------------ Real asupersync spawn_blocking_drained check

#[test]
fn drained_blocking_dispatch_on_asupersync_runtime() {
    let rt = asupersync::runtime::RuntimeBuilder::current_thread()
        .blocking_threads(1, 2)
        .build()
        .expect("build asupersync runtime");

    let cell = job_cell();
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cell);
    let run = Digest::hash(b"run-asup-drained");
    let (grant, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 20,
                requested_events: 20,
                caller_resume: None,
                now_monotonic_ms: 0,
                run_expiry_ms: 10_000,
            },
        )
        .unwrap();
    let work = WorldWork::new(
        WorldAddr::new(WorldId::new(99)),
        Digest::hash(b"input-asup"),
        None,
        grant,
    );
    let runner = Arc::new(CountingRunner::new(12));
    let mut dispatcher = SliceDispatcher::new(limits(20, 10_000), cell, 64 * 1024);

    let cx = rt
        .handle()
        .request_cx_with_budget(asupersync::Budget::INFINITE);
    let report = rt
        .block_on(dispatcher.dispatch_slice_drained(
            &cx,
            &mut store,
            Arc::clone(&runner),
            work,
            SliceDispatchConfig {
                quantum: 20,
                working_bytes: 4_096,
                result_bytes: 1_024,
            },
        ))
        .expect("drained blocking dispatch succeeds");

    assert!(!runner.observed_has_grant.load(Ordering::SeqCst));
    assert!(matches!(
        report.outcome,
        WorldSliceOutcome::Finished { events: 12, .. }
    ));
    assert_eq!(dispatcher.byte_accounts().snapshot().working_bytes, 0);
    assert_eq!(
        dispatcher.byte_accounts().snapshot().retained_result_bytes,
        1_024
    );
    eprintln!(
        "drained_blocking_dispatch_on_asupersync_runtime: verified real Cx::spawn_blocking_drained execution"
    );
}
