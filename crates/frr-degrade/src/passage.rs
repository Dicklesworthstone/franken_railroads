//! A passage is counted once on a physical interval even where several
//! installed or served components share the track. Coordinates are millimetres.
use super::*;
use frr_assets::{AssetRegistryView, RegistryError};
use frr_claim::EvidenceRead;
use frr_net_schema::{Measure, PointRef};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct PassageId(pub u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct CrossingWitnessRef(pub ContentHash);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct DesignationId(pub u64);

/// TrackSlot alone is local to a link. Pin its geometry and network edition.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct TrackSlotRef {
    pub network: TwinVersionRef,
    pub link: LinkVersionRef,
    pub track: TrackSlot,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AxleGroup {
    pub count: u32,
    pub kg_per_axle: i128,
}

/// Ordered groups of equal loads. An average axle inferred from train
/// tonnage cannot stand in for this record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AxleBasis(pub Vec<AxleGroup>);

impl AxleBasis {
    pub fn totals(&self) -> Result<(u64, i128), ExposureError> {
        if self.0.is_empty() {
            return Err(ExposureError::Axles);
        }
        let (mut count, mut mass) = (0_u64, 0_i128);
        for group in &self.0 {
            if group.count == 0 || group.kg_per_axle <= 0 {
                return Err(ExposureError::Axles);
            }
            count = count
                .checked_add(u64::from(group.count))
                .ok_or(ExposureError::Overflow)?;
            let kg = group
                .kg_per_axle
                .checked_mul(i128::from(group.count))
                .ok_or(ExposureError::Overflow)?;
            mass = mass.checked_add(kg).ok_or(ExposureError::Overflow)?;
        }
        Ok((count, mass))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PassageDelta {
    pub passage: PassageId,
    pub witness: CrossingWitnessRef,
    pub slot: TrackSlotRef,
    pub coverage: SpanCoverage,
    pub crossing_mass_kg: i128,
    pub axle_basis: AxleBasis,
    /// One in-force mapping witnessing the full crossing. Other components
    /// are resolved from the pinned registry instead of supplied projections.
    pub mapping: MappingVersionId,
    pub at: EventKey,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PeriodSummary {
    pub slot: TrackSlotRef,
    /// Half-open in total event order, including within a tick.
    pub from: EventKey,
    pub to: EventKey,
    pub gross_kg_mm: i128,
    /// Axles per distinct passage on this slot, independent of spatial cuts.
    pub axles: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Designation {
    pub id: DesignationId,
    pub slot: TrackSlotRef,
    pub coverage: SpanCoverage,
    pub from: EventKey,
    pub to: EventKey,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Projection {
    pub passage: PassageId,
    pub witness: CrossingWitnessRef,
    pub at: EventKey,
    pub slot: TrackSlotRef,
    pub designation: DesignationId,
    pub asset: AssetId,
    pub installation: InstallationId,
    pub mapping: MappingVersionId,
    pub role: SpanRole,
    pub interval: Interval,
    pub passed_kg: i128,
    pub gross_kg_mm: i128,
    pub axles: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExposureError {
    Registry(RegistryError),
    TimeOrder,
    Axis,
    Axles,
    Overflow,
    DuplicatePassage(PassageId),
    DuplicateProjection(PassageId, InstallationId),
    InactiveMapping(MappingVersionId),
    Unmapped(AssetId),
    DesignationGap,
    DesignationOverlap,
    InvalidReset,
    Summary { gross_kg_mm: i128, axles: u64 },
}

impl From<RegistryError> for ExposureError {
    fn from(e: RegistryError) -> Self {
        Self::Registry(e)
    }
}

/// The checked physical piece. A wrapped span yields two intervals at the seam.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Interval {
    pub start_mm: u64,
    pub end_mm: u64,
    pub period_mm: Option<u64>,
}

impl Interval {
    pub(crate) fn contains(self, point: u64) -> bool {
        self.start_mm <= point && point < self.end_mm
    }

    fn kg_mm(self, mass: i128) -> Result<i128, ExposureError> {
        mass.checked_mul(i128::from(self.end_mm - self.start_mm))
            .ok_or(ExposureError::Overflow)
    }

    pub(crate) fn intersect(self, other: Self) -> Result<bool, ExposureError> {
        if self.period_mm != other.period_mm {
            return Err(ExposureError::Axis);
        }
        Ok(self.start_mm < other.end_mm && other.start_mm < self.end_mm)
    }

    pub(crate) fn point(self, slot: TrackSlotRef) -> Result<PointRef, ExposureError> {
        let s = Mm::new(self.start_mm);
        let measure = match self.period_mm {
            Some(p) => Measure::Circular {
                s,
                period: Mm::new(p),
            },
            None => Measure::Linear { s },
        };
        PointRef::new(slot.link, measure, slot.track, None).map_err(|_| ExposureError::Axis)
    }
}

impl TrackSlotRef {
    fn matches(self, span: SpanCoverage) -> bool {
        self.link == span.link() && self.track == span.track()
    }

    pub(crate) fn pieces(self, span: SpanCoverage) -> Result<Vec<Interval>, ExposureError> {
        if !self.matches(span) {
            return Err(ExposureError::Axis);
        }
        let period_mm = span.start().period().map(Mm::get);
        let a = span.start().offset().get();
        let b = span.end().offset().get();
        let piece = |start_mm, end_mm| Interval {
            start_mm,
            end_mm,
            period_mm,
        };
        if a < b {
            return Ok(vec![piece(a, b)]);
        }
        let mut runs = vec![piece(a, period_mm.ok_or(ExposureError::Axis)?)];
        if b > 0 {
            runs.push(piece(0, b));
        }
        Ok(runs)
    }
}

/// The event clock is relative to the supplied epoch. The asset view
/// separately pins what was recorded, including corrections and renewals.
pub struct ExposureContext<'a> {
    pub assets: &'a AssetRegistryView<'a>,
    pub evidence: &'a dyn EvidenceRead,
    pub epoch: UtcMillis,
    pub designations: &'a [Designation],
}

impl ExposureContext<'_> {
    pub(crate) fn at(&self, key: EventKey) -> Result<UtcMillis, ExposureError> {
        self.epoch
            .get()
            .checked_add(key.t.get())
            .map(UtcMillis::new)
            .ok_or(ExposureError::Overflow)
    }

    /// Find candidate cuts once per period, even when the view contains
    /// mappings for the whole fleet. Actual membership is evaluated at
    /// each crossing using the registry's track index.
    fn mapping_limits(
        &self,
        slot: TrackSlotRef,
        period: Option<Mm>,
    ) -> Result<BTreeSet<u64>, ExposureError> {
        let mut limits = BTreeSet::new();
        for m in self
            .assets
            .mappings
            .iter()
            .filter(|m| m.network_version == slot.network)
        {
            for part in m.coverage.iter().filter(|p| slot.matches(p.span)) {
                if part.span.start().period() != period {
                    return Err(ExposureError::Axis);
                }
                limits.extend([
                    part.span.start().offset().get(),
                    part.span.end().offset().get(),
                ]);
            }
        }
        Ok(limits)
    }

    fn project(
        &self,
        d: &PassageDelta,
        axles: u64,
        cuts: &BTreeSet<u64>,
    ) -> Result<Vec<Projection>, ExposureError> {
        let at = self.at(d.at)?;
        let mut limits = cuts.clone();
        let mut designations = Vec::new();
        for row in self.designations.iter().filter(|row| row.slot == d.slot) {
            if row.from >= row.to {
                return Err(ExposureError::TimeOrder);
            }
            if !(row.from <= d.at && d.at < row.to) {
                continue;
            }
            for interval in d.slot.pieces(row.coverage)? {
                if interval.period_mm != d.coverage.start().period().map(Mm::get) {
                    return Err(ExposureError::Axis);
                }
                limits.extend([interval.start_mm, interval.end_mm]);
                designations.push((row.id, interval));
            }
        }
        let mut result = Vec::new();
        for run in d.slot.pieces(d.coverage)? {
            let mut start = run.start_mm;
            for end in limits.range(start..run.end_mm).copied().chain([run.end_mm]) {
                if start == end {
                    continue;
                }
                let interval = Interval {
                    start_mm: start,
                    end_mm: end,
                    ..run
                };
                let mut chosen = designations
                    .iter()
                    .filter(|(_, range)| range.contains(start));
                let designation = chosen.next().ok_or(ExposureError::DesignationGap)?.0;
                if chosen.next().is_some() {
                    return Err(ExposureError::DesignationOverlap);
                }
                let hit = self.assets.coverage(
                    d.slot.network,
                    interval.point(d.slot)?,
                    at,
                    self.evidence,
                )?;
                if !hit.iter().any(|m| m.id == d.mapping) {
                    return Err(ExposureError::InactiveMapping(d.mapping));
                }
                let mut installed = BTreeSet::new();
                for m in hit {
                    let installation = m.installation.ok_or(ExposureError::Unmapped(m.asset))?;
                    if !installed.insert(installation) {
                        return Err(ExposureError::DuplicateProjection(d.passage, installation));
                    }
                    let mut role = None;
                    for p in m.coverage.iter().filter(|p| d.slot.matches(p.span)) {
                        if d.slot.pieces(p.span)?.iter().any(|a| a.contains(start))
                            && role.replace(p.role).is_some()
                        {
                            return Err(ExposureError::DuplicateProjection(
                                d.passage,
                                installation,
                            ));
                        }
                    }
                    result.push(Projection {
                        passage: d.passage,
                        witness: d.witness,
                        slot: d.slot,
                        at: d.at,
                        designation,
                        asset: m.asset,
                        installation,
                        mapping: m.id,
                        role: role.ok_or(ExposureError::InactiveMapping(m.id))?,
                        interval,
                        passed_kg: d.crossing_mass_kg,
                        gross_kg_mm: interval.kg_mm(d.crossing_mass_kg)?,
                        axles,
                    });
                }
                start = end;
            }
        }
        Ok(result)
    }
}

/// The common ledger is authoritative for track usage. Projection totals
/// are per installation and must never be added back into track usage.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExposureLedger {
    common: Vec<PassageDelta>,
    periods: Vec<PeriodSummary>,
    pub(crate) components: Vec<Projection>,
    pub(crate) resets: Vec<ClockReset>,
    epoch: Option<UtcMillis>,
    // Publishing a new network edition alone cannot mint another physical
    // passage or break period continuity on an unchanged geometry.
    through: BTreeMap<(LinkVersionRef, TrackSlot), EventKey>,
    fragments: BTreeMap<(PassageId, LinkVersionRef, TrackSlot), Vec<usize>>,
    work_events: BTreeMap<CompletedWorkId, EventKey>,
    served: BTreeMap<(PassageId, InstallationId), TrackSlotRef>,
}

impl ExposureLedger {
    pub fn common(&self) -> &[PassageDelta] {
        &self.common
    }
    pub fn periods(&self) -> &[PeriodSummary] {
        &self.periods
    }
    pub fn projections(&self) -> &[Projection] {
        &self.components
    }
    pub fn resets(&self) -> &[ClockReset] {
        &self.resets
    }

    /// Stage only this period. A bad aggregate, missing designation, clock
    /// or second projection leaves both ledgers at their original cuts.
    pub fn post(
        &mut self,
        ctx: &ExposureContext<'_>,
        summary: PeriodSummary,
        deltas: &[PassageDelta],
        work: &[ClockReset],
    ) -> Result<(), ExposureError> {
        let PeriodSummary { slot, from, to, .. } = summary;
        let axis = (slot.link, slot.track);
        if from >= to
            || self.epoch.is_some_and(|e| e != ctx.epoch)
            || self.through.get(&axis).is_some_and(|last| *last != from)
        {
            return Err(ExposureError::TimeOrder);
        }
        let period = deltas.first().and_then(|d| d.coverage.start().period());
        let cuts = if deltas.is_empty() {
            BTreeSet::new()
        } else {
            ctx.mapping_limits(slot, period)?
        };
        let mut previous: Option<&PassageDelta> = None;
        let mut total = 0_i128;
        let mut axles = 0_u64;
        let mut components = Vec::new();
        let mut served = BTreeMap::new();
        let mut groups: BTreeMap<PassageId, Vec<&PassageDelta>> = BTreeMap::new();
        for d in deltas {
            if d.slot != slot || d.coverage.start().period() != period {
                return Err(ExposureError::Axis);
            }
            if d.at < from
                || d.at >= to
                || previous.is_some_and(|last| {
                    last.at > d.at || (last.at == d.at && last.passage != d.passage)
                })
            {
                return Err(ExposureError::TimeOrder);
            }
            previous = Some(d);
            let (count, kg) = d.axle_basis.totals()?;
            if d.crossing_mass_kg != kg {
                return Err(ExposureError::Axles);
            }
            let parts = groups.entry(d.passage).or_default();
            let prior = self
                .fragments
                .get(&(d.passage, slot.link, slot.track))
                .into_iter()
                .flatten()
                .map(|&i| &self.common[i]);
            for earlier in prior.chain(parts.iter().copied()) {
                if earlier.axle_basis != d.axle_basis {
                    return Err(ExposureError::Axles);
                }
                for a in slot.pieces(earlier.coverage)? {
                    for b in slot.pieces(d.coverage)? {
                        if a.intersect(b)? {
                            return Err(ExposureError::DuplicatePassage(d.passage));
                        }
                    }
                }
            }
            if parts.is_empty() {
                axles = axles.checked_add(count).ok_or(ExposureError::Overflow)?;
            }
            parts.push(d);
            let distance = i128::from(d.coverage.length().get());
            let kg_mm = kg.checked_mul(distance).ok_or(ExposureError::Overflow)?;
            total = total.checked_add(kg_mm).ok_or(ExposureError::Overflow)?;
            for p in ctx.project(d, count, &cuts)? {
                let asset = ctx
                    .assets
                    .resolve_at(p.asset, ctx.at(p.at)?, ctx.evidence)?
                    .ok_or(ExposureError::InactiveMapping(p.mapping))?;
                if p.role == SpanRole::ServedByAsset
                    || matches!(asset.record.kind, AssetKind::Turnout | AssetKind::Frog)
                {
                    let key = (p.passage, p.installation);
                    if self
                        .served
                        .get(&key)
                        .is_some_and(|s| (s.link, s.track) != axis)
                    {
                        return Err(ExposureError::DuplicateProjection(
                            p.passage,
                            p.installation,
                        ));
                    }
                    served.insert(key, slot);
                }
                components.push(p);
            }
        }
        if total != summary.gross_kg_mm || axles != summary.axles {
            return Err(ExposureError::Summary {
                gross_kg_mm: total,
                axles,
            });
        }
        let mut work_events = BTreeMap::new();
        for (i, reset) in work.iter().enumerate() {
            if reset.at < from
                || reset.at >= to
                || reset.slot != slot
                || (i > 0 && work[i - 1].at > reset.at)
                || deltas.binary_search_by_key(&reset.at, |d| d.at).is_ok()
            {
                return Err(ExposureError::TimeOrder);
            }
            if self
                .work_events
                .get(&reset.work)
                .is_some_and(|at| *at != reset.at)
                || work_events
                    .insert(reset.work, reset.at)
                    .is_some_and(|at| at != reset.at)
            {
                return Err(ExposureError::InvalidReset);
            }
            // One search can cover two rails or disjoint sections. A
            // duplicate reset of the same clock is still a conflict.
            for prior in work[..i].iter().rev().take_while(|p| p.at == reset.at) {
                if prior.work != reset.work {
                    return Err(ExposureError::TimeOrder);
                }
                if prior.installation == reset.installation && prior.kind == reset.kind {
                    for a in slot.pieces(prior.coverage)? {
                        for b in slot.pieces(reset.coverage)? {
                            if a.intersect(b)? {
                                return Err(ExposureError::InvalidReset);
                            }
                        }
                    }
                }
            }
            reset.check(ctx)?;
        }
        for d in deltas {
            self.fragments
                .entry((d.passage, slot.link, slot.track))
                .or_default()
                .push(self.common.len());
            self.common.push(d.clone());
        }
        self.epoch = Some(ctx.epoch);
        self.through.insert(axis, to);
        self.work_events.extend(work_events);
        self.periods.push(summary);
        self.components.extend(components);
        self.served.extend(served);
        self.resets.extend_from_slice(work);
        Ok(())
    }

    /// Includes retained predecessor material after retirement and follows
    /// the same installation through split mappings and geometry changes.
    pub fn usage_kg_mm(&self, installation: InstallationId) -> Result<i128, ExposureError> {
        self.components
            .iter()
            .filter(|p| p.installation == installation)
            .try_fold(0_i128, |sum, p| {
                sum.checked_add(p.gross_kg_mm)
                    .ok_or(ExposureError::Overflow)
            })
    }
}
