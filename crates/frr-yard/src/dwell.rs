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

/// One dated pickup. A new service-plan version is a different occurrence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Boarding {
    pub outbound: ServiceRun,
    pub stop: u16,
    pub block: BlockId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opportunity {
    pub boarding: Boarding,
    pub cutoff: Tick,
    pub departure: Tick,
    /// The immutable connection standard used to select this opportunity.
    pub standard: Blake3,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attempt {
    pub opportunity: Opportunity,
    pub ready: Option<EventKey>,
    pub left: Option<EventKey>,
    pub missed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletedVisit {
    pub dwell: VisitDwell,
    pub attempts: Vec<Attempt>,
    pub unserved_ms: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct History {
    /// A committed sort can qualify the same block for a later occurrence.
    /// Keep its actual event key even when the first occurrence was missed.
    sorted: Option<(EventKey, BlockId)>,
    opportunities: Vec<Attempt>,
    unserved_since: Option<Tick>,
    unserved_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Door {
    Open(Tick),
    Closed(EventKey),
    Superseded,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Connections {
    rows: std::collections::BTreeMap<Boarding, Door>,
    visits: std::collections::BTreeMap<EntityKey, History>,
}

impl Boarding {
    pub fn close(self) -> YardEvent {
        YardEvent::BoardingClosed {
            outbound: self.outbound,
            stop: self.stop,
            block: self.block,
        }
    }
}

impl YardState {
    /// Register the dated cutoff from the kernel. The kernel schedules its event.
    pub fn register_boarding(&mut self, row: Boarding, cutoff: Tick) -> Result<(), YardFault> {
        match self.connections.rows.get(&row) {
            Some(Door::Open(old)) if *old == cutoff => Ok(()),
            Some(_) => Err(YardFault::InvalidState),
            None => {
                self.connections.rows.insert(row, Door::Open(cutoff));
                Ok(())
            }
        }
    }

    pub fn supersede_boarding(&mut self, row: Boarding) -> Result<(), YardFault> {
        let door = self
            .connections
            .rows
            .get_mut(&row)
            .ok_or(YardFault::InvalidState)?;
        if matches!(door, Door::Closed(_)) {
            return Err(YardFault::InvalidState);
        }
        *door = Door::Superseded;
        Ok(())
    }

    pub fn boarding_closed_at(&self, row: Boarding) -> Option<EventKey> {
        match self.connections.rows.get(&row) {
            Some(Door::Closed(key)) => Some(*key),
            _ => None,
        }
    }

    pub(crate) fn close_boarding(
        &mut self,
        at: EventKey,
        row: Boarding,
        out: &mut YardOutputs,
    ) -> Result<(), YardFault> {
        match self.connections.rows.get(&row) {
            Some(Door::Superseded | Door::Closed(_)) => return Ok(()),
            Some(Door::Open(t)) if *t == at.t => (),
            Some(_) => return Err(YardFault::InvalidTiming),
            None => return Err(YardFault::InvalidState),
        }
        self.connections.rows.insert(row, Door::Closed(at));
        for history in self.connections.visits.values_mut() {
            if let Some(a) = history
                .opportunities
                .iter_mut()
                .find(|a| a.opportunity.boarding == row)
                && a.ready.is_none_or(|key| key >= at)
            {
                a.missed = true;
            }
        }
        out.obs.push(YardObs::BoardingClosed {
            outbound: row.outbound,
            stop: row.stop,
            block: row.block,
        });
        Ok(())
    }

    /// Pin the first eligible departure before the car becomes ready. Replanning
    /// cannot reset structural time, erase a missed attempt or backfill demand.
    pub fn join_plan(
        &mut self,
        car: EntityKey,
        at: Tick,
        next: Option<Opportunity>,
    ) -> Result<(), YardFault> {
        let visit = self.visits.get(&car).ok_or(YardFault::InvalidCar { car })?;
        if at < visit.depart {
            return Err(YardFault::InvalidTiming);
        }
        let mut history = self
            .connections
            .visits
            .get(&car)
            .cloned()
            .unwrap_or_default();
        if history.sorted.is_some_and(|(key, _)| key.t > at) {
            return Err(YardFault::InvalidTiming);
        }
        let mut visit = visit.clone();
        if let Some(op) = next {
            if op.cutoff > op.departure || op.cutoff < at {
                return Err(YardFault::InvalidTiming);
            }
            if let Some(last) = history.opportunities.last() {
                if last.opportunity == op && !last.missed && history.unserved_since.is_none() {
                    return Ok(());
                }
                if last.left.is_some()
                    || history
                        .opportunities
                        .iter()
                        .any(|a| a.opportunity.boarding == op.boarding)
                {
                    return Err(YardFault::InvalidState);
                }
            }
            let ready = match history.sorted {
                Some((key, block)) if block == op.boarding.block => {
                    // A booked but moving car must complete its rehandle first.
                    if !self
                        .layout
                        .bowl
                        .iter()
                        .chain(&self.layout.staging)
                        .any(|spec| {
                            self.track_slot(spec.id)
                                .is_ok_and(|i| self.tracks[i].cars.contains(&car))
                        })
                    {
                        return Err(YardFault::InvalidCar { car });
                    }
                    Some(key)
                }
                Some(_) => return Err(YardFault::InvalidCar { car }),
                None => None,
            };
            if let Some(from) = history.unserved_since.take() {
                if ready.is_some() && visit.depart < at {
                    visit.through(
                        Stage::Held {
                            cause: WaitCause::HeldByPlan,
                        },
                        at,
                    )?;
                }
                history.unserved_ms = history
                    .unserved_ms
                    .checked_add(work::elapsed(from, at)?.get())
                    .ok_or(YardFault::LimitExceeded)?;
            }
            self.register_boarding(op.boarding, op.cutoff)?;
            if let Some(last) = history.opportunities.last_mut() {
                last.missed = true;
            }
            history.opportunities.push(Attempt {
                opportunity: op,
                ready,
                left: None,
                missed: false,
            });
        } else {
            if let Some(last) = history.opportunities.last_mut() {
                if last.left.is_some() {
                    return Err(YardFault::InvalidState);
                }
                last.missed = true;
            }
            history.unserved_since.get_or_insert(at);
        }
        self.visits.insert(car, visit);
        self.connections.visits.insert(car, history);
        Ok(())
    }

    /// A physical spot or an interchange delivery ends the current
    /// unserved wait. A notice or a document cannot stop this clock.
    pub(crate) fn served_at(&mut self, car: EntityKey, at: Tick) -> Result<(), YardFault> {
        let history = self
            .connections
            .visits
            .get_mut(&car)
            .ok_or(YardFault::InvalidCar { car })?;
        if let Some(from) = history.unserved_since.take() {
            history.unserved_ms = history
                .unserved_ms
                .checked_add(work::elapsed(from, at)?.get())
                .ok_or(YardFault::LimitExceeded)?;
        }
        history.sorted = None;
        if let Some(last) = history
            .opportunities
            .last_mut()
            .filter(|a| a.left.is_none())
        {
            last.missed = true;
        }
        Ok(())
    }

    pub fn attempts(&self, car: EntityKey) -> &[Attempt] {
        self.connections
            .visits
            .get(&car)
            .map_or(&[], |h| h.opportunities.as_slice())
    }

    pub fn unserved_ms(&self, car: EntityKey, now: Tick) -> Result<Option<u64>, YardFault> {
        let Some(h) = self.connections.visits.get(&car) else {
            return Ok(None);
        };
        match h.unserved_since {
            Some(t) => Ok(Some(
                h.unserved_ms
                    .checked_add(work::elapsed(t, now)?.get())
                    .ok_or(YardFault::LimitExceeded)?,
            )),
            None => Ok((h.unserved_ms > 0).then_some(h.unserved_ms)),
        }
    }

    /// Eligibility is established by the committed step. A modeled timestamp
    /// in an uncommitted later batch cannot qualify a car at the cutoff.
    pub(crate) fn sorted_at(
        &mut self,
        car: EntityKey,
        at: EventKey,
        modeled: Tick,
        block: Option<BlockId>,
    ) -> Result<(), YardFault> {
        let h = self
            .connections
            .visits
            .entry(car)
            .or_insert_with(|| History {
                unserved_since: Some(modeled),
                ..History::default()
            });
        h.sorted = block.map(|id| (at, id));
        if let Some(a) = h.opportunities.last_mut().filter(|a| !a.missed) {
            if Some(a.opportunity.boarding.block) != block {
                return Err(YardFault::InvalidCar { car });
            }
            a.ready = Some(at);
            a.missed = !matches!(
                self.connections.rows.get(&a.opportunity.boarding),
                Some(Door::Open(t)) if at.t<=*t
            );
        }
        Ok(())
    }

    pub fn can_board(&self, car: EntityKey, row: Boarding) -> bool {
        self.attempts(car).last().is_some_and(|a| {
            a.opportunity.boarding == row
                && !a.missed
                && a.ready.is_some()
                && a.left.is_none()
                && !matches!(
                    self.connections.rows.get(&row),
                    Some(Door::Superseded) | None
                )
        })
    }

    pub(crate) fn finish_visit(
        &mut self,
        car: EntityKey,
        run: ServiceRun,
        at: EventKey,
    ) -> Result<CompletedVisit, YardFault> {
        let mut dwell = self
            .visits
            .remove(&car)
            .ok_or(YardFault::InvalidCar { car })?;
        dwell.through(Stage::AwaitDeparture, at.t)?;
        self.admitted_mm
            .remove(&car)
            .ok_or(YardFault::InvalidCar { car })?;
        self.left_on(car, run, at);
        let unserved_ms = self.unserved_ms(car, at.t)?;
        let attempts = self
            .connections
            .visits
            .remove(&car)
            .map(|h| h.opportunities)
            .unwrap_or_default();
        Ok(CompletedVisit {
            dwell,
            attempts,
            unserved_ms,
        })
    }

    fn left_on(&mut self, car: EntityKey, run: ServiceRun, at: EventKey) {
        if let Some(h) = self.connections.visits.get_mut(&car)
            && let Some(a) = h.opportunities.last_mut()
        {
            if a.opportunity.boarding.outbound == run && !a.missed && a.ready.is_some() {
                a.left = Some(at);
            } else {
                a.missed = true;
            }
        }
    }

    /// Charge only waiting. Callers account for the separate work intervals
    /// through the ordinary stage boundaries.
    pub fn wait_in_bowl(
        &mut self,
        car: EntityKey,
        until: Tick,
        cause: WaitCause,
    ) -> Result<(), YardFault> {
        let history = self
            .connections
            .visits
            .get(&car)
            .ok_or(YardFault::InvalidCar { car })?;
        let visit = self
            .visits
            .get_mut(&car)
            .ok_or(YardFault::InvalidCar { car })?;
        if until < visit.depart
            || until.checked_sub(visit.arrive).is_err()
            || history.sorted.is_some_and(|(key, _)| key.t > until)
        {
            return Err(YardFault::InvalidTiming);
        }
        let first = history
            .opportunities
            .first()
            .map(|a| a.opportunity.departure);
        if let Some(first) = first
            && visit.depart < first
            && history.unserved_since.is_none()
        {
            visit.through(Stage::BowlStructural, first.min(until))?;
        }
        if visit.depart < until {
            let stage = if history.unserved_since.is_some() {
                Stage::Held { cause }
            } else {
                Stage::BowlExcess { cause }
            };
            visit.through(stage, until)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
