use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use frr_core::digest::Digest;
use frr_core::ids::{Mode, PrincipalId};
use frr_runtime::admission::SessionSurface;
use frr_verbs::VerbName;
use frr_verbs::idem::{DurableDisposition, KeyScope, Resolution, conformance};
use serde_json::{Value, json};

use super::*;
use crate::session::{
    Failure, Gate, Grant, Opened, Principals, SessionRecord, Sessions, TOKEN_TTL_MS,
};
use crate::socket::{Dispatch, JobHandle, Peer, ProfileKind, Request, parse_request, registry};

const ME: Peer = Peer { uid: 501 };
const A: PrincipalId = PrincipalId::new(1);
const B: PrincipalId = PrincipalId::new(2);
const CAPS: [&str; 2] = ["decide:run", "op:read"];
const REQUEST: &[u8] = br#"{"verb":"decide.commit","input":{"belief":"b:1"}}"#;
const RECEIPT: &[u8] = br#"{"event":"frr.decide.commit/1","data":{"committed":true}}"#;

fn caps(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|c| (*c).to_owned()).collect()
}

fn principals() -> Principals {
    let mut p = Principals::default();
    p.entitle(A, "ca", CAPS);
    p.entitle(B, "cb", CAPS);
    p
}

fn scope(principal: PrincipalId, compartment: &str, session: &str) -> KeyScope {
    KeyScope {
        principal,
        compartment: compartment.to_owned(),
        session: session.to_owned(),
        world_generation: 1,
        verb: VerbName("decide.commit".to_owned()),
    }
}

fn keyed(key: &'static str, scope: KeyScope) -> Keyed<'static> {
    Keyed {
        scope,
        key,
        request: REQUEST,
    }
}

/// A later session of `principal` in `compartment`, holding every test capability.
fn caller(principal: PrincipalId, compartment: &str) -> SessionRecord {
    SessionRecord {
        id: "s:9".to_owned(),
        peer_uid: ME.uid,
        principal,
        compartment: compartment.to_owned(),
        caps: caps(&CAPS),
        v: 1,
        surface: SessionSurface::Cli,
        token_digest: Digest::hash(b"s:9"),
        expires_ms: u64::MAX,
    }
}

/// Begin `req` and commit it with [`RECEIPT`].
fn commit(ledger: &mut Ledger, req: &Keyed<'_>) {
    assert_eq!(ledger.begin(req).expect("begin"), Resolution::New);
    ledger
        .finish(req, DurableDisposition::Committed, RECEIPT)
        .expect("commit");
}

fn by_key(ledger: &Ledger, who: &SessionRecord, key: &str) -> Result<OpStatus, Failure> {
    ledger.status(who, &caps(&CAPS), &json!({"key": key}))
}

fn by_ref(ledger: &Ledger, who: &SessionRecord, reference: &str) -> Result<OpStatus, Failure> {
    ledger.status(who, &caps(&CAPS), &json!({"request_ref": reference}))
}

fn disposition(status: &OpStatus) -> Option<DurableDisposition> {
    match status {
        OpStatus::Resolved { disposition, .. } => Some(*disposition),
        OpStatus::Unresolved { disposition, .. } => *disposition,
        OpStatus::Matches(_) => None,
    }
}

fn refused<T>(result: Result<T, Failure>) -> Option<u16> {
    result.err().and_then(|failure| failure.code())
}

fn scratch(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("frrd-o-{}-{n}-{name}", std::process::id()));
    fs::create_dir_all(&dir).expect("scratch directory");
    dir.join("ledger")
}

fn reopen(path: &Path) -> Ledger {
    Ledger::open(path, registry()).expect("the ledger replays")
}

fn grant(principal: PrincipalId, compartment: &str) -> Grant {
    Grant {
        peer_uid: ME.uid,
        principal,
        compartment: compartment.to_owned(),
        profile: ProfileKind::Deployed,
        caps: caps(&CAPS),
        expires_ms: 1_000_000,
    }
}

fn open(
    sessions: &mut Sessions,
    principals: &Principals,
    principal: PrincipalId,
    compartment: &str,
    now_ms: u64,
) -> Opened {
    let secret = sessions
        .provision(grant(principal, compartment))
        .expect("a grant");
    let body = json!({"versions": [1], "grant": secret});
    sessions
        .hello(principals, ME, &body, now_ms)
        .expect("a session")
}

fn op_status(input: Value, token: &str) -> Request<'static> {
    let line = json!({"v": 1, "req": "q:1", "verb": "op.status", "input": input, "token": token});
    parse_request(registry(), line.to_string().as_bytes()).expect("a registered request")
}

/// The gate answers `op.status` from its ledger, so nothing reaches this dispatcher.
struct Unreached;

impl Dispatch for Unreached {
    fn call(&self, _peer: Peer, _request: &Request<'_>) -> Value {
        panic!("op.status reached the inner dispatcher")
    }

    fn submit(&self, _peer: Peer, _handle: &JobHandle, _request: &Request<'_>) {
        panic!("op.status is inline")
    }
}

/// Test 1. After the token expires, a new session's `op.status --key` reports the commit, with its
/// receipt, and the read changes nothing.
#[test]
fn opstatus_after_expiry() {
    let principals = principals();
    let mut sessions = Sessions::in_memory(ProfileKind::Deployed, 1_000);
    let first = open(&mut sessions, &principals, A, "ca", 0);
    let mut ledger = Ledger::in_memory(registry());
    commit(&mut ledger, &keyed("K", scope(A, "ca", &first.session.id)));
    let gate = Gate::new(sessions, principals, Unreached, || 5_000).with_ledger(ledger);

    let stale = op_status(json!({"key": "K"}), &first.token);
    let expired = gate.admit(ME, &stale).expect_err("the first token expired");
    assert_eq!(expired["refusal"]["code"], "RC-313");

    let second = {
        let principals = gate.principals();
        open(&mut gate.sessions(), &principals, A, "ca", 5_000)
    };
    assert_ne!(second.session.id, first.session.id);
    let before = gate.ledger().expect("a ledger").state_digest();
    let request = op_status(json!({"key": "K"}), &second.token);
    gate.admit(ME, &request).expect("admitted");
    let reply = gate.call(ME, &request);
    assert_eq!(reply["event"], "frr.op.status/1", "{reply}");
    assert_eq!(reply["exit"], 0);
    let data = &reply["data"];
    assert_eq!(data["status"], "resolved", "{reply}");
    assert_eq!(data["disposition"]["kind"], "committed");
    assert_eq!(data["request"]["session"], first.session.id.as_str());
    let receipt = data["receipt_utf8"].as_str().map(str::as_bytes);
    assert_eq!(receipt, Some(RECEIPT));
    assert_eq!(gate.ledger().expect("a ledger").state_digest(), before);
}

/// Test 2. A restarted ledger answers `op.status --request-ref` with the original disposition.
#[test]
fn opstatus_after_restart() {
    let path = scratch("restart");
    let req = keyed("K", scope(A, "ca", "s:1"));
    let reference = req.request_ref();
    assert!(
        reference.starts_with("req-") && reference.len() == 36,
        "{reference}"
    );
    let digest = {
        let mut ledger = reopen(&path);
        commit(&mut ledger, &req);
        ledger.state_digest()
    };
    let ledger = reopen(&path);
    assert_eq!(
        ledger.state_digest(),
        digest,
        "replay rebuilds the same state"
    );
    let status = by_ref(&ledger, &caller(A, "ca"), &reference).expect("an answer");
    let OpStatus::Resolved {
        found,
        disposition,
        receipt_utf8,
    } = status
    else {
        panic!("the commit resolves after a restart");
    };
    assert_eq!(disposition, DurableDisposition::Committed);
    assert_eq!(found.request_ref, reference);
    assert_eq!(receipt_utf8.as_deref().map(str::as_bytes), Some(RECEIPT));
    assert_eq!(ledger.state_digest(), digest);
}

/// Test 3. Another principal, or the same principal in another compartment, is refused with
/// RC-302 at exit 7, and the reply discloses nothing of the request.
#[test]
fn opstatus_other_principal_refused() {
    let mut ledger = Ledger::in_memory(registry());
    let req = keyed("K", scope(A, "ca", "s:1"));
    commit(&mut ledger, &req);
    for who in [caller(B, "cb"), caller(A, "cx")] {
        let answers = [
            by_key(&ledger, &who, "K"),
            by_ref(&ledger, &who, &req.request_ref()),
        ];
        for answer in answers {
            let failure = answer.err().expect("refused");
            assert_eq!(failure.code(), Some(302));
            let reply = failure.reply("q:1", Mode::Sim);
            assert_eq!(reply["exit"], 7, "{reply}");
            for field in ["disposition", "receipt_utf8", "request"] {
                assert!(reply["data"].get(field).is_none(), "{reply}");
            }
            assert!(
                !reply.to_string().contains("frr.decide.commit/1"),
                "{reply}"
            );
        }
    }
}

/// Test 4. A key used in two of A's scopes returns both and nothing of B's, without a
/// disposition; selecting one by reference resolves it.
#[test]
fn opstatus_bare_key_multi_match() {
    let mut ledger = Ledger::in_memory(registry());
    let one = keyed("K", scope(A, "ca", "s:1"));
    let two = keyed("K", scope(A, "ca", "s:2"));
    let theirs = keyed("K", scope(B, "cb", "s:3"));
    for req in [&one, &two, &theirs] {
        commit(&mut ledger, req);
    }
    let a = caller(A, "ca");
    let OpStatus::Matches(found) = by_key(&ledger, &a, "K").expect("an answer") else {
        panic!("a bare key used twice matches twice");
    };
    let sessions: Vec<&str> = found.iter().map(|f| f.session.as_str()).collect();
    assert_eq!(sessions, ["s:1", "s:2"]);
    let json = OpStatus::Matches(found.clone()).to_json();
    assert!(json["matches"][0].get("disposition").is_none(), "{json}");
    assert!(json.get("disposition").is_none(), "{json}");
    let chosen = by_ref(&ledger, &a, &two.request_ref()).expect("an answer");
    let OpStatus::Resolved { found, .. } = chosen else {
        panic!("the selected scope resolves");
    };
    assert_eq!(found.session, "s:2");
}

/// Test 5. A request still in flight is `Unresolved` and no replacement is admitted; a key no row
/// holds is `Unresolved` too.
#[test]
fn opstatus_unresolved_inprogress() {
    let mut ledger = Ledger::in_memory(registry());
    let req = keyed("K", scope(A, "ca", "s:1"));
    assert_eq!(ledger.begin(&req).expect("begin"), Resolution::New);
    let a = caller(A, "ca");
    for answer in [
        by_key(&ledger, &a, "K"),
        by_ref(&ledger, &a, &req.request_ref()),
    ] {
        let status = answer.expect("an answer");
        assert!(
            matches!(
                status,
                OpStatus::Unresolved {
                    reason: IN_PROGRESS,
                    ..
                }
            ),
            "{status:?}"
        );
        assert_eq!(disposition(&status), Some(DurableDisposition::InProgress));
    }
    assert!(!ledger.replacement_allowed(&req.request_ref()));
    let missing = by_key(&ledger, &a, "never-sent").expect("an answer");
    assert_eq!(
        missing,
        OpStatus::Unresolved {
            reason: NO_ROW,
            found: None,
            disposition: None,
        }
    );
}

/// Test 6. Fencing and draining the old scope certifies `FinalNoMutation { witness }`: at once
/// for a request a restart orphaned, and for a running one once its late finish is refused.
#[test]
fn opstatus_final_no_mutation_after_fence() {
    let path = scratch("fence");
    let req = keyed("K", scope(A, "ca", "s:1"));
    let a = caller(A, "ca");
    {
        let mut ledger = reopen(&path);
        assert_eq!(ledger.begin(&req).expect("begin"), Resolution::New);
    }
    let mut ledger = reopen(&path);
    let before = by_key(&ledger, &a, "K").expect("an answer");
    assert!(
        matches!(
            before,
            OpStatus::Unresolved {
                reason: IN_PROGRESS,
                ..
            }
        ),
        "no witness before the fence: {before:?}"
    );
    assert_eq!(ledger.fence("s:1", 1).expect("fenced"), [req.request_ref()]);
    let witness = match by_key(&ledger, &a, "K").expect("an answer") {
        OpStatus::Resolved {
            disposition: DurableDisposition::FinalNoMutation { witness },
            receipt_utf8: None,
            ..
        } => witness,
        other => panic!("a witness after the fence: {other:?}"),
    };
    assert!(ledger.replacement_allowed(&req.request_ref()));
    drop(ledger);
    let again = by_key(&reopen(&path), &a, "K").expect("an answer");
    assert_eq!(
        disposition(&again),
        Some(DurableDisposition::FinalNoMutation { witness })
    );

    // A running request: the fence waits for it, and its refused finish completes the drain.
    let mut ledger = Ledger::in_memory(registry());
    let running = keyed("R", scope(A, "ca", "s:2"));
    assert_eq!(ledger.begin(&running).expect("begin"), Resolution::New);
    assert!(ledger.fence("s:2", 1).expect("fenced").is_empty());
    let draining = by_key(&ledger, &a, "R").expect("an answer");
    assert!(
        matches!(
            draining,
            OpStatus::Unresolved {
                reason: IN_PROGRESS,
                ..
            }
        ),
        "{draining:?}"
    );
    let late = ledger.finish(&running, DurableDisposition::Committed, RECEIPT);
    assert_eq!(refused(late), Some(615));
    let drained = by_key(&ledger, &a, "R").expect("an answer");
    assert!(
        matches!(
            disposition(&drained),
            Some(DurableDisposition::FinalNoMutation { .. })
        ),
        "{drained:?}"
    );
    assert!(ledger.replacement_allowed(&running.request_ref()));
}

/// Test 7. After the fence certified the row, the late original's commit is refused and the
/// disposition stays as filed, across a restart; no new write lands in the fenced scope.
#[test]
fn opstatus_late_original_cannot_commit() {
    let path = scratch("late");
    let req = keyed("K", scope(A, "ca", "s:1"));
    {
        let mut ledger = reopen(&path);
        assert_eq!(ledger.begin(&req).expect("begin"), Resolution::New);
    }
    let mut ledger = reopen(&path);
    let a = caller(A, "ca");
    let unfenced = by_key(&ledger, &a, "K").expect("an answer");
    assert_eq!(disposition(&unfenced), Some(DurableDisposition::InProgress));
    ledger.fence("s:1", 1).expect("fenced");
    let filed = by_key(&ledger, &a, "K").expect("an answer");
    assert!(
        matches!(
            disposition(&filed),
            Some(DurableDisposition::FinalNoMutation { .. })
        ),
        "{filed:?}"
    );
    let late = ledger.finish(&req, DurableDisposition::Committed, RECEIPT);
    assert_eq!(refused(late), Some(615));
    assert_eq!(by_key(&ledger, &a, "K").expect("an answer"), filed);
    let fresh = ledger.begin(&keyed("K2", scope(A, "ca", "s:1")));
    assert_eq!(refused(fresh), Some(615));
    assert!(matches!(
        ledger.begin(&req),
        Ok(Resolution::Replay {
            disp: DurableDisposition::FinalNoMutation { .. },
            ..
        })
    ));
    drop(ledger);
    assert_eq!(by_key(&reopen(&path), &a, "K").expect("an answer"), filed);
}

/// Test 8. No `op.status` call of the kinds tests 1 to 7 make changes the ledger or its journal.
#[test]
fn opstatus_never_mutates() {
    let path = scratch("reads");
    let orphan = keyed("F", scope(A, "ca", "s:3"));
    {
        let mut ledger = reopen(&path);
        assert_eq!(ledger.begin(&orphan).expect("begin"), Resolution::New);
    }
    let mut ledger = reopen(&path);
    ledger.fence("s:3", 1).expect("fenced");
    let mut refs = vec![orphan.request_ref()];
    let rows = [
        keyed("K", scope(A, "ca", "s:1")),
        keyed("K", scope(A, "ca", "s:2")),
        keyed("K", scope(B, "cb", "s:4")),
    ];
    for req in &rows {
        commit(&mut ledger, req);
        refs.push(req.request_ref());
    }
    let open_req = keyed("P", scope(A, "ca", "s:1"));
    assert_eq!(ledger.begin(&open_req).expect("begin"), Resolution::New);
    refs.push(open_req.request_ref());
    refs.push("req-00000000000000000000000000000000".to_owned());

    let journal = fs::read(&path).expect("the journal");
    let digest = ledger.state_digest();
    for who in [caller(A, "ca"), caller(B, "cb"), caller(A, "cx")] {
        for key in ["K", "F", "P", "never-sent"] {
            let _ = by_key(&ledger, &who, key);
            assert_eq!(ledger.state_digest(), digest, "op.status --key {key}");
        }
        for reference in &refs {
            let _ = by_ref(&ledger, &who, reference);
            assert_eq!(ledger.state_digest(), digest, "op.status --request-ref");
        }
        let _ = ledger.status(&who, &caps(&["op:read"]), &json!({"key": "K"}));
        assert_eq!(ledger.state_digest(), digest, "a narrowed read");
    }
    let after = fs::read(&path).expect("the journal");
    assert_eq!(after, journal, "no read appends to the journal");
}

/// Test 9. Once disclosure narrows after the commit, the receipt is withheld and the reply is
/// `Unresolved` with only the permitted status.
#[test]
fn opstatus_reduced_disclosure_unresolved() {
    let mut principals = principals();
    let mut sessions = Sessions::in_memory(ProfileKind::Deployed, TOKEN_TTL_MS);
    let opened = open(&mut sessions, &principals, A, "ca", 0);
    let mut ledger = Ledger::in_memory(registry());
    let req = keyed("K", scope(A, "ca", &opened.session.id));
    commit(&mut ledger, &req);
    let full = by_key(&ledger, &caller(A, "ca"), "K").expect("an answer");
    assert!(
        matches!(
            full,
            OpStatus::Resolved {
                receipt_utf8: Some(_),
                ..
            }
        ),
        "{full:?}"
    );

    principals.entitle(A, "ca", ["op:read"]);
    let gate = Gate::new(sessions, principals, Unreached, || 10).with_ledger(ledger);
    let request = op_status(json!({"key": "K"}), &opened.token);
    gate.admit(ME, &request)
        .expect("op:read still admits op.status");
    let reply = gate.call(ME, &request);
    let data = &reply["data"];
    assert_eq!(data["status"], "unresolved", "{reply}");
    assert_eq!(data["reason"], REDUCED_DISCLOSURE);
    assert_eq!(data["disposition"]["kind"], "committed");
    assert!(data.get("receipt_utf8").is_none(), "{reply}");
    assert!(
        !reply.to_string().contains("frr.decide.commit/1"),
        "{reply}"
    );
}

/// The ledger passes BD-0054's `IdemStore` conformance suite.
#[test]
fn ledger_passes_idem_conformance() {
    let mut ledger = Ledger::in_memory(registry());
    assert_eq!(conformance::run(&mut ledger), Ok(()));
}
