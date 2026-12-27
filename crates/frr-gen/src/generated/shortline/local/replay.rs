//! Commit only a complete, witnessed trip. Rejected orders leave the prior
//! track state, lead reservations, crew time and jobs untouched.
use super::{
    witness::{Order, Visit},
    *,
};
use frr_yard::{
    EventKey, IndustryCall, YardEventKind, YardObs,
    maneuver::{ManeuverRefusal::NoEscape, ManeuverWork, StepFacts},
};

#[derive(Debug)]
#[non_exhaustive]
pub struct CompletedWork {
    pub departed: EventKey,
    pub returned: EventKey,
    pub work: ManeuverWork,
    pub actions: Vec<(EventKey, IndustryCall)>,
}

#[derive(Debug)]
pub struct DeliveryRun {
    pub trips: Vec<CompletedWork>,
    pub replanned: Vec<ShipperSiteId>,
}

impl<'a> Classified<'a> {
    pub fn execute(&mut self, request: &Request) -> Result<CompletedWork, LocalError> {
        let plan = &request.plan;
        let rules = &request.rules;
        if rules.cut != self.at || rules.depart < self.at.t {
            return Err(Invalid("stale local request"));
        }
        let mut next = self.clone();
        let admitted = request.admit(&mut next.state, Some(plan))?;
        next.register(request.job.id, plan.id)?;
        // Hold the exact pre-departure track view for the step cursor. The
        // event projection below independently moves one car per completion.
        let initial = next.state.clone();
        let mut cursor = StepFacts::new(&plan.witness, &initial, initial.layout(), rules)?;
        let target = self.setup.lead.start.target;
        let mut out = next.apply(rules.depart, target, &admitted.departure)?;
        if !out.obs.iter().any(|obs| {
            matches!(obs, YardObs::LocalStarted { job, plan: id }
            if *job == request.job.id && *id == plan.id)
        }) {
            return Err(Invalid("local did not depart"));
        }
        let departed = next.at;
        let mut actions = Vec::new();
        for (step, _) in plan.witness.steps.iter().enumerate() {
            cursor.advance()?;
            while out
                .schedule
                .first()
                .is_some_and(|(at, ..)| *at <= cursor.time())
            {
                out = next.next(&out)?;
                let call = request
                    .calls
                    .get(actions.len())
                    .ok_or(Invalid("unrequested industry action"))?;
                let Some(YardObs::IndustryAttempt {
                    at,
                    plan: id,
                    step: observed,
                    action,
                    customer,
                    track,
                    held,
                    ..
                }) = next.state.industry_attempt(call.car, call.window)
                else {
                    return Err(Invalid("missing industry completion"));
                };
                if *at != next.at
                    || held.is_some()
                    || *id != plan.id
                    || usize::from(*observed) != step
                    || *action != call.action
                    || *customer != call.customer
                    || *track != call.track
                {
                    return Err(Invalid("industry completion disagrees with maneuver"));
                }
                actions.push((*at, *call));
            }
        }
        if actions.len() != request.calls.len()
            || actions.is_empty()
            || !out.schedule.is_empty()
            || cursor.work() != &admitted.work
            || cursor.time() != admitted.return_at
            || !next
                .state
                .lead_available(self.setup.lead.lead, cursor.time())
        {
            return Err(Invalid("incomplete local return"));
        }
        for call in &request.calls {
            if cursor.standing(call.track) != Some(next.cars(call.track)?) {
                return Err(Invalid("industry inventory differs from executed cut"));
            }
        }
        let returned = next.clock(cursor.time(), target)?;
        let work = cursor.work().clone();
        *self = next;
        Ok(CompletedWork {
            departed,
            returned,
            work,
            actions,
        })
    }

    // Re-read the yard record. A submitted trip can be stale, altered, or
    // taken from the six-car qualification branch.
    pub(super) fn recorded(&self, work: &CompletedWork, action: YardEventKind) -> bool {
        !work.actions.is_empty()
            && work.returned <= self.at
            && work.actions.windows(2).all(|p| p[0].0 < p[1].0)
            && work.actions.iter().all(|(key, call)| {
                work.departed < *key && *key < work.returned && call.action == action
                    && matches!(self.state.industry_attempt(call.car, call.window),
                        Some(YardObs::IndustryAttempt {
                            at, action: actual, car, customer, attempt, track, held: None, ..
                        }) if at == key && actual == &action && *car == call.car
                            && *customer == call.customer && *attempt == call.window && *track == call.track)
            })
    }

    /// Only the scheduled single-car orders are commercial deliveries.
    pub fn placement(&self, work: &CompletedWork) -> Result<(EventKey, IndustryCall), LocalError> {
        let &[(key, call)] = work.actions.as_slice() else {
            return Err(Invalid("expected a single ordered placement"));
        };
        if !self.recorded(work, YardEventKind::Spot)
            || !self.setup.local.spurs.iter().any(|s| {
                s.car == call.car
                    && s.customer == call.customer
                    && s.track == call.track
                    && s.arrival == work.departed.t
            })
        {
            return Err(Invalid("placement differs from the scheduled yard record"));
        }
        Ok((key, call))
    }

    /// A fresh customer release authorizes a pull. No inference from the
    /// forecast release date is allowed. The pickup needs a second witness.
    pub fn released_pickup(
        &mut self,
        delivery: &CompletedWork,
        release: Tick,
    ) -> Result<CompletedWork, LocalError> {
        let Some((_, first)) = delivery.actions.first() else {
            return Err(Invalid("empty delivery"));
        };
        if delivery.returned != self.at
            || !self.recorded(delivery, YardEventKind::Spot)
            || release < self.at.t
            || delivery.actions.iter().any(|(_, a)| a.track != first.track)
        {
            return Err(Invalid("wrong delivery for pickup"));
        }
        let mut next = self.clone();
        let spur = self
            .setup
            .local
            .spurs
            .iter()
            .find(|s| s.track == first.track)
            .ok_or(Invalid("unknown pickup spur"))?;
        let block = self
            .setup
            .blocks
            .iter()
            .find(|b| b.cars.contains(&spur.car))
            .ok_or(Invalid("unknown pickup home"))?;
        let standing = self.cars(spur.track)?;
        if standing.len() != delivery.actions.len()
            || !standing
                .iter()
                .all(|c| delivery.actions.iter().any(|(_, a)| a.car == *c))
        {
            return Err(Invalid("pickup inventory differs from placement"));
        }
        for &car in standing {
            next.state.release_customer_car(car, spur.track, release)?;
        }
        let request = next.prepare(Visit {
            home: block.classify.track,
            spur,
            approach: Approach::AsDrawn,
            depart: release,
            order: Order::Pull(standing),
        })?;
        let completed = next.execute(&request)?;
        *self = next;
        Ok(completed)
    }

    /// Serve the actual freight in route order. Try the declared approach
    /// first. Replan only a trapped facing move, never a different refusal.
    pub fn deliver(&mut self) -> Result<DeliveryRun, LocalError> {
        let mut next = self.clone();
        let mut trips = Vec::new();
        let mut replanned = Vec::new();
        let mut spurs = self.setup.local.spurs.iter().collect::<Vec<_>>();
        spurs.sort_by_key(|s| s.arrival);
        for spur in spurs {
            let block = self
                .setup
                .blocks
                .iter()
                .find(|b| b.cars.contains(&spur.car))
                .ok_or(Invalid("order not in a block"))?;
            let home = block.classify.track;
            if next.cars(home)?.first() != Some(&spur.car) {
                return Err(Invalid("unreachable order in local cut"));
            }
            let prepare = |approach| {
                next.prepare(Visit {
                    home,
                    spur,
                    approach,
                    depart: spur.arrival,
                    order: Order::Spot { count: 1 },
                })
            };
            let initial = prepare(Approach::AsDrawn)?;
            let choice = match initial.check(&next, Some(&initial.plan)) {
                Ok(_) => initial,
                Err(NoEscape { step: 1 })
                    if spur.facing && !spur.escape && spur.runaround.is_none() =>
                {
                    replanned.push(spur.customer);
                    prepare(Approach::Reverse)?
                }
                Err(e) => return Err(e.into()),
            };
            let done = next.execute(&choice)?;
            if next.cars(spur.track)? != [spur.car] {
                return Err(Invalid("wrong delivered car"));
            }
            trips.push(done);
        }
        *self = next;
        Ok(DeliveryRun { trips, replanned })
    }
}
