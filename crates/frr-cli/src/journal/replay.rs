//! Journal the checked Cab input for BD-0038, with the idempotency key
//! inside the request as well as in the scoped journal entry. Session
//! credentials belong to the transport and never enter the journal.
use super::{Client, ClientError, Transport, mint_key};
use frr_core::ContentHash;
use frr_verbs::grammar::{Input, Readiness};
use serde_json::json;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubmitError {
    InvalidPair,
    Client(ClientError),
}

/// Checked selectors, not access grants. Parse against the installed
/// registry even when an embedding client hands us a foreign Input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pair {
    pub old: ContentHash,
    pub new: ContentHash,
}

impl Pair {
    pub fn parse(input: &Input<'_>) -> Result<Self, SubmitError> {
        if crate::registry().lookup("net.replay") != Some(input.entry())
            || input.readiness() == Readiness::Probe
        {
            return Err(SubmitError::InvalidPair);
        }
        let digest = |field: &str| {
            input.fields()[field]
                .as_str()
                .and_then(|s| s.strip_prefix("b3:"))
                .and_then(|s| s.parse().ok())
                .ok_or(SubmitError::InvalidPair)
        };
        let pair = Self {
            old: digest("old")?,
            new: digest("new")?,
        };
        if pair.old == pair.new {
            return Err(SubmitError::InvalidPair);
        }
        Ok(pair)
    }
}

/// Bind a *complete* Cab request to an authorized pair. The writer owns
/// idempotency and persistence. This computes only the candidate and the
/// immutable artifacts to record together at that boundary.
pub fn prepare(
    input: &Input<'_>,
    replay: &frr_net::replay::Replay<'_>,
    ledger: &frr_net::schema::Ledger,
) -> Result<
    (frr_net::schema::Ledger, frr_net::replay::ReplayReceipt),
    Box<frr_core::refusal::Refusal>,
> {
    let pair = Pair::parse(input)
        .ok()
        .filter(|_| input.readiness() == Readiness::Complete)
        .ok_or_else(|| frr_net::project::ProjectFault::ReleaseMismatch.refusal())?;
    replay.prepare(ledger, [pair.old, pair.new])
}

/// A writer receives the authenticated BD-0054 scope separately from
/// the parsed Cab frame. No session or principal is a replay argument.
/// Bind the key independently of the pair so changed inputs conflict.
pub struct BoundReplay {
    pair: [ContentHash; 2],
    key: frr_core::ids::IdemKey,
}

impl BoundReplay {
    pub fn bind(input: &Input<'_>, scope: &frr_verbs::idem::KeyScope) -> Result<Self, SubmitError> {
        let pair = Pair::parse(input)?;
        if input.readiness() != Readiness::Complete
            || scope.verb != input.entry().verb.name
            || scope.compartment.is_empty()
            || scope.session.is_empty()
        {
            return Err(SubmitError::InvalidPair);
        }
        let key = input.fields()["key"]
            .as_str()
            .ok_or(SubmitError::InvalidPair)?;
        super::check_key(key).map_err(|_| SubmitError::InvalidPair)?;
        let mut b = b"frr.net.replay.scoped/1\0".to_vec();
        b.extend(scope.principal.to_bytes());
        b.extend(scope.world_generation.to_be_bytes());
        for part in [&scope.compartment, &scope.session, &scope.verb.0] {
            b.extend((part.len() as u64).to_be_bytes());
            b.extend(part.as_bytes());
        }
        b.extend(super::idem_key(key).to_bytes());
        Ok(Self {
            pair: [pair.old, pair.new],
            key: frr_core::ids::IdemKey::from_digest(ContentHash::hash(&b)),
        })
    }

    /// Called only inside the writer's authorized dispatch. The ordinary
    /// offline command has neither a store nor a writer head.
    pub fn publish(
        &self,
        store: &mut impl HeadStore,
        replay: &frr_net::replay::Replay<'_>,
        head: &ReplayHead,
    ) -> Result<Published, PublishFault> {
        replay.publish(store, head, self.pair, self.key)
    }

    pub fn recover(
        &self,
        store: &impl HeadStore,
        replay: &frr_net::replay::Replay<'_>,
        twin: ContentHash,
    ) -> Result<Option<Published>, PublishFault> {
        replay.recover(store, twin, self.pair, self.key)
    }
}

use frr_net::replay::store::{HeadStore, PublishFault, Published, ReplayHead};
use frr_net::schema::TwinVersion;

/// Only fixed-size references cross the Cab boundary. The authorized
/// artifact store carries the full ledger, report and review export.
pub fn projection(receipt: &frr_net::replay::ReplayReceipt) -> serde_json::Value {
    let r = receipt.report();
    project(
        r.before,
        r.after,
        receipt.digest(),
        receipt.report_digest(),
        receipt.queue_digest(),
        r.pending(),
    )
}

/// The stored response, including retries after a writer restart, uses
/// exactly the same Cab fields and digest convention as preparation.
pub fn published_projection(saved: &Published) -> serde_json::Value {
    project(
        saved.before(),
        saved.head().ledger().version(),
        ContentHash::hash(saved.receipt_bytes()),
        ContentHash::hash(saved.report_bytes()),
        ContentHash::hash(saved.queue_bytes()),
        saved.pending(),
    )
}

fn project(
    before: TwinVersion,
    after: TwinVersion,
    receipt: ContentHash,
    report: ContentHash,
    queue: ContentHash,
    pending: bool,
) -> serde_json::Value {
    let tag = |d: ContentHash| format!("b3:{d}");
    json!({
        "before":tag(ContentHash::hash(&before.canonical_bytes())),
        "after":tag(ContentHash::hash(&after.canonical_bytes())),
        "receipt":tag(receipt),
        "lineage_report":tag(report),
        "human_queue":tag(queue),
        "pending":pending
    })
}

impl<T: Transport> Client<'_, T> {
    /// Accept an explicit key or mint one once for a fresh CLI intent.
    /// A retry uses Client::retry on the returned request reference.
    pub fn submit_replay(
        &mut self,
        input: &Input<'_>,
        anchor: Option<u64>,
    ) -> Result<(String, Vec<u8>), SubmitError> {
        Pair::parse(input)?;
        let row = crate::registry()
            .lookup("net.replay")
            .ok_or(SubmitError::InvalidPair)?;
        let key = match input.readiness() {
            Readiness::Complete => input.fields()["key"]
                .as_str()
                .ok_or(SubmitError::InvalidPair)?
                .to_owned(),
            Readiness::NeedsKey => {
                mint_key().map_err(|e| SubmitError::Client(ClientError::Journal(e)))?
            }
            Readiness::Probe => return Err(SubmitError::InvalidPair),
        };
        let mut fields = input.fields().clone();
        fields["key"] = json!(key);
        let checked = Input::from_wire(row, fields).map_err(|_| SubmitError::InvalidPair)?;
        let verb = &row.verb.name.0;
        // The socket correlator is distinct from the scoped journal reference.
        // The writer derives that reference over these exact token-free bytes.
        let request_id = format!(
            "r:{}",
            ContentHash::hash(checked.fields().to_string().as_bytes())
        );
        let frame = json!({"v":1,"req":request_id,"verb":verb,"input":checked.fields()});
        self.submit(verb, frame.to_string().as_bytes(), Some(&key), anchor)
            .map_err(SubmitError::Client)
    }
}
