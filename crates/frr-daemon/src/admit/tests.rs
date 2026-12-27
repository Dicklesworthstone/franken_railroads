use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::OnceLock;

use frr_core::digest::Digest;
use frr_core::ids::{CellId, Mode, PrincipalId, SchemaId};
use frr_core::refusal::RefusalCode;
use frr_runtime::admission::{
    AdmissionConfig, AdmissionDenied, BudgetKind, BulkheadScope, DenialReason, SessionSurface,
    VerbDenialPolicy,
};
use frr_store::memory::MemoryStore;
use frr_verbs::Registry;
use serde_json::{Value, json};

use super::*;
use crate::session::{Gate, Principals, SessionRecord, Sessions, TOKEN_TTL_MS};
use crate::socket::{
    Dispatch, JobHandle, Peer, ProfileKind, Request, VERBS_TOML, parse_request, registry,
};

const A: PrincipalId = PrincipalId::new(1);
const ME: Peer = Peer { uid: 501 };

fn session(id: &str, surface: SessionSurface) -> SessionRecord {
    SessionRecord {
        id: id.to_owned(),
        peer_uid: ME.uid,
        principal: A,
        compartment: "ca".to_owned(),
        caps: BTreeSet::new(),
        v: 1,
        surface,
        token_digest: Digest::hash(id.as_bytes()),
        expires_ms: u64::MAX,
    }
}

fn admission(config: AdmissionConfig) -> Admission<MemoryStore> {
    let cell = CellId::from_digest(Digest::hash(b"frrd-admission-ledger"));
    Admission::new(config, cell, MemoryStore::new()).expect("a valid configuration")
}

/// `world.list` re-registered as a `Job`-ruled verb, so tickets can be held to fill a pool.
fn jobs() -> &'static Registry {
    static R: OnceLock<Registry> = OnceLock::new();
    R.get_or_init(|| {
        let needle = "name = \"world.list\"\n";
        let text = VERBS_TOML.replacen(needle, &format!("{needle}job_retry_after_ms = 250\n"), 1);
        Registry::parse(&text).expect("registry with one Job-ruled verb")
    })
}

fn line<'r>(
    registry: &'r Registry,
    req: &str,
    verb: &str,
    input: Value,
    token: Option<&str>,
) -> Request<'r> {
    let mut line = json!({"v": 1, "req": req, "verb": verb, "input": input});
    if let Some(t) = token {
        line["token"] = json!(t);
    }
    parse_request(registry, line.to_string().as_bytes()).expect("a registered request")
}

fn job(req: &str) -> Request<'static> {
    line(jobs(), req, "world.list", json!({}), None)
}

fn pending(req: &str, token: Option<&str>) -> Request<'static> {
    line(
        registry(),
        req,
        "desk.pending",
        json!({"world": "w:a"}),
        token,
    )
}

fn code(reply: &Value) -> &str {
    reply["refusal"]["code"].as_str().unwrap_or("")
}

/// Counts the calls that ran, so a test can show a denial ran nothing.
#[derive(Default)]
struct Count {
    calls: Cell<u32>,
}

impl Dispatch for Count {
    fn call(&self, _peer: Peer, request: &Request<'_>) -> Value {
        self.calls.set(self.calls.get() + 1);
        json!({"v": 1, "event": "test.ok/1", "req": request.req, "exit": 0})
    }

    fn submit(&self, _peer: Peer, _handle: &JobHandle, _request: &Request<'_>) {}
}

/// A development gate with one open session for A and admission installed; the clock stays at
/// 10 ms, inside one rate window.
fn gate(config: AdmissionConfig) -> (Gate<Count>, String) {
    let mut principals = Principals::default();
    principals.entitle(A, "ca", ["desk:read", "world:read"]);
    principals.assign_world("w:a", "ca");
    let mut sessions = Sessions::in_memory(ProfileKind::Development, TOKEN_TTL_MS)
        .with_development_principal(ME.uid, A);
    let body = json!({"versions": [1], "compartment": "ca"});
    let opened = sessions.hello(&principals, ME, &body, 1).expect("hello");
    let gate =
        Gate::new(sessions, principals, Count::default(), || 10).with_admission(admission(config));
    (gate, opened.token)
}

/// What the socket does with one checked inline request.
fn serve(gate: &Gate<Count>, request: &Request<'_>) -> Value {
    match gate.admit(ME, request) {
        Ok(()) => gate.call(ME, request),
        Err(reply) => reply,
    }
}

/// Test 1. The rate token is taken before anything runs; a denied request runs nothing.
#[test]
fn admit_rate_token_before_alloc() {
    let mut config = AdmissionConfig::reference_default();
    config.principal_quota.rate_tokens_per_window = 1;
    let (gate, token) = gate(config);
    let first = serve(&gate, &pending("q:1", Some(token.as_str())));
    assert_eq!(first["event"], "test.ok/1");
    let second = serve(&gate, &pending("q:2", Some(token.as_str())));
    assert_eq!(code(&second), "RC-617");
    assert_eq!(second["exit"], 4);
    assert_eq!(gate.inner().calls.get(), 1, "a denied request runs nothing");
}

/// The token check still comes first: without a session no permit is spent.
#[test]
fn admission_follows_the_token_check() {
    let mut config = AdmissionConfig::reference_default();
    config.principal_quota.rate_tokens_per_window = 1;
    let (gate, token) = gate(config);
    let anonymous = serve(&gate, &pending("q:1", None));
    assert_eq!(code(&anonymous), "RC-313");
    let first = serve(&gate, &pending("q:2", Some(token.as_str())));
    assert_eq!(
        first["event"], "test.ok/1",
        "the refused line took no rate token"
    );
}

/// Test 2. One principal cannot hold more than its inflight cap.
#[test]
fn admit_inflight_permit() {
    let mut config = AdmissionConfig::reference_default();
    config.principal_quota.max_inflight = 2;
    let mut a = admission(config);
    let s = session("s:1", SessionSurface::Cli);
    for n in 1..=2 {
        a.reserve(&s, &job(&format!("q:{n}")), 10)
            .expect("within the cap");
        a.hold(&format!("job:{n}"));
    }
    let denied = a
        .reserve(&s, &job("q:3"), 10)
        .expect_err("over the inflight cap");
    assert_eq!(code(&denied), "RC-617");
    assert_eq!(denied["exit"], 4);
    assert_eq!(denied["refusal"]["retry"]["kind"], "after");
    let ms = denied["refusal"]["retry"]["ms"].as_u64();
    assert!(ms.is_some_and(|ms| ms > 0), "retry after {ms:?}");
    assert!(a.finish("job:1", Some(&json!({"done": true})), 20));
    a.reserve(&s, &job("q:4"), 20)
        .expect("a released permit admits again");
}

/// Test 3. A TUI session of the same principal is charged against the CLI session's quota.
#[test]
fn admit_quota_shared_across_surfaces() {
    let mut config = AdmissionConfig::reference_default();
    config.principal_quota.max_inflight = 1;
    let mut a = admission(config);
    let cli = session("s:1", SessionSurface::Cli);
    let tui = session("s:2", SessionSurface::Tui);
    a.reserve(&cli, &job("q:1"), 10).expect("the CLI session");
    a.hold("job:1");
    let denied = a
        .reserve(&tui, &job("q:2"), 10)
        .expect_err("the TUI session shares the quota");
    assert_eq!(code(&denied), "RC-617");
}

/// Test 4. A full batch pool does not starve an interactive request (C-B2-04).
#[test]
fn admit_interactive_protected() {
    let config = AdmissionConfig::reference_default();
    let batch_cap = config.batch.max_inflight;
    assert!(batch_cap < config.principal_quota.max_inflight);
    let mut a = admission(config);
    let s = session("s:1", SessionSurface::Cli);
    for n in 1..=batch_cap {
        a.reserve(&s, &job(&format!("q:{n}")), 10)
            .expect("within the batch pool");
        a.hold(&format!("job:{n}"));
    }
    let full = a
        .reserve(&s, &job("q:batch"), 10)
        .expect_err("the batch pool is full");
    assert_eq!(code(&full), "RC-617");
    a.reserve(&s, &pending("q:step", None), 10)
        .expect("the interactive pool is protected");
}

/// Test 5. A denied request never runs inline instead: under repeated rate denials through the
/// gate, the inner dispatcher has run only the one admitted request.
#[test]
fn admit_no_inline_fallback() {
    let mut config = AdmissionConfig::reference_default();
    config.principal_quota.rate_tokens_per_window = 1;
    let (gate, token) = gate(config);
    let admitted = serve(&gate, &pending("q:1", Some(token.as_str())));
    assert_eq!(admitted["event"], "test.ok/1");
    for n in 2..=4 {
        let denied = serve(&gate, &pending(&format!("q:{n}"), Some(token.as_str())));
        assert_eq!(code(&denied), "RC-617");
    }
    assert_eq!(
        gate.inner().calls.get(),
        1,
        "the inline-execution counter counts only the admitted call"
    );
}

/// Test 6. A verb whose row declares a terminal code gets that code, not a retryable RC-617.
#[test]
fn admit_terminal_code_per_registry() {
    let mut config = AdmissionConfig::reference_default();
    config.principal_quota.max_inflight = 1;
    let policy = VerbDenialPolicy::terminal_registered(RefusalCode::RC_610).expect("RC-610");
    let verb = SchemaId::new("world.list", 1).expect("schema id");
    config.verb_policies.insert(verb, policy);
    let mut a = admission(config);
    let s = session("s:1", SessionSurface::Cli);
    a.reserve(&s, &job("q:1"), 10).expect("first");
    a.hold("job:1");
    let denied = a.reserve(&s, &job("q:2"), 10).expect_err("over the cap");
    assert_eq!(code(&denied), "RC-610");
}

/// Test 7. After a writer escalation a mutating verb is RC-612 at exit 4; reads still run.
#[test]
fn admit_degraded_rc612() {
    let mut a = admission(AdmissionConfig::reference_default());
    let s = session("s:1", SessionSurface::Cli);
    a.degrade();
    // world.close takes an idempotency key, which travels in the input.
    let close = line(registry(), "q:1", "world.close", json!({"key": "K"}), None);
    let denied = a.reserve(&s, &close, 10).expect_err("read-only");
    assert_eq!(code(&denied), "RC-612");
    assert_eq!(denied["exit"], 4);
    a.reserve(&s, &pending("q:2", None), 10)
        .expect("a read still runs");
    a.settle(Some(&json!({"ok": true})), 11);
    a.restore();
    a.reserve(&s, &close, 12).expect("restored");
}

/// Test 8. A saturating run leaves refusal counts and time to first response in the metrics.
#[test]
fn admit_metrics_reported() {
    let mut config = AdmissionConfig::reference_default();
    config.principal_quota.max_inflight = 1;
    let mut a = admission(config);
    let s = session("s:1", SessionSurface::Cli);
    a.reserve(&s, &pending("q:1", None), 10).expect("first");
    a.settle(Some(&json!({"ok": true})), 14);
    a.reserve(&s, &job("q:2"), 20).expect("second");
    a.hold("job:2");
    a.reserve(&s, &job("q:3"), 20).expect_err("saturated");
    let m = a.metrics();
    assert_eq!(m.total_refusals, 1);
    assert_eq!(m.refusal_counts.values().sum::<u64>(), 1);
    assert_eq!(m.first_response_count, 1);
    assert_eq!(m.ttfr_ms_max, 4);
}

/// Test 9. Every denial reason maps to its code with the controller's retry estimate.
#[test]
fn admit_denied_mapping_exhaustive() {
    let reasons = [
        DenialReason::Rate,
        DenialReason::Inflight,
        DenialReason::Queue,
        DenialReason::Budget(BudgetKind::InputBytes),
        DenialReason::Bulkhead(BulkheadScope::Agent(A)),
        DenialReason::Bulkhead(BulkheadScope::DeploymentLane(LOCAL_LANE.to_owned())),
        DenialReason::StoreReservationFault("disk full".to_owned()),
    ];
    for reason in reasons {
        let denied = AdmissionDenied::Retryable {
            reason: reason.clone(),
            code: RefusalCode::RC_617,
            retry_after_ms: 250,
        };
        let reply = denial_reply("q:1", Mode::Sim, &denied);
        assert_eq!(code(&reply), "RC-617", "{reason:?}");
        assert_eq!(reply["exit"], 4, "{reason:?}");
        assert_eq!(
            reply["refusal"]["retry"],
            json!({"kind": "after", "ms": 250})
        );
        assert!(reply["data"]["why"].as_str().is_some_and(|w| !w.is_empty()));
    }
    let terminal = AdmissionDenied::Terminal {
        reason: DenialReason::Inflight,
        code: RefusalCode::RC_610,
    };
    let reply = denial_reply("q:1", Mode::Sim, &terminal);
    assert_eq!(code(&reply), "RC-610");
    assert_ne!(
        reply["refusal"]["retry"],
        json!({"kind": "after", "ms": 250})
    );
}
