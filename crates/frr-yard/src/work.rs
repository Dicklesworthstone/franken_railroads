//! Shared claims, service and completion accounting for the yard phase.
use super::*;
use frr_core::{quantity::DurationMs, rng::StreamId};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Activity {
    Sort,
    Trim,
    AirTest,
}

impl Activity {
    pub(crate) fn stream(self, yard: YardId) -> StreamId {
        let family = match self {
            Self::Sort => 0x5953_0000,
            Self::Trim => 0x5954_0000,
            Self::AirTest => 0x5941_0000,
        };
        StreamId::new(family | (yard.get() & 0xffff))
    }
}

/// A known interruption in the kernel's dated lead calendar, [from, to).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeadOutage {
    pub lead: LeadId,
    pub from: Tick,
    pub to: Tick,
}

/// The kernel owns the proof for a standing cut. These are the actual work
/// quantities and charged time supplied by the performing crew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Securement {
    ApplyAndVerify { brakes: u16, time: DurationMs },
    Release { brakes: u16, time: DurationMs },
}

impl Securement {
    pub(crate) fn time(self) -> Result<DurationMs, YardFault> {
        match self {
            Self::ApplyAndVerify { brakes, time } | Self::Release { brakes, time }
                if brakes > 0 && time.get() > 0 =>
            {
                Ok(time)
            }
            _ => Err(YardFault::InvalidTiming),
        }
    }
}

/// Only a committed completion can credit service, moves or standing work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkCredit {
    pub token: JobToken,
    pub at: EventKey,
    pub service: DurationMs,
    pub moves: u16,
    pub securement: Vec<Securement>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct Work {
    counter: u64,
    local_ids: BTreeSet<JobId>,
    attempts: BTreeMap<(Activity, EntityKey), u32>,
    /// Retain only issued keys. A revision comparison alone would accept a forgery.
    retired: BTreeMap<JobToken, (YardEventKind, bool)>,
    servers: BTreeMap<(usize, usize), JobId>,
    lead_owners: BTreeMap<LeadId, JobId>,
    // The last car's service may finish before the engine clears the lead.
    return_until: BTreeMap<LeadId, Tick>,
    pub(crate) outages: Vec<LeadOutage>,
    credits: Vec<WorkCredit>,
}

impl Work {
    fn free(&self, lead: LeadId, at: Tick) -> bool {
        !self.lead_owners.contains_key(&lead)
            && self.return_until.get(&lead).is_none_or(|&end| at >= end)
    }

    pub(crate) fn hold_for_return(&mut self, leads: &[LeadId], until: Tick) {
        for &lead in leads {
            self.return_until.insert(lead, until);
        }
    }

    pub(crate) fn disposed(
        &self,
        ev: &YardEvent,
        out: &mut YardOutputs,
    ) -> Result<bool, YardFault> {
        let done = match *ev {
            YardEvent::SubcutDone { done, .. }
            | YardEvent::SortDone { done, .. }
            | YardEvent::AssembleDone { done, .. }
            | YardEvent::AirTestDone { done, .. }
            | YardEvent::Spot { done, .. }
            | YardEvent::Pull { done, .. } => done,
            _ => return Ok(false),
        };
        let Some(&(kind, superseded)) = self.retired.get(&done) else {
            return Ok(false);
        };
        if kind != ev.kind() {
            return Err(YardFault::UnissuedToken { token: done });
        }
        out.obs.push(if superseded {
            YardObs::Superseded { done }
        } else {
            YardObs::AlreadyCommitted { done }
        });
        Ok(true)
    }

    pub(crate) fn reserve_local(&mut self, id: JobId) -> Result<(), YardFault> {
        if id.0 <= self.counter || id.0 > EntityKey::MAX_SERIAL || !self.local_ids.insert(id) {
            return Err(YardFault::InvalidState);
        }
        Ok(())
    }

    pub(crate) fn issue(&mut self) -> Result<JobToken, YardFault> {
        // Train and cut keys have a nonzero kind byte. The low namespace is for
        // the yard's own consecutively allocated pull and air-test jobs.
        loop {
            self.counter = self
                .counter
                .checked_add(1)
                .filter(|n| *n <= EntityKey::MAX_SERIAL)
                .ok_or(YardFault::LimitExceeded)?;
            if !self.local_ids.remove(&JobId(self.counter)) {
                break;
            }
        }
        Ok(JobToken {
            job: JobId(self.counter),
            revision: 0,
            step: 0,
        })
    }

    pub(crate) fn ordinal(&mut self, activity: Activity, key: EntityKey) -> Result<u32, YardFault> {
        let count = self.attempts.entry((activity, key)).or_default();
        let n = *count;
        *count = n.checked_add(1).ok_or(YardFault::LimitExceeded)?;
        Ok(n)
    }

    pub(crate) fn retire(
        &mut self,
        done: JobToken,
        kind: YardEventKind,
        superseded: bool,
    ) -> Result<(), YardFault> {
        if self.retired.insert(done, (kind, superseded)).is_some() {
            return Err(YardFault::InvalidState);
        }
        Ok(())
    }

    pub(crate) fn credit(&mut self, credit: WorkCredit) {
        self.credits.push(credit);
    }
}

impl YardState {
    pub fn work_credits(&self) -> &[WorkCredit] {
        &self.work.credits
    }

    pub(crate) fn track_spec(&self, track: TrackId) -> Result<&TrackSpec, YardFault> {
        self.layout
            .tracks()
            .find(|t| t.id == track)
            .ok_or(YardFault::UnknownTrack(track))
    }

    pub(crate) fn lead_spec(&self, lead: LeadId) -> Result<&LeadSpec, YardFault> {
        self.layout
            .leads
            .iter()
            .find(|l| l.id == lead)
            .ok_or(YardFault::LeadUnavailable(lead))
    }

    pub fn add_outage(&mut self, outage: LeadOutage) -> Result<(), YardFault> {
        self.lead_spec(outage.lead)?;
        if outage.from >= outage.to {
            return Err(YardFault::InvalidTiming);
        }
        // Newly applied interruptions must first supersede affected active jobs.
        if !self.work.free(outage.lead, outage.from) {
            return Err(YardFault::LeadUnavailable(outage.lead));
        }
        self.work.outages.push(outage);
        self.work.outages.sort_by_key(|o| (o.from, o.to, o.lead));
        Ok(())
    }

    pub fn lead_available(&self, lead: LeadId, at: Tick) -> bool {
        self.lead_spec(lead).is_ok_and(|l| {
            self.lead_in_service(lead, at)
                && self.work.free(lead, at)
                && l.conflicts.iter().all(|&id| self.work.free(id, at))
        })
    }

    pub fn lead_in_service(&self, lead: LeadId, at: Tick) -> bool {
        self.lead_spec(lead).is_ok()
            && !self
                .work
                .outages
                .iter()
                .any(|o| o.lead == lead && o.from <= at && at < o.to)
    }

    pub(crate) fn claim_lead(
        &mut self,
        lead: LeadId,
        at: Tick,
        job: JobId,
    ) -> Result<(), YardFault> {
        if !self.lead_available(lead, at) {
            return Err(YardFault::LeadUnavailable(lead));
        }
        self.work.lead_owners.insert(lead, job);
        Ok(())
    }

    pub(crate) fn owns_lead(&self, lead: LeadId, job: JobId) -> bool {
        self.work.lead_owners.get(&lead) == Some(&job)
    }

    /// Trim and air-test slots stay claimed through the completion event,
    /// including earlier events at its tick. No queue-position draws.
    pub(crate) fn book(
        &mut self,
        activity: Activity,
        entity: EntityKey,
        start: Tick,
        token: JobToken,
        extra: &[Securement],
    ) -> Result<Tick, YardFault> {
        let role = match activity {
            Activity::Trim => ServerRole::Trim,
            Activity::AirTest => ServerRole::AirTest,
            Activity::Sort => return Err(YardFault::InvalidState),
        };
        let (pool, spec) = self
            .layout
            .servers
            .iter()
            .enumerate()
            .find(|(_, p)| p.role == role)
            .ok_or(YardFault::ServerUnavailable(role))?;
        let group = self
            .servers
            .get_mut(pool)
            .filter(|s| usize::from(s.pool) == pool)
            .ok_or(YardFault::InvalidState)?;
        let active = usize::from(
            *spec
                .count_by_shift
                .get(usize::from(group.shift))
                .ok_or(YardFault::InvalidState)?,
        );
        let slot = group
            .busy_until
            .get(..active)
            .ok_or(YardFault::InvalidState)?
            .iter()
            .enumerate()
            .position(|(i, &t)| t <= start && !self.work.servers.contains_key(&(pool, i)))
            .ok_or(YardFault::ServerUnavailable(role))?;
        let ordinal = self.work.ordinal(activity, entity)?;
        let duration = self
            .law
            .duration(self.spec, activity, entity, ordinal, &spec.service)?;
        let mut end = add(start, duration)?;
        for work in extra {
            end = add(end, work.time()?)?;
        }
        group.busy_until[slot] = end;
        self.work.servers.insert((pool, slot), token.job);
        Ok(end)
    }

    pub(crate) fn begin(
        &mut self,
        token: JobToken,
        batch: Option<SubcutBatch>,
        grant: Option<GrantId>,
        out: &mut YardOutputs,
    ) -> Result<(), YardFault> {
        if self
            .jobs
            .iter()
            .any(|j| j.job == token.job || grant.is_some_and(|id| j.claims.contains(&id)))
            || self.work.retired.contains_key(&token)
        {
            return Err(YardFault::InvalidState);
        }
        self.jobs.push(YardJobState {
            job: token.job,
            revision: token.revision,
            batch,
            claims: grant.into_iter().collect(),
        });
        out.state.writes.push(YardWrite::Job {
            job: token.job,
            token: Some(token),
        });
        Ok(())
    }

    pub(crate) fn end_job(
        &mut self,
        done: JobToken,
        server_end: Option<Tick>,
        out: &mut YardOutputs,
    ) -> Result<(), YardFault> {
        let index = self
            .jobs
            .iter()
            .position(|j| j.job == done.job && j.revision == done.revision)
            .ok_or(YardFault::InvalidState)?;
        if let Some(t) = server_end {
            let (&(pool, slot), _) = self
                .work
                .servers
                .iter()
                .find(|(_, owner)| **owner == done.job)
                .ok_or(YardFault::InvalidState)?;
            if self.servers.get(pool).and_then(|s| s.busy_until.get(slot)) != Some(&t) {
                return Err(YardFault::InvalidState);
            }
            self.work.servers.remove(&(pool, slot));
        }
        self.jobs.remove(index);
        self.work.lead_owners.retain(|_, owner| *owner != done.job);
        out.state.writes.push(YardWrite::Job {
            job: done.job,
            token: None,
        });
        Ok(())
    }
}

pub(crate) fn add(t: Tick, duration: DurationMs) -> Result<Tick, YardFault> {
    t.checked_add(duration)
        .map_err(|_| YardFault::InvalidTiming)
}

pub(crate) fn elapsed(start: Tick, end: Tick) -> Result<DurationMs, YardFault> {
    end.checked_sub(start)
        .ok()
        .and_then(|n| u64::try_from(n).ok())
        .map(DurationMs::new)
        .ok_or(YardFault::InvalidTiming)
}

pub(crate) fn facts(
    state: &YardState,
    input: &dyn YardInputs,
    car: EntityKey,
) -> Result<CarFacts, YardFault> {
    input
        .car(car)
        .filter(|f| f.length_mm > 0 && state.admitted_mm.get(&car) == Some(&f.length_mm))
        .ok_or(YardFault::InvalidCar { car })
}

impl TrackState {
    pub(crate) fn write(&self, out: &mut YardOutputs) -> Result<(), YardFault> {
        out.state.writes.push(YardWrite::Track {
            track: self.track,
            cars: u16::try_from(self.cars.len()).map_err(|_| YardFault::LimitExceeded)?,
            used_mm: self.used_mm,
        });
        Ok(())
    }

    pub(crate) fn charge(&mut self, mm: u64, capacity: u64) -> Result<(), YardFault> {
        let used = self
            .used_mm
            .checked_add(mm)
            .ok_or(YardFault::LimitExceeded)?;
        if used > capacity {
            return Err(YardFault::OverCapacity {
                track: self.track,
                by_mm: used - capacity,
            });
        }
        self.used_mm = used;
        Ok(())
    }

    pub(crate) fn insert(
        &mut self,
        end: TrackEnd,
        cars: &[EntityKey],
        mm: u64,
        capacity: u64,
    ) -> Result<(), YardFault> {
        self.charge(mm, capacity)?;
        match end {
            TrackEnd::A => {
                self.cars.splice(..0, cars.iter().copied());
            }
            TrackEnd::B => self.cars.extend_from_slice(cars),
        }
        Ok(())
    }
}
