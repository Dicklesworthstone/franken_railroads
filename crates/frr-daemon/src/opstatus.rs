//! `op.status --key | --request-ref` and the original writer's `FinalNoMutation { witness }`
//! (BD-0164.5; plan §31.9 and §33.3 item 5).
//!
//! [`Ledger`] is `frrd`'s durable idempotency store and the only writer of its rows. A keyed
//! request is recorded `InProgress` when it starts and gets its final disposition when it ends,
//! each as a journal line that survives a restart. `op.status` reads the ledger for the caller's
//! principal and compartment in any later session, under current entitlement, and never writes.
//!
//! A fence closes one session's scope at one world generation; no later write there lands, so a
//! late original is refused (RC-615) and its row stays as filed. Once nothing this process started
//! in the scope is still running, the writer certifies each row the fence left `InProgress` as
//! `FinalNoMutation { witness }`. HYPOTHESIS: a row's final record is its commit point, so a row
//! left `InProgress` never committed; gym serving (BD-0164.4) must write world state and the
//! disposition in one journal record for this to hold.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use frr_core::digest::Digest;
use frr_core::ids::{IdemKey, PrincipalId};
use frr_verbs::idem::{DurableDisposition, IdemStore, KeyScope, Resolution};
use frr_verbs::{Registry, VerbName};
use serde_json::{Value, json};

use crate::session::{Failure, Journal, Principals, SessionRecord, Sessions};
use crate::socket::{Peer, Request, envelope, verb_mode};

/// The verb this module answers.
pub const OP_STATUS: &str = "op.status";
/// Domain tag of a witness's preimage (HYPOTHESIS: the plan names no preimage). The preimage is
/// the tag, the fence record's digest, the request reference, the payload digest and the journal
/// head when the writer certified the row.
pub const WITNESS_TAG: &[u8] = b"frr.opstatus.witness/1";
/// `Unresolved` because no row holds the key or reference.
pub const NO_ROW: &str = "no_row";
/// `Unresolved` because the original is still in progress.
pub const IN_PROGRESS: &str = "in_progress";
/// `Unresolved` because a stored field is no longer disclosed to the caller.
pub const REDUCED_DISCLOSURE: &str = "reduced_disclosure";

const EVENT: &str = "frr.op.status";
/// RC-615: the scope is fenced.
const RC_FENCED: u16 = 615;

/// A row's place: its scope and the key's bytes.
type At = (KeyScope, [u8; 32]);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Row {
    request_ref: String,
    payload: Digest,
    disp: DurableDisposition,
    receipt: Vec<u8>,
    recorded_ms: u64,
    /// The capabilities a caller must still hold for the row to be disclosed: the original verb's,
    /// as registered when the row was written.
    disclose: Vec<String>,
}

/// The wire key for a key text, as `frr-cli`'s journal derives it.
pub fn idem_key(text: &str) -> IdemKey {
    IdemKey::from_digest(Digest::hash(text.as_bytes()))
}

/// The reference `frr-cli`'s journal records for a request (`frr_cli::journal::request_ref`): a
/// digest over its verb, key, session, world generation and canonical bytes, written as `req-`
/// and the first 32 hex digits.
pub fn request_ref(
    verb: &str,
    key: &str,
    session: &str,
    world_generation: u64,
    request: &[u8],
) -> String {
    let mut b = Vec::new();
    for part in [
        verb.as_bytes(),
        key.as_bytes(),
        session.as_bytes(),
        &world_generation.to_be_bytes(),
    ] {
        b.extend_from_slice(&(part.len() as u64).to_be_bytes());
        b.extend_from_slice(part);
    }
    b.extend_from_slice(request);
    format!("req-{}", &Digest::hash(&b).to_string()[..32])
}

/// One keyed request as the writer serves it.
#[derive(Debug, Clone)]
pub struct Keyed<'a> {
    pub scope: KeyScope,
    /// The key text the client sent.
    pub key: &'a str,
    /// The canonical request bytes; the payload digest is their hash.
    pub request: &'a [u8],
}

impl Keyed<'_> {
    /// The reference the client journals for this request.
    pub fn request_ref(&self) -> String {
        request_ref(
            &self.scope.verb.0,
            self.key,
            &self.scope.session,
            self.scope.world_generation,
            self.request,
        )
    }

    fn at(&self) -> At {
        (self.scope.clone(), idem_key(self.key).to_bytes())
    }

    fn payload(&self) -> Digest {
        Digest::hash(self.request)
    }
}

/// One authorized match: the request's reference and the scope it was recorded in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub request_ref: String,
    pub session: String,
    pub world_generation: u64,
    pub verb: String,
}

impl Found {
    fn to_json(&self) -> Value {
        json!({
            "request_ref": self.request_ref,
            "session": self.session,
            "world_generation": self.world_generation,
            "verb": self.verb,
        })
    }
}

/// What `op.status` answered (HYPOTHESIS names, from the bead's `OpStatus`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpStatus {
    /// The original request's disposition, with its receipt when it committed.
    Resolved {
        found: Found,
        disposition: DurableDisposition,
        receipt_utf8: Option<String>,
    },
    /// No disposition is provable and no replacement is admitted. When a row was found,
    /// `disposition` is the status the caller may still see.
    Unresolved {
        reason: &'static str,
        found: Option<Found>,
        disposition: Option<DurableDisposition>,
    },
    /// A bare key matched several authorized scopes; recovery selects one by `request_ref`.
    Matches(Vec<Found>),
}

impl OpStatus {
    /// The reply's data (HYPOTHESIS shape: `frr.op.status.output/1` is still a placeholder).
    pub fn to_json(&self) -> Value {
        match self {
            Self::Resolved {
                found,
                disposition,
                receipt_utf8,
            } => {
                let mut v = json!({
                    "status": "resolved",
                    "request": found.to_json(),
                    "disposition": disposition_json(*disposition),
                });
                if let Some(receipt) = receipt_utf8 {
                    v["receipt_utf8"] = json!(receipt);
                }
                v
            }
            Self::Unresolved {
                reason,
                found,
                disposition,
            } => {
                let mut v = json!({"status": "unresolved", "reason": reason});
                if let Some(found) = found {
                    v["request"] = found.to_json();
                }
                if let Some(disposition) = disposition {
                    v["disposition"] = disposition_json(*disposition);
                }
                v
            }
            Self::Matches(found) => json!({
                "status": "matches",
                "matches": found.iter().map(Found::to_json).collect::<Vec<_>>(),
                "why": "the key was used in several scopes; select the original with `request_ref`",
            }),
        }
    }
}

fn disposition_json(d: DurableDisposition) -> Value {
    match d {
        DurableDisposition::InProgress => json!({"kind": "in_progress"}),
        DurableDisposition::Committed => json!({"kind": "committed"}),
        DurableDisposition::Refused(code) => {
            json!({"kind": "refused", "code": format!("RC-{}", code.raw())})
        }
        DurableDisposition::FinalNoMutation { witness } => {
            json!({"kind": "final_no_mutation", "witness": witness.to_string()})
        }
    }
}

/// The scope check, which `mut-opstatus-scope-by-key-only` drops.
fn scope_by_key_only() -> bool {
    let on = cfg!(feature = "mut-opstatus-scope-by-key-only");
    if on {
        eprintln!(
            "MUTANT_ACTIVATED: mut-opstatus-scope-by-key-only (op.status ignored the caller's scope)"
        );
    }
    on
}

fn unresolved(reason: &'static str) -> OpStatus {
    OpStatus::Unresolved {
        reason,
        found: None,
        disposition: None,
    }
}

fn fenced(scope: &KeyScope) -> Failure {
    let why = format!(
        "session `{}` is fenced at world generation {}; the disposition stays as filed",
        scope.session, scope.world_generation
    );
    Failure::refused(RC_FENCED, why)
}

/// `frrd`'s durable idempotency store, and the original writer of every row in it.
pub struct Ledger {
    registry: &'static Registry,
    journal: Option<Journal>,
    rows: BTreeMap<At, Row>,
    by_ref: BTreeMap<String, At>,
    /// Each fenced `(session, world generation)` and its fence record's digest.
    fences: BTreeMap<(String, u64), Digest>,
    /// Requests this process began whose execution has not ended.
    live: BTreeSet<At>,
    /// A running digest over every record, in journal order.
    head: Digest,
    /// The writer's clock in milliseconds, which the caller advances.
    pub now_ms: u64,
}

impl Ledger {
    /// A ledger with no journal, for tests. Disclosure follows `registry`'s verb capabilities.
    pub fn in_memory(registry: &'static Registry) -> Self {
        Self {
            registry,
            journal: None,
            rows: BTreeMap::new(),
            by_ref: BTreeMap::new(),
            fences: BTreeMap::new(),
            live: BTreeSet::new(),
            head: Digest::from_bytes([0; 32]),
            now_ms: 0,
        }
    }

    /// Open or create the ledger journal at `path` and replay it. Nothing is live after a
    /// restart, so every `InProgress` row waits for a fence.
    pub fn open(path: &Path, registry: &'static Registry) -> io::Result<Self> {
        let (journal, records) = Journal::open(path)?;
        let mut ledger = Self::in_memory(registry);
        for record in &records {
            ledger.apply(record).map_err(|e| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{}: {e}", path.display()),
                )
            })?;
        }
        ledger.journal = Some(journal);
        Ok(ledger)
    }

    /// Resolve a keyed request before its preconditions (§33.3 item 5). A new one is recorded
    /// `InProgress` and stays live until [`Ledger::finish`]; in a fenced scope it is refused.
    pub fn begin(&mut self, req: &Keyed<'_>) -> Result<Resolution, Failure> {
        let at = req.at();
        let payload = req.payload();
        if let Some(row) = self.rows.get(&at) {
            return Ok(if row.payload == payload {
                Resolution::Replay {
                    disp: row.disp,
                    receipt: row.receipt.clone(),
                }
            } else {
                Resolution::Mismatch
            });
        }
        if self.is_fenced(&req.scope) {
            return Err(fenced(&req.scope));
        }
        let row = Row {
            request_ref: req.request_ref(),
            payload,
            disp: DurableDisposition::InProgress,
            receipt: Vec::new(),
            recorded_ms: self.now_ms,
            disclose: self.disclosure(&req.scope.verb),
        };
        self.write(row_record(&at, &row))?;
        self.live.insert(at);
        Ok(Resolution::New)
    }

    /// The request's execution ended with `disp` and `receipt`. In a fenced scope nothing lands:
    /// RC-615 answers, the row stays as filed, and a row the fence was waiting on is certified.
    pub fn finish(
        &mut self,
        req: &Keyed<'_>,
        disp: DurableDisposition,
        receipt: &[u8],
    ) -> Result<(), Failure> {
        let at = req.at();
        let was_live = self.live.remove(&at);
        let (payload, open) = match self.rows.get(&at) {
            Some(row) => (row.payload, row.disp == DurableDisposition::InProgress),
            None => {
                let why = format!("{} was never begun", req.request_ref());
                return Err(Failure::Usage(why));
            }
        };
        if self.is_fenced(&req.scope) {
            if was_live && open {
                self.certify(&at)?;
            }
            return Err(fenced(&req.scope));
        }
        if payload != req.payload() || !open {
            let why = format!("{} has no open execution", req.request_ref());
            return Err(Failure::Usage(why));
        }
        let mut row = self.rows[&at].clone();
        row.disp = disp;
        row.receipt = receipt.to_vec();
        row.recorded_ms = self.now_ms;
        self.write(row_record(&at, &row))
    }

    /// Fence `session`'s scope at `generation`, so no later write there lands, and certify every
    /// row in it that is `InProgress` with nothing still running. A running one is certified when
    /// its late finish is refused. Returns the references certified now.
    pub fn fence(&mut self, session: &str, generation: u64) -> Result<Vec<String>, Failure> {
        if !self.fences.contains_key(&(session.to_owned(), generation)) {
            let record = json!({
                "t": "fence",
                "session": session,
                "generation": generation,
                "ms": self.now_ms,
            });
            self.write(record)?;
        }
        let drained: Vec<At> = self
            .rows
            .iter()
            .filter(|(at, row)| {
                at.0.session == session
                    && at.0.world_generation == generation
                    && row.disp == DurableDisposition::InProgress
            })
            .map(|(at, _)| at.clone())
            .filter(|at| !self.live.contains(at))
            .collect();
        let mut certified = Vec::new();
        for at in &drained {
            certified.push(self.certify(at)?);
        }
        Ok(certified)
    }

    /// Whether a replacement of `original` under a new key may be admitted: only once its
    /// disposition proves no mutation (§31.9), a writer's witness or a recorded refusal.
    pub fn replacement_allowed(&self, original: &str) -> bool {
        self.by_ref
            .get(original)
            .and_then(|at| self.rows.get(at))
            .is_some_and(|row| {
                matches!(
                    row.disp,
                    DurableDisposition::FinalNoMutation { .. } | DurableDisposition::Refused(_)
                )
            })
    }

    /// `op.status` for `caller`, which may still see rows needing only `disclosable`
    /// capabilities. `input` carries `key` or `request_ref`. Never writes.
    pub fn status(
        &self,
        caller: &SessionRecord,
        disclosable: &BTreeSet<String>,
        input: &Value,
    ) -> Result<OpStatus, Failure> {
        let owned = |scope: &KeyScope| {
            scope_by_key_only()
                || (scope.principal == caller.principal && scope.compartment == caller.compartment)
        };
        let foreign = || {
            Failure::refused(
                302,
                "the request belongs to another principal or compartment",
            )
        };
        if let Some(reference) = input.get("request_ref").and_then(Value::as_str) {
            let Some(at) = self.by_ref.get(reference) else {
                return Ok(unresolved(NO_ROW));
            };
            if !owned(&at.0) {
                return Err(foreign());
            }
            return Ok(self.answer(at, disclosable));
        }
        let Some(text) = input.get("key").and_then(Value::as_str) else {
            return Err(Failure::Usage(
                "op.status needs `key` or `request_ref`".into(),
            ));
        };
        let key = idem_key(text).to_bytes();
        let all: Vec<&At> = self.rows.keys().filter(|at| at.1 == key).collect();
        let mine: Vec<&At> = all.iter().copied().filter(|at| owned(&at.0)).collect();
        match mine.as_slice() {
            [] if all.is_empty() => Ok(unresolved(NO_ROW)),
            [] => Err(foreign()),
            [at] => Ok(self.answer(at, disclosable)),
            many => Ok(OpStatus::Matches(
                many.iter().map(|at| self.found(at)).collect(),
            )),
        }
    }

    /// A digest of everything the ledger holds; a read leaves it unchanged.
    pub fn state_digest(&self) -> Digest {
        let mut b = self.head.as_bytes().to_vec();
        for (at, row) in &self.rows {
            b.extend_from_slice(row_record(at, row).to_string().as_bytes());
        }
        for ((session, generation), digest) in &self.fences {
            b.extend_from_slice(session.as_bytes());
            b.extend_from_slice(&generation.to_be_bytes());
            b.extend_from_slice(digest.as_bytes());
        }
        Digest::hash(&b)
    }

    fn answer(&self, at: &At, disclosable: &BTreeSet<String>) -> OpStatus {
        let row = &self.rows[at];
        let found = self.found(at);
        if !row.disclose.iter().all(|cap| disclosable.contains(cap)) {
            return OpStatus::Unresolved {
                reason: REDUCED_DISCLOSURE,
                found: Some(found),
                disposition: Some(row.disp),
            };
        }
        match row.disp {
            DurableDisposition::InProgress
                if cfg!(feature = "mut-opstatus-witness-from-reader") =>
            {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-opstatus-witness-from-reader (the reader issued FinalNoMutation)"
                );
                OpStatus::Resolved {
                    found,
                    disposition: DurableDisposition::FinalNoMutation {
                        witness: Digest::hash(row.request_ref.as_bytes()),
                    },
                    receipt_utf8: None,
                }
            }
            DurableDisposition::InProgress => OpStatus::Unresolved {
                reason: IN_PROGRESS,
                found: Some(found),
                disposition: Some(row.disp),
            },
            DurableDisposition::Committed => OpStatus::Resolved {
                found,
                disposition: row.disp,
                receipt_utf8: String::from_utf8(row.receipt.clone()).ok(),
            },
            disposition => OpStatus::Resolved {
                found,
                disposition,
                receipt_utf8: None,
            },
        }
    }

    fn found(&self, at: &At) -> Found {
        Found {
            request_ref: self.rows[at].request_ref.clone(),
            session: at.0.session.clone(),
            world_generation: at.0.world_generation,
            verb: at.0.verb.0.clone(),
        }
    }

    fn is_fenced(&self, scope: &KeyScope) -> bool {
        self.fences
            .contains_key(&(scope.session.clone(), scope.world_generation))
    }

    fn disclosure(&self, verb: &VerbName) -> Vec<String> {
        self.registry
            .lookup(&verb.0)
            .map(|entry| entry.verb.caps.0.clone())
            .unwrap_or_default()
    }

    /// The writer's no-mutation certificate for a fenced, drained `InProgress` row.
    fn certify(&mut self, at: &At) -> Result<String, Failure> {
        let fence = self.fences[&(at.0.session.clone(), at.0.world_generation)];
        let mut row = self.rows[at].clone();
        let mut preimage = WITNESS_TAG.to_vec();
        preimage.extend_from_slice(fence.as_bytes());
        preimage.extend_from_slice(row.request_ref.as_bytes());
        preimage.extend_from_slice(row.payload.as_bytes());
        preimage.extend_from_slice(self.head.as_bytes());
        row.disp = DurableDisposition::FinalNoMutation {
            witness: Digest::hash(&preimage),
        };
        row.recorded_ms = self.now_ms;
        let reference = row.request_ref.clone();
        self.write(row_record(at, &row))?;
        Ok(reference)
    }

    fn write(&mut self, record: Value) -> Result<(), Failure> {
        if let Some(journal) = &mut self.journal {
            journal.append(&record).map_err(Failure::Store)?;
        }
        self.apply(&record)
            .map_err(|e| Failure::Store(io::Error::other(e)))
    }

    fn apply(&mut self, record: &Value) -> Result<(), String> {
        match record["t"].as_str() {
            Some("row") => {
                let (at, row) =
                    decode_row(record).ok_or_else(|| format!("bad row record {record}"))?;
                self.by_ref.insert(row.request_ref.clone(), at.clone());
                self.rows.insert(at, row);
            }
            Some("fence") => {
                let session = record["session"]
                    .as_str()
                    .ok_or("fence without a session")?;
                let generation = record["generation"]
                    .as_u64()
                    .ok_or("fence without a generation")?;
                let digest = Digest::hash(record.to_string().as_bytes());
                self.fences.insert((session.to_owned(), generation), digest);
            }
            other => return Err(format!("unknown ledger record {other:?}")),
        }
        let mut chained = self.head.as_bytes().to_vec();
        chained.extend_from_slice(Digest::hash(record.to_string().as_bytes()).as_bytes());
        self.head = Digest::hash(&chained);
        Ok(())
    }
}

/// The store contract BD-0054 ships, so its conformance suite runs against this ledger. The trait
/// has no error channel, so a write that cannot land (in a fenced scope, over a final row, or on a
/// failed journal) panics instead of being acknowledged; `frrd` serves through
/// [`Ledger::begin`] and [`Ledger::finish`], which refuse. A row written here has no key text or
/// request bytes, so its reference is taken over the key and payload digests instead.
impl IdemStore for Ledger {
    fn resolve(&self, scope: &KeyScope, key: &IdemKey, payload: &Digest) -> Resolution {
        match self.rows.get(&(scope.clone(), key.to_bytes())) {
            None => Resolution::New,
            Some(row) if row.payload != *payload => Resolution::Mismatch,
            Some(row) => Resolution::Replay {
                disp: row.disp,
                receipt: row.receipt.clone(),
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
        let at = (scope.clone(), key.to_bytes());
        let open = self
            .rows
            .get(&at)
            .is_none_or(|row| row.disp == DurableDisposition::InProgress);
        assert!(
            open && !self.is_fenced(scope),
            "no write lands over a final row or in a fenced scope"
        );
        let row = Row {
            request_ref: request_ref(
                &scope.verb.0,
                &key.digest().to_string(),
                &scope.session,
                scope.world_generation,
                payload.as_bytes(),
            ),
            payload: *payload,
            disp,
            receipt: receipt.to_vec(),
            recorded_ms: self.now_ms,
            disclose: self.disclosure(&scope.verb),
        };
        if let Err(failure) = self.write(row_record(&at, &row)) {
            panic!("ledger write failed: {failure:?}");
        }
    }
}

/// Answer an `op.status` request: the token is checked again for its scope, and receipts are
/// disclosed only under capabilities both the session and the current entitlement hold.
pub fn reply(
    ledger: &Ledger,
    sessions: &Sessions,
    principals: &Principals,
    peer: Peer,
    request: &Request<'_>,
    now_ms: u64,
) -> Value {
    let mode = verb_mode(request.entry);
    let session = match sessions.admit(principals, peer, request, now_ms) {
        Ok(session) => session,
        Err(failure) => return failure.reply(&request.req, mode),
    };
    let disclosable: BTreeSet<String> = principals
        .caps(session.principal, &session.compartment)
        .map(|entitled| entitled.intersection(&session.caps).cloned().collect())
        .unwrap_or_default();
    match ledger.status(session, &disclosable, request.input.fields()) {
        Ok(status) => envelope(EVENT, &request.req, mode, status.to_json(), 0),
        Err(failure) => failure.reply(&request.req, mode),
    }
}

fn row_record(at: &At, row: &Row) -> Value {
    let (scope, key) = at;
    json!({
        "t": "row",
        "principal": scope.principal.get(),
        "compartment": scope.compartment,
        "session": scope.session,
        "generation": scope.world_generation,
        "verb": scope.verb.0,
        "key": Digest::from_bytes(*key).to_string(),
        "ref": row.request_ref,
        "payload": row.payload.to_string(),
        "disp": hex(&row.disp.to_canonical_bytes()),
        "receipt": hex(&row.receipt),
        "ms": row.recorded_ms,
        "disclose": row.disclose,
    })
}

fn decode_row(r: &Value) -> Option<(At, Row)> {
    let principal = u32::try_from(r["principal"].as_u64()?).ok()?;
    let scope = KeyScope {
        principal: PrincipalId::new(principal),
        compartment: r["compartment"].as_str()?.to_owned(),
        session: r["session"].as_str()?.to_owned(),
        world_generation: r["generation"].as_u64()?,
        verb: VerbName(r["verb"].as_str()?.to_owned()),
    };
    let key: Digest = r["key"].as_str()?.parse().ok()?;
    let disclose = r["disclose"]
        .as_array()?
        .iter()
        .map(|cap| cap.as_str().map(str::to_owned))
        .collect::<Option<Vec<String>>>()?;
    let row = Row {
        request_ref: r["ref"].as_str()?.to_owned(),
        payload: r["payload"].as_str()?.parse().ok()?,
        disp: DurableDisposition::from_canonical_bytes(&unhex(r["disp"].as_str()?)?).ok()?,
        receipt: unhex(r["receipt"].as_str()?)?,
        recorded_ms: r["ms"].as_u64()?,
        disclose,
    };
    Some(((scope, key.to_bytes()), row))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

#[cfg(test)]
mod tests;
