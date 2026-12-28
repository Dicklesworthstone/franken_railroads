//! The queue-only projection used by TA-4. No blocking, routing or access
//! constraints. An offered job keeps its place even if it starts service
//! after the observation window closes.
use super::{ServerRole, ServerState, SortSpec, Tick, YardFault, YardSpec};
use frr_core::quantity::DurationMs;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Station {
    Receiving,
    Pool(ServerRole),
    Sort,
}

impl Station {
    pub fn servers(self, spec: &YardSpec, shift: u8) -> Result<usize, YardFault> {
        if shift >= 3 {
            return Err(YardFault::InvalidState);
        }
        match self {
            Self::Receiving => Ok(spec.receiving.len()),
            Self::Pool(role) => spec
                .servers
                .iter()
                .find(|s| s.role == role)
                .map(|s| usize::from(s.count_by_shift[usize::from(shift)]))
                .ok_or(YardFault::ServerUnavailable(role)),
            Self::Sort => Ok(usize::from(match &spec.sort {
                SortSpec::Flat { leads, .. } => *leads,
                SortSpec::Hump { trim_leads, .. } => *trim_leads,
            })),
        }
    }
}

impl ServerState {
    /// A slot finishing exactly at the new start can be reused, once its
    /// completion has committed. Check timing before changing the slot.
    pub(crate) fn occupy(
        &mut self,
        index: usize,
        at: Tick,
        service: DurationMs,
    ) -> Result<Tick, YardFault> {
        let slot = self
            .busy_until
            .get_mut(index)
            .ok_or(YardFault::InvalidState)?;
        if at < *slot {
            return Err(YardFault::InvalidTiming);
        }
        let end = at
            .checked_add(service)
            .map_err(|_| YardFault::InvalidTiming)?;
        *slot = end;
        Ok(end)
    }
}

#[derive(Clone, Debug)]
pub struct QueueOnly {
    slots: ServerState,
    last: Option<Tick>,
}

impl QueueOnly {
    /// Withdrawals are fixed for the entire run. A station with no working
    /// servers cannot produce finite waits and must refuse the observation.
    pub fn open(
        spec: &YardSpec,
        station: Station,
        shift: u8,
        withdrawn: usize,
    ) -> Result<Self, YardFault> {
        spec.validate().map_err(|_| YardFault::InvalidState)?;
        let slots = station
            .servers(spec, shift)?
            .checked_sub(withdrawn)
            .filter(|&n| n > 0)
            .ok_or(YardFault::InvalidState)?;
        Ok(Self {
            slots: ServerState {
                pool: 0,
                shift,
                busy_until: smallvec::smallvec![Tick::new(i64::MIN); slots],
            },
            last: None,
        })
    }

    /// FCFS in caller order, including ties. Reserve the earliest free
    /// server. Return the actual service start, not the departure.
    pub fn offer(&mut self, arrival: Tick, service: DurationMs) -> Result<Tick, YardFault> {
        if service.get() == 0 || self.last.is_some_and(|t| arrival < t) {
            return Err(YardFault::InvalidTiming);
        }
        let (index, &free) = self
            .slots
            .busy_until
            .iter()
            .enumerate()
            .min_by_key(|&(_, t)| *t)
            .ok_or(YardFault::InvalidState)?;
        let start = arrival.max(free);
        self.slots.occupy(index, start, service)?;
        self.last = Some(arrival);
        Ok(start)
    }
}
