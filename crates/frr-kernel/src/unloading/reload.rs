//! One local backhaul at a released customer spot. The facility keeps its
//! scheduler, spot counters, evidence and the complete physical roster.
use super::*;

/// Only the allocator supplies the new assignment. The facility independently
/// checks its source, released car, release key, site and external custody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReloadJob {
    pub source: ContentHash,
    pub assignment: ContentHash,
    pub car: EntityKey,
    pub site: ShipperSiteId,
    pub custodian: RailroadId,
    pub release: EventKey,
    pub decision: EventKey,
    pub placed_at: Tick,
    pub ready_at: Tick,
    pub payload: Kg,
}

impl ReloadJob {
    fn binding(&self, prefix: ContentHash) -> ContentHash {
        let mut bytes = b"frr-kernel/customer-reload/v1\0".to_vec();
        bytes.extend_from_slice(prefix.as_bytes());
        bytes.extend_from_slice(self.source.as_bytes());
        bytes.extend_from_slice(self.assignment.as_bytes());
        bytes.extend_from_slice(&self.car.to_bytes());
        bytes.extend_from_slice(&self.site.to_bytes());
        bytes.extend_from_slice(&self.custodian.to_bytes());
        bytes.extend_from_slice(&self.release.to_bytes());
        bytes.extend_from_slice(&self.decision.to_bytes());
        bytes.extend_from_slice(&self.placed_at.to_bytes());
        bytes.extend_from_slice(&self.ready_at.to_bytes());
        bytes.extend_from_slice(&self.payload.get().to_be_bytes());
        ContentHash::hash(&bytes)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Reload {
    pub job: ReloadJob,
    pub binding: ContentHash,
    pub placed: Option<EventKey>,
    pub completed: Option<EventKey>,
}

impl UnloadingReplay {
    /// Append exactly one job after physical unloading has drained. Future
    /// release messages for other cars may still be in the same event queue.
    /// Failed admission consumes neither space nor scheduler sequence numbers.
    pub fn schedule_reload(&mut self, job: ReloadJob) -> Result<(), UnloadingError> {
        let refusal = |reason| UnloadingError::InvalidReload {
            car: job.car,
            reason,
        };
        if self.reload.is_some() {
            return Err(refusal("release already assigned"));
        }
        if job.source != self.binding {
            return Err(refusal("wrong facility source"));
        }
        if job.assignment == ContentHash::from_bytes([0; 32]) {
            return Err(refusal("missing assignment"));
        }
        let &index = self
            .by_car
            .get(&job.car)
            .ok_or_else(|| refusal("unknown delivery"))?;
        let row = self.work[index];
        if row.job.site != job.site {
            return Err(UnloadingError::WrongSite {
                car: job.car,
                site: job.site,
            });
        }
        if row.custodian != job.custodian {
            return Err(UnloadingError::CustodyChanged(job.car));
        }
        if self.progress[index].reported != Some(job.release) || job.release >= job.decision {
            return Err(refusal("release not delivered to this decision"));
        }
        if job.decision.phase != Phase::Decision
            || self
                .scheduler
                .frontier()
                .last()
                .is_some_and(|key| key >= job.decision)
            || self.next_event().is_some_and(|key| key <= job.decision)
        {
            return Err(refusal("decision does not match the delivered prefix"));
        }
        if job.placed_at <= job.decision.t || job.ready_at <= job.placed_at {
            return Err(refusal("loading must follow assignment with positive work"));
        }
        let pool = &self.pools[row.pool];
        if self.completions.len() != self.work.len() || pool.busy[usize::from(row.spot)].is_some() {
            return Err(refusal("prior facility work still owns a spot"));
        }
        self.roster
            .checked_reload(job.car, job.custodian, job.payload)?;
        let binding = job.binding(self.checkpoint().digest());
        let index = u32::try_from(index).map_err(|_| UnloadingError::Overflow)?;
        let requests = [
            (job.placed_at, wire::Event::ReloadPlace(index, binding)),
            (job.ready_at, wire::Event::ReloadFinish(index, binding)),
        ]
        .map(|(at, payload)| Request {
            at,
            phase: Phase::Yard,
            target: pool.target,
            payload,
        });
        self.scheduler.enqueue_after(
            self.scheduler.frontier(),
            pool.target,
            job.decision,
            requests.into(),
        )?;
        self.reload = Some(Reload {
            job,
            binding,
            placed: None,
            completed: None,
        });
        Ok(())
    }

    /// Only committed keys are observable, including while the spot is busy.
    pub fn reload_placement(&self) -> Option<EventKey> {
        self.reload.and_then(|r| r.placed)
    }

    pub fn reload_completion(&self) -> Option<EventKey> {
        self.reload.and_then(|r| r.completed)
    }

    /// Re-admit the assignment on its exact delivered prefix. Both queued and
    /// committed loading events carry the binding, even before spot placement.
    pub fn restore_with_reload(
        source: &MovementReplay,
        sites: Vec<UnloadingSite>,
        jobs: Vec<UnloadingJob>,
        job: ReloadJob,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, UnloadingError> {
        let mut replay = Self::new(source, sites, jobs)?;
        while replay.next_event().is_some_and(|key| key < job.decision) {
            replay.step()?;
        }
        replay.schedule_reload(job)?;
        replay.restore_prefix(bytes, digest)
    }

    /// Transfer the same fleet to the next movement stage exactly once.
    /// Other vehicles, their locations and prior consists stay intact.
    pub fn into_reloaded_roster(self) -> Result<EntityRoster, UnloadingError> {
        if self.reload_completion().is_none() || self.scheduler.pending_len() != 0 {
            return Err(UnloadingError::SourcePending);
        }
        self.roster.verify()?;
        Ok(self.roster)
    }

    /// Continue with released empties and still-loaded cars belonging to
    /// later trains. A pending release or a committed reload cannot be
    /// silently discarded by taking the empty-only handoff.
    pub fn into_released_roster(self) -> Result<EntityRoster, UnloadingError> {
        if self.reload.is_some()
            || self.scheduler.pending_len() != 0
            || self.releases().len() != self.work.len()
        {
            return Err(UnloadingError::SourcePending);
        }
        self.roster.verify()?;
        Ok(self.roster)
    }
}
