use super::*;
use crate::{AssetKind, AssetRegistryView, RecordTime, SpanRef, SpanRole, TwinVersionRef};
use RatingGap::{OpenFinding, OutsideSupport, RatingMissing};
use frr_claim::{EvidenceRead, HalfOpenCivil};
use frr_core::{
    key::EventKey,
    time::{ScenarioEpoch, TickInterval},
};
use frr_net_schema::Measure;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatingScope {
    Authoritative,
    Scenario(CardId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatingError {
    OutOfOrder,
    InvalidWindow,
    InvalidInterval,
    WrongStructure,
    InvalidRevision,
}

/// A possibly adverse finding concerns the physical structure across slots.
/// The committed key orders a finding and a replacement in the same tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReRatingObligation {
    pub structure: AssetId,
    pub at: EventKey,
    pub finding: EvidenceRef,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatedRating {
    pub rating: StructureRating,
    pub opened: EventKey,
    pub closed_by: Option<EventKey>,
}

/// One immutable selection, pinned to the asset view and the whole crossing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedRating {
    dated: DatedRating,
    carried: SpanRef,
    occupied: TickInterval,
    recorded: RecordTime,
    network: TwinVersionRef,
    asset_revision: u32,
}

impl ResolvedRating {
    pub fn dated(&self) -> &DatedRating {
        &self.dated
    }
    pub fn carried(&self) -> SpanRef {
        self.carried
    }
    pub fn occupied(&self) -> TickInterval {
        self.occupied
    }
    pub fn recorded(&self) -> RecordTime {
        self.recorded
    }
    pub fn network(&self) -> TwinVersionRef {
        self.network
    }
    pub fn asset_revision(&self) -> u32 {
        self.asset_revision
    }
}

impl StructureRating {
    /// Reconstruct the carried interval on the profile's versioned track slot.
    fn carried(&self) -> Option<SpanRef> {
        let StructureIntervalRef { span, s0, s1 } = self.interval;
        let part = match (s0, s1) {
            (Measure::Linear { s: a }, Measure::Linear { s: b }) => {
                SpanRef::linear(span.link(), a, b, span.track())
            }
            (Measure::Circular { s: a, period: p }, Measure::Circular { s: b, period: q })
                if p == q =>
            {
                SpanRef::circular(span.link(), a, b, p, span.track())
            }
            _ => return None,
        }
        .ok()?;
        contains(span, part).then_some(part)
    }

    pub fn require_scope(&self, scope: RatingScope) -> Result<(), RatingGap> {
        match (self.status, scope) {
            (RatingStatus::Missing, _) => Err(RatingMissing),
            (RatingStatus::Authoritative { .. }, RatingScope::Authoritative)
                if matches!(self.form, RatingForm::EquipmentTable(_)) =>
            {
                Ok(())
            }
            (RatingStatus::ScenarioEnvelope { card }, RatingScope::Scenario(want))
                if card == want =>
            {
                Ok(())
            }
            _ => Err(OutsideSupport),
        }
    }
}

fn contains(outer: SpanRef, inner: SpanRef) -> bool {
    let period = outer.start().period();
    if outer.link() != inner.link()
        || outer.track() != inner.track()
        || period != inner.start().period()
    {
        return false;
    }
    let a = outer.start().offset().get();
    let b = inner.start().offset().get();
    let len = outer.length().get();
    if period.is_some_and(|p| p.get() == len) {
        return true;
    }
    let offset = if b >= a {
        b - a
    } else if let Some(p) = period {
        p.get() - (a - b)
    } else {
        return false;
    };
    offset <= len && inner.length().get() <= len - offset
}

#[derive(Debug, Default)]
pub struct RatingBook {
    revisions: BTreeMap<StructureRatingId, Vec<(EventKey, StructureRating)>>,
    findings: BTreeMap<AssetId, Vec<ReRatingObligation>>,
    last: BTreeMap<AssetId, EventKey>,
}

impl RatingBook {
    fn check_order(&self, id: AssetId, at: EventKey) -> Result<(), RatingError> {
        if self.last.get(&id).is_some_and(|prev| *prev >= at) {
            return Err(RatingError::OutOfOrder);
        }
        Ok(())
    }

    /// An interim restriction is itself a new, explicitly rated revision.
    /// Historical records retain exactly their originally declared validity.
    pub fn append(&mut self, at: EventKey, rating: StructureRating) -> Result<(), RatingError> {
        self.check_order(rating.structure, at)?;
        if rating.valid.0 != at.t || rating.valid.1.is_some_and(|end| end <= at.t) {
            return Err(RatingError::InvalidWindow);
        }
        if rating.carried().is_none() {
            return Err(RatingError::InvalidInterval);
        }
        if let Some((_, prior)) = self.revisions.get(&rating.id).and_then(|v| v.last()) {
            if prior.structure != rating.structure {
                return Err(RatingError::WrongStructure);
            }
            if prior.revision.checked_add(1) != Some(rating.revision) {
                return Err(RatingError::InvalidRevision);
            }
        }
        self.last.insert(rating.structure, at);
        self.revisions
            .entry(rating.id)
            .or_default()
            .push((at, rating));
        Ok(())
    }

    pub fn possibly_adverse(&mut self, finding: ReRatingObligation) -> Result<(), RatingError> {
        self.check_order(finding.structure, finding.at)?;
        self.last.insert(finding.structure, finding.at);
        if cfg!(feature = "mut-asset-condition-as-rating") {
            eprintln!(
                "MUTANT_ACTIVATED: mut-asset-condition-as-rating {:?}",
                finding.structure
            );
            for history in self.revisions.values_mut() {
                if let Some((_, rating)) = history.last_mut()
                    && rating.structure == finding.structure
                    && let RatingForm::EquipmentTable(rows) = &mut rating.form
                {
                    for row in rows {
                        row.normal_gross_kg /= 2;
                    }
                }
            }
        } else {
            self.findings
                .entry(finding.structure)
                .or_default()
                .push(finding);
        }
        Ok(())
    }

    /// Findings committed through the cut, including those addressed by
    /// later revisions. Checking each slot against its own opening key
    /// prevents a re-rating on one track from clearing another track.
    pub fn findings_at(&self, id: AssetId, as_of: EventKey) -> &[ReRatingObligation] {
        let all = self.findings.get(&id).map_or(&[][..], Vec::as_slice);
        &all[..all.partition_point(|f| f.at <= as_of)]
    }

    /// Read the original row plus any superseding event visible at this cut.
    pub fn revision(
        &self,
        id: StructureRatingId,
        revision: u32,
        as_of: EventKey,
    ) -> Option<DatedRating> {
        let all = self.revisions.get(&id)?;
        let i = all
            .binary_search_by_key(&revision, |(_, r)| r.revision)
            .ok()?;
        let (opened, original) = &all[i];
        if *opened > as_of {
            return None;
        }
        let findings = self.findings_at(original.structure, as_of);
        let adverse = findings
            .get(findings.partition_point(|f| f.at <= *opened))
            .map(|f| f.at);
        let next = all.get(i + 1).map(|(at, _)| *at).filter(|at| *at <= as_of);
        let closed_by = next
            .into_iter()
            .chain(adverse)
            .min()
            .filter(|at| original.valid.1.is_none_or(|end| at.t < end));
        let mut rating = original.clone();
        if let Some(at) = closed_by {
            rating.valid.1 = Some(at.t);
        }
        Some(DatedRating {
            rating,
            opened: *opened,
            closed_by,
        })
    }

    /// Select at event time using only the specified knowledge prefix. A
    /// replacement effective partway through a crossing requires a new check.
    pub fn select(
        &self,
        id: StructureRatingId,
        as_of: EventKey,
        occupied: TickInterval,
        scope: RatingScope,
    ) -> Result<DatedRating, RatingGap> {
        occupied.validate().map_err(|_| OutsideSupport)?;
        let rows = self.revisions.get(&id).ok_or(RatingMissing)?;
        let n = rows.partition_point(|(at, _)| *at <= as_of && at.t <= occupied.start);
        let (opened, original) = &rows[n.checked_sub(1).ok_or(RatingMissing)?];
        let findings = self.findings_at(original.structure, as_of);
        if let Some(f) = findings.get(findings.partition_point(|f| f.at <= *opened))
            && f.at.t < occupied.end
        {
            return Err(OpenFinding);
        }
        let selected = self
            .revision(id, original.revision, as_of)
            .ok_or(RatingMissing)?;
        selected.rating.require_scope(scope)?;
        if selected
            .rating
            .valid
            .1
            .is_some_and(|end| occupied.end > end)
        {
            return Err(OutsideSupport);
        }
        Ok(selected)
    }

    /// Join the rating to the dated asset and its effective track mapping.
    /// Never look up by a label or by an unversioned physical location.
    pub fn resolve(
        &self,
        id: StructureRatingId,
        query: Crossing,
        assets: &AssetRegistryView<'_>,
        proof: &dyn EvidenceRead,
    ) -> Result<ResolvedRating, RatingGap> {
        let Crossing {
            as_of,
            occupied,
            scope,
            epoch,
        } = query;
        let dated = self.select(id, as_of, occupied, scope)?;
        let rating = &dated.rating;
        let leg = HalfOpenCivil::new(
            epoch.at(occupied.start).map_err(|_| OutsideSupport)?,
            epoch.at(occupied.end).map_err(|_| OutsideSupport)?,
        )
        .map_err(|_| OutsideSupport)?;
        let version = assets
            .resolve_over(rating.structure, leg, proof)
            .map_err(|_| OutsideSupport)?
            .ok_or(RatingMissing)?;
        if !matches!(version.record.kind, AssetKind::Bridge | AssetKind::Culvert)
            || version.mapping != Some(rating.mapping)
        {
            return Err(OutsideSupport);
        }
        let carried = rating.carried().ok_or(OutsideSupport)?;
        let mapping = assets.mapping(rating.mapping).ok_or(RatingMissing)?;
        if mapping.asset != rating.structure
            || !mapping.coverage.iter().any(|part| {
                matches!(
                    part.role,
                    SpanRole::SupportedByAsset | SpanRole::InstalledOn
                ) && contains(part.span, carried)
            })
        {
            return Err(OutsideSupport);
        }
        Ok(ResolvedRating {
            dated,
            carried,
            occupied,
            recorded: assets.as_of,
            network: mapping.network_version,
            asset_revision: version.revision,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub as_of: EventKey,
    pub occupied: TickInterval,
    pub scope: RatingScope,
    pub epoch: ScenarioEpoch,
}
