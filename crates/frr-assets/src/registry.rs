//! Check each complete transition before appending any row. Event time
//! selects material in service. Record time selects what had been learned.
use super::*;
use RegistryError as Error;
use frr_claim::{EvidenceRead, HalfOpenCivil, Membership, valid_at};
use frr_core::ids::AnchorRef;
use frr_net_schema::PointRef;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Debug)]
pub struct AssetRegistry {
    versions: Vec<AssetVersion>,
    mappings: Vec<SpanMapping>,
    // Index immutable rows, never a materialized latest-state cache. Prefix
    // queries stay local to one asset even on a whole-fleet opening register.
    by_asset: BTreeMap<AssetId, Vec<usize>>,
    by_track: BTreeMap<
        (
            TwinVersionRef,
            frr_net_schema::LinkVersionRef,
            frr_net_schema::TrackSlot,
        ),
        Vec<usize>,
    >,
    // Same append order as versions. A renewal can reset condition history,
    // but its geometry still read the predecessor and inherits its taint.
    obligations: Vec<Provenance>,
    quarantine: BTreeSet<ClaimRef>,
    by_mapping: BTreeMap<MappingVersionId, usize>,
    /// The physical owner of the original installation, before any subdivision.
    pub(crate) origins: BTreeMap<InstallationId, usize>,
    ended: BTreeMap<AssetId, (UtcMillis, RecordTime)>,
    claims: BTreeMap<ClaimRef, Evidence>,
    rights: BTreeMap<RightsClaimRef, DatedRights>,
}

pub struct AssetRegistryView<'r> {
    pub assets: &'r [AssetVersion],
    pub mappings: &'r [SpanMapping],
    pub as_of: RecordTime,
    pub(crate) registry: &'r AssetRegistry,
}

fn valid(window: ValidInterval) -> Result<()> {
    ValidWindow::new(window.start(), window.end()).map_err(|_| Error::InvalidInterval)?;
    if let (TimeBound::Exact(start), TimeBound::Exact(end)) = (window.start(), window.end())
        && start >= end
    {
        return Err(Error::InvalidInterval);
    }
    Ok(())
}

// Physical work replaces a suffix, never an unknown amount of time before
// or after a bounded observation. A projection correction is a separate API.
fn transition(old: &Asset, next: &Asset) -> Result<UtcMillis> {
    let TimeBound::Exact(at) = next.valid.start() else {
        return Err(Error::InvalidInterval);
    };
    let definite_start = match old.valid.start() {
        TimeBound::Exact(t) | TimeBound::NotAfter(t) | TimeBound::Between { not_after: t, .. } => t,
        _ => return Err(Error::UncertainValidity(old.id)),
    };
    let definite_end = match old.valid.end() {
        TimeBound::Exact(t)
        | TimeBound::NotBefore(t)
        | TimeBound::Between { not_before: t, .. } => t,
        _ => return Err(Error::UncertainValidity(old.id)),
    };
    if at < definite_start || at >= definite_end || old.valid.end() != next.valid.end() {
        return Err(Error::InvalidInterval);
    }
    if next.kind != old.kind || next.parent != old.parent {
        return Err(Error::InvalidLineage);
    }
    Ok(at)
}

impl AssetRegistry {
    /// Claims are bound once. A changed observation needs a fresh claim ID.
    pub fn observe(&mut self, mut e: Evidence) -> Result<()> {
        let mut quarantined = e.source.as_str().starts_with("SRC-OSM-");
        for id in [e.grade, e.condition].into_iter().flatten() {
            let prior = self.claims.get(&id).ok_or(Error::MissingEvidence(id))?;
            if prior.first_known > e.first_known {
                return Err(Error::InvalidInterval);
            }
            e.taint = e.taint.join(&prior.taint);
            quarantined |= self.quarantine.contains(&id);
        }
        if e.source.as_str().starts_with("SRC-OSM-") {
            e.taint = e
                .taint
                .join(&Taint::new(Default::default(), true, Default::default()));
        }
        if self.claims.contains_key(&e.claim) {
            return Err(Error::ConflictingEvidence(e.claim));
        }
        if quarantined {
            self.quarantine.insert(e.claim);
        }
        self.claims.insert(e.claim, e);
        Ok(())
    }

    pub fn record_rights(&mut self, r: DatedRights) -> Result<()> {
        valid(r.valid)?;
        if !self.claims.contains_key(&r.claim.0) {
            return Err(Error::MissingEvidence(r.claim.0));
        }
        if self.rights.contains_key(&r.claim) {
            return Err(Error::ConflictingEvidence(r.claim.0));
        }
        self.rights.insert(r.claim, r);
        Ok(())
    }

    fn current(&self, id: AssetId) -> Result<&AssetVersion> {
        self.by_asset
            .get(&id)
            .and_then(|indices| indices.last())
            .filter(|_| !self.ended.contains_key(&id))
            .map(|i| &self.versions[*i])
            .ok_or(Error::UnknownAsset(id))
    }

    fn previous(&self, id: AssetId) -> Result<(&AssetVersion, &SpanMapping)> {
        let row = self.current(id)?;
        let key = row.mapping.ok_or(Error::MappingMismatch)?;
        Ok((row, &self.mappings[self.by_mapping[&key]]))
    }

    fn check(&self, record: &Asset, mapping: Option<&SpanMapping>) -> Result<()> {
        valid(record.valid)?;
        if self
            .versions
            .last()
            .is_some_and(|v| v.recorded_at.ledger_position >= record.recorded_at.ledger_position)
        {
            return Err(Error::InvalidCut);
        }
        if let Some(parent) = record.parent
            && (parent == record.id || self.current(parent).is_err())
        {
            return Err(Error::InvalidParent);
        }
        if let Some(spec) = record.physical_spec
            && !self.claims.contains_key(&spec)
        {
            return Err(Error::MissingEvidence(spec));
        }
        if let Some(r) = record.responsibility
            && !self.rights.contains_key(&r)
        {
            return Err(Error::MissingEvidence(r.0));
        }
        if let Some(m) = mapping {
            if self.by_mapping.contains_key(&m.id) {
                return Err(Error::ReusedMapping(m.id));
            }
            if (m.asset, m.installation, m.valid, m.recorded_at)
                != (
                    record.id,
                    record.installed,
                    record.valid,
                    record.recorded_at,
                )
            {
                return Err(Error::MappingMismatch);
            }
            coverage::validate(&m.coverage)?;
            for id in &m.evidence {
                if !self.claims.contains_key(id) {
                    return Err(Error::MissingEvidence(*id));
                }
            }
        }
        Ok(())
    }

    fn append(
        &mut self,
        record: Asset,
        mapping: Option<SpanMapping>,
        revision: u32,
        predecessor: Option<AssetId>,
    ) -> AssetVersionRef {
        let row = AssetVersion {
            asset: record.id,
            revision,
            record,
            installation: record.installed,
            mapping: mapping.as_ref().map(|m| m.id),
            valid: record.valid,
            recorded_at: record.recorded_at,
        };
        let mut obligations = predecessor
            .and_then(|id| self.by_asset.get(&id)?.last())
            .map(|&i| self.obligations[i].clone())
            .unwrap_or_default();
        for key in record
            .physical_spec
            .into_iter()
            .chain(record.responsibility.map(|r| r.0))
            .chain(mapping.iter().flat_map(|m| m.evidence.iter().copied()))
        {
            obligations.taint = obligations.taint.join(&self.claims[&key].taint);
            obligations.lic9_quarantined |= self.quarantine.contains(&key);
        }
        self.obligations.push(obligations);
        if let Some(m) = mapping {
            let index = self.mappings.len();
            for side in &m.coverage {
                let axis = (m.network_version, side.span.link(), side.span.track());
                let rows = self.by_track.entry(axis).or_default();
                if rows.last() != Some(&index) {
                    rows.push(index);
                }
            }
            self.by_mapping.insert(m.id, index);
            self.mappings.push(m);
        }
        if let Some(id) = row.installation {
            self.origins.entry(id).or_insert(self.versions.len());
        }
        self.by_asset
            .entry(record.id)
            .or_default()
            .push(self.versions.len());
        self.versions.push(row);
        row.reference()
    }

    pub fn register(
        &mut self,
        record: Asset,
        mapping: Option<SpanMapping>,
    ) -> Result<AssetVersionRef> {
        if self.by_asset.contains_key(&record.id) {
            return Err(Error::ReusedAsset(record.id));
        }
        if let Some(id) = record.installed
            && self.origins.contains_key(&id)
        {
            return Err(Error::ReusedInstallation(id));
        }
        if mapping
            .as_ref()
            .is_some_and(|m| m.lineage != MappingLineage::Initial)
        {
            return Err(Error::InvalidLineage);
        }
        self.check(&record, mapping.as_ref())?;
        Ok(self.append(record, mapping, 1, None))
    }

    /// A correction can also supply a first mapping for an unmapped inventory row.
    pub fn correct(
        &mut self,
        record: Asset,
        mapping: Option<SpanMapping>,
    ) -> Result<AssetVersionRef> {
        let old = self.current(record.id)?;
        if (record.installed, record.kind, record.parent, record.valid)
            != (
                old.installation,
                old.record.kind,
                old.record.parent,
                old.valid,
            )
        {
            return Err(Error::InvalidLineage);
        }
        match (old.mapping, mapping.as_ref().map(|m| &m.lineage)) {
            (Some(id), Some(MappingLineage::Remapped { prior })) if *prior == id => {}
            (None, Some(MappingLineage::Initial) | None) => {}
            _ => return Err(Error::InvalidLineage),
        }
        let revision = old.revision.checked_add(1).ok_or(Error::RevisionOverflow)?;
        self.check(&record, mapping.as_ref())?;
        Ok(self.append(record, mapping, revision, Some(record.id)))
    }

    pub fn remap(&mut self, mapping: SpanMapping) -> Result<AssetVersionRef> {
        let mut record = self.previous(mapping.asset)?.0.record;
        record.recorded_at = mapping.recorded_at;
        self.correct(record, Some(mapping))
    }

    /// Partition one physical asset into distinct successors. They retain
    /// the same installation, so its original in-service date is preserved.
    pub fn split(
        &mut self,
        id: AssetId,
        pieces: Vec<(Asset, SpanMapping)>,
    ) -> Result<Vec<AssetVersionRef>> {
        let (row, prior) = self.previous(id)?;
        if pieces.len() < 2 {
            return Err(Error::InvalidLineage);
        }
        let at = transition(&row.record, &pieces[0].0)?;
        let cut = pieces[0].0.recorded_at;
        let mut ids = BTreeSet::new();
        let mut maps = BTreeSet::new();
        for (r, m) in &pieces {
            if self.by_asset.contains_key(&r.id) || !ids.insert(r.id) {
                return Err(Error::ReusedAsset(r.id));
            }
            if !maps.insert(m.id) {
                return Err(Error::ReusedMapping(m.id));
            }
            if transition(&row.record, r)? != at
                || r.recorded_at != cut
                || r.installed != row.installation
                || m.network_version != prior.network_version
                || !matches!(&m.lineage,MappingLineage::Split{parents} if parents.as_slice()==[prior.id])
            {
                return Err(Error::InvalidLineage);
            }
            self.check(r, Some(m))?;
        }
        exact_coverage(
            pieces.iter().flat_map(|(_, m)| m.coverage.iter().copied()),
            &prior.coverage,
        )?;
        self.ended.insert(id, (at, cut));
        Ok(pieces
            .into_iter()
            .map(|(r, m)| self.append(r, Some(m), 1, Some(id)))
            .collect())
    }

    /// Retire the covered installation on this piece only. Replacement of
    /// a separately identifiable item must use a fresh asset key.
    pub fn renew(&mut self, record: Asset, mapping: SpanMapping) -> Result<AssetVersionRef> {
        self.change_installation(record.id, record, mapping)
    }

    pub fn replace(
        &mut self,
        old: AssetId,
        record: Asset,
        mapping: SpanMapping,
    ) -> Result<AssetVersionRef> {
        if self.by_asset.contains_key(&record.id) {
            return Err(Error::ReusedAsset(record.id));
        }
        self.change_installation(old, record, mapping)
    }

    fn change_installation(
        &mut self,
        old: AssetId,
        record: Asset,
        mapping: SpanMapping,
    ) -> Result<AssetVersionRef> {
        let (row, prior) = self.previous(old)?;
        let retired = row.installation.ok_or(Error::MissingInstallation)?;
        let successor = record.installed.ok_or(Error::MissingInstallation)?;
        if self.origins.contains_key(&successor) {
            return Err(Error::ReusedInstallation(successor));
        }
        if !matches!(&mapping.lineage, MappingLineage::Renewal{retired:ids,..} if ids.as_slice()==[retired])
            || mapping.network_version != prior.network_version
        {
            return Err(Error::InvalidLineage);
        }
        let at = transition(&row.record, &record)?;
        self.check(&record, Some(&mapping))?;
        exact_coverage(mapping.coverage.iter().copied(), &prior.coverage)?;
        let revision = if record.id == old {
            row.revision.checked_add(1).ok_or(Error::RevisionOverflow)?
        } else {
            self.ended.insert(old, (at, record.recorded_at));
            1
        };
        Ok(self.append(record, Some(mapping), revision, Some(old)))
    }

    /// Require an exact committed cut. Rows from the same split are inseparable.
    pub fn view(&self, as_of: RecordTime) -> Result<AssetRegistryView<'_>> {
        let visible = |stamp: RecordTime| stamp.ledger_position <= as_of.ledger_position;
        let n = self.versions.partition_point(|v| visible(v.recorded_at));
        let m = self.mappings.partition_point(|v| visible(v.recorded_at));
        if self.versions[..n].last().map(|v| v.recorded_at) != Some(as_of) {
            return Err(Error::InvalidCut);
        }
        Ok(AssetRegistryView {
            assets: &self.versions[..n],
            mappings: &self.mappings[..m],
            as_of,
            registry: self,
        })
    }

    /// Latest recorded revision, independent of a civil event. For a past
    /// inspection or a scheduled renewal use the view's resolve_at instead.
    pub fn resolve(&self, id: AssetId, as_of: RecordTime) -> Result<Option<AssetVersionRef>> {
        let v = self.view(as_of)?;
        if v.retired_at(id).is_some() {
            return Ok(None);
        }
        Ok(v.revisions(id).next().map(AssetVersion::reference))
    }
}

impl<'a> AssetRegistryView<'a> {
    fn revisions(&self, id: AssetId) -> impl Iterator<Item = &'a AssetVersion> {
        let rows = self
            .registry
            .by_asset
            .get(&id)
            .map_or(&[][..], Vec::as_slice);
        let end = rows.partition_point(|i| *i < self.assets.len());
        rows[..end].iter().rev().map(|&i| &self.assets[i])
    }

    fn retired_at(&self, id: AssetId) -> Option<UtcMillis> {
        self.registry
            .ended
            .get(&id)
            .filter(|(_, cut)| cut.ledger_position <= self.as_of.ledger_position)
            .map(|(at, _)| *at)
    }

    fn active(
        &self,
        id: AssetId,
        valid: ValidWindow,
        at: UtcMillis,
        proof: &dyn EvidenceRead,
    ) -> Result<bool> {
        match valid_at(
            &[valid],
            at,
            AnchorRef::from_digest(self.as_of.anchor),
            proof,
        ) {
            Membership::Holds => Ok(true),
            Membership::Inactive => Ok(false),
            _ => Err(Error::UncertainValidity(id)),
        }
    }

    pub fn resolve_at(
        &self,
        id: AssetId,
        at: UtcMillis,
        proof: &dyn EvidenceRead,
    ) -> Result<Option<&'a AssetVersion>> {
        if self.retired_at(id).is_some_and(|end| at >= end) {
            return Ok(None);
        }
        for v in self.revisions(id) {
            if self.active(id, v.valid, at, proof)? {
                return Ok(Some(v));
            }
        }
        Ok(None)
    }

    /// A correction preserves validity and every physical transition
    /// replaces a suffix (see transition). At one fixed record cut, equal
    /// revisions on the first and last occupied millisecond therefore imply
    /// the same revision on the entire half-open traversal.
    pub fn resolve_over(
        &self,
        id: AssetId,
        leg: HalfOpenCivil,
        proof: &dyn EvidenceRead,
    ) -> Result<Option<&'a AssetVersion>> {
        let Some(first) = self.resolve_at(id, leg.start(), proof)? else {
            return Ok(None);
        };
        let last = leg
            .end()
            .get()
            .checked_sub(1)
            .ok_or(Error::InvalidInterval)?;
        match self.resolve_at(id, UtcMillis::new(last), proof)? {
            Some(v) if v.revision == first.revision => Ok(Some(first)),
            Some(_) => Err(Error::UncertainValidity(id)),
            None => Ok(None),
        }
    }

    pub fn mapping(&self, id: MappingVersionId) -> Option<&'a SpanMapping> {
        self.mappings.get(*self.registry.by_mapping.get(&id)?)
    }

    /// Return each mapping once even if a passage serves several roles.
    pub fn coverage(
        &self,
        network: TwinVersionRef,
        point: PointRef,
        at: UtcMillis,
        proof: &dyn EvidenceRead,
    ) -> Result<Vec<&'a SpanMapping>> {
        let mut hits = Vec::new();
        let axis = (network, point.link, point.track);
        for &i in self.registry.by_track.get(&axis).into_iter().flatten() {
            let Some(m) = self.mappings.get(i) else {
                break;
            };
            if m.covers(point)
                && self.resolve_at(m.asset, at, proof)?.and_then(|v| v.mapping) == Some(m.id)
            {
                hits.push(m);
            }
        }
        Ok(hits)
    }

    /// Follow the material through remaps and splits. A completed renewal
    /// starts a new history. Its predecessor remains in the old mapping.
    pub fn installation_history(&self, id: MappingVersionId) -> Result<Vec<&'a SpanMapping>> {
        let mut m = self.mapping(id).ok_or(Error::MappingMismatch)?;
        let mut history = vec![m];
        loop {
            let key = match &m.lineage {
                MappingLineage::Initial | MappingLineage::Renewal { .. } => break,
                MappingLineage::Remapped { prior } => *prior,
                MappingLineage::Split { parents } => parents[0],
            };
            m = self.mapping(key).ok_or(Error::InvalidLineage)?;
            history.push(m);
        }
        history.reverse();
        Ok(history)
    }

    pub fn parties(
        &self,
        id: AssetId,
        at: UtcMillis,
        proof: &dyn EvidenceRead,
    ) -> Result<Option<Parties>> {
        let Some(key) = self
            .resolve_at(id, at, proof)?
            .and_then(|r| r.record.responsibility)
        else {
            return Ok(None);
        };
        let rights = &self.registry.rights[&key];
        if !self.active(id, rights.valid, at, proof)? {
            return Ok(None);
        }
        #[cfg(feature = "mut-asset-owner-as-maintainer")]
        {
            eprintln!("MUTANT_ACTIVATED: mut-asset-owner-as-maintainer (owner copied)");
            return Ok(Some(Parties {
                maintainer: rights.parties.owner,
                ..rights.parties
            }));
        }
        #[cfg(not(feature = "mut-asset-owner-as-maintainer"))]
        Ok(Some(rights.parties))
    }

    pub fn specification(
        &self,
        id: AssetId,
        at: UtcMillis,
        proof: &dyn EvidenceRead,
    ) -> Result<Option<&'a Evidence>> {
        Ok(self
            .resolve_at(id, at, proof)?
            .and_then(|v| v.record.physical_spec)
            .and_then(|key| self.registry.claims.get(&key)))
    }

    /// Licence obligations are additive across the material's recorded inputs.
    pub fn provenance(
        &self,
        id: AssetId,
        at: UtcMillis,
        proof: &dyn EvidenceRead,
    ) -> Result<Option<Provenance>> {
        let Some(row) = self.resolve_at(id, at, proof)? else {
            return Ok(None);
        };
        let key = self.registry.by_asset[&id][row.revision as usize - 1];
        Ok(Some(self.registry.obligations[key].clone()))
    }
}
