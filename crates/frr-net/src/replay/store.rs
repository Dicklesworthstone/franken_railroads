//! BD-0038. Publication in the Open writer, after session authorization.
//!
//! One cell per writer-selected twin. The four objects in a commit are
//! the complete ledger, lineage report, review export and replay receipt,
//! in that order. A pending report advances the *store* commit only. A
//! retry locates the original commit even after a later review supersedes
//! it. Cell coordinates and scoped keys are never taken from a Cab flag.
use super::{Fault, Replay, ReplayReceipt, TwinVersion};
use frr_core::{
    ContentHash,
    ids::{AnchorRef, CellCommitRef, CellId, IdemKey},
    refusal::Refusal,
};
use frr_net_schema::Ledger;
use frr_src::admission::ReleaseSetId;
pub use frr_src::release::HeadStore;
use frr_store::{
    BlobRef, CanonicalBatch, CellFault, CellWrite, GENESIS_COMMIT_REF, IdemState, ObjectFault,
};

/// A writer owns the scope and the initial ledger. Once a commit exists,
/// only a head read from that commit can advance the cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayHead {
    cell: CellId,
    commit: CellCommitRef,
    release: ReleaseSetId,
    ledger: Ledger,
}

fn cell(scope: ContentHash) -> CellId {
    let mut b = b"frr.net.replay.cell/1\0".to_vec();
    b.extend(scope.as_bytes());
    CellId::from_digest(ContentHash::hash(&b))
}

impl ReplayHead {
    /// Seed from the trusted writer's existing TwinRecord. A competing
    /// seed cannot reset a cell, even if both have the same TwinVersion.
    pub fn genesis(scope: ContentHash, release: ReleaseSetId, ledger: Ledger) -> Self {
        Self {
            cell: cell(scope),
            commit: GENESIS_COMMIT_REF,
            release,
            ledger,
        }
    }

    pub fn cell(&self) -> CellId {
        self.cell
    }
    pub fn commit(&self) -> CellCommitRef {
        self.commit
    }
    pub fn release(&self) -> ReleaseSetId {
        self.release
    }
    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }
}

/// A read under current authority or a successful write. Only the bounded
/// projection (addresses, pending bit, version anchors) leaves the writer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Published {
    head: ReplayHead,
    before: TwinVersion,
    report: Vec<u8>,
    queue: Vec<u8>,
    receipt: Vec<u8>,
}

impl Published {
    pub fn head(&self) -> &ReplayHead {
        &self.head
    }
    pub fn before(&self) -> TwinVersion {
        self.before
    }
    pub fn pending(&self) -> bool {
        self.before == self.head.ledger.version()
    }
    pub fn report_bytes(&self) -> &[u8] {
        &self.report
    }
    pub fn queue_bytes(&self) -> &[u8] {
        &self.queue
    }
    pub fn receipt_bytes(&self) -> &[u8] {
        &self.receipt
    }
}

#[derive(Debug)]
pub enum PublishFault {
    Refused(Box<Refusal>),
    Cell(CellFault),
    Object(ObjectFault),
    Corrupt,
}

impl From<CellFault> for PublishFault {
    fn from(e: CellFault) -> Self {
        Self::Cell(e)
    }
}
impl From<ObjectFault> for PublishFault {
    fn from(e: ObjectFault) -> Self {
        Self::Object(e)
    }
}

type Result<T> = std::result::Result<T, PublishFault>;

/// Storage identity is scoped again to the writer's cell. This is
/// internal metadata, separate from the caller's Cab disposition.
struct Intent {
    cell: CellId,
    key: IdemKey,
    pair: [ContentHash; 2],
}

impl Intent {
    fn new(cell: CellId, scoped: IdemKey, pair: [ContentHash; 2]) -> Self {
        let mut b = b"frr.net.replay.key/1\0".to_vec();
        b.extend(cell.to_bytes());
        b.extend(scoped.to_bytes());
        Self {
            cell,
            key: IdemKey::from_digest(ContentHash::hash(&b)),
            pair,
        }
    }
    fn binding(&self) -> Vec<u8> {
        let mut b = b"frr.net.replay.pair/1\0".to_vec();
        b.extend(self.key.to_bytes());
        for release in self.pair {
            b.extend(release.as_bytes());
        }
        b
    }
}

impl Replay<'_> {
    /// Reopen the original result by the writer's scoped request key.
    /// Neither a lost response nor a newer head authorizes a new write.
    pub fn recover<S: HeadStore>(
        &self,
        store: &S,
        scope: ContentHash,
        pair: [ContentHash; 2],
        scoped: IdemKey,
    ) -> Result<Option<Published>> {
        self.prior(store, &Intent::new(cell(scope), scoped, pair))
    }

    fn authorize_intent(&self, intent: &Intent) -> Result<()> {
        self.authorize_pair(self.successor.pin.manifest, Some(intent.pair))
            .map_err(|f| PublishFault::Refused(f.refusal()))
    }

    fn prior<S: HeadStore>(&self, store: &S, intent: &Intent) -> Result<Option<Published>> {
        self.authorize_intent(intent)?;
        let Some(row) = store.lookup(&intent.key) else {
            return Ok(None);
        };
        if row.disposition != intent.binding() {
            return Err(CellFault::KeyConflict.into());
        }
        if row.state == IdemState::InProgress {
            return Err(CellFault::InProgress {
                disposition: row.disposition,
            }
            .into());
        }

        // The key's atomic row identifies the unique child of its
        // expected commit. Never substitute the newest ledger or mix
        // artifacts from different attempts.
        let corrupt = || PublishFault::Corrupt;
        let (prev, rest) = row.receipt.split_at_checked(32).ok_or_else(corrupt)?;
        let (saved, version) = rest.split_at_checked(32).ok_or_else(corrupt)?;
        let before = TwinVersion::from_bytes(version).map_err(|_| corrupt())?;
        let current = store.head(intent.cell);
        let pin = store
            .pin(intent.cell, AnchorRef::from_digest(current.digest()))
            .ok_or_else(corrupt)?;
        if pin.cell() != intent.cell || pin.head() != current {
            return Err(corrupt());
        }
        let commit = pin
            .prefix()
            .commits
            .iter()
            .find(|c| c.previous.as_bytes() == prev)
            .ok_or_else(corrupt)?;
        let [book, report, queue, receipt] = commit.object_roots.as_slice() else {
            return Err(corrupt());
        };
        if commit.cell != intent.cell || receipt.as_bytes() != saved {
            return Err(corrupt());
        }
        let object = |id: &ContentHash| {
            pin.read_blob(&BlobRef::from_content_hash(*id))
                .filter(|bytes| ContentHash::hash(bytes) == *id)
                .ok_or_else(corrupt)
        };
        let bytes = object(book)?;
        let ledger = Ledger::from_bytes(&bytes).map_err(|_| corrupt())?;
        if ledger.canonical_bytes() != bytes {
            return Err(corrupt());
        }
        let after = ledger.version();
        let pending = after == before;
        if !pending && before.seq.checked_add(1) != Some(after.seq) {
            return Err(corrupt());
        }
        let original = object(receipt)?;
        let bound = ReplayReceipt::encode(
            ContentHash::hash(&self.request.canonical_bytes()),
            self.predecessor.carrier.cut,
            intent.pair,
            [*report, *queue],
            [before, after],
            pending,
            [self.predecessor.pin.receipt, self.successor.pin.receipt],
        );
        if original != bound {
            return Err(PublishFault::Refused(Fault::Release.refusal()));
        }
        super::check_ledger(
            &ledger,
            self.successor.carrier.lines,
            self.request.as_of.cutoff(),
            &self.evidence,
            !pending,
        )
        .map_err(|f| PublishFault::Refused(f.refusal()))?;
        let head = ReplayHead {
            cell: intent.cell,
            commit: commit.commit_ref(),
            release: ReleaseSetId(intent.pair[usize::from(!pending)]),
            ledger,
        };
        Ok(Some(Published {
            head,
            before,
            report: object(report)?,
            queue: object(queue)?,
            receipt: original,
        }))
    }

    /// Compare and append on the existing leased writer. Resolve a retry
    /// before stale-head checks and recheck both access grants after the
    /// potentially long geometry calculation and object persistence.
    pub fn publish<S: HeadStore>(
        &self,
        store: &mut S,
        head: &ReplayHead,
        pair: [ContentHash; 2],
        scoped: IdemKey,
    ) -> Result<Published> {
        let intent = Intent::new(head.cell, scoped, pair);
        if let Some(old) = self.prior(store, &intent)? {
            return Ok(old);
        }
        let current = store.head(head.cell);
        if current != head.commit {
            return Err(CellFault::StaleExpected { current }.into());
        }
        if head.release.0 != pair[0] {
            return Err(PublishFault::Refused(Fault::Release.refusal()));
        }
        let (ledger, receipt) = self
            .prepare(&head.ledger, pair)
            .map_err(PublishFault::Refused)?;
        let before = head.ledger.version();
        let pending = receipt.report().pending();
        let objects = [
            ledger.canonical_bytes(),
            receipt.report_bytes(),
            receipt.report().queue_bytes(),
            receipt.canonical_bytes(),
        ];
        let mut saved = head.commit.to_bytes().to_vec();
        saved.extend(receipt.digest().as_bytes());
        saved.extend(before.canonical_bytes());
        let binding = intent.binding();
        let roots = objects.iter().map(|b| BlobRef::for_bytes(b)).collect();
        let reservation = store.reserve(head.cell, roots)?;
        let write = || -> Result<_> {
            let mut proposal = CanonicalBatch::new(vec![ContentHash::hash(&binding)])
                .with_idem_payload(binding, saved);
            for bytes in &objects {
                let staged = store.install(&reservation, bytes)?;
                store.persist(&staged)?;
                proposal = proposal.with_staged(staged);
            }
            self.authorize_intent(&intent)?;
            let (mut writer, _) = store.acquire(head.cell)?;
            Ok(writer.commit(CellWrite {
                expected: head.commit,
                proposal,
                key: intent.key,
            })?)
        };
        let commit = match write() {
            Ok(commit) => commit,
            Err(e) => {
                // A driver that crashed will resolve the reservation on reopen.
                let _ = store.abandon(&reservation);
                return Err(e);
            }
        };
        // CellWriter recognizes an identical committed key before it
        // checks the lease or converts our staged objects. If a second
        // writer won during staging, only its reservation was consumed.
        if store
            .active_reservations(head.cell)
            .iter()
            .any(|r| r.id() == reservation.id())
        {
            store.abandon(&reservation)?;
        }
        let [_, report, queue, receipt] = objects;
        let head = ReplayHead {
            cell: head.cell,
            commit,
            release: ReleaseSetId(pair[usize::from(!pending)]),
            ledger,
        };
        Ok(Published {
            head,
            before,
            report,
            queue,
            receipt,
        })
    }
}
