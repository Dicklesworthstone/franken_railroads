//! Admission recovery must preserve the original budget and reject grants before compute.
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};

use frr_core::{
    Digest,
    ids::{AnchorRef, CellCommitRef, CellId, SnapshotRef, WorldId},
    refusal::RefusalCode,
};
use frr_runtime::{
    clock::DeadlineDuration,
    job::{
        ByteAccounts, ReserveRequest, SliceDispatchConfig, SliceDispatcher, SliceGroupRequest,
        SliceJobError, SliceLedger, SliceRunStatus, SweepLimits, WorldAddr, WorldRunner,
        WorldSliceGrant, WorldSliceOutcome, WorldWork,
    },
};
use frr_store::{
    BlobRef, BlobStore, CellFault, CellRead, CellWriter, CommittedPrefix, Lease, ReaderPin,
    memory::MemoryStore, read::PinRegistry,
};

fn cell() -> CellId {
    CellId::from_digest(Digest::hash(b"job-recovery-tests"))
}

fn request(run: Digest, requested_events: u64) -> ReserveRequest {
    ReserveRequest {
        run,
        initial_cap: 5,
        requested_events,
        caller_resume: None,
        now_monotonic_ms: 0,
        run_expiry_ms: 1_000,
    }
}

fn limits() -> SweepLimits {
    SweepLimits {
        active_worlds: std::num::NonZeroUsize::new(1).unwrap(),
        queued_worlds: 2,
        retained_results: 2,
        working_bytes: 64,
        events_per_world: 5,
        wall_limit_ms: 1_000,
    }
}

fn work(grant: WorldSliceGrant) -> WorldWork {
    WorldWork::new(
        WorldAddr::new(WorldId::new(1)),
        Digest::hash(b"world-input"),
        grant.resume,
        grant,
    )
}

fn config() -> SliceDispatchConfig {
    SliceDispatchConfig {
        quantum: 2,
        working_bytes: 32,
        result_bytes: 16,
    }
}

#[derive(Clone, Copy, Debug)]
enum ReadFault {
    Healthy,
    NoPin,
    MissingBlob,
    ChangedBlob,
    EmptyHistory,
    MissingLastCommit,
}

struct FaultStore {
    inner: MemoryStore,
    fault: ReadFault,
}

impl CellRead for FaultStore {
    fn head(&self, cell: CellId) -> CellCommitRef {
        self.inner.head(cell)
    }

    fn resolve(&self, cell: CellId, anchor: AnchorRef) -> Option<CommittedPrefix> {
        self.inner.resolve(cell, anchor)
    }

    fn pin(&self, cell: CellId, anchor: AnchorRef) -> Option<ReaderPin> {
        if matches!(self.fault, ReadFault::NoPin) {
            return None;
        }
        let actual = Arc::new(self.inner.pin(cell, anchor)?);
        let mut prefix = actual.prefix().clone();
        if matches!(self.fault, ReadFault::EmptyHistory) {
            prefix.commits.clear();
        }
        if matches!(self.fault, ReadFault::MissingLastCommit) {
            prefix.commits.pop();
        }
        let fault = self.fault;
        Some(ReaderPin::new(
            0,
            prefix,
            Arc::new(Mutex::new(PinRegistry::new())),
            Box::new(move |blob| match fault {
                ReadFault::MissingBlob => None,
                ReadFault::ChangedBlob => Some(b"damaged durable record".to_vec()),
                _ => actual.read_blob(blob),
            }),
        ))
    }
}

impl BlobStore for FaultStore {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        self.inner.read(blob)
    }
}

impl Lease for FaultStore {
    fn acquire(&mut self, cell: CellId) -> Result<(Box<dyn CellWriter>, u64), CellFault> {
        self.inner.acquire(cell)
    }

    fn current_epoch(&self, cell: CellId) -> u64 {
        self.inner.current_epoch(cell)
    }
}

#[test]
fn unreadable_history_cannot_reset_a_logical_runs_budget() {
    for fault in [
        ReadFault::NoPin,
        ReadFault::MissingBlob,
        ReadFault::ChangedBlob,
        ReadFault::EmptyHistory,
    ] {
        let mut store = FaultStore {
            inner: MemoryStore::new(),
            fault: ReadFault::Healthy,
        };
        let run = Digest::hash(b"existing-run");
        let mut ledger = SliceLedger::new(cell());
        let (grant, _) = ledger.reserve_slice(&mut store, request(run, 2)).unwrap();
        let head = store.head(cell());
        let epoch = store.current_epoch(cell());
        store.fault = fault;

        // Reconnection with a much larger caller-supplied cap must not turn an
        // unavailable committed history into a fresh logical run.
        let mut recovered = SliceLedger::new(cell());
        let mut retry = request(run, 100);
        retry.initial_cap = 1_000;
        assert!(
            matches!(
                recovered.reserve_slice(&mut store, retry),
                Err(SliceJobError::StoreFault(_))
            ),
            "history fault {fault:?} minted an allowance"
        );
        assert!(matches!(
            recovered.try_load_all(&store),
            Err(SliceJobError::StoreFault(_))
        ));
        assert!(matches!(
            recovered.settle_slice(
                &mut store,
                &grant,
                &WorldSliceOutcome::Finished {
                    events: 1,
                    output_root: Digest::hash(b"output")
                },
                false,
            ),
            Err(SliceJobError::StoreFault(_))
        ));
        assert_eq!(store.head(cell()), head, "unreadable history was rewritten");
        assert_eq!(
            store.current_epoch(cell()),
            epoch,
            "failed read acquired a writer"
        );

        store.fault = ReadFault::Healthy;
        let record = recovered.try_load_run(&store, run).unwrap().unwrap();
        assert_eq!(record.remaining_events, 5);
        assert_eq!(record.consumed_total, 0);
        recovered.validate_grant(&store, &grant).unwrap();
        eprintln!("recovery rejected {fault:?}; original reservation and head remain intact");
    }
}

#[test]
fn truncated_nonempty_history_cannot_revive_an_already_settled_grant() {
    let mut store = FaultStore {
        inner: MemoryStore::new(),
        fault: ReadFault::Healthy,
    };
    let mut ledger = SliceLedger::new(cell());
    let run = Digest::hash(b"settled-before-truncation");
    let (grant, _) = ledger.reserve_slice(&mut store, request(run, 2)).unwrap();
    ledger
        .settle_slice(
            &mut store,
            &grant,
            &WorldSliceOutcome::Yielded {
                events: 2,
                resume: SnapshotRef::from_digest(Digest::hash(b"settled-checkpoint")),
            },
            false,
        )
        .unwrap();
    store.fault = ReadFault::MissingLastCommit;
    let head = store.head(cell());
    assert!(matches!(
        ledger.validate_grant(&store, &grant),
        Err(SliceJobError::StoreFault(_))
    ));
    let mut dispatcher = SliceDispatcher::new(limits(), cell(), 64);
    let runner = ObservedRunner::new(false);
    assert!(matches!(
        dispatcher.dispatch_slice(
            &mut store,
            &runner,
            work(grant),
            config(),
            || DeadlineDuration::ZERO,
            |_| {},
        ),
        Err(SliceJobError::StoreFault(_))
    ));
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    assert_eq!(store.head(cell()), head);
    store.fault = ReadFault::Healthy;
    assert_eq!(
        ledger
            .try_load_run(&store, run)
            .unwrap()
            .unwrap()
            .consumed_total,
        2
    );
    eprintln!("a truncated nonempty prefix cannot revive the already-settled reservation");
}

#[test]
fn malformed_committed_ledger_record_is_not_silently_skipped() {
    use frr_core::ids::IdemKey;
    use frr_store::{CanonicalBatch, CellWrite, InlineObject};

    let mut store = MemoryStore::new();
    let inline = InlineObject::new(b"not a slice ledger record".to_vec());
    let expected = store.head(cell());
    let (mut writer, _) = store.acquire(cell()).unwrap();
    writer
        .commit(CellWrite {
            expected,
            key: IdemKey::from_digest(Digest::hash(b"malformed-ledger-record")),
            proposal: CanonicalBatch::new(vec![inline.blob().digest()]).with_inline(inline),
        })
        .unwrap();
    let head = store.head(cell());
    let mut ledger = SliceLedger::new(cell());
    assert!(matches!(
        ledger.reserve_slice(&mut store, request(Digest::hash(b"run"), 2)),
        Err(SliceJobError::StoreFault(_))
    ));
    assert_eq!(store.head(cell()), head);
    eprintln!("a valid store object with invalid ledger encoding cannot mint an allowance");
}

struct ObservedRunner {
    calls: AtomicU64,
    overreport: bool,
}

impl ObservedRunner {
    fn new(overreport: bool) -> Self {
        Self {
            calls: AtomicU64::new(0),
            overreport,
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
        assert!(!work.has_grant(), "admission grant reached the pure runner");
        WorldSliceOutcome::Finished {
            events: event_limit + u64::from(self.overreport),
            output_root: Digest::hash(b"runner-output"),
        }
    }
}

#[test]
fn altered_and_settled_grants_are_rejected_before_any_runner_call() {
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cell());
    let run = Digest::hash(b"grant-validation");
    let (grant, _) = ledger.reserve_slice(&mut store, request(run, 2)).unwrap();
    let mut dispatcher = SliceDispatcher::new(limits(), cell(), 64);
    let runner = ObservedRunner::new(false);
    let mut observations = 0;
    let head = store.head(cell());
    for forged in [
        WorldSliceGrant {
            run: Digest::hash(b"unreserved-run"),
            ..grant
        },
        WorldSliceGrant {
            generation: grant.generation + 1,
            ..grant
        },
        WorldSliceGrant {
            reserved_events: 100,
            ..grant
        },
        WorldSliceGrant {
            resume: Some(SnapshotRef::from_digest(Digest::hash(
                b"foreign-checkpoint",
            ))),
            ..grant
        },
    ] {
        assert!(
            dispatcher
                .dispatch_slice(
                    &mut store,
                    &runner,
                    work(forged),
                    config(),
                    || DeadlineDuration::ZERO,
                    |_| observations += 1,
                )
                .is_err()
        );
    }
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    assert_eq!(observations, 0, "invalid grants charged working memory");
    assert_eq!(store.head(cell()), head);

    ledger
        .settle_slice(
            &mut store,
            &grant,
            &WorldSliceOutcome::Yielded {
                events: 2,
                resume: SnapshotRef::from_digest(Digest::hash(b"verified-checkpoint")),
            },
            false,
        )
        .unwrap();
    assert!(matches!(
        dispatcher.dispatch_slice(
            &mut store,
            &runner,
            work(grant),
            config(),
            || DeadlineDuration::ZERO,
            |_| {},
        ),
        Err(SliceJobError::StaleGeneration { .. })
    ));
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    assert_eq!(dispatcher.byte_accounts().snapshot().working_bytes, 0);
    eprintln!("foreign, altered and already-settled grants never reached world compute");
}

#[test]
fn drained_dispatch_validates_the_durable_grant_before_spawning() {
    let runtime = asupersync::runtime::RuntimeBuilder::current_thread()
        .blocking_threads(1, 1)
        .build()
        .unwrap();
    let cx = runtime
        .handle()
        .request_cx_with_budget(asupersync::Budget::INFINITE);
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cell());
    let (grant, _) = ledger
        .reserve_slice(&mut store, request(Digest::hash(b"drained-grant"), 2))
        .unwrap();
    let forged = WorldSliceGrant {
        reserved_events: 4,
        ..grant
    };
    let runner = Arc::new(ObservedRunner::new(false));
    let mut dispatcher = SliceDispatcher::new(limits(), cell(), 64);
    let result = runtime.block_on(dispatcher.dispatch_slice_drained(
        &cx,
        &mut store,
        Arc::clone(&runner),
        work(forged),
        config(),
    ));
    assert_eq!(
        result.unwrap_err(),
        SliceJobError::ReservationMismatch {
            expected: 2,
            supplied: 4
        }
    );
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    assert_eq!(dispatcher.byte_accounts().snapshot().working_bytes, 0);
    ledger.validate_grant(&store, &grant).unwrap();
    eprintln!("real drained dispatch refused an altered grant before allocating or spawning");
}

#[test]
fn every_overreported_outcome_is_fenced_and_charged_as_indeterminate() {
    let snapshot = SnapshotRef::from_digest(Digest::hash(b"untrusted-checkpoint"));
    let outcomes = [
        WorldSliceOutcome::Yielded {
            events: 3,
            resume: snapshot,
        },
        WorldSliceOutcome::Stopped {
            events: 3,
            resume: snapshot,
        },
        WorldSliceOutcome::Finished {
            events: 3,
            output_root: Digest::hash(b"untrusted-output"),
        },
        WorldSliceOutcome::failed(RefusalCode::RC_610, Some(3)).unwrap(),
    ];
    for outcome in outcomes {
        let mut store = MemoryStore::new();
        let mut ledger = SliceLedger::new(cell());
        let run = Digest::hash(b"overreported-ledger-result");
        let (grant, _) = ledger.reserve_slice(&mut store, request(run, 2)).unwrap();
        assert_eq!(
            ledger
                .settle_slice(&mut store, &grant, &outcome, false)
                .unwrap_err(),
            SliceJobError::EventLimitExceeded {
                limit: 2,
                reported: 3
            },
        );
        let row = ledger.try_load_run(&store, run).unwrap().unwrap();
        assert_eq!(row.consumed_total, 2);
        assert_eq!(row.remaining_events, 3);
        assert!(matches!(
            row.status,
            SliceRunStatus::Failed {
                consumed_events: 2,
                indeterminate: true,
                retained_checkpoint: None,
                ..
            }
        ));
        assert!(matches!(
            ledger.validate_grant(&store, &grant),
            Err(SliceJobError::StaleGeneration { .. })
        ));
        eprintln!("overreported {outcome:?} was fenced without publishing its output/checkpoint");
    }
}

#[test]
fn all_dispatch_paths_enforce_the_actual_quantum_inside_a_larger_grant() {
    let runtime = asupersync::runtime::RuntimeBuilder::current_thread()
        .blocking_threads(1, 1)
        .build()
        .unwrap();
    let cx = runtime
        .handle()
        .request_cx_with_budget(asupersync::Budget::INFINITE);
    for path in ["synchronous", "drained", "group"] {
        let mut store = MemoryStore::new();
        let mut ledger = SliceLedger::new(cell());
        let run = Digest::hash(path.as_bytes());
        let mut dispatcher = SliceDispatcher::new(limits(), cell(), 64);
        let runner = Arc::new(ObservedRunner::new(true));
        let result = if path == "group" {
            dispatcher.run_slice_group(
                &mut store,
                runner.as_ref(),
                SliceGroupRequest {
                    run,
                    address: WorldAddr::new(WorldId::new(1)),
                    input_root: Digest::hash(b"world-input"),
                    initial_resume: None,
                    slice_quantum: 2,
                    group_slices: 2,
                    now_monotonic_ms: 0,
                    run_expiry_ms: 1_000,
                    working_bytes: 32,
                    result_bytes: 16,
                },
                || DeadlineDuration::ZERO,
            )
        } else {
            let (grant, _) = ledger.reserve_slice(&mut store, request(run, 4)).unwrap();
            if path == "drained" {
                runtime.block_on(dispatcher.dispatch_slice_drained(
                    &cx,
                    &mut store,
                    Arc::clone(&runner),
                    work(grant),
                    config(),
                ))
            } else {
                dispatcher.dispatch_slice(
                    &mut store,
                    runner.as_ref(),
                    work(grant),
                    config(),
                    || DeadlineDuration::ZERO,
                    |_| {},
                )
            }
        };
        assert_eq!(
            result.unwrap_err(),
            SliceJobError::EventLimitExceeded {
                limit: 2,
                reported: 3
            },
            "{path}"
        );
        assert_eq!(
            runner.calls.load(Ordering::SeqCst),
            1,
            "{path} dispatched after an invalid result"
        );
        let row = ledger.try_load_run(&store, run).unwrap().unwrap();
        assert_eq!(row.consumed_total, 4, "{path}");
        assert_eq!(row.remaining_events, 1, "{path}");
        assert!(matches!(
            row.status,
            SliceRunStatus::Failed {
                indeterminate: true,
                ..
            }
        ));
        assert_eq!(dispatcher.byte_accounts().snapshot().working_bytes, 0);
        assert_eq!(
            dispatcher.byte_accounts().snapshot().retained_result_bytes,
            0
        );
        let (next, _) = ledger.reserve_slice(&mut store, request(run, 5)).unwrap();
        assert_eq!(
            next.reserved_events, 1,
            "{path} reset the logical run allowance"
        );
        eprintln!(
            "{path}: rejected 3 attempts under quantum2, charged full4-event grant, only1 remains"
        );
    }
}

#[test]
fn consuming_retained_results_releases_exactly_the_owned_bytes() {
    let mut accounts = ByteAccounts::new(8, 4);
    let mut observations = Vec::new();
    accounts
        .reserve_working(8, &mut |s| observations.push(s))
        .unwrap();
    accounts
        .transfer_to_retained(8, 4, &mut |s| observations.push(s))
        .unwrap();
    let before = accounts.snapshot();
    let count = observations.len();
    assert_eq!(
        accounts.release_retained(5, &mut |s| observations.push(s)),
        Err(SliceJobError::ByteAccountUnderflow {
            requested: 5,
            retained: 4
        })
    );
    assert_eq!(accounts.snapshot(), before);
    assert_eq!(observations.len(), count);
    accounts
        .release_retained(4, &mut |s| observations.push(s))
        .unwrap();
    assert_eq!(accounts.snapshot().retained_result_bytes, 0);
    accounts.reserve_working(8, &mut |_| {}).unwrap();
    accounts.transfer_to_retained(8, 4, &mut |_| {}).unwrap();
    assert_eq!(accounts.snapshot().retained_result_bytes, 4);
    eprintln!(
        "result consumption releases its actual retained charge; over-release leaves it intact"
    );
}
