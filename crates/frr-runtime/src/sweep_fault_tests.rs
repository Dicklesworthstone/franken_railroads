#![cfg(test)]
//! Store faults and abandoned owners must not lose accounting or spend foreign grants.

use super::tests::{cells, config, daemon, plan, runtime};
use super::*;
use crate::admission::ReservationRecord;
use frr_core::ids::AnchorRef;
use frr_store::{
    BlobRef, CellFault, CellWriter, CommittedPrefix, GENESIS_COMMIT_REF, IdemRow, ReaderPin,
    memory::MemoryStore,
};
use std::{
    future::Future,
    pin::Pin,
    sync::{Condvar, atomic::AtomicUsize},
    task::{Context, Poll, Wake, Waker},
};

struct ObservedRunner {
    calls: AtomicUsize,
    panic: bool,
}

impl ObservedRunner {
    fn new(panic: bool) -> Self {
        Self {
            calls: AtomicUsize::new(0),
            panic,
        }
    }
}

impl WorldRunner for ObservedRunner {
    fn run_slice(
        &self,
        work: WorldWork,
        event_limit: u64,
        _stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        self.calls.fetch_add(1, Ordering::SeqCst);
        assert!(!work.has_grant());
        assert!(event_limit > 0);
        assert!(
            !self.panic,
            "injected world failure after its grant was reserved"
        );
        WorldSliceOutcome::Finished {
            events: 1,
            output_root: Digest::hash(b"fault-test-world-output"),
        }
    }
}

fn assert_no_world_or_manifest<S: SweepStore>(pool: &SweepPool<S>) {
    assert_eq!(pool.byte_accounts().working_bytes, 0);
    assert_eq!(pool.byte_accounts().retained_result_bytes, 0);
    assert_eq!(
        pool.inspect(|store| store.head(cells().results)),
        GENESIS_COMMIT_REF
    );
}

#[test]
fn foreign_unsettled_grant_survives_refused_dispatch_without_being_spent() {
    let rt = runtime();
    let owner = daemon(&rt);
    let scenario = plan(901, 1);
    let run = scenario.run(&scenario.worlds[0]);
    let pool = SweepPool::new(MemoryStore::new(), config(1), cells(), 1_000_000).unwrap();
    let runner = Arc::new(ObservedRunner::new(false));
    let handle = pool.start(&owner, scenario, Arc::clone(&runner)).unwrap();

    // The current-thread driver has not been polled. Introduce a foreign grant
    // after start's preflight so dispatch and its cleanup must both refuse it.
    let mut ledger = SliceLedger::new(cells().slices);
    let (grant, _) = {
        let mut state = locked(&pool.inner.state);
        ledger
            .reserve_slice(
                &mut state.store,
                ReserveRequest {
                    run,
                    initial_cap: 11,
                    requested_events: 3,
                    caller_resume: None,
                    now_monotonic_ms: 0,
                    run_expiry_ms: 100_000,
                },
            )
            .unwrap()
    };
    let (before, slice_head) = pool.inspect(|store| {
        (
            ledger.try_load_run(store, run).unwrap().unwrap(),
            store.head(cells().slices),
        )
    });
    let report = rt.block_on(handle.wait()).unwrap();

    assert!(matches!(report.receipt, JobReceipt::Failed { .. }));
    assert!(report.worlds().is_empty());
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    pool.inspect(|store| {
        assert_eq!(store.head(cells().slices), slice_head);
        assert_eq!(ledger.try_load_run(store, run).unwrap().unwrap(), before);
        ledger.validate_grant(store, &grant).unwrap();
    });
    assert_no_world_or_manifest(&pool);
    assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 0);
    drop(report);
    eprintln!("refused dispatch preserved the exact foreign reservation without invoking a runner");
}

#[test]
fn preexisting_reserved_history_refuses_start_before_any_admission_or_runner_call() {
    let rt = runtime();
    let owner = daemon(&rt);
    let scenario = plan(908, 1);
    let address = scenario.worlds[0].address;
    let run = scenario.run(&scenario.worlds[0]);
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cells().slices);
    let (grant, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 11,
                requested_events: 3,
                caller_resume: None,
                now_monotonic_ms: 0,
                run_expiry_ms: 100_000,
            },
        )
        .unwrap();
    let before = ledger.try_load_run(&store, run).unwrap().unwrap();
    let slice_head = store.head(cells().slices);
    let pool = SweepPool::new(store, config(1), cells(), 1_000_000).unwrap();
    let runner = Arc::new(ObservedRunner::new(false));
    let error = match pool.start(&owner, scenario, Arc::clone(&runner)) {
        Ok(_) => panic!("recovery history must refuse a fresh start"),
        Err(error) => error,
    };
    assert!(
        matches!(error, SweepError::RecoveryRequired { world, checkpoint: None } if world == address)
    );
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 0);
    assert_eq!(pool.admission_metrics().occupancy.finalizer, 0);
    assert_eq!(locked(&pool.inner.state).reserved_results, 0);
    pool.inspect(|store| {
        assert_eq!(store.head(cells().admission), GENESIS_COMMIT_REF);
        assert_eq!(store.head(cells().slices), slice_head);
        assert_eq!(ledger.try_load_run(store, run).unwrap().unwrap(), before);
        ledger.validate_grant(store, &grant).unwrap();
    });
    assert_no_world_or_manifest(&pool);
}

#[test]
fn panicking_drained_worker_charges_only_its_own_outstanding_slice() {
    let rt = runtime();
    let owner = daemon(&rt);
    for mode in [
        SweepMode::Drained,
        SweepMode::Offline,
        SweepMode::ScopedCpu(NonZeroUsize::MIN),
    ] {
        let scenario = plan(902, 1);
        let run = scenario.run(&scenario.worlds[0]);
        let cap = scenario.limits.events_per_world;
        let reserved = scenario.slice_quantum.min(cap);
        let pool = SweepPool::new(MemoryStore::new(), config(1), cells(), 1_000_000).unwrap();
        let runner = Arc::new(ObservedRunner::new(true));
        let handle = pool
            .start_in(&owner, scenario, Arc::clone(&runner), mode)
            .unwrap();
        let report = rt.block_on(handle.wait()).unwrap();

        assert!(matches!(report.receipt, JobReceipt::Failed { .. }));
        assert_eq!(runner.calls.load(Ordering::SeqCst), 1);
        let record = pool.inspect(|store| {
            SliceLedger::new(cells().slices)
                .try_load_run(store, run)
                .unwrap()
                .unwrap()
        });
        assert_eq!(record.consumed_total, reserved);
        assert_eq!(record.remaining_events, cap - reserved);
        assert!(matches!(
            record.status,
            SliceRunStatus::Failed {
                consumed_events,
                indeterminate: true,
                retained_checkpoint: None,
                ..
            } if consumed_events == reserved
        ));
        assert_no_world_or_manifest(&pool);
        assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 0);
        assert_eq!(pool.admission_metrics().occupancy.finalizer, 0);
        drop(report);
        assert_eq!(pool.byte_accounts().working_bytes, 0);
        eprintln!("{mode:?} worker panic fenced and charged its exact owned reservation");
    }
}

#[derive(Clone)]
struct RetirementFault {
    enabled: Arc<AtomicBool>,
    attempts: Arc<AtomicUsize>,
    diagnostics: Arc<AtomicBool>,
}

struct FaultStore {
    inner: MemoryStore,
    fault: RetirementFault,
    admission: CellId,
}

struct FaultWriter {
    inner: Box<dyn CellWriter>,
    fault: RetirementFault,
    admission: bool,
    diagnostic: bool,
}

impl CellWriter for FaultWriter {
    fn commit(&mut self, write: CellWrite) -> Result<CellCommitRef, CellFault> {
        let retirement = self.admission
            && ReservationRecord::decode(write.proposal.disposition())
                .is_some_and(|row| row.class == RequestClass::Batch && row.seq == 1);
        if (retirement && self.fault.enabled.load(Ordering::SeqCst))
            || (self.diagnostic && self.fault.diagnostics.load(Ordering::SeqCst))
        {
            self.fault.attempts.fetch_add(1, Ordering::SeqCst);
            return Err(CellFault::Durability);
        }
        self.inner.commit(write)
    }
}

impl CellRead for FaultStore {
    fn head(&self, cell: CellId) -> CellCommitRef {
        self.inner.head(cell)
    }

    fn resolve(&self, cell: CellId, anchor: AnchorRef) -> Option<CommittedPrefix> {
        self.inner.resolve(cell, anchor)
    }

    fn pin(&self, cell: CellId, anchor: AnchorRef) -> Option<ReaderPin> {
        self.inner.pin(cell, anchor)
    }
}

impl BlobStore for FaultStore {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        self.inner.read(blob)
    }
}

impl IdemRowStore for FaultStore {
    fn lookup(&self, key: &IdemKey) -> Option<IdemRow> {
        self.inner.lookup(key)
    }
}

impl Lease for FaultStore {
    fn acquire(&mut self, cell: CellId) -> Result<(Box<dyn CellWriter>, u64), CellFault> {
        let (inner, epoch) = self.inner.acquire(cell)?;
        Ok((
            Box::new(FaultWriter {
                inner,
                fault: self.fault.clone(),
                admission: cell == self.admission,
                diagnostic: cell == cells().diagnostics,
            }),
            epoch,
        ))
    }

    fn current_epoch(&self, cell: CellId) -> u64 {
        self.inner.current_epoch(cell)
    }
}

#[test]
fn failed_world_retirement_has_an_owner_and_can_recover_without_an_ownerless_wait() {
    let rt = runtime();
    let owner = daemon(&rt);
    let fault = RetirementFault {
        enabled: Arc::new(AtomicBool::new(true)),
        attempts: Arc::new(AtomicUsize::new(0)),
        diagnostics: Arc::new(AtomicBool::new(false)),
    };
    let store = FaultStore {
        inner: MemoryStore::new(),
        fault: fault.clone(),
        admission: cells().admission,
    };
    let pool = SweepPool::new(store, config(1), cells(), 1_000_000).unwrap();
    let runner = Arc::new(ObservedRunner::new(false));
    let first = pool
        .start(&owner, plan(903, 1), Arc::clone(&runner))
        .unwrap();
    let failed = rt.block_on(first.wait()).unwrap();
    assert!(matches!(failed.receipt, JobReceipt::Failed { .. }));
    assert_eq!(runner.calls.load(Ordering::SeqCst), 1);
    assert_eq!(fault.attempts.load(Ordering::SeqCst), 1);
    assert_no_world_or_manifest(&pool);
    assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 1);
    {
        let state = locked(&pool.inner.state);
        assert_eq!(state.live_workers, 0);
        assert_eq!(state.failed_retirements.len(), 1);
        assert_eq!(
            state.failed_retirements[0].disposition,
            ReservationDisposition::Committed {
                artifact: Digest::hash(b"fault-test-world-output")
            }
        );
    }
    assert!(pool.recover_retirements().is_err());
    assert_eq!(fault.attempts.load(Ordering::SeqCst), 2);
    assert_eq!(locked(&pool.inner.state).failed_retirements.len(), 1);
    drop(failed);

    // The autonomous driver may already have observed the same denial. Poll
    // once to prove this retired, retained permit cannot cause an ownerless
    // wait; cancellation is valid only after the driver's primary denial.
    let denied = pool
        .start(&owner, plan(904, 1), Arc::clone(&runner))
        .unwrap();
    let cx = rt
        .handle()
        .request_cx_with_budget(asupersync::Budget::INFINITE);
    let mut acquisition =
        Box::pin(
            pool.inner
                .acquire(&cx, &denied.shared, &denied.shared.plan.worlds[0], true),
        );
    let mut task = Context::from_waker(Waker::noop());
    match Pin::as_mut(&mut acquisition).poll(&mut task) {
        Poll::Ready(Err(SweepError::Admission(_))) => {}
        Poll::Ready(Err(SweepError::Cancelled)) => {
            let primary = locked(&denied.shared.state).failure.clone();
            assert!(
                matches!(primary.as_ref(), Some(SweepError::Admission(_))),
                "driver cancellation must preserve its primary admission denial: {primary:?}"
            );
        }
        other => {
            panic!("a retired permit without a live worker must refuse immediately: {other:?}")
        }
    }
    drop(acquisition);
    assert_eq!(runner.calls.load(Ordering::SeqCst), 1);

    // Keep the fault active until the actual driver has published its terminal
    // failure. Repair cannot turn this already-denied sweep into a success.
    let refused = rt.block_on(denied.wait()).unwrap();
    assert!(matches!(refused.receipt, JobReceipt::Failed { .. }));
    assert!(refused.worlds().is_empty());
    assert_eq!(refused.progress.phase, SweepPhase::Failed);
    assert_eq!(refused.progress.admitted, 0);
    assert_eq!(refused.progress.active, 0);
    assert_eq!(refused.progress.finished, 0);
    let primary = locked(&denied.shared.state).failure.clone();
    assert!(
        matches!(primary.as_ref(), Some(SweepError::Admission(_))),
        "the autonomous driver must fail on admission, not another cause: {primary:?}"
    );
    assert_eq!(runner.calls.load(Ordering::SeqCst), 1);
    assert_eq!(fault.attempts.load(Ordering::SeqCst), 2);
    assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 1);
    assert_eq!(pool.admission_metrics().occupancy.finalizer, 0);
    {
        let state = locked(&pool.inner.state);
        assert_eq!(state.live_workers, 0);
        assert_eq!(state.failed_retirements.len(), 1);
    }
    assert_no_world_or_manifest(&pool);
    drop(refused);

    fault.enabled.store(false, Ordering::SeqCst);
    assert_eq!(pool.recover_retirements().unwrap(), 1);
    assert_eq!(pool.recover_retirements().unwrap(), 0);
    assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 0);
    let recovered = pool
        .start(&owner, plan(909, 1), Arc::clone(&runner))
        .unwrap();
    assert_ne!(recovered.id(), denied.id());
    let completed = rt.block_on(recovered.wait()).unwrap();
    assert!(matches!(completed.receipt, JobReceipt::Complete { .. }));
    assert_eq!(completed.worlds().len(), 1);
    assert_eq!(
        completed.worlds()[0].output_root,
        Digest::hash(b"fault-test-world-output")
    );
    assert_eq!(completed.progress.admitted, 1);
    assert_eq!(completed.progress.finished, 1);
    assert_eq!(completed.progress.active, 0);
    assert_eq!(runner.calls.load(Ordering::SeqCst), 2);
    assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 0);
    assert_eq!(pool.admission_metrics().occupancy.finalizer, 0);
    assert!(locked(&pool.inner.state).failed_retirements.is_empty());
    drop(completed);
    assert_eq!(pool.byte_accounts().working_bytes, 0);
    assert_eq!(pool.byte_accounts().retained_result_bytes, 0);
    eprintln!(
        "failed retirement remained owned, driver admission failed without a dead wait, and a fresh sweep completed after one repair"
    );
}

/// Prepare the real durable finalizer and shared state without polling a driver.
/// The tests can then drop the exact owner that a rejected spawn factory holds.
fn prepared_job<S: SweepStore>(
    pool: &SweepPool<S>,
    mut scenario: SweepPlan,
) -> (SweepHandle<S>, DriverOwner<S>) {
    let projected_results = scenario.validate().unwrap();
    let id = scenario.id();
    let binding = scenario.binding();
    let now = pool.inner.now();
    let expiry_ms = now.checked_add(scenario.limits.wall_limit_ms).unwrap();
    let count = scenario.worlds.len();
    let shared = {
        let mut state = locked(&pool.inner.state);
        let mut request = scenario.request.clone();
        request.class = RequestClass::Finalizer;
        request.idem_key = scoped_key(b"frr.runtime.sweep/finalizer/v1\0", id, &[]);
        request.read_set = binding;
        request.input_bytes = 0;
        request.projected_output_bytes = projected_results;
        request.active_worlds = 0;
        request.retained_results = 0;
        let PoolState {
            admitter, store, ..
        } = &mut *state;
        let finalizer = admitter.admit(&request, now, store).unwrap();
        state.reserved_results += count;
        state.reserved_result_bytes += projected_results;
        let shared = Arc::new(Shared {
            mode: SweepMode::Drained,
            plan: scenario,
            binding,
            expiry_ms,
            projected_results,
            cancel: AtomicBool::new(false),
            explicit_cancel: AtomicBool::new(false),
            owner_dropped: AtomicBool::new(false),
            state: Mutex::new(JobState {
                progress: SweepProgress {
                    measurements: SweepMeasurements::default(),
                    phase: SweepPhase::Queued,
                    enrolled: count,
                    admitted: 0,
                    active: 0,
                    finished: 0,
                    receipt: None,
                    stop_scheduling_ms: None,
                    drain_ms: None,
                },
                finalizer: Some(finalizer),
                working_bytes: 0,
                retained_bytes: 0,
                checkpoints: BTreeMap::new(),
                cancellation_at: None,
                audit_seq: 0,
                failure: None,
                result: None,
                taken: false,
                waiters: Vec::new(),
                allocation_released: false,
            }),
            driver: Mutex::new(None),
        });
        state.jobs.insert(
            id,
            JobEntry {
                weak: Arc::downgrade(&shared),
                enrolled: count,
                binding,
                principal: shared.plan.request.principal,
                compartment: shared.plan.compartment,
            },
        );
        shared
    };
    let owner = DriverOwner {
        pool: Arc::clone(&pool.inner),
        shared: Arc::clone(&shared),
        armed: true,
    };
    (
        SweepHandle {
            pool: Arc::clone(&pool.inner),
            shared,
        },
        owner,
    )
}

#[test]
fn dropping_an_unpolled_driver_after_its_observers_releases_its_real_finalizer() {
    let pool = SweepPool::new(MemoryStore::new(), config(1), cells(), 1_000_000).unwrap();
    let (handle, owner) = prepared_job(&pool, plan(905, 1));
    let weak = Arc::downgrade(&handle.shared);
    let polled = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&polled);
    let future = async move {
        let _owner = owner;
        observed.fetch_add(1, Ordering::SeqCst);
        std::future::pending::<()>().await;
    };
    assert_eq!(pool.admission_metrics().occupancy.finalizer, 1);
    assert_eq!(locked(&pool.inner.state).reserved_results, 1);
    drop(handle);
    drop(future);

    assert_eq!(polled.load(Ordering::SeqCst), 0);
    assert!(weak.upgrade().is_none());
    assert_eq!(pool.admission_metrics().occupancy.finalizer, 0);
    let state = locked(&pool.inner.state);
    assert_eq!(state.reserved_results, 0);
    assert_eq!(state.reserved_result_bytes, 0);
    assert!(state.failed_retirements.is_empty());
    assert!(state.abandoned.is_empty());
    drop(state);
    assert_no_world_or_manifest(&pool);
    eprintln!(
        "an unpolled driver capture retained and retired the actual finalizer after observer loss"
    );
}

#[derive(Default)]
struct GateState {
    entered: bool,
    released: bool,
    entry_waker: Option<Waker>,
}

#[derive(Default)]
struct WorkerGate {
    state: Mutex<GateState>,
    released: Condvar,
}

impl WorkerGate {
    fn block(&self) {
        let wake = {
            let mut state = locked(&self.state);
            state.entered = true;
            state.entry_waker.take()
        };
        if let Some(wake) = wake {
            wake.wake();
        }
        let mut state = locked(&self.state);
        while !state.released {
            state = self
                .released
                .wait(state)
                .unwrap_or_else(|poison| poison.into_inner());
        }
    }

    fn release(&self) {
        locked(&self.state).released = true;
        self.released.notify_all();
    }

    async fn entered_or_retired(
        &self,
        worker: &mut TaskHandle<Outcome<Vec<WorldResult>, SweepError>>,
    ) {
        poll_fn(|cx| {
            {
                let mut state = locked(&self.state);
                if state.entered {
                    return Poll::Ready(());
                }
                state.entry_waker = Some(cx.waker().clone());
            }
            if let Poll::Ready(terminal) = worker.poll_join(cx) {
                panic!("world retired before entering the gate: {terminal:?}");
            }
            Poll::Pending
        })
        .await;
    }
}

/// Lives outside block_on, so a failed assertion cannot strand a blocking worker
/// while the runtime itself is being dropped during unwinding.
struct ReleaseOnDrop(Arc<WorkerGate>);

impl Drop for ReleaseOnDrop {
    fn drop(&mut self) {
        self.0.release();
    }
}

struct GatedRunner {
    gate: Arc<WorkerGate>,
}

impl WorldRunner for GatedRunner {
    fn run_slice(
        &self,
        work: WorldWork,
        event_limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        assert!(!work.has_grant());
        assert!(event_limit >= 1);
        self.gate.block();
        assert!(
            stop(),
            "the owner must stop scheduling before releasing its worker"
        );
        WorldSliceOutcome::Stopped {
            events: 1,
            resume: SnapshotRef::from_digest(Digest::hash(b"fault-test-drained-checkpoint")),
        }
    }
}

fn spawn_mapper<S: SweepStore>(
    rt: &asupersync::runtime::Runtime,
    handle: &SweepHandle<S>,
    runner: Arc<GatedRunner>,
) -> TaskHandle<Outcome<Vec<WorldResult>, SweepError>> {
    let root = rt
        .handle()
        .request_cx_with_budget(asupersync::Budget::INFINITE);
    let region = SweepRegion::new(&root).unwrap();
    let cx = {
        let _restricted = region.cx().clone().set_current_restricted();
        Cx::current().unwrap()
    };
    region
        .verify_dispatch(RegionCeiling::from_effective(cx.capabilities()))
        .unwrap();
    let pool = Arc::clone(&handle.pool);
    let shared = Arc::clone(&handle.shared);
    cx.spawn_in(&cx.scope(), move |cx| async move {
        pool.map_worlds(cx, shared, 0..1, runner).await
    })
    .unwrap()
}

fn assert_owned_worker<S: SweepStore>(pool: &SweepPool<S>, handle: &SweepHandle<S>) {
    assert_eq!(handle.progress().active, 1);
    assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 1);
    assert_eq!(pool.admission_metrics().occupancy.finalizer, 1);
    assert_eq!(
        pool.byte_accounts().working_bytes,
        handle.shared.plan.worlds[0].working_bytes
    );
}

#[test]
fn abandoned_driver_waits_for_the_actual_drained_worker_before_releasing_accounts() {
    let rt = runtime();
    let pool = SweepPool::new(MemoryStore::new(), config(1), cells(), 1_000_000).unwrap();
    let (handle, owner) = prepared_job(&pool, plan(906, 1));
    let run = handle.shared.plan.run(&handle.shared.plan.worlds[0]);
    let gate = Arc::new(WorkerGate::default());
    let _release = ReleaseOnDrop(Arc::clone(&gate));
    let mut worker = spawn_mapper(
        &rt,
        &handle,
        Arc::new(GatedRunner {
            gate: Arc::clone(&gate),
        }),
    );
    rt.block_on(async {
        gate.entered_or_retired(&mut worker).await;
        assert_owned_worker(&pool, &handle);
        drop(owner);
        assert_eq!(handle.progress().phase, SweepPhase::Draining);
        assert_owned_worker(&pool, &handle);
        let mut waiting = Box::pin(handle.wait());
        let mut task = Context::from_waker(Waker::noop());
        assert!(matches!(waiting.as_mut().poll(&mut task), Poll::Pending));
        drop(waiting);
        assert_eq!(
            pool.inspect(|store| store.head(cells().results)),
            GENESIS_COMMIT_REF
        );

        gate.release();
        let cx = rt
            .handle()
            .request_cx_with_budget(asupersync::Budget::INFINITE);
        assert!(matches!(worker.join(&cx).await.unwrap(), Outcome::Err(_)));
        let report = handle.wait().await.unwrap();
        assert!(matches!(report.receipt, JobReceipt::Failed { .. }));
        assert!(report.worlds().is_empty());
        let checkpoint = SnapshotRef::from_digest(Digest::hash(b"fault-test-drained-checkpoint"));
        assert_eq!(
            report
                .checkpoints()
                .get(&handle.shared.plan.worlds[0].address),
            Some(&checkpoint)
        );
        let record = pool.inspect(|store| {
            SliceLedger::new(cells().slices)
                .try_load_run(store, run)
                .unwrap()
                .unwrap()
        });
        assert_eq!(record.consumed_total, 1);
        assert!(matches!(record.status, SliceRunStatus::Stopped {
            checkpoint: retained, last_consumed: 1, wall_expired: false,
        } if retained == checkpoint));
        assert_no_world_or_manifest(&pool);
        assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 0);
        assert_eq!(pool.admission_metrics().occupancy.finalizer, 0);
        drop(report);
    });
    assert_eq!(locked(&pool.inner.state).reserved_results, 0);
    eprintln!(
        "abandoned driver stayed draining until its actual worker retired with a safe checkpoint"
    );
}

#[derive(Default)]
struct CountWake(AtomicUsize);

impl Wake for CountWake {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn cancellation_audit_failure_still_wakes_a_queued_world_and_drains_its_active_sibling() {
    let rt = runtime();
    let fault = RetirementFault {
        enabled: Arc::new(AtomicBool::new(false)),
        attempts: Arc::new(AtomicUsize::new(0)),
        diagnostics: Arc::new(AtomicBool::new(true)),
    };
    let store = FaultStore {
        inner: MemoryStore::new(),
        fault: fault.clone(),
        admission: cells().admission,
    };
    let pool = SweepPool::new(store, config(1), cells(), 1_000_000).unwrap();
    let mut scenario = plan(907, 2);
    scenario.limits.active_worlds = std::num::NonZeroUsize::new(1).unwrap();
    let (handle, owner) = prepared_job(&pool, scenario);
    let gate = Arc::new(WorkerGate::default());
    let _release = ReleaseOnDrop(Arc::clone(&gate));
    let mut worker = spawn_mapper(
        &rt,
        &handle,
        Arc::new(GatedRunner {
            gate: Arc::clone(&gate),
        }),
    );
    rt.block_on(async {
        gate.entered_or_retired(&mut worker).await;
        assert_owned_worker(&pool, &handle);
        let cx = rt
            .handle()
            .request_cx_with_budget(asupersync::Budget::INFINITE);
        let mut queued =
            Box::pin(
                pool.inner
                    .acquire(&cx, &handle.shared, &handle.shared.plan.worlds[1], true),
            );
        let count = Arc::new(CountWake::default());
        let waker = Waker::from(Arc::clone(&count));
        let mut task = Context::from_waker(&waker);
        assert!(matches!(queued.as_mut().poll(&mut task), Poll::Pending));
        assert_eq!(count.0.load(Ordering::SeqCst), 0);

        assert!(matches!(handle.cancel(), Err(SweepError::Store(_))));
        assert_eq!(fault.attempts.load(Ordering::SeqCst), 1);
        assert_eq!(count.0.load(Ordering::SeqCst), 1);
        assert!(matches!(
            queued.as_mut().poll(&mut task),
            Poll::Ready(Err(SweepError::Cancelled))
        ));
        drop(queued);
        assert_eq!(handle.progress().phase, SweepPhase::Draining);
        assert_owned_worker(&pool, &handle);

        fault.diagnostics.store(false, Ordering::SeqCst);
        gate.release();
        assert!(matches!(
            worker.join(&cx).await.unwrap(),
            Outcome::Err(SweepError::Cancelled)
        ));
        drop(owner);
        let report = handle.wait().await.unwrap();
        assert!(report.worlds().is_empty());
        assert!(!matches!(report.receipt, JobReceipt::Complete { .. }));
        assert_eq!(handle.progress().admitted, 1);
        assert_eq!(handle.progress().active, 0);
        assert_eq!(report.checkpoints().len(), 1);
        assert_no_world_or_manifest(&pool);
        assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 0);
        assert_eq!(pool.admission_metrics().occupancy.finalizer, 0);
        drop(report);
    });
    assert_eq!(locked(&pool.inner.state).reserved_results, 0);
    eprintln!("failed cancellation audit still woke the queue while its active sibling drained");
}
