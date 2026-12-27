//! BD-0164.3: request admission at the session boundary (plan §33.3 items 1 and 2).
//!
//! After the session check, a verb request takes its rate token and its inflight and queue permits
//! from `frr_runtime::admission::Admitter` before any work runs or world state is allocated. A
//! denial is RC-617 (exit 4, `retry: after{ms}` with the controller's estimate) or the terminal code
//! the verb's registry row declares; nothing runs inline on a denial. Quotas key on the principal,
//! so a second surface does not multiply them. An inline call settles its reservation when the reply
//! is built; a `Job`-ruled call keeps its ticket under the job id until [`Admit::finish`].

use std::collections::BTreeMap;

use frr_core::digest::Digest;
use frr_core::ids::{CellId, IdemKey, Mode, ProviderLaneId, SchemaId};
use frr_runtime::admission::{
    AdmissionConfig, AdmissionConfigError, AdmissionDenied, AdmissionMetrics, AdmissionRequest,
    AdmittedTicket, Admitter, DenialReason, RequestClass, ReservationDisposition, SessionId,
};
use frr_store::{BlobStore, CellRead, IdemRowStore, Lease};
use frr_verbs::registry::{JobRule, VerbKind};
use serde_json::{Value, json};

use crate::session::SessionRecord;
use crate::socket::{Request, refusal_reply, verb_mode};

/// HYPOTHESIS: until grants carry a provider lane, every local session runs in this one.
pub const LOCAL_LANE: &str = "local";

/// The admission step [`crate::session::Gate`] runs between the session check and the call.
pub trait Admit {
    /// Reserve permits for `request`, or answer it with the denial.
    fn reserve(
        &mut self,
        session: &SessionRecord,
        request: &Request<'_>,
        now_ms: u64,
    ) -> Result<(), Value>;
    /// The reserved inline call finished with `reply` at `now_ms`, or was not served (`None`).
    fn settle(&mut self, reply: Option<&Value>, now_ms: u64);
    /// The reserved call became job `job`; its ticket stays held until [`Admit::finish`].
    fn hold(&mut self, job: &str);
    /// Job `job` finished with `reply` (or was abandoned). False when no ticket was held for it.
    fn finish(&mut self, job: &str, reply: Option<&Value>, now_ms: u64) -> bool;
}

/// The reply to a denial. The reason mapping is exhaustive, with no wildcard arm.
pub fn denial_reply(req: &str, mode: Mode, denied: &AdmissionDenied) -> Value {
    let why = match denied.reason() {
        DenialReason::Rate => "no rate token is available in this window".to_owned(),
        DenialReason::Inflight => "the principal's inflight permits are all taken".to_owned(),
        DenialReason::Queue => "the admission queue is full".to_owned(),
        DenialReason::Budget(kind) => format!("the request exceeds the {kind:?} budget"),
        DenialReason::Bulkhead(scope) => format!("the {scope:?} bulkhead is full"),
        DenialReason::StoreReservationFault(fault) => {
            format!("the reservation could not be recorded: {fault}")
        }
    };
    let mut v = refusal_reply(req, "frr.refusal", mode, denied.refusal_code().raw(), &why);
    if let Some(ms) = denied.retry_after_ms() {
        v["refusal"]["retry"] = json!({"kind": "after", "ms": ms});
    }
    v
}

/// [`Admit`] over the runtime's admission controller and the store its reservation ledger uses.
pub struct Admission<S> {
    admitter: Admitter,
    store: S,
    seq: u64,
    current: Option<AdmittedTicket>,
    jobs: BTreeMap<String, AdmittedTicket>,
    read_only: bool,
}

impl<S> Admission<S>
where
    S: CellRead + BlobStore + IdemRowStore + Lease,
{
    /// `cell` is the cell the reservation ledger writes to.
    pub fn new(
        config: AdmissionConfig,
        cell: CellId,
        store: S,
    ) -> Result<Self, AdmissionConfigError> {
        Ok(Self {
            admitter: Admitter::new(config, cell)?,
            store,
            seq: 0,
            current: None,
            jobs: BTreeMap::new(),
            read_only: false,
        })
    }

    pub fn admitter(&self) -> &Admitter {
        &self.admitter
    }

    /// Queue age, pool occupancy, refusal counts and time to first response (GATE-RT-1's source).
    pub fn metrics(&self) -> AdmissionMetrics {
        self.admitter.metrics()
    }

    /// The writer escalated and left the service read-only (§33.4): every mutating verb is RC-612
    /// until [`Admission::restore`].
    pub fn degrade(&mut self) {
        self.read_only = true;
    }

    pub fn restore(&mut self) {
        self.read_only = false;
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    /// Tickets held by running jobs.
    pub fn held_jobs(&self) -> usize {
        self.jobs.len()
    }

    fn request(&mut self, session: &SessionRecord, request: &Request<'_>) -> AdmissionRequest {
        self.seq += 1;
        let verb = &request.entry.verb;
        // Each line gets its own key: a request id may repeat across connections and sessions.
        let key = format!("{}\0{}\0{}", session.id, request.req, self.seq);
        let world = request.input.fields().get("world").and_then(Value::as_str);
        let input = request.input.fields().to_string();
        AdmissionRequest {
            idem_key: IdemKey::from_digest(Digest::hash(key.as_bytes())),
            principal: session.principal,
            session: SessionId(session_number(&session.id)),
            surface: session.surface,
            provider_lane: ProviderLaneId::new(0),
            deployment_lane: LOCAL_LANE.to_owned(),
            mode: verb_mode(request.entry),
            // HYPOTHESIS: the read set is the named world until BD-0164.4 computes the real one.
            read_set: Digest::hash(world.unwrap_or("").as_bytes()),
            verb_version: SchemaId::new(&verb.name.0, 1)
                .expect("registered verb names are lowercase dotted words"),
            input_bytes: input.len() as u64,
            // HYPOTHESIS: the output projection arrives with BD-0164.4's verb dispatch.
            projected_output_bytes: 0,
            active_worlds: usize::from(world.is_some()),
            retained_results: 0,
            class: match verb.job {
                JobRule::Inline => RequestClass::Interactive,
                JobRule::Job { .. } => RequestClass::Batch,
            },
        }
    }

    fn release(&mut self, mut ticket: AdmittedTicket, reply: Option<&Value>, now_ms: u64) {
        if reply.is_some() {
            self.admitter.record_first_response(&mut ticket, now_ms);
        }
        let disposition = match reply {
            Some(v) if v.get("refusal").is_none() => ReservationDisposition::Committed {
                artifact: Digest::hash(v.to_string().as_bytes()),
            },
            Some(v) => ReservationDisposition::Aborted {
                reason: v["refusal"]["code"]
                    .as_str()
                    .unwrap_or("refused")
                    .to_owned(),
            },
            None => ReservationDisposition::Aborted {
                reason: "not served".to_owned(),
            },
        };
        let settled = self
            .admitter
            .settle_and_release(&mut ticket, disposition, &mut self.store);
        if settled.is_err() {
            // The ledger write failed; the permits are released all the same so a store fault
            // cannot leak capacity (the ticket's reservation row stays at `Reserved`).
            self.admitter.release_ticket(&mut ticket);
        }
    }
}

impl<S> Admit for Admission<S>
where
    S: CellRead + BlobStore + IdemRowStore + Lease,
{
    fn reserve(
        &mut self,
        session: &SessionRecord,
        request: &Request<'_>,
        now_ms: u64,
    ) -> Result<(), Value> {
        if let Some(stale) = self.current.take() {
            self.release(stale, None, now_ms);
        }
        if self.read_only && request.entry.verb.kind != VerbKind::Read {
            let why = format!(
                "`{}` mutates, and the store is read-only after a writer escalation",
                request.entry.verb.name.0
            );
            let mode = verb_mode(request.entry);
            return Err(refusal_reply(&request.req, "frr.refusal", mode, 612, &why));
        }
        let req = self.request(session, request);
        match self.admitter.admit(&req, now_ms, &mut self.store) {
            Ok(ticket) => {
                self.current = Some(ticket);
                Ok(())
            }
            Err(denied) => Err(denial_reply(
                &request.req,
                verb_mode(request.entry),
                &denied,
            )),
        }
    }

    fn settle(&mut self, reply: Option<&Value>, now_ms: u64) {
        if let Some(ticket) = self.current.take() {
            self.release(ticket, reply, now_ms);
        }
    }

    fn hold(&mut self, job: &str) {
        if let Some(ticket) = self.current.take() {
            self.jobs.insert(job.to_owned(), ticket);
        }
    }

    fn finish(&mut self, job: &str, reply: Option<&Value>, now_ms: u64) -> bool {
        match self.jobs.remove(job) {
            Some(ticket) => {
                self.release(ticket, reply, now_ms);
                true
            }
            None => false,
        }
    }
}

/// `s:N` to N; the journal only writes ids of that shape.
fn session_number(id: &str) -> u64 {
    id.strip_prefix("s:")
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests;
