//! BD-0054 store-side tests (1–8, 14–18) on the reference `IdemStore` and the reference server step.
//! The client-journal tests (9–13) live in `frr-cli/tests/journal.rs`.

use std::cell::Cell;

use frr_core::digest::Digest;
use frr_core::ids::{IdemKey, PrincipalId};
use frr_core::refusal::{RcCode, RefusalCode, RetryClass, row};
use frr_verbs::VerbName;
use frr_verbs::idem::conformance::{self, GOLDEN_COMMITTED, GOLDEN_REFUSED_609};
use frr_verbs::idem::{
    DecodeError, DurableDisposition, IdemStore, KeyScope, MemoryIdemStore, RETENTION_MS,
    ReplayData, Resolution, Served, serve_mutation,
};

fn scope(principal: u32, generation: u64) -> KeyScope {
    KeyScope {
        principal: PrincipalId::new(principal),
        compartment: "c1".into(),
        session: "s1".into(),
        world_generation: generation,
        verb: VerbName("decide.commit".into()),
    }
}

fn key(s: &str) -> IdemKey {
    IdemKey::from_digest(Digest::hash(s.as_bytes()))
}

fn rc(raw: u16) -> RcCode {
    RefusalCode::from_registered(raw).unwrap()
}

const RECEIPT: &[u8] = br#"{"event":"frr.decide.commit/1","data":{"dp":"dp:x","committed":true}}"#;

/// One harness: counts executions, flips the revision precondition, and controls disclosure.
struct Harness {
    runs: Cell<u32>,
    stale: Cell<bool>,
    disclosed: Cell<bool>,
}

impl Harness {
    fn new() -> Self {
        Self {
            runs: Cell::new(0),
            stale: Cell::new(false),
            disclosed: Cell::new(true),
        }
    }

    fn serve(
        &self,
        store: &mut dyn IdemStore,
        s: &KeyScope,
        k: Option<&IdemKey>,
        payload: &str,
    ) -> Served {
        let pre = || {
            if self.stale.get() {
                Err(rc(608))
            } else {
                Ok(())
            }
        };
        let mut exec = || {
            self.runs.set(self.runs.get() + 1);
            (DurableDisposition::Committed, RECEIPT.to_vec())
        };
        let disclosed = |_: &[u8]| self.disclosed.get();
        serve_mutation(
            store,
            s,
            k,
            &Digest::hash(payload.as_bytes()),
            &pre,
            &mut exec,
            &disclosed,
        )
    }
}

/// Test 1: an exact retry returns the stored receipt byte for byte (`replayed`), with no second
/// execution.
#[test]
fn retry_returns_original_receipt() {
    let (mut st, h, s, k) = (
        MemoryIdemStore::new(),
        Harness::new(),
        scope(1, 1),
        key("K"),
    );
    assert!(matches!(
        h.serve(&mut st, &s, Some(&k), "P"),
        Served::Done {
            disp: DurableDisposition::Committed,
            ..
        }
    ));
    match h.serve(&mut st, &s, Some(&k), "P") {
        Served::Replay(ReplayData::Exact { receipt_utf8 }) => {
            assert_eq!(receipt_utf8.as_bytes(), RECEIPT)
        }
        other => panic!("expected the original receipt, got {other:?}"),
    }
    assert_eq!(h.runs.get(), 1, "no second mutation");
}

/// Test 2: the same key with another payload is RC-609 (exit 6, retry never); the original
/// disposition is untouched.
#[test]
fn different_payload_rc609() {
    let (mut st, h, s, k) = (
        MemoryIdemStore::new(),
        Harness::new(),
        scope(1, 1),
        key("K"),
    );
    h.serve(&mut st, &s, Some(&k), "P");
    assert_eq!(
        h.serve(&mut st, &s, Some(&k), "P-prime"),
        Served::Refused(rc(609))
    );
    let r = row(rc(609)).unwrap();
    assert_eq!((r.exit.map(|e| e.0), r.retry), (Some(6), RetryClass::Never));
    assert!(matches!(
        st.resolve(&s, &k, &Digest::hash(b"P")),
        Resolution::Replay {
            disp: DurableDisposition::Committed,
            ..
        }
    ));
    assert_eq!(h.runs.get(), 1);
}

/// Test 3: after the belief revision advances, a retry still returns the original disposition, not
/// RC-608.
#[test]
fn key_resolved_before_revision_check() {
    let (mut st, h, s, k) = (
        MemoryIdemStore::new(),
        Harness::new(),
        scope(1, 1),
        key("K"),
    );
    h.serve(&mut st, &s, Some(&k), "P");
    h.stale.set(true);
    assert!(matches!(
        h.serve(&mut st, &s, Some(&k), "P"),
        Served::Replay(ReplayData::Exact { .. })
    ));
    // A fresh key under the stale revision is refused by the precondition.
    assert_eq!(
        h.serve(&mut st, &s, Some(&key("K2")), "P"),
        Served::Refused(rc(608))
    );
}

/// Test 4: a retry while the original is in progress returns `Status(InProgress)` and executes nothing.
#[test]
fn in_progress_replay() {
    let (mut st, h, s, k) = (
        MemoryIdemStore::new(),
        Harness::new(),
        scope(1, 1),
        key("K"),
    );
    st.record(
        &s,
        &k,
        &Digest::hash(b"P"),
        DurableDisposition::InProgress,
        b"",
    );
    assert_eq!(
        h.serve(&mut st, &s, Some(&k), "P"),
        Served::Replay(ReplayData::Status(DurableDisposition::InProgress))
    );
    assert_eq!(h.runs.get(), 0);
}

/// Test 5: with disclosure narrowed after the commit, a retry returns `Status(Committed)` without
/// receipt bytes.
#[test]
fn reduced_disclosure_returns_status() {
    let (mut st, h, s, k) = (
        MemoryIdemStore::new(),
        Harness::new(),
        scope(1, 1),
        key("K"),
    );
    h.serve(&mut st, &s, Some(&k), "P");
    h.disclosed.set(false);
    assert_eq!(
        h.serve(&mut st, &s, Some(&k), "P"),
        Served::Replay(ReplayData::Status(DurableDisposition::Committed))
    );
}

/// Test 6: principal B sending A's key bytes is new in B's scope; A's record is unchanged.
#[test]
fn cross_principal_key_reuse_scoped() {
    let (mut st, h, k) = (MemoryIdemStore::new(), Harness::new(), key("K"));
    h.serve(&mut st, &scope(1, 1), Some(&k), "P");
    assert_eq!(
        st.resolve(&scope(2, 1), &k, &Digest::hash(b"P")),
        Resolution::New
    );
    assert!(matches!(
        h.serve(&mut st, &scope(2, 1), Some(&k), "P"),
        Served::Done { .. }
    ));
    assert_eq!(h.runs.get(), 2);
    assert!(matches!(
        st.resolve(&scope(1, 1), &k, &Digest::hash(b"P")),
        Resolution::Replay { .. }
    ));
}

/// Test 7: after a world-generation change the same key is new, and the old record stays readable
/// through `op.status`.
#[test]
fn scope_includes_world_generation() {
    let (mut st, h, k) = (MemoryIdemStore::new(), Harness::new(), key("K"));
    h.serve(&mut st, &scope(1, 1), Some(&k), "P");
    assert!(matches!(
        h.serve(&mut st, &scope(1, 2), Some(&k), "P"),
        Served::Done { .. }
    ));
    let status = st.status_by_key(&k);
    assert_eq!(status.len(), 2);
    assert!(
        status
            .iter()
            .any(|(s, d)| s.world_generation == 1 && *d == DurableDisposition::Committed)
    );
}

/// Test 8: a state-changing request without a key is a usage error (exit 2, no code); nothing runs.
#[test]
fn server_never_mints() {
    let (mut st, h) = (MemoryIdemStore::new(), Harness::new());
    assert_eq!(h.serve(&mut st, &scope(1, 1), None, "P"), Served::Usage);
    assert!(st.is_empty() && h.runs.get() == 0);
}

/// Test 14: an applied repair sent under the original key is RC-609 (a repair is a fresh preparation).
#[test]
fn repair_under_old_key_refused() {
    let (mut st, h, s, k) = (
        MemoryIdemStore::new(),
        Harness::new(),
        scope(1, 1),
        key("K"),
    );
    h.serve(&mut st, &s, Some(&k), r#"{"action":"a1"}"#);
    assert_eq!(
        h.serve(
            &mut st,
            &s,
            Some(&k),
            r#"{"action":"a1","apply_repair":"r1"}"#
        ),
        Served::Refused(rc(609))
    );
    assert!(matches!(
        h.serve(
            &mut st,
            &s,
            Some(&key("K-fresh")),
            r#"{"action":"a1","apply_repair":"r1"}"#
        ),
        Served::Done { .. }
    ));
}

/// Test 15: a key is kept for at least 24 h (and its session's life); at 23 h 59 min a retry replays.
#[test]
fn retention_window() {
    let (mut st, h, s, k) = (
        MemoryIdemStore::new(),
        Harness::new(),
        scope(1, 1),
        key("K"),
    );
    h.serve(&mut st, &s, Some(&k), "P");
    st.now_ms = RETENTION_MS - 60_000;
    st.expire();
    assert!(
        matches!(h.serve(&mut st, &s, Some(&k), "P"), Served::Replay(_)),
        "23 h 59 min"
    );
    st.set_session_end("s1", RETENTION_MS + 3_600_000);
    st.now_ms = RETENTION_MS + 60_000;
    st.expire();
    assert!(
        matches!(h.serve(&mut st, &s, Some(&k), "P"), Served::Replay(_)),
        "a live session keeps its keys"
    );
    st.now_ms = RETENTION_MS + 7_200_000;
    st.expire();
    assert!(
        st.is_empty(),
        "past both the 24 h floor and the session's end"
    );
    assert_eq!(h.runs.get(), 1);
}

// ---------- planted stores for test 16 ----------

/// Resolve never finds the key: every retry executes again.
struct SecondMutationOnRetry(MemoryIdemStore);
/// Resolve ignores the payload: a different request replays the first one's receipt.
struct PayloadUnbound(MemoryIdemStore, Vec<(KeyScope, [u8; 32], Digest)>);
/// Resolve re-renders the receipt instead of returning the stored bytes.
struct ReceiptRerendered(MemoryIdemStore);

impl IdemStore for SecondMutationOnRetry {
    fn resolve(&self, _: &KeyScope, _: &IdemKey, _: &Digest) -> Resolution {
        Resolution::New
    }
    fn record(&mut self, s: &KeyScope, k: &IdemKey, p: &Digest, d: DurableDisposition, r: &[u8]) {
        self.0.record(s, k, p, d, r);
    }
}

impl IdemStore for PayloadUnbound {
    fn resolve(&self, s: &KeyScope, k: &IdemKey, _: &Digest) -> Resolution {
        match self
            .1
            .iter()
            .find(|(ps, pk, _)| ps == s && *pk == k.to_bytes())
        {
            Some((_, _, first)) => self.0.resolve(s, k, first),
            None => Resolution::New,
        }
    }
    fn record(&mut self, s: &KeyScope, k: &IdemKey, p: &Digest, d: DurableDisposition, r: &[u8]) {
        if !self
            .1
            .iter()
            .any(|(ps, pk, _)| ps == s && *pk == k.to_bytes())
        {
            self.1.push((s.clone(), k.to_bytes(), *p));
        }
        self.0.record(s, k, p, d, r);
    }
}

impl IdemStore for ReceiptRerendered {
    fn resolve(&self, s: &KeyScope, k: &IdemKey, p: &Digest) -> Resolution {
        match self.0.resolve(s, k, p) {
            Resolution::Replay { disp, receipt } => {
                let pretty = serde_json::from_slice::<serde_json::Value>(&receipt)
                    .ok()
                    .and_then(|v| serde_json::to_vec_pretty(&v).ok())
                    .unwrap_or(receipt);
                Resolution::Replay {
                    disp,
                    receipt: pretty,
                }
            }
            other => other,
        }
    }
    fn record(&mut self, s: &KeyScope, k: &IdemKey, p: &Digest, d: DurableDisposition, r: &[u8]) {
        self.0.record(s, k, p, d, r);
    }
}

/// A server step that checks the transient precondition before resolving the key.
fn resolve_after_precondition(
    store: &mut dyn IdemStore,
    scope: &KeyScope,
    key: Option<&IdemKey>,
    payload: &Digest,
    precondition: &dyn Fn() -> Result<(), RcCode>,
    execute: &mut dyn FnMut() -> (DurableDisposition, Vec<u8>),
    disclosed: &dyn Fn(&[u8]) -> bool,
) -> Served {
    if let Err(c) = precondition() {
        return Served::Refused(c);
    }
    serve_mutation(store, scope, key, payload, &|| Ok(()), execute, disclosed)
}

/// Test 16: the published suite passes on the reference store and fails on each planted mutant.
#[test]
fn conformance_suite_potency() {
    assert_eq!(conformance::run(&mut MemoryIdemStore::new()), Ok(()));
    let planted: Vec<(&str, Result<(), Vec<String>>)> = vec![
        (
            "second-mutation-on-retry",
            conformance::run(&mut SecondMutationOnRetry(MemoryIdemStore::new())),
        ),
        (
            "payload-unbound",
            conformance::run(&mut PayloadUnbound(MemoryIdemStore::new(), vec![])),
        ),
        (
            "receipt-rerendered",
            conformance::run(&mut ReceiptRerendered(MemoryIdemStore::new())),
        ),
        (
            "resolve-after-precondition",
            conformance::run_with(&mut MemoryIdemStore::new(), resolve_after_precondition),
        ),
    ];
    for (name, result) in planted {
        let fails = result.expect_err(name);
        assert!(!fails.is_empty(), "{name}");
    }
}

/// Test 17: every variant round-trips byte-identically; an unknown tag, a truncated witness and a
/// trailing byte are refused.
#[test]
fn disposition_bytes_roundtrip() {
    let witness = Digest::from_bytes([0xab; 32]);
    for d in [
        DurableDisposition::InProgress,
        DurableDisposition::Committed,
        DurableDisposition::Refused(rc(609)),
        DurableDisposition::FinalNoMutation { witness },
    ] {
        let b = d.to_canonical_bytes();
        let back =
            DurableDisposition::from_canonical_bytes(&b).unwrap_or_else(|e| panic!("{d:?}: {e}"));
        assert_eq!(back, d);
        assert_eq!(back.to_canonical_bytes(), b);
    }
    assert_eq!(
        DurableDisposition::from_canonical_bytes(&[0x04]),
        Err(DecodeError::UnknownTag(4))
    );
    let mut short = DurableDisposition::FinalNoMutation { witness }.to_canonical_bytes();
    short.pop();
    assert!(matches!(
        DurableDisposition::from_canonical_bytes(&short),
        Err(DecodeError::Truncated { .. })
    ));
    let mut long = DurableDisposition::Committed.to_canonical_bytes();
    long.push(0);
    assert!(matches!(
        DurableDisposition::from_canonical_bytes(&long),
        Err(DecodeError::Trailing { .. })
    ));
    assert_eq!(
        DurableDisposition::from_canonical_bytes(&[]),
        Err(DecodeError::Empty)
    );
}

fn golden(name: &str) -> Vec<u8> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/idem")
        .join(name);
    let hex = std::fs::read_to_string(p).expect("golden vector");
    let hex = hex.trim();
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
        .collect()
}

/// Test 18: `Committed` and `Refused(RC-609)` encode to the checked-in golden vectors, and the suite
/// carries the same bytes through record and resolve.
#[test]
fn disposition_bytes_golden() {
    assert_eq!(
        DurableDisposition::Committed.to_canonical_bytes(),
        golden("committed.hex")
    );
    assert_eq!(
        DurableDisposition::Refused(rc(609)).to_canonical_bytes(),
        golden("refused_609.hex")
    );
    assert_eq!(golden("committed.hex"), GOLDEN_COMMITTED);
    assert_eq!(golden("refused_609.hex"), GOLDEN_REFUSED_609);
}
