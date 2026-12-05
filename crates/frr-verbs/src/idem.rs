//! Idempotency keys and receipts (BD-0054; plan §31.8 idempotency row, §31.9, §31.12).
//!
//! The client mints and journals a key before sending; the server resolves an existing key before
//! any transient precondition (so a lost reply never becomes a spurious RC-608) and replays the
//! original receipt bytes, marked `replayed`, when every stored field is still authorized. A key is
//! scoped by principal, compartment, session, world generation and verb, and binds the canonical
//! payload: the same key with another payload is RC-609. Idempotency confers no authority (ID-51).
//!
//! `IdemKey` (frr-core, BD-0012.5), `RetryDisposition` and `RequestRef` (this crate's envelope,
//! BD-0052) and `RetryClass`, `RcCode` and `Refusal` (frr-core::refusal, BD-0014) are imported, never
//! redeclared (CV-14). `IdemStore`, `KeyScope` and `Resolution` are HYPOTHESIS names.

use std::collections::BTreeMap;
use std::fmt;

use frr_core::digest::Digest;
use frr_core::ids::{IdemKey, PrincipalId};
use frr_core::refusal::{RcCode, Refusal, RefusalCode};

use crate::VerbName;

/// Schema id of [`DurableDisposition`]'s canonical bytes (HYPOTHESIS).
pub const DISPOSITION_SCHEMA: &str = "frr.idem.disposition/1";
/// Schema id of the replay wrapper's data.
pub const REPLAY_SCHEMA: &str = "frr.replay/1";
/// RC-608: commit against a stale belief revision.
pub const RC_STALE_REVISION: u16 = 608;
/// RC-609: idempotency key reused with a different payload.
pub const RC_KEY_PAYLOAD_MISMATCH: u16 = 609;
/// Retention floor for a key and its disposition (TARGET): 24 h, or the session's life if longer.
pub const RETENTION_MS: u64 = 24 * 60 * 60 * 1000;

/// The durable outcome recorded under a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurableDisposition {
    InProgress,
    Committed,
    Refused(RcCode),
    /// Only the original durable writer may produce this.
    FinalNoMutation {
        witness: Digest,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    Empty,
    UnknownTag(u8),
    Truncated { tag: u8, need: usize, got: usize },
    Trailing { tag: u8, extra: usize },
    UnregisteredCode(u16),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{DISPOSITION_SCHEMA}: {self:?}")
    }
}

impl std::error::Error for DecodeError {}

/// Declaration-order tags; the mutant swaps two to show the golden vectors and round-trip catch it.
const fn tag_of(d: &DurableDisposition) -> u8 {
    let reordered = cfg!(feature = "mut-idem-disposition-tag-reordered");
    match d {
        DurableDisposition::InProgress => 0,
        DurableDisposition::Committed => {
            if reordered {
                2
            } else {
                1
            }
        }
        DurableDisposition::Refused(_) => {
            if reordered {
                1
            } else {
                2
            }
        }
        DurableDisposition::FinalNoMutation { .. } => 3,
    }
}

impl DurableDisposition {
    /// One canonical encoding: a tag in declaration order, then the code as a big-endian `u16`
    /// (`Refused`) or the 32-byte witness (`FinalNoMutation`), and nothing else.
    pub fn to_canonical_bytes(&self) -> Vec<u8> {
        if cfg!(feature = "mut-idem-disposition-tag-reordered") {
            eprintln!(
                "MUTANT_ACTIVATED: mut-idem-disposition-tag-reordered (Committed and Refused tags swapped)"
            );
        }
        let mut out = vec![tag_of(self)];
        match self {
            Self::Refused(code) => out.extend_from_slice(&code.raw().to_be_bytes()),
            Self::FinalNoMutation { witness } => out.extend_from_slice(witness.as_bytes()),
            Self::InProgress | Self::Committed => {}
        }
        out
    }

    /// Strict decode: an unknown tag, a short body or a trailing byte is refused.
    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let (&tag, body) = bytes.split_first().ok_or(DecodeError::Empty)?;
        let need = match tag {
            0 | 1 => 0,
            2 => 2,
            3 => 32,
            other => return Err(DecodeError::UnknownTag(other)),
        };
        if body.len() < need {
            return Err(DecodeError::Truncated {
                tag,
                need,
                got: body.len(),
            });
        }
        if body.len() > need {
            return Err(DecodeError::Trailing {
                tag,
                extra: body.len() - need,
            });
        }
        Ok(match tag {
            0 => Self::InProgress,
            1 => Self::Committed,
            2 => {
                let raw = u16::from_be_bytes([body[0], body[1]]);
                Self::Refused(
                    RefusalCode::from_registered(raw).ok_or(DecodeError::UnregisteredCode(raw))?,
                )
            }
            _ => Self::FinalNoMutation {
                witness: Digest::from_slice(body).map_err(|_| DecodeError::Truncated {
                    tag,
                    need,
                    got: body.len(),
                })?,
            },
        })
    }
}

/// The data of `frr.replay/1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayData {
    /// The original receipt's bytes, decoded as UTF-8 (NDJSON framing excluded); `replayed: true`.
    Exact { receipt_utf8: String },
    /// The authorized recovery status, without receipt bytes.
    Status(DurableDisposition),
    /// A scoped refusal; the operation is preserved.
    Refused(Refusal),
}

/// The scope a key is resolved in (HYPOTHESIS shapes for compartment and session).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyScope {
    pub principal: PrincipalId,
    pub compartment: String,
    pub session: String,
    pub world_generation: u64,
    pub verb: VerbName,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    New,
    Replay {
        disp: DurableDisposition,
        receipt: Vec<u8>,
    },
    /// RC-609.
    Mismatch,
}

/// The store contract `frrd`'s durable store adopts (BD-0164); this crate ships a reference store and
/// the conformance suite.
pub trait IdemStore {
    /// Resolve before any transient precondition.
    fn resolve(&self, scope: &KeyScope, key: &IdemKey, payload: &Digest) -> Resolution;
    /// Record the payload digest, disposition and immutable receipt bytes together.
    fn record(
        &mut self,
        scope: &KeyScope,
        key: &IdemKey,
        payload: &Digest,
        disp: DurableDisposition,
        receipt: &[u8],
    );
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Row {
    payload: Digest,
    /// The disposition is kept only as its canonical bytes, as frr-store's `IdemRow` keeps it.
    disp_bytes: Vec<u8>,
    receipt: Vec<u8>,
    recorded_ms: u64,
}

/// The in-process reference store, with a test clock (no wall clock: this crate is strict).
#[derive(Debug, Clone, Default)]
pub struct MemoryIdemStore {
    rows: BTreeMap<(KeyScope, [u8; 32]), Row>,
    /// Session lifetimes; a key is kept for its session's life and at least [`RETENTION_MS`].
    session_end_ms: BTreeMap<String, u64>,
    pub now_ms: u64,
}

impl MemoryIdemStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Declare when a session ends (rows of a live session are never expired).
    pub fn set_session_end(&mut self, session: &str, end_ms: u64) {
        self.session_end_ms.insert(session.to_owned(), end_ms);
    }

    /// Drop rows past both the 24 h floor and their session's life.
    pub fn expire(&mut self) {
        let now = self.now_ms;
        let ends = self.session_end_ms.clone();
        self.rows.retain(|(scope, _), row| {
            let floor = row.recorded_ms.saturating_add(RETENTION_MS);
            let session = ends.get(&scope.session).copied().unwrap_or(0);
            now < floor.max(session)
        });
    }

    /// `op.status`: every recorded scope holding `key`, with its disposition (the caller selects the
    /// original scope before recovery completes).
    pub fn status_by_key(&self, key: &IdemKey) -> Vec<(KeyScope, DurableDisposition)> {
        self.rows
            .iter()
            .filter(|((_, k), _)| *k == key.to_bytes())
            .map(|((s, _), r)| (s.clone(), decode_row(&r.disp_bytes)))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

impl IdemStore for MemoryIdemStore {
    fn resolve(&self, scope: &KeyScope, key: &IdemKey, payload: &Digest) -> Resolution {
        match self.rows.get(&(scope.clone(), key.to_bytes())) {
            None => Resolution::New,
            Some(r) if r.payload != *payload => Resolution::Mismatch,
            Some(r) => Resolution::Replay {
                disp: decode_row(&r.disp_bytes),
                receipt: r.receipt.clone(),
            },
        }
    }

    fn record(
        &mut self,
        scope: &KeyScope,
        key: &IdemKey,
        payload: &Digest,
        disp: DurableDisposition,
        receipt: &[u8],
    ) {
        self.rows.insert(
            (scope.clone(), key.to_bytes()),
            Row {
                payload: *payload,
                disp_bytes: disp.to_canonical_bytes(),
                receipt: receipt.to_vec(),
                recorded_ms: self.now_ms,
            },
        );
    }
}

/// A row's own canonical bytes must decode; anything else is a store-integrity bug.
fn decode_row(bytes: &[u8]) -> DurableDisposition {
    DurableDisposition::from_canonical_bytes(bytes)
        .unwrap_or_else(|e| panic!("stored disposition bytes do not decode: {e}"))
}

/// What the server step answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Served {
    /// No key on a state-changing request: exit 2, no refusal code (the server never mints).
    Usage,
    /// A retry: the wrapper's data, with `replayed: true` when it is `Exact`.
    Replay(ReplayData),
    /// A refusal code (RC-609 for a payload mismatch, or the precondition's own code).
    Refused(RcCode),
    /// The first execution: its disposition and receipt bytes.
    Done {
        disp: DurableDisposition,
        receipt: Vec<u8>,
    },
}

/// The reference server step for one state-changing request: resolve the key first, then the
/// transient precondition, then execute and record. `disclosed` says whether every stored receipt
/// field is still authorized for the caller.
pub fn serve_mutation(
    store: &mut dyn IdemStore,
    scope: &KeyScope,
    key: Option<&IdemKey>,
    payload: &Digest,
    precondition: &dyn Fn() -> Result<(), RcCode>,
    execute: &mut dyn FnMut() -> (DurableDisposition, Vec<u8>),
    disclosed: &dyn Fn(&[u8]) -> bool,
) -> Served {
    let Some(key) = key else { return Served::Usage };
    match store.resolve(scope, key, payload) {
        Resolution::Mismatch => return Served::Refused(code(RC_KEY_PAYLOAD_MISMATCH)),
        Resolution::Replay { disp, receipt } => {
            return Served::Replay(match (disp, String::from_utf8(receipt)) {
                (DurableDisposition::Committed, Ok(text)) if disclosed(text.as_bytes()) => {
                    ReplayData::Exact { receipt_utf8: text }
                }
                (d, _) => ReplayData::Status(d),
            });
        }
        Resolution::New => {}
    }
    if let Err(c) = precondition() {
        return Served::Refused(c);
    }
    store.record(scope, key, payload, DurableDisposition::InProgress, &[]);
    let (disp, receipt) = execute();
    store.record(scope, key, payload, disp, &receipt);
    Served::Done { disp, receipt }
}

fn code(raw: u16) -> RcCode {
    RefusalCode::from_registered(raw).unwrap_or_else(|| panic!("RC-{raw} is registered"))
}

/// The conformance suite `frrd`'s durable store must pass (BD-0164 adopts it; BD-0167 proves
/// PO-CAB-6 through the daemon).
pub mod conformance {
    use super::{
        DurableDisposition, IdemStore, KeyScope, RC_KEY_PAYLOAD_MISMATCH, RC_STALE_REVISION,
        ReplayData, Served, code, serve_mutation,
    };
    use crate::VerbName;
    use frr_core::digest::Digest;
    use frr_core::ids::{IdemKey, PrincipalId};
    use frr_core::refusal::RcCode;
    use std::cell::Cell;

    /// The server step under test: [`serve_mutation`] or a planted variant.
    pub type ServeFn = fn(
        &mut dyn IdemStore,
        &KeyScope,
        Option<&IdemKey>,
        &Digest,
        &dyn Fn() -> Result<(), RcCode>,
        &mut dyn FnMut() -> (DurableDisposition, Vec<u8>),
        &dyn Fn(&[u8]) -> bool,
    ) -> Served;

    /// Golden canonical bytes (also checked in under `tests/fixtures/idem/`).
    pub const GOLDEN_COMMITTED: [u8; 1] = [0x01];
    pub const GOLDEN_REFUSED_609: [u8; 3] = [0x02, 0x02, 0x61];

    fn scope(principal: u32, generation: u64) -> KeyScope {
        KeyScope {
            principal: PrincipalId::new(principal),
            compartment: "c1".into(),
            session: "s1".into(),
            world_generation: generation,
            verb: VerbName("decide.commit".into()),
        }
    }

    /// Run the suite against `store` through the reference server step.
    pub fn run(store: &mut dyn IdemStore) -> Result<(), Vec<String>> {
        run_with(store, serve_mutation)
    }

    /// Run the suite against `store` through `serve`.
    pub fn run_with(store: &mut dyn IdemStore, serve: ServeFn) -> Result<(), Vec<String>> {
        let mut fails = Vec::new();
        let mut check = |ok: bool, what: &str| {
            if !ok {
                fails.push(what.to_owned());
            }
        };
        let receipt = br#"{"event":"frr.decide.commit/1","data":{"committed":true}}"#.to_vec();
        let (a, k, p) = (
            scope(1, 1),
            IdemKey::from_digest(Digest::hash(b"conformance-key")),
            Digest::hash(b"payload-P"),
        );
        let runs = Cell::new(0u32);
        let stale = Cell::new(false);
        let pre = || {
            if stale.get() {
                Err(code(RC_STALE_REVISION))
            } else {
                Ok(())
            }
        };
        let all = |_: &[u8]| true;
        let mut exec = || {
            runs.set(runs.get() + 1);
            (DurableDisposition::Committed, receipt.clone())
        };

        // First execution, then an exact retry after the revision moved: the original receipt bytes,
        // no second execution, no RC-608.
        let first = serve(store, &a, Some(&k), &p, &pre, &mut exec, &all);
        check(
            matches!(
                first,
                Served::Done {
                    disp: DurableDisposition::Committed,
                    ..
                }
            ),
            "first execution commits",
        );
        stale.set(true);
        match serve(store, &a, Some(&k), &p, &pre, &mut exec, &all) {
            Served::Replay(ReplayData::Exact { receipt_utf8 }) => check(
                receipt_utf8.as_bytes() == receipt.as_slice(),
                "replayed receipt bytes are the original bytes",
            ),
            Served::Refused(c) if c.raw() == RC_STALE_REVISION => {
                check(false, "key resolved before the revision check (got RC-608)")
            }
            other => check(
                false,
                &format!("exact retry replays the original receipt (got {other:?})"),
            ),
        }
        check(runs.get() == 1, "no second execution on a retry");

        // Same key, different payload: RC-609, original untouched.
        let other = serve(
            store,
            &a,
            Some(&k),
            &Digest::hash(b"payload-P2"),
            &pre,
            &mut exec,
            &all,
        );
        check(
            matches!(other, Served::Refused(c) if c.raw() == RC_KEY_PAYLOAD_MISMATCH),
            "a different payload is RC-609",
        );
        check(runs.get() == 1, "RC-609 executes nothing");

        // Another principal, same key bytes: a new key in its own scope.
        stale.set(false);
        let b = serve(store, &scope(2, 1), Some(&k), &p, &pre, &mut exec, &all);
        check(
            matches!(b, Served::Done { .. }),
            "the same key bytes in another principal's scope are new",
        );

        // No key: usage error; the server never mints.
        check(
            matches!(
                serve(store, &a, None, &p, &pre, &mut exec, &all),
                Served::Usage
            ),
            "a request without a key is a usage error",
        );

        // Golden disposition bytes survive record/resolve unchanged.
        let g = scope(3, 1);
        let gk = IdemKey::from_digest(Digest::hash(b"golden"));
        store.record(
            &g,
            &gk,
            &p,
            DurableDisposition::Refused(code(RC_KEY_PAYLOAD_MISMATCH)),
            b"r",
        );
        check(
            DurableDisposition::Refused(code(RC_KEY_PAYLOAD_MISMATCH)).to_canonical_bytes()
                == GOLDEN_REFUSED_609,
            "Refused(RC-609) encodes to its golden bytes",
        );
        check(
            DurableDisposition::Committed.to_canonical_bytes() == GOLDEN_COMMITTED,
            "Committed encodes to its golden bytes",
        );
        match store.resolve(&g, &gk, &p) {
            super::Resolution::Replay { disp, receipt } => {
                check(
                    disp.to_canonical_bytes() == GOLDEN_REFUSED_609,
                    "the store returns the disposition's bytes unchanged",
                );
                check(receipt == b"r", "the store returns the receipt unchanged");
            }
            other => check(
                false,
                &format!("a recorded key resolves as a replay (got {other:?})"),
            ),
        }
        if fails.is_empty() { Ok(()) } else { Err(fails) }
    }
}
