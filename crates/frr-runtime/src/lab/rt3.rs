#![cfg(test)]
//! BD-0046.2. One serial session owner drives the real admitter, store
//! and lease. Its state transition is deliberately small: advance one train
//! and return the recorded position. The standalone actor belongs to these
//! tests. The daemon and its wire protocol are separate consumers.
use crate::admission::{
    AdmissionConfig, AdmissionRequest, AdmittedTicket, Admitter, RequestClass,
    ReservationDisposition as Disposition, ReservationRecord, SessionId, SessionSurface,
};
use frr_core::{
    Digest,
    ids::{AnchorRef, CellCommitRef, CellId, IdemKey, Mode, PrincipalId, ProviderLaneId, SchemaId},
    refusal::RefusalCode,
};
use frr_store::{
    BlobRef, BlobStore, CanonicalBatch, CellRead, CellWrite, IdemRowStore, IdemState, InlineObject,
    Lease, ObjectStaging,
};

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub(crate) enum Fault {
    Duplicate,
    Disconnect,
    Cancel,
    ReplyLoss,
    SupervisorRestart,
}

#[derive(Debug, Clone)]
pub(crate) struct Request {
    client: AdmissionRequest,
    compartment: CellId,
    generation: u64,
    destination_mm: u64,
}

impl Request {
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            client: AdmissionRequest {
                idem_key: IdemKey::from_digest(Digest::hash(&seed.to_be_bytes())),
                principal: PrincipalId::new(3),
                session: SessionId(18),
                surface: SessionSurface::Cli,
                provider_lane: ProviderLaneId::new(1),
                deployment_lane: "yard".into(),
                mode: Mode::Sim,
                read_set: Digest::hash(b"manifest/9"),
                verb_version: SchemaId::new("move", 1).unwrap(),
                input_bytes: 8,
                projected_output_bytes: 128,
                active_worlds: 1,
                retained_results: 1,
                class: RequestClass::Interactive,
            },
            compartment: CellId::from_digest(Digest::hash(b"east/yard")),
            generation: 5,
            destination_mm: seed.wrapping_mul(271),
        }
    }

    // Scope and payload are separate. A different payload must conflict,
    // not create a different operation key. Transport is not a scope axis.
    fn bound(&self) -> AdmissionRequest {
        let mut req = self.client.clone();
        let mut scope = b"rt3/operation/v1\0".to_vec();
        #[cfg(not(feature = "mut-rt3-key-across-principals"))]
        scope.extend(req.principal.to_bytes());
        #[cfg(feature = "mut-rt3-key-across-principals")]
        eprintln!("MUTANT_ACTIVATED: mut-rt3-key-across-principals (shared client key namespace)");
        scope.extend(self.compartment.to_bytes());
        scope.extend(req.session.0.to_be_bytes());
        scope.extend(self.generation.to_be_bytes());
        scope.extend(req.idem_key.to_bytes());
        scope.extend(req.verb_version.to_string().bytes());
        req.idem_key = IdemKey::from_digest(Digest::hash(&scope));
        let mut payload = req.read_set.to_bytes().to_vec();
        payload.extend(self.destination_mm.to_be_bytes());
        req.read_set = Digest::hash(&payload);
        req
    }

    fn result(&self) -> Vec<u8> {
        let mut state = b"train/80/position-mm\0".to_vec();
        state.extend(self.destination_mm.to_be_bytes());
        state
    }

    fn receipt(&self) -> Vec<u8> {
        let mut bytes = b"movement/recorded\0".to_vec();
        bytes.extend(self.bound().binding_digest().to_bytes());
        bytes.extend(self.destination_mm.to_be_bytes());
        bytes
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum Reply {
    New,
    Withheld,
    Conflict(RefusalCode),
    Stale,
    Reserved,
    Pending(String),
    Aborted(String),
    Committed(Vec<u8>),
}

fn cell() -> CellId {
    CellId::from_digest(Digest::hash(b"session/control"))
}

pub(crate) struct Actor<S> {
    store: S,
    admission: Admitter,
    active: Option<AdmittedTicket>,
    // What the client could durably read at the moment of delivery.
    delivery: Option<(Vec<u8>, bool)>,
}

impl<S: CellRead + Lease + IdemRowStore + BlobStore + ObjectStaging> Actor<S> {
    pub(crate) fn new(store: S) -> Self {
        Self {
            store,
            admission: Admitter::new(AdmissionConfig::reference_default(), cell()).unwrap(),
            active: None,
            delivery: None,
        }
    }

    fn resolve(
        &self,
        request: &Request,
        authorized: bool,
        expected: Option<CellCommitRef>,
    ) -> Reply {
        if !authorized {
            return Reply::Withheld;
        }
        let req = request.bound();
        let stale = || expected.is_some_and(|v| v != self.store.head(cell()));
        #[cfg(feature = "mut-rt3-stale-head-first")]
        if stale() {
            eprintln!(
                "MUTANT_ACTIVATED: mut-rt3-stale-head-first (revision before durable disposition)"
            );
            return Reply::Stale;
        }
        let Some(rec) = self.admission.ledger().lookup(&self.store, &req.idem_key) else {
            return if stale() { Reply::Stale } else { Reply::New };
        };
        if rec.principal != req.principal || rec.binding_digest != req.binding_digest() {
            return Reply::Conflict(RefusalCode::from_registered(609).unwrap());
        }
        match rec.disposition {
            Disposition::Reserved => Reply::Reserved,
            Disposition::Pending { note } => Reply::Pending(note),
            Disposition::Aborted { reason } => Reply::Aborted(reason),
            Disposition::Committed { artifact } => {
                let row = self.store.lookup(&req.idem_key).expect("committed reply");
                assert_eq!(row.state, IdemState::Committed);
                assert_eq!(row.disposition, rec.encode());
                let bytes = self
                    .store
                    .read(&BlobRef::from_content_hash(artifact))
                    .unwrap();
                assert_eq!(bytes, request.result());
                Reply::Committed(row.receipt)
            }
        }
    }

    pub(crate) fn admit(&mut self, request: &Request) {
        assert_eq!(self.resolve(request, true, None), Reply::New);
        assert!(self.active.is_none());
        let t = self
            .admission
            .admit(&request.bound(), 1, &mut self.store)
            .unwrap();
        assert_eq!(t.reservation_commit, self.store.head(cell()));
        assert_eq!(self.resolve(request, true, None), Reply::Reserved);
        assert_eq!(self.admission.metrics().occupancy.interactive, 1);
        self.active = Some(t);
    }

    fn write(&self, request: &Request) -> CellWrite {
        let ticket = self.active.as_ref().unwrap();
        assert_eq!(ticket.binding_digest, request.bound().binding_digest());
        let state = InlineObject::new(request.result());
        let record = ReservationRecord {
            idem_key: ticket.idem_key,
            binding_digest: ticket.binding_digest,
            principal: ticket.principal,
            class: ticket.class,
            seq: 1,
            disposition: Disposition::Committed {
                artifact: state.blob().digest(),
            },
        }
        .encode();
        // One transaction advances the session head, settles the durable
        // reservation, and installs the immutable reply in the idempotency row.
        CellWrite {
            expected: ticket.reservation_commit,
            key: ticket.idem_key,
            proposal: CanonicalBatch::new(vec![ticket.binding_digest])
                .with_inline(state)
                .with_inline(InlineObject::new(record.clone()))
                .with_idem_payload(record, request.receipt()),
        }
    }

    fn deliver(&mut self, req: &Request) {
        let receipt = req.receipt();
        let durable = self.resolve(req, true, None) == Reply::Committed(receipt.clone());
        assert!(self.delivery.replace((receipt, durable)).is_none());
    }

    pub(crate) fn publish(&mut self, request: &Request, withhold: bool) {
        self.publish_at(request, withhold, || {});
    }

    pub(crate) fn publish_at(
        &mut self,
        request: &Request,
        withhold: bool,
        after_commit: impl FnOnce(),
    ) {
        if self.active.is_none() {
            // An earlier cancel, pending settlement or restart won the race.
            return;
        }
        let proposal = self.write(request);
        let mut writer = self.store.acquire(cell()).unwrap().0;
        // BD-0081.3's survivor control rebuilds this test-only actor with
        // the faulty delivery removed. The ordinary mutation must still
        // activate and fail its registered test in a separate compilation.
        #[cfg(feature = "mut-rt3-early-ack")]
        let early = !withhold && {
            if option_env!("FRR_BATTERY_NOOP") == Some("mut-rt3-early-ack") {
                eprintln!("MUTANT_ACTIVATED: mut-rt3-early-ack (compiled no-op control)");
                false
            } else {
                eprintln!("MUTANT_ACTIVATED: mut-rt3-early-ack (delivering before the commit)");
                self.deliver(request);
                true
            }
        };
        #[cfg(not(feature = "mut-rt3-early-ack"))]
        let early = false;
        let head = writer.commit(proposal).unwrap();
        after_commit();
        assert_eq!(self.store.head(cell()), head);
        let mut t = self.active.take().unwrap();
        self.admission.release_ticket(&mut t);
        if !withhold && !early {
            self.deliver(request);
        }
    }

    pub(crate) fn recover(&mut self) -> usize {
        self.admission
            .ledger()
            .recover_unresolved(&mut self.store, "supervisor restart")
            .unwrap()
            .len()
    }

    // Both observation and refusal are read-only. The session owner
    // serializes a durable cancellation or disconnect with publication.
    pub(crate) fn interrupt(&mut self, request: &Request, fault: Fault) {
        let head = self.store.head(cell());
        let before = self.active.is_some();
        assert_eq!(
            self.resolve(request, true, None),
            if before {
                Reply::Reserved
            } else {
                Reply::Committed(request.receipt())
            }
        );
        assert_eq!(self.store.head(cell()), head);
        assert_eq!(
            self.admission.metrics().occupancy.interactive,
            usize::from(before)
        );
        let disposition = match fault {
            Fault::Disconnect => Disposition::Pending {
                note: "disconnected".into(),
            },
            Fault::Cancel => Disposition::Aborted {
                reason: "cancelled".into(),
            },
            Fault::Duplicate | Fault::ReplyLoss | Fault::SupervisorRestart => return,
        };
        if let Some(mut ticket) = self.active.take() {
            self.admission
                .settle_and_release(&mut ticket, disposition, &mut self.store)
                .unwrap();
        }
    }

    pub(crate) fn verify(
        &self,
        request: &Request,
        fault: Fault,
        fault_first: bool,
    ) -> Result<CellCommitRef, &'static str> {
        let head = self.store.head(cell());
        let disposition = match (fault_first, fault) {
            (true, Fault::Disconnect) => Reply::Pending("disconnected".into()),
            (true, Fault::Cancel) => Reply::Aborted("cancelled".into()),
            (true, Fault::SupervisorRestart) => Reply::Aborted("supervisor restart".into()),
            _ => Reply::Committed(request.receipt()),
        };
        if self.active.is_some()
            || self.admission.metrics().occupancy != Default::default()
            || !self.store.active_reservations(cell()).is_empty()
        {
            return Err("leaked ticket, budget, queue entry or object reservation");
        }
        let key = request.bound().idem_key;
        let resolved = self.resolve(request, true, None);
        if resolved != disposition || self.resolve(request, false, None) != Reply::Withheld {
            return Err("wrong durable disposition or unauthorized disclosure");
        }
        let ledger = self.admission.ledger().load_all(&self.store);
        let prefix = self
            .store
            .resolve(cell(), AnchorRef::from_digest(head.digest()))
            .ok_or("no session prefix")?;
        if prefix.commits.len() != 2
            || ledger.len() != 1
            || ledger.get(&key).is_none_or(|r| r.seq != 1)
        {
            return Err("not exactly one reservation and one settlement");
        }
        let published = matches!(resolved, Reply::Committed(_));
        let artifact = BlobRef::for_bytes(&request.result());
        if self.store.read(&artifact).is_some() != published
            || self.store.lookup(&key).is_some() != published
            || self.store.head(cell()) != head
        {
            return Err(
                "receipt without mutation, mutation without receipt, or retry advanced head",
            );
        }
        if let Some((bytes, durable)) = &self.delivery
            && (!durable || !published || *bytes != request.receipt() || fault == Fault::ReplyLoss)
        {
            return Err("premature, altered or withheld reply delivered");
        }
        Ok(head)
    }
}

pub(crate) mod schedules;

#[cfg(test)]
mod tests;
