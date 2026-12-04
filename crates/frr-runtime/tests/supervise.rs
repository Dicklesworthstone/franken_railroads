//! BD-0043.1 (`frr-wiw.1.1`) Spork supervision tests (Cases 6, 7, 8):
//! - Case 6: `supervise_one_for_one`
//! - Case 7: `supervise_rest_for_one_degraded`
//! - Case 8: `scope_restart_checks_anchor`

use std::time::Duration;

use frr_core::Digest;
use frr_core::ids::{CellCommitRef, CellId};
use frr_core::time::witness::CommitAnchor;
use frr_runtime::supervise::{
    AnchorVerification, CellServiceMode, CellWriterSupervisor, ProjectionState, RestartGateError,
    SessionState, SessionStepOutcome, SessionSupervisor, WriteGate, WriterFailureOutcome,
};
use frr_store::memory::MemoryStore;
use frr_store::{CanonicalBatch, CellWrite, GENESIS_COMMIT_REF, IdempotencyKey, Lease};

/// Case 6: under `OneForOne`, a panicking session is contained and restarted
/// (or stopped on budget exhaustion) while all sibling sessions keep running.
#[test]
fn supervise_one_for_one() {
    let mut sup = SessionSupervisor::new(1, Duration::from_secs(60));
    sup.register_session("session-a");
    sup.register_session("session-b");
    sup.register_session("session-c");

    // session-b panics; siblings session-a and session-c remain Running.
    let panic_out = sup
        .run_session_step::<u32, _>("session-b", || panic!("simulated actor fault"))
        .expect("session-b registered");
    eprintln!("supervise_one_for_one (first panic): {panic_out:?}");
    assert!(matches!(
        panic_out,
        SessionStepOutcome::RestartedAfterPanic {
            restart_count: 1,
            ..
        }
    ));
    assert_eq!(
        sup.state("session-a"),
        Some(&SessionState::Running { restart_count: 0 })
    );
    assert_eq!(
        sup.state("session-c"),
        Some(&SessionState::Running { restart_count: 0 })
    );

    // Sibling sessions continue serving normal steps uninterrupted.
    let a_res = sup.run_session_step("session-a", || 101u32);
    let c_res = sup.run_session_step("session-c", || 303u32);
    assert_eq!(a_res, Some(SessionStepOutcome::Completed(101)));
    assert_eq!(c_res, Some(SessionStepOutcome::Completed(303)));

    // Second panic in session-b exhausts its restart budget and stops ONLY session-b.
    let stop_out = sup
        .run_session_step::<u32, _>("session-b", || panic!("second fault"))
        .expect("session-b still active before budget exhaustion");
    assert!(matches!(
        stop_out,
        SessionStepOutcome::StoppedAfterPanic { .. }
    ));
    assert_eq!(sup.running_sessions(), vec!["session-a", "session-c"]);
}

/// Case 7: under `RestForOne`, a failing writer restarts its dependent
/// projections; after escalation, the cell enters `ReadOnlyDegraded`, serving
/// verified reads against `MemoryStore` while refusing writes with `RC-612`.
#[test]
fn supervise_rest_for_one_degraded() {
    let cell = CellId::from_digest(Digest::hash(b"bd0043.1-supervise-cell"));
    let mut store = MemoryStore::new();
    let (mut writer, _epoch) = store.acquire(cell).expect("acquire cell lease");
    let rec = Digest::hash(b"committed-record-1");
    let head = writer
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![rec]),
            key: IdempotencyKey::from_digest(Digest::hash(b"idem-1")),
        })
        .expect("commit initial batch");
    let anchor = CommitAnchor::new(cell, head, 1);

    let mut sup = CellWriterSupervisor::new(
        cell,
        anchor,
        &["proj-density", "proj-kpi"],
        1,
        Duration::from_secs(60),
    );
    assert_eq!(sup.mode(), CellServiceMode::Writable);
    assert!(sup.admit_write().is_ok());

    // First failure: within restart budget -> RestForOne takes down dependent projections.
    let first = sup.record_writer_failure("transient io timeout");
    eprintln!("supervise_rest_for_one_degraded (first failure): {first:?}");
    assert_eq!(
        first,
        WriterFailureOutcome::RestartScheduled {
            restart_count: 1,
            restarted_projections: vec!["proj-density".into(), "proj-kpi".into()],
        }
    );
    assert_eq!(sup.write_gate(), WriteGate::ClosedPendingAnchorCheck);
    for (_, st) in sup.projection_states() {
        assert_eq!(
            st,
            ProjectionState::AwaitingWriterRecovery { generation: 2 }
        );
    }

    // Complete recovery with verified anchor + 0 unresolved obligations -> projections resume.
    sup.complete_writer_restart(&AnchorVerification {
        last_committed_anchor: anchor,
        anchor_verified: true,
        unresolved_obligations: 0,
    })
    .expect("verified anchor reopens writes");
    assert_eq!(sup.write_gate(), WriteGate::Open);
    for (_, st) in sup.projection_states() {
        assert_eq!(st, ProjectionState::Running { generation: 2 });
    }

    // Second failure exceeds max_restarts=1 -> escalates to ReadOnlyDegraded.
    let escalated = sup.record_writer_failure("persistent disk fault");
    eprintln!("supervise_rest_for_one_degraded (escalation): {escalated:?}");
    assert_eq!(
        escalated,
        WriterFailureOutcome::EscalatedReadOnly {
            restart_count: 1,
            stopped_projections: vec!["proj-density".into(), "proj-kpi".into()],
        }
    );
    assert_eq!(sup.mode(), CellServiceMode::ReadOnlyDegraded);

    // Verified reads against the last committed anchor STILL SUCCEED!
    let prefix = sup
        .read_verified_prefix(&store)
        .expect("degraded cell must continue serving verified reads");
    assert_eq!(prefix.head, head);
    assert_eq!(prefix.commits.len(), 1);
    let pin = sup
        .pin_verified_prefix(&store)
        .expect("degraded cell must still issue verified reader pins");
    assert_eq!(pin.head(), head);

    // Mutating writes are REFUSED with RC-612 (exit 4, retry after 1000 ms).
    let refusal = sup
        .admit_write()
        .expect_err("escalated cell must refuse writes with RC-612");
    eprintln!("supervise_rest_for_one_degraded (write refusal): {refusal}");
    assert_eq!(refusal.code.raw(), 612);
    assert_eq!(refusal.retry_after_ms, 1000);
}

/// Case 8: restarting a writer with unresolved obligations or an unverified
/// anchor keeps writes closed until BOTH checks succeed (kills
/// `mut-rt-restart-before-anchor-check`).
#[test]
fn scope_restart_checks_anchor() {
    let cell = CellId::from_digest(Digest::hash(b"bd0043.1-anchor-cell"));
    let head = CellCommitRef::from_digest(Digest::hash(b"head-commit-1"));
    let anchor = CommitAnchor::new(cell, head, 4);

    let mut sup =
        CellWriterSupervisor::new(cell, anchor, &["proj-audit"], 2, Duration::from_secs(60));
    let _ = sup.record_writer_failure("writer crash");
    assert_eq!(sup.write_gate(), WriteGate::ClosedPendingAnchorCheck);

    // Unresolved obligations > 0 -> MUST refuse restart and keep writes closed.
    let unresolved = sup.complete_writer_restart(&AnchorVerification {
        last_committed_anchor: anchor,
        anchor_verified: true,
        unresolved_obligations: 3,
    });
    eprintln!("scope_restart_checks_anchor (unresolved): {unresolved:?}");
    assert_eq!(
        unresolved,
        Err(RestartGateError::UnresolvedObligations { count: 3 })
    );
    assert_eq!(sup.write_gate(), WriteGate::ClosedPendingAnchorCheck);
    assert_eq!(sup.admit_write().unwrap_err().code.raw(), 612);

    // Unverified anchor (even with 0 unresolved obligations) -> MUST refuse restart.
    let unverified = sup.complete_writer_restart(&AnchorVerification {
        last_committed_anchor: anchor,
        anchor_verified: false,
        unresolved_obligations: 0,
    });
    eprintln!("scope_restart_checks_anchor (unverified): {unverified:?}");
    assert_eq!(unverified, Err(RestartGateError::AnchorNotVerified));
    assert_eq!(sup.write_gate(), WriteGate::ClosedPendingAnchorCheck);
    assert_eq!(sup.admit_write().unwrap_err().code.raw(), 612);

    // Verified anchor AND 0 unresolved obligations -> reopens writes cleanly.
    let ok = sup
        .complete_writer_restart(&AnchorVerification {
            last_committed_anchor: anchor,
            anchor_verified: true,
            unresolved_obligations: 0,
        })
        .expect("verified anchor and zero obligations reopens writes");
    assert_eq!(ok, anchor);
    assert_eq!(sup.write_gate(), WriteGate::Open);
    assert!(sup.admit_write().is_ok());
}
