//! A denied spot, a notice and a later order-in are separate events.
//! Only the actual service action can change physical inventory.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Deferral {
    customer: ShipperSiteId,
    track: TrackId,
    cause: ConstructiveCause,
    at: Tick,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(super) struct Placements {
    instructions: BTreeMap<(EntityKey, ServiceWindowId), ConstructiveCause>,
    deferred: BTreeMap<(EntityKey, ServiceWindowId), Deferral>,
    pending: BTreeMap<PlacementNoticeId, PlacementNotice>,
    issued: BTreeMap<PlacementNoticeId, PlacementNotice>,
    orders: BTreeMap<PlacementNoticeId, (ServiceWindowId, Tick)>,
}

impl YardState {
    /// A customer instruction can defer a spot even on an empty track.
    /// Lack of space is detected by the physical step, never inferred from a notice.
    pub fn defer_spot(
        &mut self,
        plan: LocalWorkPlanRef,
        car: EntityKey,
        window: ServiceWindowId,
        cause: ConstructiveCause,
    ) -> Result<(), YardFault> {
        let valid = self.local.plans.get(&plan).is_some_and(|p| {
            p.actions
                .iter()
                .any(|a| a.kind == YardEventKind::Spot && a.window == window && a.car == car)
        });
        let key = (car, window);
        if !valid
            || self.local.attempts.contains_key(&key)
            || cause == ConstructiveCause::CustomerCannotReceive
            || self.local.placement.instructions.contains_key(&key)
        {
            return Err(YardFault::InvalidCar { car });
        }
        self.local.placement.instructions.insert(key, cause);
        Ok(())
    }

    pub fn deferred_spot(
        &self,
        car: EntityKey,
        window: ServiceWindowId,
    ) -> Option<(TrackId, ConstructiveCause, Tick)> {
        self.local
            .placement
            .deferred
            .get(&(car, window))
            .map(|d| (d.track, d.cause, d.at))
    }

    fn check_notice(&self, n: &PlacementNotice) -> Result<(), YardFault> {
        let store = &self.local.placement;
        let bad = YardFault::InvalidNotice(n.id);
        let d = store.deferred.get(&(n.car, n.attempt)).ok_or(bad.clone())?;
        if n.at < d.at
            || n.physical_at != d.track
            || n.cause != d.cause
            || n.customer != d.customer
            || !self.tracks[self.track_slot(d.track)?].cars.contains(&n.car)
            || store
                .issued
                .values()
                .any(|old| old.id == n.id || (old.car == n.car && old.attempt == n.attempt))
        {
            return Err(bad);
        }
        Ok(())
    }

    pub fn plan_notice(&mut self, notice: PlacementNotice) -> Result<YardEvent, YardFault> {
        self.check_notice(&notice)?;
        let id = notice.id;
        if self
            .local
            .placement
            .pending
            .values()
            .any(|n| n.id == id || (n.car == notice.car && n.attempt == notice.attempt))
        {
            return Err(YardFault::InvalidNotice(id));
        }
        self.local.placement.pending.insert(id, notice);
        Ok(YardEvent::PlacementNoticeIssued { notice: id })
    }

    pub(crate) fn issue_notice(
        &mut self,
        input: &dyn YardInputs,
        at: EventKey,
        id: PlacementNoticeId,
        out: &mut YardOutputs,
    ) -> Result<(), YardFault> {
        let n = self
            .local
            .placement
            .pending
            .remove(&id)
            .ok_or(YardFault::InvalidNotice(id))?;
        if at.t != n.at {
            return Err(YardFault::InvalidTiming);
        }
        self.check_notice(&n)?;
        facts(self, input, n.car)?;
        self.local.placement.issued.insert(id, n);
        out.obs.push(YardObs::PlacementNoticeIssued { notice: id });
        Ok(())
    }

    pub fn placement_notice(&self, id: PlacementNoticeId) -> Option<&PlacementNotice> {
        self.local.placement.issued.get(&id)
    }
    pub fn order_in(
        &mut self,
        id: PlacementNoticeId,
        window: ServiceWindowId,
        at: Tick,
    ) -> Result<(), YardFault> {
        let n = self
            .placement_notice(id)
            .ok_or(YardFault::InvalidNotice(id))?;
        if n.at > at
            || n.attempt == window
            || self.local.attempts.contains_key(&(n.car, window))
            || self.local.placement.orders.contains_key(&id)
            || !self.tracks[self.track_slot(n.physical_at)?]
                .cars
                .contains(&n.car)
        {
            return Err(YardFault::InvalidNotice(id));
        }
        self.local.placement.orders.insert(id, (window, at));
        Ok(())
    }
    pub fn ordered_in(&self, id: PlacementNoticeId) -> Option<(ServiceWindowId, Tick)> {
        self.local.placement.orders.get(&id).copied()
    }
}

fn reason(
    state: &mut YardState,
    p: &Order,
    a: &Action,
    car: &CarFacts,
) -> Result<Option<WaitCause>, YardFault> {
    if let Some(hold) = car.customs {
        return Ok(Some(WaitCause::CustomsHold { hold }));
    }
    if car.mechanical != MechanicalDisposition::InService {
        return Ok(Some(WaitCause::BadOrdered));
    }
    if a.kind == YardEventKind::Pull {
        if state
            .local
            .released
            .get(&a.car)
            .is_none_or(|&(track, t)| track != a.track || t > a.start)
        {
            return Ok(Some(WaitCause::HeldByPlan));
        }
        let formation = &state.tracks[state.track_slot(p.work_track)?];
        if formation.cars.len() >= usize::from(p.service.max_cars)
            || formation
                .used_mm
                .checked_add(car.length_mm)
                .ok_or(YardFault::LimitExceeded)?
                > state.track_spec(p.work_track)?.clear_mm
        {
            return Ok(Some(WaitCause::AwaitingLocal));
        }
        return Ok(None);
    }
    let stop = p
        .service
        .stops
        .iter()
        .find(|s| s.customer == a.customer)
        .ok_or(YardFault::InvalidState)?;
    let taken = stop.tracks.iter().try_fold(0u64, |sum, &t| {
        sum.checked_add(state.tracks[state.track_slot(t)?].used_mm)
            .ok_or(YardFault::LimitExceeded)
    })?;
    let key = (a.car, a.window);
    let store = &mut state.local.placement;
    let instruction = store.instructions.remove(&key);
    let cause = if let Some(cause) = instruction {
        cause
    } else if taken
        .checked_add(car.length_mm)
        .ok_or(YardFault::LimitExceeded)?
        > stop.capacity_mm
    {
        ConstructiveCause::CustomerCannotReceive
    } else {
        return Ok(None);
    };
    store.deferred.insert(
        key,
        Deferral {
            customer: a.customer,
            track: p.work_track,
            cause,
            at: a.finish,
        },
    );
    Ok(Some(if cause == ConstructiveCause::CustomerCannotReceive {
        WaitCause::CustomerTrackFull
    } else {
        WaitCause::HeldByPlan
    }))
}

pub(super) fn perform(
    state: &mut YardState,
    input: &dyn YardInputs,
    p: &Order,
    a: &Action,
    out: &mut YardOutputs,
) -> Result<Option<WaitCause>, YardFault> {
    let spot = a.kind == YardEventKind::Spot;
    let (src, dst) = if spot {
        (p.work_track, a.track)
    } else {
        (a.track, p.work_track)
    };
    let from = state.track_slot(src)?;
    let to = state.track_slot(dst)?;
    let invalid = YardFault::InvalidCar { car: a.car };
    let pos = state.tracks[from]
        .cars
        .iter()
        .position(|&c| c == a.car)
        .ok_or(invalid.clone())?;
    for i in [from, to] {
        if state.tracks[i].reserved_by.is_some() {
            return Err(YardFault::MissingClaim(state.tracks[i].track));
        }
    }
    let f = facts(state, input, a.car)?;
    let held = reason(state, p, a, &f)?;
    if spot {
        state.wait_in_bowl(a.car, a.start, WaitCause::AwaitingLocal)?;
    } else {
        state
            .visits
            .get_mut(&a.car)
            .ok_or(invalid.clone())?
            .through(
                Stage::Held {
                    cause: WaitCause::AwaitingLocal,
                },
                a.start,
            )?;
    }
    let stage = match &held {
        Some(cause) => Stage::Held {
            cause: cause.clone(),
        },
        None => Stage::Assemble,
    };
    state
        .visits
        .get_mut(&a.car)
        .ok_or(invalid)?
        .through(stage, a.finish)?;
    if held.is_some() {
        return Ok(held);
    }
    let capacity = if spot {
        p.service
            .stops
            .iter()
            .find(|s| s.customer == a.customer)
            .ok_or(YardFault::InvalidState)?
            .capacity_mm
    } else {
        state.track_spec(p.work_track)?.clear_mm
    };
    let source = &mut state.tracks[from];
    source.used_mm = source
        .used_mm
        .checked_sub(f.length_mm)
        .ok_or(YardFault::InvalidState)?;
    source.cars.remove(pos);
    source.write(out)?;
    let destination = &mut state.tracks[to];
    if let Some(index) = a.insert_at {
        if index > destination.cars.len() {
            return Err(YardFault::InvalidStep {
                plan: state.job_plan(p.job.id).ok_or(YardFault::InvalidState)?,
                step: a.step,
            });
        }
        destination.charge(f.length_mm, capacity)?;
        destination.cars.insert(index, a.car);
    } else {
        destination.insert(TrackEnd::B, &[a.car], f.length_mm, capacity)?;
    }
    state.tracks[to].write(out)?;
    if spot {
        state.served_at(a.car, a.finish)?;
        out.cars.push((a.car, CarMove::ToCustomer(a.customer)));
    } else {
        state.local.released.remove(&a.car);
        state.join_plan(a.car, a.finish, None)?;
        out.cars.push((a.car, CarMove::ToTrack(p.work_track)));
    }
    Ok(None)
}
