//! BD-0043.2 (`frr-wiw.1.2`) unit tests 1–8 for `frr_runtime::admission` (`C-B2-04`).

use std::sync::atomic::{AtomicU64, Ordering};

use frr_core::Digest;
use frr_core::ids::{CellId, IdemKey, Mode, PrincipalId, ProviderLaneId, SchemaId};
use frr_core::refusal::{ExitCode, RefusalCode, row as refusal_row};
use frr_runtime::admission::{
    AdmissionConfig, AdmissionConfigError, AdmissionDenied, AdmissionRequest, Admitter, BudgetKind,
    BudgetPool, BulkheadScope, DenialReason, PoolBudget, PrincipalQuota, RefusalMetricKey,
    RequestClass, ReservationDisposition, ReservationLedger, SessionId, SessionSurface,
    VerbDenialPolicy,
};
use frr_store::memory::MemoryStore;

fn admission_cell() -> CellId {
    CellId::from_digest(Digest::hash(b"cell-admission-ledger"))
}

fn make_req(
    tag: &[u8],
    principal: u32,
    session: u64,
    surface: SessionSurface,
    lane: &str,
    verb: &str,
    class: RequestClass,
) -> AdmissionRequest {
    AdmissionRequest {
        idem_key: IdemKey::from_digest(Digest::hash(tag)),
        principal: PrincipalId::new(principal),
        session: SessionId(session),
        surface,
        provider_lane: ProviderLaneId::new(1),
        deployment_lane: lane.to_owned(),
        mode: Mode::Sim,
        read_set: Digest::hash(b"read-set-v1"),
        verb_version: SchemaId::new(verb, 1).expect("valid verb schema id"),
        input_bytes: 1_024,
        projected_output_bytes: 2_048,
        active_worlds: 1,
        retained_results: 1,
        class,
    }
}

// ------------------------------------------------------------ Test 1: c_b2_04_interactive_under_saturated_sweep

#[test]
fn c_b2_04_interactive_under_saturated_sweep() {
    let mut cfg = AdmissionConfig::reference_default();
    cfg.batch.max_inflight = 2;
    cfg.sweep_worker_pool_cap = 2;
    cfg.principal_quota.max_inflight = 10;
    cfg.agent_bulkhead_cap = 10;
    cfg.lane_bulkhead_cap = 10;

    let mut store = MemoryStore::new();
    let mut admitter = Admitter::new(cfg, admission_cell()).unwrap();

    // Saturate the entire batch / sweep worker budget.
    let mut b1 = admitter
        .admit(
            &make_req(
                b"sweep-1",
                1,
                1,
                SessionSurface::Cli,
                "lane-a",
                "sweep.run",
                RequestClass::Batch,
            ),
            10,
            &mut store,
        )
        .expect("batch 1 admitted");
    let mut b2 = admitter
        .admit(
            &make_req(
                b"sweep-2",
                2,
                2,
                SessionSurface::Cli,
                "lane-a",
                "sweep.run",
                RequestClass::Batch,
            ),
            11,
            &mut store,
        )
        .expect("batch 2 admitted");
    assert_eq!(admitter.metrics().occupancy.batch, 2);
    assert_eq!(admitter.metrics().occupancy.sweep_workers, 2);

    // Extra batch work is now refused because batch is 100% saturated.
    let batch_extra = admitter
        .admit(
            &make_req(
                b"sweep-3",
                3,
                3,
                SessionSurface::Cli,
                "lane-a",
                "sweep.run",
                RequestClass::Batch,
            ),
            12,
            &mut store,
        )
        .expect_err("saturated batch pool must refuse further batch work");
    assert_eq!(batch_extra.refusal_code(), RefusalCode::RC_617);

    // Interactive step, cancellation, and writer finalizer MUST all be admitted cleanly
    // within their protected pools while batch stays saturated (kills mut-rt-shared-finalizer-batch).
    let mut inter = admitter
        .admit(
            &make_req(
                b"inter-1",
                4,
                4,
                SessionSurface::Mcp,
                "lane-a",
                "gym.step",
                RequestClass::Interactive,
            ),
            13,
            &mut store,
        )
        .expect("interactive request must be admitted under saturated sweep");
    assert_eq!(inter.pool, BudgetPool::Interactive);

    let mut cancel = admitter
        .admit(
            &make_req(
                b"cancel-1",
                4,
                4,
                SessionSurface::Mcp,
                "lane-a",
                "op.cancel",
                RequestClass::Cancel,
            ),
            14,
            &mut store,
        )
        .expect("cancel request must be admitted under saturated sweep");
    assert_eq!(cancel.pool, BudgetPool::Interactive);

    let mut fin = admitter
        .admit(
            &make_req(b"fin-1", 5, 5, SessionSurface::Cli, "lane-a", "cell.finalize", RequestClass::Finalizer),
            15,
            &mut store,
        )
        .expect("writer finalizer must be admitted under saturated sweep (kills mut-rt-shared-finalizer-batch)");
    assert_eq!(fin.pool, BudgetPool::Finalizer);

    let occ = admitter.metrics().occupancy;
    assert_eq!(occ.batch, 2);
    assert_eq!(occ.interactive, 2);
    assert_eq!(occ.finalizer, 1);

    admitter.release_ticket(&mut inter);
    admitter.release_ticket(&mut cancel);
    admitter.release_ticket(&mut fin);
    admitter.release_ticket(&mut b1);
    admitter.release_ticket(&mut b2);
    eprintln!(
        "c_b2_04_interactive_under_saturated_sweep: verified Interactive, Cancel, and Finalizer admitted under 100% saturated Batch"
    );
}

// ------------------------------------------------------------ Test 2: batch_beyond_share_denied

#[test]
fn batch_beyond_share_denied() {
    let mut cfg = AdmissionConfig::reference_default();
    cfg.batch.max_inflight = 1;
    cfg.sweep_worker_pool_cap = 1;
    cfg.default_retry_after_ms = 250;

    let mut store = MemoryStore::new();
    let mut admitter = Admitter::new(cfg, admission_cell()).unwrap();

    // Fill the batch share.
    let mut held = admitter
        .admit(
            &make_req(
                b"b-hold",
                1,
                1,
                SessionSurface::Cli,
                "lane-a",
                "sweep.run",
                RequestClass::Batch,
            ),
            100,
            &mut store,
        )
        .expect("first batch admitted");

    // Second batch request exceeds share: must return typed AdmissionDenied { retry_after_ms }
    // with ZERO inline execution (kills mut-rt-inline-fallback).
    let compute_calls = AtomicU64::new(0);
    let over = make_req(
        b"b-over",
        2,
        2,
        SessionSurface::Cli,
        "lane-a",
        "sweep.run",
        RequestClass::Batch,
    );
    let res = admitter.admit_and_run(&over, 101, &mut store, |_| {
        compute_calls.fetch_add(1, Ordering::SeqCst);
        42u64
    });

    let denied = res.expect_err("batch beyond share must be denied (no inline fallback)");
    assert_eq!(
        compute_calls.load(Ordering::SeqCst),
        0,
        "denied batch request must never execute inline"
    );
    assert!(!denied.is_terminal());
    assert_eq!(denied.refusal_code(), RefusalCode::RC_617);
    assert_eq!(denied.retry_after_ms(), Some(250));
    assert_eq!(
        *denied.reason(),
        DenialReason::Budget(BudgetKind::PoolCapacity)
    );
    let rc_entry = refusal_row(RefusalCode::RC_617).expect("RC-617 registered");
    assert_eq!(rc_entry.exit, Some(ExitCode::DEGRADED));

    admitter.release_ticket(&mut held);
    eprintln!("batch_beyond_share_denied: verified RC-617 retry_after_ms=250 and 0 inline calls");
}

// ------------------------------------------------------------ Test 3: permit_before_allocation

#[test]
fn permit_before_allocation() {
    let mut cfg = AdmissionConfig::reference_default();
    cfg.interactive.max_input_bytes = 512;

    let mut store = MemoryStore::new();
    let mut admitter = Admitter::new(cfg, admission_cell()).unwrap();

    let alloc_count = AtomicU64::new(0);
    let oversized = make_req(
        b"oversized-req",
        10,
        1,
        SessionSurface::Mcp,
        "lane-a",
        "gym.step",
        RequestClass::Interactive,
    );
    assert!(oversized.input_bytes > 512);

    let err = admitter
        .admit_and_allocate(&oversized, 10, &mut store, || {
            alloc_count.fetch_add(1, Ordering::SeqCst);
            vec![0u8; 4096]
        })
        .expect_err("oversized request must be denied");

    assert_eq!(
        alloc_count.load(Ordering::SeqCst),
        0,
        "denied request must perform zero world-state allocations (kills mut-rt-alloc-before-permit)"
    );
    assert_eq!(*err.reason(), DenialReason::Budget(BudgetKind::InputBytes));
    assert_eq!(err.refusal_code(), RefusalCode::RC_617);
    eprintln!("permit_before_allocation: verified 0 allocations on denied request");
}

// ------------------------------------------------------------ Test 4: quota_per_principal_across_surfaces

#[test]
fn quota_per_principal_across_surfaces() {
    let mut cfg = AdmissionConfig::reference_default();
    cfg.principal_quota = PrincipalQuota {
        rate_tokens_per_window: 100,
        rate_window_ms: 1_000,
        max_inflight: 2,
        max_queue: 4,
    };
    // Keep bulkheads and pool limits strictly above per-principal quota so the
    // per-principal inflight quota is the binding constraint.
    cfg.agent_bulkhead_cap = 10;
    cfg.lane_bulkhead_cap = 20;
    cfg.interactive.max_inflight = 10;

    let mut store = MemoryStore::new();
    let mut admitter = Admitter::new(cfg, admission_cell()).unwrap();

    // Principal 7 opens an MCP session (session 1) and a CLI session (session 2).
    let mut p7_mcp = admitter
        .admit(
            &make_req(
                b"p7-mcp-1",
                7,
                1,
                SessionSurface::Mcp,
                "lane-a",
                "gym.step",
                RequestClass::Interactive,
            ),
            10,
            &mut store,
        )
        .expect("principal 7 MCP #1 admitted");
    let mut p7_cli = admitter
        .admit(
            &make_req(
                b"p7-cli-2",
                7,
                2,
                SessionSurface::Cli,
                "lane-a",
                "gym.step",
                RequestClass::Interactive,
            ),
            11,
            &mut store,
        )
        .expect("principal 7 CLI #2 admitted");

    // Third concurrent request from Principal 7 on a third TUI session (session 3) MUST be
    // refused by the shared per-principal quota (kills mut-rt-quota-by-session).
    let denied = admitter
        .admit(
            &make_req(
                b"p7-tui-3",
                7,
                3,
                SessionSurface::Tui,
                "lane-a",
                "gym.step",
                RequestClass::Interactive,
            ),
            12,
            &mut store,
        )
        .expect_err("principal 7 cannot double quota by opening another surface/session");
    assert_eq!(*denied.reason(), DenialReason::Inflight);
    assert_eq!(denied.refusal_code(), RefusalCode::RC_617);

    // Principal 8 gets its own completely independent quota of 2 inflight requests.
    let mut p8_1 = admitter
        .admit(
            &make_req(
                b"p8-cli-1",
                8,
                10,
                SessionSurface::Cli,
                "lane-a",
                "gym.step",
                RequestClass::Interactive,
            ),
            13,
            &mut store,
        )
        .expect("principal 8 #1 admitted independently");
    let mut p8_2 = admitter
        .admit(
            &make_req(
                b"p8-mcp-2",
                8,
                11,
                SessionSurface::Mcp,
                "lane-a",
                "gym.step",
                RequestClass::Interactive,
            ),
            14,
            &mut store,
        )
        .expect("principal 8 #2 admitted independently");

    // Release exactly one request, then consume that same principal's slot
    // on another surface. A repeated release may not create a second slot.
    admitter.release_ticket(&mut p7_mcp);
    admitter.release_ticket(&mut p7_mcp);
    let request = |key: &'static [u8], principal| {
        make_req(
            key,
            principal,
            3,
            SessionSurface::Tui,
            "lane-a",
            "gym.step",
            RequestClass::Interactive,
        )
    };
    let mut replacement = admitter
        .admit(&request(b"p7-new", 7), 15, &mut store)
        .expect("the MCP slot is immediately available on TUI");
    for (key, id) in [(b"p7-full" as &[u8], 7), (b"p8-full", 8)] {
        let denied = admitter
            .admit(&request(key, id), 16, &mut store)
            .unwrap_err();
        assert_eq!(*denied.reason(), DenialReason::Inflight);
    }
    admitter.release_ticket(&mut replacement);
    admitter.release_ticket(&mut p7_cli);
    admitter.release_ticket(&mut p8_1);
    admitter.release_ticket(&mut p8_2);
    eprintln!(
        "quota_per_principal_across_surfaces: verified MCP/CLI/TUI share principal quota and second principal is independent"
    );
}

// ------------------------------------------------------------ Test 5: bulkhead_isolates_agents

#[test]
fn bulkhead_isolates_agents() {
    let mut cfg = AdmissionConfig::reference_default();
    cfg.principal_quota.max_inflight = 10;
    cfg.agent_bulkhead_cap = 2;
    cfg.lane_bulkhead_cap = 2;
    cfg.interactive.max_inflight = 10;

    let mut store = MemoryStore::new();
    let mut admitter = Admitter::new(cfg, admission_cell()).unwrap();

    // Agent 100 saturates its per-agent bulkhead (2 slots) on lane-alpha.
    let mut a1 = admitter
        .admit(
            &make_req(
                b"a100-1",
                100,
                1,
                SessionSurface::Mcp,
                "lane-alpha",
                "gym.step",
                RequestClass::Interactive,
            ),
            10,
            &mut store,
        )
        .unwrap();
    let mut a2 = admitter
        .admit(
            &make_req(
                b"a100-2",
                100,
                2,
                SessionSurface::Mcp,
                "lane-alpha",
                "gym.step",
                RequestClass::Interactive,
            ),
            11,
            &mut store,
        )
        .unwrap();
    let a3_err = admitter
        .admit(
            &make_req(
                b"a100-3",
                100,
                3,
                SessionSurface::Mcp,
                "lane-beta",
                "gym.step",
                RequestClass::Interactive,
            ),
            12,
            &mut store,
        )
        .expect_err("agent 100 bulkhead saturated");
    assert_eq!(
        *a3_err.reason(),
        DenialReason::Bulkhead(BulkheadScope::Agent(PrincipalId::new(100)))
    );

    // Agent 200 on lane-beta keeps its full independent capacity of 2 slots.
    let mut b1 = admitter
        .admit(
            &make_req(
                b"a200-1",
                200,
                1,
                SessionSurface::Cli,
                "lane-beta",
                "gym.step",
                RequestClass::Interactive,
            ),
            13,
            &mut store,
        )
        .expect("agent 200 slot 1 unaffected by agent 100 bulkhead");
    let mut b2 = admitter
        .admit(
            &make_req(
                b"a200-2",
                200,
                2,
                SessionSurface::Cli,
                "lane-beta",
                "gym.step",
                RequestClass::Interactive,
            ),
            14,
            &mut store,
        )
        .expect("agent 200 slot 2 unaffected by agent 100 bulkhead");

    // Agent 300 attempting lane-alpha hits the deployment-lane bulkhead, while lane-gamma is open.
    let lane_err = admitter
        .admit(
            &make_req(
                b"a300-alpha",
                300,
                1,
                SessionSurface::Tui,
                "lane-alpha",
                "gym.step",
                RequestClass::Interactive,
            ),
            15,
            &mut store,
        )
        .expect_err("lane-alpha bulkhead saturated");
    assert_eq!(
        *lane_err.reason(),
        DenialReason::Bulkhead(BulkheadScope::DeploymentLane("lane-alpha".to_owned()))
    );
    let mut c1 = admitter
        .admit(
            &make_req(
                b"a300-gamma",
                300,
                2,
                SessionSurface::Tui,
                "lane-gamma",
                "gym.step",
                RequestClass::Interactive,
            ),
            16,
            &mut store,
        )
        .expect("lane-gamma unaffected by lane-alpha bulkhead");

    admitter.release_ticket(&mut a1);
    admitter.release_ticket(&mut a2);
    admitter.release_ticket(&mut b1);
    admitter.release_ticket(&mut b2);
    admitter.release_ticket(&mut c1);
    eprintln!("bulkhead_isolates_agents: verified agent and deployment-lane bulkhead isolation");
}

// ------------------------------------------------------------ Test 6: durable_reservation_before_work

#[test]
fn durable_reservation_before_work() {
    let cell = admission_cell();
    let cfg = AdmissionConfig::reference_default();
    let mut store = MemoryStore::new();
    let mut admitter = Admitter::new(cfg, cell).unwrap();

    // Admit two requests: req_done completes and commits; req_crash crashes before work runs.
    let req_done = make_req(
        b"req-done",
        1,
        1,
        SessionSurface::Cli,
        "lane-a",
        "gym.step",
        RequestClass::Interactive,
    );
    let req_crash = make_req(
        b"req-crash",
        1,
        2,
        SessionSurface::Cli,
        "lane-a",
        "gym.step",
        RequestClass::Interactive,
    );

    let mut t_done = admitter.admit(&req_done, 10, &mut store).unwrap();
    let t_crash = admitter.admit(&req_crash, 11, &mut store).unwrap();

    // Verify durable `Reserved` record is ALREADY committed before work begins.
    let ledger = ReservationLedger::new(cell);
    let pre_crash = ledger
        .lookup(&store, &t_crash.idem_key)
        .expect("admitted request must be durably reserved before work starts");
    assert_eq!(pre_crash.disposition, ReservationDisposition::Reserved);

    // Complete and settle req_done; leave req_crash unsettled (simulating crash before work).
    let artifact = Digest::hash(b"done-artifact");
    admitter
        .settle_and_release(
            &mut t_done,
            ReservationDisposition::Committed { artifact },
            &mut store,
        )
        .expect("settle committed request");

    // Simulate process crash and store reopen BEFORE work runs for req_crash.
    let mut reopened = store.reopen();
    let recovered = ledger
        .recover_unresolved(&mut reopened, "crash-after-admission-before-work")
        .expect("recovery resolves orphaned reservations");
    assert_eq!(recovered.len(), 1);
    assert_eq!(recovered[0].idem_key, t_crash.idem_key);
    assert_eq!(
        recovered[0].disposition,
        ReservationDisposition::Aborted {
            reason: "crash-after-admission-before-work".to_owned()
        }
    );

    // Verify durable state survives a second reopen: req_crash is Aborted, req_done stays Committed.
    let reopened2 = reopened.reopen();
    assert_eq!(
        ledger
            .lookup(&reopened2, &t_crash.idem_key)
            .unwrap()
            .disposition,
        ReservationDisposition::Aborted {
            reason: "crash-after-admission-before-work".to_owned()
        }
    );
    assert_eq!(
        ledger
            .lookup(&reopened2, &req_done.idem_key)
            .unwrap()
            .disposition,
        ReservationDisposition::Committed { artifact }
    );
    eprintln!(
        "durable_reservation_before_work: verified Reserved committed pre-work and crash/reopen resolves to explicit Aborted"
    );
}

// ------------------------------------------------------------ Test 7: admission_metrics_known_values

#[test]
fn admission_metrics_known_values() {
    let mut cfg = AdmissionConfig::reference_default();
    cfg.interactive = PoolBudget {
        max_inflight: 2,
        max_queue: 4,
        max_input_bytes: 2_048,
        max_projected_output_bytes: 8_192,
        max_active_worlds: 4,
        max_retained_results: 4,
    };
    cfg.principal_quota = PrincipalQuota {
        rate_tokens_per_window: 2,
        rate_window_ms: 1_000,
        max_inflight: 4,
        max_queue: 4,
    };

    let mut store = MemoryStore::new();
    let mut admitter = Admitter::new(cfg, admission_cell()).unwrap();

    // Enqueue 2 requests at t=10 and t=20.
    admitter
        .enqueue(
            make_req(
                b"m-q1",
                1,
                1,
                SessionSurface::Mcp,
                "lane-a",
                "gym.step",
                RequestClass::Interactive,
            ),
            10,
        )
        .unwrap();
    admitter
        .enqueue(
            make_req(
                b"m-q2",
                1,
                2,
                SessionSurface::Mcp,
                "lane-a",
                "gym.step",
                RequestClass::Interactive,
            ),
            20,
        )
        .unwrap();
    assert_eq!(admitter.metrics().occupancy.queued, 2);

    // Dequeue at t=35 (age 25 ms) and t=50 (age 30 ms).
    let mut t1 = admitter
        .dequeue_and_admit(BudgetPool::Interactive, 35, &mut store)
        .unwrap()
        .expect("q1 dequeued");
    let mut t2 = admitter
        .dequeue_and_admit(BudgetPool::Interactive, 50, &mut store)
        .unwrap()
        .expect("q2 dequeued");

    // Record first responses at t=42 (TTFR 7 ms) and t=63 (TTFR 13 ms).
    admitter.record_first_response(&mut t1, 42);
    admitter.record_first_response(&mut t2, 63);

    // Trigger 2 refusals: Rate refusal for principal 1 (used 2/2 tokens in window),
    // and PoolCapacity refusal for principal 2 (interactive inflight 2/2).
    assert!(
        admitter
            .admit(
                &make_req(
                    b"m-rate",
                    1,
                    3,
                    SessionSurface::Mcp,
                    "lane-a",
                    "gym.step",
                    RequestClass::Interactive
                ),
                64,
                &mut store,
            )
            .is_err()
    );
    assert!(
        admitter
            .admit(
                &make_req(
                    b"m-cap",
                    2,
                    1,
                    SessionSurface::Cli,
                    "lane-a",
                    "gym.step",
                    RequestClass::Interactive
                ),
                65,
                &mut store,
            )
            .is_err()
    );

    let m = admitter.metrics();
    assert_eq!(m.queue_age_ms_sum, 55);
    assert_eq!(m.queue_age_ms_max, 30);
    assert_eq!(m.dequeued_count, 2);
    assert_eq!(m.occupancy.interactive, 2);
    assert_eq!(m.occupancy.finalizer, 0);
    assert_eq!(m.occupancy.batch, 0);
    assert_eq!(m.occupancy.queued, 0);
    assert_eq!(m.total_refusals, 2);
    assert_eq!(m.refusal_counts.get(&RefusalMetricKey::Rate), Some(&1));
    assert_eq!(
        m.refusal_counts
            .get(&RefusalMetricKey::Budget(BudgetKind::PoolCapacity)),
        Some(&1)
    );
    assert_eq!(m.ttfr_ms_sum, 20);
    assert_eq!(m.ttfr_ms_max, 13);
    assert_eq!(m.first_response_count, 2);

    admitter.release_ticket(&mut t1);
    admitter.release_ticket(&mut t2);
    assert_eq!(admitter.metrics().occupancy.interactive, 0);
    eprintln!(
        "admission_metrics_known_values: verified exact queue_age=55/max30, occupancy, refusal_counts=2, ttfr=20/max13"
    );
}

// ------------------------------------------------------------ Test 8: terminal_denial_per_registry_row

#[test]
fn terminal_denial_per_registry_row() {
    // Reject unregistered refusal code at policy construction.
    let bogus = RefusalCode::new_in_family_range(899).unwrap();
    assert_eq!(
        VerbDenialPolicy::terminal_registered(bogus),
        Err(AdmissionConfigError::UnregisteredRefusalCode(bogus))
    );

    let mut cfg = AdmissionConfig::reference_default();
    cfg.interactive.max_inflight = 0;
    let term_verb = SchemaId::new("gym.fork", 1).unwrap();
    cfg.verb_policies.insert(
        term_verb.clone(),
        VerbDenialPolicy::terminal_registered(RefusalCode::RC_610).unwrap(),
    );

    let mut store = MemoryStore::new();
    let mut admitter = Admitter::new(cfg, admission_cell()).unwrap();

    let req = make_req(
        b"term-fork",
        1,
        1,
        SessionSurface::Cli,
        "lane-a",
        "gym.fork",
        RequestClass::Interactive,
    );
    let denied = admitter
        .admit(&req, 10, &mut store)
        .expect_err("zero-cap verb must be denied");
    assert!(
        matches!(
            denied,
            AdmissionDenied::Terminal {
                code: RefusalCode::RC_610,
                ..
            }
        ),
        "expected Terminal RC-610 with no retry_after_ms, got {denied:?}"
    );
    assert!(denied.is_terminal());
    assert_eq!(denied.retry_after_ms(), None);
    assert_eq!(denied.refusal_code(), RefusalCode::RC_610);
    eprintln!(
        "terminal_denial_per_registry_row: verified Terminal RC-610 with retry_after_ms=None"
    );
}
