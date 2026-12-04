//! Spork supervision helpers (BD-0043.1; plan §33.4).
//!
//! - [`SessionSupervisor`]: `OneForOne` supervision for independent sessions — a
//!   panicking session never takes down its sibling sessions.
//! - [`CellWriterSupervisor`]: `RestForOne` supervision for a cell writer and
//!   its dependent projections:
//!   - restarting a writer restarts its dependent projections in order;
//!   - before reopening writes after any failure, the supervisor checks both
//!     the last committed anchor and that zero unresolved obligations remain;
//!   - escalating beyond `RestartConfig::max_restarts` transitions the cell
//!     into [`CellServiceMode::ReadOnlyDegraded`], continuing to serve verified
//!     reads against the last committed anchor while refusing writes with
//!     `RC-612` at the Cab boundary.

use core::fmt;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use asupersync::supervision::{
    ChildName, RestartConfig, RestartPolicy, SupervisionConfig, SupervisionStrategy,
};
use frr_core::ids::{AnchorRef, CellId};
use frr_core::refusal::RefusalCode;
use frr_core::time::witness::CommitAnchor;
use frr_store::{CellRead, CommittedPrefix, ReaderPin};

// ------------------------------------------------------------ One-for-one session supervisor

/// Current health state of one supervised session child.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionState {
    Running {
        restart_count: u32,
    },
    Stopped {
        restart_count: u32,
        last_fault: String,
    },
}

/// Outcome of executing one supervised session step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionStepOutcome<T> {
    Completed(T),
    RestartedAfterPanic {
        session: String,
        restart_count: u32,
        panic_message: String,
    },
    StoppedAfterPanic {
        session: String,
        restart_count: u32,
        panic_message: String,
    },
}

/// `OneForOne` Spork supervisor for independent sessions (§33.4).
#[derive(Debug)]
pub struct SessionSupervisor {
    config: SupervisionConfig,
    strategy: SupervisionStrategy,
    sessions: BTreeMap<String, (ChildName, SessionState)>,
}

impl SessionSupervisor {
    pub fn new(max_restarts: u32, window: Duration) -> Self {
        let config = SupervisionConfig::new(max_restarts, window)
            .with_restart_policy(RestartPolicy::OneForOne);
        let strategy = SupervisionStrategy::Restart(RestartConfig::new(max_restarts, window));
        Self {
            config,
            strategy,
            sessions: BTreeMap::new(),
        }
    }

    pub const fn policy(&self) -> RestartPolicy {
        self.config.restart_policy
    }

    pub const fn supervision_config(&self) -> &SupervisionConfig {
        &self.config
    }

    pub const fn strategy(&self) -> &SupervisionStrategy {
        &self.strategy
    }

    pub fn register_session(&mut self, name: impl Into<String>) {
        let key = name.into();
        let child = ChildName::new(key.as_str());
        self.sessions
            .insert(key, (child, SessionState::Running { restart_count: 0 }));
    }

    pub fn state(&self, name: &str) -> Option<&SessionState> {
        self.sessions.get(name).map(|(_, s)| s)
    }

    pub fn running_sessions(&self) -> Vec<&str> {
        self.sessions
            .iter()
            .filter_map(|(k, (_, s))| {
                matches!(s, SessionState::Running { .. }).then_some(k.as_str())
            })
            .collect()
    }

    /// Run one unit of work inside `session_name` with panic containment.
    /// Under `OneForOne`, a panic affects ONLY `session_name`; every sibling
    /// session remains untouched in `Running`.
    pub fn run_session_step<T, F>(
        &mut self,
        session_name: &str,
        work: F,
    ) -> Option<SessionStepOutcome<T>>
    where
        F: FnOnce() -> T,
    {
        if !matches!(self.state(session_name), Some(SessionState::Running { .. })) {
            return None;
        }
        match catch_unwind(AssertUnwindSafe(work)) {
            Ok(value) => Some(SessionStepOutcome::Completed(value)),
            Err(payload) => {
                let msg = panic_payload_message(payload.as_ref());
                let max_restarts = self.config.max_restarts;
                let entry = self.sessions.get_mut(session_name)?;
                let current_restarts = match entry.1 {
                    SessionState::Running { restart_count }
                    | SessionState::Stopped { restart_count, .. } => restart_count,
                };
                if current_restarts < max_restarts {
                    let next = current_restarts + 1;
                    entry.1 = SessionState::Running {
                        restart_count: next,
                    };
                    Some(SessionStepOutcome::RestartedAfterPanic {
                        session: session_name.to_string(),
                        restart_count: next,
                        panic_message: msg,
                    })
                } else {
                    entry.1 = SessionState::Stopped {
                        restart_count: current_restarts,
                        last_fault: msg.clone(),
                    };
                    Some(SessionStepOutcome::StoppedAfterPanic {
                        session: session_name.to_string(),
                        restart_count: current_restarts,
                        panic_message: msg,
                    })
                }
            }
        }
    }
}

fn panic_payload_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "session panicked".to_string()
    }
}

// ------------------------------------------------------------ Rest-for-one writer & projections supervisor

/// Service mode of a supervised cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellServiceMode {
    /// Normal operation: verified reads and admitted writes allowed when the
    /// write gate is open.
    Writable,
    /// Writer escalated beyond its restart budget: verified reads against the
    /// last committed anchor continue; every write is refused with `RC-612`.
    ReadOnlyDegraded,
}

/// Write gate state during writer restart recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteGate {
    Open,
    ClosedPendingAnchorCheck,
    ClosedEscalatedReadOnly,
}

/// Health state of one dependent projection child in the `RestForOne` tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionState {
    Running { generation: u32 },
    AwaitingWriterRecovery { generation: u32 },
    StoppedReadOnly { generation: u32 },
}

/// Evidence checked before reopening writes after a writer failure (BD-0043.1 Case 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnchorVerification {
    pub last_committed_anchor: CommitAnchor,
    pub anchor_verified: bool,
    pub unresolved_obligations: usize,
}

/// Outcome recorded when the supervised writer fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriterFailureOutcome {
    /// Within restart budget: writer and all dependent projections are taken
    /// down per `RestForOne`; writes remain closed until anchor verification.
    RestartScheduled {
        restart_count: u32,
        restarted_projections: Vec<String>,
    },
    /// Restart budget exhausted: escalated to read-only degraded service.
    EscalatedReadOnly {
        restart_count: u32,
        stopped_projections: Vec<String>,
    },
}

/// Error returned when restarting writes fails anchor/obligation verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestartGateError {
    EscalatedReadOnly,
    AnchorNotVerified,
    AnchorCellMismatch { expected: CellId, got: CellId },
    UnresolvedObligations { count: usize },
}

impl fmt::Display for RestartGateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EscalatedReadOnly => {
                f.write_str("writer escalated to ReadOnlyDegraded; cannot reopen writes")
            }
            Self::AnchorNotVerified => {
                f.write_str("last committed anchor has not been verified; writes remain closed")
            }
            Self::AnchorCellMismatch { expected, got } => {
                write!(
                    f,
                    "anchor cell mismatch: expected {expected:?}, got {got:?}"
                )
            }
            Self::UnresolvedObligations { count } => write!(
                f,
                "{count} unresolved obligation(s) remain; writes stay closed until drained"
            ),
        }
    }
}

impl std::error::Error for RestartGateError {}

/// Refusal returned when a write is attempted while the cell is degraded or
/// awaiting anchor verification (maps to `RC-612`, exit 4, retry after 1000 ms).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteRefusal {
    pub code: RefusalCode,
    pub retry_after_ms: u32,
    pub reason: &'static str,
}

impl fmt::Display for WriteRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "RC-{} (retry after {} ms): {}",
            self.code.raw(),
            self.retry_after_ms,
            self.reason
        )
    }
}

impl std::error::Error for WriteRefusal {}

fn rc_612() -> RefusalCode {
    RefusalCode::from_registered(612)
        .expect("RC-612 must remain registered in registries/refusals.toml")
}

/// `RestForOne` Spork supervisor for a cell writer and its ordered dependent
/// projections (§33.4, BD-0043.1 Cases 7 & 8).
#[derive(Debug)]
pub struct CellWriterSupervisor {
    cell: CellId,
    config: SupervisionConfig,
    writer_name: ChildName,
    projections: Vec<(ChildName, ProjectionState)>,
    last_committed_anchor: CommitAnchor,
    restart_count: u32,
    mode: CellServiceMode,
    write_gate: WriteGate,
}

impl CellWriterSupervisor {
    pub fn new(
        cell: CellId,
        initial_anchor: CommitAnchor,
        projection_names: &[&str],
        max_restarts: u32,
        window: Duration,
    ) -> Self {
        let config = SupervisionConfig::rest_for_one(max_restarts, window);
        let projections = projection_names
            .iter()
            .map(|n| {
                (
                    ChildName::new(*n),
                    ProjectionState::Running { generation: 1 },
                )
            })
            .collect();
        Self {
            cell,
            config,
            writer_name: ChildName::new("cell-writer"),
            projections,
            last_committed_anchor: initial_anchor,
            restart_count: 0,
            mode: CellServiceMode::Writable,
            write_gate: WriteGate::Open,
        }
    }

    pub const fn cell(&self) -> CellId {
        self.cell
    }

    pub const fn policy(&self) -> RestartPolicy {
        self.config.restart_policy
    }

    pub const fn supervision_config(&self) -> &SupervisionConfig {
        &self.config
    }

    pub fn writer_name(&self) -> &str {
        self.writer_name.as_str()
    }

    pub const fn mode(&self) -> CellServiceMode {
        self.mode
    }

    pub const fn write_gate(&self) -> WriteGate {
        self.write_gate
    }

    pub const fn last_committed_anchor(&self) -> CommitAnchor {
        self.last_committed_anchor
    }

    pub const fn restart_count(&self) -> u32 {
        self.restart_count
    }

    pub fn projection_states(&self) -> Vec<(&str, ProjectionState)> {
        self.projections
            .iter()
            .map(|(n, s)| (n.as_str(), *s))
            .collect()
    }

    /// Record a writer fault. Under `RestForOne`, every dependent projection
    /// ordered after the writer is torn down; writes close immediately. Once
    /// failures exceed `max_restarts`, the cell escalates to
    /// [`CellServiceMode::ReadOnlyDegraded`].
    pub fn record_writer_failure(&mut self, _fault_reason: &str) -> WriterFailureOutcome {
        if self.restart_count < self.config.max_restarts {
            self.restart_count += 1;
            self.write_gate = WriteGate::ClosedPendingAnchorCheck;
            let mut restarted = Vec::with_capacity(self.projections.len());
            for (name, state) in &mut self.projections {
                let next_gen = match *state {
                    ProjectionState::Running { generation }
                    | ProjectionState::AwaitingWriterRecovery { generation }
                    | ProjectionState::StoppedReadOnly { generation } => generation + 1,
                };
                *state = ProjectionState::AwaitingWriterRecovery {
                    generation: next_gen,
                };
                restarted.push(name.as_str().to_string());
            }
            WriterFailureOutcome::RestartScheduled {
                restart_count: self.restart_count,
                restarted_projections: restarted,
            }
        } else {
            self.mode = CellServiceMode::ReadOnlyDegraded;
            self.write_gate = WriteGate::ClosedEscalatedReadOnly;
            let mut stopped = Vec::with_capacity(self.projections.len());
            for (name, state) in &mut self.projections {
                let gen_now = match *state {
                    ProjectionState::Running { generation }
                    | ProjectionState::AwaitingWriterRecovery { generation }
                    | ProjectionState::StoppedReadOnly { generation } => generation,
                };
                *state = ProjectionState::StoppedReadOnly {
                    generation: gen_now,
                };
                stopped.push(name.as_str().to_string());
            }
            WriterFailureOutcome::EscalatedReadOnly {
                restart_count: self.restart_count,
                stopped_projections: stopped,
            }
        }
    }

    /// Reopen writes after a writer restart ONLY when the last committed anchor
    /// is verified and zero unresolved obligations remain (BD-0043.1 Case 8).
    pub fn complete_writer_restart(
        &mut self,
        verification: &AnchorVerification,
    ) -> Result<CommitAnchor, RestartGateError> {
        if self.mode == CellServiceMode::ReadOnlyDegraded {
            return Err(RestartGateError::EscalatedReadOnly);
        }

        #[cfg(not(feature = "mut-rt-restart-before-anchor-check"))]
        {
            if verification.last_committed_anchor.cell() != self.cell {
                return Err(RestartGateError::AnchorCellMismatch {
                    expected: self.cell,
                    got: verification.last_committed_anchor.cell(),
                });
            }
            if !verification.anchor_verified {
                return Err(RestartGateError::AnchorNotVerified);
            }
            if verification.unresolved_obligations > 0 {
                return Err(RestartGateError::UnresolvedObligations {
                    count: verification.unresolved_obligations,
                });
            }
        }
        #[cfg(feature = "mut-rt-restart-before-anchor-check")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-rt-restart-before-anchor-check (reopened writes before verifying anchor and unresolved obligations)"
            );
        }

        self.last_committed_anchor = verification.last_committed_anchor;
        self.write_gate = WriteGate::Open;
        for (_, state) in &mut self.projections {
            if let ProjectionState::AwaitingWriterRecovery { generation } = *state {
                *state = ProjectionState::Running { generation };
            }
        }
        Ok(self.last_committed_anchor)
    }

    /// Gate a mutating request. Returns `Ok(())` only when the cell is writable
    /// and the write gate is open; refuses with `RC-612` otherwise.
    pub fn admit_write(&self) -> Result<(), WriteRefusal> {
        match (self.mode, self.write_gate) {
            (CellServiceMode::Writable, WriteGate::Open) => Ok(()),
            (CellServiceMode::ReadOnlyDegraded, _) => Err(WriteRefusal {
                code: rc_612(),
                retry_after_ms: 1000,
                reason: "cell writer escalated; service is in ReadOnlyDegraded mode",
            }),
            (_, WriteGate::ClosedPendingAnchorCheck | WriteGate::ClosedEscalatedReadOnly) => {
                Err(WriteRefusal {
                    code: rc_612(),
                    retry_after_ms: 1000,
                    reason: "cell writer restarting; writes closed pending anchor and obligation check",
                })
            }
        }
    }

    /// Pin the last committed anchor in `store` in both `Writable` and
    /// `ReadOnlyDegraded` modes — an escalated writer never blinds verified reads.
    pub fn pin_verified_prefix<S: CellRead>(&self, store: &S) -> Option<ReaderPin> {
        let anchor_ref = AnchorRef::from_digest(self.last_committed_anchor.head().digest());
        let pin = store.pin(self.cell, anchor_ref)?;
        if pin.head() != self.last_committed_anchor.head() {
            return None;
        }
        Some(pin)
    }

    /// Serve a verified committed prefix read against `store` in both `Writable`
    /// and `ReadOnlyDegraded` modes, checking that the resolved prefix matches
    /// the supervisor's last committed anchor.
    pub fn read_verified_prefix<S: CellRead>(&self, store: &S) -> Option<CommittedPrefix> {
        let anchor_ref = AnchorRef::from_digest(self.last_committed_anchor.head().digest());
        let prefix = store.resolve(self.cell, anchor_ref)?;
        if prefix.head != self.last_committed_anchor.head() {
            return None;
        }
        Some(prefix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_supervisor_policy_is_one_for_one() {
        let sup = SessionSupervisor::new(2, Duration::from_secs(60));
        assert_eq!(sup.policy(), RestartPolicy::OneForOne);
    }
}
