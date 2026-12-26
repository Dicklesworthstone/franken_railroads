//! Bounded, ordered execution of finite world ensembles (BD-0080).
//!
//! The runtime owns the driver independently of client observers. World state
//! is allocated only after admission, each world runs serial slices on one
//! drained worker, and only a complete ordered ensemble publishes a result root.
//! Non-cooperative tools require explicit offline admission. Timing observations
//! never enter the world trace or qualify interactive drain latency.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    future::poll_fn,
    num::NonZeroUsize,
    sync::{
        Arc, Mutex, MutexGuard, Weak,
        atomic::{AtomicBool, Ordering},
    },
    task::{Poll, Waker},
};

use asupersync::{
    Cx, Outcome,
    combinator::map_reduce::{MapReduceExecutionError, MapReduceLimits},
    cx::ChildRegionSpec,
    runtime::TaskHandle,
};
use frr_core::{
    Digest,
    ids::{CellCommitRef, CellId, IdemKey, PrincipalId, SnapshotRef},
    key::CompartmentId,
    refusal::RefusalCode,
};
use frr_store::{
    BlobStore, CanonicalBatch, CellRead, CellWrite, IdemRowStore, InlineObject, Lease,
};

use crate::{
    admission::{
        AdmissionConfig, AdmissionDenied, AdmissionMetrics, AdmissionRequest, AdmittedTicket,
        Admitter, DenialReason, RequestClass, ReservationDisposition,
    },
    clock::MonotonicDeadlineClock,
    job::{
        AuditRef, ByteAccountSnapshot, ByteAccounts, JobReceipt, ReserveRequest, SliceJobError,
        SliceLedger, SliceRunStatus, SweepLimits, WorldAddr, WorldRunner, WorldSliceGrant,
        WorldSliceOutcome, WorldWork,
    },
    region::{
        DaemonRegion, RegionCeiling, RegionKind, SweepRegion, SweepRegionCaps, VerificationPoint,
        open_child_region_checked, verify_child_mask_at_boundary,
    },
};

/// The cooperative runner must poll stop at least at each slice boundary.
pub const MAX_SLICE_EVENTS: u64 = 4_096;
/// Bound live observers per job, independently of bounded world enrollment.
pub const MAX_SWEEP_OBSERVERS: usize = 64;
/// IDs consumed by the later native schedule battery. They name tests, not
/// evidence that the native performance qualification has passed.
pub const SLICE_CASES: [&str; 6] = [
    "two_plus_two_plus_one",
    "two_plus_two_plus_one_with_reconnect",
    "crash_after_second_grant_replay",
    "expiry_recovery",
    "result_buffer_after_retirement",
    "caller_checkpoint_cannot_spend",
];

pub trait SweepStore: CellRead + BlobStore + IdemRowStore + Lease + Send + 'static {}
impl<T> SweepStore for T where T: CellRead + BlobStore + IdemRowStore + Lease + Send + 'static {}

/// Keep these authority cells distinct: slice history contains only slice
/// records; diagnostic roots cannot be mistaken for successful ensemble roots.
#[derive(Debug, Clone, Copy)]
pub struct SweepCells {
    pub admission: CellId,
    pub slices: CellId,
    pub diagnostics: CellId,
    pub results: CellId,
}

impl SweepCells {
    pub(crate) fn ids(self) -> [CellId; 4] {
        [self.admission, self.slices, self.diagnostics, self.results]
    }
}

/// Immutable descriptor, never an allocated mutable world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweepWorld {
    pub address: WorldAddr,
    pub input_root: Digest,
    pub working_bytes: u64,
    /// Conservative retained output projection, including its result row.
    pub result_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct SweepPlan {
    pub request: AdmissionRequest,
    pub compartment: CompartmentId,
    pub limits: SweepLimits,
    pub slice_quantum: u64,
    pub worlds: Vec<SweepWorld>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldResult {
    pub address: WorldAddr,
    pub input_root: Digest,
    pub output_root: Digest,
    pub attempts: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SweepPhase {
    Queued,
    Running,
    Draining,
    Complete,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SweepMode {
    #[default]
    Drained,
    /// Maximum concurrent worlds, including the blocking thread doing the join.
    ScopedCpu(NonZeroUsize),
    /// A non-cooperative callback must return before retirement. No drain SLA.
    Offline,
}

/// Shell observations only. A slice includes entry and return in its poll gaps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SweepMeasurements {
    pub mode: SweepMode,
    pub longest_poll_gap_ns: u128,
    pub slices_without_poll: u64,
    pub peak_active: usize,
    pub peak_retained_maps: usize,
    pub teams: usize,
    pub team_time_ns: u128,
    /// After the last worker joins, through publication and durable settlement.
    pub finalizer_ns: u128,
    pub largest_team: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweepProgress {
    pub measurements: SweepMeasurements,
    pub phase: SweepPhase,
    pub enrolled: usize,
    pub admitted: usize,
    pub active: usize,
    pub finished: usize,
    pub receipt: Option<JobReceipt>,
    /// From the cancellation request to the admission stop.
    pub stop_scheduling_ms: Option<u64>,
    /// From the cancellation request until all owned workers retire.
    pub drain_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SweepError {
    Invalid(&'static str),
    BindingMismatch,
    UnknownJob,
    WrongScope,
    AlreadyTaken,
    Admission(AdmissionDenied),
    Job(SliceJobError),
    Store(String),
    Runtime(String),
    Cancelled,
    EventCap(WorldAddr),
    Expired(WorldAddr),
    NoProgress(WorldAddr),
    /// A new process cannot prove the old monotonic expiry. Its durable
    /// checkpoint remains available, but this admission may not mint events.
    RecoveryRequired {
        world: WorldAddr,
        checkpoint: Option<SnapshotRef>,
    },
    WorldFailed {
        world: WorldAddr,
        code: u16,
    },
}
impl fmt::Display for SweepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "sweep: {self:?}")
    }
}
impl std::error::Error for SweepError {}
impl From<SliceJobError> for SweepError {
    fn from(value: SliceJobError) -> Self {
        Self::Job(value)
    }
}

fn locked<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().expect("sweep coordinator mutex poisoned")
}
fn wake(waiters: Vec<Waker>) {
    for waiter in waiters {
        waiter.wake();
    }
}
fn register(waiters: &mut Vec<Waker>, waker: &Waker) {
    if !waiters.iter().any(|old| old.will_wake(waker)) {
        waiters.push(waker.clone());
    }
}
type ObserverWaiter = Mutex<Option<Waker>>;
fn wake_observers(waiters: Vec<Weak<ObserverWaiter>>) {
    for waiter in waiters {
        if let Some(waiter) = waiter.upgrade() {
            let waker = locked(&waiter).take();
            if let Some(waker) = waker {
                waker.wake();
            }
        }
    }
}
fn scoped_key(tag: &[u8], id: Digest, suffix: &[u8]) -> IdemKey {
    let mut bytes = tag.to_vec();
    bytes.extend(id.to_bytes());
    bytes.extend(suffix);
    IdemKey::from_digest(Digest::hash(&bytes))
}

impl SweepPlan {
    fn id(&self) -> Digest {
        let mut bytes = b"frr.runtime.sweep/id/v1\0".to_vec();
        bytes.extend(self.request.principal.to_bytes());
        bytes.extend(self.compartment.to_bytes());
        bytes.extend(self.request.idem_key.to_bytes());
        Digest::hash(&bytes)
    }
    fn binding(&self) -> Digest {
        let mut bytes = b"frr.runtime.sweep/plan/v1\0".to_vec();
        bytes.extend(self.request.binding_digest().to_bytes());
        bytes.extend(self.compartment.to_bytes());
        for value in [
            self.limits.active_worlds.get() as u64,
            self.limits.queued_worlds as u64,
            self.limits.retained_results as u64,
            self.limits.working_bytes,
            self.limits.events_per_world,
            self.limits.wall_limit_ms,
            self.slice_quantum,
            self.worlds.len() as u64,
        ] {
            bytes.extend(value.to_be_bytes());
        }
        for world in &self.worlds {
            bytes.extend(world.address.world_id().to_bytes());
            bytes.extend(world.input_root.to_bytes());
            bytes.extend(world.working_bytes.to_be_bytes());
            bytes.extend(world.result_bytes.to_be_bytes());
        }
        Digest::hash(&bytes)
    }
    fn run(&self, world: &SweepWorld) -> Digest {
        let mut bytes = b"frr.runtime.sweep/world/v1\0".to_vec();
        bytes.extend(self.id().to_bytes());
        bytes.extend(world.address.world_id().to_bytes());
        bytes.extend(world.input_root.to_bytes());
        Digest::hash(&bytes)
    }
    fn validate(&mut self) -> Result<u64, SweepError> {
        if self.request.class != RequestClass::Batch {
            return Err(SweepError::Invalid("sweep request must be Batch"));
        }
        if self.worlds.is_empty()
            || self.slice_quantum == 0
            || self.slice_quantum > MAX_SLICE_EVENTS
            || self.limits.events_per_world == 0
            || self.limits.wall_limit_ms == 0
        {
            return Err(SweepError::Invalid(
                "nonempty sweep and positive bounded slice/event/wall limits required",
            ));
        }
        let enrolled_cap = self
            .limits
            .active_worlds
            .get()
            .checked_add(self.limits.queued_worlds)
            .ok_or(SweepError::Invalid("enrollment capacity overflow"))?;
        if self.worlds.len() > enrolled_cap || self.worlds.len() > self.limits.retained_results {
            return Err(SweepError::Invalid(
                "finite enrollment exceeds active/queued or retained-result bounds",
            ));
        }
        self.worlds.sort_unstable_by_key(|world| world.address);
        let mut previous = None;
        let mut results = 0u64;
        for world in &self.worlds {
            if previous == Some(world.address) {
                return Err(SweepError::Invalid("duplicate world address"));
            }
            previous = Some(world.address);
            if world.working_bytes == 0
                || world.working_bytes > self.limits.working_bytes
                || world.result_bytes < std::mem::size_of::<WorldResult>() as u64
            {
                return Err(SweepError::Invalid(
                    "world byte projections exceed bounds or omit the result row",
                ));
            }
            results = results
                .checked_add(world.result_bytes)
                .ok_or(SweepError::Invalid("result byte projection overflow"))?;
        }
        Ok(results)
    }
}

struct JobEntry<S: SweepStore> {
    weak: Weak<Shared<S>>,
    enrolled: usize,
    binding: Digest,
    principal: PrincipalId,
    compartment: CompartmentId,
}
struct PendingRetirement {
    job: Digest,
    ticket: AdmittedTicket,
    disposition: ReservationDisposition,
}

struct TeamMember {
    world: SweepWorld,
    grant: Mutex<Option<WorldSliceGrant>>,
    result: Mutex<Option<Result<WorldResult, SweepError>>>,
}
struct PoolState<S: SweepStore> {
    store: S,
    admitter: Admitter,
    ledger: SliceLedger,
    bytes: ByteAccounts,
    reserved_results: usize,
    reserved_result_bytes: u64,
    result_limit: usize,
    result_byte_limit: u64,
    enrolled_limit: usize,
    jobs: BTreeMap<Digest, JobEntry<S>>,
    live_workers: usize,
    failed_retirements: Vec<PendingRetirement>,
    abandoned: Vec<Arc<Shared<S>>>,
    waiters: Vec<Waker>,
}
impl<S: SweepStore> PoolState<S> {
    fn admit(
        &mut self,
        req: &AdmissionRequest,
        now: u64,
    ) -> Result<AdmittedTicket, AdmissionDenied> {
        self.admitter.admit(req, now, &mut self.store)
    }
}
struct Pool<S: SweepStore> {
    state: Mutex<PoolState<S>>,
    clock: MonotonicDeadlineClock,
    cells: SweepCells,
}

pub struct SweepPool<S: SweepStore> {
    inner: Arc<Pool<S>>,
}
impl<S: SweepStore> Clone for SweepPool<S> {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

struct JobState<S: SweepStore> {
    progress: SweepProgress,
    finalizer: Option<AdmittedTicket>,
    working_bytes: u64,
    retained_bytes: u64,
    checkpoints: BTreeMap<WorldAddr, SnapshotRef>,
    cancellation_at: Option<u64>,
    audit_seq: u64,
    failure: Option<SweepError>,
    result: Option<Result<SweepReport<S>, SweepError>>,
    taken: bool,
    waiters: Vec<Weak<ObserverWaiter>>,
    allocation_released: bool,
}
struct Shared<S: SweepStore> {
    mode: SweepMode,
    plan: SweepPlan,
    binding: Digest,
    expiry_ms: u64,
    projected_results: u64,
    cancel: AtomicBool,
    explicit_cancel: AtomicBool,
    owner_dropped: AtomicBool,
    state: Mutex<JobState<S>>,
    driver: Mutex<Option<TaskHandle<()>>>,
}

/// Connection-scoped observer. Dropping it or its wait future does not cancel
/// the runtime-owned driver. Explicit cancel requests stop new reservations.
pub struct SweepHandle<S: SweepStore> {
    pool: Arc<Pool<S>>,
    shared: Arc<Shared<S>>,
}
impl<S: SweepStore> Clone for SweepHandle<S> {
    fn clone(&self) -> Self {
        Self {
            pool: Arc::clone(&self.pool),
            shared: Arc::clone(&self.shared),
        }
    }
}

/// A complete manifest or a drained non-success disposition. Successful result
/// buffers remain charged while this report is held; dropping it consumes them.
/// The byte bounds are caller-declared projections, not an allocator sandbox.
/// Copies made by a caller and arbitrary allocations inside its runner remain
/// that caller's responsibility.
pub struct SweepReport<S: SweepStore> {
    pub receipt: JobReceipt,
    worlds: Vec<WorldResult>,
    checkpoints: BTreeMap<WorldAddr, SnapshotRef>,
    pub audit: Option<AuditRef>,
    pub progress: SweepProgress,
    pool: Arc<Pool<S>>,
    retained_bytes: u64,
    reserved_bytes: u64,
    reserved_count: usize,
}
impl<S: SweepStore> fmt::Debug for SweepReport<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SweepReport")
            .field("receipt", &self.receipt)
            .field("worlds", &self.worlds)
            .field("checkpoints", &self.checkpoints)
            .field("audit", &self.audit)
            .field("progress", &self.progress)
            .finish()
    }
}
impl<S: SweepStore> SweepReport<S> {
    pub fn worlds(&self) -> &[WorldResult] {
        &self.worlds
    }
    pub fn checkpoints(&self) -> &BTreeMap<WorldAddr, SnapshotRef> {
        &self.checkpoints
    }
}
impl<S: SweepStore> Drop for SweepReport<S> {
    fn drop(&mut self) {
        // Destroy the charged buffers before making their credit reusable.
        drop(std::mem::take(&mut self.worlds));
        drop(std::mem::take(&mut self.checkpoints));
        let waiters = {
            let mut state = locked(&self.pool.state);
            if self.retained_bytes != 0 {
                state
                    .bytes
                    .release_retained(self.retained_bytes, &mut |_| {})
                    .expect("owned retained charge");
            }
            state.reserved_results -= self.reserved_count;
            state.reserved_result_bytes -= self.reserved_bytes;
            std::mem::take(&mut state.waiters)
        };
        wake(waiters);
    }
}

impl<S: SweepStore> SweepPool<S> {
    pub fn new(
        store: S,
        config: AdmissionConfig,
        cells: SweepCells,
        retained_bytes: u64,
    ) -> Result<Self, SweepError> {
        if BTreeSet::from(cells.ids()).len() != 4 {
            return Err(SweepError::Invalid(
                "sweep authority cells must be distinct",
            ));
        }
        let enrolled_limit = config
            .sweep_worker_pool_cap
            .checked_add(config.batch.max_queue)
            .ok_or(SweepError::Invalid("pool enrollment capacity overflow"))?;
        let result_limit = config.batch.max_retained_results;
        let working = config.batch.max_input_bytes;
        let admitter = Admitter::new(config, cells.admission).map_err(|e| {
            SweepError::Invalid(match e {
                crate::admission::AdmissionConfigError::ZeroRateWindow => {
                    "zero admission rate window"
                }
                _ => "invalid admission configuration",
            })
        })?;
        Ok(Self {
            inner: Arc::new(Pool {
                state: Mutex::new(PoolState {
                    store,
                    admitter,
                    ledger: SliceLedger::new(cells.slices),
                    bytes: ByteAccounts::new(working, retained_bytes),
                    reserved_results: 0,
                    reserved_result_bytes: 0,
                    result_limit,
                    result_byte_limit: retained_bytes,
                    enrolled_limit,
                    jobs: BTreeMap::new(),
                    live_workers: 0,
                    failed_retirements: Vec::new(),
                    abandoned: Vec::new(),
                    waiters: Vec::new(),
                }),
                clock: MonotonicDeadlineClock::system(),
                cells,
            }),
        })
    }

    pub fn byte_accounts(&self) -> ByteAccountSnapshot {
        locked(&self.inner.state).bytes.snapshot()
    }
    pub fn admission_metrics(&self) -> AdmissionMetrics {
        locked(&self.inner.state).admitter.metrics()
    }

    /// Retry exact retirement dispositions after a transient store fault.
    /// Retired workers keep their admission tickets here until persistence
    /// succeeds; they never masquerade as live work that will wake a waiter.
    pub fn recover_retirements(&self) -> Result<usize, SweepError> {
        let (completed, mut error, waiters, abandoned) = {
            let mut state = locked(&self.inner.state);
            let pending = std::mem::take(&mut state.failed_retirements);
            let mut completed = 0;
            let mut error = None;
            for pending in pending {
                match settle_admission(&mut state, pending.job, pending.ticket, pending.disposition)
                {
                    Ok(()) => completed += 1,
                    Err(fault) => {
                        error.get_or_insert(fault);
                    }
                }
            }
            (
                completed,
                error,
                std::mem::take(&mut state.waiters),
                std::mem::take(&mut state.abandoned),
            )
        };
        wake(waiters);
        for shared in abandoned {
            if let Err(fault) = self.inner.finish_abandoned(&shared)
                && error.is_none()
            {
                error = Some(fault);
            }
        }
        error.map_or(Ok(completed), Err)
    }

    /// Inspect durable state without lending a writer or holding a lock across
    /// async work. Useful for an owner exposing pinned results and diagnostics.
    pub fn inspect<T>(&self, inspect: impl FnOnce(&S) -> T) -> T {
        inspect(&locked(&self.inner.state).store)
    }

    pub fn connect(
        &self,
        id: Digest,
        principal: PrincipalId,
        compartment: CompartmentId,
    ) -> Result<SweepHandle<S>, SweepError> {
        let state = locked(&self.inner.state);
        let entry = state.jobs.get(&id).ok_or(SweepError::UnknownJob)?;
        if entry.principal != principal || entry.compartment != compartment {
            return Err(SweepError::WrongScope);
        }
        let shared = entry.weak.upgrade().ok_or(SweepError::UnknownJob)?;
        Ok(SweepHandle {
            pool: Arc::clone(&self.inner),
            shared,
        })
    }

    /// Start under daemon ownership. One finalizer reservation is taken before
    /// world fanout, independently of the batch worker pool.
    pub fn start<R>(
        &self,
        daemon: &DaemonRegion,
        plan: SweepPlan,
        runner: Arc<R>,
    ) -> Result<SweepHandle<S>, SweepError>
    where
        R: WorldRunner + Send + Sync + 'static,
    {
        self.start_in(daemon, plan, runner, SweepMode::Drained)
    }

    pub fn start_in<R>(
        &self,
        daemon: &DaemonRegion,
        mut plan: SweepPlan,
        runner: Arc<R>,
        mode: SweepMode,
    ) -> Result<SweepHandle<S>, SweepError>
    where
        R: WorldRunner + Send + Sync + 'static,
    {
        if runner.requires_offline() && mode != SweepMode::Offline {
            return Err(SweepError::Invalid(
                "non-cooperative runner requires offline admission",
            ));
        }
        if let SweepMode::ScopedCpu(cores) = mode
            && (cores > plan.limits.active_worlds
                || cores.get()
                    > locked(&self.inner.state)
                        .admitter
                        .config()
                        .sweep_worker_pool_cap)
        {
            return Err(SweepError::Invalid(
                "team exceeds scheduled core allocation",
            ));
        }
        let projected_results = plan.validate()?;
        let id = plan.id();
        let binding = plan.binding();
        let now = self.inner.now();
        let expiry_ms = now
            .checked_add(plan.limits.wall_limit_ms)
            .ok_or(SweepError::Invalid("run expiry overflow"))?;
        let shared =
            {
                let mut state = locked(&self.inner.state);
                state.jobs.retain(|_, job| job.weak.strong_count() != 0);
                if let Some(entry) = state.jobs.get(&id) {
                    if entry.binding != binding {
                        return Err(SweepError::BindingMismatch);
                    }
                    if let Some(existing) = entry.weak.upgrade() {
                        if existing.mode != mode {
                            return Err(SweepError::BindingMismatch);
                        }
                        return Ok(SweepHandle {
                            pool: Arc::clone(&self.inner),
                            shared: existing,
                        });
                    }
                }
                // A fresh coordinator cannot reuse an earlier process's expiry
                // domain or its admission/audit idempotency keys. Refuse before
                // claiming a finalizer; same-process reconnect returned above.
                let history = state.ledger.try_load_all(&state.store)?;
                for world in &plan.worlds {
                    if let Some(record) = history.get(&plan.run(world)) {
                        return Err(SweepError::RecoveryRequired {
                            world: world.address,
                            checkpoint: retained_checkpoint(&record.status),
                        });
                    }
                }
                let count = plan.worlds.len();
                // Consuming a result does not destroy retained observer handles.
                // Their plans/status remain inside this independent metadata bound.
                let metadata: usize = state.jobs.values().map(|entry| entry.enrolled).sum();
                if metadata
                    .checked_add(count)
                    .is_none_or(|n| n > state.enrolled_limit)
                {
                    return Err(SweepError::Invalid(
                        "live sweep observer metadata capacity unavailable",
                    ));
                }
                if state
                    .reserved_results
                    .checked_add(count)
                    .is_none_or(|n| n > state.result_limit || n > state.enrolled_limit)
                    || state
                        .reserved_result_bytes
                        .checked_add(projected_results)
                        .is_none_or(|n| n > state.result_byte_limit)
                {
                    return Err(SweepError::Invalid(
                        "shared retained-result or enrollment capacity unavailable",
                    ));
                }
                if plan.worlds.iter().any(|world| {
                    world.working_bytes > state.admitter.config().batch.max_input_bytes
                }) {
                    return Err(SweepError::Invalid(
                        "world exceeds the shared working-byte cap",
                    ));
                }
                let mut request = plan.request.clone();
                request.class = RequestClass::Finalizer;
                request.idem_key = scoped_key(b"frr.runtime.sweep/finalizer/v1\0", id, &[]);
                request.read_set = binding;
                request.input_bytes = 0;
                request.projected_output_bytes = projected_results;
                request.active_worlds = 0;
                request.retained_results = 0;
                if state
                    .admitter
                    .ledger()
                    .has_recorded_request(&state.store, &request.idem_key)
                {
                    return Err(SweepError::RecoveryRequired {
                        world: plan.worlds[0].address,
                        checkpoint: None,
                    });
                }
                let finalizer = state.admit(&request, now).map_err(SweepError::Admission)?;
                state.reserved_results += count;
                state.reserved_result_bytes += projected_results;
                let shared = Arc::new(Shared {
                    mode,
                    plan,
                    binding,
                    expiry_ms,
                    projected_results,
                    cancel: AtomicBool::new(false),
                    explicit_cancel: AtomicBool::new(false),
                    owner_dropped: AtomicBool::new(false),
                    state: Mutex::new(JobState {
                        progress: SweepProgress {
                            measurements: SweepMeasurements {
                                mode,
                                ..Default::default()
                            },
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
        let pool = Arc::clone(&self.inner);
        let owned = Arc::clone(&shared);
        // Construct before spawn: deferred rejection can drop the factory or
        // an unpolled future without ever entering the async body.
        let owner = DriverOwner {
            pool: Arc::clone(&pool),
            shared: Arc::clone(&owned),
            armed: true,
        };
        let scope = daemon.cx().scope();
        match daemon.cx().spawn_in(&scope, move |cx| async move {
            // Capture the whole Drop guard, not only its Copy armed flag.
            // Ownership must survive both the factory and the unpolled future.
            let mut owner = owner;
            let result = pool.drive(&cx, Arc::clone(&owned), runner).await;
            if result.is_err() {
                pool.release_unpublished(&owned);
            }
            let waiters = {
                let mut job = locked(&owned.state);
                if result.is_err() {
                    job.progress.phase = SweepPhase::Failed;
                }
                job.result = Some(result);
                std::mem::take(&mut job.waiters)
            };
            wake_observers(waiters);
            owner.armed = false;
        }) {
            Ok(driver) => *locked(&shared.driver) = Some(driver),
            Err(error) => {
                self.inner.release_unpublished(&shared);
                return Err(SweepError::Runtime(format!("driver admission: {error:?}")));
            }
        }
        Ok(SweepHandle {
            pool: Arc::clone(&self.inner),
            shared,
        })
    }
}

impl<S: SweepStore> SweepHandle<S> {
    pub fn id(&self) -> Digest {
        self.shared.plan.id()
    }
    pub fn progress(&self) -> SweepProgress {
        locked(&self.shared.state).progress.clone()
    }

    /// A separate protected request for the active world count. Use the
    /// connected owner's scope, then settle the exact big-endian reply.
    pub fn query_active(&self, key: IdemKey) -> Result<u64, SweepError> {
        let id = self.id();
        let request = AdmissionRequest {
            idem_key: scoped_key(b"frr.runtime.sweep/active/v1\0", id, &key.to_bytes()),
            class: RequestClass::Interactive,
            read_set: self.shared.binding,
            input_bytes: 0,
            projected_output_bytes: 8,
            active_worlds: 0,
            retained_results: 0,
            ..self.shared.plan.request.clone()
        };
        let mut state = locked(&self.pool.state);
        let ticket = state
            .admit(&request, self.pool.now())
            .map_err(SweepError::Admission)?;
        let count = locked(&self.shared.state).progress.active as u64;
        let artifact = Digest::hash(&count.to_be_bytes());
        let disposition = ReservationDisposition::Committed { artifact };
        settle_admission(&mut state, id, ticket, disposition)?;
        Ok(count)
    }

    pub fn cancel(&self) -> Result<bool, SweepError> {
        let requested_at = self.pool.now();
        let mut state = locked(&self.pool.state);
        let mut job = locked(&self.shared.state);
        if matches!(
            job.progress.phase,
            SweepPhase::Complete | SweepPhase::Cancelled | SweepPhase::Failed
        ) {
            return Ok(false);
        }
        self.shared.cancel.store(true, Ordering::SeqCst);
        let first = !self.shared.explicit_cancel.swap(true, Ordering::SeqCst);
        if first {
            #[cfg(feature = "mut-rt1-premature-permit-release")]
            if job.progress.active > 0 {
                state.admitter.release_before_drain();
            }
            let stopped_at = self.pool.now();
            job.cancellation_at = Some(requested_at);
            job.progress.stop_scheduling_ms = Some(stopped_at.saturating_sub(requested_at));
        }
        job.progress.phase = SweepPhase::Draining;
        let published = if first || job.progress.receipt.is_none() {
            self.pool
                .audit(&mut state, &self.shared, &mut job, b"draining")
                .map(|audit| {
                    job.progress.receipt = Some(JobReceipt::Draining { audit });
                })
        } else {
            Ok(())
        };
        let waiters = std::mem::take(&mut state.waiters);
        drop(job);
        drop(state);
        // Even a diagnostic write failure cannot strand cancelled queue owners.
        wake(waiters);
        published.map(|()| true)
    }

    /// Wait for the terminal receipt and take its accounted result once.
    /// Dropping this future affects only this observer.
    pub async fn wait(&self) -> Result<SweepReport<S>, SweepError> {
        // The future owns its waker. A dropped observer leaves only a weak
        // token, pruned by the next registration or terminal notification.
        let waiter = Arc::new(Mutex::new(None));
        poll_fn(|cx| {
            {
                let mut job = locked(&self.shared.state);
                if let Some(result) = job.result.take() {
                    job.taken = true;
                    return Poll::Ready(result);
                }
                if job.taken {
                    return Poll::Ready(Err(SweepError::AlreadyTaken));
                }
                *locked(&waiter) = Some(cx.waker().clone());
                job.waiters.retain(|old| old.strong_count() != 0);
                let token = Arc::downgrade(&waiter);
                if !job.waiters.iter().any(|old| Weak::ptr_eq(old, &token)) {
                    if job.waiters.len() >= MAX_SWEEP_OBSERVERS {
                        return Poll::Ready(Err(SweepError::Invalid(
                            "sweep observer capacity unavailable",
                        )));
                    }
                    job.waiters.push(token);
                }
            }
            let joined = {
                let mut driver = locked(&self.shared.driver);
                let joined = driver.as_mut().map(|driver| driver.poll_join(cx));
                if matches!(joined, Some(Poll::Ready(_))) {
                    driver.take();
                }
                joined
            };
            if let Some(Poll::Ready(Err(error))) = joined {
                self.shared.owner_dropped.store(true, Ordering::SeqCst);
                self.shared.cancel.store(true, Ordering::SeqCst);
                {
                    let mut job = locked(&self.shared.state);
                    remember_failure(
                        &mut job,
                        &SweepError::Runtime(format!("driver retired: {error:?}")),
                    );
                }
                // The join observes the driver, not its owned blocking work.
                // Last worker retirement (or explicit storage repair) wakes us.
                let _ = self.pool.finish_abandoned(&self.shared);
            }
            let mut job = locked(&self.shared.state);
            if let Some(result) = job.result.take() {
                job.taken = true;
                return Poll::Ready(result);
            }
            if job.taken {
                return Poll::Ready(Err(SweepError::AlreadyTaken));
            }
            Poll::Pending
        })
        .await
    }
}

impl<S: SweepStore> Pool<S> {
    fn now(&self) -> u64 {
        u64::try_from(self.clock.uptime().as_millis()).unwrap_or(u64::MAX)
    }

    fn audit(
        &self,
        state: &mut PoolState<S>,
        shared: &Shared<S>,
        job: &mut JobState<S>,
        reason: &[u8],
    ) -> Result<AuditRef, SweepError> {
        let mut bytes = b"frr.runtime.sweep/audit/v1\0".to_vec();
        bytes.extend(shared.binding.to_bytes());
        bytes.extend((reason.len() as u64).to_be_bytes());
        bytes.extend(reason);
        bytes.extend((job.checkpoints.len() as u64).to_be_bytes());
        for (world, checkpoint) in &job.checkpoints {
            bytes.extend(world.world_id().to_bytes());
            bytes.extend(checkpoint.to_bytes());
        }
        let key = scoped_key(
            b"frr.runtime.sweep/audit-key/v1\0",
            shared.plan.id(),
            &job.audit_seq.to_be_bytes(),
        );
        let (digest, _) = publish(&mut state.store, self.cells.diagnostics, key, bytes)?;
        job.audit_seq += 1;
        Ok(AuditRef::from_digest(digest))
    }

    /// Only used after the driver has returned or synchronous spawn failed.
    /// A live worker always keeps its admission and byte charge.
    fn release_unpublished(&self, shared: &Shared<S>) {
        let waiters = {
            let mut state = locked(&self.state);
            let mut job = locked(&shared.state);
            if job.progress.active != 0 || job.allocation_released {
                return;
            }
            if job.retained_bytes != 0 {
                state
                    .bytes
                    .release_retained(job.retained_bytes, &mut |_| {})
                    .expect("owned unpublished result bytes");
                job.retained_bytes = 0;
            }
            if let Some(ticket) = job.finalizer.take() {
                let _ = settle_admission(
                    &mut state,
                    shared.plan.id(),
                    ticket,
                    ReservationDisposition::Aborted {
                        reason: "sweep driver failed".into(),
                    },
                );
            }
            state.reserved_results -= shared.plan.worlds.len();
            state.reserved_result_bytes -= shared.projected_results;
            job.allocation_released = true;
            std::mem::take(&mut state.waiters)
        };
        wake(waiters);
    }

    /// A dropped driver cannot turn a still-live worker into a terminal
    /// receipt. Last retirement completes this path; storage failures retain
    /// the controller for explicit repair rather than inventing an audit.
    fn finish_abandoned(self: &Arc<Self>, shared: &Arc<Shared<S>>) -> Result<bool, SweepError> {
        let mut state = locked(&self.state);
        let mut job = locked(&shared.state);
        if job.allocation_released {
            return Ok(true);
        }
        job.progress.phase = SweepPhase::Draining;
        if job.progress.active != 0 {
            return Ok(false);
        }
        let retain_for_retry = |state: &mut PoolState<S>| {
            if !state.abandoned.iter().any(|old| Arc::ptr_eq(old, shared)) {
                state.abandoned.push(Arc::clone(shared));
            }
        };
        if state
            .failed_retirements
            .iter()
            .any(|pending| pending.job == shared.plan.id())
        {
            retain_for_retry(&mut state);
            return Ok(false);
        }
        let cause = job.failure.clone().unwrap_or_else(|| {
            SweepError::Runtime("driver retired before its terminal disposition".into())
        });
        let audit = match self.audit(&mut state, shared, &mut job, cause.to_string().as_bytes()) {
            Ok(audit) => audit,
            Err(error) => {
                retain_for_retry(&mut state);
                return Err(error);
            }
        };
        if let Some(ticket) = job.finalizer.take()
            && let Err(error) = settle_admission(
                &mut state,
                shared.plan.id(),
                ticket,
                ReservationDisposition::Aborted {
                    reason: cause.to_string(),
                },
            )
        {
            retain_for_retry(&mut state);
            return Err(error);
        }
        let receipt = JobReceipt::Failed { diagnostic: audit };
        let report = self.terminal(
            &mut state,
            shared,
            &mut job,
            receipt,
            Vec::new(),
            Some(audit),
        )?;
        job.result = Some(Ok(report));
        let waiters = std::mem::take(&mut job.waiters);
        drop(job);
        drop(state);
        wake_observers(waiters);
        Ok(true)
    }

    async fn acquire(
        &self,
        cx: &Cx,
        shared: &Shared<S>,
        world: &SweepWorld,
    ) -> Result<AdmittedTicket, SweepError> {
        poll_fn(|task| {
            let mut state = locked(&self.state);
            let mut job = locked(&shared.state);
            if shared.cancel.load(Ordering::SeqCst) || cx.is_cancel_requested() {
                return Poll::Ready(Err(SweepError::Cancelled));
            }
            if self.now() >= shared.expiry_ms {
                return Poll::Ready(Err(SweepError::Expired(world.address)));
            }
            if job.progress.active >= shared.plan.limits.active_worlds.get()
                || job
                    .working_bytes
                    .checked_add(world.working_bytes)
                    .is_none_or(|n| n > shared.plan.limits.working_bytes)
            {
                register(&mut state.waiters, task.waker());
                return Poll::Pending;
            }
            let mut request = shared.plan.request.clone();
            request.idem_key = scoped_key(
                b"frr.runtime.sweep/world-admission/v1\0",
                shared.plan.id(),
                &world.address.world_id().to_bytes(),
            );
            request.read_set = shared.binding;
            request.class = RequestClass::Batch;
            request.input_bytes = world.working_bytes;
            request.projected_output_bytes = world.result_bytes;
            request.active_worlds = 1;
            request.retained_results = 1;
            let ticket = match state.admit(&request, self.now()) {
                Ok(ticket) => ticket,
                Err(error) => {
                    // Only a live owner can free a resource. Rate/store/terminal
                    // denials are returned; no self-waking retry or inline work.
                    let retry_on_retirement = !error.is_terminal()
                        && !matches!(
                            error.reason(),
                            DenialReason::Rate | DenialReason::StoreReservationFault(_)
                        )
                        && state.live_workers > 0;
                    if retry_on_retirement {
                        register(&mut state.waiters, task.waker());
                        return Poll::Pending;
                    }
                    return Poll::Ready(Err(SweepError::Admission(error)));
                }
            };
            if let Err(error) = state
                .bytes
                .reserve_working(world.working_bytes, &mut |_| {})
            {
                let _ = settle_admission(
                    &mut state,
                    shared.plan.id(),
                    ticket,
                    ReservationDisposition::Aborted {
                        reason: error.to_string(),
                    },
                );
                return Poll::Ready(Err(error.into()));
            }
            state.live_workers += 1;
            job.working_bytes += world.working_bytes;
            job.progress.active += 1;
            let active = job.progress.active;
            let peak = &mut job.progress.measurements.peak_active;
            *peak = (*peak).max(active);
            job.progress.admitted += 1;
            if job.progress.phase == SweepPhase::Queued {
                job.progress.phase = SweepPhase::Running;
            }
            Poll::Ready(Ok(ticket))
        })
        .await
    }

    fn run_world<R: WorldRunner>(
        &self,
        interrupted: impl Fn() -> bool,
        shared: &Shared<S>,
        world: &SweepWorld,
        runner: &R,
        in_flight: &Mutex<Option<WorldSliceGrant>>,
    ) -> Result<WorldResult, SweepError> {
        let run = shared.plan.run(world);
        let mut resume = None;
        {
            let state = locked(&self.state);
            let previous = state.ledger.try_load_run(&state.store, run)?;
            if let Some(record) = previous {
                let checkpoint = retained_checkpoint(&record.status);
                if let Some(checkpoint) = checkpoint {
                    locked(&shared.state)
                        .checkpoints
                        .insert(world.address, checkpoint);
                }
                return Err(SweepError::RecoveryRequired {
                    world: world.address,
                    checkpoint,
                });
            }
        }
        loop {
            // Never call the runner under a coordinator or store lock.
            let quantum = shared
                .plan
                .slice_quantum
                .min(runner.slice_limit(world.address, resume));
            if quantum == 0 {
                return Err(SweepError::NoProgress(world.address));
            }
            let grant = {
                let mut state = locked(&self.state);
                if shared.cancel.load(Ordering::SeqCst) || interrupted() {
                    return Err(SweepError::Cancelled);
                }
                let now = self.now();
                if now >= shared.expiry_ms {
                    return Err(SweepError::Expired(world.address));
                }
                let PoolState { ledger, store, .. } = &mut *state;
                let (grant, _) = ledger.reserve_slice(
                    store,
                    ReserveRequest {
                        run,
                        initial_cap: shared.plan.limits.events_per_world,
                        requested_events: quantum,
                        caller_resume: resume,
                        now_monotonic_ms: now,
                        run_expiry_ms: shared.expiry_ms,
                    },
                )?;
                *locked(in_flight) = Some(grant);
                ledger.validate_grant(store, &grant)?;
                grant
            };
            let work = WorldWork::new(world.address, world.input_root, resume, grant);
            let (stripped, _) = work.strip_grant()?;
            let limit = grant.reserved_events;
            #[cfg(feature = "mut-rt1-per-slice-cap-reset")]
            let limit = if limit < quantum {
                eprintln!("MUTANT_ACTIVATED: mut-rt1-per-slice-cap-reset");
                quantum
            } else {
                limit
            };
            let mut last = self.clock.uptime().as_std().as_nanos();
            let mut longest = 0;
            let mut polled = false;
            let mut stop = || {
                let now = self.clock.uptime().as_std().as_nanos();
                longest = longest.max(now.saturating_sub(last));
                last = now;
                polled = true;
                shared.cancel.load(Ordering::SeqCst)
                    || interrupted()
                    || now / 1_000_000 >= u128::from(shared.expiry_ms)
            };
            let outcome = runner.run_slice(stripped, limit, &mut stop);
            longest = longest.max(self.clock.uptime().as_std().as_nanos().saturating_sub(last));
            {
                let metrics = &mut locked(&shared.state).progress.measurements;
                metrics.longest_poll_gap_ns = metrics.longest_poll_gap_ns.max(longest);
                metrics.slices_without_poll = metrics
                    .slices_without_poll
                    .saturating_add(u64::from(!polled));
            }
            let mut state = locked(&self.state);
            let wall_expired = self.now() >= shared.expiry_ms;
            let PoolState { ledger, store, .. } = &mut *state;
            let (settled, _, _) = ledger.settle_slice(store, &grant, &outcome, wall_expired)?;
            *locked(in_flight) = None;
            match outcome {
                WorldSliceOutcome::Finished { output_root, .. } => {
                    return Ok(WorldResult {
                        address: world.address,
                        input_root: world.input_root,
                        output_root,
                        attempts: settled.consumed_total,
                    });
                }
                WorldSliceOutcome::Yielded {
                    events,
                    resume: checkpoint,
                } => {
                    locked(&shared.state)
                        .checkpoints
                        .insert(world.address, checkpoint);
                    if events == 0 {
                        return Err(SweepError::NoProgress(world.address));
                    }
                    if settled.remaining_events == 0 {
                        return Err(SweepError::EventCap(world.address));
                    }
                    resume = Some(checkpoint);
                }
                WorldSliceOutcome::Stopped {
                    resume: checkpoint, ..
                } => {
                    locked(&shared.state)
                        .checkpoints
                        .insert(world.address, checkpoint);
                    return Err(if wall_expired {
                        SweepError::Expired(world.address)
                    } else {
                        SweepError::Cancelled
                    });
                }
                WorldSliceOutcome::Failed { code, .. } => {
                    return Err(SweepError::WorldFailed {
                        world: world.address,
                        code: code.code().raw(),
                    });
                }
            }
        }
    }

    async fn map_world<R>(
        self: Arc<Self>,
        cx: Cx,
        shared: Arc<Shared<S>>,
        world: SweepWorld,
        runner: Arc<R>,
    ) -> Outcome<Vec<WorldResult>, SweepError>
    where
        R: WorldRunner + Send + Sync + 'static,
    {
        #[cfg(any(
            feature = "mut-sweep-inline-on-deny",
            feature = "mut-rt1-inline-fallback"
        ))]
        let admission = {
            let mut admission = std::pin::pin!(self.acquire(&cx, &shared, &world));
            let first =
                poll_fn(|task| Poll::Ready(std::future::Future::poll(admission.as_mut(), task)))
                    .await;
            match first {
                Poll::Ready(result) => result,
                // The RT-1 plant bypasses a shared worker denial, not the
                // separate per-job working-byte wait.
                #[cfg(feature = "mut-rt1-inline-fallback")]
                Poll::Pending
                    if {
                        let state = locked(&self.state);
                        state.live_workers < state.admitter.config().sweep_worker_pool_cap
                    } =>
                {
                    admission.await
                }
                Poll::Pending => {
                    #[cfg(feature = "mut-sweep-inline-on-deny")]
                    eprintln!("MUTANT_ACTIVATED: mut-sweep-inline-on-deny");
                    #[cfg(feature = "mut-rt1-inline-fallback")]
                    eprintln!("MUTANT_ACTIVATED: mut-rt1-inline-fallback");
                    return match self.run_world(
                        || cx.is_cancel_requested(),
                        &shared,
                        &world,
                        runner.as_ref(),
                        &Mutex::new(None),
                    ) {
                        Ok(row) => Outcome::Ok(vec![row]),
                        Err(error) => Outcome::Err(error),
                    };
                }
            }
        };
        #[cfg(not(any(
            feature = "mut-sweep-inline-on-deny",
            feature = "mut-rt1-inline-fallback"
        )))]
        let admission = self.acquire(&cx, &shared, &world).await;
        let ticket = match admission {
            Ok(ticket) => ticket,
            Err(error) => {
                let waiters = {
                    let mut state = locked(&self.state);
                    let mut job = locked(&shared.state);
                    remember_failure(&mut job, &error);
                    shared.cancel.store(true, Ordering::SeqCst);
                    std::mem::take(&mut state.waiters)
                };
                wake(waiters);
                return Outcome::Err(error);
            }
        };
        let in_flight = Arc::new(Mutex::new(None));
        let child_mask = RegionCeiling::from_effective(cx.capabilities());
        let checked = verify_child_mask_at_boundary(
            RegionKind::Sweep,
            VerificationPoint::Dispatch,
            child_mask,
        )
        .map_err(|e| SweepError::Runtime(e.to_string()));
        let result = if let Err(error) = checked {
            Err(error)
        } else {
            let pool = Arc::clone(&self);
            let owned = Arc::clone(&shared);
            let input = world.clone();
            let owned_grant = Arc::clone(&in_flight);
            let worker_cx = cx.restrict::<SweepRegionCaps>();
            match worker_cx.spawn_blocking_drained(move |cx| {
                pool.run_world(
                    || cx.is_cancel_requested(),
                    &owned,
                    &input,
                    runner.as_ref(),
                    &owned_grant,
                )
            }) {
                Ok(mut worker) => match worker.join().await {
                    Ok(result) => result,
                    Err(error) => Err(SweepError::Runtime(format!(
                        "world worker retired: {error:?}"
                    ))),
                },
                Err(error) => Err(SweepError::Runtime(format!("world dispatch: {error:?}"))),
            }
        };
        match self.retire(&shared, &world, ticket, &in_flight, result) {
            Ok(row) => Outcome::Ok(vec![row]),
            Err(error) => Outcome::Err(error),
        }
    }

    fn retire(
        self: &Arc<Self>,
        shared: &Arc<Shared<S>>,
        world: &SweepWorld,
        ticket: AdmittedTicket,
        in_flight: &Mutex<Option<WorldSliceGrant>>,
        result: Result<WorldResult, SweepError>,
    ) -> Result<WorldResult, SweepError> {
        let waiters;
        let result = {
            let mut state = locked(&self.state);
            let mut job = locked(&shared.state);
            let mut result = result;
            // A panic or dispatch failure can leave an actual reserved grant.
            // Charge it indeterminately after retirement, never refund it.
            if result.is_err() {
                let owned = locked(in_flight).take();
                let recovered = (|| -> Result<(), SweepError> {
                    if let Some(grant) = owned
                        && let Some(record) = state.ledger.try_load_run(&state.store, grant.run)?
                        && record.generation == grant.generation
                        && let SliceRunStatus::Reserved {
                            reserved_events,
                            resume,
                        } = record.status
                        && reserved_events == grant.reserved_events
                        && resume == grant.resume
                    {
                        // Never settle a preexisting or superseding grant.
                        let failed = WorldSliceOutcome::failed(RefusalCode::RC_610, None)?;
                        let PoolState { ledger, store, .. } = &mut *state;
                        ledger.validate_grant(store, &grant)?;
                        ledger.settle_slice(store, &grant, &failed, false)?;
                        if let Some(checkpoint) = grant.resume {
                            job.checkpoints.insert(world.address, checkpoint);
                        }
                    }
                    Ok(())
                })();
                if let Err(error) = recovered {
                    result = Err(error);
                }
            }
            if result.is_ok() {
                match state.bytes.transfer_to_retained(
                    world.working_bytes,
                    world.result_bytes,
                    &mut |_| {},
                ) {
                    Ok(()) => {
                        job.retained_bytes += world.result_bytes;
                        job.progress.finished += 1;
                    }
                    Err(error) => {
                        state
                            .bytes
                            .release_working(world.working_bytes, &mut |_| {});
                        result = Err(error.into());
                    }
                }
            } else {
                state
                    .bytes
                    .release_working(world.working_bytes, &mut |_| {});
            }
            let disposition = match &result {
                Ok(row) => ReservationDisposition::Committed {
                    artifact: row.output_root,
                },
                Err(error) => ReservationDisposition::Aborted {
                    reason: error.to_string(),
                },
            };
            if let Err(error) = settle_admission(&mut state, shared.plan.id(), ticket, disposition)
            {
                result = Err(error);
            }
            state.live_workers -= 1;
            job.working_bytes -= world.working_bytes;
            job.progress.active -= 1;
            if let Err(error) = &result {
                remember_failure(&mut job, error);
                shared.cancel.store(true, Ordering::SeqCst);
            }
            waiters = std::mem::take(&mut state.waiters);
            result
        };
        wake(waiters);
        if shared.owner_dropped.load(Ordering::SeqCst) {
            drop(result);
            let _ = self.finish_abandoned(shared);
            return Err(SweepError::Runtime("driver owner retired".into()));
        }
        result
    }

    /// The joining worker owns the first ticket and computes that world.
    /// Lend the remaining inputs to at most N-1 siblings. Each owns exactly
    /// one permit until the whole blocking scope has retired.
    fn run_team<R: WorldRunner + Sync>(
        &self,
        cx: &Cx<SweepRegionCaps>,
        shared: &Shared<S>,
        members: &[TeamMember],
        runner: &R,
    ) -> Result<(), SweepError> {
        let started = self.clock.mark();
        let run = |member: &TeamMember, interrupted: &dyn Fn() -> bool| {
            let result = self.run_world(interrupted, shared, &member.world, runner, &member.grant);
            if result.is_err() {
                shared.cancel.store(true, Ordering::SeqCst);
            }
            *locked(&member.result) = Some(result);
        };
        let cap = members.len();
        let failed =
            |e: asupersync::cx::ScopedCpuError| SweepError::Runtime(format!("scoped CPU: {e:?}"));
        let result = cx.scoped_cpu(cap, |team| {
            for member in &members[1..] {
                team.spawn(|child| {
                    if child.checkpoint().is_ok() {
                        run(member, &|| child.is_cancel_requested());
                    }
                })
                .map_err(failed)?;
            }
            run(&members[0], &|| cx.is_cancel_requested());
            Ok::<_, SweepError>(())
        });
        let elapsed = self.clock.elapsed_since(started).as_std().as_nanos();
        let metrics = &mut locked(&shared.state).progress.measurements;
        metrics.teams += 1;
        metrics.largest_team = metrics.largest_team.max(cap);
        metrics.team_time_ns = metrics.team_time_ns.saturating_add(elapsed);
        result.map_err(failed)?
    }

    async fn map_team<R: WorldRunner + Send + Sync + 'static>(
        self: Arc<Self>,
        cx: Cx,
        shared: Arc<Shared<S>>,
        mut range: std::ops::Range<usize>,
        runner: Arc<R>,
    ) -> Outcome<Vec<WorldResult>, SweepError> {
        if let Err(error) = verify_child_mask_at_boundary(
            RegionKind::Sweep,
            VerificationPoint::Dispatch,
            RegionCeiling::from_effective(cx.capabilities()),
        ) {
            return Outcome::Err(SweepError::Runtime(error.to_string()));
        }
        let mut rows = Vec::with_capacity(range.len());
        while !range.is_empty() {
            let mut tickets = Vec::new();
            let mut members = Vec::new();
            let mut failure = None;
            // Only wait for the first permit. Never block a partial team on
            // another sweep holding the remaining permits or byte credit.
            while !range.is_empty() {
                let world = &shared.plan.worlds[range.start];
                let mut admission = std::pin::pin!(self.acquire(&cx, &shared, world));
                let next =
                    poll_fn(
                        |task| match std::future::Future::poll(admission.as_mut(), task) {
                            Poll::Pending if !tickets.is_empty() => Poll::Ready(None),
                            other => other.map(Some),
                        },
                    )
                    .await;
                match next {
                    None => break,
                    Some(Err(error)) => {
                        failure = Some(error);
                        break;
                    }
                    Some(Ok(ticket)) => tickets.push(ticket),
                }
                members.push(TeamMember {
                    world: world.clone(),
                    grant: Mutex::new(None),
                    result: Mutex::new(None),
                });
                range.start += 1;
            }
            let members = Arc::new(members);
            if failure.is_none() {
                let inputs = Arc::clone(&members);
                let pool = Arc::clone(&self);
                let owned = Arc::clone(&shared);
                let runner = Arc::clone(&runner);
                let worker = cx
                    .restrict::<SweepRegionCaps>()
                    .spawn_blocking_drained(move |cx| {
                        pool.run_team(&cx, &owned, &inputs, runner.as_ref())
                    });
                failure = match worker {
                    Ok(mut worker) => match worker.join().await {
                        Ok(result) => result.err(),
                        Err(error) => Some(SweepError::Runtime(format!("team retired: {error:?}"))),
                    },
                    Err(error) => Some(SweepError::Runtime(format!("team dispatch: {error:?}"))),
                };
            }
            // Even a panic, failed spawn or invalid second ticket must retire
            // every member, including any indeterminate in-flight grant.
            for (member, ticket) in members.iter().zip(tickets) {
                let result = locked(&member.result)
                    .take()
                    .unwrap_or_else(|| Err(failure.clone().unwrap_or(SweepError::Cancelled)));
                match self.retire(&shared, &member.world, ticket, &member.grant, result) {
                    Ok(row) => rows.push(row),
                    Err(error) => {
                        failure.get_or_insert(error);
                    }
                }
            }
            if let Some(error) = failure {
                return Outcome::Err(error);
            }
        }
        Outcome::Ok(rows)
    }

    async fn drive<R>(
        self: &Arc<Self>,
        parent: &Cx<crate::region::DaemonRegionCaps>,
        shared: Arc<Shared<S>>,
        runner: Arc<R>,
    ) -> Result<SweepReport<S>, SweepError>
    where
        R: WorldRunner + Send + Sync + 'static,
    {
        let child =
            open_child_region_checked(parent, RegionKind::Sweep, ChildRegionSpec::inherit())
                .map_err(|e| SweepError::Runtime(e.to_string()))?
                .await
                .map_err(|e| SweepError::Runtime(e.to_string()))?;
        let region =
            SweepRegion::new(child.cx()).map_err(|e| SweepError::Runtime(e.to_string()))?;
        // map_reduce's 0.7.0 API takes Cx<All>. The documented ambient bridge
        // preserves the effective restricted runtime mask; no authority widens.
        let cx = {
            let _restricted = region.cx().clone().set_current_restricted();
            Cx::current().ok_or(SweepError::Invalid("restricted sweep context unavailable"))?
        };
        region
            .verify_dispatch(RegionCeiling::from_effective(cx.capabilities()))
            .map_err(|e| SweepError::Runtime(e.to_string()))?;
        let (chunk, concurrency) = match shared.mode {
            SweepMode::ScopedCpu(cores) => (cores.get(), NonZeroUsize::MIN),
            _ => (1, shared.plan.limits.active_worlds),
        };
        let limits = MapReduceLimits::new(
            concurrency,
            std::num::NonZeroUsize::new(shared.plan.limits.retained_results)
                .ok_or(SweepError::Invalid("zero retained-result bound"))?,
        );
        let pool = Arc::clone(self);
        let maps = Arc::clone(&shared);
        let execution = cx
            .scope()
            .map_reduce(
                &cx,
                limits,
                (0..shared.plan.worlds.len()).step_by(chunk),
                move |cx, start| {
                    let pool = Arc::clone(&pool);
                    let shared = Arc::clone(&maps);
                    let runner = Arc::clone(&runner);
                    async move {
                        if matches!(shared.mode, SweepMode::ScopedCpu(_)) {
                            let end = (start + chunk).min(shared.plan.worlds.len());
                            pool.map_team(cx, shared, start..end, runner).await
                        } else {
                            let world = shared.plan.worlds[start].clone();
                            pool.map_world(cx, shared, world, runner).await
                        }
                    }
                },
                |mut left, mut right| {
                    left.append(&mut right);
                    left
                },
            )
            .await;
        // Every mapper joined its actual drained worker. Close the owned scope
        // too before publishing a successful root or terminal cancellation.
        child
            .close()
            .await
            .map_err(|e| SweepError::Runtime(e.to_string()))?;
        let mut state = locked(&self.state);
        let mut job = locked(&shared.state);
        if job.progress.active != 0 {
            return Err(SweepError::Invalid("worker retirement incomplete"));
        }
        job.progress.measurements.peak_retained_maps = execution.max_retained;
        let (mut worlds, execution_failure) = match execution.outcome {
            Outcome::Ok(Some(worlds)) if worlds.len() == shared.plan.worlds.len() => (worlds, None),
            Outcome::Ok(_) => (
                Vec::new(),
                Some(SweepError::Invalid("incomplete ordered reduction")),
            ),
            Outcome::Err(MapReduceExecutionError::Map(error)) => (Vec::new(), Some(error)),
            Outcome::Err(error) => (Vec::new(), Some(SweepError::Runtime(format!("{error:?}")))),
            Outcome::Cancelled(reason) => (
                Vec::new(),
                Some(SweepError::Runtime(format!("map cancelled: {reason:?}"))),
            ),
            Outcome::Panicked(panic) => (
                Vec::new(),
                Some(SweepError::Runtime(format!("map panicked: {panic:?}"))),
            ),
        };
        let failure = job.failure.clone().or(execution_failure);
        let expired = self.now() >= shared.expiry_ms;
        let cancelled = expired
            || shared.explicit_cancel.load(Ordering::SeqCst)
            || parent.is_cancel_requested()
            || matches!(
                failure,
                Some(SweepError::Cancelled | SweepError::EventCap(_) | SweepError::Expired(_))
            );
        let success = failure.is_none() && !shared.cancel.load(Ordering::SeqCst) && !cancelled;
        #[cfg(feature = "mut-sweep-publish-partial")]
        let success = success
            || (cancelled && job.progress.finished > 0 && {
                eprintln!("MUTANT_ACTIVATED: mut-sweep-publish-partial");
                // The ordered reducer has discarded its prefix. Reconstitute
                // the partial manifest from actual settled results.
                worlds.clear();
                let history = state.ledger.try_load_all(&state.store)?;
                for world in &shared.plan.worlds {
                    if let Some(record) = history.get(&shared.plan.run(world))
                        && let SliceRunStatus::Finished { output_root, .. } = &record.status
                    {
                        worlds.push(WorldResult {
                            address: world.address,
                            input_root: world.input_root,
                            output_root: *output_root,
                            attempts: record.consumed_total,
                        });
                    }
                }
                true
            });
        #[cfg(feature = "mut-sweep-finalizer-shares-workers")]
        if cancelled && state.live_workers >= state.admitter.config().sweep_worker_pool_cap {
            eprintln!("MUTANT_ACTIVATED: mut-sweep-finalizer-shares-workers");
            let mut request = shared.plan.request.clone();
            request.idem_key = scoped_key(b"mut-sweep-shared-finalizer", shared.plan.id(), &[]);
            let mut ticket = state
                .admit(&request, self.now())
                .map_err(SweepError::Admission)?;
            state.admitter.release_ticket(&mut ticket);
        }
        let finalizing = self.clock.mark();
        let (receipt, audit) = if success {
            let mut bytes = b"frr.runtime.sweep/manifest/v1\0".to_vec();
            bytes.extend(shared.binding.to_bytes());
            bytes.extend((worlds.len() as u64).to_be_bytes());
            for world in &worlds {
                bytes.extend(world.address.world_id().to_bytes());
                bytes.extend(world.input_root.to_bytes());
                bytes.extend(world.output_root.to_bytes());
                bytes.extend(world.attempts.to_be_bytes());
            }
            let key = scoped_key(b"frr.runtime.sweep/result/v1\0", shared.plan.id(), &[]);
            let (artifact, anchor) = publish(&mut state.store, self.cells.results, key, bytes)?;
            (JobReceipt::Complete { artifact, anchor }, None)
        } else {
            worlds = Vec::new();
            let fallback = if expired { "expired" } else { "cancelled" };
            let reason = failure
                .as_ref()
                .map_or_else(|| fallback.to_owned(), ToString::to_string);
            let audit = self.audit(&mut state, &shared, &mut job, reason.as_bytes())?;
            let receipt = if cancelled {
                JobReceipt::Cancelled {
                    last_safe_snapshot: None,
                }
            } else {
                JobReceipt::Failed { diagnostic: audit }
            };
            (receipt, Some(audit))
        };
        let finalizer = job
            .finalizer
            .take()
            .ok_or(SweepError::Invalid("missing finalizer reservation"))?;
        let disposition = match &receipt {
            JobReceipt::Complete { artifact, .. } => ReservationDisposition::Committed {
                artifact: *artifact,
            },
            _ => ReservationDisposition::Aborted {
                reason: "sweep stopped without an aggregate".into(),
            },
        };
        settle_admission(&mut state, shared.plan.id(), finalizer, disposition)?;
        job.progress.measurements.finalizer_ns =
            self.clock.elapsed_since(finalizing).as_std().as_nanos();
        self.terminal(&mut state, &shared, &mut job, receipt, worlds, audit)
    }

    /// Complete or abandon a job under the same accounting lock. An empty
    /// cancellation receipt owns no buffers. A report with results or safe
    /// checkpoints keeps its projection until the consumer drops it.
    fn terminal(
        self: &Arc<Self>,
        state: &mut PoolState<S>,
        shared: &Shared<S>,
        job: &mut JobState<S>,
        receipt: JobReceipt,
        worlds: Vec<WorldResult>,
        audit: Option<AuditRef>,
    ) -> Result<SweepReport<S>, SweepError> {
        if !matches!(receipt, JobReceipt::Complete { .. }) {
            state
                .bytes
                .release_retained(job.retained_bytes, &mut |_| {})?;
            job.retained_bytes = 0;
        }
        let (reserved_count, reserved_bytes) = if worlds.is_empty() && job.checkpoints.is_empty() {
            state.reserved_results -= shared.plan.worlds.len();
            state.reserved_result_bytes -= shared.projected_results;
            (0, 0)
        } else {
            (shared.plan.worlds.len(), shared.projected_results)
        };
        job.progress.phase = match receipt {
            JobReceipt::Complete { .. } => SweepPhase::Complete,
            JobReceipt::Cancelled { .. } => SweepPhase::Cancelled,
            _ => SweepPhase::Failed,
        };
        job.progress.receipt = Some(receipt.clone());
        job.progress.drain_ms = job.cancellation_at.map(|at| self.now().saturating_sub(at));
        job.allocation_released = true;
        Ok(SweepReport {
            receipt,
            worlds,
            checkpoints: std::mem::take(&mut job.checkpoints),
            audit,
            progress: job.progress.clone(),
            pool: Arc::clone(self),
            retained_bytes: std::mem::take(&mut job.retained_bytes),
            reserved_bytes,
            reserved_count,
        })
    }
}

struct DriverOwner<S: SweepStore> {
    pool: Arc<Pool<S>>,
    shared: Arc<Shared<S>>,
    armed: bool,
}
impl<S: SweepStore> Drop for DriverOwner<S> {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        self.shared.owner_dropped.store(true, Ordering::SeqCst);
        self.shared.cancel.store(true, Ordering::SeqCst);
        {
            let mut job = locked(&self.shared.state);
            job.progress.phase = SweepPhase::Draining;
            if job.cancellation_at.is_none() {
                job.cancellation_at = Some(self.pool.now());
                job.progress.stop_scheduling_ms = Some(0);
            }
        }
        let _ = self.pool.finish_abandoned(&self.shared);
    }
}

fn retained_checkpoint(status: &SliceRunStatus) -> Option<SnapshotRef> {
    match status {
        SliceRunStatus::Checkpointed { checkpoint, .. }
        | SliceRunStatus::Stopped { checkpoint, .. } => Some(*checkpoint),
        SliceRunStatus::Reserved { resume, .. } => *resume,
        SliceRunStatus::Failed {
            retained_checkpoint,
            ..
        } => *retained_checkpoint,
        SliceRunStatus::Finished { .. } => None,
    }
}
fn remember_failure<S: SweepStore>(job: &mut JobState<S>, error: &SweepError) {
    if job.failure.is_none() && !matches!(error, SweepError::Cancelled) {
        job.failure = Some(error.clone());
    }
}

fn settle_admission<S: SweepStore>(
    state: &mut PoolState<S>,
    job: Digest,
    mut ticket: AdmittedTicket,
    disposition: ReservationDisposition,
) -> Result<(), SweepError> {
    let settled =
        state
            .admitter
            .settle_and_release(&mut ticket, disposition.clone(), &mut state.store);
    match settled {
        Ok(_) => Ok(()),
        Err(error) => {
            state.failed_retirements.push(PendingRetirement {
                job,
                ticket,
                disposition,
            });
            Err(SweepError::Store(format!(
                "retirement disposition: {error:?}"
            )))
        }
    }
}

fn publish<S: SweepStore>(
    store: &mut S,
    cell: CellId,
    key: IdemKey,
    bytes: Vec<u8>,
) -> Result<(Digest, CellCommitRef), SweepError> {
    let inline = InlineObject::new(bytes.clone());
    let root = inline.blob().digest();
    let proposal = CanonicalBatch::new(vec![root])
        .with_inline(inline)
        .with_idem_payload(bytes, Vec::new());
    let expected = store.head(cell);
    let (mut writer, _) = store
        .acquire(cell)
        .map_err(|e| SweepError::Store(format!("{e:?}")))?;
    let anchor = writer
        .commit(CellWrite {
            expected,
            proposal,
            key,
        })
        .map_err(|e| SweepError::Store(format!("{e:?}")))?;
    Ok((root, anchor))
}

#[cfg(test)]
#[path = "sweep_fault_tests.rs"]
mod fault_tests;
#[cfg(test)]
#[path = "sweep_tests.rs"]
mod tests;
#[cfg(test)]
pub(crate) mod fixtures {
    pub(crate) use super::tests::{
        Gate, ReleaseGate, cells, config, daemon, plan, runtime, script,
    };
    #[cfg(all(unix, feature = "native-store"))]
    pub(crate) use super::tests::{MovementRunner, movement_runner};
}
