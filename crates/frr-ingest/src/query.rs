//! A Waybill reader over one admission chain (BD-0029.4, MF-2).
//!
//! The host supplies committed pins, frozen delivery records and the current
//! authenticated session. No caller-provided timestamp creates a delivery,
//! admission or grant. The reader never advances a release head.
use std::collections::{BTreeMap, BTreeSet};

pub use frr_claim::{AsOf, InformationCut};
use frr_claim::{
    ClaimRefusal, EvidenceRead, ProducerAccessProof, ROW_HINDCAST_WITHOUT_WITNESS,
    ROW_INFORMATION_CUT_INELIGIBLE, ResolvedCut, VisibilityRelationRef,
    claim::{ROW_ACCESS_BOUNDARY_CODE, ROW_DIGEST_FAILURE_CODE},
};
use frr_core::{
    ContentHash,
    ids::{AnchorRef, EvidenceCutId, PrincipalRef},
    time::{UtcMillis, witness::RecordStamp},
};
use frr_src::{
    Registry, access,
    admission::{AdmissionId, AdmissionReceipt, ReadGate, ReadTarget},
    custody::Interpretation,
    cut::RelationLog,
    taint::Principal,
};
use frr_store::ReaderPin;

use crate::{BlobRef, BlobStore, CanonicalTable, CommittedSnapshots, Parser, Snapshot};

mod evidence;
use evidence::{Evidence, Frame};
#[cfg(feature = "fixture-adapter")]
pub mod fixture;

fn unavailable() -> ClaimRefusal {
    ClaimRefusal::registered_by_name(
        ROW_INFORMATION_CUT_INELIGIBLE,
        "no eligible revision for this query",
        "frr-ingest::query",
    )
}
fn authority() -> ClaimRefusal {
    ClaimRefusal::registered_by_code(
        ROW_ACCESS_BOUNDARY_CODE,
        "Access-class boundary",
        "this session cannot access the requested scope",
        "frr-ingest::query",
    )
}
fn integrity() -> ClaimRefusal {
    ClaimRefusal::registered_by_code(
        ROW_DIGEST_FAILURE_CODE,
        "Digest failure",
        "the committed source revision could not be verified",
        "frr-ingest::query",
    )
}
fn unwitnessed() -> ClaimRefusal {
    ClaimRefusal::registered_by_name(
        ROW_HINDCAST_WITHOUT_WITNESS,
        "a public archive requires evidence of availability for this vintage",
        "frr-ingest::query",
    )
}
fn digest<T: serde::Serialize>(value: &T) -> Result<ContentHash, ClaimRefusal> {
    serde_json::to_vec(value)
        .map(|b| ContentHash::hash(&b))
        .map_err(|_| integrity())
}

/// These are host inputs. A Cab request can select a cut, never these grants.
#[derive(Clone, Copy)]
pub struct Session<'a> {
    pub actor: PrincipalRef,
    pub capabilities: &'a Principal,
    pub grant: ContentHash,
}

struct Revision<R> {
    snapshot: Snapshot,
    pin: ReaderPin,
    table: CanonicalTable<R>,
    committed: UtcMillis,
    stamp: RecordStamp,
}

#[derive(Clone)]
struct Selection {
    admission: AdmissionId,
    cut: ResolvedCut,
    id: EvidenceCutId,
    access: ProducerAccessProof,
    output_digest: ContentHash,
}

/// Typed recipient result. The original admission clock remains intact even
/// when the cut reconstructs public availability at an earlier date.
#[derive(Debug)]
pub struct Answer<'a, R> {
    pub admission: AdmissionId,
    pub record: RecordStamp,
    pub cut: ResolvedCut,
    pub id: EvidenceCutId,
    pub access: ProducerAccessProof,
    pub table: &'a CanonicalTable<R>,
    pub output_digest: ContentHash,
}

/// The registry, use and origin target are fixed for the lifetime of this
/// reader. Only a trusted importer can append to it. Updating an entry never
/// replaces the pins, visibility records or parsed tables seen by old cuts.
pub struct Archive<P: Parser> {
    registry: Registry,
    parser: P,
    scope: String,
    target: ReadTarget,
    roles: Option<frr_claim::RolePlanRef>,
    gate: ReadGate,
    revisions: BTreeMap<AdmissionId, Revision<P::Row>>,
    head: Option<AdmissionId>,
    times: BTreeMap<AnchorRef, UtcMillis>,
    relations: RelationLog,
    frames: BTreeMap<VisibilityRelationRef, Frame>,
    witnesses:
        BTreeMap<frr_core::time::AvailabilityWitnessRef, frr_claim::AvailabilityWitnessRecord>,
    cache: BTreeMap<ContentHash, Selection>,
    hits: u64,
}

struct Pinned<'a>(&'a ReaderPin);
impl BlobStore for Pinned<'_> {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        self.0.read_blob(blob)
    }
}

impl<P: Parser> Archive<P> {
    pub fn new(registry: Registry, parser: P, scope: String, target: ReadTarget) -> Self {
        Self {
            registry,
            parser,
            scope,
            target,
            roles: None,
            gate: ReadGate::default(),
            revisions: BTreeMap::new(),
            head: None,
            times: BTreeMap::new(),
            relations: RelationLog::default(),
            frames: BTreeMap::new(),
            witnesses: BTreeMap::new(),
            cache: BTreeMap::new(),
            hits: 0,
        }
    }
    /// A fitted source binds one registered role plan before the first
    /// revision. Its identity travels in the resolved evidence cut.
    pub(crate) fn for_role(
        registry: Registry,
        parser: P,
        scope: String,
        role: frr_src::Role,
        plan: frr_src::RolePlanId,
    ) -> Result<Self, ClaimRefusal> {
        let registered = registry.roles.plans.get(&plan).ok_or_else(authority)?;
        if registered.id() != plan
            || !registered
                .assignments
                .iter()
                .any(|a| a.source == parser.source() && a.role == role)
        {
            return Err(authority());
        }
        let mut archive = Self::new(registry, parser, scope, ReadTarget::RealCut(role));
        archive.roles = Some(frr_claim::RolePlanRef::from_digest(digest(&(
            "frr.src.role-plan.v1",
            plan,
        ))?));
        Ok(archive)
    }
    pub fn head(&self) -> Option<AdmissionId> {
        self.head
    }
    pub fn cache_hits(&self) -> u64 {
        self.hits
    }

    /// Re-execute the registered parser on a snapshot-scoped read port. The
    /// caller cannot attach another table to a valid receipt. Reject a fork or
    /// mismatched pin before changing any part of the visible history.
    pub fn append(
        &mut self,
        receipt: AdmissionReceipt,
        snapshot: Snapshot,
        pin: ReaderPin,
        committed: UtcMillis,
    ) -> Result<AdmissionId, ClaimRefusal> {
        let id = receipt.id();
        let stamp = receipt.anchor();
        let manifest = snapshot.manifest();
        if self.scope.is_empty()
            || !receipt.admits_use(&self.scope)
            || manifest.source != self.parser.source()
            || manifest.retrieved_at > committed
            || stamp.first_known_at() > committed
            || receipt.prev() != self.head
            || self.times.contains_key(&pin.anchor())
            || self.revisions.contains_key(&id)
        {
            return Err(unavailable());
        }
        frr_src::admission::eligible(&receipt, self.target).map_err(|_| authority())?;
        if let frr_src::admission::OriginBinding::Real { custody } = receipt.origin()
            && custody != snapshot.id()
        {
            return Err(integrity());
        }
        if stamp.committed_at() != pin.anchor()
            || !pin.prefix().commits.last().is_some_and(|c| {
                c.cell == pin.cell()
                    && c.anchor_ref() == pin.anchor()
                    && c.commit_ref() == pin.head()
            })
        {
            return Err(integrity());
        }
        if let Some(head) = self.head {
            let previous = self.revisions.get(&head).ok_or_else(integrity)?;
            let before = previous.pin.prefix();
            if committed < previous.committed
                || pin.cell() != before.cell
                || !pin.prefix().commits.starts_with(&before.commits)
            {
                return Err(integrity());
            }
        }
        let mut data = CommittedSnapshots::default();
        let key = data
            .commit(snapshot.clone(), &Pinned(&pin))
            .map_err(|_| integrity())?;
        let table = data
            .read(key, |s, blobs| self.parser.parse(s, blobs))
            .map_err(|_| {
                ClaimRefusal::registered_by_code(
                    275,
                    "Source interpretation",
                    "registered parser could not interpret the committed source",
                    "frr-ingest::query",
                )
            })?;
        let reading = Interpretation {
            snapshot: key,
            parser: self.parser.version(),
            schema: manifest.schema.clone(),
            canonical: table.digest,
        };
        if !table.verify() || receipt.interpretation() != reading.id() {
            return Err(integrity());
        }
        self.gate.add(receipt, reading);
        self.times.insert(pin.anchor(), committed);
        self.revisions.insert(
            id,
            Revision {
                snapshot,
                pin,
                table,
                committed,
                stamp,
            },
        );
        self.head = Some(id);
        Ok(id)
    }

    fn permitted(&self, session: Session<'_>, at: &AsOf) -> Result<(), ClaimRefusal> {
        match *at.information() {
            InformationCut::Actor {
                principal,
                visibility,
                ..
            } => {
                if principal != session.actor {
                    return Err(authority());
                }
                let historic = self
                    .relations
                    .get(&visibility.digest())
                    .ok_or_else(unavailable)?;
                if historic.principal != principal || !self.frames.contains_key(&visibility) {
                    return Err(unavailable());
                }
                if !historic.grants.contains(&session.grant)
                    || !self
                        .relations
                        .head(&principal)
                        .is_some_and(|r| r.grants.contains(&session.grant))
                {
                    return Err(authority());
                }
                Ok(())
            }
            InformationCut::PublicHindcast { .. } => Ok(()),
            // This is the desk reader. It cannot open the whole twin.
            InformationCut::TwinRecord => Err(authority()),
        }
    }

    /// Find a visible revision. Cache only immutable selections. The key binds
    /// the requested prefix, actor, licence capabilities and frozen relation.
    /// The current grant is separate: no hit can stand in for a live recheck.
    pub fn query(
        &mut self,
        session: Session<'_>,
        at: &AsOf,
    ) -> Result<Answer<'_, P::Row>, ClaimRefusal> {
        let selected = self.lookup(session, at)?;
        self.answer(selected)
    }

    /// Issue a record claim for a reconstructed public vintage. Bind the
    /// claim to the same parser, full raw input set and later admission clock
    /// as the answer. The reconstructed flag lives on its resolved cut.
    pub fn reconstruct<Q: frr_claim::CanonicalQuantity>(
        &mut self,
        session: Session<'_>,
        at: &AsOf,
        produce: impl FnOnce(
            &Answer<'_, P::Row>,
            frr_claim::Provenance,
        ) -> Result<frr_claim::SourceLeafRequest<Q>, ClaimRefusal>,
    ) -> Result<(Answer<'_, P::Row>, frr_claim::Claim<Q>), ClaimRefusal> {
        use frr_claim::{EvidenceClass, Plane, RecipeRef};
        use frr_core::time::SourceArtifactRef;
        if !matches!(at.information(), InformationCut::PublicHindcast { .. }) {
            return Err(unavailable());
        }
        let selected = self.lookup(session, at)?;
        let answer = self.answer(selected)?;
        let r = self
            .revisions
            .get(&answer.admission)
            .ok_or_else(integrity)?;
        let sources = r
            .snapshot
            .manifest()
            .raw
            .iter()
            .map(|b| SourceArtifactRef::from_digest(b.digest()))
            .collect::<Vec<_>>();
        let mut evidence = Evidence::new(self, at, session);
        evidence.bind(
            answer.admission,
            sources.iter().map(|s| s.digest()).collect(),
        )?;
        let recipe = RecipeRef::from_digest(self.parser.version().0);
        let claim = access::source_leaf(
            session.capabilities,
            &self.registry,
            [(&r.snapshot, &r.pin)],
            None,
            &evidence,
            (answer.id, &sources),
            |_, provenance| {
                let expected = provenance(Some(recipe), vec![]);
                let request = produce(&answer, expected.clone())?;
                if request.provenance != expected
                    || request.clocks.record() != answer.record
                    || request.plane != Plane::Record
                    || request.clocks.simulation().is_some()
                    || (matches!(self.target, ReadTarget::Synthetic(_))
                        && request.class != EvidenceClass::Synthetic)
                {
                    return Err(unavailable());
                }
                Ok(request)
            },
        )?;
        Ok((answer, claim))
    }

    fn lookup(&mut self, session: Session<'_>, at: &AsOf) -> Result<Selection, ClaimRefusal> {
        let permissions = access::attest(session.capabilities, &self.registry, [], None)?.0;
        let key = digest(&(
            "frr.src.lookup.v1",
            at,
            session.actor,
            session.grant,
            permissions.read_set(),
        ))?;
        let cached = self.cache.get(&key);
        if cfg!(feature = "mut-warm-cache-skip-grant") && cached.is_some() {
            eprintln!("MUTANT_ACTIVATED: mut-warm-cache-skip-grant (trust cached authorization)");
        } else {
            self.permitted(session, at)?;
        }
        let selection = if let Some(hit) = cached {
            self.hits = self.hits.saturating_add(1);
            hit.clone()
        } else {
            let found = self.resolve(session, at)?;
            self.cache.insert(key, found.clone());
            found
        };
        Ok(selection)
    }

    fn answer(&self, selection: Selection) -> Result<Answer<'_, P::Row>, ClaimRefusal> {
        let revision = self
            .revisions
            .get(&selection.admission)
            .ok_or_else(integrity)?;
        Ok(Answer {
            admission: selection.admission,
            record: revision.stamp,
            id: selection.id,
            cut: selection.cut,
            access: selection.access,
            table: &revision.table,
            output_digest: selection.output_digest,
        })
    }

    fn resolve(&self, session: Session<'_>, at: &AsOf) -> Result<Selection, ClaimRefusal> {
        let mut evidence = Evidence::new(self, at, session);
        let (receipt, _) =
            frr_src::query::select(&self.gate, at, &self.scope, self.target, &evidence)?;
        let mut admission = receipt.id();
        if cfg!(feature = "mut-cut-latest-version")
            && let Some(latest) = self.head
            && admission != latest
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-cut-latest-version (replace the pinned selection by current head)"
            );
            admission = latest;
        }
        let r = self.revisions.get(&admission).ok_or_else(integrity)?;
        let (access, members) = access::attest(
            session.capabilities,
            &self.registry,
            [(&r.snapshot, &r.pin)],
            None,
        )?;
        if members.is_empty() {
            return Err(authority());
        }
        evidence.bind(admission, members)?;
        let (cut, id) = frr_claim::resolve(at, r.snapshot.manifest().lane, self.roles, &evidence)?;
        if evidence.actor_grant_withdrawn(session.actor, id) {
            return Err(authority());
        }
        let output_digest = digest(&(
            "frr.src.answer.v1",
            admission.0,
            r.stamp,
            r.table.digest.0,
            id,
            access.read_set(),
            access.taint(),
        ))?;
        Ok(Selection {
            admission,
            cut,
            id,
            access,
            output_digest,
        })
    }
}
