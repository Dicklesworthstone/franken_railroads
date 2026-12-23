//! A finite pool for the first loading of already supplied, external cars.
//! Work is ordered by release and car identity. A booked window does not
//! change lading. Only the committed finish can do that.
use super::{Car, ContentHash, EntityError, EntityKey, EntityRoster, Kg, RailroadId};
use crate::{
    EventKey, KernelFault, Phase, Tick,
    frontier::{Frontier, FrontierLimits},
    scheduler::{Payload, Request, Scheduler, SchedulerConfig},
};
use frr_core::{quantity::DurationMs, time::ScenarioEpoch};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug)]
pub struct LoadingBay {
    pub site: EntityKey,
    pub spots: u16,
    pub opens: Tick,
    pub epoch: ScenarioEpoch,
}

#[derive(Clone, Copy, Debug)]
pub struct LoadingJob {
    pub assignment: ContentHash,
    pub car: EntityKey,
    pub custodian: RailroadId,
    pub supplied: Tick,
    pub window: (Tick, Tick),
    pub duration: DurationMs,
    pub payload: Kg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadingResult {
    NoWindow {
        car: EntityKey,
        earliest: Tick,
    },
    Loaded {
        car: EntityKey,
        spot: u16,
        start: EventKey,
        finish: EventKey,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum LoadingError {
    Entity(EntityError),
    Kernel(KernelFault),
    InvalidJob(EntityKey),
    InvalidBay,
    Overflow,
}

impl From<KernelFault> for LoadingError {
    fn from(e: KernelFault) -> Self {
        Self::Kernel(e)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Work {
    index: u32,
    finish: bool,
}

impl Payload for Work {
    fn kind(&self) -> u8 {
        4
    }
    fn encode(&self) -> Vec<u8> {
        let mut bytes = vec![4, b'L', u8::from(self.finish)];
        bytes.extend_from_slice(&self.index.to_be_bytes());
        bytes
    }
    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        let [4, b'L', flag @ 0..=1, a, b, c, d] = *bytes else {
            return Err(KernelFault::InvalidSnapshot("loading event"));
        };
        Ok(Self {
            index: u32::from_be_bytes([a, b, c, d]),
            finish: flag == 1,
        })
    }
}

struct Visit {
    job: LoadingJob,
    spot: u16,
    loaded: Car,
    started: Option<EventKey>,
}

impl LoadingBay {
    /// The caller binds each assignment to the actual yard and release.
    /// Input errors leave the entire roster untouched. A missed window is
    /// an ordinary per-car outcome, occupying no spot and adding no lading.
    pub fn execute(
        self,
        roster: &mut EntityRoster,
        mut jobs: Vec<LoadingJob>,
    ) -> Result<Vec<LoadingResult>, LoadingError> {
        if self.spots == 0 {
            return Err(LoadingError::InvalidBay);
        }
        let release = |j: &LoadingJob| j.supplied.max(j.window.0);
        jobs.sort_by_key(|j| (release(j), j.car));
        let mut binding = b"frr-kernel/loading-bay/v1\0".to_vec();
        binding.extend_from_slice(roster.digest().as_bytes());
        binding.extend_from_slice(&self.site.to_bytes());
        binding.extend_from_slice(&self.spots.to_be_bytes());
        binding.extend_from_slice(&self.opens.to_bytes());
        let mut seen = BTreeSet::new();
        let mut free = vec![self.opens; usize::from(self.spots)];
        let mut visits = Vec::new();
        let mut requests = Vec::new();
        let mut results = Vec::new();
        for job in jobs {
            if job.window.0 >= job.window.1
                || job.duration == DurationMs::ZERO
                || job.assignment == ContentHash::from_bytes([0; 32])
                || !seen.insert(job.car)
            {
                return Err(LoadingError::InvalidJob(job.car));
            }
            let loaded = roster
                .checked_reload(job.car, job.custodian, job.payload)
                .map_err(LoadingError::Entity)?;
            binding.extend_from_slice(job.assignment.as_bytes());
            binding.extend_from_slice(&job.car.to_bytes());
            for at in [job.supplied, job.window.0, job.window.1] {
                binding.extend_from_slice(&at.to_bytes());
            }
            binding.extend_from_slice(&job.duration.get().to_be_bytes());
            binding.extend_from_slice(&job.payload.get().to_be_bytes());
            let (i, start) = free
                .iter()
                .enumerate()
                .map(|(spot, &at)| (spot, at.max(release(&job))))
                .min_by_key(|&(spot, at)| (at, spot))
                .ok_or(LoadingError::InvalidBay)?;
            let finish = start
                .checked_add(job.duration)
                .map_err(|_| LoadingError::Overflow)?;
            if start >= job.window.1 || finish > job.window.1 {
                results.push(LoadingResult::NoWindow {
                    car: job.car,
                    earliest: start,
                });
                continue;
            }
            free[i] = finish;
            let index = u32::try_from(visits.len()).map_err(|_| LoadingError::Overflow)?;
            let spot = u16::try_from(i).map_err(|_| LoadingError::Overflow)?;
            visits.push(Visit {
                job,
                loaded,
                spot,
                started: None,
            });
            // One origin, in admission order, puts the preceding completion
            // before a second start at the very same tick.
            for (at, finish) in [(start, false), (finish, true)] {
                requests.push(Request {
                    at,
                    phase: Phase::Yard,
                    target: self.site,
                    payload: Work { index, finish },
                });
            }
        }
        let config = SchedulerConfig::new(
            ContentHash::hash(&binding),
            self.epoch,
            FrontierLimits::DEFAULT,
            [],
        )?;
        let mut scheduler = Scheduler::new(config, [(self.site, roster.encode())])?;
        scheduler.enqueue(Frontier::EMPTY, self.site, requests)?;
        let mut next = roster.clone();
        let mut occupied = vec![None; usize::from(self.spots)];
        while let Some((event, &work)) = scheduler.next() {
            let visit = visits
                .get_mut(work.index as usize)
                .ok_or(KernelFault::StaleBoundary)?;
            let slot = &mut occupied[usize::from(visit.spot)];
            let car = visit.job.car;
            if work.finish {
                let start = visit.started.ok_or(KernelFault::StaleBoundary)?;
                if *slot != Some(car) || start >= event {
                    return Err(KernelFault::StaleBoundary.into());
                }
                next.reload(car, visit.job.custodian, visit.job.payload)
                    .map_err(LoadingError::Entity)?;
                if next.car(car) != Some(&visit.loaded) {
                    return Err(KernelFault::StaleBoundary.into());
                }
                *slot = None;
                results.push(LoadingResult::Loaded {
                    car,
                    spot: visit.spot,
                    start,
                    finish: event,
                });
            } else if slot.replace(car).is_some() || visit.started.replace(event).is_some() {
                return Err(KernelFault::StaleBoundary.into());
            }
            let state = next.encode();
            let mut observation = visit.job.assignment.as_bytes().to_vec();
            observation.extend_from_slice(&event.to_bytes());
            observation.extend_from_slice(&visit.spot.to_be_bytes());
            scheduler.dispatch(
                |view, txn| {
                    if view.key() != event || *view.payload() != work {
                        return Err(KernelFault::StaleBoundary);
                    }
                    txn.write(self.site, state.clone());
                    txn.observe(observation.clone());
                    Ok(())
                },
                |_, txn| {
                    if txn.writes().eq([(self.site, state.as_slice())])
                        && txn.observations() == std::slice::from_ref(&observation)
                    {
                        Ok(())
                    } else {
                        Err(KernelFault::StaleBoundary)
                    }
                },
            )?;
        }
        if occupied.iter().any(Option::is_some) || results.len() != seen.len() {
            return Err(KernelFault::StaleBoundary.into());
        }
        next.verify().map_err(LoadingError::Entity)?;
        *roster = next;
        Ok(results)
    }
}
