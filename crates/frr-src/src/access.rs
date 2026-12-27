//! Bind a Waybill source read to the permissions of its producing session
//! (BD-0029.2, LIC-3). A cut restricts consumption. It cannot shrink taint.
//!
//! The service supplies its authenticated principal and the pinned snapshots
//! that back its source stores. A request can name a datum, never a read set.
//! The adapter exposes no store handle and retains the pins for the query.

use std::collections::{BTreeMap, BTreeSet};

use frr_claim::{
    About, CanonicalQuantity, Claim, ClaimRefusal, EstimandRef, EvidenceRead, ProducerAccessProof,
    Provenance, ROW_INFORMATION_CUT_INELIGIBLE, ReadSetRef, RecipeRef, RefClassAudit, RefClassRef,
    SpatialSupport, WitnessRef,
    claim::{ROW_DIGEST_FAILURE_CODE, SourceLeafRequest},
};
use frr_core::{
    ContentHash,
    ids::{AnchorRef, EvidenceCutId},
    lane::LicenceLane,
    time::{SourceArtifactRef, UtcMillis},
};
use frr_store::{BlobRef, ReaderPin};

use crate::{
    Admissibility, Registry, SourceEntry, SourceStatus,
    custody::{AcquisitionDisposition, LicenceEvidenceRef, Snapshot},
    licence_floor, private_scope,
    taint::{
        MixedScopeReceipt, Principal, ReadSet, Readable, ScopeTerms, Store, TaintRefusal,
        check_mixed_scopes, taint_of,
    },
};

/// Project a trusted Waybill session into Gauge's producer proof and the
/// committed raw hashes it opens. This operation takes no query or use log.
/// The optional pair supplies all applicable terms and the joint receipt.
pub fn attest<'a>(
    principal: &Principal,
    registry: &Registry,
    catalog: impl IntoIterator<Item = (&'a Snapshot, &'a ReaderPin)>,
    private: Option<(&[ScopeTerms], &MixedScopeReceipt)>,
) -> Result<(ProducerAccessProof, BTreeSet<ContentHash>), ClaimRefusal> {
    let session = SourceSession::bind(principal, registry, catalog, private)?;
    let members = session.members();
    Ok((session.proof, members))
}

/// Read a nonempty sequence of source artifacts at one cut. Run the producer
/// only after *every* input passes the cut, grant and committed-byte checks.
/// It receives the bytes in request order and a constructor for their exact
/// provenance. The producer can specify its recipe and witnesses, but cannot
/// omit inputs, substitute another session or supply its own access proof.
///
/// The service must supply the current principal and grant catalog for every
/// call. Never accept either of them from the requesting actor.
pub fn source_leaf<'a, Q: CanonicalQuantity>(
    principal: &Principal,
    registry: &Registry,
    catalog: impl IntoIterator<Item = (&'a Snapshot, &'a ReaderPin)>,
    private: Option<(&[ScopeTerms], &MixedScopeReceipt)>,
    register: &dyn EvidenceRead,
    (cut, inputs): (EvidenceCutId, &[SourceArtifactRef]),
    produce: impl FnOnce(
        &[Vec<u8>],
        &dyn Fn(Option<RecipeRef>, Vec<WitnessRef>) -> Provenance,
    ) -> Result<SourceLeafRequest<Q>, ClaimRefusal>,
) -> Result<Claim<Q>, ClaimRefusal> {
    if inputs.is_empty() {
        return Err(cut_refusal());
    }
    let session = SourceSession::bind(principal, registry, catalog, private)?;
    let mut query = session.query(cut, register)?;
    let bytes = inputs
        .iter()
        .map(|&src| query.read(src))
        .collect::<Result<Vec<_>, _>>()?;
    let request = produce(&bytes, &|recipe, witnesses| {
        query.provenance(recipe, witnesses)
    })?;
    query.issue(request)
}

fn store_for(entry: &SourceEntry) -> Result<Store, ClaimRefusal> {
    if entry.admissibility != licence_floor(entry) || entry.status != SourceStatus::Active {
        return Err(cut_refusal());
    }
    match entry.admissibility {
        Admissibility::Admitted(LicenceLane::Open) => Ok(Store::Open),
        Admissibility::Admitted(LicenceLane::ShareAlike) => Ok(Store::ShareAlike),
        Admissibility::Admitted(LicenceLane::Private) => private_scope(entry)
            .map(Store::Private)
            .ok_or_else(cut_refusal),
        _ => Err(cut_refusal()),
    }
}

fn cut_refusal() -> ClaimRefusal {
    ClaimRefusal::registered_by_name(
        ROW_INFORMATION_CUT_INELIGIBLE,
        "input or access record is unavailable for this cut",
        "frr-src::access",
    )
}

fn licence_refusal(err: TaintRefusal) -> ClaimRefusal {
    match err {
        TaintRefusal::Lic8MetricRead { .. } => ClaimRefusal::registered_by_code(
            330,
            "Export closure breach",
            "a restricted metric cannot enter an Open recipe",
            "frr-src::access",
        ),
        TaintRefusal::MixedScopes { .. } => ClaimRefusal::pending_cv6(
            "private scopes require compatible producer and recipient grants",
        ),
    }
}

fn integrity() -> ClaimRefusal {
    ClaimRefusal::registered_by_code(
        ROW_DIGEST_FAILURE_CODE,
        "Digest failure",
        "committed source could not be verified",
        "frr-src::access",
    )
}

fn digest<T: serde::Serialize>(value: &T) -> Result<ContentHash, ClaimRefusal> {
    serde_json::to_vec(value)
        .map(|v| ContentHash::hash(&v))
        .map_err(|_| integrity())
}

/// One immutable projection per grant. The source catalog is independent of
/// the eventual query. Capability revocation requires a fresh binding.
struct SourceSession<'a> {
    pins: BTreeMap<ContentHash, &'a ReaderPin>,
    proof: ProducerAccessProof,
}

impl<'a> SourceSession<'a> {
    /// Resolve the actual BD-0025.3 capabilities, including unused store and
    /// artifact grants. Only registered source snapshots grant raw byte reads.
    fn bind(
        principal: &Principal,
        registry: &Registry,
        catalog: impl IntoIterator<Item = (&'a Snapshot, &'a ReaderPin)>,
        private: Option<(&[ScopeTerms], &MixedScopeReceipt)>,
    ) -> Result<Self, ClaimRefusal> {
        let (terms, receipt) = private.unzip();
        let readable = ReadSet::for_principal(principal).map_err(licence_refusal)?;
        let mut sources = BTreeSet::new();
        let mut stores = BTreeSet::new();
        let mut grants = BTreeSet::new();
        for r in readable.readable() {
            grants.insert(digest(r)?);
            match r {
                Readable::Source(id) => {
                    let entry = registry
                        .latest(id)
                        .filter(|e| e.id == *id)
                        .ok_or_else(cut_refusal)?;
                    store_for(entry)?;
                    sources.insert(id);
                }
                Readable::Store(s) => {
                    stores.insert(s);
                }
                Readable::Artifact(_) => {}
            }
        }
        let mut taint = taint_of(&readable, registry);
        let mut pins = BTreeMap::new();
        let mut snapshots = BTreeSet::new();
        for (snapshot, pin) in catalog {
            let m = snapshot.manifest();
            let explicit = sources.contains(&m.source);
            if !explicit && stores.is_empty() {
                continue;
            }
            let Some(e) = registry.latest(&m.source) else {
                if explicit {
                    return Err(cut_refusal());
                }
                continue;
            };
            if !explicit && !store_for(e).is_ok_and(|lane| stores.contains(&lane)) {
                continue;
            }
            if !snapshot.verify() {
                return Err(integrity());
            }
            if e.id != m.source
                || e.version != m.entry_version
                || e.schema != m.schema
                || e.admissibility != Admissibility::Admitted(m.lane)
                || !matches!(m.licence_evidence,LicenceEvidenceRef::Captured(id) if Some(id)==e.licence_evidence)
                || !matches!(
                    m.acquisition,
                    AcquisitionDisposition::Complete { .. }
                        | AcquisitionDisposition::CompleteUnpinned
                )
                || m.raw.is_empty()
            {
                return Err(cut_refusal());
            }
            // A whole-store capability also carries each source's attribution.
            taint = taint.join(&crate::taint::source_taint(&m.source, Some(e)));
            snapshots.insert(snapshot.id());
            for blob in &m.raw {
                if !pin.prefix().contains_blob(blob) {
                    return Err(integrity());
                }
                pins.insert(blob.digest(), pin);
            }
        }
        check_mixed_scopes(&taint, terms.unwrap_or_default(), receipt).map_err(licence_refusal)?;
        let attestation = digest(&("frr.src.access.v1", grants, snapshots, &taint, receipt))?;
        let key = ReadSetRef::from_digest(digest(&(
            "frr.src.readable.v1",
            attestation,
            pins.keys().collect::<Vec<_>>(),
        ))?);
        Ok(Self {
            pins,
            proof: ProducerAccessProof::bound(key, taint, attestation),
        })
    }

    fn members(&self) -> BTreeSet<ContentHash> {
        self.pins.keys().copied().collect()
    }

    /// The register owns the cut. Require its full, independently addressed read set.
    fn query<'q>(
        &'q self,
        cut: EvidenceCutId,
        register: &'q dyn EvidenceRead,
    ) -> Result<SourceQuery<'q>, ClaimRefusal> {
        let resolved = register.resolved_cut(cut).map_err(|_| cut_refusal())?;
        resolved.verify_id(cut)?;
        let eligible = register
            .resolved_cut_eligible(cut)
            .ok_or_else(cut_refusal)?;
        if register.read_set_members(resolved.eligible()).as_ref() != Some(&eligible) {
            return Err(integrity());
        }
        Ok(SourceQuery {
            session: self,
            register,
            cut,
            eligible,
            used: BTreeSet::new(),
            sources: Vec::new(),
        })
    }
}

/// Consumed inputs accumulate on the port that returns their bytes.
struct SourceQuery<'q> {
    session: &'q SourceSession<'q>,
    register: &'q dyn EvidenceRead,
    cut: EvidenceCutId,
    eligible: BTreeSet<ContentHash>,
    used: BTreeSet<ContentHash>,
    sources: Vec<SourceArtifactRef>,
}

impl SourceQuery<'_> {
    fn read(&mut self, source: SourceArtifactRef) -> Result<Vec<u8>, ClaimRefusal> {
        let key = source.digest();
        if !self.eligible.contains(&key) {
            return Err(cut_refusal());
        }
        let pin = self.session.pins.get(&key).ok_or_else(cut_refusal)?;
        let bytes = pin
            .read_blob(&BlobRef::from_content_hash(key))
            .ok_or_else(integrity)?;
        if ContentHash::hash(&bytes) != key {
            return Err(integrity());
        }
        self.used.insert(key);
        self.sources.push(source);
        Ok(bytes)
    }

    fn consumed(&self) -> ReadSetRef {
        let mut bytes = b"frr.src.consumed.v1\0".to_vec();
        for hash in &self.used {
            bytes.extend(hash.as_bytes());
        }
        ReadSetRef::from_digest(ContentHash::hash(&bytes))
    }

    fn provenance(&self, recipe: Option<RecipeRef>, witnesses: Vec<WitnessRef>) -> Provenance {
        Provenance::new(
            vec![],
            self.sources.clone(),
            recipe,
            self.cut,
            self.consumed(),
            self.session.proof.read_set(),
            witnesses,
        )
    }

    /// Require exactly the session's reads, even if the caller knows an older
    /// valid access reference or provides a second grant on the same bytes.
    fn issue<Q: CanonicalQuantity>(
        &self,
        request: SourceLeafRequest<Q>,
    ) -> Result<Claim<Q>, ClaimRefusal> {
        let p = &request.provenance;
        if self.used.is_empty() || *p != self.provenance(p.transformation(), p.witnesses().to_vec())
        {
            return Err(cut_refusal());
        }
        Claim::source_leaf(request, &Issuance(self))
    }
}

// Keep the proof resolver private: no path around the consumed-set check.
struct Issuance<'a>(&'a SourceQuery<'a>);

impl EvidenceRead for Issuance<'_> {
    fn resolved_cut_eligible(&self, cut: EvidenceCutId) -> Option<BTreeSet<ContentHash>> {
        (cut == self.0.cut).then(|| self.0.eligible.clone())
    }
    fn cut_anchor_time(&self, cut: EvidenceCutId) -> Option<(AnchorRef, UtcMillis)> {
        self.0.register.cut_anchor_time(cut)
    }
    fn anchor_time(&self, anchor: AnchorRef) -> Option<UtcMillis> {
        self.0.register.anchor_time(anchor)
    }
    fn read_set_members(&self, id: ReadSetRef) -> Option<BTreeSet<ContentHash>> {
        if id == self.0.consumed() {
            Some(self.0.used.clone())
        } else {
            (id == self.0.session.proof.read_set()).then(|| self.0.session.members())
        }
    }
    fn producer_access_proof(&self, id: ReadSetRef) -> Option<ProducerAccessProof> {
        (id == self.0.session.proof.read_set()).then(|| self.0.session.proof.clone())
    }
    fn estimand_about(&self, id: EstimandRef) -> Option<About> {
        self.0.register.estimand_about(id)
    }
    fn recomputed_source_digest(&self, src: SourceArtifactRef) -> Option<ContentHash> {
        self.0.used.get(&src.digest()).copied()
    }
    fn support_operation_admitted(
        &self,
        parents: &[SpatialSupport],
        target: &SpatialSupport,
    ) -> bool {
        self.0.register.support_operation_admitted(parents, target)
    }
    fn ref_class_audit(&self, basis: RefClassRef) -> Option<RefClassAudit> {
        self.0.register.ref_class_audit(basis)
    }
}
