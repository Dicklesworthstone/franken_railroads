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
    task::{Context, Wake},
};

pub(super) fn runtime() -> asupersync::runtime::Runtime {
    asupersync::runtime::RuntimeBuilder::current_thread()
        .blocking_threads(1, 4)
        .build()
        .unwrap()
}
pub(super) fn daemon(rt: &asupersync::runtime::Runtime) -> DaemonRegion {
    DaemonRegion::new(
        &rt.handle()
            .request_cx_with_budget(asupersync::Budget::INFINITE),
    )
    .unwrap()
}
pub(super) fn cells() -> SweepCells {
    SweepCells {
        admission: CellId::from_digest(Digest::hash(b"sweep-test-admission")),
        slices: CellId::from_digest(Digest::hash(b"sweep-test-slices")),
        diagnostics: CellId::from_digest(Digest::hash(b"sweep-test-diagnostics")),
        results: CellId::from_digest(Digest::hash(b"sweep-test-results")),
    }
}
pub(super) fn config(workers: usize) -> AdmissionConfig {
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
pub(super) fn plan(tag: u64, count: usize) -> SweepPlan {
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

fn script(world: &SweepWorld) -> MovementScript {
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

struct MovementRunner {
    scripts: BTreeMap<WorldAddr, MovementScript>,
    snapshots: Mutex<BTreeMap<SnapshotRef, (Vec<u8>, Digest)>>,
    offered: Mutex<BTreeMap<WorldAddr, Vec<u64>>>,
    completed: Mutex<Vec<WorldAddr>>,
    calls: AtomicUsize,
}
fn movement_runner(worlds: &[SweepWorld]) -> Arc<MovementRunner> {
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
struct Gate {
    state: Mutex<(bool, bool, Option<Waker>)>,
    released: Condvar,
}
impl Gate {
    fn hold(&self) {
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
    async fn entered<S: SweepStore>(&self, handle: &SweepHandle<S>) {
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
    fn release(&self) {
        locked(&self.state).1 = true;
        self.released.notify_all();
    }
}
struct ReleaseGate(Arc<Gate>);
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
struct Noop;
impl Wake for Noop {
    fn wake(self: Arc<Self>) {}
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
        let waker = Waker::from(Arc::new(Noop));
        assert!(
            observer
                .as_mut()
                .poll(&mut Context::from_waker(&waker))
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
        let waker = Waker::from(Arc::new(Noop));
        assert!(
            observer
                .as_mut()
                .poll(&mut Context::from_waker(&waker))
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
        let waker = Waker::from(Arc::new(Noop));
        let mut cx = Context::from_waker(&waker);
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
        // Probe the same admission future used by the second mapper while the
        // first sweep owns its real, gated native worker.
        let mut admission = Box::pin(pool.inner.acquire(
            &cx,
            &second.shared,
            &second_plan.worlds[0],
        ));
        let waker = Waker::from(Arc::new(Noop));
        assert!(
            admission
                .as_mut()
                .poll(&mut Context::from_waker(&waker))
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
