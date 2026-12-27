//! Project verified cut-level transfers into the dated per-car leaf events.
//! Only this module and the leaf unit fixtures can build a local projection.
use super::*;
use crate::maneuver::{
    self, LocalWorkPlan, ManeuverRefusal, ManeuverRules, ManeuverStep, ManeuverWork, PathElem,
};
use ManeuverRefusal::NoEscape;

/// Ordered requests come from the service order, independently of its witness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndustryCall {
    pub action: YardEventKind,
    pub car: EntityKey,
    pub customer: ShipperSiteId,
    pub track: TrackId,
    pub window: ServiceWindowId,
}

pub struct LocalRequest<'a> {
    pub job: YardJob,
    pub service: LocalService,
    pub local_time: WeekTime,
    pub calls: &'a [IndustryCall],
    pub plan: Option<&'a LocalWorkPlan>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmittedLocal {
    pub departure: YardEvent,
    pub work: ManeuverWork,
    pub return_at: Tick,
}

struct Projection {
    step: u16,
    start: Tick,
    finish: Tick,
    call: IndustryCall,
    insert_at: Option<usize>,
}

impl YardState {
    /// The caller resolves the returned plan reference through YardInputs.
    /// No job, industry slot or partially projected action survives refusal.
    pub fn admit_local(
        &mut self,
        request: LocalRequest<'_>,
        rules: &ManeuverRules,
    ) -> Result<AdmittedLocal, ManeuverRefusal> {
        let LocalRequest {
            job,
            service,
            local_time,
            calls,
            plan,
        } = request;
        let invalid = NoEscape { step: 0 };
        let plan = plan.ok_or(invalid)?;
        let witness = &plan.witness;
        let home = witness.start.on;
        if job.id != plan.job
            || service.symbol != plan.service
            || calls.is_empty()
            || !witness.start.order.contains(&job.engine)
            || !witness.end.order.contains(&job.engine)
            || witness.end.on != home
        {
            return Err(invalid);
        }
        let shift = job
            .shift
            .remaining(local_time, &service)
            .map_err(|_| invalid)?;
        let max = usize::from(service.max_cars);
        let leads = job.leads.clone();
        let mut next = self.clone();
        let departure = next
            .prepare_local(plan.id, job, service, home, (rules.depart, local_time))
            .map_err(|_| invalid)?;
        let mut rows = next
            .tracks
            .iter()
            .map(|s| (s.track, s.cars.clone()))
            .collect::<BTreeMap<_, _>>();
        let mut actions = Vec::with_capacity(calls.len());
        let mut expected = calls.iter().copied();
        let mut returning = witness
            .end
            .order
            .iter()
            .filter(|key| key.kind().code() == 3)
            .copied()
            .collect::<Vec<_>>();
        if witness.end.head_toward == TrackEnd::B {
            returning.reverse();
        }
        let cursor = maneuver::replay(plan, &next, next.layout(), rules, |step, start, facts| {
            let bad = NoEscape { step };
            let (cars, track, action) = match &witness.steps[usize::from(step)] {
                ManeuverStep::Move { path, .. } => {
                    if path
                        .iter()
                        .any(|p| matches!(p,PathElem::Lead(id) if !leads.contains(id)))
                    {
                        return Err(bad);
                    }
                    return Ok(());
                }
                ManeuverStep::Runaround { via, .. } => {
                    let bypass = rules
                        .runarounds
                        .get(&(facts.formation().on, *via))
                        .ok_or(bad)?;
                    if !leads.contains(&bypass.lead) {
                        return Err(bad);
                    }
                    return Ok(());
                }
                ManeuverStep::Spot { cars, track } => (cars, *track, YardEventKind::Spot),
                ManeuverStep::Pull { cars, track } => (cars, *track, YardEventKind::Pull),
                _ => return Ok(()),
            };
            let spot = action == YardEventKind::Spot;
            let (from, to) = if spot { (home, track) } else { (track, home) };
            let target = if spot {
                facts.standing(track).ok_or(bad)?
            } else {
                &returning
            };
            for &car in cars {
                let call = expected
                    .next()
                    .filter(|c| c.car == car && c.track == track && c.action == action)
                    .ok_or(bad)?;
                let src = rows.get_mut(&from).ok_or(bad)?;
                let at = src.iter().position(|&key| key == car).ok_or(bad)?;
                src.remove(at);
                let dest = rows.get_mut(&to).ok_or(bad)?;
                if !spot && dest.len() >= max {
                    return Err(bad);
                }
                let position = target.iter().position(|&c| c == car).ok_or(bad)?;
                let index = target[..position]
                    .iter()
                    .filter(|c| dest.contains(c))
                    .count();
                let insert_at = (index != dest.len()).then_some(index);
                dest.insert(index, car);
                actions.push(Projection {
                    step,
                    start,
                    finish: facts.time(),
                    call,
                    insert_at,
                });
            }
            if facts.standing(track) != rows.get(&track).map(Vec::as_slice) {
                return Err(bad);
            }
            Ok(())
        })?;
        let last = NoEscape {
            step: (witness.steps.len() - 1) as u16,
        };
        if expected.next().is_some()
            || cursor.time().checked_sub(rules.depart).map_err(|_| last)? > shift
            || rows.get(&home) != Some(&returning)
            || cursor.standing(home) != Some(&[])
        {
            return Err(last);
        }
        // A hidden set-out or pickup cannot ride along with the declared calls.
        for (track, cars) in &rows {
            if *track != home && cursor.standing(*track).is_some_and(|order| order != cars) {
                return Err(last);
            }
        }
        let return_at = cursor.time();
        let work = cursor.work().clone();
        for (i, p) in actions.iter().enumerate() {
            let step = p.step;
            let bad = NoEscape { step };
            next.local.plans.get_mut(&plan.id).ok_or(bad)?.ready = p.start;
            let c = p.call;
            next.industry_step(
                plan.id,
                step,
                c.action,
                c.car,
                (c.customer, c.track),
                c.window,
            )
            .map_err(|_| bad)?;
            let order = next.local.plans.get_mut(&plan.id).ok_or(bad)?;
            let action = order.actions.last_mut().ok_or(bad)?;
            // The independently drawn service must fit its paid interval.
            if action.finish > p.finish
                || (actions.get(i + 1).is_none_or(|q| q.step != step) && action.finish != p.finish)
            {
                return Err(bad);
            }
            action.insert_at = p.insert_at;
            order.return_at = return_at;
        }
        *self = next;
        Ok(AdmittedLocal {
            departure,
            work,
            return_at,
        })
    }
}
