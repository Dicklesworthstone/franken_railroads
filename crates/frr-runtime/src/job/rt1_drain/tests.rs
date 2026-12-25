#![cfg(test)]
use super::*;
use crate::{
    admission::{
        AdmissionDenied, Admitter, BudgetKind, BudgetPool, DenialReason, ReservationDisposition,
        ReservationLedger,
    },
    sweep::{
        SweepError, SweepPhase, SweepPool, SweepReport,
        fixtures::{ReleaseGate, config, plan},
    },
};
use frr_core::key::CompartmentId;
use std::{
    task::{Context, Waker},
    time::Duration,
};

fn denied(error: AdmissionDenied, expected: DenialReason) {
    assert_eq!(error.reason(), &expected);
    assert_eq!(error.refusal_code(), RefusalCode::RC_617);
    assert!(error.retry_after_ms().is_some_and(|t| t > 0));
    eprintln!("next request refused: {error}");
}

fn release<S: SweepStore>(
    admitter: &mut Admitter,
    store: &mut S,
    mut ticket: crate::admission::AdmittedTicket,
) {
    admitter
        .settle_and_release(
            &mut ticket,
            ReservationDisposition::Aborted {
                reason: "probe retired".into(),
            },
            store,
        )
        .unwrap();
}

/// Fill a single counter. The second request is valid on its own, is
/// refused before ledger publication and succeeds once the first retires.
fn fill<S: SweepStore>(store: &mut S, limits: SweepLimits, kind: BudgetKind) {
    let mut cfg = config(3);
    let mut a = plan(171, 1).request;
    let mut b = plan(172, 1).request;
    match kind {
        BudgetKind::ActiveWorlds => {
            cfg.batch.max_active_worlds = limits.active_worlds.get();
            a.active_worlds = cfg.batch.max_active_worlds;
            b.active_worlds = 1;
        }
        BudgetKind::InputBytes => {
            cfg.batch.max_input_bytes = limits.working_bytes;
            a.input_bytes = limits.working_bytes;
            b.input_bytes = 1;
        }
        BudgetKind::RetainedResults => {
            cfg.batch.max_retained_results = limits.retained_results;
            a.retained_results = limits.retained_results;
            b.retained_results = 1;
        }
        _ => panic!("unsupported probe {kind:?}"),
    }
    let mut admission = Admitter::new(cfg, cells().admission).unwrap();
    let charged = admission.admit(&a, 10, store).unwrap();
    let before = store.head(cells().admission);
    let live = admission.metrics().occupancy;
    assert_eq!((live.batch, live.sweep_workers), (1, 1));
    let error = admission
        .admit_and_run(&b, 11, store, |_| panic!("denied request ran inline"))
        .unwrap_err();
    denied(error, DenialReason::Budget(kind));
    assert_eq!(store.head(cells().admission), before);
    assert_eq!(admission.metrics().occupancy, live);
    release(&mut admission, store, charged);
    let next = admission.admit(&b, 12, store).unwrap();
    release(&mut admission, store, next);
    assert_eq!(admission.metrics().occupancy, Default::default());
}

fn balances<S: SweepStore>(
    pool: &SweepPool<S>,
    workers: usize,
    finalizers: usize,
    working: u64,
    retained: u64,
) {
    let occupancy = pool.admission_metrics().occupancy;
    assert_eq!(
        (
            occupancy.batch,
            occupancy.sweep_workers,
            occupancy.finalizer
        ),
        (workers, workers, finalizers)
    );
    assert_eq!(
        pool.byte_accounts(),
        ByteAccountSnapshot {
            working_bytes: working,
            retained_result_bytes: retained
        }
    );
    eprintln!(
        "worker, finalizer, working and retained credit: {occupancy:?} {:?}",
        pool.byte_accounts()
    );
}

fn published<S: SweepStore>(pool: &SweepPool<S>, report: &SweepReport<S>, count: usize) {
    let JobReceipt::Complete { artifact, anchor } = report.receipt else {
        panic!("unexpected report {report:?}")
    };
    assert_eq!(report.worlds().len(), count);
    assert_eq!(report.progress.finished, count);
    assert_eq!(report.progress.active, 0);
    pool.inspect(|s| {
        assert_eq!(s.head(cells().results), anchor);
        let prefix = s
            .resolve(cells().results, AnchorRef::from_digest(anchor.digest()))
            .unwrap();
        let roots = prefix.head_blobs();
        assert_eq!(roots.len(), 1);
        let blob = *roots.first().unwrap();
        assert_eq!(blob.digest(), artifact);
        let bytes = s.read(&blob).unwrap();
        assert_eq!(BlobRef::for_bytes(&bytes), blob);
        assert!(bytes.starts_with(b"frr.runtime.sweep/manifest/v1\0"));
        for row in report.worlds() {
            assert!(bytes.windows(32).any(|w| w == row.output_root.as_bytes()));
        }
    });
}

#[test]
fn saturate_active_worlds() {
    drivers!(|store, daemon| {
        let mut store = store;
        let mut p = plan(1, 2);
        p.limits.active_worlds = NonZeroUsize::MIN;
        p.limits.queued_worlds = 1;
        fill(&mut store, p.limits, BudgetKind::ActiveWorlds);
        // Two physical permits available. This job may spend only one.
        let pool = SweepPool::new(store, config(2), cells(), 2048).unwrap();
        let gate = Arc::new(Gate::default());
        let _release = ReleaseGate(gate.clone());
        let world = CountingWorld::new(1, Some(gate.clone()));
        let h = pool.start(daemon, p, world.clone()).unwrap();
        gate.entered(&h).await;
        balances(&pool, 1, 1, 4096, 0);
        assert_eq!(h.progress().admitted, 1);
        gate.release();
        let report = h.wait().await.unwrap();
        assert_eq!(report.progress.measurements.peak_active, 1);
        assert_eq!(world.calls.load(Ordering::SeqCst), 2);
        published(&pool, &report, 2);
        balances(&pool, 0, 0, 0, 2048);
        drop(report);
        balances(&pool, 0, 0, 0, 0);
        pool.inspect(|s| heads(s))
    });
}

#[test]
fn retained_results_after_retirement() {
    drivers!(|store, daemon| {
        let mut store = store;
        let p = plan(41, 1);
        let cell = cells().slices;
        let (grant, _) = SliceLedger::new(cell)
            .reserve_slice(
                &mut store,
                ReserveRequest {
                    run: Digest::hash(b"retention"),
                    initial_cap: 1,
                    requested_events: 1,
                    caller_resume: None,
                    now_monotonic_ms: 0,
                    run_expiry_ms: 100,
                },
            )
            .unwrap();
        let world = &p.worlds[0];
        let mut accounts = Vec::new();
        let mut dispatcher = SliceDispatcher::new(p.limits, cell, 1024);
        let report = dispatcher
            .dispatch_slice(
                &mut store,
                &*CountingWorld::new(1, None),
                WorldWork::new(world.address, world.input_root, None, grant),
                SliceDispatchConfig {
                    quantum: 1,
                    working_bytes: 4096,
                    result_bytes: 1024,
                },
                || DeadlineDuration::from_std(Duration::ZERO),
                |sample| accounts.push(sample),
            )
            .unwrap();
        assert!(matches!(report.receipt, JobReceipt::Complete { .. }));
        assert_eq!(
            accounts,
            [
                ByteAccountSnapshot {
                    working_bytes: 4096,
                    retained_result_bytes: 0
                },
                ByteAccountSnapshot {
                    working_bytes: 0,
                    retained_result_bytes: 1024
                }
            ]
        );
        let pool = SweepPool::new(store, config(1), cells(), 1024).unwrap();
        let gate = Arc::new(Gate::default());
        let _release = ReleaseGate(gate.clone());
        let h = pool
            .start(daemon, p, CountingWorld::new(1, Some(gate.clone())))
            .unwrap();
        gate.entered(&h).await;
        balances(&pool, 1, 1, 4096, 0);
        gate.release();
        let finished = h.wait().await.unwrap();
        published(&pool, &finished, 1);
        balances(&pool, 0, 0, 0, 1024);
        drop(h);
        balances(&pool, 0, 0, 0, 1024);
        assert!(matches!(
            pool.start(daemon, plan(42, 1), CountingWorld::new(1, None)),
            Err(SweepError::Invalid(
                "shared retained-result or enrollment capacity unavailable"
            ))
        ));
        drop(finished);
        balances(&pool, 0, 0, 0, 0);
        let next = pool
            .start(daemon, plan(42, 1), CountingWorld::new(1, None))
            .unwrap()
            .wait()
            .await
            .unwrap();
        published(&pool, &next, 1);
        drop(next);
        balances(&pool, 0, 0, 0, 0);
        pool.inspect(|s| heads(s))
    });
}

#[test]
fn cancel_queued_job() {
    drivers!(|store, daemon| {
        let mut cfg = config(1);
        cfg.batch.max_retained_results = 2;
        let pool = SweepPool::new(store, cfg, cells(), 2048).unwrap();
        let gate = Arc::new(Gate::default());
        let _release = ReleaseGate(gate.clone());
        let first = pool
            .start(
                daemon,
                plan(11, 1),
                CountingWorld::new(1, Some(gate.clone())),
            )
            .unwrap();
        gate.entered(&first).await;
        let slice = pool.inspect(|s| s.head(cells().slices));
        let before = pool.admission_metrics().total_refusals;
        let blocked = CountingWorld::new(1, None);
        let queued = pool.start(daemon, plan(12, 1), blocked.clone()).unwrap();
        // Observe denial at the actual mapper so inline execution cannot be
        // hidden by cancelling the job before the driver has ever been polled.
        for _ in 0..1024 {
            if pool.admission_metrics().total_refusals > before {
                break;
            }
            asupersync::runtime::yield_now().await;
        }
        assert!(
            pool.admission_metrics().total_refusals > before,
            "queued mapper never attempted admission"
        );
        assert_eq!(
            blocked.calls.load(Ordering::SeqCst),
            0,
            "unadmitted world ran inline"
        );
        assert_eq!(queued.progress().phase, SweepPhase::Queued);
        balances(&pool, 1, 2, 4096, 0);
        assert!(queued.cancel().unwrap());
        let cancelled = queued.wait().await.unwrap();
        assert!(matches!(cancelled.receipt, JobReceipt::Cancelled { .. }));
        assert!(
            cancelled.audit.is_some()
                && cancelled.worlds().is_empty()
                && cancelled.checkpoints().is_empty()
        );
        assert_eq!(
            (cancelled.progress.admitted, cancelled.progress.active),
            (0, 0)
        );
        assert_eq!(blocked.calls.load(Ordering::SeqCst), 0);
        assert_eq!(pool.inspect(|s| s.head(cells().slices)), slice);
        balances(&pool, 1, 1, 4096, 0);
        // Keep both the receipt and its handle alive. An empty cancelled
        // report owns no output bytes and must not strand the next result.
        let replacement = pool
            .start(daemon, plan(13, 1), CountingWorld::new(1, None))
            .expect("queued cancellation must return its unused result reservation");
        gate.release();
        let a = first.wait().await.unwrap();
        let b = replacement.wait().await.unwrap();
        assert_eq!((a.worlds().len(), b.worlds().len()), (1, 1));
        assert_eq!(blocked.calls.load(Ordering::SeqCst), 0);
        balances(&pool, 0, 0, 0, 2048);
        drop((cancelled, a, b));
        balances(&pool, 0, 0, 0, 0);
        pool.inspect(|s| heads(s))
    });
}

#[test]
fn cancel_running_job() {
    drivers!(|store, daemon| {
        let pool = SweepPool::new(store, config(1), cells(), 4096).unwrap();
        let gate = Arc::new(Gate::default());
        let _release = ReleaseGate(gate.clone());
        let mut p = plan(21, 2);
        p.limits.active_worlds = NonZeroUsize::MIN;
        let address = p.worlds[0].address;
        let runner = CountingWorld::new(8, Some(gate.clone()));
        let h = pool.start(daemon, p, runner.clone()).unwrap();
        gate.entered(&h).await;
        let live = pool.inspect(|s| s.head(cells().slices));
        assert!(h.cancel().unwrap());
        let draining = h.progress();
        let stopped = draining.stop_scheduling_ms.unwrap();
        assert_eq!(draining.phase, SweepPhase::Draining);
        assert!(matches!(
            draining.receipt,
            Some(JobReceipt::Draining { .. })
        ));
        assert!(draining.drain_ms.is_none());
        assert_eq!((draining.admitted, draining.active), (1, 1));
        balances(&pool, 1, 1, 4096, 0);
        pool.inspect(|s| {
            assert_eq!(s.head(cells().slices), live);
            let rows = ReservationLedger::new(cells().admission).load_all(s);
            assert_eq!(rows.len(), 2);
            assert!(
                rows.values()
                    .all(|r| r.disposition == ReservationDisposition::Reserved)
            );
        });
        assert_eq!(runner.count(address), 0);
        gate.release();
        let report = h.wait().await.unwrap();
        assert!(matches!(report.receipt, JobReceipt::Cancelled { .. }));
        assert_eq!(report.progress.stop_scheduling_ms, Some(stopped));
        let retired = report.progress.drain_ms.unwrap();
        assert!(retired > stopped);
        assert_eq!(runner.count(address), 1, "the in-flight event commits once");
        assert_eq!(
            runner.calls.load(Ordering::SeqCst),
            1,
            "no new slice after cancellation"
        );
        assert_eq!((report.progress.admitted, report.progress.active), (1, 0));
        assert_eq!(report.checkpoints().len(), 1);
        balances(&pool, 0, 0, 0, 0);
        eprintln!("job stopped scheduling in {stopped}ms and retired after {retired}ms");
        pool.inspect(|s| {
            let reservations = ReservationLedger::new(cells().admission).load_all(s);
            assert_eq!(reservations.len(), 2);
            assert!(
                reservations
                    .values()
                    .all(|r| matches!(r.disposition, ReservationDisposition::Aborted { .. }))
            );
            let slices = SliceLedger::new(cells().slices).try_load_all(s).unwrap();
            assert_eq!(slices.len(), 1);
            let row = slices.values().next().unwrap();
            assert_eq!(row.consumed_total, 1);
            assert!(matches!(
                row.status,
                SliceRunStatus::Stopped {
                    wall_expired: false,
                    ..
                }
            ));
            assert_eq!(s.head(cells().results), GENESIS_COMMIT_REF);
            heads(s)
        })
    });
}

#[test]
fn client_timeout_during_drain() {
    drivers!(|store, daemon| {
        let pool = SweepPool::new(store, config(1), cells(), 4096).unwrap();
        let gate = Arc::new(Gate::default());
        let _release = ReleaseGate(gate.clone());
        let p = plan(31, 1);
        let client = pool
            .start(daemon, p.clone(), CountingWorld::new(9, Some(gate.clone())))
            .unwrap();
        gate.entered(&client).await;
        let id = client.id();
        client.cancel().unwrap();
        let receipt = client.progress().receipt.unwrap();
        let JobReceipt::Draining { audit } = receipt else {
            panic!("terminal receipt before retirement")
        };
        let mut wait = Box::pin(client.wait());
        assert!(
            wait.as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
        drop(wait);
        drop(client);
        assert!(matches!(
            pool.connect(id, p.request.principal, CompartmentId::new_checked(4)),
            Err(SweepError::WrongScope)
        ));
        assert!(matches!(
            pool.connect(id, frr_core::ids::PrincipalId::new(8), p.compartment),
            Err(SweepError::WrongScope)
        ));
        let other = pool
            .connect(id, p.request.principal, p.compartment)
            .unwrap();
        assert_eq!(other.progress().receipt, Some(receipt));
        balances(&pool, 1, 1, 4096, 0);
        pool.inspect(|s| {
            let cell = cells().diagnostics;
            let prefix = s
                .resolve(cell, AnchorRef::from_digest(s.head(cell).digest()))
                .unwrap();
            assert_eq!(
                prefix.head_blobs().first().unwrap().digest(),
                audit.digest()
            );
        });
        gate.release();
        let report = other.wait().await.unwrap();
        assert!(matches!(report.receipt, JobReceipt::Cancelled { .. }));
        assert_ne!(report.audit, Some(audit));
        balances(&pool, 0, 0, 0, 0);
        pool.inspect(|s| heads(s))
    });
}

#[test]
fn admission_at_integer_max_refuses_one_more_unit() {
    drivers!(|store, _daemon| {
        let mut store = store;
        let mut cfg = config(3);
        cfg.batch.max_input_bytes = u64::MAX;
        cfg.batch.max_projected_output_bytes = u64::MAX;
        cfg.batch.max_retained_results = usize::MAX;
        cfg.batch.max_active_worlds = usize::MAX;
        let mut a = Admitter::new(cfg, cells().admission).unwrap();
        let mut full = plan(201, 1).request;
        full.active_worlds = usize::MAX;
        full.retained_results = usize::MAX;
        full.input_bytes = u64::MAX;
        full.projected_output_bytes = u64::MAX;
        let ticket = a.admit(&full, 1, &mut store).unwrap();
        let before = heads(&store);
        for (tag, kind) in [
            (202, BudgetKind::InputBytes),
            (203, BudgetKind::ProjectedOutputBytes),
            (204, BudgetKind::ActiveWorlds),
            (205, BudgetKind::RetainedResults),
        ] {
            let mut next = plan(tag, 1).request;
            match kind {
                BudgetKind::InputBytes => next.input_bytes = 1,
                BudgetKind::ProjectedOutputBytes => next.projected_output_bytes = 1,
                BudgetKind::ActiveWorlds => next.active_worlds = 1,
                BudgetKind::RetainedResults => next.retained_results = 1,
                _ => unreachable!(),
            }
            denied(
                a.admit(&next, 2, &mut store).unwrap_err(),
                DenialReason::Budget(kind),
            );
            assert_eq!(heads(&store), before);
            assert_eq!(a.metrics().occupancy.sweep_workers, 1);
        }
        release(&mut a, &mut store, ticket);
        full.idem_key = plan(206, 1).request.idem_key;
        let ticket = a.admit(&full, 3, &mut store).unwrap();
        release(&mut a, &mut store, ticket);
        assert_eq!(a.metrics().occupancy, Default::default());
        heads(&store)
    });
}

#[test]
fn saturate_events_per_world() {
    drivers!(|store, daemon| {
        let mut store = store;
        let mut p = plan(7, 1);
        p.limits.events_per_world = 3;
        let mut ledger = SliceLedger::new(cells().slices);
        let run = Digest::hash(b"event boundary");
        let mut req = ReserveRequest {
            run,
            initial_cap: p.limits.events_per_world,
            requested_events: 4,
            caller_resume: None,
            now_monotonic_ms: 1,
            run_expiry_ms: 20,
        };
        let (grant, _) = ledger.reserve_slice(&mut store, req).unwrap();
        assert_eq!(grant.reserved_events, 3);
        let checkpoint = SnapshotRef::from_digest(Digest::hash(b"event boundary / 3"));
        let (settled, _, _) = ledger
            .settle_slice(
                &mut store,
                &grant,
                &WorldSliceOutcome::Yielded {
                    events: 3,
                    resume: checkpoint,
                },
                false,
            )
            .unwrap();
        assert_eq!((settled.remaining_events, settled.consumed_total), (0, 3));
        req.caller_resume = Some(checkpoint);
        let before = heads(&store);
        assert!(
            matches!(ledger.reserve_slice(&mut store,req),Err(SliceJobError::RunExhausted{run:id,remaining_events:0}) if id==run)
        );
        assert_eq!(heads(&store), before);
        let pool = SweepPool::new(store, config(1), cells(), 4096).unwrap();
        let runner = CountingWorld::new(4, None);
        let address = p.worlds[0].address;
        let report = pool
            .start(daemon, p, runner.clone())
            .unwrap()
            .wait()
            .await
            .unwrap();
        assert!(matches!(report.receipt, JobReceipt::Cancelled { .. }));
        assert_eq!(runner.count(address), 3);
        assert_eq!(*runner.offers.lock().unwrap(), [2, 1]);
        assert!(report.worlds().is_empty());
        assert!(report.checkpoints().contains_key(&address));
        assert_eq!(
            pool.inspect(|s| s.head(cells().results)),
            GENESIS_COMMIT_REF
        );
        balances(&pool, 0, 0, 0, 0);
        eprintln!("three-event cap consumed 2+1, no fourth event or result");
        drop(report);
        pool.inspect(|s| heads(s))
    });
}

#[test]
fn saturate_wall_limit_ms() {
    drivers!(|store, _daemon| {
        let mut store = store;
        let mut p = plan(8, 1);
        p.limits.wall_limit_ms = 10;
        let world = &p.worlds[0];
        let cell = cells().slices;
        let mut ledger = SliceLedger::new(cell);
        let run = Digest::hash(b"wall boundary");
        let mut req = ReserveRequest {
            run,
            initial_cap: 5,
            requested_events: 5,
            caller_resume: None,
            now_monotonic_ms: 20,
            run_expiry_ms: 30,
        };
        let (grant, _) = ledger.reserve_slice(&mut store, req).unwrap();
        let mut dispatcher = SliceDispatcher::new(p.limits, cell, 1024);
        let runner = CountingWorld::new(5, None);
        let mut ticks = [8, 9, 10].into_iter();
        let report = dispatcher
            .dispatch_slice(
                &mut store,
                &*runner,
                WorldWork::new(world.address, world.input_root, None, grant),
                SliceDispatchConfig {
                    quantum: 5,
                    working_bytes: 4096,
                    result_bytes: 1024,
                },
                || DeadlineDuration::from_millis(ticks.next().expect("must stop at wall limit")),
                |_| {},
            )
            .unwrap();
        let WorldSliceOutcome::Stopped { events: 2, resume } = report.outcome else {
            panic!("wall limit ignored {report:?}")
        };
        assert!(matches!(
            report.settled.status,
            SliceRunStatus::Stopped {
                wall_expired: true,
                last_consumed: 2,
                ..
            }
        ));
        assert_eq!(report.settled.remaining_events, 3);
        assert_eq!(runner.count(world.address), 2);
        let before = heads(&store);
        req.now_monotonic_ms = 30;
        req.run_expiry_ms = 99;
        req.caller_resume = Some(resume);
        assert!(
            matches!(ledger.reserve_slice(&mut store,req),Err(SliceJobError::RunExpired{run:id}) if id==run)
        );
        assert_eq!(heads(&store), before);
        assert_eq!(
            dispatcher.byte_accounts().snapshot(),
            ByteAccountSnapshot {
                working_bytes: 0,
                retained_result_bytes: 0
            }
        );
        eprintln!("deadline 10 ms fired on third stop check, original expiry 30 refused extension");
        before
    });
}

#[test]
fn saturate_queued_worlds() {
    drivers!(|store, daemon| {
        let mut store = store;
        let mut p = plan(2, 2);
        p.limits.active_worlds = NonZeroUsize::MIN;
        p.limits.queued_worlds = 1;
        let mut cfg = config(1);
        cfg.batch.max_queue = p.limits.queued_worlds;
        let mut admission = Admitter::new(cfg.clone(), cells().admission).unwrap();
        let held = admission
            .admit(&plan(100, 1).request, 0, &mut store)
            .unwrap();
        let queued = plan(101, 1).request;
        admission.enqueue(queued.clone(), 1).unwrap();
        let occupied = admission.metrics().occupancy;
        assert_eq!((occupied.sweep_workers, occupied.queued), (1, 1));
        denied(
            admission.enqueue(plan(102, 1).request, 2).unwrap_err(),
            DenialReason::Queue,
        );
        assert_eq!(admission.metrics().occupancy, occupied);
        assert_eq!(admission.ledger().load_all(&store).len(), 1);
        release(&mut admission, &mut store, held);
        let next = admission
            .dequeue_and_admit(BudgetPool::Batch, 4, &mut store)
            .unwrap()
            .unwrap();
        assert_eq!(next.idem_key, queued.idem_key);
        assert_eq!(
            (
                admission.metrics().queue_age_ms_max,
                admission.metrics().occupancy.queued
            ),
            (3, 0)
        );
        release(&mut admission, &mut store, next);
        let pool = SweepPool::new(store, cfg, cells(), 4096).unwrap();
        let world = CountingWorld::new(1, None);
        let mut too_many = plan(3, 3);
        too_many.limits = p.limits;
        assert!(matches!(
            pool.start(daemon, too_many, world.clone()),
            Err(SweepError::Invalid(
                "finite enrollment exceeds active/queued or retained-result bounds"
            ))
        ));
        assert_eq!(world.calls.load(Ordering::SeqCst), 0);
        let report = pool.start(daemon, p, world).unwrap().wait().await.unwrap();
        published(&pool, &report, 2);
        drop(report);
        balances(&pool, 0, 0, 0, 0);
        pool.inspect(|s| heads(s))
    });
}

#[test]
fn saturate_retained_results() {
    drivers!(|store, daemon| {
        let mut store = store;
        let mut p = plan(4, 1);
        p.limits.retained_results = 1;
        fill(&mut store, p.limits, BudgetKind::RetainedResults);
        let mut cfg = config(2);
        cfg.batch.max_retained_results = 1;
        let pool = SweepPool::new(store, cfg, cells(), 4096).unwrap();
        let world = CountingWorld::new(1, None);
        let report = pool
            .start(daemon, p, world.clone())
            .unwrap()
            .wait()
            .await
            .unwrap();
        published(&pool, &report, 1);
        balances(&pool, 0, 0, 0, 1024);
        let before = pool.inspect(|s| heads(s));
        assert!(matches!(
            pool.start(daemon, plan(5, 1), world.clone()),
            Err(SweepError::Invalid(
                "shared retained-result or enrollment capacity unavailable"
            ))
        ));
        assert_eq!(world.calls.load(Ordering::SeqCst), 1);
        assert_eq!(pool.inspect(|s| heads(s)), before);
        drop(report);
        balances(&pool, 0, 0, 0, 0);
        let next = pool
            .start(daemon, plan(5, 1), CountingWorld::new(1, None))
            .unwrap()
            .wait()
            .await
            .unwrap();
        published(&pool, &next, 1);
        drop(next);
        pool.inspect(|s| heads(s))
    });
}

#[test]
fn saturate_working_bytes() {
    drivers!(|store, daemon| {
        let mut store = store;
        let mut p = plan(6, 2);
        p.limits.working_bytes = 4096;
        fill(&mut store, p.limits, BudgetKind::InputBytes);
        let pool = SweepPool::new(store, config(2), cells(), 4096).unwrap();
        let gate = Arc::new(Gate::default());
        let _release = ReleaseGate(gate.clone());
        let runner = CountingWorld::new(1, Some(gate.clone()));
        let h = pool.start(daemon, p, runner.clone()).unwrap();
        gate.entered(&h).await;
        balances(&pool, 1, 1, 4096, 0);
        assert_eq!(runner.calls.load(Ordering::SeqCst), 1);
        gate.release();
        let report = h.wait().await.unwrap();
        assert_eq!(report.progress.measurements.peak_active, 1);
        published(&pool, &report, 2);
        drop(report);
        balances(&pool, 0, 0, 0, 0);
        pool.inspect(|s| heads(s))
    });
}
