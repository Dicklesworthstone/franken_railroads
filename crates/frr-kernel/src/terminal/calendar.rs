//! Append-only FIFO admission over authenticated physical arrivals.

use std::collections::BTreeMap;

use super::{TerminalCalendar, TerminalError, TerminalJob, TerminalSpec, Work};
use crate::movement::{CarArrival, MovementReplay};
use frr_core::{
    key::{EntityKey, EventKey},
    quantity::DurationMs,
    time::Tick,
};

type Arrivals = BTreeMap<(EntityKey, EntityKey), CarArrival>;

impl TerminalCalendar {
    /// Reserve a first batch using committed arrivals and fixed handling pools.
    /// Input order is immaterial: each batch is admitted in yard/FIFO order.
    pub fn new(
        source: &MovementReplay,
        mut terminals: Vec<TerminalSpec>,
        jobs: Vec<TerminalJob>,
    ) -> Result<Self, TerminalError> {
        terminals.sort_unstable_by_key(|row| row.yard);
        let mut by_yard = BTreeMap::new();
        for (index, terminal) in terminals.iter().enumerate() {
            if by_yard.insert(terminal.yard, index).is_some() {
                return Err(TerminalError::DuplicateTerminal(terminal.yard));
            }
            if terminal.servers == 0 {
                return Err(TerminalError::NoServers(terminal.yard));
            }
        }
        Self {
            epoch: source.epoch(),
            terminals,
            work: Vec::new(),
        }
        .extend(source, jobs)
    }

    /// Return a new calendar with additional reservations. Older jobs retain
    /// their global work IDs, exact arrivals, servers and reserved times. Each
    /// yard accepts only arrivals strictly after its last admitted FIFO key;
    /// a new independent yard need not follow another yard's event frontier.
    /// Failure leaves this calendar unchanged.
    pub fn extend(
        &self,
        source: &MovementReplay,
        jobs: Vec<TerminalJob>,
    ) -> Result<Self, TerminalError> {
        let arrivals = self.authenticate(source)?;
        if self
            .work
            .len()
            .checked_add(jobs.len())
            .is_none_or(|count| count > u32::MAX as usize)
        {
            return Err(TerminalError::Overflow);
        }
        let by_yard: BTreeMap<_, _> = self
            .terminals
            .iter()
            .enumerate()
            .map(|(pool, terminal)| (terminal.yard, pool))
            .collect();
        let mut available: Vec<Vec<Option<Tick>>> = self
            .terminals
            .iter()
            .map(|terminal| vec![None; usize::from(terminal.servers)])
            .collect();
        let mut last: Vec<Option<(EventKey, EntityKey)>> = vec![None; self.terminals.len()];
        let mut seen = BTreeMap::new();
        // Availability and FIFO boundaries come only from immutable admitted
        // work, never from a caller-supplied server state or a replay horizon.
        for row in &self.work {
            available[row.pool][usize::from(row.server)] = Some(row.finish);
            last[row.pool] = Some((row.arrival.committed_by, row.job.car));
            seen.insert((row.job.car, row.job.train), ());
        }

        let mut additional = Vec::with_capacity(jobs.len());
        for job in jobs {
            if seen.insert((job.car, job.train), ()).is_some() {
                return Err(TerminalError::DuplicateJob {
                    car: job.car,
                    train: job.train,
                });
            }
            let &pool = by_yard
                .get(&job.yard)
                .ok_or(TerminalError::UnknownTerminal(job.yard))?;
            let arrival =
                *arrivals
                    .get(&(job.car, job.train))
                    .ok_or(TerminalError::MissingArrival {
                        car: job.car,
                        train: job.train,
                    })?;
            if arrival.at != self.terminals[pool].anchor {
                return Err(TerminalError::WrongTerminal {
                    car: job.car,
                    yard: job.yard,
                    expected: self.terminals[pool].anchor,
                    supplied: arrival.at,
                });
            }
            if job.duration == DurationMs::ZERO {
                return Err(TerminalError::ZeroWork {
                    car: job.car,
                    train: job.train,
                });
            }
            additional.push(Work {
                job,
                arrival,
                pool,
                server: 0,
                start: arrival.committed_by.t,
                finish: arrival.committed_by.t,
            });
        }
        additional
            .sort_unstable_by_key(|row| (row.job.yard, row.arrival.committed_by, row.job.car));
        for row in &mut additional {
            let fifo = (row.arrival.committed_by, row.job.car);
            if last[row.pool].is_some_and(|last| fifo <= last) {
                return Err(TerminalError::RetroactiveJob {
                    car: row.job.car,
                    train: row.job.train,
                    yard: row.job.yard,
                });
            }
            let arrival = row.arrival.committed_by.t;
            let (server, start) = available[row.pool]
                .iter()
                .enumerate()
                .map(|(server, free)| (server, free.map_or(arrival, |free| free.max(arrival))))
                .min_by_key(|&(server, start)| (start, server))
                .ok_or(TerminalError::NoServers(row.job.yard))?;
            let finish = start
                .checked_add(row.job.duration)
                .map_err(|_| TerminalError::Overflow)?;
            row.server = u16::try_from(server).map_err(|_| TerminalError::Overflow)?;
            row.start = start;
            row.finish = finish;
            available[row.pool][server] = Some(finish);
            last[row.pool] = Some(fifo);
        }

        let mut calendar = self.clone();
        // Appending, rather than sorting all jobs again, preserves old payload
        // IDs when a later stage first uses a lower-numbered yard.
        calendar.work.extend(additional);
        Ok(calendar)
    }

    pub(super) fn authenticate(&self, source: &MovementReplay) -> Result<Arrivals, TerminalError> {
        if source.epoch() != self.epoch {
            return Err(TerminalError::EpochMismatch);
        }
        let mut arrivals = BTreeMap::new();
        for arrival in source.arrivals() {
            if arrivals
                .insert((arrival.car, arrival.train), arrival)
                .is_some()
            {
                return Err(TerminalError::AmbiguousArrival {
                    car: arrival.car,
                    train: arrival.train,
                });
            }
        }
        for row in &self.work {
            let current = arrivals.get(&(row.job.car, row.job.train)).ok_or(
                TerminalError::MissingArrival {
                    car: row.job.car,
                    train: row.job.train,
                },
            )?;
            if *current != row.arrival {
                return Err(TerminalError::ArrivalChanged {
                    car: row.job.car,
                    train: row.job.train,
                });
            }
        }
        Ok(arrivals)
    }
}
