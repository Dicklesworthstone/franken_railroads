//! Bounded work admission with separate interactive, sweep (batch), and
//! finalizer budgets (`BD-0043.2`, `C-B2-04`; plan §33.3 items 1–2).
//!
//! # Guarantees
//! - **Strict order before allocation (§33.3 item 1):** bind `(principal,
//!   provider_lane, mode, read_set, verb_version)`, take a rate token and a
//!   per-principal inflight/queue permit, check agent and deployment-lane
//!   bulkheads, check pool and resource budgets, and durably reserve the
//!   request in `frr-store` BEFORE allocating any world state or executing.
//! - **Protected capacity (`C-B2-04`):** `Interactive`/`Cancel`, `Finalizer`,
//!   and `Batch` (sweep) maintain independent budget pools. A saturated batch
//!   pool or sweep worker pool never starves interactive steps, cancellations,
//!   or writer finalization.
//! - **Per-principal quotas across surfaces:** MCP, CLI, and TUI sessions of
//!   the same [`PrincipalId`] share one rate/inflight/queue quota.
//! - **No inline compute fallback:** a denial returns a typed
//!   [`AdmissionDenied`] mapped to `RC-617` (exit 4, retry `after { ms }`) at
//!   the Cab boundary, or a terminal registered [`RefusalCode`] with no
//!   `retry_after_ms` when the verb's registry policy specifies terminal denial.
//! - **Durable reservation before work (`PO-RT-3`):** every admitted request
//!   commits a durable `Reserved` record to `frr-store` before work begins; on
//!   crash and reopen, any unresolved `Reserved` request resolves to an
//!   explicit durable `Aborted` disposition.

use core::fmt;
use std::collections::{BTreeMap, VecDeque};

use frr_core::Digest;
use frr_core::ids::{
    AnchorRef, CellCommitRef, CellId, IdemKey, Mode, PrincipalId, ProviderLaneId, SchemaId,
};
use frr_core::refusal::{RefusalCode, row as refusal_row};
use frr_store::{
    BlobRef, BlobStore, CanonicalBatch, CellFault, CellRead, CellWrite, GENESIS_COMMIT_REF,
    IdemRowStore, InlineObject, Lease,
};

/// Default drain budget envelope (`GATE-KERN-5`: 50 ms p99; frozen by `BD-0165` under `OPEN-RT-2`).
pub const DEFAULT_DRAIN_BUDGET_MS: u64 = 50;

/// Default retry backoff for `RC-617` admission refusals (matches `registries/refusals.toml`).
pub const DEFAULT_RETRY_AFTER_MS: u64 = 250;

const RESERVATION_WIRE_TAG: &[u8] = b"frr.rt.admission.reservation/1\0";
const TX_KEY_DOMAIN_TAG: &[u8] = b"frr.rt.admission.tx_key/1\0";

// ------------------------------------------------------------ Request & classification

/// Work class determining which protected budget pool serves a request (§33.3 item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RequestClass {
    /// Interactive gym step or query: protected interactive pool.
    Interactive,
    /// Cooperative cancellation request: protected interactive pool.
    Cancel,
    /// Writer finalization / durable root publication: protected finalizer pool.
    Finalizer,
    /// Background sweep or batch job: lower-priority bounded batch pool.
    Batch,
}

impl RequestClass {
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::Interactive => 0,
            Self::Cancel => 1,
            Self::Finalizer => 2,
            Self::Batch => 3,
        }
    }

    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Interactive),
            1 => Some(Self::Cancel),
            2 => Some(Self::Finalizer),
            3 => Some(Self::Batch),
            _ => None,
        }
    }

    pub const fn pool(self) -> BudgetPool {
        match self {
            Self::Interactive | Self::Cancel => BudgetPool::Interactive,
            Self::Finalizer => BudgetPool::Finalizer,
            Self::Batch => BudgetPool::Batch,
        }
    }
}

/// Distinct admission budget pools (`C-B2-04`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BudgetPool {
    Interactive,
    Finalizer,
    Batch,
}

/// Client surface through which a principal connects; quotas apply across all surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SessionSurface {
    Mcp,
    Cli,
    Tui,
}

/// Opaque session identifier within a surface (never the quota key).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SessionId(pub u64);

/// Admission request binding principal, provider lane, mode, read set, versioned verb,
/// resource projections, and work class (§33.3 item 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionRequest {
    pub idem_key: IdemKey,
    pub principal: PrincipalId,
    pub session: SessionId,
    pub surface: SessionSurface,
    pub provider_lane: ProviderLaneId,
    pub deployment_lane: String,
    pub mode: Mode,
    pub read_set: Digest,
    pub verb_version: SchemaId,
    pub input_bytes: u64,
    pub projected_output_bytes: u64,
    pub active_worlds: usize,
    pub retained_results: usize,
    pub class: RequestClass,
}

impl AdmissionRequest {
    /// Canonical digest over the bound request identity tuple
    /// `(principal, provider_lane, mode, read_set, verb_version, class, idem_key)`.
    pub fn binding_digest(&self) -> Digest {
        let verb = self.verb_version.to_string();
        let mut buf = Vec::with_capacity(128 + verb.len() + self.deployment_lane.len());
        buf.extend_from_slice(b"frr.rt.admission.req/1\0");
        buf.extend_from_slice(&self.idem_key.to_bytes());
        buf.extend_from_slice(&self.principal.to_bytes());
        buf.extend_from_slice(&self.provider_lane.to_bytes());
        buf.push(self.mode as u8);
        buf.extend_from_slice(self.read_set.as_bytes());
        buf.extend_from_slice(&(verb.len() as u64).to_be_bytes());
        buf.extend_from_slice(verb.as_bytes());
        buf.extend_from_slice(&(self.deployment_lane.len() as u64).to_be_bytes());
        buf.extend_from_slice(self.deployment_lane.as_bytes());
        buf.push(self.class.as_u8());
        Digest::hash(&buf)
    }
}

// ------------------------------------------------------------ Configuration & policies

/// Resource limits for one isolated budget pool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolBudget {
    pub max_inflight: usize,
    pub max_queue: usize,
    pub max_input_bytes: u64,
    pub max_projected_output_bytes: u64,
    pub max_active_worlds: usize,
    pub max_retained_results: usize,
}

/// Per-principal quota enforced across MCP, CLI, and TUI sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrincipalQuota {
    /// Maximum requests admitted per `rate_window_ms` window.
    pub rate_tokens_per_window: u64,
    /// Fixed rate-window duration in monotonic milliseconds.
    pub rate_window_ms: u64,
    /// Maximum concurrent inflight requests for one principal across all surfaces.
    pub max_inflight: usize,
    /// Maximum queued requests for one principal across all surfaces.
    pub max_queue: usize,
}

/// Per-verb denial outcome policy derived from the verb's registry row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerbDenialPolicy {
    /// Retryable refusal (default `RC-617`, exit 4, retry `after { retry_after_ms }`).
    Retryable {
        code: RefusalCode,
        retry_after_ms: u64,
    },
    /// Terminal refusal with NO `retry_after_ms`.
    Terminal { code: RefusalCode },
}

impl VerbDenialPolicy {
    /// Default retryable admission refusal (`RC-617`, retry after `retry_after_ms`).
    pub const fn default_retryable(retry_after_ms: u64) -> Self {
        let ms = if retry_after_ms == 0 {
            DEFAULT_RETRY_AFTER_MS
        } else {
            retry_after_ms
        };
        Self::Retryable {
            code: RefusalCode::RC_617,
            retry_after_ms: ms,
        }
    }

    /// Construct a terminal policy only for a `RefusalCode` registered as active in
    /// `registries/refusals.toml`.
    pub fn terminal_registered(code: RefusalCode) -> Result<Self, AdmissionConfigError> {
        if refusal_row(code).is_none() {
            return Err(AdmissionConfigError::UnregisteredRefusalCode(code));
        }
        Ok(Self::Terminal { code })
    }

    /// Construct a retryable policy for a registered `RefusalCode` with positive backoff.
    pub fn retryable_registered(
        code: RefusalCode,
        retry_after_ms: u64,
    ) -> Result<Self, AdmissionConfigError> {
        if refusal_row(code).is_none() {
            return Err(AdmissionConfigError::UnregisteredRefusalCode(code));
        }
        if retry_after_ms == 0 {
            return Err(AdmissionConfigError::ZeroRetryAfter);
        }
        Ok(Self::Retryable {
            code,
            retry_after_ms,
        })
    }
}

/// Configuration validation error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdmissionConfigError {
    UnregisteredRefusalCode(RefusalCode),
    ZeroRetryAfter,
    ZeroRateWindow,
}

impl fmt::Display for AdmissionConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnregisteredRefusalCode(c) => {
                write!(
                    f,
                    "refusal code {c} is not active in registries/refusals.toml"
                )
            }
            Self::ZeroRetryAfter => {
                f.write_str("retryable denial policy requires retry_after_ms > 0")
            }
            Self::ZeroRateWindow => f.write_str("rate_window_ms must be > 0"),
        }
    }
}

impl std::error::Error for AdmissionConfigError {}

/// Full admission controller configuration (frozen later by `BD-0165` under `OPEN-RT-2`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionConfig {
    pub interactive: PoolBudget,
    pub finalizer: PoolBudget,
    pub batch: PoolBudget,
    /// Shared worker-pool cap across all simultaneous batch sweeps.
    pub sweep_worker_pool_cap: usize,
    pub principal_quota: PrincipalQuota,
    /// Per-agent bulkhead (max concurrent inflight per `PrincipalId`).
    pub agent_bulkhead_cap: usize,
    /// Per-deployment-lane bulkhead (max concurrent inflight per deployment lane).
    pub lane_bulkhead_cap: usize,
    /// Default retry backoff for `RC-617`.
    pub default_retry_after_ms: u64,
    /// Default drain envelope (`GATE-KERN-5`: 50 ms p99).
    pub drain_budget_ms: u64,
    /// Per-verb denial policy overrides keyed by `SchemaId` (e.g. `gym.fork/1`).
    pub verb_policies: BTreeMap<SchemaId, VerbDenialPolicy>,
}

impl AdmissionConfig {
    /// Conservative reference configuration with distinct interactive, finalizer, and batch pools.
    pub fn reference_default() -> Self {
        Self {
            interactive: PoolBudget {
                max_inflight: 8,
                max_queue: 16,
                max_input_bytes: 4 * 1024 * 1024,
                max_projected_output_bytes: 8 * 1024 * 1024,
                max_active_worlds: 8,
                max_retained_results: 32,
            },
            finalizer: PoolBudget {
                max_inflight: 4,
                max_queue: 8,
                max_input_bytes: 4 * 1024 * 1024,
                max_projected_output_bytes: 4 * 1024 * 1024,
                max_active_worlds: 4,
                max_retained_results: 16,
            },
            batch: PoolBudget {
                max_inflight: 4,
                max_queue: 8,
                max_input_bytes: 8 * 1024 * 1024,
                max_projected_output_bytes: 16 * 1024 * 1024,
                max_active_worlds: 4,
                max_retained_results: 16,
            },
            sweep_worker_pool_cap: 4,
            principal_quota: PrincipalQuota {
                rate_tokens_per_window: 100,
                rate_window_ms: 1_000,
                max_inflight: 6,
                max_queue: 8,
            },
            agent_bulkhead_cap: 6,
            lane_bulkhead_cap: 12,
            default_retry_after_ms: DEFAULT_RETRY_AFTER_MS,
            drain_budget_ms: DEFAULT_DRAIN_BUDGET_MS,
            verb_policies: BTreeMap::new(),
        }
    }

    pub fn validate(&self) -> Result<(), AdmissionConfigError> {
        if self.principal_quota.rate_window_ms == 0 {
            return Err(AdmissionConfigError::ZeroRateWindow);
        }
        if self.default_retry_after_ms == 0 {
            return Err(AdmissionConfigError::ZeroRetryAfter);
        }
        for policy in self.verb_policies.values() {
            match *policy {
                VerbDenialPolicy::Retryable {
                    code,
                    retry_after_ms,
                } => {
                    VerbDenialPolicy::retryable_registered(code, retry_after_ms)?;
                }
                VerbDenialPolicy::Terminal { code } => {
                    VerbDenialPolicy::terminal_registered(code)?;
                }
            }
        }
        Ok(())
    }
}

// ------------------------------------------------------------ Typed refusals

/// Specific resource dimension that tripped a budget refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BudgetKind {
    PoolCapacity,
    SweepWorkers,
    InputBytes,
    ProjectedOutputBytes,
    ActiveWorlds,
    RetainedResults,
}

/// Bulkhead boundary that refused admission.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BulkheadScope {
    Agent(PrincipalId),
    DeploymentLane(String),
}

/// Typed admission denial reason (§33.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DenialReason {
    Rate,
    Inflight,
    Queue,
    Budget(BudgetKind),
    Bulkhead(BulkheadScope),
    StoreReservationFault(String),
}

impl DenialReason {
    /// Coarse metric key grouping refusal counts cleanly.
    pub const fn metric_key(&self) -> RefusalMetricKey {
        match self {
            Self::Rate => RefusalMetricKey::Rate,
            Self::Inflight => RefusalMetricKey::Inflight,
            Self::Queue => RefusalMetricKey::Queue,
            Self::Budget(k) => RefusalMetricKey::Budget(*k),
            Self::Bulkhead(BulkheadScope::Agent(_)) => RefusalMetricKey::AgentBulkhead,
            Self::Bulkhead(BulkheadScope::DeploymentLane(_)) => RefusalMetricKey::LaneBulkhead,
            Self::StoreReservationFault(_) => RefusalMetricKey::StoreFault,
        }
    }
}

/// Typed admission refusal returned by [`Admitter`] (mapped to `RC-617` exit 4 at Cab,
/// or a terminal code per the verb's registry row with no `retry_after_ms`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdmissionDenied {
    Retryable {
        reason: DenialReason,
        code: RefusalCode,
        retry_after_ms: u64,
    },
    Terminal {
        reason: DenialReason,
        code: RefusalCode,
    },
}

impl AdmissionDenied {
    pub const fn refusal_code(&self) -> RefusalCode {
        match self {
            Self::Retryable { code, .. } | Self::Terminal { code, .. } => *code,
        }
    }

    pub const fn retry_after_ms(&self) -> Option<u64> {
        match self {
            Self::Retryable { retry_after_ms, .. } => Some(*retry_after_ms),
            Self::Terminal { .. } => None,
        }
    }

    pub const fn is_terminal(&self) -> bool {
        matches!(self, Self::Terminal { .. })
    }

    pub const fn reason(&self) -> &DenialReason {
        match self {
            Self::Retryable { reason, .. } | Self::Terminal { reason, .. } => reason,
        }
    }
}

impl fmt::Display for AdmissionDenied {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Retryable {
                reason,
                code,
                retry_after_ms,
            } => write!(
                f,
                "admission denied ({code}, retry after {retry_after_ms}ms): {reason:?}"
            ),
            Self::Terminal { reason, code } => {
                write!(f, "admission terminally denied ({code}): {reason:?}")
            }
        }
    }
}

impl std::error::Error for AdmissionDenied {}

// ------------------------------------------------------------ Metrics

/// Metric bucket for refusal counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RefusalMetricKey {
    Rate,
    Inflight,
    Queue,
    Budget(BudgetKind),
    AgentBulkhead,
    LaneBulkhead,
    StoreFault,
}

/// Live occupancy snapshot across pools and queues.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PoolOccupancy {
    pub interactive: usize,
    pub finalizer: usize,
    pub batch: usize,
    pub sweep_workers: usize,
    pub queued: usize,
}

/// Admission observability counters (§33.3: queue age, occupancy, refusal counts, TTFR).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AdmissionMetrics {
    pub queue_age_ms_sum: u64,
    pub queue_age_ms_max: u64,
    pub dequeued_count: u64,
    pub occupancy: PoolOccupancy,
    pub refusal_counts: BTreeMap<RefusalMetricKey, u64>,
    pub total_refusals: u64,
    pub ttfr_ms_sum: u64,
    pub ttfr_ms_max: u64,
    pub first_response_count: u64,
}

// ------------------------------------------------------------ Durable reservation ledger (PO-RT-3)

/// Durable lifecycle state of an admitted request recorded in `frr-store` (`PO-RT-3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReservationDisposition {
    /// Durably reserved before work begins.
    Reserved,
    /// Work finished and published a verified result digest.
    Committed { artifact: Digest },
    /// Explicitly aborted (either by runtime/cancel or on crash recovery).
    Aborted { reason: String },
    /// Explicitly retained as durable pending disposition for continuation.
    Pending { note: String },
}

/// One durable admission reservation or settlement record persisted in an authority cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservationRecord {
    pub idem_key: IdemKey,
    pub binding_digest: Digest,
    pub principal: PrincipalId,
    pub class: RequestClass,
    pub seq: u64,
    pub disposition: ReservationDisposition,
}

impl ReservationRecord {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(RESERVATION_WIRE_TAG.len() + 96);
        out.extend_from_slice(RESERVATION_WIRE_TAG);
        out.extend_from_slice(&self.idem_key.to_bytes());
        out.extend_from_slice(self.binding_digest.as_bytes());
        out.extend_from_slice(&self.principal.to_bytes());
        out.push(self.class.as_u8());
        out.extend_from_slice(&self.seq.to_be_bytes());
        match &self.disposition {
            ReservationDisposition::Reserved => out.push(0),
            ReservationDisposition::Committed { artifact } => {
                out.push(1);
                out.extend_from_slice(artifact.as_bytes());
            }
            ReservationDisposition::Aborted { reason } => {
                out.push(2);
                out.extend_from_slice(&(reason.len() as u32).to_be_bytes());
                out.extend_from_slice(reason.as_bytes());
            }
            ReservationDisposition::Pending { note } => {
                out.push(3);
                out.extend_from_slice(&(note.len() as u32).to_be_bytes());
                out.extend_from_slice(note.as_bytes());
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if !bytes.starts_with(RESERVATION_WIRE_TAG) {
            return None;
        }
        let mut pos = RESERVATION_WIRE_TAG.len();
        let take = |pos: &mut usize, n: usize| -> Option<&[u8]> {
            let end = pos.checked_add(n)?;
            let slice = bytes.get(*pos..end)?;
            *pos = end;
            Some(slice)
        };
        let idem_bytes: [u8; 32] = take(&mut pos, 32)?.try_into().ok()?;
        let idem_key = IdemKey::from_bytes(&idem_bytes).ok()?;
        let binding_bytes: [u8; 32] = take(&mut pos, 32)?.try_into().ok()?;
        let binding_digest = Digest::from_bytes(binding_bytes);
        let principal = PrincipalId::from_bytes(take(&mut pos, 5)?).ok()?;
        let class = RequestClass::from_u8(take(&mut pos, 1)?[0])?;
        let seq = u64::from_be_bytes(take(&mut pos, 8)?.try_into().ok()?);
        let tag = take(&mut pos, 1)?[0];
        let disposition = match tag {
            0 => ReservationDisposition::Reserved,
            1 => {
                let art_bytes: [u8; 32] = take(&mut pos, 32)?.try_into().ok()?;
                ReservationDisposition::Committed {
                    artifact: Digest::from_bytes(art_bytes),
                }
            }
            2 => {
                let len = u32::from_be_bytes(take(&mut pos, 4)?.try_into().ok()?) as usize;
                let s = core::str::from_utf8(take(&mut pos, len)?).ok()?.to_owned();
                ReservationDisposition::Aborted { reason: s }
            }
            3 => {
                let len = u32::from_be_bytes(take(&mut pos, 4)?.try_into().ok()?) as usize;
                let s = core::str::from_utf8(take(&mut pos, len)?).ok()?.to_owned();
                ReservationDisposition::Pending { note: s }
            }
            _ => return None,
        };
        if pos != bytes.len() {
            return None;
        }
        Some(Self {
            idem_key,
            binding_digest,
            principal,
            class,
            seq,
            disposition,
        })
    }
}

fn derive_tx_key(idem_key: IdemKey, seq: u64) -> IdemKey {
    let mut buf = Vec::with_capacity(TX_KEY_DOMAIN_TAG.len() + 32 + 8);
    buf.extend_from_slice(TX_KEY_DOMAIN_TAG);
    buf.extend_from_slice(&idem_key.to_bytes());
    buf.extend_from_slice(&seq.to_be_bytes());
    IdemKey::from_digest(Digest::hash(&buf))
}

/// Store-backed durable request reservation ledger (`PO-RT-3` / `BD-0043.2` test 6).
///
/// Works over any `frr-store` driver implementing [`CellRead`], [`BlobStore`],
/// [`IdemRowStore`], and [`Lease`].
#[derive(Debug, Clone, Copy)]
pub struct ReservationLedger {
    cell: CellId,
}

impl ReservationLedger {
    pub const fn new(cell: CellId) -> Self {
        Self { cell }
    }

    pub const fn cell(self) -> CellId {
        self.cell
    }

    /// Durably persist `record` into `self.cell` before work begins or on disposition settle.
    pub fn record<S>(
        &self,
        store: &mut S,
        record: &ReservationRecord,
    ) -> Result<CellCommitRef, CellFault>
    where
        S: CellRead + Lease,
    {
        let (mut writer, _epoch) = store.acquire(self.cell)?;
        let expected = store.head(self.cell);
        let bytes = record.encode();
        let inline = InlineObject::new(bytes.clone());
        let rec_digest = inline.blob().digest();
        let batch = CanonicalBatch::new(vec![rec_digest])
            .with_inline(inline)
            .with_idem_payload(bytes, Vec::new());
        let write = CellWrite {
            expected,
            proposal: batch,
            key: derive_tx_key(record.idem_key, record.seq),
        };
        writer.commit(write)
    }

    /// Reconstruct the latest durable [`ReservationRecord`] per [`IdemKey`] from the
    /// committed cell prefix.
    pub fn load_all<S>(&self, store: &S) -> BTreeMap<IdemKey, ReservationRecord>
    where
        S: CellRead + BlobStore,
    {
        let head = store.head(self.cell);
        if head == GENESIS_COMMIT_REF {
            return BTreeMap::new();
        }
        let anchor = AnchorRef::from_digest(head.digest());
        let Some(pin) = store.pin(self.cell, anchor) else {
            return BTreeMap::new();
        };
        let mut latest: BTreeMap<IdemKey, ReservationRecord> = BTreeMap::new();
        for commit in &pin.prefix().commits {
            for &root in &commit.object_roots {
                let blob = BlobRef::from_content_hash(root);
                let Some(bytes) = pin.read_blob(&blob) else {
                    continue;
                };
                if let Some(rec) = ReservationRecord::decode(&bytes) {
                    let replace = latest
                        .get(&rec.idem_key)
                        .is_none_or(|prev| rec.seq >= prev.seq);
                    if replace {
                        latest.insert(rec.idem_key, rec);
                    }
                }
            }
        }
        latest
    }

    /// Whether this request identity has ever claimed its initial durable
    /// reservation. A reopened coordinator must not replay sequence zero after
    /// an earlier owner settled it, even if no world slice was started.
    pub(crate) fn has_recorded_request<S: IdemRowStore>(&self, store: &S, key: &IdemKey) -> bool {
        store.lookup(&derive_tx_key(*key, 0)).is_some()
    }

    /// Look up the latest durable disposition for one request key.
    pub fn lookup<S>(&self, store: &S, key: &IdemKey) -> Option<ReservationRecord>
    where
        S: CellRead + BlobStore,
    {
        self.load_all(store).remove(key)
    }

    /// Crash recovery after reopen (`BD-0043.2` test 6): every request whose durable state is
    /// still `Reserved` (crashed after admission and before work completed) is durably resolved
    /// to an explicit `Aborted` disposition.
    pub fn recover_unresolved<S>(
        &self,
        store: &mut S,
        abort_reason: &str,
    ) -> Result<Vec<ReservationRecord>, CellFault>
    where
        S: CellRead + BlobStore + Lease,
    {
        let snapshot = self.load_all(store);
        let mut aborted = Vec::new();
        for rec in snapshot.into_values() {
            if matches!(rec.disposition, ReservationDisposition::Reserved) {
                let resolved = ReservationRecord {
                    idem_key: rec.idem_key,
                    binding_digest: rec.binding_digest,
                    principal: rec.principal,
                    class: rec.class,
                    seq: rec.seq.saturating_add(1),
                    disposition: ReservationDisposition::Aborted {
                        reason: abort_reason.to_owned(),
                    },
                };
                self.record(store, &resolved)?;
                aborted.push(resolved);
            }
        }
        Ok(aborted)
    }
}

// ------------------------------------------------------------ Admission controller

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct QuotaKey {
    principal: PrincipalId,
    /// Always `None` in valid builds (quotas apply per principal across MCP/CLI/TUI).
    /// Populated ONLY under `mut-rt-quota-by-session`.
    session_override: Option<(SessionId, SessionSurface)>,
}

impl QuotaKey {
    fn from_request(req: &AdmissionRequest) -> Self {
        #[cfg(feature = "mut-rt-quota-by-session")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-rt-quota-by-session (keying quota by session {:?}/{:?} instead of principal {:?})",
                req.session, req.surface, req.principal
            );
            Self {
                principal: req.principal,
                session_override: Some((req.session, req.surface)),
            }
        }
        #[cfg(not(feature = "mut-rt-quota-by-session"))]
        {
            Self {
                principal: req.principal,
                session_override: None,
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
struct RateWindowState {
    window_start_ms: u64,
    used_in_window: u64,
}

#[derive(Debug, Clone, Default)]
struct PrincipalUsage {
    rate: RateWindowState,
    inflight: usize,
    queued: usize,
}

#[derive(Debug, Clone, Default)]
struct PoolUsage {
    inflight: usize,
    queued: usize,
    input_bytes: u64,
    projected_output_bytes: u64,
    active_worlds: usize,
    retained_results: usize,
}

#[derive(Debug, Clone)]
struct QueuedEntry {
    request: AdmissionRequest,
    enqueued_ms: u64,
}

/// Ticket proving admission was granted, budgets charged, and a durable reservation committed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmittedTicket {
    pub ticket_id: u64,
    pub idem_key: IdemKey,
    pub binding_digest: Digest,
    pub principal: PrincipalId,
    pub session: SessionId,
    pub surface: SessionSurface,
    pub deployment_lane: String,
    pub class: RequestClass,
    pub pool: BudgetPool,
    pub input_bytes: u64,
    pub projected_output_bytes: u64,
    pub active_worlds: usize,
    pub retained_results: usize,
    pub admitted_ms: u64,
    pub reservation_commit: CellCommitRef,
    first_response_recorded: bool,
    released: bool,
}

/// Bounded admission controller (`BD-0043.2`, `C-B2-04`, §33.3 items 1–2).
#[derive(Debug)]
pub struct Admitter {
    config: AdmissionConfig,
    ledger: ReservationLedger,
    next_ticket_id: u64,
    interactive_usage: PoolUsage,
    finalizer_usage: PoolUsage,
    batch_usage: PoolUsage,
    sweep_workers_used: usize,
    principal_usage: BTreeMap<QuotaKey, PrincipalUsage>,
    agent_bulkhead_used: BTreeMap<PrincipalId, usize>,
    lane_bulkhead_used: BTreeMap<String, usize>,
    queues: BTreeMap<BudgetPool, VecDeque<QueuedEntry>>,
    metrics: AdmissionMetrics,
    /// Active tickets indexed by `ticket_id` so release is idempotent and exact.
    active: BTreeMap<u64, AdmittedTicket>,
}

impl Admitter {
    pub fn new(
        config: AdmissionConfig,
        admission_cell: CellId,
    ) -> Result<Self, AdmissionConfigError> {
        config.validate()?;
        let mut queues = BTreeMap::new();
        queues.insert(BudgetPool::Interactive, VecDeque::new());
        queues.insert(BudgetPool::Finalizer, VecDeque::new());
        queues.insert(BudgetPool::Batch, VecDeque::new());
        Ok(Self {
            config,
            ledger: ReservationLedger::new(admission_cell),
            next_ticket_id: 1,
            interactive_usage: PoolUsage::default(),
            finalizer_usage: PoolUsage::default(),
            batch_usage: PoolUsage::default(),
            sweep_workers_used: 0,
            principal_usage: BTreeMap::new(),
            agent_bulkhead_used: BTreeMap::new(),
            lane_bulkhead_used: BTreeMap::new(),
            queues,
            metrics: AdmissionMetrics::default(),
            active: BTreeMap::new(),
        })
    }

    pub const fn config(&self) -> &AdmissionConfig {
        &self.config
    }

    pub const fn ledger(&self) -> ReservationLedger {
        self.ledger
    }

    #[cfg(feature = "mut-rt1-premature-permit-release")]
    pub(crate) fn release_before_drain(&mut self) {
        eprintln!("MUTANT_ACTIVATED: mut-rt1-premature-permit-release");
        self.sweep_workers_used -= 1;
    }

    pub fn metrics(&self) -> AdmissionMetrics {
        let mut m = self.metrics.clone();
        m.occupancy = PoolOccupancy {
            interactive: self.interactive_usage.inflight,
            finalizer: self.finalizer_usage.inflight,
            batch: self.batch_usage.inflight,
            sweep_workers: self.sweep_workers_used,
            queued: self.queues.values().map(VecDeque::len).sum(),
        };
        m
    }

    fn effective_pool(class: RequestClass) -> BudgetPool {
        #[cfg(feature = "mut-rt-shared-finalizer-batch")]
        if class == RequestClass::Finalizer {
            eprintln!(
                "MUTANT_ACTIVATED: mut-rt-shared-finalizer-batch (routing Finalizer into shared Batch pool)"
            );
            return BudgetPool::Batch;
        }
        #[cfg(feature = "mut-rt-shared-budget")]
        if matches!(class, RequestClass::Interactive | RequestClass::Cancel) {
            eprintln!(
                "MUTANT_ACTIVATED: mut-rt-shared-budget (pooling {class:?} into shared Batch budget)"
            );
            return BudgetPool::Batch;
        }
        class.pool()
    }

    fn pool_limits(&self, pool: BudgetPool) -> PoolBudget {
        match pool {
            BudgetPool::Interactive => self.config.interactive,
            BudgetPool::Finalizer => self.config.finalizer,
            BudgetPool::Batch => self.config.batch,
        }
    }

    fn pool_usage(&self, pool: BudgetPool) -> &PoolUsage {
        match pool {
            BudgetPool::Interactive => &self.interactive_usage,
            BudgetPool::Finalizer => &self.finalizer_usage,
            BudgetPool::Batch => &self.batch_usage,
        }
    }

    fn pool_usage_mut(&mut self, pool: BudgetPool) -> &mut PoolUsage {
        match pool {
            BudgetPool::Interactive => &mut self.interactive_usage,
            BudgetPool::Finalizer => &mut self.finalizer_usage,
            BudgetPool::Batch => &mut self.batch_usage,
        }
    }

    fn deny(&mut self, req: &AdmissionRequest, reason: DenialReason) -> AdmissionDenied {
        let key = reason.metric_key();
        *self.metrics.refusal_counts.entry(key).or_insert(0) += 1;
        self.metrics.total_refusals += 1;
        let policy = self
            .config
            .verb_policies
            .get(&req.verb_version)
            .copied()
            .unwrap_or_else(|| {
                VerbDenialPolicy::default_retryable(self.config.default_retry_after_ms)
            });
        match policy {
            VerbDenialPolicy::Retryable {
                code,
                retry_after_ms,
            } => AdmissionDenied::Retryable {
                reason,
                code,
                retry_after_ms,
            },
            VerbDenialPolicy::Terminal { code } => AdmissionDenied::Terminal { reason, code },
        }
    }

    fn check_rate_available(&mut self, qkey: &QuotaKey, now_ms: u64) -> bool {
        let win = self.config.principal_quota.rate_window_ms;
        let cap = self.config.principal_quota.rate_tokens_per_window;
        let state = self.principal_usage.entry(qkey.clone()).or_default();
        if state.rate.used_in_window == 0
            || now_ms.saturating_sub(state.rate.window_start_ms) >= win
        {
            state.rate.window_start_ms = now_ms;
            state.rate.used_in_window = 0;
        }
        state.rate.used_in_window < cap
    }

    fn check_all_permits(
        &mut self,
        req: &AdmissionRequest,
        now_ms: u64,
    ) -> Result<BudgetPool, DenialReason> {
        let qkey = QuotaKey::from_request(req);
        if !self.check_rate_available(&qkey, now_ms) {
            return Err(DenialReason::Rate);
        }

        let p_inflight = self.principal_usage.get(&qkey).map_or(0, |u| u.inflight);
        if p_inflight >= self.config.principal_quota.max_inflight {
            return Err(DenialReason::Inflight);
        }

        let agent_used = self
            .agent_bulkhead_used
            .get(&req.principal)
            .copied()
            .unwrap_or(0);
        if agent_used >= self.config.agent_bulkhead_cap {
            return Err(DenialReason::Bulkhead(BulkheadScope::Agent(req.principal)));
        }

        let lane_used = self
            .lane_bulkhead_used
            .get(&req.deployment_lane)
            .copied()
            .unwrap_or(0);
        if lane_used >= self.config.lane_bulkhead_cap {
            return Err(DenialReason::Bulkhead(BulkheadScope::DeploymentLane(
                req.deployment_lane.clone(),
            )));
        }

        let pool = Self::effective_pool(req.class);
        let limits = self.pool_limits(pool);
        let usage = self.pool_usage(pool);

        if usage.inflight >= limits.max_inflight {
            return Err(DenialReason::Budget(BudgetKind::PoolCapacity));
        }
        if pool == BudgetPool::Batch && self.sweep_workers_used >= self.config.sweep_worker_pool_cap
        {
            return Err(DenialReason::Budget(BudgetKind::SweepWorkers));
        }
        // Compare with the unspent budget. Saturating the proposed sum
        // would let MAX + 1 appear to fit when the cap itself is MAX.
        if req.input_bytes > limits.max_input_bytes - usage.input_bytes {
            return Err(DenialReason::Budget(BudgetKind::InputBytes));
        }
        if req.projected_output_bytes
            > limits.max_projected_output_bytes - usage.projected_output_bytes
        {
            return Err(DenialReason::Budget(BudgetKind::ProjectedOutputBytes));
        }
        if req.active_worlds > limits.max_active_worlds - usage.active_worlds {
            return Err(DenialReason::Budget(BudgetKind::ActiveWorlds));
        }
        if req.retained_results > limits.max_retained_results - usage.retained_results {
            return Err(DenialReason::Budget(BudgetKind::RetainedResults));
        }
        Ok(pool)
    }

    /// Admit a request immediately if all permits, bulkheads, and budgets are available,
    /// committing its durable `Reserved` record in `store` before returning the ticket.
    pub fn admit<S>(
        &mut self,
        req: &AdmissionRequest,
        now_ms: u64,
        store: &mut S,
    ) -> Result<AdmittedTicket, AdmissionDenied>
    where
        S: CellRead + BlobStore + IdemRowStore + Lease,
    {
        let pool = match self.check_all_permits(req, now_ms) {
            Ok(p) => p,
            Err(reason) => return Err(self.deny(req, reason)),
        };

        // Durably reserve the admitted request BEFORE returning any ticket / starting work.
        let binding_digest = req.binding_digest();
        let rec = ReservationRecord {
            idem_key: req.idem_key,
            binding_digest,
            principal: req.principal,
            class: req.class,
            seq: 0,
            disposition: ReservationDisposition::Reserved,
        };
        let reservation_commit = match self.ledger.record(store, &rec) {
            Ok(c) => c,
            Err(fault) => {
                return Err(self.deny(
                    req,
                    DenialReason::StoreReservationFault(format!("{fault:?}")),
                ));
            }
        };

        // Charge all hard counters atomically now that durability succeeded.
        let qkey = QuotaKey::from_request(req);
        let p_usage = self.principal_usage.entry(qkey).or_default();
        p_usage.rate.used_in_window += 1;
        p_usage.inflight += 1;
        *self.agent_bulkhead_used.entry(req.principal).or_insert(0) += 1;
        *self
            .lane_bulkhead_used
            .entry(req.deployment_lane.clone())
            .or_insert(0) += 1;

        {
            let usage = self.pool_usage_mut(pool);
            usage.inflight += 1;
            usage.input_bytes += req.input_bytes;
            usage.projected_output_bytes += req.projected_output_bytes;
            usage.active_worlds += req.active_worlds;
            usage.retained_results += req.retained_results;
        }
        if pool == BudgetPool::Batch {
            self.sweep_workers_used += 1;
        }

        let ticket_id = self.next_ticket_id;
        self.next_ticket_id += 1;
        let ticket = AdmittedTicket {
            ticket_id,
            idem_key: req.idem_key,
            binding_digest,
            principal: req.principal,
            session: req.session,
            surface: req.surface,
            deployment_lane: req.deployment_lane.clone(),
            class: req.class,
            pool,
            input_bytes: req.input_bytes,
            projected_output_bytes: req.projected_output_bytes,
            active_worlds: req.active_worlds,
            retained_results: req.retained_results,
            admitted_ms: now_ms,
            reservation_commit,
            first_response_recorded: false,
            released: false,
        };
        self.active.insert(ticket_id, ticket.clone());
        Ok(ticket)
    }

    /// Strict permit-before-allocation entry point (`BD-0043.2` test 3).
    ///
    /// Takes permits, budgets, and durable reservation BEFORE invoking `allocate_world_state`.
    /// A denied request never calls `allocate_world_state`.
    pub fn admit_and_allocate<S, T, F>(
        &mut self,
        req: &AdmissionRequest,
        now_ms: u64,
        store: &mut S,
        allocate_world_state: F,
    ) -> Result<(AdmittedTicket, T), AdmissionDenied>
    where
        S: CellRead + BlobStore + IdemRowStore + Lease,
        F: FnOnce() -> T,
    {
        #[cfg(feature = "mut-rt-alloc-before-permit")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-rt-alloc-before-permit (allocating world state BEFORE permit check)"
            );
            let state = allocate_world_state();
            let ticket = self.admit(req, now_ms, store)?;
            Ok((ticket, state))
        }
        #[cfg(not(feature = "mut-rt-alloc-before-permit"))]
        {
            let ticket = self.admit(req, now_ms, store)?;
            let state = allocate_world_state();
            Ok((ticket, state))
        }
    }

    /// Strict no-inline-fallback dispatch entry point (`BD-0043.2` test 2 & `BD-0043` test 2).
    ///
    /// On denial, returns `Err(AdmissionDenied)` immediately without invoking `run_work`.
    pub fn admit_and_run<S, T, F>(
        &mut self,
        req: &AdmissionRequest,
        now_ms: u64,
        store: &mut S,
        run_work: F,
    ) -> Result<(AdmittedTicket, T), AdmissionDenied>
    where
        S: CellRead + BlobStore + IdemRowStore + Lease,
        F: FnOnce(&AdmittedTicket) -> T,
    {
        match self.admit(req, now_ms, store) {
            Ok(ticket) => {
                let output = run_work(&ticket);
                Ok((ticket, output))
            }
            Err(denied) => {
                #[cfg(feature = "mut-rt-inline-fallback")]
                {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-rt-inline-fallback (executing denied {:?} request inline instead of refusing)",
                        req.class
                    );
                    let synthetic = AdmittedTicket {
                        ticket_id: 0,
                        idem_key: req.idem_key,
                        binding_digest: req.binding_digest(),
                        principal: req.principal,
                        session: req.session,
                        surface: req.surface,
                        deployment_lane: req.deployment_lane.clone(),
                        class: req.class,
                        pool: req.class.pool(),
                        input_bytes: req.input_bytes,
                        projected_output_bytes: req.projected_output_bytes,
                        active_worlds: req.active_worlds,
                        retained_results: req.retained_results,
                        admitted_ms: now_ms,
                        reservation_commit: GENESIS_COMMIT_REF,
                        first_response_recorded: false,
                        released: true,
                    };
                    let output = run_work(&synthetic);
                    Ok((synthetic, output))
                }
                #[cfg(not(feature = "mut-rt-inline-fallback"))]
                {
                    Err(denied)
                }
            }
        }
    }

    /// Enqueue a request into its pool queue when waiting for capacity, enforcing both
    /// per-principal and per-pool queue caps.
    pub fn enqueue(&mut self, req: AdmissionRequest, now_ms: u64) -> Result<(), AdmissionDenied> {
        let qkey = QuotaKey::from_request(&req);
        let p_queued = self.principal_usage.get(&qkey).map_or(0, |u| u.queued);
        if p_queued >= self.config.principal_quota.max_queue {
            return Err(self.deny(&req, DenialReason::Queue));
        }
        let pool = Self::effective_pool(req.class);
        let max_q = self.pool_limits(pool).max_queue;
        let cur_q = self.pool_usage(pool).queued;
        if cur_q >= max_q {
            return Err(self.deny(&req, DenialReason::Queue));
        }
        self.principal_usage.entry(qkey).or_default().queued += 1;
        self.pool_usage_mut(pool).queued += 1;
        self.queues.entry(pool).or_default().push_back(QueuedEntry {
            request: req,
            enqueued_ms: now_ms,
        });
        Ok(())
    }

    /// Attempt to dequeue and admit the next waiting request from `pool`, recording exact
    /// queue age (`now_ms - enqueued_ms`) in metrics.
    pub fn dequeue_and_admit<S>(
        &mut self,
        pool: BudgetPool,
        now_ms: u64,
        store: &mut S,
    ) -> Result<Option<AdmittedTicket>, AdmissionDenied>
    where
        S: CellRead + BlobStore + IdemRowStore + Lease,
    {
        let Some(front) = self.queues.get_mut(&pool).and_then(VecDeque::pop_front) else {
            return Ok(None);
        };
        let qkey = QuotaKey::from_request(&front.request);
        if let Some(u) = self.principal_usage.get_mut(&qkey) {
            u.queued = u.queued.saturating_sub(1);
        }
        let usage = self.pool_usage_mut(pool);
        usage.queued = usage.queued.saturating_sub(1);

        let age = now_ms.saturating_sub(front.enqueued_ms);
        self.metrics.queue_age_ms_sum = self.metrics.queue_age_ms_sum.saturating_add(age);
        if age > self.metrics.queue_age_ms_max {
            self.metrics.queue_age_ms_max = age;
        }
        self.metrics.dequeued_count += 1;

        self.admit(&front.request, now_ms, store).map(Some)
    }

    /// Record time-to-first-response (`first_response_ms - ticket.admitted_ms`) for an active ticket.
    pub fn record_first_response(&mut self, ticket: &mut AdmittedTicket, first_response_ms: u64) {
        if ticket.first_response_recorded {
            return;
        }
        ticket.first_response_recorded = true;
        if let Some(active) = self.active.get_mut(&ticket.ticket_id) {
            active.first_response_recorded = true;
        }
        let ttfr = first_response_ms.saturating_sub(ticket.admitted_ms);
        self.metrics.ttfr_ms_sum = self.metrics.ttfr_ms_sum.saturating_add(ttfr);
        if ttfr > self.metrics.ttfr_ms_max {
            self.metrics.ttfr_ms_max = ttfr;
        }
        self.metrics.first_response_count += 1;
    }

    /// Settle an admitted ticket's durable disposition (`Committed`, `Aborted`, or `Pending`)
    /// in `store` and release its admission permits and pool budgets.
    pub fn settle_and_release<S>(
        &mut self,
        ticket: &mut AdmittedTicket,
        disposition: ReservationDisposition,
        store: &mut S,
    ) -> Result<CellCommitRef, CellFault>
    where
        S: CellRead + Lease,
    {
        let rec = ReservationRecord {
            idem_key: ticket.idem_key,
            binding_digest: ticket.binding_digest,
            principal: ticket.principal,
            class: ticket.class,
            seq: 1,
            disposition,
        };
        let commit = self.ledger.record(store, &rec)?;
        self.release_ticket(ticket);
        Ok(commit)
    }

    /// Release all in-memory counters held by `ticket` (idempotent).
    pub fn release_ticket(&mut self, ticket: &mut AdmittedTicket) {
        if ticket.released {
            return;
        }
        ticket.released = true;
        let Some(active) = self.active.remove(&ticket.ticket_id) else {
            return;
        };
        let qkey = {
            #[cfg(feature = "mut-rt-quota-by-session")]
            {
                QuotaKey {
                    principal: active.principal,
                    session_override: Some((active.session, active.surface)),
                }
            }
            #[cfg(not(feature = "mut-rt-quota-by-session"))]
            {
                QuotaKey {
                    principal: active.principal,
                    session_override: None,
                }
            }
        };
        if let Some(u) = self.principal_usage.get_mut(&qkey) {
            u.inflight = u.inflight.saturating_sub(1);
        }
        if let Some(a) = self.agent_bulkhead_used.get_mut(&active.principal) {
            *a = a.saturating_sub(1);
        }
        if let Some(l) = self.lane_bulkhead_used.get_mut(&active.deployment_lane) {
            *l = l.saturating_sub(1);
        }
        let usage = self.pool_usage_mut(active.pool);
        usage.inflight = usage.inflight.saturating_sub(1);
        usage.input_bytes = usage.input_bytes.saturating_sub(active.input_bytes);
        usage.projected_output_bytes = usage
            .projected_output_bytes
            .saturating_sub(active.projected_output_bytes);
        usage.active_worlds = usage.active_worlds.saturating_sub(active.active_worlds);
        usage.retained_results = usage
            .retained_results
            .saturating_sub(active.retained_results);
        if active.pool == BudgetPool::Batch {
            self.sweep_workers_used = self.sweep_workers_used.saturating_sub(1);
        }
    }
}
