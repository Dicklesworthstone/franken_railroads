//! The release-set head compare-and-set (BD-0025.5; plan §11.4 step 5, MF-2 step 6, §33.4).
//!
//! One authority cell per default scope holds that scope's release-set head and its enrolled-reader
//! roster; the store's idempotency rows, written in the same metadata transaction, hold the request
//! dispositions. The head advances only by compare-and-set against both the expected head and the
//! expected `ReaderRosterVersion`, with a passing receipt from every enrolled reader bound to the
//! candidate and that roster. A reader enrolls only against the head it tested. Admissions are
//! never written here. The functions are generic over the `frr-store` contract, so the same code
//! runs on BD-0024's memory driver (M0) and BD-0044's native driver (M1).

use std::collections::{BTreeMap, BTreeSet};

use frr_core::Digest;
use frr_core::ids::{AnchorRef, CellCommitRef, CellId};
use frr_store::cell::{CanonicalBatch, CellFault, CellWrite, GENESIS_COMMIT_REF};
use frr_store::idem::{IdemRowStore, IdemState, IdempotencyKey};
use frr_store::lease::Lease;
use frr_store::object::{BlobRef, BlobStore, ObjectFault, ObjectStaging};
use frr_store::read::CellRead;

use crate::admission::{
    AdmissionReceipt, EligibilityError, ReadTarget, ReaderRosterVersion, ReleaseSetId,
    ReleaseSetManifest, eligible,
};
use crate::check::{CandidateRef, CodeVersion, ReaderOutcome, ReaderRunRef};

const CELL_TAG: &[u8] = b"frr.src.release-head.cell/1\0";
const STATE_TAG: &[u8] = b"frr.src.release-head.state/1\0";
const ROSTER_TAG: &[u8] = b"frr.src.reader-roster/1\0";
const PROMOTE_TAG: &[u8] = b"frr.src.release-head.promote/1\0";
const ENROLL_TAG: &[u8] = b"frr.src.release-head.enroll/1\0";

/// The `frr-store` surfaces this module uses; any driver meeting the contract qualifies.
pub trait HeadStore: Lease + CellRead + BlobStore + IdemRowStore + ObjectStaging {}
impl<T: Lease + CellRead + BlobStore + IdemRowStore + ObjectStaging> HeadStore for T {}

/// A default scope: one head, one roster, one authority cell.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DefaultScope(pub String);

impl DefaultScope {
    /// The scope's authority cell.
    pub fn cell(&self) -> CellId {
        let mut b = CELL_TAG.to_vec();
        b.extend_from_slice(self.0.as_bytes());
        CellId::from_digest(Digest::hash(&b))
    }
}

/// The enrolled readers of one scope, each at the code version it enrolled with.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Roster {
    readers: BTreeMap<Digest, CodeVersion>,
}

impl Roster {
    pub fn readers(&self) -> &BTreeMap<Digest, CodeVersion> {
        &self.readers
    }

    /// Content hash of the roster: equal rosters have equal versions.
    pub fn version(&self) -> ReaderRosterVersion {
        let mut e = Enc(ROSTER_TAG.to_vec());
        e.u64(self.readers.len() as u64);
        for (reader, version) in &self.readers {
            e.digest(reader);
            e.digest(&version.0);
        }
        ReaderRosterVersion(Digest::hash(&e.0))
    }
}

/// The committed state of one scope's cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadState {
    pub head: Option<ReleaseSetId>,
    pub roster: Roster,
    /// Number of transitions committed to this cell.
    pub seq: u64,
}

impl HeadState {
    fn encode(&self, scope: &DefaultScope) -> Vec<u8> {
        let mut e = Enc(STATE_TAG.to_vec());
        e.str(&scope.0);
        e.u64(self.seq);
        e.opt(self.head.map(|h| h.0));
        e.u64(self.roster.readers.len() as u64);
        for (reader, version) in &self.roster.readers {
            e.digest(reader);
            e.digest(&version.0);
        }
        e.0
    }

    fn decode(scope: &DefaultScope, bytes: &[u8]) -> Option<Self> {
        let mut d = Dec::new(bytes, STATE_TAG)?;
        if d.str()? != scope.0 {
            return None;
        }
        let seq = d.u64()?;
        let head = d.opt()?.map(ReleaseSetId);
        let n = d.u64()?;
        let mut readers = BTreeMap::new();
        for _ in 0..n {
            let reader = d.digest()?;
            let version = CodeVersion(d.digest()?);
            readers.insert(reader, version);
        }
        d.end()?;
        Some(Self {
            head,
            roster: Roster { readers },
            seq,
        })
    }
}

/// A scope's state as read, with the cell commit it was read at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadView {
    pub cell_commit: CellCommitRef,
    pub state: HeadState,
}

/// Why a receipt does not bind to the promotion it was offered with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unbound {
    /// The receipt ran against another candidate.
    Candidate,
    /// The reader is not on the expected roster.
    NotEnrolled,
    /// The reader ran at a code version other than the one it enrolled with.
    Version,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseFault {
    /// An absent, repeated or substituted admission prevents a complete origin check.
    AdmissionSetMismatch,
    /// A caller cannot rebase a checked manifest by changing its CAS arguments.
    ManifestCoordinates,
    Ineligible(EligibilityError),
    /// A store fault: `StaleExpected { current }` on a lost comparison of either coordinate,
    /// `KeyConflict` for a reused key with a different proposal, `Durability` on a crash.
    Cell(CellFault),
    /// Staging or persisting the new state failed.
    Object(ObjectFault),
    /// A receipt does not bind to this candidate and roster.
    ReceiptUnbound {
        reader: Digest,
        why: Unbound,
    },
    /// An enrolled reader has no receipt for the candidate: the default stays where it is.
    ReaderUnavailable {
        reader: Digest,
    },
    /// A reader's receipt is not a pass.
    ReaderNotPassed {
        reader: Digest,
    },
    /// The cell's committed state could not be read back.
    CorruptState {
        cell: CellId,
    },
}

impl From<CellFault> for ReleaseFault {
    fn from(f: CellFault) -> Self {
        Self::Cell(f)
    }
}

impl From<ObjectFault> for ReleaseFault {
    fn from(f: ObjectFault) -> Self {
        Self::Object(f)
    }
}

/// A committed head advance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeadCommit {
    pub head: ReleaseSetId,
    pub predecessor: Option<ReleaseSetId>,
    pub roster: ReaderRosterVersion,
    pub seq: u64,
}

impl HeadCommit {
    fn encode(&self) -> Vec<u8> {
        let mut e = Enc(PROMOTE_TAG.to_vec());
        e.digest(&self.head.0);
        e.opt(self.predecessor.map(|p| p.0));
        e.digest(&self.roster.0);
        e.u64(self.seq);
        e.0
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        let mut d = Dec::new(bytes, PROMOTE_TAG)?;
        let head = ReleaseSetId(d.digest()?);
        let predecessor = d.opt()?.map(ReleaseSetId);
        let roster = ReaderRosterVersion(d.digest()?);
        let seq = d.u64()?;
        d.end()?;
        Some(Self {
            head,
            predecessor,
            roster,
            seq,
        })
    }
}

/// A committed enrollment or version replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RosterCommit {
    pub roster: ReaderRosterVersion,
    pub head: Option<ReleaseSetId>,
    pub seq: u64,
}

impl RosterCommit {
    fn encode(&self) -> Vec<u8> {
        let mut e = Enc(ENROLL_TAG.to_vec());
        e.digest(&self.roster.0);
        e.opt(self.head.map(|h| h.0));
        e.u64(self.seq);
        e.0
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        let mut d = Dec::new(bytes, ENROLL_TAG)?;
        let roster = ReaderRosterVersion(d.digest()?);
        let head = d.opt()?.map(ReleaseSetId);
        let seq = d.u64()?;
        d.end()?;
        Some(Self { roster, head, seq })
    }
}

/// Origin is checked before any CAS, including an exact retry. A digest alone
/// does not establish what the release contains. Only the immutable receipt
/// for every named member can establish eligibility for the real head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EligibleRelease {
    id: ReleaseSetId,
    predecessor: Option<ReleaseSetId>,
    roster: ReaderRosterVersion,
}

impl EligibleRelease {
    pub fn for_default(
        manifest: &ReleaseSetManifest,
        members: &[&AdmissionReceipt],
    ) -> Result<Self, ReleaseFault> {
        let mut missing: BTreeSet<_> = manifest.members.values().copied().collect();
        if missing.is_empty()
            || missing.len() != manifest.members.len()
            || missing.len() != members.len()
        {
            return Err(ReleaseFault::AdmissionSetMismatch);
        }
        for receipt in members {
            if !missing.remove(&receipt.id()) {
                return Err(ReleaseFault::AdmissionSetMismatch);
            }
            eligible(receipt, ReadTarget::RealDefaultHead).map_err(ReleaseFault::Ineligible)?;
        }
        Ok(Self {
            id: manifest.id(),
            predecessor: manifest.expected_predecessor,
            roster: manifest.expected_roster,
        })
    }

    pub const fn id(self) -> ReleaseSetId {
        self.id
    }
}

/// A promotion prepared against both coordinates, its receipts bound to the candidate and roster.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Promotion {
    scope: DefaultScope,
    candidate: ReleaseSetId,
    expected_head: Option<ReleaseSetId>,
    expected_roster: ReaderRosterVersion,
    request: Digest,
}

impl Promotion {
    pub fn candidate(&self) -> ReleaseSetId {
        self.candidate
    }

    /// Digest of the request: scope, candidate, both coordinates and every receipt.
    pub fn request(&self) -> Digest {
        self.request
    }
}

/// Capture the scope's current commit once and read that whole cut.
pub fn read_head<S: CellRead + ?Sized>(
    store: &S,
    scope: &DefaultScope,
) -> Result<HeadView, ReleaseFault> {
    read_head_at(store, scope, store.head(scope.cell()))
}

/// Reopen the exact release and reader roster seen at a prior commit.
/// The pin protects the selected state blob through decoding. Never
/// substitute the current head if the historical cut is unavailable.
pub fn read_head_at<S: CellRead + ?Sized>(
    store: &S,
    scope: &DefaultScope,
    cell_commit: CellCommitRef,
) -> Result<HeadView, ReleaseFault> {
    let cell = scope.cell();
    if cell_commit == GENESIS_COMMIT_REF {
        return Ok(HeadView {
            cell_commit,
            state: HeadState {
                head: None,
                roster: Roster::default(),
                seq: 0,
            },
        });
    }
    let corrupt = ReleaseFault::CorruptState { cell };
    let anchor = AnchorRef::from_digest(cell_commit.digest());
    let pin = store.pin(cell, anchor).ok_or_else(|| corrupt.clone())?;
    let prefix = pin.prefix();
    if prefix.cell != cell || prefix.anchor != anchor || prefix.head != cell_commit {
        return Err(corrupt);
    }
    let blobs = prefix.head_blobs();
    let mut it = blobs.iter();
    let (Some(blob), None) = (it.next(), it.next()) else {
        return Err(corrupt);
    };
    let bytes = pin.read_blob(blob).ok_or_else(|| corrupt.clone())?;
    if BlobRef::for_bytes(&bytes) != *blob {
        return Err(corrupt);
    }
    let state = HeadState::decode(scope, &bytes).ok_or(corrupt)?;
    Ok(HeadView { cell_commit, state })
}

#[cfg(not(feature = "mut-cas-head-only"))]
fn coordinates_hold(
    state: &HeadState,
    head: Option<ReleaseSetId>,
    roster: ReaderRosterVersion,
) -> bool {
    state.head == head && state.roster.version() == roster
}

#[cfg(feature = "mut-cas-head-only")]
fn coordinates_hold(
    state: &HeadState,
    head: Option<ReleaseSetId>,
    _roster: ReaderRosterVersion,
) -> bool {
    // BD-0025.5 test 2 potency mutant: the predecessor check on the head alone.
    eprintln!("MUTANT_ACTIVATED: mut-cas-head-only (compare head, ignore roster)");
    state.head == head
}

fn stale(view: &HeadView) -> ReleaseFault {
    ReleaseFault::Cell(CellFault::StaleExpected {
        current: view.cell_commit,
    })
}

/// Step 1: prepare a promotion of `candidate` against the expected head and roster. Every receipt
/// must be a pass by an enrolled reader at its enrolled version against this candidate, and every
/// enrolled reader must have one.
pub fn prepare_promotion<S: HeadStore>(
    store: &S,
    scope: &DefaultScope,
    candidate: EligibleRelease,
    expected_head: Option<ReleaseSetId>,
    expected_roster: ReaderRosterVersion,
    receipts: &[ReaderRunRef],
) -> Result<Promotion, ReleaseFault> {
    if candidate.predecessor != expected_head || candidate.roster != expected_roster {
        return Err(ReleaseFault::ManifestCoordinates);
    }
    let candidate = candidate.id();
    let view = read_head(store, scope)?;
    if !coordinates_hold(&view.state, expected_head, expected_roster) {
        return Err(stale(&view));
    }
    let roster = &view.state.roster.readers;
    let mut covered = BTreeSet::new();
    for r in receipts {
        let unbound = |why| ReleaseFault::ReceiptUnbound {
            reader: r.reader,
            why,
        };
        let enrolled = roster.get(&r.reader).ok_or(unbound(Unbound::NotEnrolled))?;
        if r.version != *enrolled {
            return Err(unbound(Unbound::Version));
        }
        if r.candidate != CandidateRef::ReleaseSet(candidate.0) {
            return Err(unbound(Unbound::Candidate));
        }
        if r.outcome != ReaderOutcome::Pass {
            return Err(ReleaseFault::ReaderNotPassed { reader: r.reader });
        }
        covered.insert(r.reader);
    }
    if let Some(reader) = roster.keys().find(|k| !covered.contains(*k)) {
        return Err(ReleaseFault::ReaderUnavailable { reader: *reader });
    }
    Ok(Promotion {
        scope: scope.clone(),
        candidate,
        expected_head,
        expected_roster,
        request: promotion_request(scope, candidate, expected_head, expected_roster, receipts),
    })
}

/// Retry lookup precedes validation. Bind the whole run, since the external
/// receipt locator can stay the same when a caller substitutes an outcome,
/// candidate, fixture or applicability. Share admission's canonical encoding.
fn reader_binding(run: &ReaderRunRef) -> Digest {
    let mut encoded = crate::custody::Enc(b"frr.src.release-head.reader/1\0".to_vec());
    run.encode(&mut encoded);
    Digest::hash(&encoded.0)
}

/// The request digest binds the scope, candidate, both coordinates and
/// complete reader runs, independently of receipt ordering.
fn promotion_request(
    scope: &DefaultScope,
    candidate: ReleaseSetId,
    expected_head: Option<ReleaseSetId>,
    expected_roster: ReaderRosterVersion,
    receipts: &[ReaderRunRef],
) -> Digest {
    let pairs: BTreeSet<(Digest, Digest)> = receipts
        .iter()
        .map(|r| (r.reader, reader_binding(r)))
        .collect();
    let mut e = Enc(PROMOTE_TAG.to_vec());
    e.str(&scope.0);
    e.digest(&candidate.0);
    e.opt(expected_head.map(|h| h.0));
    e.digest(&expected_roster.0);
    e.u64(pairs.len() as u64);
    for (reader, receipt) in &pairs {
        e.digest(reader);
        e.digest(receipt);
    }
    Digest::hash(&e.0)
}

/// Steps 2, 4 and 5: commit a prepared promotion. An exact retry returns the committed result; the
/// same key with another request is `KeyConflict`. Otherwise both coordinates are compared again at
/// commit and the new head is published root-last with the request disposition.
pub fn commit_promotion<S: HeadStore>(
    store: &mut S,
    p: &Promotion,
    key: IdempotencyKey,
) -> Result<HeadCommit, ReleaseFault> {
    let disposition = disposition(PROMOTE_TAG, p.request);
    if let Some(receipt) = prior(store, &key, &disposition)? {
        return HeadCommit::decode(&receipt).ok_or(ReleaseFault::CorruptState {
            cell: p.scope.cell(),
        });
    }
    let view = read_head(store, &p.scope)?;
    if !coordinates_hold(&view.state, p.expected_head, p.expected_roster) {
        return Err(stale(&view));
    }
    let next = HeadState {
        head: Some(p.candidate),
        roster: view.state.roster.clone(),
        seq: view.state.seq + 1,
    };
    let done = HeadCommit {
        head: p.candidate,
        predecessor: view.state.head,
        roster: view.state.roster.version(),
        seq: next.seq,
    };
    publish(
        store,
        &p.scope,
        view.cell_commit,
        &next,
        p.request,
        disposition,
        done.encode(),
        key,
    )?;
    Ok(done)
}

/// Steps 1–5 in one call. An exact retry returns the committed result even after a later head
/// advance, so the key is looked up before either coordinate is compared.
pub fn advance_head<S: HeadStore>(
    store: &mut S,
    scope: &DefaultScope,
    candidate: EligibleRelease,
    expected_head: Option<ReleaseSetId>,
    expected_roster: ReaderRosterVersion,
    receipts: &[ReaderRunRef],
    key: IdempotencyKey,
) -> Result<HeadCommit, ReleaseFault> {
    let request = promotion_request(
        scope,
        candidate.id(),
        expected_head,
        expected_roster,
        receipts,
    );
    if let Some(receipt) = prior(store, &key, &disposition(PROMOTE_TAG, request))? {
        return HeadCommit::decode(&receipt)
            .ok_or(ReleaseFault::CorruptState { cell: scope.cell() });
    }
    let p = prepare_promotion(
        store,
        scope,
        candidate,
        expected_head,
        expected_roster,
        receipts,
    )?;
    commit_promotion(store, &p, key)
}

/// Step 3: enroll `run.reader` at `run.version`, or replace its version, after checking that the
/// head it tested is still the head and the roster is the expected one. With a head, the run must
/// be a pass against it.
pub fn enroll_reader<S: HeadStore>(
    store: &mut S,
    scope: &DefaultScope,
    run: &ReaderRunRef,
    tested_head: Option<ReleaseSetId>,
    expected_roster: ReaderRosterVersion,
    key: IdempotencyKey,
) -> Result<RosterCommit, ReleaseFault> {
    let mut e = Enc(ENROLL_TAG.to_vec());
    e.str(&scope.0);
    e.digest(&run.reader);
    e.digest(&run.version.0);
    e.digest(&reader_binding(run));
    e.opt(tested_head.map(|h| h.0));
    e.digest(&expected_roster.0);
    let request = Digest::hash(&e.0);
    let disposition = disposition(ENROLL_TAG, request);
    if let Some(receipt) = prior(store, &key, &disposition)? {
        return RosterCommit::decode(&receipt)
            .ok_or(ReleaseFault::CorruptState { cell: scope.cell() });
    }
    let view = read_head(store, scope)?;
    if view.state.head != tested_head || view.state.roster.version() != expected_roster {
        return Err(stale(&view));
    }
    if let Some(head) = tested_head {
        if run.candidate != CandidateRef::ReleaseSet(head.0) {
            return Err(ReleaseFault::ReceiptUnbound {
                reader: run.reader,
                why: Unbound::Candidate,
            });
        }
        if run.outcome != ReaderOutcome::Pass {
            return Err(ReleaseFault::ReaderNotPassed { reader: run.reader });
        }
    }
    let mut roster = view.state.roster.clone();
    roster.readers.insert(run.reader, run.version);
    let next = HeadState {
        head: view.state.head,
        roster,
        seq: view.state.seq + 1,
    };
    let done = RosterCommit {
        roster: next.roster.version(),
        head: next.head,
        seq: next.seq,
    };
    publish(
        store,
        scope,
        view.cell_commit,
        &next,
        request,
        disposition,
        done.encode(),
        key,
    )?;
    Ok(done)
}

fn disposition(tag: &[u8], request: Digest) -> Vec<u8> {
    let mut d = tag.to_vec();
    d.extend_from_slice(request.as_bytes());
    d
}

/// The committed reply for `key` when it was committed with this disposition; `KeyConflict` when
/// it was used for another request.
fn prior<S: HeadStore>(
    store: &S,
    key: &IdempotencyKey,
    disposition: &[u8],
) -> Result<Option<Vec<u8>>, ReleaseFault> {
    match store.lookup(key) {
        None => Ok(None),
        Some(row) if row.disposition != disposition => Err(CellFault::KeyConflict.into()),
        Some(row) => match row.state {
            IdemState::Committed => Ok(Some(row.receipt)),
            IdemState::InProgress => Err(CellFault::InProgress {
                disposition: row.disposition,
            }
            .into()),
        },
    }
}

/// Root-last publication (§33.4): stage and persist the new state, then commit it with the
/// request record and disposition in one metadata transaction against `expected`.
#[allow(clippy::too_many_arguments)]
fn publish<S: HeadStore>(
    store: &mut S,
    scope: &DefaultScope,
    expected: CellCommitRef,
    next: &HeadState,
    request: Digest,
    disposition: Vec<u8>,
    receipt: Vec<u8>,
    key: IdempotencyKey,
) -> Result<(), ReleaseFault> {
    let cell = scope.cell();
    let bytes = next.encode(scope);
    let res = store.reserve(cell, vec![BlobRef::for_bytes(&bytes)])?;
    let staged = store.install(&res, &bytes)?;
    store.persist(&staged)?;
    let (mut writer, _epoch) = store.acquire(cell)?;
    let out = writer.commit(CellWrite {
        expected,
        proposal: CanonicalBatch::new(vec![request])
            .with_staged(staged)
            .with_idem_payload(disposition, receipt),
        key,
    });
    drop(writer);
    if let Err(fault) = out {
        // Best effort: a crashed store refuses this too and resolves the reservation on reopen.
        let _ = store.abandon(&res);
        return Err(fault.into());
    }
    Ok(())
}

struct Enc(Vec<u8>);

impl Enc {
    fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_be_bytes());
    }

    fn digest(&mut self, d: &Digest) {
        self.0.extend_from_slice(d.as_bytes());
    }

    fn opt(&mut self, d: Option<Digest>) {
        match d {
            Some(d) => {
                self.0.push(1);
                self.digest(&d);
            }
            None => self.0.push(0),
        }
    }

    fn str(&mut self, s: &str) {
        self.u64(s.len() as u64);
        self.0.extend_from_slice(s.as_bytes());
    }
}

struct Dec<'a> {
    b: &'a [u8],
}

impl<'a> Dec<'a> {
    fn new(b: &'a [u8], tag: &[u8]) -> Option<Self> {
        Some(Self {
            b: b.strip_prefix(tag)?,
        })
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.b.len() < n {
            return None;
        }
        let (head, rest) = self.b.split_at(n);
        self.b = rest;
        Some(head)
    }

    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_be_bytes(self.take(8)?.try_into().ok()?))
    }

    fn digest(&mut self) -> Option<Digest> {
        Some(Digest::from_bytes(self.take(32)?.try_into().ok()?))
    }

    fn opt(&mut self) -> Option<Option<Digest>> {
        match self.take(1)? {
            [0] => Some(None),
            [1] => Some(Some(self.digest()?)),
            _ => None,
        }
    }

    fn str(&mut self) -> Option<String> {
        let n = usize::try_from(self.u64()?).ok()?;
        String::from_utf8(self.take(n)?.to_vec()).ok()
    }

    fn end(&self) -> Option<()> {
        self.b.is_empty().then_some(())
    }
}
