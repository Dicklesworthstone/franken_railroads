//! Dated classification. No car moves until the matching completion commits.
use super::*;
use crate::work::facts;
use frr_core::{key::EntityKindRegistry, quantity::DurationMs};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

mod sequence;

/// Additional observation points come from the kernel's labor, restriction,
/// and resource calendars. Dated assignments, bookings and outages are implicit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortOrder {
    pub train: EntityKey,
    pub cut: CutId,
    pub lead: LeadId,
    pub from: TrackEnd,
    pub overflow: Option<(TrackId, TrackEnd)>,
    pub observe: Vec<Tick>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverflowCause {
    Unassigned,
    InsufficientLength(TrackId),
    Reserved(TrackId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Placement {
    car: EntityKey,
    track: TrackId,
    end: TrackEnd,
    service: DurationMs,
    modeled: Tick,
    facts: CarFacts,
    overflow: Option<OverflowCause>,
    full: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Push {
    order: SortOrder,
    source: TrackId,
    placements: Vec<Placement>,
    batch: SubcutBatch,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct Sorting {
    plan: Option<Arc<BlockToTrackPlan>>,
    orders: BTreeMap<CutId, SortOrder>,
    running: BTreeMap<CutId, Push>,
    signals: Vec<(Tick, YardEvent, Option<OverflowCause>)>,
}

impl YardState {
    /// Attach the already resolved dated plan to this snapshot. Never
    /// substitute a different version or an inaccessible lead.
    pub fn install_plan(&mut self, plan: BlockToTrackPlan) -> Result<(), YardFault> {
        if plan.version != self.plan.version
            || self.plan != self.layout.plan
            || self.sorting.plan.is_some()
        {
            return Err(YardFault::InvalidState);
        }
        for row in &plan.assign {
            let track = self.track_spec(row.track)?;
            if !track.access.contains(&(row.access, row.lead))
                || (row.purpose == AssignmentPurpose::Classify && track.role != TrackRole::Bowl)
            {
                return Err(YardFault::InvalidState);
            }
        }
        self.sorting.plan = Some(Arc::new(plan));
        Ok(())
    }

    /// Resolve the job's consist from the inspected train. The push sequence
    /// follows physical access at the named end, not a caller-supplied car list.
    pub fn plan_sort(&mut self, order: SortOrder) -> Result<YardEvent, YardFault> {
        let cut = order.cut;
        let kinds = EntityKindRegistry::built_in().map_err(|_| YardFault::InvalidState)?;
        if cut.0.kind() != kinds.kind(5).map_err(|_| YardFault::InvalidState)?
            || self.sorting.orders.contains_key(&cut)
            || self.sorting.running.contains_key(&cut)
            || self.sorting.orders.values().any(|o| o.train == order.train)
            || !self
                .queue(&Stage::AwaitSort)
                .is_some_and(|q| q.contains(&QueueItem::Train(order.train)))
        {
            return Err(YardFault::InvalidOrder(cut));
        }
        self.sorting.orders.insert(cut, order);
        Ok(YardEvent::SortStart { cut })
    }

    pub(crate) fn sort_destination(&self, track: TrackId) -> bool {
        self.sorting.running.values().any(|p| {
            p.placements[usize::from(p.batch.next)..]
                .iter()
                .any(|x| x.track == track)
        })
    }

    /// Interrupt only the uncommitted suffix. The old event stays in the
    /// calendar and will be disposed privately, even after restoring this fork.
    pub fn interrupt_sort(
        &self,
        at: EventKey,
        cut: CutId,
    ) -> Result<(Self, YardOutputs), YardFault> {
        self.check_phase(at)?;
        let mut next = self.clone();
        let push = next
            .sorting
            .running
            .remove(&cut)
            .ok_or(YardFault::InvalidOrder(cut))?;
        let (finish, event) = push.event()?;
        if at.t > finish {
            return Err(YardFault::InvalidTiming);
        }
        let mut out = YardOutputs::default();
        let done = push.batch.token;
        next.work.retire(done, event.kind(), true)?;
        next.end_job(done, None, &mut out)?;
        for p in &push.placements[usize::from(push.batch.next)..] {
            next.visits
                .get_mut(&p.car)
                .ok_or(YardFault::InvalidState)?
                .through(Stage::Sort, at.t)?;
        }
        next.edit_queue(Stage::AwaitSort, &mut out, |q| {
            q.push_back(QueueItem::Train(push.order.train));
            Ok(())
        })?;
        Ok((next, out))
    }
}

impl Push {
    fn slice(&self) -> Result<&[Placement], YardFault> {
        let (last, _) = self
            .batch
            .commit_points
            .get(usize::from(self.batch.token.step))
            .ok_or(YardFault::InvalidState)?;
        self.placements
            .get(usize::from(self.batch.next)..=usize::from(*last))
            .filter(|s| !s.is_empty())
            .ok_or(YardFault::InvalidState)
    }

    fn event(&self) -> Result<(Tick, YardEvent), YardFault> {
        let done = self.batch.token;
        let cut = self.order.cut;
        let slice = self.slice()?;
        let finish = slice.last().ok_or(YardFault::InvalidState)?.modeled;
        let placed = slice.iter().map(|p| (p.car, p.track));
        Ok((
            finish,
            if usize::from(done.step) + 1 == self.batch.commit_points.len() {
                YardEvent::SortDone {
                    cut,
                    done,
                    placed: placed.collect(),
                }
            } else {
                YardEvent::SubcutDone {
                    cut,
                    done,
                    placed: placed.collect(),
                }
            },
        ))
    }

    fn schedule(&self, at: EventKey, out: &mut YardOutputs) -> Result<(), YardFault> {
        let (when, event) = self.event()?;
        if when <= at.t {
            return Err(YardFault::InvalidTiming);
        }
        out.schedule.push((when, Phase::Yard, at.target, event));
        Ok(())
    }
}

pub(crate) fn start(
    state: &mut YardState,
    input: &dyn YardInputs,
    at: EventKey,
    cut: CutId,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    let order = state
        .sorting
        .orders
        .remove(&cut)
        .ok_or(YardFault::InvalidOrder(cut))?;
    let train = order.train;
    let arrival = state
        .received
        .get(&train)
        .ok_or(YardFault::InvalidConsist { train })?;
    let source = arrival.track;
    let mut cars = arrival.cars.clone();
    if cars.is_empty()
        || state.tracks[state.track_slot(source)?].cars != cars
        || !state
            .track_spec(source)?
            .access
            .contains(&(order.from, order.lead))
    {
        return Err(YardFault::InvalidOrder(cut));
    }
    if order.from == TrackEnd::B {
        cars.reverse();
    }
    let capacity = match state.layout.sort {
        SortSpec::Hump { push_engines, .. } => push_engines,
        SortSpec::Flat { leads, .. } => leads,
    };
    if state.sorting.running.len() >= usize::from(capacity) {
        return Err(YardFault::LeadUnavailable(order.lead));
    }
    let token = JobToken {
        job: JobId(cut.0.raw()),
        revision: state.next_visit(cut.0)?,
        step: 0,
    };
    state.claim_lead(order.lead, at.t, token.job)?;
    let (placements, batch) = sequence::compile(state, input, &order, at.t, &cars, token)?;
    if placements
        .iter()
        .any(|p| state.sort_destination(p.track) || state.local.owns(p.track))
    {
        return Err(YardFault::InvalidState);
    }
    let push = Push {
        order,
        source,
        placements,
        batch,
    };
    for car in cars {
        state
            .visits
            .get_mut(&car)
            .ok_or(YardFault::InvalidCar { car })?
            .through(Stage::AwaitSort, at.t)?;
    }
    state.edit_queue(Stage::AwaitSort, out, |q| {
        let i = q
            .iter()
            .position(|e| *e == QueueItem::Train(train))
            .ok_or(YardFault::InvalidState)?;
        q.remove(i);
        Ok(())
    })?;
    state.begin(token, Some(push.batch.clone()), None, out)?;
    push.schedule(at, out)?;
    state.sorting.running.insert(cut, push);
    Ok(())
}

fn notify(
    state: &mut YardState,
    at: EventKey,
    event: YardEvent,
    cause: Option<OverflowCause>,
    out: &mut YardOutputs,
) {
    state.sorting.signals.push((at.t, event.clone(), cause));
    out.schedule.push((at.t, Phase::Yard, at.target, event));
}

pub(crate) fn signal(
    state: &mut YardState,
    at: EventKey,
    ev: &YardEvent,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    let i = state
        .sorting
        .signals
        .iter()
        .position(|(t, e, _)| *t == at.t && e == ev)
        .ok_or(YardFault::InvalidState)?;
    let (_, event, cause) = state.sorting.signals.remove(i);
    out.obs.push(match (event, cause) {
        (YardEvent::TrackFull { track }, None) => YardObs::TrackFull { track },
        (YardEvent::Overflow { car, to, rule }, Some(cause)) => YardObs::Overflowed {
            car,
            to,
            rule,
            cause,
        },
        _ => return Err(YardFault::InvalidState),
    });
    Ok(())
}

// A pull on another lead, or a grant release, can free the assigned track
// between completions. Ask for a new revision instead of committing a stale
// overflow to the event calendar or changing the issued placement in place.
fn validate_overflow(state: &YardState, p: &Placement) -> Result<(), YardFault> {
    let Some(cause) = p.overflow else {
        return Ok(());
    };
    let track = match cause {
        OverflowCause::Unassigned => return Ok(()),
        OverflowCause::Reserved(t) | OverflowCause::InsufficientLength(t) => t,
    };
    let slot = &state.tracks[state.track_slot(track)?];
    let available = state
        .track_spec(track)?
        .clear_mm
        .checked_sub(slot.used_mm)
        .ok_or(YardFault::InvalidState)?;
    match (cause, slot.reserved_by) {
        (OverflowCause::Reserved(_), Some(_)) => Ok(()),
        (OverflowCause::InsufficientLength(_), None) if available < p.facts.length_mm => Ok(()),
        _ => Err(YardFault::StaleOverflow(track)),
    }
}

fn place(
    state: &mut YardState,
    input: &dyn YardInputs,
    at: EventKey,
    p: &Placement,
    heads: &mut BTreeMap<usize, Vec<EntityKey>>,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    if facts(state, input, p.car)? != p.facts {
        return Err(YardFault::InvalidCar { car: p.car });
    }
    validate_overflow(state, p)?;
    let dest = state.track_slot(p.track)?;
    let clear = state.track_spec(p.track)?.clear_mm;
    let slot = &mut state.tracks[dest];
    if slot.reserved_by.is_some() {
        return Err(YardFault::MissingClaim(p.track));
    }
    slot.charge(p.facts.length_mm, clear)?;
    match p.end {
        TrackEnd::A => heads.entry(dest).or_default().push(p.car),
        TrackEnd::B => slot.cars.push(p.car),
    }
    if slot.used_mm == clear {
        notify(
            state,
            at,
            YardEvent::TrackFull { track: p.track },
            None,
            out,
        );
    }
    if let Some(cause) = p.overflow {
        if let OverflowCause::InsufficientLength(track) = cause {
            notify(state, at, YardEvent::TrackFull { track }, None, out);
        }
        let rule = state
            .sorting
            .plan
            .as_ref()
            .ok_or(YardFault::InvalidState)?
            .overflow;
        notify(
            state,
            at,
            YardEvent::Overflow {
                car: p.car,
                to: p.track,
                rule,
            },
            Some(cause),
            out,
        );
    }
    state
        .visits
        .get_mut(&p.car)
        .ok_or(YardFault::InvalidCar { car: p.car })?
        .through(Stage::Sort, p.modeled)?;
    // Batch commitment controls visibility. Dwell uses the actual duration of
    // the individual placement, including a wait until the common commit.
    if p.overflow.is_none() && p.facts.mechanical == MechanicalDisposition::InService {
        state.sorted_at(p.car, at, p.modeled, p.facts.block)?;
    } else if state.attempts(p.car).is_empty() {
        state.join_plan(p.car, p.modeled, None)?;
    }
    out.obs.push(YardObs::Sorted {
        car: p.car,
        track: p.track,
        modeled: p.modeled,
        committed: at,
    });
    out.cars.push((p.car, CarMove::ToTrack(p.track)));
    Ok(())
}

pub(crate) fn finish(
    state: &mut YardState,
    input: &dyn YardInputs,
    at: EventKey,
    ev: &YardEvent,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    let (cut, done) = match *ev {
        YardEvent::SubcutDone { cut, done, .. } | YardEvent::SortDone { cut, done, .. } => {
            (cut, done)
        }
        _ => return Err(YardFault::InvalidState),
    };
    let mut push = state
        .sorting
        .running
        .remove(&cut)
        .filter(|p| p.batch.token == done)
        .ok_or(YardFault::UnissuedToken { token: done })?;
    let (when, expected) = push.event()?;
    if when != at.t {
        return Err(YardFault::InvalidTiming);
    }
    if &expected != ev
        || !state.owns_lead(push.order.lead, done.job)
        || !state.jobs.iter().any(|j| {
            j.job == done.job
                && j.revision == done.revision
                && j.batch.as_ref() == Some(&push.batch)
        })
    {
        return Err(YardFault::InvalidOrder(cut));
    }
    let source = state.track_slot(push.source)?;
    let slice = push.slice()?;
    let count = slice.len();
    let mut changed = BTreeSet::from([push.source]);
    let mut service = 0u64;
    let mut length = 0u64;
    let from = push.order.from;
    let mut heads = BTreeMap::new();
    for (i, p) in slice.iter().enumerate() {
        let track = &state.tracks[source].cars;
        let index = match from {
            TrackEnd::A => i,
            TrackEnd::B => track
                .len()
                .checked_sub(i + 1)
                .ok_or(YardFault::InvalidOrder(cut))?,
        };
        if track.get(index) != Some(&p.car) {
            return Err(YardFault::InvalidOrder(cut));
        }
        service = service
            .checked_add(p.service.get())
            .ok_or(YardFault::LimitExceeded)?;
        length = length
            .checked_add(p.facts.length_mm)
            .ok_or(YardFault::LimitExceeded)?;
        place(state, input, at, p, &mut heads, out)?;
        changed.insert(p.track);
    }
    // Physical order after successive A-end arrivals is the reversed
    // prefix. Shift the standing cars only once per destination and batch.
    for (index, prefix) in heads {
        state.tracks[index]
            .cars
            .splice(..0, prefix.into_iter().rev());
    }
    let remaining = &mut state.tracks[source];
    remaining.used_mm = remaining
        .used_mm
        .checked_sub(length)
        .ok_or(YardFault::InvalidState)?;
    let start = if from == TrackEnd::A {
        0
    } else {
        remaining.cars.len() - count
    };
    remaining.cars.drain(start..start + count);
    let train = push.order.train;
    state
        .received
        .get_mut(&train)
        .ok_or(YardFault::InvalidState)?
        .cars
        .clone_from(&remaining.cars);
    for track in changed {
        state.tracks[state.track_slot(track)?].write(out)?;
    }
    state.work.retire(done, ev.kind(), false)?;
    state.work.credit(WorkCredit {
        token: done,
        at,
        service: DurationMs::new(service),
        moves: 0,
        securement: vec![],
    });
    if matches!(ev, YardEvent::SortDone { .. }) {
        if state.tracks[source].used_mm != 0 || !state.tracks[source].cars.is_empty() {
            return Err(YardFault::InvalidState);
        }
        state.received.remove(&train);
        state.end_job(done, None, out)?;
    } else {
        push.batch.next += count as u16;
        push.batch.token.step += 1;
        let job = state
            .jobs
            .iter_mut()
            .find(|j| j.job == done.job)
            .ok_or(YardFault::InvalidState)?;
        job.batch = Some(push.batch.clone());
        out.state.writes.push(YardWrite::Job {
            job: done.job,
            token: Some(push.batch.token),
        });
        push.schedule(at, out)?;
        state.sorting.running.insert(cut, push);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
