//! Admitted world-job path: §33.3 verbatim types (`SweepLimits`, `WorldWork`,
//! `WorldSliceGrant`, `JobReceipt`, `WorldRunner`, `WorldAddr`,
//! `WorldSliceOutcome`), drained blocking dispatch (`spawn_blocking_drained`),
//! durable slice ledger on `frr-store`, and atomic byte-account transfer
//! (`BD-0043.3`; plan §33.3 item 7).

#[cfg(test)]
pub(crate) mod rt1_drain;

use core::fmt;
use core::num::NonZeroUsize;
use std::collections::BTreeMap;
use std::sync::Arc;

use asupersync::Cx;
use asupersync::cx::cap::HasSpawn;
use frr_core::Digest;
use frr_core::ids::{AnchorRef, CellCommitRef, CellId, IdemKey, SnapshotRef, WorldId};
use frr_core::refusal::{ExitCode, RefusalCode, row as refusal_row};
use frr_store::{
    BlobRef, BlobStore, CanonicalBatch, CellFault, CellRead, CellWrite, GENESIS_COMMIT_REF,
    InlineObject, Lease,
};

use crate::clock::DeadlineDuration;

const SLICE_LEDGER_WIRE_TAG: &[u8] = b"frr.rt.job.slice_ledger/1\0";
const SLICE_TX_KEY_TAG: &[u8] = b"frr.rt.job.slice_tx_key/1\0";

// ------------------------------------------------------------ Opaque references & §33.3 types

/// Canonical store commit reference used by [`JobReceipt::Complete`].
pub type CommitRef = CellCommitRef;

/// Opaque content-addressed audit reference for failed/draining job diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AuditRef(Digest);

impl AuditRef {
    pub const fn from_digest(digest: Digest) -> Self {
        Self(digest)
    }

    pub const fn digest(self) -> Digest {
        self.0
    }

    pub const fn to_bytes(self) -> [u8; 32] {
        self.0.to_bytes()
    }
}

/// Stable world address wrapper (§33.3 verbatim).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorldAddr(pub WorldId);

impl WorldAddr {
    pub const fn new(world_id: WorldId) -> Self {
        Self(world_id)
    }

    pub const fn world_id(self) -> WorldId {
        self.0
    }
}

/// Hard resource and slice limits for admitted sweeps (§33.3 verbatim fields; frozen by `BD-0165`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SweepLimits {
    pub active_worlds: NonZeroUsize,
    pub queued_worlds: usize,
    pub retained_results: usize,
    pub working_bytes: u64,
    pub events_per_world: u64,
    pub wall_limit_ms: u64,
}

/// Ballast admission grant authorizing one fenced slice of a logical run (§33.3 verbatim fields).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldSliceGrant {
    /// Logical run digest bound to principal, compartment, world, and input root.
    pub run: Digest,
    /// Fenced, strictly increasing slice generation within `run`.
    pub generation: u64,
    /// Only this verified checkpoint may spend the grant.
    pub resume: Option<SnapshotRef>,
    /// Upper bound on event attempts reserved for this slice.
    pub reserved_events: u64,
}

/// One admitted unit of world work (§33.3 verbatim fields).
///
/// `grant` is private Ballast admission state; the dispatcher strips it via
/// [`WorldWork::strip_grant`] before passing the stripped work to [`WorldRunner::run_slice`],
/// so Train Sheet never sees admission state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldWork {
    pub address: WorldAddr,
    pub input_root: Digest,
    pub resume: Option<SnapshotRef>,
    grant: Option<WorldSliceGrant>,
}

impl WorldWork {
    /// Construct admitted world work carrying its [`WorldSliceGrant`].
    pub const fn new(
        address: WorldAddr,
        input_root: Digest,
        resume: Option<SnapshotRef>,
        grant: WorldSliceGrant,
    ) -> Self {
        Self {
            address,
            input_root,
            resume,
            grant: Some(grant),
        }
    }

    /// Inspect the attached admission grant (returns `None` once stripped for Train Sheet).
    pub const fn grant(&self) -> Option<&WorldSliceGrant> {
        self.grant.as_ref()
    }

    /// Whether a [`WorldSliceGrant`] is currently attached.
    pub const fn has_grant(&self) -> bool {
        self.grant.is_some()
    }

    /// Strip `grant` before invoking [`WorldRunner::run_slice`] (BD-0043.3 test 8).
    ///
    /// Returns `(stripped_work, grant)` where `stripped_work.grant()` is `None`.
    pub fn strip_grant(mut self) -> Result<(Self, WorldSliceGrant), SliceJobError> {
        let grant = self.grant.take().ok_or(SliceJobError::MissingGrant)?;
        Ok((self, grant))
    }
}

/// Terminal or draining receipt returned for an admitted world job (§33.3 verbatim variants).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobReceipt {
    Complete {
        artifact: Digest,
        anchor: CommitRef,
    },
    Cancelled {
        last_safe_snapshot: Option<SnapshotRef>,
    },
    Failed {
        diagnostic: AuditRef,
    },
    Draining {
        audit: AuditRef,
    },
}

/// Validated refusal code guaranteed to be active in `registries/refusals.toml` (`BD-0043.3` test 9).
///
/// An unregistered code cannot be represented as a [`RegisteredRefusalCode`] or inside
/// [`WorldSliceOutcome::Failed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegisteredRefusalCode {
    code: RefusalCode,
    exit: Option<ExitCode>,
}

impl RegisteredRefusalCode {
    /// Construct only if `code` exists as an active row in `registries/refusals.toml`.
    pub fn new(code: RefusalCode) -> Result<Self, SliceJobError> {
        let entry = refusal_row(code).ok_or(SliceJobError::UnregisteredRefusalCode(code))?;
        Ok(Self {
            code,
            exit: entry.exit,
        })
    }

    pub const fn code(self) -> RefusalCode {
        self.code
    }

    pub const fn exit(self) -> Option<ExitCode> {
        self.exit
    }
}

/// Outcome returned by [`WorldRunner::run_slice`] (§33.3 verbatim variants).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldSliceOutcome {
    /// Event limit reached cleanly at a verified checkpoint.
    Yielded { events: u64, resume: SnapshotRef },
    /// `stop` returned `true`; drained cleanly at an event boundary.
    Stopped { events: u64, resume: SnapshotRef },
    /// World run finished completely and produced `output_root`.
    Finished { events: u64, output_root: Digest },
    /// World slice failed with a registered refusal code; `events: None` charges the full grant.
    Failed {
        code: RegisteredRefusalCode,
        events: Option<u64>,
    },
}

impl WorldSliceOutcome {
    /// Refuse an outcome claiming more attempts than this actual dispatch allowed.
    /// An unknown count remains indeterminate and must consume the whole grant.
    pub fn check_event_limit(&self, limit: u64) -> Result<(), SliceJobError> {
        let reported = match self {
            Self::Yielded { events, .. }
            | Self::Stopped { events, .. }
            | Self::Finished { events, .. } => Some(*events),
            Self::Failed { events, .. } => *events,
        };
        if let Some(reported) = reported.filter(|&events| events > limit) {
            return Err(SliceJobError::EventLimitExceeded { limit, reported });
        }
        Ok(())
    }

    /// Checked constructor for [`WorldSliceOutcome::Failed`]: refuses any unregistered
    /// [`RefusalCode`] at construction (`BD-0043.3` test 9).
    pub fn failed(code: RefusalCode, events: Option<u64>) -> Result<Self, SliceJobError> {
        Ok(Self::Failed {
            code: RegisteredRefusalCode::new(code)?,
            events,
        })
    }
}

/// Pure, caller-driven world slice execution boundary (§33.3 verbatim method signature).
///
/// The shell strips `WorldWork`'s grant before calling `run_slice` and passes ONLY
/// `event_limit` and a polled cancellation closure `stop` — never an `asupersync::Cx`.
pub trait WorldRunner {
    /// A tool which cannot poll for cancellation needs explicit offline admission.
    fn requires_offline(&self) -> bool {
        false
    }

    /// Tighten the next reservation at a decision boundary or before an
    /// expensive handler. The shell still enforces the smaller run remainder.
    fn slice_limit(&self, _world: WorldAddr, _resume: Option<SnapshotRef>) -> u64 {
        u64::MAX
    }

    fn run_slice(
        &self,
        work: WorldWork,
        event_limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome;
}

// ------------------------------------------------------------ Errors

/// Typed errors surfaced by the slice ledger, byte accounting, and dispatcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SliceJobError {
    MissingGrant,
    UnregisteredRefusalCode(RefusalCode),
    CheckpointMismatch {
        expected: Option<SnapshotRef>,
        supplied: Option<SnapshotRef>,
    },
    StaleGeneration {
        expected: u64,
        supplied: u64,
    },
    RunExhausted {
        run: Digest,
        remaining_events: u64,
    },
    RunAlreadyTerminal {
        run: Digest,
    },
    RunExpired {
        run: Digest,
    },
    ZeroQuantum,
    ReservationMismatch {
        expected: u64,
        supplied: u64,
    },
    EventLimitExceeded {
        limit: u64,
        reported: u64,
    },
    ByteAccountUnderflow {
        requested: u64,
        retained: u64,
    },
    WorkingBytesExceeded {
        requested: u64,
        used: u64,
        limit: u64,
    },
    RetainedBytesExceeded {
        requested: u64,
        used: u64,
        limit: u64,
    },
    StoreFault(String),
    BlockingDispatch(String),
}

impl fmt::Display for SliceJobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingGrant => f.write_str("WorldWork has no attached WorldSliceGrant"),
            Self::UnregisteredRefusalCode(c) => {
                write!(
                    f,
                    "refusal code {c} is not registered in registries/refusals.toml"
                )
            }
            Self::CheckpointMismatch { expected, supplied } => write!(
                f,
                "caller checkpoint {supplied:?} does not match grant resume {expected:?}"
            ),
            Self::StaleGeneration { expected, supplied } => write!(
                f,
                "stale slice generation {supplied} (current fenced generation is {expected})"
            ),
            Self::RunExhausted {
                run,
                remaining_events,
            } => write!(
                f,
                "run {run} exhausted (remaining_events={remaining_events})"
            ),
            Self::RunAlreadyTerminal { run } => {
                write!(f, "run {run} already reached terminal state")
            }
            Self::RunExpired { run } => write!(f, "run {run} exceeded fixed run expiry"),
            Self::ZeroQuantum => f.write_str("slice quantum must be > 0"),
            Self::ReservationMismatch { expected, supplied } => write!(
                f,
                "slice grant reserves {supplied} events but durable reservation is {expected}"
            ),
            Self::EventLimitExceeded { limit, reported } => write!(
                f,
                "world reported {reported} attempts beyond its dispatched limit {limit}"
            ),
            Self::ByteAccountUnderflow {
                requested,
                retained,
            } => write!(
                f,
                "cannot release {requested} retained bytes from an account holding {retained}"
            ),
            Self::WorkingBytesExceeded {
                requested,
                used,
                limit,
            } => write!(
                f,
                "working bytes cap exceeded: used={used} + requested={requested} > limit={limit}"
            ),
            Self::RetainedBytesExceeded {
                requested,
                used,
                limit,
            } => write!(
                f,
                "retained result bytes cap exceeded: used={used} + requested={requested} > limit={limit}"
            ),
            Self::StoreFault(msg) => write!(f, "slice ledger store fault: {msg}"),
            Self::BlockingDispatch(msg) => write!(f, "drained blocking dispatch fault: {msg}"),
        }
    }
}

impl std::error::Error for SliceJobError {}

// ------------------------------------------------------------ Atomic byte accounts (PO-RT-1)

/// Observed snapshot of working vs retained-result byte accounts (`BD-0043.3` test 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteAccountSnapshot {
    pub working_bytes: u64,
    pub retained_result_bytes: u64,
}

/// Hard byte accounting enforcing working-bytes retention through retirement and atomic
/// transfer into retained result bytes (`BD-0043.3` test 6; `PO-RT-1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteAccounts {
    working_bytes: u64,
    retained_result_bytes: u64,
    max_working_bytes: u64,
    max_retained_bytes: u64,
}

impl ByteAccounts {
    pub const fn new(max_working_bytes: u64, max_retained_bytes: u64) -> Self {
        Self {
            working_bytes: 0,
            retained_result_bytes: 0,
            max_working_bytes,
            max_retained_bytes,
        }
    }

    pub const fn snapshot(&self) -> ByteAccountSnapshot {
        ByteAccountSnapshot {
            working_bytes: self.working_bytes,
            retained_result_bytes: self.retained_result_bytes,
        }
    }

    /// Charge `bytes` to the working-bytes account before slice dispatch.
    pub fn reserve_working(
        &mut self,
        bytes: u64,
        observer: &mut dyn FnMut(ByteAccountSnapshot),
    ) -> Result<(), SliceJobError> {
        let next =
            self.working_bytes
                .checked_add(bytes)
                .ok_or(SliceJobError::WorkingBytesExceeded {
                    requested: bytes,
                    used: self.working_bytes,
                    limit: self.max_working_bytes,
                })?;
        if next > self.max_working_bytes {
            return Err(SliceJobError::WorkingBytesExceeded {
                requested: bytes,
                used: self.working_bytes,
                limit: self.max_working_bytes,
            });
        }
        self.working_bytes = next;
        observer(self.snapshot());
        Ok(())
    }

    /// Atomically transfer result bytes to `retained_result_bytes` before releasing
    /// `working_bytes` on retirement (`BD-0043.3` test 6).
    ///
    /// No observer ever sees an intermediate uncharged state where `working_bytes` has been
    /// released before `retained_result_bytes` is charged.
    pub fn transfer_to_retained(
        &mut self,
        release_working: u64,
        result_bytes: u64,
        observer: &mut dyn FnMut(ByteAccountSnapshot),
    ) -> Result<(), SliceJobError> {
        let next_retained = self.retained_result_bytes.checked_add(result_bytes).ok_or(
            SliceJobError::RetainedBytesExceeded {
                requested: result_bytes,
                used: self.retained_result_bytes,
                limit: self.max_retained_bytes,
            },
        )?;
        if next_retained > self.max_retained_bytes {
            return Err(SliceJobError::RetainedBytesExceeded {
                requested: result_bytes,
                used: self.retained_result_bytes,
                limit: self.max_retained_bytes,
            });
        }

        #[cfg(feature = "mut-rt-release-before-transfer")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-rt-release-before-transfer (releasing {release_working} working bytes BEFORE charging {result_bytes} retained bytes)"
            );
            self.working_bytes = self.working_bytes.saturating_sub(release_working);
            observer(self.snapshot());
            self.retained_result_bytes = next_retained;
            observer(self.snapshot());
            Ok(())
        }
        #[cfg(not(feature = "mut-rt-release-before-transfer"))]
        {
            // Charge retained result bytes and release working bytes in ONE atomic state update.
            self.retained_result_bytes = next_retained;
            self.working_bytes = self.working_bytes.saturating_sub(release_working);
            observer(self.snapshot());
            Ok(())
        }
    }

    /// Release a consumed or discarded result after its owner retires the buffer.
    /// An oversized release leaves the account unchanged.
    pub fn release_retained(
        &mut self,
        bytes: u64,
        observer: &mut dyn FnMut(ByteAccountSnapshot),
    ) -> Result<(), SliceJobError> {
        self.retained_result_bytes = self.retained_result_bytes.checked_sub(bytes).ok_or(
            SliceJobError::ByteAccountUnderflow {
                requested: bytes,
                retained: self.retained_result_bytes,
            },
        )?;
        observer(self.snapshot());
        Ok(())
    }

    /// Release working bytes on cancellation/failure with zero retained result bytes.
    pub fn release_working(
        &mut self,
        release_working: u64,
        observer: &mut dyn FnMut(ByteAccountSnapshot),
    ) {
        self.working_bytes = self.working_bytes.saturating_sub(release_working);
        observer(self.snapshot());
    }
}

// ------------------------------------------------------------ Durable slice ledger on frr-store

/// Durable state of a logical run in [`SliceLedger`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SliceRunStatus {
    /// Active reservation awaiting settlement for `generation`.
    Reserved {
        reserved_events: u64,
        resume: Option<SnapshotRef>,
    },
    /// Slice settled cleanly at `checkpoint`, ready for next generation.
    Checkpointed {
        checkpoint: SnapshotRef,
        last_consumed: u64,
    },
    /// Slice stopped (cancellation or monotonic wall expiry); checkpoint retained for separate continuation.
    Stopped {
        checkpoint: SnapshotRef,
        last_consumed: u64,
        wall_expired: bool,
    },
    /// Run completed with verified output digest.
    Finished {
        output_root: Digest,
        last_consumed: u64,
    },
    /// Run failed; `indeterminate` is `true` when `events == None` consumed the entire reservation.
    Failed {
        code: u16,
        consumed_events: u64,
        indeterminate: bool,
        retained_checkpoint: Option<SnapshotRef>,
    },
}

/// One durable record in the slice ledger (`frr-store` authority cell).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SliceLedgerRecord {
    pub run: Digest,
    pub seq: u64,
    pub generation: u64,
    pub remaining_events: u64,
    pub consumed_total: u64,
    pub run_expiry_ms: u64,
    pub status: SliceRunStatus,
}

impl SliceLedgerRecord {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(SLICE_LEDGER_WIRE_TAG.len() + 128);
        out.extend_from_slice(SLICE_LEDGER_WIRE_TAG);
        out.extend_from_slice(self.run.as_bytes());
        out.extend_from_slice(&self.seq.to_be_bytes());
        out.extend_from_slice(&self.generation.to_be_bytes());
        out.extend_from_slice(&self.remaining_events.to_be_bytes());
        out.extend_from_slice(&self.consumed_total.to_be_bytes());
        out.extend_from_slice(&self.run_expiry_ms.to_be_bytes());
        match &self.status {
            SliceRunStatus::Reserved {
                reserved_events,
                resume,
            } => {
                out.push(0);
                out.extend_from_slice(&reserved_events.to_be_bytes());
                encode_opt_snap(&mut out, *resume);
            }
            SliceRunStatus::Checkpointed {
                checkpoint,
                last_consumed,
            } => {
                out.push(1);
                out.extend_from_slice(&checkpoint.to_bytes());
                out.extend_from_slice(&last_consumed.to_be_bytes());
            }
            SliceRunStatus::Stopped {
                checkpoint,
                last_consumed,
                wall_expired,
            } => {
                out.push(2);
                out.extend_from_slice(&checkpoint.to_bytes());
                out.extend_from_slice(&last_consumed.to_be_bytes());
                out.push(u8::from(*wall_expired));
            }
            SliceRunStatus::Finished {
                output_root,
                last_consumed,
            } => {
                out.push(3);
                out.extend_from_slice(output_root.as_bytes());
                out.extend_from_slice(&last_consumed.to_be_bytes());
            }
            SliceRunStatus::Failed {
                code,
                consumed_events,
                indeterminate,
                retained_checkpoint,
            } => {
                out.push(4);
                out.extend_from_slice(&code.to_be_bytes());
                out.extend_from_slice(&consumed_events.to_be_bytes());
                out.push(u8::from(*indeterminate));
                encode_opt_snap(&mut out, *retained_checkpoint);
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if !bytes.starts_with(SLICE_LEDGER_WIRE_TAG) {
            return None;
        }
        let mut pos = SLICE_LEDGER_WIRE_TAG.len();
        let run = Digest::from_bytes(take_bytes(bytes, &mut pos, 32)?.try_into().ok()?);
        let seq = u64::from_be_bytes(take_bytes(bytes, &mut pos, 8)?.try_into().ok()?);
        let generation = u64::from_be_bytes(take_bytes(bytes, &mut pos, 8)?.try_into().ok()?);
        let remaining_events = u64::from_be_bytes(take_bytes(bytes, &mut pos, 8)?.try_into().ok()?);
        let consumed_total = u64::from_be_bytes(take_bytes(bytes, &mut pos, 8)?.try_into().ok()?);
        let run_expiry_ms = u64::from_be_bytes(take_bytes(bytes, &mut pos, 8)?.try_into().ok()?);
        let tag = take_bytes(bytes, &mut pos, 1)?[0];
        let status = match tag {
            0 => {
                let reserved_events =
                    u64::from_be_bytes(take_bytes(bytes, &mut pos, 8)?.try_into().ok()?);
                let resume = decode_opt_snap(bytes, &mut pos)?;
                SliceRunStatus::Reserved {
                    reserved_events,
                    resume,
                }
            }
            1 => {
                let cp_bytes: [u8; 32] = take_bytes(bytes, &mut pos, 32)?.try_into().ok()?;
                let checkpoint = SnapshotRef::from_bytes(&cp_bytes).ok()?;
                let last_consumed =
                    u64::from_be_bytes(take_bytes(bytes, &mut pos, 8)?.try_into().ok()?);
                SliceRunStatus::Checkpointed {
                    checkpoint,
                    last_consumed,
                }
            }
            2 => {
                let cp_bytes: [u8; 32] = take_bytes(bytes, &mut pos, 32)?.try_into().ok()?;
                let checkpoint = SnapshotRef::from_bytes(&cp_bytes).ok()?;
                let last_consumed =
                    u64::from_be_bytes(take_bytes(bytes, &mut pos, 8)?.try_into().ok()?);
                let wall_expired = take_bytes(bytes, &mut pos, 1)?[0] != 0;
                SliceRunStatus::Stopped {
                    checkpoint,
                    last_consumed,
                    wall_expired,
                }
            }
            3 => {
                let output_root =
                    Digest::from_bytes(take_bytes(bytes, &mut pos, 32)?.try_into().ok()?);
                let last_consumed =
                    u64::from_be_bytes(take_bytes(bytes, &mut pos, 8)?.try_into().ok()?);
                SliceRunStatus::Finished {
                    output_root,
                    last_consumed,
                }
            }
            4 => {
                let code = u16::from_be_bytes(take_bytes(bytes, &mut pos, 2)?.try_into().ok()?);
                let consumed_events =
                    u64::from_be_bytes(take_bytes(bytes, &mut pos, 8)?.try_into().ok()?);
                let indeterminate = take_bytes(bytes, &mut pos, 1)?[0] != 0;
                let retained_checkpoint = decode_opt_snap(bytes, &mut pos)?;
                SliceRunStatus::Failed {
                    code,
                    consumed_events,
                    indeterminate,
                    retained_checkpoint,
                }
            }
            _ => return None,
        };
        if pos != bytes.len() {
            return None;
        }
        Some(Self {
            run,
            seq,
            generation,
            remaining_events,
            consumed_total,
            run_expiry_ms,
            status,
        })
    }
}

fn take_bytes<'a>(bytes: &'a [u8], pos: &mut usize, n: usize) -> Option<&'a [u8]> {
    let end = pos.checked_add(n)?;
    let slice = bytes.get(*pos..end)?;
    *pos = end;
    Some(slice)
}

fn encode_opt_snap(out: &mut Vec<u8>, snap: Option<SnapshotRef>) {
    match snap {
        Some(s) => {
            out.push(1);
            out.extend_from_slice(&s.to_bytes());
        }
        None => out.push(0),
    }
}

fn decode_opt_snap(bytes: &[u8], pos: &mut usize) -> Option<Option<SnapshotRef>> {
    match take_bytes(bytes, pos, 1)?[0] {
        0 => Some(None),
        1 => {
            let b: [u8; 32] = take_bytes(bytes, pos, 32)?.try_into().ok()?;
            Some(Some(SnapshotRef::from_bytes(&b).ok()?))
        }
        _ => None,
    }
}

fn slice_tx_key(run: Digest, seq: u64) -> IdemKey {
    let mut buf = Vec::with_capacity(SLICE_TX_KEY_TAG.len() + 32 + 8);
    buf.extend_from_slice(SLICE_TX_KEY_TAG);
    buf.extend_from_slice(run.as_bytes());
    buf.extend_from_slice(&seq.to_be_bytes());
    IdemKey::from_digest(Digest::hash(&buf))
}

/// Parameters for reserving one slice (or slice group) in [`SliceLedger::reserve_slice`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReserveRequest {
    pub run: Digest,
    pub initial_cap: u64,
    pub requested_events: u64,
    pub caller_resume: Option<SnapshotRef>,
    pub now_monotonic_ms: u64,
    pub run_expiry_ms: u64,
}

/// Parameters for executing a single slice via [`SliceDispatcher::dispatch_slice`] or
/// [`SliceDispatcher::dispatch_slice_drained`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SliceDispatchConfig {
    pub quantum: u64,
    pub working_bytes: u64,
    pub result_bytes: u64,
}

/// Parameters for executing a contiguous multi-slice group via [`SliceDispatcher::run_slice_group`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SliceGroupRequest {
    pub run: Digest,
    pub address: WorldAddr,
    pub input_root: Digest,
    pub initial_resume: Option<SnapshotRef>,
    pub slice_quantum: u64,
    pub group_slices: usize,
    pub now_monotonic_ms: u64,
    pub run_expiry_ms: u64,
    pub working_bytes: u64,
    pub result_bytes: u64,
}

/// Durable slice ledger on `frr-store` (reserve, settle, fence, checkpoint publish).
#[derive(Debug, Clone)]
pub struct SliceLedger {
    cell: CellId,
    write_count: u64,
}

impl SliceLedger {
    pub const fn new(cell: CellId) -> Self {
        Self {
            cell,
            write_count: 0,
        }
    }

    pub const fn cell(&self) -> CellId {
        self.cell
    }

    /// Number of durable cell commits performed by this ledger instance (`BD-0043.3` test 7).
    pub const fn write_count(&self) -> u64 {
        self.write_count
    }

    fn persist<S>(
        &mut self,
        store: &mut S,
        rec: &SliceLedgerRecord,
    ) -> Result<CellCommitRef, SliceJobError>
    where
        S: CellRead + Lease,
    {
        let (mut writer, _epoch) = store
            .acquire(self.cell)
            .map_err(|e: CellFault| SliceJobError::StoreFault(format!("{e:?}")))?;
        let expected = store.head(self.cell);
        let bytes = rec.encode();
        let inline = InlineObject::new(bytes.clone());
        let rec_digest = inline.blob().digest();
        let batch = CanonicalBatch::new(vec![rec_digest])
            .with_inline(inline)
            .with_idem_payload(bytes, Vec::new());
        let write = CellWrite {
            expected,
            proposal: batch,
            key: slice_tx_key(rec.run, rec.seq),
        };
        let commit = writer
            .commit(write)
            .map_err(|e| SliceJobError::StoreFault(format!("{e:?}")))?;
        self.write_count += 1;
        Ok(commit)
    }

    /// Read every record in this dedicated ledger cell, refusing incomplete history.
    /// Only a genuine genesis head proves that no run has yet spent an allowance.
    pub fn try_load_all<S>(
        &self,
        store: &S,
    ) -> Result<BTreeMap<Digest, SliceLedgerRecord>, SliceJobError>
    where
        S: CellRead + BlobStore,
    {
        let head = store.head(self.cell);
        if head == GENESIS_COMMIT_REF {
            return Ok(BTreeMap::new());
        }
        let anchor = AnchorRef::from_digest(head.digest());
        let pin = store.pin(self.cell, anchor).ok_or_else(|| {
            SliceJobError::StoreFault("committed slice ledger cannot be pinned".into())
        })?;
        if pin.cell() != self.cell
            || pin.head() != head
            || pin.anchor() != anchor
            || pin.prefix().commits.is_empty()
        {
            return Err(SliceJobError::StoreFault(
                "slice ledger pin does not cover the committed head".into(),
            ));
        }
        let mut latest: BTreeMap<Digest, SliceLedgerRecord> = BTreeMap::new();
        let mut previous = GENESIS_COMMIT_REF;
        let mut sequence = 0u64;
        for commit in &pin.prefix().commits {
            if commit.cell != self.cell
                || Some(commit.seq) != sequence.checked_add(1)
                || commit.previous != previous.digest()
            {
                return Err(SliceJobError::StoreFault(
                    "slice ledger commit history is incomplete or out of order".into(),
                ));
            }
            previous = commit.commit_ref();
            sequence = commit.seq;
            if commit.object_roots.is_empty() {
                return Err(SliceJobError::StoreFault(
                    "slice ledger commit has no record".into(),
                ));
            }
            for &root in &commit.object_roots {
                let blob = BlobRef::from_content_hash(root);
                let bytes = pin.read_blob(&blob).ok_or_else(|| {
                    SliceJobError::StoreFault(format!("slice ledger record {blob} is unreadable"))
                })?;
                if BlobRef::for_bytes(&bytes) != blob {
                    return Err(SliceJobError::StoreFault(
                        "slice ledger record failed its content digest".into(),
                    ));
                }
                let rec = SliceLedgerRecord::decode(&bytes).ok_or_else(|| {
                    SliceJobError::StoreFault("committed slice ledger record is malformed".into())
                })?;
                let expected_seq = match latest.get(&rec.run) {
                    Some(prev) => prev.seq.checked_add(1),
                    None => Some(1),
                };
                if expected_seq != Some(rec.seq) {
                    return Err(SliceJobError::StoreFault(
                        "slice ledger history has a missing or repeated run sequence".into(),
                    ));
                }
                latest.insert(rec.run, rec);
            }
        }
        if previous != head {
            return Err(SliceJobError::StoreFault(
                "slice ledger history does not reach the committed head".into(),
            ));
        }
        Ok(latest)
    }

    /// Fallible recovery lookup. Admission must propagate an unreadable history.
    pub fn try_load_run<S>(
        &self,
        store: &S,
        run: Digest,
    ) -> Result<Option<SliceLedgerRecord>, SliceJobError>
    where
        S: CellRead + BlobStore,
    {
        Ok(self.try_load_all(store)?.remove(&run))
    }

    /// Compatibility diagnostic view; use [`Self::try_load_all`] for admission.
    /// An unreadable ledger produces an empty diagnostic view, never a new grant.
    pub fn load_all<S>(&self, store: &S) -> BTreeMap<Digest, SliceLedgerRecord>
    where
        S: CellRead + BlobStore,
    {
        self.try_load_all(store).unwrap_or_default()
    }

    /// Compatibility diagnostic lookup; admission uses [`Self::try_load_run`].
    pub fn load_run<S>(&self, store: &S, run: Digest) -> Option<SliceLedgerRecord>
    where
        S: CellRead + BlobStore,
    {
        self.try_load_run(store, run).ok().flatten()
    }

    fn active_reservation<S>(
        &self,
        store: &S,
        grant: &WorldSliceGrant,
    ) -> Result<SliceLedgerRecord, SliceJobError>
    where
        S: CellRead + BlobStore,
    {
        let record =
            self.try_load_run(store, grant.run)?
                .ok_or(SliceJobError::StaleGeneration {
                    expected: 0,
                    supplied: grant.generation,
                })?;
        let (reserved_events, resume) = match &record.status {
            SliceRunStatus::Reserved {
                reserved_events,
                resume,
            } if record.generation == grant.generation => (*reserved_events, *resume),
            _ => {
                return Err(SliceJobError::StaleGeneration {
                    expected: record.generation,
                    supplied: grant.generation,
                });
            }
        };
        if resume != grant.resume {
            return Err(SliceJobError::CheckpointMismatch {
                expected: resume,
                supplied: grant.resume,
            });
        }
        if reserved_events != grant.reserved_events {
            return Err(SliceJobError::ReservationMismatch {
                expected: reserved_events,
                supplied: grant.reserved_events,
            });
        }
        Ok(record)
    }

    /// Check the complete live durable grant before executing any world work.
    /// The coordinator must retain exclusive ownership through dispatch and retirement.
    pub fn validate_grant<S>(&self, store: &S, grant: &WorldSliceGrant) -> Result<(), SliceJobError>
    where
        S: CellRead + BlobStore,
    {
        self.active_reservation(store, grant).map(|_| ())
    }

    /// Durably reserve a slice (or slice group) against `run`'s remaining event allowance
    /// BEFORE dispatch (`BD-0043.3` test 1).
    ///
    /// Reserves `min(requested_events, remaining_events)`, enforces fixed `run_expiry_ms`,
    /// checks caller-supplied checkpoint matches the run's verified resume point, and returns
    /// the fenced [`WorldSliceGrant`].
    pub fn reserve_slice<S>(
        &mut self,
        store: &mut S,
        req: ReserveRequest,
    ) -> Result<(WorldSliceGrant, CellCommitRef), SliceJobError>
    where
        S: CellRead + BlobStore + Lease,
    {
        let ReserveRequest {
            run,
            initial_cap,
            requested_events,
            caller_resume,
            now_monotonic_ms,
            run_expiry_ms,
        } = req;
        if requested_events == 0 {
            return Err(SliceJobError::ZeroQuantum);
        }
        if now_monotonic_ms >= run_expiry_ms {
            return Err(SliceJobError::RunExpired { run });
        }

        let prev = self.try_load_run(store, run)?;
        let (next_seq, next_gen, remaining, consumed_total, expected_resume, expiry) = match prev {
            None => (1u64, 1u64, initial_cap, 0u64, None, run_expiry_ms),
            Some(rec) => {
                if now_monotonic_ms >= rec.run_expiry_ms {
                    return Err(SliceJobError::RunExpired { run });
                }
                match rec.status {
                    SliceRunStatus::Finished { .. } => {
                        return Err(SliceJobError::RunAlreadyTerminal { run });
                    }
                    SliceRunStatus::Reserved {
                        reserved_events,
                        resume,
                    } => {
                        // Recovery from an unsettled reservation consumes the indeterminate
                        // reservation in full before continuing from the verified checkpoint.
                        let post_rem = rec.remaining_events.saturating_sub(reserved_events);
                        let post_consumed = rec.consumed_total.saturating_add(reserved_events);
                        (
                            rec.seq + 1,
                            rec.generation + 1,
                            post_rem,
                            post_consumed,
                            resume,
                            rec.run_expiry_ms,
                        )
                    }
                    SliceRunStatus::Checkpointed { checkpoint, .. }
                    | SliceRunStatus::Stopped { checkpoint, .. } => (
                        rec.seq + 1,
                        rec.generation + 1,
                        rec.remaining_events,
                        rec.consumed_total,
                        Some(checkpoint),
                        rec.run_expiry_ms,
                    ),
                    SliceRunStatus::Failed {
                        retained_checkpoint,
                        ..
                    } => (
                        rec.seq + 1,
                        rec.generation + 1,
                        rec.remaining_events,
                        rec.consumed_total,
                        retained_checkpoint,
                        rec.run_expiry_ms,
                    ),
                }
            }
        };

        if caller_resume != expected_resume {
            return Err(SliceJobError::CheckpointMismatch {
                expected: expected_resume,
                supplied: caller_resume,
            });
        }
        if remaining == 0 {
            return Err(SliceJobError::RunExhausted {
                run,
                remaining_events: 0,
            });
        }

        let reserved = requested_events.min(remaining);
        let record = SliceLedgerRecord {
            run,
            seq: next_seq,
            generation: next_gen,
            remaining_events: remaining,
            consumed_total,
            run_expiry_ms: expiry,
            status: SliceRunStatus::Reserved {
                reserved_events: reserved,
                resume: expected_resume,
            },
        };
        let commit = self.persist(store, &record)?;
        let grant = WorldSliceGrant {
            run,
            generation: next_gen,
            resume: expected_resume,
            reserved_events: reserved,
        };
        Ok((grant, commit))
    }

    /// Atomically settle an active slice reservation, publish its checkpoint or terminal
    /// disposition, and fence the slice generation (`BD-0043.3` tests 2, 3, 4, 5).
    ///
    /// Rejects any stale generation or checkpoint mismatch so a stale slice return can never
    /// spend a second grant.
    pub fn settle_slice<S>(
        &mut self,
        store: &mut S,
        grant: &WorldSliceGrant,
        outcome: &WorldSliceOutcome,
        wall_expired: bool,
    ) -> Result<(SliceLedgerRecord, JobReceipt, CellCommitRef), SliceJobError>
    where
        S: CellRead + BlobStore + Lease,
    {
        let current = self.active_reservation(store, grant)?;
        let (reserved_events, expected_resume) = match current.status {
            SliceRunStatus::Reserved {
                reserved_events,
                resume,
            } => (reserved_events, resume),
            _ => unreachable!("active_reservation checked the durable state"),
        };
        // An invalid attempt count cannot publish a successful output or a trusted
        // checkpoint. Fence the slice and conservatively charge the full grant.
        let outcome_error = outcome.check_event_limit(reserved_events).err();
        let indeterminate;
        let outcome = if outcome_error.is_some() {
            indeterminate = WorldSliceOutcome::failed(RefusalCode::RC_610, None)?;
            &indeterminate
        } else {
            outcome
        };

        let (consumed, status) = match outcome {
            WorldSliceOutcome::Yielded { events, resume } => {
                let charged = *events;
                (
                    charged,
                    SliceRunStatus::Checkpointed {
                        checkpoint: *resume,
                        last_consumed: charged,
                    },
                )
            }
            WorldSliceOutcome::Stopped { events, resume } => {
                let charged = *events;
                (
                    charged,
                    SliceRunStatus::Stopped {
                        checkpoint: *resume,
                        last_consumed: charged,
                        wall_expired,
                    },
                )
            }
            WorldSliceOutcome::Finished {
                events,
                output_root,
            } => {
                let charged = *events;
                (
                    charged,
                    SliceRunStatus::Finished {
                        output_root: *output_root,
                        last_consumed: charged,
                    },
                )
            }
            WorldSliceOutcome::Failed { code, events } => {
                let (charged, indeterminate) = match *events {
                    Some(n) => (n, false),
                    None => (reserved_events, true),
                };
                (
                    charged,
                    SliceRunStatus::Failed {
                        code: code.code().raw(),
                        consumed_events: charged,
                        indeterminate,
                        retained_checkpoint: expected_resume,
                    },
                )
            }
        };

        let next_remaining = current.remaining_events.saturating_sub(consumed);
        let next_consumed = current.consumed_total.saturating_add(consumed);
        // Generation advances past the settled slice so any late return of `grant.generation`
        // is fenced out.
        let settled = SliceLedgerRecord {
            run: grant.run,
            seq: current.seq + 1,
            generation: current.generation,
            remaining_events: next_remaining,
            consumed_total: next_consumed,
            run_expiry_ms: current.run_expiry_ms,
            status: status.clone(),
        };
        let commit = self.persist(store, &settled)?;

        let receipt = match status {
            SliceRunStatus::Finished { output_root, .. } => JobReceipt::Complete {
                artifact: output_root,
                anchor: commit,
            },
            SliceRunStatus::Checkpointed { checkpoint, .. }
            | SliceRunStatus::Stopped { checkpoint, .. } => JobReceipt::Cancelled {
                last_safe_snapshot: Some(checkpoint),
            },
            SliceRunStatus::Failed { .. } => {
                let audit = AuditRef::from_digest(Digest::hash(&settled.encode()));
                JobReceipt::Failed { diagnostic: audit }
            }
            SliceRunStatus::Reserved { .. } => {
                let audit = AuditRef::from_digest(Digest::hash(&settled.encode()));
                JobReceipt::Draining { audit }
            }
        };

        if let Some(error) = outcome_error {
            return Err(error);
        }
        Ok((settled, receipt, commit))
    }
}

// ------------------------------------------------------------ Dispatcher & slice-group runner

/// Outcome of dispatching one admitted slice or slice group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DispatchReport {
    pub grant: WorldSliceGrant,
    pub outcome: WorldSliceOutcome,
    pub settled: SliceLedgerRecord,
    pub receipt: JobReceipt,
    pub slices_executed: usize,
    pub ledger_writes: u64,
}

/// Dispatcher coordinating durable reservation, grant stripping, working/retained byte
/// accounting, monotonic wall-allowance enforcement, and drained blocking execution.
#[derive(Debug)]
pub struct SliceDispatcher {
    limits: SweepLimits,
    ledger: SliceLedger,
    bytes: ByteAccounts,
}

impl SliceDispatcher {
    pub fn new(limits: SweepLimits, ledger_cell: CellId, max_retained_bytes: u64) -> Self {
        Self {
            limits,
            ledger: SliceLedger::new(ledger_cell),
            bytes: ByteAccounts::new(limits.working_bytes, max_retained_bytes),
        }
    }

    pub const fn limits(&self) -> SweepLimits {
        self.limits
    }

    pub const fn ledger(&self) -> &SliceLedger {
        &self.ledger
    }

    pub const fn byte_accounts(&self) -> &ByteAccounts {
        &self.bytes
    }

    /// Execute one admitted slice synchronously with explicit monotonic wall clock and
    /// byte-account observer (reserves durably before dispatch, strips `WorldWork.grant`,
    /// settles and fences on retirement, and transfers bytes atomically).
    pub fn dispatch_slice<S, R, W, B>(
        &mut self,
        store: &mut S,
        runner: &R,
        work: WorldWork,
        cfg: SliceDispatchConfig,
        mut wall_elapsed: W,
        mut byte_observer: B,
    ) -> Result<DispatchReport, SliceJobError>
    where
        S: CellRead + BlobStore + Lease,
        R: WorldRunner,
        W: FnMut() -> DeadlineDuration,
        B: FnMut(ByteAccountSnapshot),
    {
        let SliceDispatchConfig {
            quantum,
            working_bytes,
            result_bytes,
        } = cfg;
        if quantum == 0 {
            return Err(SliceJobError::ZeroQuantum);
        }
        let (stripped, grant) = work.strip_grant()?;
        if stripped.resume != grant.resume {
            return Err(SliceJobError::CheckpointMismatch {
                expected: grant.resume,
                supplied: stripped.resume,
            });
        }

        self.ledger.validate_grant(store, &grant)?;

        // Charge working bytes before dispatch; held until retirement.
        self.bytes
            .reserve_working(working_bytes, &mut byte_observer)?;

        let event_limit = quantum.min(grant.reserved_events);
        let wall_limit = DeadlineDuration::from_millis(self.limits.wall_limit_ms);
        let mut wall_expired = false;
        let mut stop = || {
            if wall_elapsed() >= wall_limit {
                wall_expired = true;
                true
            } else {
                false
            }
        };

        let outcome = runner.run_slice(stripped, event_limit, &mut stop);
        let outcome_error = outcome.check_event_limit(event_limit).err();
        let outcome = if outcome_error.is_some() {
            WorldSliceOutcome::failed(RefusalCode::RC_610, None)?
        } else {
            outcome
        };
        let (settled, receipt, _) =
            match self
                .ledger
                .settle_slice(store, &grant, &outcome, wall_expired)
            {
                Ok(res) => res,
                Err(err) => {
                    self.bytes
                        .release_working(working_bytes, &mut byte_observer);
                    return Err(err);
                }
            };

        // Transfer result bytes atomically before releasing working-byte charge.
        match &outcome {
            WorldSliceOutcome::Finished { .. } => {
                self.bytes
                    .transfer_to_retained(working_bytes, result_bytes, &mut byte_observer)?;
            }
            _ => {
                self.bytes
                    .release_working(working_bytes, &mut byte_observer);
            }
        }

        if let Some(error) = outcome_error {
            return Err(error);
        }
        Ok(DispatchReport {
            grant,
            outcome,
            settled,
            receipt,
            slices_executed: 1,
            ledger_writes: self.ledger.write_count(),
        })
    }

    /// Execute a multi-slice group (e.g. 5 slices of 10,000 events) under ONE slice-group
    /// reservation before slice 1 and ONE atomic settlement on group end (`BD-0043.3` test 7;
    /// §33.3 item 7: persist once per admitted slice or slice group, never once per event).
    pub fn run_slice_group<S, R, W>(
        &mut self,
        store: &mut S,
        runner: &R,
        req: SliceGroupRequest,
        mut wall_elapsed: W,
    ) -> Result<DispatchReport, SliceJobError>
    where
        S: CellRead + BlobStore + Lease,
        R: WorldRunner,
        W: FnMut() -> DeadlineDuration,
    {
        let SliceGroupRequest {
            run,
            address,
            input_root,
            initial_resume,
            slice_quantum,
            group_slices,
            now_monotonic_ms,
            run_expiry_ms,
            working_bytes,
            result_bytes,
        } = req;
        if slice_quantum == 0 || group_slices == 0 {
            return Err(SliceJobError::ZeroQuantum);
        }
        let requested_group_events = slice_quantum.saturating_mul(group_slices as u64);
        let (grant, _) = self.ledger.reserve_slice(
            store,
            ReserveRequest {
                run,
                initial_cap: self.limits.events_per_world,
                requested_events: requested_group_events,
                caller_resume: initial_resume,
                now_monotonic_ms,
                run_expiry_ms,
            },
        )?;

        let mut noop_observer = |_: ByteAccountSnapshot| {};
        self.bytes
            .reserve_working(working_bytes, &mut noop_observer)?;

        let wall_limit = DeadlineDuration::from_millis(self.limits.wall_limit_ms);
        let mut remaining_in_grant = grant.reserved_events;
        let mut cur_resume = grant.resume;
        let mut total_events = 0u64;
        let mut slices_executed = 0usize;
        let mut wall_expired = false;
        let mut final_outcome: Option<WorldSliceOutcome> = None;
        let mut outcome_error = None;

        for _ in 0..group_slices {
            if remaining_in_grant == 0 {
                break;
            }
            let this_limit = slice_quantum.min(remaining_in_grant);
            let work = WorldWork::new(address, input_root, cur_resume, grant);
            let (stripped, _) = work.strip_grant()?;
            let mut stop = || {
                if wall_elapsed() >= wall_limit {
                    wall_expired = true;
                    true
                } else {
                    false
                }
            };
            let out = runner.run_slice(stripped, this_limit, &mut stop);
            slices_executed += 1;
            if let Err(error) = out.check_event_limit(this_limit) {
                outcome_error = Some(error);
                final_outcome = Some(WorldSliceOutcome::failed(RefusalCode::RC_610, None)?);
                break;
            }
            match out {
                WorldSliceOutcome::Yielded { events, resume } => {
                    total_events = total_events.saturating_add(events);
                    remaining_in_grant = remaining_in_grant.saturating_sub(events);
                    cur_resume = Some(resume);
                    final_outcome = Some(WorldSliceOutcome::Yielded {
                        events: total_events,
                        resume,
                    });
                }
                WorldSliceOutcome::Stopped { events, resume } => {
                    total_events = total_events.saturating_add(events);
                    final_outcome = Some(WorldSliceOutcome::Stopped {
                        events: total_events,
                        resume,
                    });
                    break;
                }
                WorldSliceOutcome::Finished {
                    events,
                    output_root,
                } => {
                    total_events = total_events.saturating_add(events);
                    final_outcome = Some(WorldSliceOutcome::Finished {
                        events: total_events,
                        output_root,
                    });
                    break;
                }
                WorldSliceOutcome::Failed { code, events } => {
                    let aggregate = events.map(|e| total_events.saturating_add(e));
                    final_outcome = Some(WorldSliceOutcome::Failed {
                        code,
                        events: aggregate,
                    });
                    break;
                }
            }
        }

        let outcome = final_outcome.unwrap_or(WorldSliceOutcome::Stopped {
            events: total_events,
            resume: cur_resume.unwrap_or_else(|| SnapshotRef::from_digest(input_root)),
        });

        let (settled, receipt, _) =
            match self
                .ledger
                .settle_slice(store, &grant, &outcome, wall_expired)
            {
                Ok(res) => res,
                Err(err) => {
                    self.bytes
                        .release_working(working_bytes, &mut noop_observer);
                    return Err(err);
                }
            };

        match &outcome {
            WorldSliceOutcome::Finished { .. } => {
                self.bytes
                    .transfer_to_retained(working_bytes, result_bytes, &mut noop_observer)?;
            }
            _ => {
                self.bytes
                    .release_working(working_bytes, &mut noop_observer);
            }
        }

        if let Some(error) = outcome_error {
            return Err(error);
        }
        Ok(DispatchReport {
            grant,
            outcome,
            settled,
            receipt,
            slices_executed,
            ledger_writes: self.ledger.write_count(),
        })
    }

    /// Submit one admitted world slice onto `asupersync 0.7.0`'s drained blocking pool
    /// (`Cx::spawn_blocking_drained`), holding working bytes through actual retirement
    /// (`handle.join().await`), never passing `Cx` into `runner`, and settling durably
    /// on retirement (§33.2 & §33.3).
    pub async fn dispatch_slice_drained<Caps, S, R>(
        &mut self,
        cx: &Cx<Caps>,
        store: &mut S,
        runner: Arc<R>,
        work: WorldWork,
        cfg: SliceDispatchConfig,
    ) -> Result<DispatchReport, SliceJobError>
    where
        Caps: HasSpawn + Send + Sync + 'static,
        S: CellRead + BlobStore + Lease,
        R: WorldRunner + Send + Sync + 'static,
    {
        let SliceDispatchConfig {
            quantum,
            working_bytes,
            result_bytes,
        } = cfg;
        if quantum == 0 {
            return Err(SliceJobError::ZeroQuantum);
        }
        let (stripped, grant) = work.strip_grant()?;
        if stripped.resume != grant.resume {
            return Err(SliceJobError::CheckpointMismatch {
                expected: grant.resume,
                supplied: stripped.resume,
            });
        }
        self.ledger.validate_grant(store, &grant)?;
        let mut noop = |_: ByteAccountSnapshot| {};
        self.bytes.reserve_working(working_bytes, &mut noop)?;

        let event_limit = quantum.min(grant.reserved_events);
        let mut handle = cx
            .spawn_blocking_drained(move |child_cx| {
                let mut stop = || child_cx.is_cancel_requested();
                runner.run_slice(stripped, event_limit, &mut stop)
            })
            .map_err(|e| {
                self.bytes.release_working(working_bytes, &mut noop);
                SliceJobError::BlockingDispatch(format!("{e:?}"))
            })?;

        let outcome = handle.join().await.map_err(|e| {
            self.bytes.release_working(working_bytes, &mut noop);
            SliceJobError::BlockingDispatch(format!("{e:?}"))
        })?;

        let outcome_error = outcome.check_event_limit(event_limit).err();
        let outcome = if outcome_error.is_some() {
            WorldSliceOutcome::failed(RefusalCode::RC_610, None)?
        } else {
            outcome
        };
        let (settled, receipt, _) = match self.ledger.settle_slice(store, &grant, &outcome, false) {
            Ok(res) => res,
            Err(err) => {
                self.bytes.release_working(working_bytes, &mut noop);
                return Err(err);
            }
        };

        match &outcome {
            WorldSliceOutcome::Finished { .. } => {
                self.bytes
                    .transfer_to_retained(working_bytes, result_bytes, &mut noop)?;
            }
            _ => {
                self.bytes.release_working(working_bytes, &mut noop);
            }
        }

        if let Some(error) = outcome_error {
            return Err(error);
        }
        Ok(DispatchReport {
            grant,
            outcome,
            settled,
            receipt,
            slices_executed: 1,
            ledger_writes: self.ledger.write_count(),
        })
    }
}
