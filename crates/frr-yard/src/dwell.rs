//! Yard visits are half-open [arrive, depart) intervals measured in ticks.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    AwaitInspect,
    InboundInspect,
    AwaitSort,
    Sort,
    BowlStructural,
    BowlExcess { cause: WaitCause },
    Assemble,
    DepartureTest,
    AwaitDeparture,
    Held { cause: WaitCause },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisitDwell {
    pub car: EntityKey,
    pub yard: YardId,
    pub visit: u32,
    pub arrive: Tick,
    pub depart: Tick,
    pub stages: SmallVec<[(Stage, Tick); 10]>,
}

impl VisitDwell {
    pub fn new(car: EntityKey, yard: YardId, visit: u32, arrive: Tick) -> Self {
        Self {
            car,
            yard,
            visit,
            arrive,
            depart: arrive,
            stages: SmallVec::new(),
        }
    }

    /// Cover the interval from the previous boundary to this one, including
    /// zero-duration waits. Reject times that would overflow the whole visit.
    pub fn through(&mut self, stage: Stage, until: Tick) -> Result<(), YardFault> {
        let duration = until
            .checked_sub(self.depart)
            .map_err(|_| YardFault::InvalidTiming)?;
        if duration < 0 || until.checked_sub(self.arrive).is_err() || !self.balanced() {
            return Err(YardFault::InvalidTiming);
        }
        self.stages.push((stage, Tick::new(duration)));
        self.depart = until;
        Ok(())
    }

    /// Independent check for a restored or externally decoded visit.
    pub fn balanced(&self) -> bool {
        let sum = self.stages.iter().try_fold(0_i64, |sum, (_, t)| {
            if *t < Tick::ZERO {
                None
            } else {
                sum.checked_add(t.get())
            }
        });
        sum.is_some_and(|ms| self.depart.checked_sub(self.arrive) == Ok(ms))
    }
}

#[cfg(test)]
mod tests;
