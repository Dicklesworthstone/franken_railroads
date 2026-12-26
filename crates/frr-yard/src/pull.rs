//! Ordered cut access and paid rehandles. Source order is always A to B.
use super::*;
use crate::work::{Activity, elapsed, facts};
use std::collections::{BTreeMap, BTreeSet};

/// Commit to ordered membership, including the number of cars. Track and
/// direction are checked separately against the actual lead and reservation.
pub fn cut_order(cars: &[EntityKey]) -> Blake3 {
    let mut bytes = b"frr.yard.cut-order.v1\0".to_vec();
    bytes.extend_from_slice(&(cars.len() as u64).to_be_bytes());
    for car in cars {
        bytes.extend_from_slice(&car.to_bytes());
    }
    Blake3::hash(&bytes)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullOrder {
    pub from: SmallVec<[CutAccess; 8]>,
    pub to: TrackId,
    pub enter: TrackEnd,
    pub lead: LeadId,
    pub grant: GrantId,
    pub outbound: ServiceRun,
    pub stop: u16,
    pub securement: Vec<Securement>,
    pub wait_cause: WaitCause,
}

impl PullOrder {
    fn event(&self) -> YardEvent {
        YardEvent::PullStart {
            from: self.from.clone(),
            to: self.to,
            enter: self.enter,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Movement {
    /// Source -> (prefix count, suffix count, length removed).
    take: BTreeMap<TrackId, (usize, usize, u64)>,
    /// Cars in the order in which they enter the destination.
    cars: Vec<(EntityKey, CarFacts)>,
    length: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Pull {
    order: PullOrder,
    movement: Movement,
    start: Tick,
    finish: Tick,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Assembly {
    cuts: BTreeMap<CutId, Vec<EntityKey>>,
    orders: BTreeMap<TrackId, PullOrder>,
    running: BTreeMap<JobToken, Pull>,
    pub(crate) departures: BTreeMap<ServiceRun, TrackId>,
}

impl YardState {
    pub(crate) fn named_cut(&self, cut: CutId) -> Result<&[EntityKey], YardFault> {
        self.assembly
            .cuts
            .get(&cut)
            .map(Vec::as_slice)
            .ok_or(YardFault::InvalidOrder(cut))
    }

    /// Describe an ordered cut. This alone grants neither access nor a right
    /// to move. A cut can be named while an earlier operation is pending.
    pub fn name_cut(&mut self, cut: CutId, cars: Vec<EntityKey>) -> Result<Blake3, YardFault> {
        if cut.0.kind().code() != 5
            || cars.is_empty()
            || cars.len() > usize::from(u16::MAX)
            || cars.iter().any(|k| k.kind().code() != 3)
            || cars.iter().collect::<BTreeSet<_>>().len() != cars.len()
            || self.assembly.cuts.get(&cut).is_some_and(|old| *old != cars)
        {
            return Err(YardFault::InvalidOrder(cut));
        }
        let order = cut_order(&cars);
        self.assembly.cuts.insert(cut, cars);
        Ok(order)
    }

    /// The Grant phase has already reserved this destination. Validate the
    /// witness now and again at PullStart, before any claim can be consumed.
    pub fn plan_pull(
        &mut self,
        input: &dyn YardInputs,
        at: EventKey,
        order: PullOrder,
    ) -> Result<YardEvent, YardFault> {
        self.check_phase(at)?;
        if self.assembly.orders.contains_key(&order.to) {
            return Err(YardFault::MissingClaim(order.to));
        }
        self.movement(input, at, &order)?;
        let event = order.event();
        self.assembly.orders.insert(order.to, order);
        Ok(event)
    }

    pub fn cancel_pull(&mut self, to: TrackId, grant: GrantId) -> Result<(), YardFault> {
        let dst = self.track_slot(to)?;
        if self.tracks[dst].reserved_by != Some(grant)
            || self
                .assembly
                .orders
                .get(&to)
                .is_none_or(|o| o.grant != grant)
        {
            return Err(YardFault::MissingClaim(to));
        }
        self.assembly.orders.remove(&to);
        self.tracks[dst].reserved_by = None;
        Ok(())
    }

    fn destination(&self, order: &PullOrder, length: u64) -> Result<usize, YardFault> {
        let to = order.to;
        let destination = self.track_slot(to)?;
        let spec = self.track_spec(to)?;
        let slot = &self.tracks[destination];
        if !matches!(
            spec.role,
            TrackRole::Staging | TrackRole::Departure | TrackRole::Bowl
        ) || !spec.access.contains(&(order.enter, order.lead))
        {
            return Err(YardFault::LeadUnavailable(order.lead));
        }
        if slot.reserved_by != Some(order.grant)
            || self
                .tracks
                .iter()
                .any(|t| t.track != to && t.reserved_by == Some(order.grant))
            || self.sort_destination(to)
            || self.local.owns(to)
        {
            return Err(YardFault::MissingClaim(to));
        }
        if spec.role == TrackRole::Departure
            && (self.testing(order.outbound)
                || self.assembly.running.values().any(|p| {
                    p.order.outbound == order.outbound
                        && self.layout.departure.iter().any(|t| t.id == p.order.to)
                })
                || self.assembly.orders.values().any(|p| {
                    p.outbound == order.outbound
                        && self.layout.departure.iter().any(|t| t.id == p.to)
                })
                || self
                    .assembly
                    .departures
                    .iter()
                    .any(|(&r, &t)| (t == to) != (r == order.outbound))
                || (!slot.cars.is_empty()
                    && self.assembly.departures.get(&order.outbound) != Some(&to)))
        {
            return Err(YardFault::InvalidState);
        }
        let used = slot
            .used_mm
            .checked_add(length)
            .ok_or(YardFault::LimitExceeded)?;
        if used > spec.clear_mm {
            return Err(YardFault::OverCapacity {
                track: to,
                by_mm: used - spec.clear_mm,
            });
        }
        Ok(destination)
    }

    pub(crate) fn assembling(&self, run: ServiceRun) -> bool {
        self.assembly
            .running
            .values()
            .any(|p| p.order.outbound == run)
    }

    fn movement(
        &self,
        input: &dyn YardInputs,
        at: EventKey,
        order: &PullOrder,
    ) -> Result<Movement, YardFault> {
        self.destination(order, 0)?;
        let departure = self.track_spec(order.to)?.role == TrackRole::Departure;
        if order.from.is_empty() {
            return Err(YardFault::InvalidState);
        }
        if !self.lead_available(order.lead, at.t) {
            return Err(YardFault::LeadUnavailable(order.lead));
        }
        let mut take = BTreeMap::new();
        let mut cars = Vec::new();
        let mut seen = BTreeSet::new();
        let mut length = 0u64;
        for access in &order.from {
            let track = access.track;
            let cut = access.cut;
            let spec = self.track_spec(track)?;
            if spec.role == TrackRole::Departure {
                // A set-out uses the same ordered transaction as a pull.
                if departure
                    || self.assembly.departures.get(&order.outbound) != Some(&track)
                    || self.testing(order.outbound)
                    || self.assembling(order.outbound)
                {
                    return Err(YardFault::InvalidState);
                }
            }
            if !matches!(
                spec.role,
                TrackRole::Bowl | TrackRole::Staging | TrackRole::Departure
            ) || track == order.to
                || !spec.access.contains(&(access.end, order.lead))
            {
                return Err(YardFault::LeadUnavailable(order.lead));
            }
            let slot = &self.tracks[self.track_slot(track)?];
            if slot.reserved_by.is_some() || self.local.owns(track) {
                return Err(YardFault::MissingClaim(track));
            }
            let keys = self
                .assembly
                .cuts
                .get(&cut)
                .ok_or(YardFault::InvalidOrder(cut))?;
            if cut_order(keys) != access.expected_order {
                return Err(YardFault::InvalidOrder(cut));
            }
            let (a, b, mm) = take.entry(track).or_insert((0usize, 0usize, 0u64));
            let remaining = slot
                .cars
                .get(
                    *a..slot
                        .cars
                        .len()
                        .checked_sub(*b)
                        .ok_or(YardFault::InvalidOrder(cut))?,
                )
                .filter(|s| s.len() >= keys.len())
                .ok_or(YardFault::InvalidOrder(cut))?;
            let (actual, blocking) = match access.end {
                TrackEnd::A => {
                    *a += keys.len();
                    (&remaining[..keys.len()], remaining[0])
                }
                TrackEnd::B => {
                    *b += keys.len();
                    (
                        &remaining[remaining.len() - keys.len()..],
                        remaining[remaining.len() - 1],
                    )
                }
            };
            if actual != keys {
                return Err(YardFault::BlockedCut { track, blocking });
            }
            for i in 0..keys.len() {
                let car = if access.end == TrackEnd::A {
                    keys[i]
                } else {
                    keys[keys.len() - i - 1]
                };
                let f = facts(self, input, car)?;
                if !seen.insert(car)
                    || !self.visits.contains_key(&car)
                    || f.mechanical != MechanicalDisposition::InService
                {
                    return Err(YardFault::InvalidCar { car });
                }
                if departure {
                    let block = f.block.ok_or(YardFault::InvalidCar { car })?;
                    let row = Boarding {
                        outbound: order.outbound,
                        stop: order.stop,
                        block,
                    };
                    if !self.can_board(car, row) {
                        return Err(YardFault::BoardingClosed(block));
                    }
                }
                *mm = mm
                    .checked_add(f.length_mm)
                    .ok_or(YardFault::LimitExceeded)?;
                length = length
                    .checked_add(f.length_mm)
                    .ok_or(YardFault::LimitExceeded)?;
                cars.push((car, f));
            }
        }
        self.destination(order, length)?;
        if cars.len() > usize::from(u16::MAX) {
            return Err(YardFault::LimitExceeded);
        }
        Ok(Movement { take, cars, length })
    }
}

pub(crate) fn start(
    state: &mut YardState,
    input: &dyn YardInputs,
    at: EventKey,
    ev: &YardEvent,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    let YardEvent::PullStart { to, .. } = *ev else {
        return Err(YardFault::InvalidState);
    };
    let order = state
        .assembly
        .orders
        .remove(&to)
        .ok_or(YardFault::MissingClaim(to))?;
    if &order.event() != ev {
        return Err(YardFault::MissingClaim(to));
    }
    let movement = state.movement(input, at, &order)?;
    let done = state.work.issue()?;
    state.claim_lead(order.lead, at.t, done.job)?;
    let finish = state.book(
        Activity::Trim,
        order.from.first().ok_or(YardFault::InvalidState)?.cut.0,
        at.t,
        done,
        &order.securement,
    )?;
    if state
        .work
        .outages
        .iter()
        .any(|o| o.lead == order.lead && o.from < finish && at.t < o.to)
    {
        return Err(YardFault::LeadUnavailable(order.lead));
    }
    if state.track_spec(order.to)?.role == TrackRole::Departure
        || state
            .assembly
            .departures
            .get(&order.outbound)
            .is_some_and(|t| movement.take.contains_key(t))
    {
        state.invalidate_release(order.outbound);
    }
    // Cars are in the performing job's custody until AssembleDone. A paused
    // job cannot make them accessible at both ends or at two tracks.
    for (&track, &(a, b, mm)) in &movement.take {
        let i = state.track_slot(track)?;
        let departure = state.track_spec(track)?.role == TrackRole::Departure;
        let src = &state.tracks[i].cars;
        let moving: Vec<_> = src[..a]
            .iter()
            .chain(&src[src.len() - b..])
            .copied()
            .collect();
        for car in moving {
            if departure {
                state
                    .visits
                    .get_mut(&car)
                    .ok_or(YardFault::InvalidCar { car })?
                    .through(Stage::AwaitDeparture, at.t)?;
            } else {
                state.wait_in_bowl(car, at.t, order.wait_cause.clone())?;
            }
        }
        let src = &mut state.tracks[i];
        src.cars.truncate(src.cars.len() - b);
        src.cars.drain(..a);
        src.used_mm = src.used_mm.checked_sub(mm).ok_or(YardFault::InvalidState)?;
        src.write(out)?;
        if departure && src.cars.is_empty() {
            state.assembly.departures.remove(&order.outbound);
        }
    }
    state.begin(done, None, Some(order.grant), out)?;
    out.schedule.push((
        finish,
        Phase::Yard,
        at.target,
        YardEvent::AssembleDone {
            outbound: order.outbound,
            done,
        },
    ));
    state.assembly.running.insert(
        done,
        Pull {
            order,
            movement,
            start: at.t,
            finish,
        },
    );
    Ok(())
}

pub(crate) fn finish(
    state: &mut YardState,
    input: &dyn YardInputs,
    at: EventKey,
    outbound: ServiceRun,
    done: JobToken,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    let pull = state
        .assembly
        .running
        .remove(&done)
        .filter(|p| p.order.outbound == outbound)
        .ok_or(YardFault::UnissuedToken { token: done })?;
    if pull.finish != at.t {
        return Err(YardFault::InvalidTiming);
    }
    let order = pull.order;
    let dst = state.destination(&order, pull.movement.length)?;
    if !state.owns_lead(order.lead, done.job)
        || !state.jobs.iter().any(|j| {
            j.job == done.job && j.revision == done.revision && j.claims.as_slice() == [order.grant]
        })
    {
        return Err(YardFault::MissingClaim(order.to));
    }
    let mut keys = Vec::new();
    for (car, original) in pull.movement.cars {
        if facts(state, input, car)? != original {
            return Err(YardFault::InvalidCar { car });
        }
        state
            .visits
            .get_mut(&car)
            .ok_or(YardFault::InvalidCar { car })?
            .through(Stage::Assemble, at.t)?;
        keys.push(car);
        out.cars.push((car, CarMove::ToTrack(order.to)));
    }
    if order.enter == TrackEnd::A {
        keys.reverse();
    }
    let spec = state.track_spec(order.to)?;
    let clear = spec.clear_mm;
    if spec.role == TrackRole::Departure {
        state.assembly.departures.insert(outbound, order.to);
    }
    state.tracks[dst].insert(order.enter, &keys, pull.movement.length, clear)?;
    state.tracks[dst].reserved_by = None;
    state.tracks[dst].write(out)?;
    state
        .work
        .retire(done, YardEventKind::AssembleDone, false)?;
    state.work.credit(WorkCredit {
        token: done,
        at,
        service: elapsed(pull.start, at.t)?,
        moves: u16::try_from(order.from.len()).map_err(|_| YardFault::LimitExceeded)?,
        securement: order.securement,
    });
    state.end_job(done, Some(at.t), out)?;
    out.obs.push(YardObs::Assembled { outbound, done });
    Ok(())
}

#[cfg(test)]
mod tests;
