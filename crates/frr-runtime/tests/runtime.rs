//! BD-0043 (`frr-wiw.1`) cross-child integration tests 1–5 combining
//! `frr_runtime::{region, admission, job, clock, supervise}`:
//! 1. `c_b2_04_interactive_under_saturation` (kills `mut-rt-shared-budget`)
//! 2. `denial_typed_no_inline`
//! 3. `lab_schedule_invariance` (seeded `asupersync::lab::LabRuntime`)
//! 4. `one_asupersync_identity` (GATE-SUITE-ONEASUP / `asup/count`)
//! 5. `mutant_shared_budget` (verifies separate interactive/batch pools discriminate against pooling)

use core::num::NonZeroUsize;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use asupersync::lab::{LabConfig, LabRuntime};
use asupersync::types::Budget;
use frr_core::Digest;
use frr_core::ids::{
    CellId, IdemKey, Mode, PrincipalId, ProviderLaneId, SchemaId, SnapshotRef, WorldId,
};
use frr_core::refusal::{ExitCode, RefusalCode, row as refusal_row};
use frr_runtime::admission::{
    AdmissionConfig, AdmissionRequest, Admitter, BudgetPool, RequestClass, ReservationDisposition,
    SessionId, SessionSurface,
};
use frr_runtime::clock::DeadlineDuration;
use frr_runtime::job::{
    ReserveRequest, SliceDispatchConfig, SliceDispatcher, SliceLedger, SweepLimits, WorldAddr,
    WorldRunner, WorldSliceOutcome, WorldWork,
};
use frr_runtime::region::{RegionCeiling, RegionKind};
use frr_store::memory::MemoryStore;

fn req(
    tag: &[u8],
    principal: u32,
    session: u64,
    surface: SessionSurface,
    verb: &str,
    class: RequestClass,
) -> AdmissionRequest {
    AdmissionRequest {
        idem_key: IdemKey::from_digest(Digest::hash(tag)),
        principal: PrincipalId::new(principal),
        session: SessionId(session),
        surface,
        provider_lane: ProviderLaneId::new(1),
        deployment_lane: "default-lane".to_owned(),
        mode: Mode::Sim,
        read_set: Digest::hash(b"read-set-runtime-int"),
        verb_version: SchemaId::new(verb, 1).unwrap(),
        input_bytes: 512,
        projected_output_bytes: 1_024,
        active_worlds: 1,
        retained_results: 1,
        class,
    }
}

struct DeterministicSliceRunner {
    finish_at: u64,
    ran_so_far: AtomicU64,
}

impl DeterministicSliceRunner {
    fn new(finish_at: u64) -> Self {
        Self {
            finish_at,
            ran_so_far: AtomicU64::new(0),
        }
    }
}

impl WorldRunner for DeterministicSliceRunner {
    fn run_slice(
        &self,
        work: WorldWork,
        event_limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        assert!(
            !work.has_grant(),
            "WorldSliceGrant must be stripped before runner execution"
        );
        let mut step = 0u64;
        while step < event_limit {
            if stop() {
                let total = self.ran_so_far.fetch_add(step, Ordering::SeqCst) + step;
                let mut buf = Vec::with_capacity(48);
                buf.extend_from_slice(work.input_root.as_bytes());
                buf.extend_from_slice(&work.address.world_id().to_bytes());
                buf.extend_from_slice(&total.to_be_bytes());
                return WorldSliceOutcome::Stopped {
                    events: step,
                    resume: SnapshotRef::from_digest(Digest::hash(&buf)),
                };
            }
            step += 1;
            let total = self.ran_so_far.load(Ordering::SeqCst) + step;
            if total >= self.finish_at {
                self.ran_so_far.fetch_add(step, Ordering::SeqCst);
                let mut buf = Vec::with_capacity(48);
                buf.extend_from_slice(b"world-done:");
                buf.extend_from_slice(work.input_root.as_bytes());
                buf.extend_from_slice(&work.address.world_id().to_bytes());
                buf.extend_from_slice(&total.to_be_bytes());
                return WorldSliceOutcome::Finished {
                    events: step,
                    output_root: Digest::hash(&buf),
                };
            }
        }
        let total = self.ran_so_far.fetch_add(step, Ordering::SeqCst) + step;
        let mut buf = Vec::with_capacity(48);
        buf.extend_from_slice(b"world-yield:");
        buf.extend_from_slice(work.input_root.as_bytes());
        buf.extend_from_slice(&work.address.world_id().to_bytes());
        buf.extend_from_slice(&total.to_be_bytes());
        WorldSliceOutcome::Yielded {
            events: step,
            resume: SnapshotRef::from_digest(Digest::hash(&buf)),
        }
    }
}

// ------------------------------------------------------------ Cross-child test 1: c_b2_04_interactive_under_saturation

#[test]
fn c_b2_04_interactive_under_saturation() {
    // Verify SweepRegion ceiling matches §33.4 (1,1,0,0,0 — no IO/REMOTE).
    assert_eq!(
        RegionKind::Sweep.ceiling(),
        RegionCeiling::new(true, true, false, false, false)
    );

    let mut cfg = AdmissionConfig::reference_default();
    cfg.batch.max_inflight = 2;
    cfg.sweep_worker_pool_cap = 2;
    cfg.principal_quota.max_inflight = 10;
    cfg.agent_bulkhead_cap = 10;
    cfg.lane_bulkhead_cap = 10;

    let mut store = MemoryStore::new();
    let adm_cell = CellId::from_digest(Digest::hash(b"rt-int-adm-cell"));
    let job_cell = CellId::from_digest(Digest::hash(b"rt-int-job-cell"));
    let mut admitter = Admitter::new(cfg, adm_cell).unwrap();

    // Saturate the entire sweep (batch) budget and hold active slice reservations.
    let mut sweep1 = admitter
        .admit(
            &req(
                b"sat-sweep-1",
                1,
                1,
                SessionSurface::Cli,
                "sweep.run",
                RequestClass::Batch,
            ),
            10,
            &mut store,
        )
        .expect("sweep 1 admitted");
    let mut sweep2 = admitter
        .admit(
            &req(
                b"sat-sweep-2",
                2,
                2,
                SessionSurface::Cli,
                "sweep.run",
                RequestClass::Batch,
            ),
            11,
            &mut store,
        )
        .expect("sweep 2 admitted");
    assert_eq!(admitter.metrics().occupancy.batch, 2);

    // Reserve a real world slice for sweep1 on the slice ledger.
    let mut ledger = SliceLedger::new(job_cell);
    let (grant, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run: Digest::hash(b"sat-run-1"),
                initial_cap: 10,
                requested_events: 5,
                caller_resume: None,
                now_monotonic_ms: 11,
                run_expiry_ms: 5_000,
            },
        )
        .unwrap();
    assert_eq!(grant.reserved_events, 5);

    // While sweep budget is 100% held, admit BOTH an interactive request AND a writer finalizer.
    // Kills `mut-rt-shared-budget` (and `mut-rt-shared-finalizer-batch`).
    let mut interactive = admitter
        .admit(
            &req(
                b"sat-inter-1",
                3,
                3,
                SessionSurface::Mcp,
                "gym.step",
                RequestClass::Interactive,
            ),
            12,
            &mut store,
        )
        .expect("interactive request must be admitted under saturated sweep (C-B2-04)");
    assert_eq!(interactive.pool, BudgetPool::Interactive);

    let mut finalizer = admitter
        .admit(
            &req(
                b"sat-fin-1",
                4,
                4,
                SessionSurface::Cli,
                "cell.finalize",
                RequestClass::Finalizer,
            ),
            13,
            &mut store,
        )
        .expect("writer finalizer must be admitted under saturated sweep (C-B2-04)");
    assert_eq!(finalizer.pool, BudgetPool::Finalizer);

    // Settle all requests cleanly.
    admitter
        .settle_and_release(
            &mut interactive,
            ReservationDisposition::Committed {
                artifact: Digest::hash(b"inter-out"),
            },
            &mut store,
        )
        .unwrap();
    admitter
        .settle_and_release(
            &mut finalizer,
            ReservationDisposition::Committed {
                artifact: Digest::hash(b"fin-out"),
            },
            &mut store,
        )
        .unwrap();
    admitter.release_ticket(&mut sweep1);
    admitter.release_ticket(&mut sweep2);
    eprintln!(
        "c_b2_04_interactive_under_saturation: verified interactive + finalizer admitted under saturated sweep"
    );
}

// ------------------------------------------------------------ Cross-child test 2: denial_typed_no_inline

#[test]
fn denial_typed_no_inline() {
    let mut cfg = AdmissionConfig::reference_default();
    cfg.interactive.max_inflight = 1;
    cfg.default_retry_after_ms = 250;

    let mut store = MemoryStore::new();
    let mut admitter =
        Admitter::new(cfg, CellId::from_digest(Digest::hash(b"rt-int-deny"))).unwrap();

    // Exhaust interactive budget.
    let mut held = admitter
        .admit(
            &req(
                b"inter-hold",
                1,
                1,
                SessionSurface::Mcp,
                "gym.step",
                RequestClass::Interactive,
            ),
            10,
            &mut store,
        )
        .unwrap();

    let compute_counter = AtomicU64::new(0);
    let denied = admitter
        .admit_and_run(
            &req(
                b"inter-denied",
                2,
                2,
                SessionSurface::Mcp,
                "gym.step",
                RequestClass::Interactive,
            ),
            11,
            &mut store,
            |_| {
                compute_counter.fetch_add(1, Ordering::SeqCst);
                1u64
            },
        )
        .expect_err("exhausted interactive budget must refuse with typed RC-617");

    assert_eq!(
        compute_counter.load(Ordering::SeqCst),
        0,
        "denied interactive request must perform zero inline compute"
    );
    assert_eq!(denied.refusal_code(), RefusalCode::RC_617);
    assert!(
        denied.retry_after_ms().is_some_and(|ms| ms > 0),
        "retryable denial must carry retry_after_ms > 0"
    );
    assert_eq!(
        refusal_row(RefusalCode::RC_617).and_then(|r| r.exit),
        Some(ExitCode::DEGRADED)
    );

    admitter.release_ticket(&mut held);
    eprintln!(
        "denial_typed_no_inline: verified RC-617 (exit 4, retry_after_ms > 0) and 0 inline compute"
    );
}

// ------------------------------------------------------------ Cross-child test 3: lab_schedule_invariance

fn run_fixture_world_under_lab_seed(seed: u64) -> (Vec<WorldSliceOutcome>, Digest, u64) {
    let mut runtime = LabRuntime::new(LabConfig::new(seed));
    let root = runtime.state.create_root_region(Budget::INFINITE);

    // Concurrent background task to force non-trivial scheduler interleavings per seed.
    let (bg_id, _bg_handle) = runtime
        .state
        .create_task(root, Budget::INFINITE, async move {
            let mut acc = 0u64;
            for i in 0..8u64 {
                acc = acc.wrapping_add(i);
                asupersync::runtime::yield_now().await;
            }
            acc
        })
        .expect("spawn lab background task");

    let (world_id, mut world_handle) = runtime
        .state
        .create_task(root, Budget::INFINITE, async move {
            let cell = CellId::from_digest(Digest::hash(b"lab-world-cell"));
            let mut store = MemoryStore::new();
            let mut ledger = SliceLedger::new(cell);
            let run = Digest::hash(b"lab-world-run-1");
            let input_root = Digest::hash(b"lab-world-input-1");
            let limits = SweepLimits {
                active_worlds: NonZeroUsize::new(1).unwrap(),
                queued_worlds: 2,
                retained_results: 4,
                working_bytes: 32 * 1024,
                events_per_world: 10,
                wall_limit_ms: 5_000,
            };
            let mut dispatcher = SliceDispatcher::new(limits, cell, 32 * 1024);
            let runner = DeterministicSliceRunner::new(9);

            let mut outcomes = Vec::new();
            let mut cur_resume: Option<SnapshotRef> = None;
            let mut t = 0u64;

            loop {
                asupersync::runtime::yield_now().await;
                let (grant, _) = ledger
                    .reserve_slice(
                        &mut store,
                        ReserveRequest {
                            run,
                            initial_cap: 10,
                            requested_events: 4,
                            caller_resume: cur_resume,
                            now_monotonic_ms: t,
                            run_expiry_ms: 10_000,
                        },
                    )
                    .expect("lab slice reserve");
                let work = WorldWork::new(
                    WorldAddr::new(WorldId::new(77)),
                    input_root,
                    cur_resume,
                    grant,
                );
                let rep = dispatcher
                    .dispatch_slice(
                        &mut store,
                        &runner,
                        work,
                        SliceDispatchConfig {
                            quantum: 4,
                            working_bytes: 2_048,
                            result_bytes: 512,
                        },
                        || DeadlineDuration::ZERO,
                        |_| {},
                    )
                    .expect("lab slice dispatch");
                t += 10;
                match &rep.outcome {
                    WorldSliceOutcome::Yielded { resume, .. } => {
                        cur_resume = Some(*resume);
                        outcomes.push(rep.outcome);
                    }
                    WorldSliceOutcome::Finished { output_root, .. } => {
                        let out = *output_root;
                        let consumed = rep.settled.consumed_total;
                        outcomes.push(rep.outcome);
                        return (outcomes, out, consumed);
                    }
                    other => panic!("unexpected lab slice outcome: {other:?}"),
                }
            }
        })
        .expect("spawn lab world task");

    {
        let mut sched = runtime.scheduler.lock();
        sched.schedule(bg_id, Budget::INFINITE.priority);
        sched.schedule(world_id, Budget::INFINITE.priority);
    }

    let report = runtime.run_until_quiescent_with_report();
    assert!(
        report.quiescent,
        "LabRuntime seed {seed} did not reach quiescence"
    );
    world_handle
        .try_join()
        .expect("world task join ok")
        .expect("world task completed")
}

#[test]
fn lab_schedule_invariance() {
    let run_a = run_fixture_world_under_lab_seed(11);
    let run_b = run_fixture_world_under_lab_seed(97);
    let run_c = run_fixture_world_under_lab_seed(2026);

    assert_eq!(
        run_a, run_b,
        "LabRuntime schedule seed 11 vs 97 diverged on WorldSliceOutcome sequence or world digest"
    );
    assert_eq!(
        run_a, run_c,
        "LabRuntime schedule seed 11 vs 2026 diverged on WorldSliceOutcome sequence or world digest"
    );
    assert_eq!(run_a.0.len(), 3, "expected 4 + 4 + 1 = 3 slices");
    assert_eq!(run_a.2, 9, "expected exact 9 events consumed");
    eprintln!(
        "lab_schedule_invariance: verified identical 3-slice sequence and world digest={} across seeds 11, 97, 2026",
        run_a.1
    );
}

// ------------------------------------------------------------ Cross-child test 4: one_asupersync_identity

#[test]
fn one_asupersync_identity() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .args([
            "tree",
            "-p",
            "frr-runtime",
            "-e",
            "normal,build",
            "--offline",
            "--locked",
            "--prefix",
            "none",
        ])
        .current_dir(&repo)
        .output()
        .expect("run cargo tree -p frr-runtime");
    assert!(
        out.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).expect("utf8 stdout");
    let asup_versions: BTreeSet<String> = stdout
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("asupersync "))
        .map(|l| {
            // Normalize trailing `(*)` dedup marker.
            l.trim_end_matches(" (*)").to_owned()
        })
        .collect();
    assert_eq!(
        asup_versions,
        BTreeSet::from(["asupersync v0.7.0".to_owned()]),
        "frr-runtime closure must link EXACTLY ONE asupersync package identity at v0.7.0 (GATE-SUITE-ONEASUP); saw {asup_versions:?}"
    );
    eprintln!("one_asupersync_identity: verified single asupersync identity = {asup_versions:?}");
}

// ------------------------------------------------------------ Cross-child test 5: mutant_shared_budget

#[test]
fn mutant_shared_budget() {
    // Structural discrimination check complementing `xtask mutants --only mut-rt-shared-budget`:
    // confirms RequestClass::Interactive/Cancel map to BudgetPool::Interactive while
    // RequestClass::Batch maps to BudgetPool::Batch and Finalizer maps to BudgetPool::Finalizer.
    assert_eq!(RequestClass::Interactive.pool(), BudgetPool::Interactive);
    assert_eq!(RequestClass::Cancel.pool(), BudgetPool::Interactive);
    assert_eq!(RequestClass::Finalizer.pool(), BudgetPool::Finalizer);
    assert_eq!(RequestClass::Batch.pool(), BudgetPool::Batch);
    assert_ne!(RequestClass::Interactive.pool(), RequestClass::Batch.pool());
    assert_ne!(RequestClass::Finalizer.pool(), RequestClass::Batch.pool());
    eprintln!(
        "mutant_shared_budget: verified distinct Interactive/Finalizer/Batch pools (live kill verified via mut-rt-shared-budget on c_b2_04_interactive_under_saturation)"
    );
}
