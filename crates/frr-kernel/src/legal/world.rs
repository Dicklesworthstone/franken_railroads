//! Committed state and the only mutation boundary for grant decisions.
use super::*;
use frr_crew::DutyDeadlines;
use frr_mow::{Change, Possessions, Revision, SlowOrder, SlowOrders, WindowId, WorkWindow};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Release {
    Tail(UnitId),
    CancelUnused,
    ExpireUnused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LiveGrant {
    train: TrainKey,
    route: Vec<UnitClaim>,
    clocks: BTreeMap<UnitId, OccupancyClock>,
    entered: usize,
    cleared: usize,
    expires: Tick,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorityWorld {
    pub(super) rules: Arc<AuthorityRules>,
    physical: PhysicalAuthority,
    pub(super) trains: BTreeMap<TrainKey, TrainAtUnit>,
    duties: BTreeMap<TrainKey, DutyDeadlines>,
    active: BTreeMap<GrantId, LiveGrant>,
    claimed: BTreeMap<EntityKey, GrantId>,
    pub(super) conditions: Conditions,
    pub(super) protection: Protection,
    cleared_clock: BTreeMap<(TrainKey, UnitId), OccupancyClock>,
    work: Possessions,
    orders: SlowOrders,
    pub(super) through: Option<EventKey>,
}

#[derive(Clone, Copy)]
pub struct TruthView<'w> {
    world: &'w AuthorityWorld,
    at: EventKey,
}

impl AuthorityView for TruthView<'_> {
    fn rule_binding(&self) -> ContentHash {
        self.world.rules.binding()
    }
    fn at(&self) -> EventKey {
        self.at
    }
    fn unit(&self, u: UnitId) -> UnitState {
        self.world
            .physical
            .observe(u, &self.world.rules, &self.world.conditions, self.at.t)
    }
    fn train(&self, t: TrainKey) -> Option<TrainAtUnit> {
        let mut row = self.world.trains.get(&t)?.clone();
        if let Some(g) = row.grant.and_then(|id| self.world.active.get(&id)) {
            row.intervals = g.route[g.cleared..]
                .iter()
                .filter_map(|x| self.world.conditions.shared(x.unit)?.position(t.key()))
                .collect();
        }
        Some(row)
    }
    fn movement_duty(&self, request: &AuthorityRequest) -> Option<DutyDeadlines> {
        self.world.duties.get(&request.train).cloned()
    }
    fn physical(&self) -> &PhysicalAuthority {
        &self.world.physical
    }
    fn conditions(&self) -> &Conditions {
        &self.world.conditions
    }
    fn equipment_holder(&self, id: EntityKey) -> Option<GrantId> {
        self.world.claimed.get(&id).copied()
    }
}

impl AuthorityWorld {
    pub fn new(rules: AuthorityRules) -> Self {
        Self {
            physical: rules.empty.clone(),
            rules: Arc::new(rules),
            trains: BTreeMap::new(),
            duties: BTreeMap::new(),
            active: BTreeMap::new(),
            claimed: BTreeMap::new(),
            conditions: Conditions::default(),
            protection: Protection::default(),
            cleared_clock: BTreeMap::new(),
            work: Possessions::default(),
            orders: SlowOrders::default(),
            through: None,
        }
    }

    pub fn rules(&self) -> &AuthorityRules {
        &self.rules
    }
    pub fn physical(&self) -> &PhysicalAuthority {
        &self.physical
    }
    pub fn work(&self) -> &Possessions {
        &self.work
    }
    pub fn orders(&self) -> &SlowOrders {
        &self.orders
    }

    pub fn view(&self, at: EventKey) -> Result<TruthView<'_>, PrivateReason> {
        if self.through.is_some_and(|prev| at < prev) {
            return Err(PrivateReason::StaleEvent);
        }
        Ok(TruthView { world: self, at })
    }

    pub(super) fn forward(&self, at: EventKey) -> Result<(), PrivateReason> {
        if self.through.is_some_and(|prev| at <= prev) {
            return Err(PrivateReason::StaleEvent);
        }
        Ok(())
    }

    /// Issue operational facts independently of the leg. Admission remains
    /// a grant and entry decision, including semantically bad candidates.
    pub fn issue(
        &mut self,
        at: EventKey,
        train: TrainKey,
        movement: OperatingMove,
        limit: Option<EnforcementLimit>,
        duty: Option<DutyDeadlines>,
    ) -> Result<(), PrivateReason> {
        self.forward(at)?;
        if self.trains.contains_key(&train) {
            return Err(PrivateReason::DuplicateTrain(train));
        }
        if movement.length_mm == 0
            || movement.path.is_empty()
            || movement.class.0 == 0
            || duty.as_ref().is_some_and(|d| d.at > at.t)
            || movement.cut.as_ref().is_some_and(|c| {
                c.crew.iter().any(|e| e.kind().code() != 8)
                    || c.engine.is_some_and(|e| e.kind().code() != 7)
            })
        {
            return Err(PrivateReason::InvalidPath);
        }
        self.trains.insert(
            train,
            TrainAtUnit {
                movement: Arc::new(movement),
                head: None,
                intervals: Vec::new(),
                tail: None,
                stopped: true,
                next: 0,
                position: 0,
                limit,
                grant: None,
            },
        );
        if let Some(d) = duty {
            self.duties.insert(train, d);
        }
        self.through = Some(at);
        Ok(())
    }

    pub fn set_limit(
        &mut self,
        at: EventKey,
        train: TrainKey,
        limit: Option<EnforcementLimit>,
    ) -> Result<(), PrivateReason> {
        self.forward(at)?;
        self.trains
            .get_mut(&train)
            .ok_or(PrivateReason::UnknownTrain(train))?
            .limit = limit;
        self.through = Some(at);
        Ok(())
    }

    fn acquire(
        &mut self,
        at: EventKey,
        request: &AuthorityRequest,
    ) -> Result<IssuedGrant, PrivateReason> {
        let candidate =
            checks::candidate(&self.view(at)?, request, &self.rules).inspect_err(|e| {
                if matches!(e,PrivateReason::Separation(_,cause) if cause.serializes()) {
                    self.protection.separation.record_serialization()
                }
            })?;
        let route = candidate.reservation.route.clone();
        let id = self.physical.reserve(candidate.reservation)?;
        let train = self
            .trains
            .get_mut(&request.train)
            .expect("previewed train");
        train.grant = Some(id);
        if let Some(cut) = &train.movement.cut {
            for key in cut.equipment() {
                self.claimed.insert(key, id);
            }
        }
        self.active.insert(
            id,
            LiveGrant {
                train: request.train,
                route,
                entered: 0,
                clocks: candidate.clocks,
                cleared: 0,
                expires: train.movement.clear_by,
            },
        );
        for check in candidate.checks {
            let u = check.candidate.unit;
            self.protection.separation.register(check);
            self.recheck(u, at);
        }
        Ok(IssuedGrant {
            id,
            choice: candidate.choice,
        })
    }

    pub fn reserve(
        &mut self,
        at: EventKey,
        request: &AuthorityRequest,
    ) -> Result<IssuedGrant, PrivateReason> {
        self.forward(at)?;
        let grant = self.acquire(at, request)?;
        self.through = Some(at);
        Ok(grant)
    }

    /// Recheck all choices privately, in the submitted order. The caller
    /// receives every assigned ID or none; preview IDs are never trusted.
    pub fn reserve_joint(
        &mut self,
        at: EventKey,
        requests: &[AuthorityRequest],
    ) -> Result<Vec<IssuedGrant>, PrivateReason> {
        self.forward(at)?;
        if requests.is_empty() {
            return Err(PrivateReason::InvalidPath);
        }
        let mut staged = self.clone();
        let issued = requests
            .iter()
            .map(|r| staged.acquire(at, r))
            .collect::<Result<Vec<_>, _>>()?;
        staged.through = Some(at);
        *self = staged;
        Ok(issued)
    }

    fn owned(&self, train: TrainKey, grant: GrantId) -> Result<&LiveGrant, PrivateReason> {
        let live = self
            .active
            .get(&grant)
            .ok_or(AuthorityError::UnknownGrant(grant))?;
        if live.train != train {
            return Err(AuthorityError::WrongTrain.into());
        }
        Ok(live)
    }

    pub fn occupancy_clock(&self, grant: GrantId, unit: UnitId) -> Option<&OccupancyClock> {
        self.active.get(&grant)?.clocks.get(&unit)
    }
    pub fn last_clearance(&self, train: TrainKey, unit: UnitId) -> Option<&OccupancyClock> {
        self.cleared_clock.get(&(train, unit))
    }

    pub fn enter(
        &mut self,
        at: EventKey,
        train: TrainKey,
        grant: GrantId,
        unit: UnitId,
    ) -> Result<AdmittedEntry, PrivateReason> {
        self.forward(at)?;
        let live = self.owned(train, grant)?;
        if live.route.get(live.entered).map(|x| x.unit) != Some(unit) {
            return Err(AuthorityError::EntryOrder(unit).into());
        }
        let pos = &self.trains[&train];
        let max_mm_s = checks::entry(&self.view(at)?, pos, grant, unit, &live.route, &self.rules)?;
        let next = pos
            .position
            .checked_add(pos.movement.path[pos.next].path.len())
            .ok_or(PrivateReason::InvalidPath)?;
        let mut clock = live.clocks.get(&unit).copied();
        if let Some(c) = &mut clock {
            c.head_entry(at)?
        }
        self.physical.enter(grant, unit, train.key())?;
        if let Some(c) = clock {
            self.active
                .get_mut(&grant)
                .expect("owned")
                .clocks
                .insert(unit, c);
        }
        self.active.get_mut(&grant).expect("owned").entered += 1;
        let pos = self.trains.get_mut(&train).expect("owned");
        pos.head = Some(unit);
        pos.tail.get_or_insert(unit);
        pos.stopped = false;
        pos.next += 1;
        pos.position = next;
        self.through = Some(at);
        self.recheck(unit, at);
        Ok(AdmittedEntry {
            at,
            train,
            grant,
            unit,
            max_mm_s,
        })
    }

    pub fn release(
        &mut self,
        at: EventKey,
        train: TrainKey,
        grant: GrantId,
        kind: Release,
    ) -> Result<(), PrivateReason> {
        self.forward(at)?;
        let live = self.owned(train, grant)?;
        let released = match kind {
            Release::Tail(unit) => vec![unit],
            _ => live.route.iter().map(|c| c.unit).collect(),
        };
        let next = match kind {
            Release::Tail(unit) => {
                let next = live.route.get(live.cleared + 1).map(|x| x.unit);
                let mut clock = live.clocks.get(&unit).copied();
                if let Some(c) = &mut clock {
                    c.tail_clear(at)?
                }
                self.physical.tail_clear(grant, unit, train.key())?;
                if let Some(c) = clock {
                    self.active
                        .get_mut(&grant)
                        .expect("owned")
                        .clocks
                        .remove(&unit);
                    self.cleared_clock.insert((train, unit), c);
                }
                next
            }
            Release::CancelUnused | Release::ExpireUnused => {
                if kind == Release::ExpireUnused && at.t < live.expires {
                    return Err(PrivateReason::NotExpired);
                }
                self.physical.cancel_unused(grant, train.key())?;
                None
            }
        };
        let pos = self.trains.get_mut(&train).expect("owned");
        if let Some(unit) = next {
            self.active.get_mut(&grant).expect("owned").cleared += 1;
            pos.tail = Some(unit);
        } else {
            self.active.remove(&grant);
            self.claimed.retain(|_, owner| *owner != grant);
            pos.head = None;
            pos.tail = None;
            pos.grant = None;
            pos.stopped = true;
        }
        for unit in released {
            self.release_protection(train, unit, at);
        }
        self.through = Some(at);
        Ok(())
    }

    pub fn apply_order(
        &mut self,
        at: EventKey,
        order: SlowOrder,
    ) -> Result<Revision, PrivateReason> {
        self.forward(at)?;
        let row = self.rules.project_order(&order, None)?;
        let key = self
            .orders
            .apply(at, order)
            .map_err(PrivateReason::Maintenance)?;
        self.conditions.orders.insert((key.source, key.digest), row);
        self.through = Some(at);
        Ok(key)
    }

    pub fn clear_order(
        &mut self,
        at: EventKey,
        key: Revision,
        proof: frr_mow::ClearBy<'_>,
    ) -> Result<(), PrivateReason> {
        self.forward(at)?;
        self.orders
            .clear(at, key, proof)
            .map_err(PrivateReason::Maintenance)?;
        self.conditions
            .orders
            .get_mut(&(key.source, key.digest))
            .expect("same revision")
            .to = Some(at.t);
        self.through = Some(at);
        Ok(())
    }

    pub fn propose_work(&mut self, at: EventKey, window: WorkWindow) -> Result<(), PrivateReason> {
        self.forward(at)?;
        self.rules.project_window(&window)?;
        self.work
            .propose(at, window)
            .map_err(PrivateReason::Maintenance)?;
        self.through = Some(at);
        Ok(())
    }

    /// The Section Gang reducer validates the change before the ledger
    /// publishes it. Neither a planned end tick nor a proposal frees track.
    pub fn commit_work(
        &mut self,
        at: EventKey,
        id: WindowId,
        change: Change,
    ) -> Result<(), PrivateReason> {
        self.forward(at)?;
        let mut work = self.work.clone();
        work.commit(id, at, change)
            .map_err(PrivateReason::Maintenance)?;
        let held = |book: &Possessions| book.state(id).and_then(frr_mow::WindowState::protection);
        match (held(&self.work), held(&work)) {
            (None, Some(_)) => {
                let mut row = self
                    .rules
                    .project_window(work.window(id).expect("committed window"))?;
                row.from = at.t;
                for &u in &row.units {
                    if self
                        .conditions
                        .shared(u)
                        .is_some_and(|s| s.standing().next().is_some())
                    {
                        return Err(PrivateReason::WorkWindow(u));
                    }
                }
                self.physical
                    .grant_possession(id.0, &row.units.iter().copied().collect::<Vec<_>>())?;
                self.conditions.windows.insert(id, row);
            }
            (Some(_), None) => {
                self.physical.release_possession(id.0)?;
                self.conditions.windows.remove(&id);
            }
            _ => {}
        }
        self.work = work;
        self.through = Some(at);
        Ok(())
    }

    pub fn attempt(
        &mut self,
        attempt: frr_mow::Attempt,
    ) -> Result<frr_mow::Recorded, PrivateReason> {
        let at = attempt.at;
        if self.work.ledger().attempt(attempt.attempt).is_none() {
            self.forward(at)?;
        }
        let r = self
            .work
            .record_attempt(attempt)
            .map_err(PrivateReason::Maintenance)?;
        if r == frr_mow::Recorded::New {
            self.through = Some(at);
        }
        Ok(r)
    }
    pub fn complete(
        &mut self,
        work: frr_mow::Completion,
    ) -> Result<frr_mow::Recorded, PrivateReason> {
        let at = work.intervention.at;
        if self
            .work
            .ledger()
            .completion(work.intervention.work)
            .is_none()
        {
            self.forward(at)?;
        }
        let r = self
            .work
            .complete(work)
            .map_err(PrivateReason::Maintenance)?;
        if r == frr_mow::Recorded::New {
            self.through = Some(at);
        }
        Ok(r)
    }
}
