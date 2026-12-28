#![cfg(test)]
//! Real physical replays exercise the admitted multi-world path.

use super::*;
use crate::admission::{SessionId, SessionSurface};
use frr_core::{
    ids::{Mode, ProviderLaneId, SchemaId, WorldId},
    key::{EntityKey, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId},
    quantity::{Kg, Mm},
    time::{ScenarioEpoch, Tick, UtcMillis},
};
use frr_kernel::{
    entity::{Car, Consist, EntityRoster},
    movement::{MovementReplay, MovementScript, RunStep, TrackResource, TrainRun},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};
use frr_store::{GENESIS_COMMIT_REF, memory::MemoryStore};
use std::{
    future::Future,
    num::NonZeroUsize,
    sync::{Condvar, atomic::AtomicUsize},
    task::Context,
};

pub(crate) fn runtime() -> asupersync::runtime::Runtime {
    asupersync::runtime::RuntimeBuilder::current_thread()
        .blocking_threads(1, 4)
        .build()
        .unwrap()
}
pub(crate) fn daemon(rt: &asupersync::runtime::Runtime) -> DaemonRegion {
    DaemonRegion::new(
        &rt.handle()
            .request_cx_with_budget(asupersync::Budget::INFINITE),
    )
    .unwrap()
}
pub(crate) fn cells() -> SweepCells {
    SweepCells {
        admission: CellId::from_digest(Digest::hash(b"sweep-test-admission")),
        slices: CellId::from_digest(Digest::hash(b"sweep-test-slices")),
        diagnostics: CellId::from_digest(Digest::hash(b"sweep-test-diagnostics")),
        results: CellId::from_digest(Digest::hash(b"sweep-test-results")),
    }
}
pub(crate) fn config(workers: usize) -> AdmissionConfig {
    let mut config = AdmissionConfig::reference_default();
    config.sweep_worker_pool_cap = workers;
    config.batch.max_inflight = workers;
    config.batch.max_active_worlds = workers;
    config.batch.max_queue = 16;
    config.batch.max_retained_results = 16;
    config.batch.max_input_bytes = 1024 * 1024;
    config.batch.max_projected_output_bytes = 1024 * 1024;
    config.principal_quota.max_inflight = 64;
    config.principal_quota.rate_tokens_per_window = 10_000;
    config.agent_bulkhead_cap = 64;
    config.lane_bulkhead_cap = 64;
    config
}
pub(super) fn pool(workers: usize) -> SweepPool<MemoryStore> {
    SweepPool::new(MemoryStore::new(), config(workers), cells(), 1024 * 1024).unwrap()
}
pub(crate) fn plan(tag: u64, count: usize) -> SweepPlan {
    SweepPlan {
        request: AdmissionRequest {
            idem_key: IdemKey::from_digest(Digest::hash(&tag.to_be_bytes())),
            principal: PrincipalId::new(7),
            session: SessionId(1),
            surface: SessionSurface::Cli,
            provider_lane: ProviderLaneId::new(1),
            deployment_lane: "sweep-test".into(),
            mode: Mode::Sim,
            read_set: Digest::hash(b"movement-ensemble"),
            verb_version: SchemaId::new("sweep.run", 1).unwrap(),
            input_bytes: 0,
            projected_output_bytes: 0,
            active_worlds: 0,
            retained_results: 0,
            class: RequestClass::Batch,
        },
        compartment: CompartmentId::new_checked(3),
        limits: SweepLimits {
            active_worlds: NonZeroUsize::new(2).unwrap(),
            queued_worlds: 16,
            retained_results: 16,
            working_bytes: 32 * 1024,
            events_per_world: 64,
            wall_limit_ms: 100_000,
        },
        slice_quantum: 2,
        worlds: (0..count)
            .map(|index| SweepWorld {
                address: WorldAddr::new(WorldId::new(index as u64 + 1)),
                input_root: Digest::hash(&(index as u64).to_be_bytes()),
                working_bytes: 4096,
                result_bytes: 1024,
            })
            .collect(),
    }
}

pub(crate) fn script(world: &SweepWorld) -> MovementScript {
    let kinds = EntityKindRegistry::built_in().unwrap();
    let train = EntityKey::new_checked(kinds.kind(2).unwrap(), 1).unwrap();
    let car = EntityKey::new_checked(kinds.kind(3).unwrap(), 1).unwrap();
    let anchors = [AnchorId::new(1), AnchorId::new(2), AnchorId::new(3)];
    let mut ids = LinkIdRegistry::default();
    let resources: Vec<_> = (0..2)
        .map(|i| {
            let birth = LinkBirthKey::generated(
                SnapshotId(Sha256([7; 32])),
                anchors[i],
                anchors[i + 1],
                i as u64,
                Mm::ZERO,
                Mm::new(1000),
            )
            .unwrap();
            let link = LinkVersionRef {
                link: ids.mint(&birth).unwrap(),
                geometry_version: GeometryVersionId::new(Digest::hash(&[i as u8])),
            };
            TrackResource {
                unit: UnitId::new_checked(i as u32 + 1),
                span: SpanRef::linear(link, Mm::ZERO, Mm::new(1000), TrackSlot::Main(1)).unwrap(),
                from: anchors[i],
                to: anchors[i + 1],
            }
        })
        .collect();
    let steps = resources
        .iter()
        .enumerate()
        .map(|(i, resource)| RunStep {
            unit: resource.unit,
            from: resource.from,
            to: resource.to,
            enter: Tick::new(i as i64 * 100),
            exit: Tick::new((i as i64 + 1) * 100),
            clear: Tick::new((i as i64 + 1) * 100 + 10),
        })
        .collect();
    MovementScript {
        input: world.input_root,
        epoch: ScenarioEpoch::new(UtcMillis::new(0), Digest::hash(b"test-calendar")),
        resources,
        roster: EntityRoster::new(
            [Car {
                key: car,
                tare: Kg::new(1000),
                load: Kg::new(2000),
                length: Mm::new(100),
            }],
            [Consist {
                train,
                cars: vec![car],
            }],
            [],
        )
        .unwrap(),
        runs: vec![TrainRun {
            train,
            railroad: RailroadId::new_checked(1),
            steps,
        }],
    }
}

pub(crate) struct MovementRunner {
    scripts: BTreeMap<WorldAddr, MovementScript>,
    snapshots: Mutex<BTreeMap<SnapshotRef, (Vec<u8>, Digest)>>,
    offered: Mutex<BTreeMap<WorldAddr, Vec<u64>>>,
    completed: Mutex<Vec<WorldAddr>>,
    calls: AtomicUsize,
}
pub(crate) fn movement_runner(worlds: &[SweepWorld]) -> Arc<MovementRunner> {
    Arc::new(MovementRunner {
        scripts: worlds
            .iter()
            .map(|world| (world.address, script(world)))
            .collect(),
        snapshots: Mutex::new(BTreeMap::new()),
        offered: Mutex::new(BTreeMap::new()),
        completed: Mutex::new(Vec::new()),
        calls: AtomicUsize::new(0),
    })
}
impl MovementRunner {
    #[cfg(all(unix, feature = "native-store"))]
    pub(crate) fn saved(&self, checkpoint: SnapshotRef) -> (Vec<u8>, Digest) {
        locked(&self.snapshots)[&checkpoint].clone()
    }

    fn expected(&self, address: WorldAddr) -> Digest {
        MovementReplay::new(self.scripts[&address].clone())
            .unwrap()
            .run(100)
            .unwrap()
            .trace
    }
    fn checkpoint_events(&self, address: WorldAddr, checkpoint: SnapshotRef) -> u64 {
        let snapshots = locked(&self.snapshots);
        let (bytes, digest) = &snapshots[&checkpoint];
        MovementReplay::restore(self.scripts[&address].clone(), bytes, *digest)
            .unwrap()
            .report()
            .events
    }
}
impl WorldRunner for MovementRunner {
    fn run_slice(
        &self,
        work: WorldWork,
        event_limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        assert!(
            !work.has_grant(),
            "pure replay must never receive its admission grant"
        );
        self.calls.fetch_add(1, Ordering::SeqCst);
        locked(&self.offered)
            .entry(work.address)
            .or_default()
            .push(event_limit);
        let script = self.scripts[&work.address].clone();
        assert_eq!(script.input, work.input_root);
        let mut replay = if let Some(checkpoint) = work.resume {
            let snapshots = locked(&self.snapshots);
            let (bytes, digest) = &snapshots[&checkpoint];
            MovementReplay::restore(script, bytes, *digest).unwrap()
        } else {
            MovementReplay::new(script).unwrap()
        };
        let before = replay.report().events;
        let mut stopped = false;
        for _ in 0..event_limit {
            if stop() {
                stopped = true;
                break;
            }
            if replay.step().unwrap().is_none() {
                break;
            }
        }
        let report = replay.report();
        let events = report.events - before;
        if report.pending == 0 {
            locked(&self.completed).push(work.address);
            WorldSliceOutcome::Finished {
                events,
                output_root: report.trace,
            }
        } else {
            let checkpoint = replay.checkpoint();
            let resume = SnapshotRef::from_digest(checkpoint.digest());
            locked(&self.snapshots)
                .insert(resume, (checkpoint.bytes().to_vec(), checkpoint.digest()));
            if stopped {
                WorldSliceOutcome::Stopped { events, resume }
            } else {
                WorldSliceOutcome::Yielded { events, resume }
            }
        }
    }
}

/// A worker-side gate with a runtime-side notification; tests never sleep or
/// block the runtime thread waiting for a worker to make progress.
#[derive(Default)]
pub(crate) struct Gate {
    state: Mutex<(bool, bool, Option<Waker>)>,
    released: Condvar,
}
impl Gate {
    pub(crate) fn hold(&self) {
        let mut state = locked(&self.state);
        state.0 = true;
        if let Some(waker) = state.2.take() {
            waker.wake();
        }
        while !state.1 {
            let waited = self
                .released
                .wait_timeout(state, std::time::Duration::from_secs(5))
                .unwrap();
            state = waited.0;
            if waited.1.timed_out() {
                drop(state);
                panic!("test worker gate was not released");
            }
        }
    }
    pub(crate) async fn entered<S: SweepStore>(&self, handle: &SweepHandle<S>) {
        let mut terminal = Box::pin(handle.wait());
        poll_fn(|cx| {
            {
                let mut state = locked(&self.state);
                if state.0 {
                    return Poll::Ready(());
                }
                state.2 = Some(cx.waker().clone());
            }
            if let Poll::Ready(result) = terminal.as_mut().poll(cx) {
                panic!("sweep retired before the expected worker gate: {result:?}");
            }
            Poll::Pending
        })
        .await
    }
    pub(crate) fn release(&self) {
        locked(&self.state).1 = true;
        self.released.notify_all();
    }
}
pub(crate) struct ReleaseGate(pub(crate) Arc<Gate>);
impl Drop for ReleaseGate {
    fn drop(&mut self) {
        self.0.release();
    }
}
struct GatedMovement {
    inner: Arc<MovementRunner>,
    gate: Arc<Gate>,
    held: WorldAddr,
    first: AtomicBool,
}
impl WorldRunner for GatedMovement {
    fn run_slice(
        &self,
        work: WorldWork,
        event_limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        if work.address == self.held && !self.first.swap(true, Ordering::SeqCst) {
            self.gate.hold();
        }
        self.inner.run_slice(work, event_limit, stop)
    }
}
fn gated(worlds: &[SweepWorld]) -> (Arc<GatedMovement>, Arc<Gate>) {
    let gate = Arc::new(Gate::default());
    (
        Arc::new(GatedMovement {
            inner: movement_runner(worlds),
            gate: Arc::clone(&gate),
            held: worlds[0].address,
            first: AtomicBool::new(false),
        }),
        gate,
    )
}

#[test]
fn driver_keeps_ownership_until_real_world_completion() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let scenario = plan(19, 1);
    let address = scenario.worlds[0].address;
    let (runner, gate) = gated(&scenario.worlds);
    let expected = runner.inner.expected(address);
    let release = ReleaseGate(Arc::clone(&gate));
    let handle = pool.start(&owner, scenario, Arc::clone(&runner)).unwrap();

    let report = rt.block_on(async {
        // The runtime may start the driver before block_on. Synchronize with
        // the actual worker: premature owner drop must retire the sweep and
        // make entered() fail instead of reaching this live admission point.
        gate.entered(&handle).await;
        let running = handle.progress();
        assert_eq!(running.phase, SweepPhase::Running);
        assert_eq!(running.receipt, None);
        assert_eq!(running.admitted, 1);
        assert_eq!(running.active, 1);
        assert_eq!(running.stop_scheduling_ms, None);
        assert_eq!(pool.admission_metrics().occupancy.finalizer, 1);
        assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 1);
        assert_eq!(runner.inner.calls.load(Ordering::SeqCst), 0);
        assert_eq!(
            pool.inspect(|store| store.head(cells().results)),
            GENESIS_COMMIT_REF
        );
        drop(release);
        handle.wait().await.unwrap()
    });
    assert!(
        matches!(report.receipt, JobReceipt::Complete { .. }),
        "the retained driver must complete the actual movement: {report:?}"
    );
    assert_eq!(report.worlds().len(), 1);
    assert_eq!(report.worlds()[0].address, address);
    assert_eq!(report.worlds()[0].output_root, expected);
    assert_eq!(report.progress.finished, 1);
    assert_eq!(handle.progress().phase, SweepPhase::Complete);
    assert_eq!(handle.progress().stop_scheduling_ms, None);
    assert!(runner.inner.calls.load(Ordering::SeqCst) > 0);
    assert_eq!(pool.admission_metrics().occupancy.finalizer, 0);
    assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 0);
    assert_ne!(
        pool.inspect(|store| store.head(cells().results)),
        GENESIS_COMMIT_REF
    );
    eprintln!("live driver kept its finalizer, ran real movement, and retired after publication");
}

#[test]
fn real_worlds_reduce_in_address_order_despite_reversed_completion() {
    struct Reverse {
        inner: Arc<MovementRunner>,
        held: WorldAddr,
        first: AtomicBool,
        gate: Arc<Gate>,
    }
    impl WorldRunner for Reverse {
        fn run_slice(
            &self,
            work: WorldWork,
            limit: u64,
            stop: &mut dyn FnMut() -> bool,
        ) -> WorldSliceOutcome {
            let address = work.address;
            if address == self.held && !self.first.swap(true, Ordering::SeqCst) {
                self.gate.hold();
            }
            let outcome = self.inner.run_slice(work, limit, stop);
            if address != self.held && matches!(outcome, WorldSliceOutcome::Finished { .. }) {
                self.gate.release();
            }
            outcome
        }
    }
    let rt = runtime();
    let owner = daemon(&rt);
    let first_pool = pool(2);
    let second_pool = pool(2);
    let scenario = plan(1, 2);
    let inner = movement_runner(&scenario.worlds);
    let gate = Arc::new(Gate::default());
    let release = ReleaseGate(Arc::clone(&gate));
    let reverse = Arc::new(Reverse {
        inner: Arc::clone(&inner),
        held: scenario.worlds[0].address,
        first: AtomicBool::new(false),
        gate,
    });
    let first = first_pool.start(&owner, scenario.clone(), reverse).unwrap();
    let report = rt.block_on(first.wait()).unwrap();
    drop(release);
    assert!(matches!(report.receipt, JobReceipt::Complete { .. }));
    assert_eq!(
        *locked(&inner.completed),
        vec![scenario.worlds[1].address, scenario.worlds[0].address]
    );
    assert_eq!(
        report
            .worlds()
            .iter()
            .map(|row| row.address)
            .collect::<Vec<_>>(),
        scenario
            .worlds
            .iter()
            .map(|world| world.address)
            .collect::<Vec<_>>()
    );
    for row in report.worlds() {
        assert_eq!(row.output_root, inner.expected(row.address));
        assert_eq!(row.attempts, 6);
    }
    let mut permuted = scenario.clone();
    permuted.worlds.reverse();
    let second = second_pool
        .start(&owner, permuted, movement_runner(&scenario.worlds))
        .unwrap();
    let other = rt.block_on(second.wait()).unwrap();
    assert_eq!(
        report.receipt, other.receipt,
        "input order and completion order cannot change the manifest"
    );
}

#[test]
fn two_plus_two_plus_one() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let mut scenario = plan(2, 1);
    scenario.limits.events_per_world = 5;
    let world = scenario.worlds[0].clone();
    let run = scenario.run(&world);
    let runner = movement_runner(&scenario.worlds);
    let handle = pool.start(&owner, scenario, Arc::clone(&runner)).unwrap();
    let report = rt.block_on(handle.wait()).unwrap();
    assert!(matches!(report.receipt, JobReceipt::Cancelled { .. }));
    assert_eq!(locked(&runner.offered)[&world.address], vec![2, 2, 1]);
    let checkpoint = report.checkpoints()[&world.address];
    assert_eq!(runner.checkpoint_events(world.address, checkpoint), 5);
    let record = pool.inspect(|store| {
        SliceLedger::new(cells().slices)
            .try_load_run(store, run)
            .unwrap()
            .unwrap()
    });
    assert_eq!((record.consumed_total, record.remaining_events), (5, 0));
    assert!(report.worlds().is_empty());
    assert_eq!(
        pool.inspect(|store| store.head(cells().results)),
        GENESIS_COMMIT_REF
    );
    assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 0);
}

#[test]
fn two_plus_two_plus_one_with_reconnect() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let mut scenario = plan(3, 1);
    scenario.limits.events_per_world = 5;
    let (runner, gate) = gated(&scenario.worlds);
    let original = pool
        .start(&owner, scenario.clone(), Arc::clone(&runner))
        .unwrap();
    let id = original.id();
    let expiry = original.shared.expiry_ms;
    let release = ReleaseGate(Arc::clone(&gate));
    let report = rt.block_on(async {
        gate.entered(&original).await;
        let mut observer = Box::pin(original.wait());
        assert!(
            observer
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
        drop(observer);
        assert!(matches!(
            pool.connect(id, PrincipalId::new(8), scenario.compartment),
            Err(SweepError::WrongScope)
        ));
        drop(original);
        let resumed = pool
            .connect(id, scenario.request.principal, scenario.compartment)
            .unwrap();
        let same = pool
            .start(&owner, scenario.clone(), Arc::clone(&runner))
            .unwrap();
        assert!(Arc::ptr_eq(&resumed.shared, &same.shared));
        assert_eq!(resumed.shared.expiry_ms, expiry);
        let mut changed = scenario.clone();
        changed.limits.events_per_world = 100;
        assert!(matches!(
            pool.start(&owner, changed, Arc::clone(&runner)),
            Err(SweepError::BindingMismatch)
        ));
        gate.release();
        resumed.wait().await.unwrap()
    });
    drop(release);
    assert!(matches!(report.receipt, JobReceipt::Cancelled { .. }));
    assert_eq!(
        locked(&runner.inner.offered)[&scenario.worlds[0].address],
        vec![2, 2, 1]
    );
}

#[test]
fn cancellation_holds_working_charge_until_drain_and_discards_partial_results() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let mut scenario = plan(4, 2);
    scenario.limits.active_worlds = NonZeroUsize::new(1).unwrap();
    let (runner, gate) = gated(&scenario.worlds);
    let handle = pool.start(&owner, scenario, Arc::clone(&runner)).unwrap();
    let release = ReleaseGate(Arc::clone(&gate));
    let report = rt.block_on(async {
        gate.entered(&handle).await;
        assert!(handle.cancel().unwrap());
        assert_eq!(handle.progress().phase, SweepPhase::Draining);
        assert_eq!(handle.progress().active, 1);
        assert_eq!(pool.byte_accounts().working_bytes, 4096);
        assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 1);
        assert_eq!(
            pool.inspect(|store| store.head(cells().results)),
            GENESIS_COMMIT_REF
        );
        let mut observer = Box::pin(handle.wait());
        assert!(
            observer
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
        drop(observer);
        gate.release();
        handle.wait().await.unwrap()
    });
    drop(release);
    assert!(matches!(report.receipt, JobReceipt::Cancelled { .. }));
    assert_eq!(report.progress.active, 0);
    assert_eq!(
        report.progress.admitted, 1,
        "cancelled queued worlds must not reserve a slice"
    );
    assert!(report.progress.drain_ms >= report.progress.stop_scheduling_ms);
    assert!(report.worlds().is_empty());
    assert_eq!(pool.byte_accounts().working_bytes, 0);
    assert_eq!(pool.byte_accounts().retained_result_bytes, 0);
    assert_eq!(
        pool.inspect(|store| store.head(cells().results)),
        GENESIS_COMMIT_REF
    );
}

#[test]
fn result_buffer_after_retirement() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = SweepPool::new(MemoryStore::new(), config(2), cells(), 2048).unwrap();
    let scenario = plan(5, 2);
    let handle = pool
        .start(&owner, scenario.clone(), movement_runner(&scenario.worlds))
        .unwrap();
    let report = rt.block_on(handle.wait()).unwrap();
    assert!(matches!(report.receipt, JobReceipt::Complete { .. }));
    assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 0);
    assert_eq!(
        pool.byte_accounts(),
        ByteAccountSnapshot {
            working_bytes: 0,
            retained_result_bytes: 2048
        }
    );
    let next = plan(6, 1);
    assert!(matches!(
        pool.start(&owner, next.clone(), movement_runner(&next.worlds)),
        Err(SweepError::Invalid(_))
    ));
    drop(report);
    assert_eq!(pool.byte_accounts().retained_result_bytes, 0);
    let next = pool
        .start(&owner, next.clone(), movement_runner(&next.worlds))
        .unwrap();
    let report = rt.block_on(next.wait()).unwrap();
    assert!(matches!(report.receipt, JobReceipt::Complete { .. }));
}

#[test]
fn held_completed_handles_bound_metadata_until_their_owners_drop() {
    let rt = runtime();
    let owner = daemon(&rt);
    let mut cfg = config(1);
    cfg.batch.max_queue = 0;
    let pool = SweepPool::new(MemoryStore::new(), cfg, cells(), 1024 * 1024).unwrap();
    let scenario = plan(7, 1);
    let handle = pool
        .start(&owner, scenario.clone(), movement_runner(&scenario.worlds))
        .unwrap();
    drop(rt.block_on(handle.wait()).unwrap());
    assert_eq!(pool.byte_accounts().retained_result_bytes, 0);
    let next = plan(8, 1);
    assert!(matches!(
        pool.start(&owner, next.clone(), movement_runner(&next.worlds)),
        Err(SweepError::Invalid(
            "live sweep observer metadata capacity unavailable"
        ))
    ));
    drop(handle);
    let next = pool
        .start(&owner, next.clone(), movement_runner(&next.worlds))
        .unwrap();
    assert!(matches!(
        rt.block_on(next.wait()).unwrap().receipt,
        JobReceipt::Complete { .. }
    ));
}

#[test]
fn dropped_observer_waits_release_wakers_and_live_subscriptions_are_bounded() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let scenario = plan(9, 1);
    let (runner, gate) = gated(&scenario.worlds);
    let handle = pool.start(&owner, scenario, runner).unwrap();
    let release = ReleaseGate(Arc::clone(&gate));
    rt.block_on(async {
        gate.entered(&handle).await;
        let mut cx = Context::from_waker(Waker::noop());
        for _ in 0..MAX_SWEEP_OBSERVERS * 3 {
            let mut observer = Box::pin(handle.wait());
            assert!(observer.as_mut().poll(&mut cx).is_pending());
            drop(observer);
            assert!(locked(&handle.shared.state).waiters.len() <= 1);
        }
        let mut live = Vec::new();
        for _ in 0..MAX_SWEEP_OBSERVERS {
            let mut observer = Box::pin(handle.wait());
            assert!(observer.as_mut().poll(&mut cx).is_pending());
            live.push(observer);
        }
        let mut overflow = Box::pin(handle.wait());
        assert!(matches!(
            overflow.as_mut().poll(&mut cx),
            Poll::Ready(Err(SweepError::Invalid(_)))
        ));
        drop(overflow);
        drop(live);
        gate.release();
        assert!(matches!(
            handle.wait().await.unwrap().receipt,
            JobReceipt::Complete { .. }
        ));
    });
    drop(release);
}

#[test]
fn admission_denial_never_runs_world_inline_or_waits_without_a_live_owner() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(0);
    let scenario = plan(10, 1);
    let runner = movement_runner(&scenario.worlds);
    let handle = pool.start(&owner, scenario, Arc::clone(&runner)).unwrap();
    let report = rt.block_on(handle.wait()).unwrap();
    assert!(matches!(report.receipt, JobReceipt::Failed { .. }));
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    assert_eq!(pool.byte_accounts().working_bytes, 0);
    assert_eq!(
        pool.inspect(|store| store.head(cells().results)),
        GENESIS_COMMIT_REF
    );
}

#[test]
fn crash_after_second_grant_replay() {
    struct CrashSecond {
        inner: Arc<MovementRunner>,
        calls: AtomicUsize,
    }
    impl WorldRunner for CrashSecond {
        fn run_slice(
            &self,
            work: WorldWork,
            limit: u64,
            stop: &mut dyn FnMut() -> bool,
        ) -> WorldSliceOutcome {
            assert_ne!(
                self.calls.fetch_add(1, Ordering::SeqCst),
                1,
                "crash after durable second grant"
            );
            self.inner.run_slice(work, limit, stop)
        }
    }
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let mut scenario = plan(11, 1);
    scenario.limits.events_per_world = 5;
    let world = scenario.worlds[0].clone();
    let run = scenario.run(&world);
    let inner = movement_runner(&scenario.worlds);
    let runner = Arc::new(CrashSecond {
        inner: Arc::clone(&inner),
        calls: AtomicUsize::new(0),
    });
    let handle = pool.start(&owner, scenario.clone(), runner).unwrap();
    let report = rt.block_on(handle.wait()).unwrap();
    assert!(matches!(report.receipt, JobReceipt::Failed { .. }));
    let checkpoint = report.checkpoints()[&world.address];
    assert_eq!(inner.checkpoint_events(world.address, checkpoint), 2);
    let record = pool.inspect(|store| {
        SliceLedger::new(cells().slices)
            .try_load_run(store, run)
            .unwrap()
            .unwrap()
    });
    assert_eq!((record.consumed_total, record.remaining_events), (4, 1));
    assert!(matches!(
        record.status,
        SliceRunStatus::Failed {
            indeterminate: true,
            ..
        }
    ));
    let recovered =
        SweepPool::new(pool.inspect(Clone::clone), config(1), cells(), 1024 * 1024).unwrap();
    let replay = movement_runner(&scenario.worlds);
    assert!(
        matches!(recovered.start(&owner, scenario, Arc::clone(&replay)),
        Err(SweepError::RecoveryRequired { checkpoint: Some(retained), .. }) if retained == checkpoint)
    );
    assert_eq!(recovered.admission_metrics().occupancy.finalizer, 0);
    assert_eq!(replay.calls.load(Ordering::SeqCst), 0);
    recovered.inspect(|store| {
        assert_eq!(
            SliceLedger::new(cells().slices)
                .try_load_run(store, run)
                .unwrap()
                .unwrap(),
            record
        )
    });
}

#[test]
fn expiry_recovery() {
    let rt = runtime();
    let owner = daemon(&rt);
    let scenario = plan(12, 1);
    let world = scenario.worlds[0].clone();
    let run = scenario.run(&world);
    let mut replay = MovementReplay::new(script(&world)).unwrap();
    replay.run(2).unwrap();
    let checkpoint = SnapshotRef::from_digest(replay.checkpoint().digest());
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cells().slices);
    let (grant, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 5,
                requested_events: 2,
                caller_resume: None,
                now_monotonic_ms: 0,
                run_expiry_ms: 10,
            },
        )
        .unwrap();
    ledger
        .settle_slice(
            &mut store,
            &grant,
            &WorldSliceOutcome::Yielded {
                events: 2,
                resume: checkpoint,
            },
            false,
        )
        .unwrap();
    assert!(matches!(
        ledger.reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 500,
                requested_events: 2,
                caller_resume: Some(checkpoint),
                now_monotonic_ms: 11,
                run_expiry_ms: 100_000,
            }
        ),
        Err(SliceJobError::RunExpired { .. })
    ));
    let before = ledger.try_load_run(&store, run).unwrap().unwrap();
    let pool = SweepPool::new(store, config(1), cells(), 1024 * 1024).unwrap();
    let runner = movement_runner(&scenario.worlds);
    assert!(matches!(pool.start(&owner, scenario, Arc::clone(&runner)),
        Err(SweepError::RecoveryRequired { checkpoint: Some(retained), .. }) if retained == checkpoint));
    assert_eq!(pool.admission_metrics().occupancy.finalizer, 0);
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    pool.inspect(|store| assert_eq!(ledger.try_load_run(store, run).unwrap().unwrap(), before));
}

#[test]
fn caller_checkpoint_cannot_spend() {
    let scenario = plan(13, 1);
    let world = &scenario.worlds[0];
    let run = scenario.run(world);
    let mut replay = MovementReplay::new(script(world)).unwrap();
    replay.run(2).unwrap();
    let checkpoint = SnapshotRef::from_digest(replay.checkpoint().digest());
    replay.step().unwrap();
    let caller_checkpoint = SnapshotRef::from_digest(replay.checkpoint().digest());
    assert_ne!(checkpoint, caller_checkpoint);
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cells().slices);
    let (grant, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 5,
                requested_events: 2,
                caller_resume: None,
                now_monotonic_ms: 0,
                run_expiry_ms: 1000,
            },
        )
        .unwrap();
    ledger
        .settle_slice(
            &mut store,
            &grant,
            &WorldSliceOutcome::Yielded {
                events: 2,
                resume: checkpoint,
            },
            false,
        )
        .unwrap();
    let head = store.head(cells().slices);
    assert!(matches!(
        ledger.reserve_slice(
            &mut store,
            ReserveRequest {
                run,
                initial_cap: 500,
                requested_events: 2,
                caller_resume: Some(caller_checkpoint),
                now_monotonic_ms: 1,
                run_expiry_ms: 100_000,
            }
        ),
        Err(SliceJobError::CheckpointMismatch { .. })
    ));
    assert_eq!(
        store.head(cells().slices),
        head,
        "caller-selected real checkpoint must not mint or spend a grant"
    );
}

#[test]
fn simultaneous_sweeps_share_one_worker_permit_and_allocate_after_admission() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let first_plan = plan(14, 1);
    let second_plan = plan(15, 1);
    let (runner, gate) = gated(&first_plan.worlds);
    let first = pool.start(&owner, first_plan, runner).unwrap();
    let release = ReleaseGate(Arc::clone(&gate));
    rt.block_on(async {
        gate.entered(&first).await;
        let second_runner = movement_runner(&second_plan.worlds);
        let second = pool
            .start(&owner, second_plan.clone(), Arc::clone(&second_runner))
            .unwrap();
        let cx = rt
            .handle()
            .request_cx_with_budget(asupersync::Budget::INFINITE);
        // The first sweep owns the only worker. A partial team must dispatch
        // without waiting, but the second mapper still needs its first permit.
        let probe = |wait| {
            Box::pin(
                pool.inner
                    .acquire(&cx, &second.shared, &second_plan.worlds[0], wait),
            )
        };
        assert!(matches!(
            probe(false)
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop())),
            Poll::Ready(Ok(None))
        ));
        let mut admission = probe(true);
        assert!(
            admission
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
        drop(admission);
        assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 1);
        assert_eq!(pool.byte_accounts().working_bytes, 4096);
        assert_eq!(second_runner.calls.load(Ordering::SeqCst), 0);
        let run = second_plan.run(&second_plan.worlds[0]);
        assert!(
            pool.inspect(|store| SliceLedger::new(cells().slices)
                .try_load_run(store, run)
                .unwrap())
                .is_none()
        );
        gate.release();
        let first_report = first.wait().await.unwrap();
        let second_report = second.wait().await.unwrap();
        assert!(matches!(first_report.receipt, JobReceipt::Complete { .. }));
        assert!(matches!(second_report.receipt, JobReceipt::Complete { .. }));
        assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 0);
    });
    drop(release);
}

#[test]
fn primary_world_failure_survives_cancelled_queued_siblings() {
    struct Fail {
        address: WorldAddr,
        inner: Arc<MovementRunner>,
    }
    impl WorldRunner for Fail {
        fn run_slice(
            &self,
            work: WorldWork,
            limit: u64,
            stop: &mut dyn FnMut() -> bool,
        ) -> WorldSliceOutcome {
            if work.address == self.address {
                WorldSliceOutcome::failed(RefusalCode::RC_610, Some(0)).unwrap()
            } else {
                self.inner.run_slice(work, limit, stop)
            }
        }
    }
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let scenario = plan(16, 2);
    let runner = Arc::new(Fail {
        address: scenario.worlds[0].address,
        inner: movement_runner(&scenario.worlds),
    });
    let handle = pool.start(&owner, scenario, runner).unwrap();
    let report = rt.block_on(handle.wait()).unwrap();
    assert!(matches!(report.receipt, JobReceipt::Failed { .. }));
    assert_eq!(report.progress.phase, SweepPhase::Failed);
    assert!(report.worlds().is_empty());
    assert_eq!(
        pool.inspect(|store| store.head(cells().results)),
        GENESIS_COMMIT_REF
    );
}

#[test]
fn zero_result_projection_cannot_bypass_metadata_accounting() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let mut scenario = plan(17, 1);
    scenario.worlds[0].result_bytes = 0;
    let runner = movement_runner(&scenario.worlds);
    assert!(matches!(
        pool.start(&owner, scenario, Arc::clone(&runner)),
        Err(SweepError::Invalid(_))
    ));
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    assert_eq!(pool.admission_metrics().occupancy.finalizer, 0);
}

#[test]
fn cancelled_before_first_slice_cannot_reclaim_old_finalizer_identity() {
    let rt = runtime();
    let owner = daemon(&rt);
    let first_pool = pool(1);
    let scenario = plan(18, 1);
    let runner = movement_runner(&scenario.worlds);
    let handle = first_pool
        .start(&owner, scenario.clone(), Arc::clone(&runner))
        .unwrap();
    assert!(handle.cancel().unwrap());
    let report = rt.block_on(handle.wait()).unwrap();
    assert!(matches!(report.receipt, JobReceipt::Cancelled { .. }));
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    assert_eq!(
        first_pool.inspect(|store| store.head(cells().slices)),
        GENESIS_COMMIT_REF
    );
    let admission_head = first_pool.inspect(|store| store.head(cells().admission));
    let diagnostics_head = first_pool.inspect(|store| store.head(cells().diagnostics));
    let recovered = SweepPool::new(
        first_pool.inspect(Clone::clone),
        config(1),
        cells(),
        1024 * 1024,
    )
    .unwrap();
    assert!(matches!(
        recovered.start(&owner, scenario, Arc::clone(&runner)),
        Err(SweepError::RecoveryRequired {
            checkpoint: None,
            ..
        })
    ));
    assert_eq!(recovered.admission_metrics().occupancy.finalizer, 0);
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    recovered.inspect(|store| {
        assert_eq!(store.head(cells().admission), admission_head);
        assert_eq!(store.head(cells().diagnostics), diagnostics_head);
        assert_eq!(store.head(cells().results), GENESIS_COMMIT_REF);
    });
}

#[test]
fn scoped_cpu_cap_is_core_allocation() {
    let rt = asupersync::runtime::RuntimeBuilder::current_thread()
        .blocking_threads(1, 4)
        .scoped_cpu_worker_limit(4)
        .build()
        .unwrap();
    let owner = daemon(&rt);
    let team_pool = pool(4);
    let mut batch = plan(80, 8);
    let cores = NonZeroUsize::new(4).unwrap();
    batch.limits.active_worlds = cores;
    let (runner, gate) = gated(&batch.worlds);
    let release = ReleaseGate(Arc::clone(&gate));
    let mode = SweepMode::ScopedCpu(cores);
    assert!(matches!(
        team_pool.start_in(
            &owner,
            batch.clone(),
            Arc::clone(&runner),
            SweepMode::ScopedCpu(NonZeroUsize::new(5).unwrap())
        ),
        Err(SweepError::Invalid(_))
    ));
    let handle = team_pool
        .start_in(&owner, batch.clone(), Arc::clone(&runner), mode)
        .unwrap();
    let report = rt.block_on(async {
        gate.entered(&handle).await;
        assert_eq!(team_pool.admission_metrics().occupancy.sweep_workers, 4);
        assert_eq!(team_pool.byte_accounts().working_bytes, 4 * 4096);
        assert_eq!(handle.progress().active, 4);
        assert!(matches!(
            team_pool.start(&owner, batch.clone(), Arc::clone(&runner)),
            Err(SweepError::BindingMismatch)
        ));
        gate.release();
        handle.wait().await.unwrap()
    });
    drop(release);
    let metrics = report.progress.measurements;
    eprintln!("eight real worlds, four cores including the joining worker: {metrics:?}");
    assert_eq!(metrics.mode, mode);
    assert_eq!(
        (metrics.largest_team, metrics.teams, metrics.peak_active),
        (4, 2, 4)
    );
    assert!(metrics.team_time_ns > 0);
    assert_eq!(team_pool.admission_metrics().occupancy.sweep_workers, 0);
    assert_eq!(report.worlds().len(), 8);
    let serial = pool(4)
        .start(&owner, batch.clone(), movement_runner(&batch.worlds))
        .unwrap();
    let control = rt.block_on(serial.wait()).unwrap();
    assert_eq!(report.worlds(), control.worlds());
    assert_eq!(report.receipt, control.receipt);
    // Probe the native structured refusal separately, after all worlds drain.
    let cx = owner.cx().restrict::<SweepRegionCaps>();
    let counted = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                cx.scoped_cpu(metrics.largest_team, |team| {
                    for _ in 0..4 {
                        team.spawn(|child| {
                            child.checkpoint().unwrap();
                            counted.fetch_add(1, Ordering::SeqCst);
                        })
                        .unwrap();
                    }
                    assert!(matches!(
                        team.spawn(|_| panic!("fifth child ran")),
                        Err(asupersync::cx::ScopedCpuError::WorkerCapExceeded { cap: 4 })
                    ));
                    assert_eq!(team.spawned(), 4);
                })
                .unwrap();
            })
            .join()
            .unwrap();
    });
    assert_eq!(counted.load(Ordering::SeqCst), 4);
}

#[test]
fn cancel_quantum_bounded() {
    struct Decisions(Arc<MovementRunner>);
    impl WorldRunner for Decisions {
        fn slice_limit(&self, world: WorldAddr, resume: Option<SnapshotRef>) -> u64 {
            match resume.map(|s| self.0.checkpoint_events(world, s)) {
                None => 2,    // next decision after entering and exiting the first section
                Some(2) => 1, // expensive clearing event
                _ => u64::MAX,
            }
        }
        fn run_slice(
            &self,
            work: WorldWork,
            limit: u64,
            stop: &mut dyn FnMut() -> bool,
        ) -> WorldSliceOutcome {
            self.0.run_slice(work, limit, stop)
        }
    }
    let rt = runtime();
    let owner = daemon(&rt);
    let mut batch = plan(81, 1);
    let address = batch.worlds[0].address;
    batch.slice_quantum = MAX_SLICE_EVENTS + 1;
    batch.limits.events_per_world = 10_000;
    let cheap = movement_runner(&batch.worlds);
    assert!(matches!(
        pool(1).start(&owner, batch.clone(), Arc::clone(&cheap)),
        Err(SweepError::Invalid(_))
    ));
    batch.slice_quantum = MAX_SLICE_EVENTS;
    let handle = pool(1)
        .start(&owner, batch.clone(), Arc::clone(&cheap))
        .unwrap();
    let first = rt.block_on(handle.wait()).unwrap();
    let inner = movement_runner(&batch.worlds);
    let bounded = pool(1)
        .start(&owner, batch, Arc::new(Decisions(Arc::clone(&inner))))
        .unwrap();
    let second = rt.block_on(bounded.wait()).unwrap();
    assert_eq!(locked(&cheap.offered)[&address], [4096]);
    assert_eq!(locked(&inner.offered)[&address], [2, 1, 4096]);
    assert_eq!(first.receipt, second.receipt);
    assert_eq!(second.worlds()[0].attempts, 6);
    eprintln!("4097 refused, offers 4096 vs 2/1/4096, same six-event trace and root");
}

#[test]
fn planted_non_cooperative_handler() {
    struct Unresponsive(Arc<MovementRunner>);
    impl WorldRunner for Unresponsive {
        fn requires_offline(&self) -> bool {
            true
        }
        fn run_slice(
            &self,
            work: WorldWork,
            limit: u64,
            _: &mut dyn FnMut() -> bool,
        ) -> WorldSliceOutcome {
            std::thread::sleep(std::time::Duration::from_millis(3));
            self.0.run_slice(work, limit, &mut || false)
        }
    }
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(2);
    let batch = plan(82, 1);
    let runner = Arc::new(Unresponsive(movement_runner(&batch.worlds)));
    for mode in [
        SweepMode::Drained,
        SweepMode::ScopedCpu(NonZeroUsize::new(2).unwrap()),
    ] {
        assert!(matches!(
            pool.start_in(&owner, batch.clone(), Arc::clone(&runner), mode),
            Err(SweepError::Invalid(
                "non-cooperative runner requires offline admission"
            ))
        ));
    }
    assert_eq!(runner.0.calls.load(Ordering::SeqCst), 0);
    let handle = pool
        .start_in(&owner, batch, runner, SweepMode::Offline)
        .unwrap();
    let report = rt.block_on(handle.wait()).unwrap();
    assert!(matches!(report.receipt, JobReceipt::Complete { .. }));
    let m = report.progress.measurements;
    eprintln!("offline unpolled callback: {m:?}");
    assert_eq!(m.mode, SweepMode::Offline);
    assert_eq!(m.slices_without_poll, 3);
    assert!(m.longest_poll_gap_ns >= 3_000_000);
}

#[test]
fn protected_progress_uses_same_pool_and_settles_once() {
    let rt = runtime();
    let owner = daemon(&rt);
    for budget in [7, 8] {
        let mut cfg = config(1);
        cfg.interactive.max_projected_output_bytes = budget;
        let pool = SweepPool::new(MemoryStore::new(), cfg, cells(), 1 << 20).unwrap();
        let batch = plan(812, 4);
        let (runner, gate) = gated(&batch.worlds);
        let release = ReleaseGate(Arc::clone(&gate));
        let handle = pool.start(&owner, batch, runner).unwrap();
        rt.block_on(async {
            gate.entered(&handle).await;
            let key = IdemKey::from_digest(Digest::hash(b"active query"));
            let head = || pool.inspect(|store| store.head(cells().admission));
            let before = head();
            let first = handle.query_active(key);
            let after = head();
            eprintln!("active reply budget {budget}, response {first:?}, admission {before:?} -> {after:?}");
            if budget == 7 {
                assert!(matches!(first, Err(SweepError::Admission(_))));
                assert_eq!(before, after, "denied read changed the durable ledger");
            } else {
                assert_eq!(first.unwrap(), 1);
                assert_ne!(before, after);
                assert!(matches!(handle.query_active(key), Err(SweepError::Admission(_))));
                assert_eq!(after, head(), "duplicate read must not reserve again");
            }
            let live = pool.admission_metrics().occupancy;
            assert_eq!((live.interactive, live.sweep_workers, live.finalizer), (0, 1, 1));
            assert!(handle.cancel().unwrap());
            gate.release();
            let report = handle.wait().await.unwrap();
            assert!(matches!(report.receipt, JobReceipt::Cancelled { .. }));
            assert!(report.audit.is_some());
            assert_eq!(pool.admission_metrics().occupancy, Default::default());
            eprintln!("durably cancelled, finalizer {}ns", report.progress.measurements.finalizer_ns);
        });
        drop(release);
    }
}

#[test]
fn saturating_sweep_preserves_interactive() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let mut batch = plan(83, 8);
    batch.limits.active_worlds = NonZeroUsize::MIN;
    let (runner, gate) = gated(&batch.worlds);
    let release = ReleaseGate(Arc::clone(&gate));
    let handle = pool.start(&owner, batch, runner).unwrap();
    rt.block_on(async {
        gate.entered(&handle).await;
        let mut interactive = plan(84, 1).request;
        interactive.class = RequestClass::Interactive;
        let mut cancel = plan(85, 1).request;
        cancel.class = RequestClass::Cancel;
        let tickets = {
            let mut state = locked(&pool.inner.state);
            let PoolState {
                admitter, store, ..
            } = &mut *state;
            [interactive, cancel].map(|req| admitter.admit(&req, pool.inner.now(), store).unwrap())
        };
        let live = pool.admission_metrics().occupancy;
        eprintln!("saturated same pool, interactive read and cancel admitted: {live:?}");
        assert_eq!(
            (live.sweep_workers, live.interactive, live.finalizer),
            (1, 2, 1)
        );
        let progress = handle.progress();
        assert_eq!((progress.active, progress.enrolled), (1, 8));
        assert!(handle.cancel().unwrap());
        for ticket in tickets {
            settle_admission(
                &mut locked(&pool.inner.state),
                handle.id(),
                ticket,
                ReservationDisposition::Aborted {
                    reason: "read-only control probe".into(),
                },
            )
            .unwrap();
        }
        gate.release();
        let report = handle.wait().await.unwrap();
        assert!(matches!(report.receipt, JobReceipt::Cancelled { .. }));
        assert_eq!(report.progress.admitted, 1);
        assert_eq!(pool.admission_metrics().occupancy.interactive, 0);
    });
    drop(release);
}

#[test]
fn cancel_partial_not_published() {
    struct InEvent(Arc<MovementRunner>, WorldAddr, Arc<Gate>);
    impl WorldRunner for InEvent {
        fn run_slice(
            &self,
            work: WorldWork,
            limit: u64,
            stop: &mut dyn FnMut() -> bool,
        ) -> WorldSliceOutcome {
            let mut at_entry = work.address == self.1;
            self.0.run_slice(work, limit, &mut || {
                let cancelled = stop();
                // The event passed its poll. Cancellation can only take effect
                // after this event completes and before the next one starts.
                if std::mem::take(&mut at_entry) {
                    self.2.hold();
                }
                cancelled
            })
        }
    }
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let mut batch = plan(86, 8);
    batch.limits.active_worlds = NonZeroUsize::MIN;
    let gate = Arc::new(Gate::default());
    let release = ReleaseGate(Arc::clone(&gate));
    let fourth = batch.worlds[3].address;
    let inner = movement_runner(&batch.worlds);
    let runner = Arc::new(InEvent(Arc::clone(&inner), fourth, Arc::clone(&gate)));
    let handle = pool.start(&owner, batch, runner).unwrap();
    let report = rt.block_on(async {
        gate.entered(&handle).await;
        let p = handle.progress();
        assert_eq!((p.finished, p.active, p.enrolled), (3, 1, 8));
        assert!(handle.cancel().unwrap());
        gate.release();
        handle.wait().await.unwrap()
    });
    drop(release);
    eprintln!("cancel after three completions: {:?}", report.progress);
    assert_eq!(
        pool.inspect(|s| s.head(cells().results)),
        GENESIS_COMMIT_REF,
        "a partial aggregate became a successful run root"
    );
    assert_ne!(
        pool.inspect(|s| s.head(cells().diagnostics)),
        GENESIS_COMMIT_REF
    );
    assert!(report.audit.is_some());
    assert_eq!(
        inner.checkpoint_events(fourth, report.checkpoints()[&fourth]),
        1
    );
    assert!(matches!(report.receipt, JobReceipt::Cancelled { .. }));
    assert_eq!((report.progress.admitted, report.progress.finished), (4, 3));
    assert!(report.worlds().is_empty());
    assert_eq!(pool.byte_accounts().retained_result_bytes, 0);
}

#[test]
fn finalizer_capacity_independent() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let batch = plan(87, 1);
    let (runner, gate) = gated(&batch.worlds);
    let release = ReleaseGate(Arc::clone(&gate));
    let handle = pool.start(&owner, batch, runner).unwrap();
    rt.block_on(async {
        gate.entered(&handle).await;
        let queued = plan(88, 1);
        let spare = pool.start(&owner, queued.clone(), movement_runner(&queued.worlds)).unwrap();
        assert_eq!(pool.admission_metrics().occupancy.finalizer, 2);
        assert!(spare.cancel().unwrap());
        let retired = spare.wait().await.unwrap();
        assert!(matches!(retired.receipt, JobReceipt::Cancelled { .. }));
        assert_eq!(retired.progress.admitted, 0);
        assert!(retired.audit.is_some());
        assert!(handle.cancel().unwrap());
        let live = pool.admission_metrics().occupancy;
        assert_eq!((live.finalizer, live.sweep_workers), (1, 1));
        assert!(matches!(handle.progress().receipt, Some(JobReceipt::Draining { .. })));
        gate.release();
        assert!(matches!(handle.wait().await.unwrap().receipt, JobReceipt::Cancelled { .. }));
        let done = pool.admission_metrics().occupancy;
        eprintln!("queued finalizer retired under full load, live owner held until join: {live:?} -> {done:?}");
        assert_eq!((done.finalizer, done.sweep_workers), (0, 0));
    });
    drop(release);
}

#[test]
fn two_cancel_clocks() {
    struct LongEvent(Arc<MovementRunner>, Arc<Gate>);
    impl WorldRunner for LongEvent {
        fn run_slice(
            &self,
            work: WorldWork,
            limit: u64,
            stop: &mut dyn FnMut() -> bool,
        ) -> WorldSliceOutcome {
            let mut starting = true;
            self.0.run_slice(work, limit, &mut || {
                let cancelled = stop();
                if std::mem::take(&mut starting) {
                    self.1.hold();
                    // Keep the event in flight across several clock ticks
                    // after admission has stopped, on the compute worker.
                    std::thread::sleep(std::time::Duration::from_millis(4));
                }
                cancelled
            })
        }
    }
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let batch = plan(89, 1);
    let gate = Arc::new(Gate::default());
    let runner = Arc::new(LongEvent(movement_runner(&batch.worlds), Arc::clone(&gate)));
    let release = ReleaseGate(Arc::clone(&gate));
    let handle = pool.start(&owner, batch, runner).unwrap();
    rt.block_on(async {
        gate.entered(&handle).await;
        handle.cancel().unwrap();
        let stopped = handle.progress().stop_scheduling_ms.unwrap();
        assert_eq!(handle.progress().drain_ms, None);
        handle.cancel().unwrap();
        gate.release();
        let report = handle.wait().await.unwrap();
        let drained = report.progress.drain_ms.unwrap();
        eprintln!("first cancel to scheduling stop {stopped}ms, to retirement {drained}ms");
        assert_eq!(report.progress.stop_scheduling_ms, Some(stopped));
        assert!(drained > stopped);
    });
    drop(release);
}

#[test]
fn draining_readable_after_timeout() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let batch = plan(90, 1);
    let (runner, gate) = gated(&batch.worlds);
    let release = ReleaseGate(Arc::clone(&gate));
    let handle = pool.start(&owner, batch.clone(), runner).unwrap();
    rt.block_on(async {
        gate.entered(&handle).await;
        let id = handle.id();
        handle.cancel().unwrap();
        let draining = handle.progress().receipt;
        assert!(matches!(draining, Some(JobReceipt::Draining { .. })));
        // A zero-deadline observer gets one poll, then closes the connection.
        let mut wait = Box::pin(handle.wait());
        assert!(
            wait.as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
        drop(wait);
        drop(handle);
        assert!(matches!(
            pool.connect(id, batch.request.principal, CompartmentId::new_checked(4)),
            Err(SweepError::WrongScope)
        ));
        let other = pool
            .connect(id, batch.request.principal, batch.compartment)
            .unwrap();
        assert_eq!(other.progress().receipt, draining);
        eprintln!("second authorized observer recovered the same draining audit: {draining:?}");
        gate.release();
        assert!(matches!(
            other.wait().await.unwrap().receipt,
            JobReceipt::Cancelled { .. }
        ));
    });
    drop(release);
}

#[test]
fn one_worker_preserves_dispatch_mode_and_exact_world_order() {
    let rt = runtime();
    let owner = daemon(&rt);
    let mut batch = plan(938, 3);
    batch.limits.working_bytes = batch.worlds[0].working_bytes;
    let mut reference = None;
    let one = NonZeroUsize::MIN;
    let two = NonZeroUsize::new(2).unwrap();
    for (mode, slots) in [
        (SweepMode::Drained, one),
        (SweepMode::Offline, one),
        (SweepMode::ScopedCpu(one), one),
        // The second worker is available. Only the byte limit prevents
        // its admission until the first world has retired.
        (SweepMode::ScopedCpu(two), two),
    ] {
        batch.limits.active_worlds = slots;
        let pool = pool(slots.get());
        let runner = movement_runner(&batch.worlds);
        let handle = pool
            .start_in(&owner, batch.clone(), Arc::clone(&runner), mode)
            .unwrap();
        let report = rt.block_on(handle.wait()).unwrap();
        let progress = &report.progress;
        let m = progress.measurements;
        eprintln!("one admitted worker, three worlds, mode {mode:?}: {m:?}");
        assert_eq!(m.mode, mode);
        assert_eq!(m.peak_active, 1);
        assert_eq!(
            (progress.admitted, progress.finished, progress.active),
            (3, 3, 0)
        );
        assert_eq!(runner.calls.load(Ordering::SeqCst), 9);
        assert_eq!(pool.byte_accounts().working_bytes, 0);
        let occupancy = pool.admission_metrics().occupancy;
        assert_eq!((occupancy.sweep_workers, occupancy.finalizer), (0, 0));
        if matches!(mode, SweepMode::ScopedCpu(_)) {
            assert_eq!((m.teams, m.largest_team), (3, 1));
        } else {
            assert_eq!((m.teams, m.largest_team, m.team_time_ns), (0, 0, 0));
        }
        assert!(matches!(report.receipt, JobReceipt::Complete { .. }));
        assert_eq!(report.worlds().len(), batch.worlds.len());
        for (row, spec) in report.worlds().iter().zip(&batch.worlds) {
            assert_eq!(row.address, spec.address);
            assert_eq!(row.input_root, spec.input_root);
            assert_eq!(row.output_root, runner.expected(spec.address));
            assert_eq!(row.attempts, 6);
        }
        let expected = reference.get_or_insert_with(|| report.worlds().to_vec());
        assert_eq!(report.worlds(), expected.as_slice());
    }
}

#[test]
fn partial_team_admission_failure_retires_every_ticket() {
    let rt = runtime();
    let owner = daemon(&rt);
    let mut limits = config(2);
    // The finalizer and first world exhaust the principal's rate window.
    limits.principal_quota.rate_tokens_per_window = 2;
    limits.principal_quota.rate_window_ms = 100_000;
    let pool = SweepPool::new(MemoryStore::new(), limits, cells(), 1024 * 1024).unwrap();
    let batch = plan(97, 2);
    let runner = movement_runner(&batch.worlds);
    let handle = pool
        .start_in(
            &owner,
            batch,
            Arc::clone(&runner),
            SweepMode::ScopedCpu(NonZeroUsize::new(2).unwrap()),
        )
        .unwrap();
    let report = rt.block_on(handle.wait()).unwrap();
    eprintln!(
        "second ticket denied, first retired without dispatch: {:?}",
        report.progress
    );
    assert!(matches!(report.receipt, JobReceipt::Failed { .. }));
    assert_eq!((report.progress.admitted, report.progress.active), (1, 0));
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    let occupancy = pool.admission_metrics().occupancy;
    assert_eq!((occupancy.sweep_workers, occupancy.finalizer), (0, 0));
    assert_eq!(pool.byte_accounts().working_bytes, 0);
    assert_eq!(
        pool.inspect(|store| store.head(cells().results)),
        GENESIS_COMMIT_REF
    );
    let state = locked(&pool.inner.state);
    let records = state.admitter.ledger().load_all(&state.store);
    assert_eq!(records.len(), 2);
    assert!(
        records
            .values()
            .all(|r| matches!(r.disposition, ReservationDisposition::Aborted { .. }))
    );
}

#[test]
fn one_pool_budget_across_sweeps() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(2);
    let first_plan = plan(91, 1);
    let (first_runner, first_gate) = gated(&first_plan.worlds);
    let first = pool.start(&owner, first_plan, first_runner).unwrap();
    let second_plan = plan(92, 2);
    let (second_runner, second_gate) = gated(&second_plan.worlds);
    let release = (
        ReleaseGate(Arc::clone(&first_gate)),
        ReleaseGate(Arc::clone(&second_gate)),
    );
    rt.block_on(async {
        first_gate.entered(&first).await;
        let second = pool
            .start_in(
                &owner,
                second_plan,
                second_runner,
                SweepMode::ScopedCpu(NonZeroUsize::new(2).unwrap()),
            )
            .unwrap();
        second_gate.entered(&second).await;
        assert_eq!((first.progress().active, second.progress().active), (1, 1));
        // The denied second permit was a probe. Both mappers are busy
        // executing their first world and neither awaits admission.
        assert!(
            locked(&pool.inner.state).waiters.is_empty(),
            "partial CPU team left a wake-up for its abandoned permit probe"
        );
        assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 2);
        assert_eq!(pool.byte_accounts().working_bytes, 8192);
        second_gate.release();
        let report = second.wait().await.unwrap();
        let m = report.progress.measurements;
        eprintln!("one worker retained by another sweep, two-world team split: {m:?}");
        assert_eq!((m.teams, m.largest_team, report.worlds().len()), (2, 1, 2));
        assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 1);
        first_gate.release();
        assert_eq!(first.wait().await.unwrap().worlds().len(), 1);
        assert_eq!(pool.admission_metrics().occupancy.sweep_workers, 0);
    });
    drop(release);
}

#[test]
fn no_inline_on_cap_denial() {
    let rt = runtime();
    let owner = daemon(&rt);
    let pool = pool(1);
    let a = plan(93, 1);
    let (runner, gate) = gated(&a.worlds);
    let release = ReleaseGate(Arc::clone(&gate));
    let first = pool.start(&owner, a, runner).unwrap();
    rt.block_on(async {
        gate.entered(&first).await;
        let b = plan(94, 1);
        let inner = movement_runner(&b.worlds);
        let queued = pool.start(&owner, b.clone(), Arc::clone(&inner)).unwrap();
        // A mapper handed the daemon's IO bit must refuse it before
        // narrowing could hide the violation or admission could queue it.
        let wide = {
            let _guard = owner.cx().clone().set_current_restricted();
            Cx::current().unwrap()
        };
        let metrics = pool.admission_metrics();
        let mut unauthorized = Box::pin(Arc::clone(&pool.inner).map_worlds(
            wide,
            Arc::clone(&queued.shared),
            0..1,
            Arc::clone(&inner),
        ));
        let rejection = unauthorized.as_mut().poll(&mut Context::from_waker(Waker::noop()));
        assert!(
            matches!(&rejection, Poll::Ready(Outcome::Err(SweepError::Runtime(detail)))
                if detail.contains("SweepRegion") && detail.contains("Dispatch") && detail.contains("IO")),
            "wide map context must fail before admission: {rejection:?}"
        );
        drop(unauthorized);
        assert_eq!(pool.admission_metrics(), metrics);
        // Poll the actual mapper once under full load. The runtime thread
        // cannot concurrently poll the queued driver's copy during this probe.
        let cx = rt
            .handle()
            .request_cx_with_budget(asupersync::Budget::INFINITE);
        let region = SweepRegion::new(&cx).unwrap();
        let restricted = {
            let _guard = region.cx().clone().set_current_restricted();
            Cx::current().unwrap()
        };
        let mut probe = Box::pin(Arc::clone(&pool.inner).map_worlds(
            restricted,
            Arc::clone(&queued.shared),
            0..1,
            Arc::clone(&inner),
        ));
        let before = pool.admission_metrics().total_refusals;
        assert!(
            probe
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
        drop(probe);
        assert!(pool.admission_metrics().total_refusals > before);
        assert_eq!(queued.progress().phase, SweepPhase::Queued);
        assert_eq!(
            inner.calls.load(Ordering::SeqCst),
            0,
            "denied world ran inline"
        );
        assert_eq!(queued.progress().admitted, 0);
        gate.release();
        assert_eq!(first.wait().await.unwrap().worlds().len(), 1);
        assert_eq!(queued.wait().await.unwrap().worlds().len(), 1);
        assert_eq!(inner.calls.load(Ordering::SeqCst), 3);
        eprintln!(
            "denied mapper pending, zero callbacks until retirement, three slices after admission"
        );
    });
    drop(release);
}

struct Skew {
    inner: Arc<MovementRunner>,
    early: WorldAddr,
    gate: Gate,
    clock: MonotonicDeadlineClock,
    first_later_finish: Mutex<Option<crate::clock::MonotonicMark>>,
    blocked_ns: Mutex<Option<u128>>,
}

impl WorldRunner for Skew {
    fn run_slice(
        &self,
        work: WorldWork,
        limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        let early = work.address == self.early;
        if early && work.resume.is_none() {
            self.gate.hold();
        }
        let outcome = self.inner.run_slice(work, limit, stop);
        if matches!(outcome, WorldSliceOutcome::Finished { .. }) {
            let mut later = locked(&self.first_later_finish);
            if early {
                let elapsed = self
                    .clock
                    .elapsed_since(later.expect("later world finished first"));
                *locked(&self.blocked_ns) = Some(elapsed.as_std().as_nanos());
            } else if later.is_none() {
                *later = Some(self.clock.mark());
                self.gate.release();
            }
        }
        outcome
    }
}

fn skewed_run(tag: u64) -> (SweepPlan, SweepReport<MemoryStore>, Arc<Skew>) {
    let rt = runtime();
    let owner = daemon(&rt);
    let mut batch = plan(tag, 8);
    let runner = Arc::new(Skew {
        inner: movement_runner(&batch.worlds),
        early: batch.worlds[0].address,
        gate: Gate::default(),
        clock: MonotonicDeadlineClock::system(),
        first_later_finish: Mutex::new(None),
        blocked_ns: Mutex::new(None),
    });
    let canonical = batch.clone();
    batch.worlds.reverse();
    let handle = pool(2).start(&owner, batch, Arc::clone(&runner)).unwrap();
    let report = rt.block_on(handle.wait()).unwrap();
    assert!(matches!(report.receipt, JobReceipt::Complete { .. }));
    assert_eq!(report.worlds().len(), 8);
    assert_ne!(locked(&runner.inner.completed)[0], runner.early);
    (canonical, report, runner)
}

#[test]
fn ordered_reduction() {
    let (batch, report, runner) = skewed_run(95);
    for (world, row) in batch.worlds.iter().zip(report.worlds()) {
        assert_eq!(
            (world.address, world.input_root),
            (row.address, row.input_root)
        );
        assert_eq!(runner.inner.expected(world.address), row.output_root);
        assert_eq!(row.attempts, 6);
    }
    eprintln!(
        "8/8 in address order, physical traces match serial replay, completion order {:?}",
        locked(&runner.inner.completed)
    );
}

#[test]
fn skewed_batch_measured() {
    let (batch, report, runner) = skewed_run(96);
    let m = report.progress.measurements;
    let wait = locked(&runner.blocked_ns).expect("missing head-of-line delay");
    let retained_bytes: u64 = batch.worlds.iter().map(|w| w.result_bytes).sum();
    eprintln!(
        "ordered only, data {:?}, cores {}, working cap {}, retained projection {retained_bytes}, 8/8, later result waiting for first world {wait}ns, {m:?}",
        batch.binding(),
        batch.limits.active_worlds,
        batch.limits.working_bytes
    );
    assert!(wait > 0);
    assert_eq!(m.mode, SweepMode::Drained);
    assert_eq!(m.peak_active, 2);
    assert!((2..=8).contains(&m.peak_retained_maps));
    assert!(
        report
            .worlds()
            .windows(2)
            .all(|w| w[0].address < w[1].address)
    );
    assert_eq!(report.worlds().len(), report.progress.enrolled);
}
