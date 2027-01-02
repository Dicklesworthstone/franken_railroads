//! Project Waybill's immutable delivery records and witnessed source vintages
//! onto the exact inputs checked by Gauge. Future relations are never joined
//! into an earlier frame.
use super::*;
use frr_claim::{
    About, AvailabilityWitnessRecord, CutDependency, CutInputManifest, DependencyKind, EstimandRef,
    ReadSetRef, RefClassAudit, RefClassRef, RolePlanRef, SpatialSupport,
    cut::{DatumVisibility, VisibilityBasisView},
};
use frr_core::{
    ids::{WorldGeneration, WorldId},
    lane::LicenceLane,
    time::{
        AvailabilityWitnessRef, Bound, Bounds, DeliveryCursor, OperatingCalendar, PinnedZoneRules,
        SourceArtifactRef, Tick,
    },
};
use frr_src::{
    custody::Retrieval,
    cut::{
        Audience, AvailabilityEvidence, AvailabilityWitness, VisibilityBasis, VisibilityRelation,
    },
};

pub(super) struct Frame {
    basis: VisibilityBasisView,
    deliveries: BTreeMap<ContentHash, DatumVisibility>,
    world: Option<(WorldId, WorldGeneration)>,
}

fn datum(id: ContentHash, published: Tick) -> DatumVisibility {
    DatumVisibility {
        datum: id,
        published,
        deliveries: Vec::new(),
        dated: Vec::new(),
    }
}

impl<P: Parser> Archive<P> {
    fn record_frame(
        &mut self,
        relation: VisibilityRelation,
        frame: Frame,
    ) -> Result<VisibilityRelationRef, ClaimRefusal> {
        let key = VisibilityRelationRef::from_digest(relation.content_hash());
        if self.frames.contains_key(&key) {
            return Err(unavailable());
        }
        self.relations.record(relation).map_err(|_| unavailable())?;
        self.frames.insert(key, frame);
        Ok(key)
    }

    /// Record the delivery prefix witnessed by the relation. Publication is
    /// an independent clock. Only the actual cursor/tick pairs confer access.
    /// The service supplies the generation of the replay, never the client.
    pub fn record_cursor(
        &mut self,
        relation: VisibilityRelation,
        world: Option<(WorldId, WorldGeneration)>,
        tick: Tick,
        deliveries: impl IntoIterator<Item = (AdmissionId, Tick, DeliveryCursor, Tick)>,
    ) -> Result<VisibilityRelationRef, ClaimRefusal> {
        let VisibilityBasis::Cursor(witnessed) = relation.basis else {
            return Err(unavailable());
        };
        if witnessed.principal != relation.principal
            || witnessed.generation != world.map(|(_, g)| g)
        {
            return Err(unavailable());
        }
        let mut rows = BTreeMap::new();
        let mut last = None;
        for (id, published, c, arrived) in deliveries {
            if !self.revisions.contains_key(&id)
                || c.principal != relation.principal
                || c.generation != witnessed.generation
                || c.revision > witnessed.revision
                || arrived > tick
                || published > arrived
                || last.is_some_and(|(rev, when)| c.revision <= rev || arrived < when)
            {
                return Err(unavailable());
            }
            let record = rows.entry(id.0).or_insert_with(|| datum(id.0, published));
            if record.published != published {
                return Err(unavailable());
            }
            record.deliveries.push((c, arrived));
            last = Some((c.revision, arrived));
        }

        // A new cursor may extend its stream or withdraw grants, but never
        // rewrite the delivery prefix witnessed by the previous cursor.
        if let Some(old) = relation.supersedes
            && let Some(prior) = self.frames.get(&VisibilityRelationRef::from_digest(old))
            && let VisibilityBasisView::Cursor {
                witnessed: previous,
                tick: before,
            } = &prior.basis
            && world == prior.world
        {
            if tick < *before || witnessed.revision < previous.revision {
                return Err(unavailable());
            }
            for (id, record) in &prior.deliveries {
                if !rows.get(id).is_some_and(|next| {
                    next.published == record.published
                        && next.deliveries.starts_with(&record.deliveries)
                }) {
                    return Err(unavailable());
                }
            }
            for (id, record) in &rows {
                let start = prior
                    .deliveries
                    .get(id)
                    .map_or(0, |row| row.deliveries.len());
                if record
                    .deliveries
                    .iter()
                    .skip(start)
                    .any(|(c, t)| c.revision <= previous.revision || *t < *before)
                {
                    return Err(unavailable());
                }
            }
        }
        self.record_frame(
            relation,
            Frame {
                basis: VisibilityBasisView::Cursor { witnessed, tick },
                deliveries: rows,
                world,
            },
        )
    }

    /// A dated relation is pinned to actual calendar arithmetic. Ambiguous
    /// local labels and repeated versions cannot create eligibility.
    pub fn record_dated(
        &mut self,
        relation: VisibilityRelation,
        rules: &PinnedZoneRules,
        calendar: &OperatingCalendar,
    ) -> Result<VisibilityRelationRef, ClaimRefusal> {
        let VisibilityBasis::Dated(dates) = &relation.basis else {
            return Err(unavailable());
        };
        let mut rows = BTreeMap::new();
        let mut visible = Vec::new();
        for (id, instant) in dates {
            if !self.revisions.contains_key(&AdmissionId(*id)) || rows.contains_key(id) {
                return Err(unavailable());
            }
            let utc = instant
                .resolve(rules, calendar)
                .map_err(|_| unavailable())?;
            let mut row = datum(*id, Tick::ZERO);
            row.dated.push((relation.principal, utc));
            rows.insert(*id, row);
            visible.push((*id, utc));
        }
        self.record_frame(
            relation,
            Frame {
                basis: VisibilityBasisView::Dated(visible),
                deliveries: rows,
                world: None,
            },
        )
    }

    /// Trusted archival intake. Scope and evidence are checked against the
    /// actual acquisition before registering the availability reference.
    pub fn record_availability(
        &mut self,
        admission: AdmissionId,
        witness: &AvailabilityWitness,
        rules: &PinnedZoneRules,
        calendar: &OperatingCalendar,
    ) -> Result<AvailabilityWitnessRef, ClaimRefusal> {
        let r = self.revisions.get(&admission).ok_or_else(unavailable)?;
        let m = r.snapshot.manifest();
        if witness.audience != Audience::Public
            || witness.snapshot != r.snapshot.id()
            || m.lane != LicenceLane::Open
        {
            return Err(unwitnessed());
        }
        let by = witness
            .available_by
            .resolve(rules, calendar)
            .map_err(|_| unwitnessed())?;
        let observed = match &witness.evidence {
            AvailabilityEvidence::OwnRetrieval { retrieved_at }
                if *retrieved_at == m.retrieved_at =>
            {
                *retrieved_at
            }
            AvailabilityEvidence::ArchiveCapture {
                origin,
                captured_at,
            } if !origin.trim().is_empty()
                && matches!(&m.retrieval, Retrieval::Archive { origin: a } if a == origin) =>
            {
                *captured_at
            }
            AvailabilityEvidence::PublisherRelease { stamp } => *stamp,
            _ => return Err(unwitnessed()),
        };
        if observed > by || observed > m.retrieved_at {
            return Err(unwitnessed());
        }
        let key = AvailabilityWitnessRef::from_digest(digest(&(
            "frr.src.availability.v1",
            admission.0,
            witness,
        ))?);
        let record = AvailabilityWitnessRecord {
            archive: r.stamp.committed_at(),
            released: Bounds::new(Bound::Closed(observed), Bound::Closed(by))
                .map_err(|_| unwitnessed())?,
            covered_inputs: m.raw.iter().map(|b| b.digest()).collect(),
        };
        self.witnesses.insert(key, record);
        Ok(key)
    }
}

struct BoundInputs {
    admission: AdmissionId,
    members: BTreeSet<ContentHash>,
    eligible: ReadSetRef,
}

/// First select on admission digests. Then project *that same admission's*
/// delivery onto the raw members of its verified snapshot. A hash shared by
/// two revisions does not transfer a delivery from one version to the other.
pub(super) struct Evidence<'a, P: Parser> {
    store: &'a Archive<P>,
    at: &'a AsOf,
    session: Session<'a>,
    inputs: Option<BoundInputs>,
}

impl<'a, P: Parser> Evidence<'a, P> {
    pub(super) fn new(store: &'a Archive<P>, at: &'a AsOf, session: Session<'a>) -> Self {
        Self {
            store,
            at,
            session,
            inputs: None,
        }
    }
    pub(super) fn bind(
        &mut self,
        admission: AdmissionId,
        members: BTreeSet<ContentHash>,
    ) -> Result<(), ClaimRefusal> {
        let r = self.store.revisions.get(&admission).ok_or_else(integrity)?;
        let raw = r
            .snapshot
            .manifest()
            .raw
            .iter()
            .map(|b| b.digest())
            .collect::<BTreeSet<_>>();
        if self.inputs.is_some() || raw.is_empty() || members != raw {
            return Err(integrity());
        }
        let eligible =
            ReadSetRef::from_digest(digest(&("frr.src.eligible.v1", admission.0, &members))?);
        self.inputs = Some(BoundInputs {
            admission,
            members,
            eligible,
        });
        Ok(())
    }
    fn frame(&self, visibility: VisibilityRelationRef) -> Option<&Frame> {
        let InformationCut::Actor {
            principal,
            visibility: frozen,
            ..
        } = *self.at.information()
        else {
            return None;
        };
        if self.session.actor != principal || visibility != frozen {
            return None;
        }
        self.store.frames.get(&visibility)
    }
    fn resolved(&self, id: EvidenceCutId) -> Option<ResolvedCut> {
        let r = self.store.revisions.get(&self.inputs.as_ref()?.admission)?;
        let (cut, actual) =
            frr_claim::resolve(self.at, r.snapshot.manifest().lane, self.store.roles, self).ok()?;
        (actual == id).then_some(cut)
    }
}

impl<P: Parser> EvidenceRead for Evidence<'_, P> {
    fn resolved_cut_eligible(&self, id: EvidenceCutId) -> Option<BTreeSet<ContentHash>> {
        self.read_set_members(self.resolved(id)?.eligible())
    }
    fn resolved_cut(
        &self,
        id: EvidenceCutId,
    ) -> Result<ResolvedCut, Box<frr_core::refusal::Refusal>> {
        self.resolved(id).ok_or_else(|| {
            frr_claim::claim::registered_refusal_by_name(
                ROW_INFORMATION_CUT_INELIGIBLE,
                "unknown Waybill evidence cut",
                "frr-ingest::query",
            )
        })
    }
    fn cut_anchor_time(&self, id: EvidenceCutId) -> Option<(AnchorRef, UtcMillis)> {
        let anchor = self.resolved(id)?.as_of().anchor();
        Some((anchor, self.anchor_time(anchor)?))
    }
    fn anchor_time(&self, anchor: AnchorRef) -> Option<UtcMillis> {
        self.store.times.get(&anchor).copied()
    }
    fn read_set_members(&self, id: ReadSetRef) -> Option<BTreeSet<ContentHash>> {
        let b = self.inputs.as_ref()?;
        (b.eligible == id).then(|| b.members.clone())
    }
    // Producer proofs and consumed inputs belong to access::source_leaf.
    // This view is only the eligible cut, with no derivation authority.
    fn producer_access_proof(&self, _: ReadSetRef) -> Option<ProducerAccessProof> {
        None
    }
    fn estimand_about(&self, _: EstimandRef) -> Option<About> {
        None
    }
    fn recomputed_source_digest(&self, source: SourceArtifactRef) -> Option<ContentHash> {
        let b = self.inputs.as_ref()?;
        let raw = b.members.get(&source.digest())?;
        let r = self.store.revisions.get(&b.admission)?;
        r.pin
            .read_blob(&BlobRef::from_content_hash(*raw))
            .map(|bytes| ContentHash::hash(&bytes))
    }
    fn support_operation_admitted(&self, _: &[SpatialSupport], _: &SpatialSupport) -> bool {
        false
    }
    fn ref_class_audit(&self, _: RefClassRef) -> Option<RefClassAudit> {
        None
    }

    fn resolve_cut_inputs(
        &self,
        at: &AsOf,
        lane: LicenceLane,
        roles: Option<RolePlanRef>,
    ) -> Option<CutInputManifest> {
        let b = self.inputs.as_ref()?;
        let r = self.store.revisions.get(&b.admission)?;
        if at != self.at || lane != r.snapshot.manifest().lane || roles != self.store.roles {
            return None;
        }
        Some(CutInputManifest {
            materialized_anchor: at.anchor(),
            eligible: b.eligible,
            dependencies: b
                .members
                .iter()
                .map(|&digest| CutDependency {
                    digest,
                    kind: DependencyKind::SourceBytes,
                    committed_at: r.committed,
                    committed_anchor: r.stamp.committed_at(),
                    release_bounds: None,
                })
                .collect(),
        })
    }
    fn availability_witness(&self, w: AvailabilityWitnessRef) -> Option<AvailabilityWitnessRecord> {
        self.store.witnesses.get(&w).cloned()
    }
    fn actor_visibility_basis(
        &self,
        principal: PrincipalRef,
        visibility: VisibilityRelationRef,
        _: Option<DeliveryCursor>,
    ) -> Option<VisibilityBasisView> {
        let frame = self.frame(visibility)?;
        if principal != self.session.actor {
            return None;
        }
        match &frame.basis {
            VisibilityBasisView::Cursor { witnessed, tick } => {
                let tick = match (self.at.simulation(), frame.world) {
                    (Some(sim), Some((world, _))) if world == sim.world => (*tick).min(sim.tick),
                    (None, None) => *tick,
                    _ => return None,
                };
                Some(VisibilityBasisView::Cursor {
                    witnessed: *witnessed,
                    tick,
                })
            }
            VisibilityBasisView::Dated(dates) => {
                if let Some(b) = &self.inputs {
                    let (_, at) = dates.iter().find(|(key, _)| *key == b.admission.0)?;
                    return Some(VisibilityBasisView::Dated(
                        b.members.iter().map(|&d| (d, *at)).collect(),
                    ));
                }
                Some(frame.basis.clone())
            }
        }
    }
    fn datum_visibility(
        &self,
        relation: VisibilityRelationRef,
        datum: ContentHash,
    ) -> Option<DatumVisibility> {
        let frame = self.frame(relation)?;
        let key = if let Some(b) = &self.inputs {
            b.members.get(&datum)?;
            b.admission.0
        } else {
            datum
        };
        let mut record = frame.deliveries.get(&key)?.clone();
        record.datum = datum;
        Some(record)
    }
    fn replay_generation(&self, world: WorldId) -> Option<WorldGeneration> {
        let InformationCut::Actor { visibility, .. } = *self.at.information() else {
            return None;
        };
        let (bound, generation) = self.frame(visibility)?.world?;
        (world == bound).then_some(generation)
    }
    fn actor_grant_withdrawn(&self, principal: PrincipalRef, _: EvidenceCutId) -> bool {
        principal != self.session.actor || self.store.permitted(self.session, self.at).is_err()
    }
}
