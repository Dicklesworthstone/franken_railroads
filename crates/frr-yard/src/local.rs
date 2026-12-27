//! A checked local plan is projected onto its service steps in witness order.
//! Motive power, geometry, protection and reservations belong to the maneuver
//! checker and the kernel's recheck. A free siding alone never starts a job.
use super::*;
use crate::work::{add, elapsed, facts};
use std::collections::{BTreeMap, BTreeSet};

mod admission;
mod placement;

pub use admission::{AdmittedLocal, IndustryCall, LocalRequest};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobKind {
    Hump,
    Trim,
    Switch,
    Industry,
    Transfer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShiftSpec {
    pub shift: u8,
    pub start: WeekTime,
    pub len: Tick,
    pub days: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct YardJob {
    pub id: JobId,
    pub kind: JobKind,
    pub engine: EntityKey,
    pub assignment: AssignmentRef,
    pub shift: ShiftSpec,
    pub leads: Vec<LeadId>,
}

const DAY: i64 = 86_400_000;
const WEEK: i64 = 7 * DAY;

fn within(window: (WeekTime, WeekTime), t: i64) -> bool {
    let start = i64::from(window.0.get());
    let end = i64::from(window.1.get());
    (t - start).rem_euclid(WEEK) < (end - start).rem_euclid(WEEK)
}

impl ShiftSpec {
    fn remaining(self, at: WeekTime, service: &LocalService) -> Result<i64, YardFault> {
        let now = i64::from(at.get());
        let since = (now - i64::from(self.start.get())).rem_euclid(DAY);
        // A shift which straddles midnight belongs to its starting day.
        let day = (now - since).div_euclid(DAY).rem_euclid(7);
        let on_duty =
            (i64::from(service.on_duty.get()) - i64::from(self.start.get())).rem_euclid(DAY);
        if self.shift >= 3
            || self.days >= 128
            || !(1..=DAY).contains(&self.len.get())
            || (self.days & (1 << day)) == 0
            || (service.days.get() & (1 << day)) == 0
            || since < on_duty
            || since >= self.len.get()
        {
            return Err(YardFault::InvalidTiming);
        }
        Ok(self.len.get() - since)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Action {
    kind: YardEventKind,
    car: EntityKey,
    customer: ShipperSiteId,
    track: TrackId,
    step: u16,
    window: ServiceWindowId,
    interswitch: Option<CarPhaseKind>,
    // Insertion into the physical A-to-B order proved by the cut transfer.
    insert_at: Option<usize>,
    start: Tick,
    finish: Tick,
}

impl Action {
    fn event(&self, done: JobToken) -> Result<YardEvent, YardFault> {
        let Self {
            car,
            customer,
            step,
            ..
        } = *self;
        match self.kind {
            YardEventKind::Spot => Ok(YardEvent::Spot {
                car,
                customer,
                step,
                done,
            }),
            YardEventKind::Pull => Ok(YardEvent::Pull {
                car,
                customer,
                step,
                done,
            }),
            _ => Err(YardFault::InvalidState),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Order {
    job: YardJob,
    service: LocalService,
    work_track: TrackId,
    formation: Vec<EntityKey>,
    depart: Tick,
    ready: Tick,
    return_at: Tick,
    local_time: WeekTime,
    actions: Vec<Action>,
    issued: Option<JobToken>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct Locals {
    plans: BTreeMap<LocalWorkPlanRef, Order>,
    departed: BTreeMap<JobId, LocalWorkPlanRef>,
    attempts: BTreeMap<(EntityKey, ServiceWindowId), YardObs>,
    released: BTreeMap<EntityKey, (TrackId, Tick)>,
    placement: placement::Placements,
}

impl Locals {
    pub(crate) fn owns(&self, t: TrackId) -> bool {
        self.plans
            .values()
            .any(|p| p.issued.is_some() && p.work_track == t)
    }
}

impl YardState {
    pub fn job_plan(&self, id: JobId) -> Option<LocalWorkPlanRef> {
        self.local.departed.get(&id).copied()
    }
    pub fn industry_attempt(&self, car: EntityKey, window: ServiceWindowId) -> Option<&YardObs> {
        self.local.attempts.get(&(car, window))
    }

    /// Bind an admitted projection to the real local formation and the
    /// caller's dated local time. Customer tracks have physical inventory but
    /// are not new bowl tracks or implicit receiving reservations.
    fn prepare_local(
        &mut self,
        plan: LocalWorkPlanRef,
        job: YardJob,
        service: LocalService,
        work_track: TrackId,
        departure: (Tick, WeekTime),
    ) -> Result<YardEvent, YardFault> {
        let (depart, local_time) = departure;
        job.shift.remaining(local_time, &service)?;
        let spec = self.track_spec(work_track)?;
        let slot = &self.tracks[self.track_slot(work_track)?];
        if self.local.plans.contains_key(&plan)
            || !matches!(job.kind, JobKind::Industry | JobKind::Switch)
            || job.engine.kind().code() != 7
            || job.assignment != service.assignment
            || self.spec != service.home
            || service.max_cars == 0
            || service.stops.is_empty()
            || slot.cars.len() > usize::from(service.max_cars)
            || !matches!(
                spec.role,
                TrackRole::Bowl | TrackRole::Staging | TrackRole::Interchange
            )
            || job.leads.is_empty()
            || job.leads.iter().collect::<BTreeSet<_>>().len() != job.leads.len()
            || !spec.access.iter().any(|(_, l)| job.leads.contains(l))
        {
            return Err(YardFault::UnresolvedPlan(plan));
        }
        for &lead in &job.leads {
            self.lead_spec(lead)?;
        }
        let formation = slot.cars.clone();
        let mut seen = BTreeSet::new();
        let mut sites = BTreeSet::new();
        let mut new = Vec::new();
        for stop in &service.stops {
            if stop.tracks.is_empty()
                || stop.capacity_mm == 0
                || !sites.insert(stop.customer)
                || stop.switch_time.values().first().is_none_or(|&v| v <= 0)
                || stop.window.0 == stop.window.1
            {
                return Err(YardFault::UnresolvedPlan(plan));
            }
            for old in self.local.plans.values().flat_map(|p| &p.service.stops) {
                if old.customer == stop.customer
                    && (old.tracks != stop.tracks || old.capacity_mm != stop.capacity_mm)
                    || old.customer != stop.customer
                        && stop.tracks.iter().any(|t| old.tracks.contains(t))
                {
                    return Err(YardFault::UnresolvedPlan(plan));
                }
            }
            for &track in &stop.tracks {
                if self.layout.tracks().any(|t| t.id == track) || !seen.insert(track) {
                    return Err(YardFault::InvalidState);
                }
                match self.track_slot(track) {
                    Ok(_) => (),
                    Err(YardFault::UnknownTrack(_)) => new.push(TrackState {
                        track,
                        cars: vec![],
                        used_mm: 0,
                        reserved_by: None,
                    }),
                    Err(e) => return Err(e),
                }
            }
        }
        let id = job.id;
        self.work.reserve_local(id)?;
        self.tracks.extend(new);
        self.local.plans.insert(
            plan,
            Order {
                job,
                service,
                work_track,
                formation,
                depart,
                ready: depart,
                return_at: depart,
                local_time,
                actions: Vec::new(),
                issued: None,
            },
        );
        Ok(YardEvent::LocalDepart { job: id, plan })
    }

    /// Project a checked Spot or Pull onto one car. Several cars can belong
    /// to the same witness step. The independent token step orders the cars.
    fn industry_step(
        &mut self,
        plan: LocalWorkPlanRef,
        step: u16,
        action: YardEventKind,
        car: EntityKey,
        stop: (ShipperSiteId, TrackId),
        window: ServiceWindowId,
    ) -> Result<(), YardFault> {
        let invalid = YardFault::InvalidStep { plan, step };
        let (customer, track) = stop;
        if self.local.attempts.contains_key(&(car, window)) {
            return Err(invalid);
        }
        let p = self
            .local
            .plans
            .get_mut(&plan)
            .ok_or(YardFault::UnresolvedPlan(plan))?;
        if self.local.departed.contains_key(&p.job.id)
            || !self.visits.contains_key(&car)
            || !matches!(action, YardEventKind::Spot | YardEventKind::Pull)
            || p.actions.len() >= usize::from(u16::MAX)
            || p.actions.iter().any(|a| a.car == car && a.window == window)
            || p.actions.last().is_some_and(|a| {
                a.step > step
                    || (a.step == step
                        && (a.kind != action || a.track != track || a.customer != customer))
            })
        {
            return Err(invalid);
        }
        let stop = p
            .service
            .stops
            .iter()
            .find(|s| s.customer == customer && s.tracks.contains(&track))
            .ok_or(invalid)?;
        let start = p.actions.last().map_or(p.ready, |a| a.finish.max(p.ready));
        let duration = self
            .law
            .switch_duration(self.spec, car, window, &stop.switch_time)?;
        let finish = add(start, duration)?;
        let local = i64::from(p.local_time.get());
        let begin = start
            .checked_sub(p.depart)
            .map_err(|_| YardFault::InvalidTiming)?;
        let end = finish
            .checked_sub(p.depart)
            .map_err(|_| YardFault::InvalidTiming)?;
        if end > p.job.shift.remaining(p.local_time, &p.service)?
            || !within(stop.window, local + begin)
            || !within(stop.window, local + end - 1)
        {
            return Err(YardFault::InvalidTiming);
        }
        p.actions.push(Action {
            kind: action,
            car,
            customer,
            track,
            step,
            window,
            interswitch: None,
            insert_at: None,
            start,
            finish,
        });
        Ok(())
    }

    /// Rule Book supplies applicability. A released empty receives the same
    /// physical service, work credit and window result as a loaded car.
    pub fn interswitch_leg(
        &mut self,
        plan: LocalWorkPlanRef,
        car: EntityKey,
        window: ServiceWindowId,
        leg: CarPhaseKind,
    ) -> Result<(), YardFault> {
        let p = self
            .local
            .plans
            .get_mut(&plan)
            .ok_or(YardFault::UnresolvedPlan(plan))?;
        let a = p
            .actions
            .iter_mut()
            .find(|a| a.car == car && a.window == window)
            .ok_or(YardFault::InvalidCar { car })?;
        if self.local.departed.contains_key(&p.job.id)
            || a.interswitch.is_some()
            || !matches!(
                leg,
                CarPhaseKind::ReleasedLoaded
                    | CarPhaseKind::ReleasedEmpty
                    | CarPhaseKind::EmptyAssigned
                    | CarPhaseKind::EmptyInTransit
            )
        {
            return Err(YardFault::InvalidStep { plan, step: a.step });
        }
        a.interswitch = Some(leg);
        Ok(())
    }

    pub fn release_customer_car(
        &mut self,
        car: EntityKey,
        track: TrackId,
        at: Tick,
    ) -> Result<(), YardFault> {
        if !self.tracks[self.track_slot(track)?].cars.contains(&car)
            || !self
                .local
                .plans
                .values()
                .any(|p| p.service.stops.iter().any(|s| s.tracks.contains(&track)))
            || self.dwell(car).is_none_or(|v| v.depart > at)
            || self.local.released.contains_key(&car)
        {
            return Err(YardFault::InvalidCar { car });
        }
        self.local.released.insert(car, (track, at));
        Ok(())
    }
}

fn schedule(
    action: &Action,
    token: JobToken,
    at: EventKey,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    // Moves and coupling between industry actions take paid time.
    if action.start < at.t || action.finish <= action.start {
        return Err(YardFault::InvalidTiming);
    }
    out.schedule
        .push((action.finish, Phase::Yard, at.target, action.event(token)?));
    Ok(())
}

pub(crate) fn depart(
    state: &mut YardState,
    input: &dyn YardInputs,
    at: EventKey,
    job: JobId,
    plan: LocalWorkPlanRef,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    let unresolved = YardFault::UnresolvedPlan(plan);
    if input.checked_local_plan(job) != Some(plan) || state.local.departed.contains_key(&job) {
        return Err(unresolved);
    }
    let mut p = state.local.plans.remove(&plan).ok_or(unresolved.clone())?;
    let first = p.actions.first().ok_or(unresolved.clone())?;
    if p.job.id != job
        || state.local.plans.values().any(|other| {
            (other.issued.is_some()
                || (other.return_at > at.t && state.local.departed.contains_key(&other.job.id)))
                && (other.job.engine == p.job.engine
                    || other.job.assignment == p.job.assignment
                    || other.work_track == p.work_track)
        })
    {
        return Err(unresolved);
    }
    if at.t != p.depart || state.servers.iter().any(|s| s.shift != p.job.shift.shift) {
        return Err(YardFault::InvalidTiming);
    }
    let slot = &state.tracks[state.track_slot(p.work_track)?];
    if slot.reserved_by.is_some()
        || slot.cars != p.formation
        || state.local.owns(p.work_track)
        || state.sort_destination(p.work_track)
    {
        return Err(YardFault::MissingClaim(p.work_track));
    }
    for &car in &slot.cars {
        facts(state, input, car)?;
    }
    let end = p.actions.last().ok_or(unresolved)?.finish.max(p.return_at);
    for &lead in &p.job.leads {
        if state
            .work
            .outages
            .iter()
            .any(|o| o.lead == lead && o.from < end && at.t < o.to)
        {
            return Err(YardFault::LeadUnavailable(lead));
        }
        state.claim_lead(lead, at.t, job)?;
    }
    let token = JobToken {
        job,
        revision: 0,
        step: 0,
    };
    state.begin(token, None, None, out)?;
    schedule(first, token, at, out)?;
    p.issued = Some(token);
    state.local.departed.insert(job, plan);
    state.local.plans.insert(plan, p);
    out.obs.push(YardObs::LocalStarted { job, plan });
    Ok(())
}

pub(crate) fn finish(
    state: &mut YardState,
    input: &dyn YardInputs,
    at: EventKey,
    ev: &YardEvent,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    let done = match *ev {
        YardEvent::Spot { done, .. } | YardEvent::Pull { done, .. } => done,
        _ => return Err(YardFault::InvalidState),
    };
    let bad = YardFault::UnissuedToken { token: done };
    let plan = state.job_plan(done.job).ok_or(bad.clone())?;
    let mut p = state
        .local
        .plans
        .remove(&plan)
        .filter(|p| p.issued == Some(done))
        .ok_or(bad.clone())?;
    let i = usize::from(done.step);
    let a = p.actions.get(i).ok_or(bad)?;
    if input.checked_local_plan(done.job) != Some(plan) {
        return Err(YardFault::UnresolvedPlan(plan));
    }
    if &a.event(done)? != ev {
        return Err(YardFault::InvalidStep { plan, step: a.step });
    }
    if a.finish != at.t {
        return Err(YardFault::InvalidTiming);
    }
    if !p
        .job
        .leads
        .iter()
        .all(|&lead| state.owns_lead(lead, done.job))
        || state.local.attempts.contains_key(&(a.car, a.window))
        || !state
            .jobs
            .iter()
            .any(|j| j.job == done.job && j.revision == done.revision)
    {
        return Err(YardFault::InvalidState);
    }
    let held = placement::perform(state, input, &p, a, out)?;
    let outcome = YardObs::IndustryAttempt {
        at,
        plan,
        step: a.step,
        done,
        action: a.kind,
        car: a.car,
        customer: a.customer,
        attempt: a.window,
        track: a.track,
        held: held.clone(),
        interswitch: a.interswitch.clone(),
    };
    state
        .local
        .attempts
        .insert((a.car, a.window), outcome.clone());
    out.obs.push(outcome);
    state.work.retire(done, ev.kind(), false)?;
    state.work.credit(WorkCredit {
        token: done,
        at,
        service: elapsed(a.start, a.finish)?,
        moves: u16::from(held.is_none()),
        securement: vec![],
    });
    if let Some(next) = p.actions.get(i + 1) {
        let token = JobToken {
            step: done.step.checked_add(1).ok_or(YardFault::LimitExceeded)?,
            ..done
        };
        p.issued = Some(token);
        out.state.writes.push(YardWrite::Job {
            job: done.job,
            token: Some(token),
        });
        schedule(next, token, at, out)?;
    } else {
        p.issued = None;
        state.end_job(done, None, out)?;
        if p.return_at > at.t {
            state.work.hold_for_return(&p.job.leads, p.return_at);
        }
    }
    state.local.plans.insert(plan, p);
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests;
