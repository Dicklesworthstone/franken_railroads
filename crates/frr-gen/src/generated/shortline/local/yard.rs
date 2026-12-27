//! Unload the actual receiving occupation through the flat-yard event law.
use super::*;
use frr_core::{
    key::{BlockId, JobId},
    service::MechanicalDisposition,
};
use frr_yard::{
    CarFacts, ConsistRevision, CutId, EventKey, GrantId, LocalWorkPlanRef, Phase, ServiceRun,
    SortOrder, YardEvent, YardInputs, YardOutputs, YardState, transition,
};
use std::collections::BTreeMap;

#[derive(Clone)]
struct Inputs {
    cars: BTreeMap<EntityKey, CarFacts>,
    admitted: BTreeMap<JobId, LocalWorkPlanRef>,
    inbound: (ServiceRun, ConsistRevision),
}

impl YardInputs for Inputs {
    fn car(&self, id: EntityKey) -> Option<CarFacts> {
        self.cars.get(&id).cloned()
    }
    fn train_consist(&self, run: ServiceRun) -> Option<ConsistRevision> {
        (run == self.inbound.0).then_some(self.inbound.1)
    }
    fn receiving_grant(&self, _: EntityKey, _: TrackId) -> Option<GrantId> {
        // Carry-in cars are already received. This job admits no new train.
        None
    }
    fn checked_local_plan(&self, job: JobId) -> Option<LocalWorkPlanRef> {
        self.admitted.get(&job).copied()
    }
}

#[derive(Clone)]
pub struct Classified<'a> {
    pub(super) setup: &'a ShortlineSetup,
    pub(super) state: YardState,
    pub(super) at: EventKey,
    inputs: Inputs,
}

impl Classified<'_> {
    pub fn yard(&self) -> &YardState {
        &self.state
    }
    pub fn cut(&self) -> EventKey {
        self.at
    }

    pub(super) fn register(
        &mut self,
        job: JobId,
        plan: LocalWorkPlanRef,
    ) -> Result<(), LocalError> {
        if self.inputs.admitted.insert(job, plan).is_some() {
            return Err(Invalid("local job already registered"));
        }
        Ok(())
    }

    pub(super) fn cars(&self, on: TrackId) -> Result<&[EntityKey], LocalError> {
        self.state
            .tracks
            .iter()
            .find(|t| t.track == on)
            .map(|r| r.cars.as_slice())
            .ok_or(Invalid("unknown switching track"))
    }

    pub(super) fn length(&self, cars: &[EntityKey]) -> Result<u64, LocalError> {
        cars.iter()
            .try_fold(0u64, |a, car| {
                a.checked_add(self.inputs.cars.get(car)?.length_mm)
            })
            .ok_or(Invalid("missing or excessive cut length"))
    }

    pub(super) fn clock(&mut self, at: Tick, target: EntityKey) -> Result<EventKey, LocalError> {
        if at < self.at.t {
            return Err(Invalid("yard time travel"));
        }
        let round = if at == self.at.t {
            self.at
                .round
                .checked_add(1)
                .ok_or(Invalid("yard round overflow"))?
        } else {
            0
        };
        self.at = EventKey {
            t: at,
            round,
            target,
            oseq: self
                .at
                .oseq
                .checked_add(1)
                .ok_or(Invalid("local event sequence overflow"))?,
            ..self.at
        };
        Ok(self.at)
    }

    pub(super) fn apply(
        &mut self,
        at: Tick,
        target: EntityKey,
        event: &YardEvent,
    ) -> Result<YardOutputs, LocalError> {
        let key = self.clock(at, target)?;
        let (next, out) = transition(&self.state, &self.inputs, key, event)?;
        self.state = next;
        Ok(out)
    }

    pub(super) fn next(&mut self, out: &YardOutputs) -> Result<YardOutputs, LocalError> {
        let [(at, Phase::Yard, target, event)] = out.schedule.as_slice() else {
            return Err(Invalid("expected one yard completion"));
        };
        self.apply(*at, *target, event)
    }
}

impl ShortlineSetup {
    pub fn classified(&self, t: &GeneratedTables) -> Result<Classified<'_>, WorldError> {
        let (state, out) = self.open_yard()?;
        let mut cars = BTreeMap::new();
        for b in &self.blocks {
            let block: BlockId = b.classify.block;
            for &car in &b.cars {
                let vehicle = t
                    .vehicles
                    .iter()
                    .find(|v| v.key == car && !v.value.locomotive)
                    .ok_or_else(|| invalid("missing local freight car"))?;
                let load = t
                    .orders
                    .iter()
                    .find(|o| o.value.car == car)
                    .ok_or_else(|| invalid("missing local car order"))?
                    .value
                    .load_kg;
                let gross_kg = self
                    .local
                    .switching
                    .tare_kg
                    .checked_add(u64::from(load))
                    .ok_or_else(|| invalid("Shortline loaded weight overflow"))?;
                let facts = CarFacts {
                    length_mm: vehicle.value.length_mm,
                    gross_kg,
                    block: Some(block),
                    mechanical: MechanicalDisposition::InService,
                    customs: None,
                };
                if cars.insert(car, facts).is_some() {
                    return Err(invalid("local car in two blocks"));
                }
            }
        }
        let inputs = Inputs {
            cars,
            admitted: BTreeMap::new(),
            inbound: (self.lead.service, self.lead.revision()),
        };
        let mut yard = Classified {
            setup: self,
            state,
            at: self.lead.start,
            inputs,
        };
        let inspection = yard
            .next(&out)
            .map_err(|_| invalid("opening inspection failed"))?;
        if !inspection.schedule.is_empty() {
            return Err(invalid("unexpected second inspection"));
        }
        let event = yard
            .state
            .plan_sort(SortOrder {
                train: self.lead.train,
                cut: CutId(self.local.sort),
                lead: self.lead.lead,
                from: TrackEnd::A,
                overflow: None,
                observe: vec![],
            })
            .map_err(|_| invalid("local sort refused"))?;
        let mut out = yard
            .apply(yard.at.t, self.lead.start.target, &event)
            .map_err(|_| invalid("local sort start refused"))?;
        while !out.schedule.is_empty() {
            out = yard
                .next(&out)
                .map_err(|_| invalid("local classification failed"))?;
        }
        let mut service = t.services.iter();
        for b in &self.blocks {
            let row = &b.classify;
            let cars = yard
                .cars(row.track)
                .map_err(|_| invalid("unknown classification track"))?;
            if row.cutoff().is_none_or(|cutoff| yard.at.t > cutoff)
                || !cars.iter().eq(b.cars.iter().rev())
            {
                return Err(invalid("late or misordered Shortline cut"));
            }
            for &car in cars {
                let destination = service.next().map(|s| s.value.destination);
                if !self
                    .local
                    .spurs
                    .iter()
                    .any(|s| s.car == car && Some(s.site) == destination)
                {
                    return Err(invalid("next car buried behind another customer"));
                }
            }
        }
        Ok(yard)
    }
}
