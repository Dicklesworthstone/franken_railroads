//! Integration with the committed authority ledger. Fact changes are
//! committed even when they expose a shortfall. A movement proposal never
//! supplies an inventory of the other holders.
use super::*;
use frr_core::key::ConsistRevision;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackReport {
    Visibility(VisibilityBasis),
    Position(OccupiedInterval),
    Approach(TrainKey, StopPlan),
    Fouling(Vec<FoulingLimit>),
    Support(AbstractionSupport),
    Coupling(CouplingAuthorization),
    WithdrawContact(TrainKey),
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Protection {
    pub(super) separation: SeparationMonitor,
    securement: SecurementMonitor,
    facts: BTreeMap<EntityKey, RuleView>,
    stops: Vec<Recheck>,
    invalidations: Vec<Invalidation>,
}

impl Recheck {
    pub fn reason(self) -> PrivateReason {
        PrivateReason::Separation(self.unit, self.cause)
    }
}

impl AuthorityWorld {
    pub fn separation(&self) -> &SeparationMonitor {
        &self.protection.separation
    }
    pub fn securement(&self) -> &SecurementMonitor {
        &self.protection.securement
    }
    pub fn stops(&self) -> &[Recheck] {
        &self.protection.stops
    }
    pub fn invalidations(&self) -> &[Invalidation] {
        &self.protection.invalidations
    }
    pub fn rule_view(&self, cut: EntityKey) -> Option<&RuleView> {
        self.protection.facts.get(&cut)
    }

    pub(super) fn recheck(&mut self, u: UnitId, at: EventKey) {
        let Some(track) = self.conditions.shared.get_mut(&u) else {
            return;
        };
        let unit = &self.rules.track(u).expect("admitted site").unit;
        let stops = self.protection.separation.on_event(unit, track, at);
        for stop in &stops {
            track.halted.insert(stop.mover);
            self.trains
                .get_mut(&stop.mover)
                .expect("admitted train")
                .stopped = true;
        }
        self.protection.stops.extend(stops);
    }

    pub(super) fn release_protection(&mut self, train: TrainKey, u: UnitId, at: EventKey) {
        self.protection.separation.clear(u, train);
        self.conditions.timing.remove(&(train, u));
        if let Some(track) = self.conditions.shared.get_mut(&u) {
            track.positions.remove(&train.key());
            track.contact.remove(&train);
            track.halted.remove(&train);
            track.plans.remove(&train);
            self.recheck(u, at);
        }
    }

    /// Bind only before grant. Replacing a row during an active hold
    /// would silently change the origin or deadline of a live clock.
    pub fn bind_occupancy(
        &mut self,
        at: EventKey,
        train: TrainKey,
        u: UnitId,
        row: TimingRow,
    ) -> Result<(), PrivateReason> {
        self.forward(at)?;
        let pos = self
            .trains
            .get(&train)
            .ok_or(PrivateReason::UnknownTrain(train))?;
        let track = self.rules.track(u).ok_or(AuthorityError::UnknownUnit(u))?;
        if pos.grant.is_some() {
            return Err(PrivateReason::Busy(train));
        }
        if row.identity().0.seg != track.unit.timing_segment
            || !pos.movement.path[pos.next..].iter().any(|s| s.unit == u)
        {
            return Err(TimingShortfall::UnsupportedRow.into());
        }
        row.grant(at)?;
        self.conditions.timing.insert((train, u), row);
        self.through = Some(at);
        Ok(())
    }

    /// Apply one observed fact and immediately check every live claimant.
    /// New adverse facts persist. RC-732 is reported on each returned stop.
    pub fn report_track(
        &mut self,
        at: EventKey,
        u: UnitId,
        report: TrackReport,
    ) -> Result<Vec<Recheck>, PrivateReason> {
        use SeparationShortfall::*;
        self.forward(at)?;
        let unit = &self
            .rules
            .track(u)
            .ok_or(AuthorityError::UnknownUnit(u))?
            .unit;
        let fail = |s| PrivateReason::Separation(u, s);
        let mut changed = None;
        match &report {
            TrackReport::Position(p) => {
                if !p.valid(unit, at)
                    || !matches!(p.holder.kind().code(), 2 | 5)
                    || (p.holder.kind().code() == 2
                        && !self.trains.keys().any(|t| t.key() == p.holder))
                    || self
                        .conditions
                        .shared(u)
                        .and_then(|s| s.position(p.holder))
                        .is_some_and(|old| old.as_of >= p.as_of)
                {
                    return Err(fail(BadInterval(p.holder)));
                }
                changed = Some(*p);
            }
            TrackReport::Visibility(VisibilityBasis::RangeOfVision { source, .. })
                if *source > at =>
            {
                return Err(PrivateReason::StaleEvent);
            }
            TrackReport::Approach(t, plan) => {
                if !self.trains.contains_key(t) {
                    return Err(PrivateReason::UnknownTrain(*t));
                }
                if plan.row.identity().0.seg != unit.timing_segment {
                    return Err(fail(UnsupportedStop));
                }
                plan.envelope().map_err(fail)?;
            }
            TrackReport::Coupling(c)
                if !self.trains.contains_key(&c.mover) || c.target.kind().code() != 5 =>
            {
                return Err(fail(NoContactRight));
            }
            TrackReport::Fouling(limits)
                if limits
                    .iter()
                    .any(|l| l.unit != u || l.at_mm > unit.length_mm) =>
            {
                return Err(fail(Fouling));
            }
            TrackReport::Support(row)
                if row.segment != unit.timing_segment
                    || row.max_mm_s == 0
                    || row.support == frr_core::Blake3::from_bytes([0; 32])
                    || row.card == frr_core::Blake3::from_bytes([0; 32]) =>
            {
                return Err(fail(UnsupportedBasis));
            }
            _ => {}
        }
        let start = self.protection.stops.len();
        if let Some(p) = changed {
            self.position_change(at, p);
        }
        let track = self.conditions.shared.entry(u).or_default();
        match report {
            TrackReport::Visibility(value) => track.sight = value,
            TrackReport::Position(p) => {
                track.positions.insert(p.holder, p);
            }
            TrackReport::Approach(t, plan) => {
                track.plans.insert(t, plan);
            }
            TrackReport::Fouling(mut limits) => {
                limits.sort_unstable_by_key(|l| (l.at_mm, l.turnout.0));
                limits.dedup();
                track.limits = limits
            }
            TrackReport::Support(row) => {
                track.abstractions.insert(row.card, row);
            }
            TrackReport::Coupling(c) => {
                track.contact.insert(c.mover, c);
            }
            TrackReport::WithdrawContact(t) => {
                track.contact.remove(&t);
            }
        }
        self.recheck(u, at);
        self.through = Some(at);
        Ok(self.protection.stops[start..].to_vec())
    }

    /// Clear a declared stop only under a fresh checked approach. An
    /// improvement in visibility is never itself a movement authority.
    pub fn resume(
        &mut self,
        at: EventKey,
        u: UnitId,
        train: TrainKey,
    ) -> Result<(), PrivateReason> {
        self.forward(at)?;
        let mut staged = self.clone();
        let track = staged
            .conditions
            .shared
            .get_mut(&u)
            .ok_or(PrivateReason::InvalidPath)?;
        if !track.halted.remove(&train) {
            return Err(PrivateReason::InvalidPath);
        }
        let n = staged.stops().len();
        staged.recheck(u, at);
        if let Some(stop) = staged.stops().get(n) {
            return Err(stop.reason());
        }
        if staged.conditions.secured(train.key()) {
            return Err(SecurementShortfall::AlreadySecured.into());
        }
        if !staged.conditions.shared.values().any(|s| s.halted(train)) {
            let pos = staged
                .trains
                .get_mut(&train)
                .ok_or(PrivateReason::UnknownTrain(train))?;
            pos.stopped = pos.head.is_none();
        }
        staged.through = Some(at);
        *self = staged;
        Ok(())
    }

    fn invalidate(&mut self, at: EventKey, cut: EntityKey, cause: SecurementInvalidation) {
        if let Some(finding) = self.protection.securement.on_event(cut, at, cause) {
            self.protection.invalidations.push(finding);
        }
    }

    fn position_change(&mut self, at: EventKey, p: OccupiedInterval) {
        let previous = self.conditions.shared.iter().find_map(|(&id, track)| {
            track
                .position(p.holder)
                .filter(|_| id != p.unit && p.holder.kind().code() == 5)
        });
        if let Some(old) = previous {
            self.conditions
                .shared
                .get_mut(&old.unit)
                .expect("observed cut")
                .positions
                .remove(&p.holder);
            self.recheck(old.unit, at);
        }
        if let Some(facts) = self.protection.facts.get_mut(&p.holder) {
            let moved = !same_position(facts.site, p) || p.moving;
            facts.site = p;
            facts.as_of = at;
            if moved {
                self.invalidate(at, p.holder, SecurementInvalidation::Moved)
            }
        }
    }

    /// Replace the independent factual view. Comparing every load-bearing
    /// premise prevents an unchanged revision number from masking a new cut.
    pub fn report_securement(
        &mut self,
        at: EventKey,
        view: RuleView,
    ) -> Result<Option<Invalidation>, PrivateReason> {
        self.forward(at)?;
        let cut = view.site.holder;
        let u = view.site.unit;
        let unit = &self
            .rules
            .track(u)
            .ok_or(AuthorityError::UnknownUnit(u))?
            .unit;
        if !view.site.valid(unit, at)
            || view.as_of != at
            || !matches!(cut.kind().code(), 2 | 5)
            || self
                .conditions
                .shared(u)
                .and_then(|track| track.position(cut))
                .is_some_and(|p| {
                    view.site.as_of < p.as_of || (view.site.as_of == p.as_of && view.site != p)
                })
        {
            return Err(SecurementShortfall::WrongCut.into());
        }
        let before = self.invalidations().len();
        if let Some(prev) = self.rule_view(cut)
            && let Some(cause) = invalidation(prev, &view, self.securement().current(cut))
        {
            self.invalidate(at, cut, cause)
        }
        self.position_change(at, view.site);
        self.conditions
            .shared
            .entry(u)
            .or_default()
            .positions
            .insert(cut, view.site);
        self.protection.facts.insert(cut, view);
        self.recheck(u, at);
        self.through = Some(at);
        Ok(self.invalidations().get(before).copied())
    }

    pub fn unattend(
        &mut self,
        at: EventKey,
        cut: EntityKey,
        p: &SecurementProof,
    ) -> Result<SecurementAssessment, PrivateReason> {
        self.forward(at)?;
        let view = self
            .protection
            .facts
            .get(&cut)
            .ok_or(SecurementShortfall::WrongCut)?;
        if let Ok(t) = TrainKey::try_from(cut) {
            let train = self.trains.get(&t).ok_or(PrivateReason::UnknownTrain(t))?;
            if !train.stopped || train.head.is_some_and(|u| u != p.site.unit) {
                return Err(SecurementShortfall::WrongCut.into());
            }
        }
        let result = self.protection.securement.on_unattend(cut, p, view, at)?;
        self.conditions.secured.insert(cut);
        self.through = Some(at);
        Ok(result)
    }

    pub fn report_charge(
        &mut self,
        cut: EntityKey,
        observation: ChargeReport,
    ) -> Result<(), PrivateReason> {
        self.forward(observation.at)?;
        self.protection
            .securement
            .observe_charge(cut, observation)?;
        self.through = Some(observation.at);
        Ok(())
    }

    pub fn release_securement(
        &mut self,
        cut: EntityKey,
        r: &SecurementRelease,
    ) -> Result<ConsistRevision, PrivateReason> {
        self.forward(r.at)?;
        let rev = self.protection.securement.on_release(cut, r)?;
        self.conditions.secured.remove(&cut);
        self.through = Some(r.at);
        Ok(rev)
    }

    /// A charged release changes neither the consist nor yard occupancy.
    /// Only this later committed attachment consumes the standing cut.
    pub fn reattach(
        &mut self,
        at: EventKey,
        cut: EntityKey,
        next: ConsistRevision,
    ) -> Result<(), PrivateReason> {
        self.forward(at)?;
        let u = self
            .rule_view(cut)
            .ok_or(SecurementShortfall::WrongCut)?
            .site
            .unit;
        self.protection.securement.reattach(cut, next, at)?;
        self.protection.facts.remove(&cut);
        if let Some(track) = self.conditions.shared.get_mut(&u) {
            track.positions.remove(&cut);
            track.contact.retain(|_, right| right.target != cut);
        }
        self.recheck(u, at);
        self.through = Some(at);
        Ok(())
    }
}

fn same_position(a: OccupiedInterval, b: OccupiedInterval) -> bool {
    (a.unit, a.holder, a.from_mm, a.to_mm, a.moving)
        == (b.unit, b.holder, b.from_mm, b.to_mm, b.moving)
}
fn invalidation(
    old: &RuleView,
    new: &RuleView,
    proof: Option<&SecurementProof>,
) -> Option<SecurementInvalidation> {
    use SecurementInvalidation::*;
    if old.consist != new.consist {
        return Some(ConsistChanged);
    }
    if !same_position(old.site, new.site) || new.site.moving {
        return Some(Moved);
    }
    for m in &proof?.means {
        let car = match m {
            SecuringMeans::HandBrake { car, .. } => *car,
            SecuringMeans::LocomotiveHandBrake { loco } => *loco,
            SecuringMeans::Alternative { .. } => continue,
        };
        if old.brakes.get(&car) != new.brakes.get(&car) {
            return Some(MeansChanged { car });
        }
    }
    if old.grade != new.grade {
        return Some(GradeChanged);
    }
    if old.air != new.air {
        return Some(AirChanged);
    }
    (old.condition != new.condition
        || old.device != new.device
        || old.rules != new.rules
        || old.qualified != new.qualified
        || old.track != new.track
        || old.location != new.location
        || old.pih != new.pih
        || old.loaded_hazmat_tanks != new.loaded_hazmat_tanks)
        .then_some(ConditionChanged)
}
