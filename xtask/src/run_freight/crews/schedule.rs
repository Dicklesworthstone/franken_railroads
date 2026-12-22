//! Finite retries for unissued onward calls. Each accepted complete duty keeps
//! the same employees and call basis through subsequent power and traffic waits.
use super::*;
use frr_core::quantity::DurationMs;
use frr_crew::{
    calendar::{CrewAssignment, CrewCalendar},
    roster::{CallOutcome, Roster},
};
use frr_gen::movement::corridor::Passage;
use frr_kernel::movement::TrainCrewAssignment;

/// A declared retry policy, not a claim of continuous-time optimal dispatch.
#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct WaitPolicy {
    retry_ms: u64,
    max_wait_ms: u64,
}

impl WaitPolicy {
    fn validate(self) -> Result<Self, String> {
        if self.retry_ms == 0 {
            return Err("freight crew retry_ms must be positive".into());
        }
        // Include the original call and the exact deadline, even when it is
        // between retry ticks. Reject oversized searches before doing work.
        let retries = self.max_wait_ms / self.retry_ms;
        if retries >= 1024 || (retries == 1023 && !self.max_wait_ms.is_multiple_of(self.retry_ms)) {
            return Err("freight crew wait policy exceeds 1024 candidate calls per train".into());
        }
        Ok(self)
    }

    fn candidates(self, requested: Tick) -> Result<Vec<Tick>, String> {
        let deadline = requested
            .checked_add(DurationMs::new(self.max_wait_ms))
            .map_err(|e| format!("freight crew wait deadline: {e}"))?;
        let mut candidates = vec![requested];
        let mut offset = 0;
        while offset < self.max_wait_ms {
            offset = offset.saturating_add(self.retry_ms).min(self.max_wait_ms);
            let at = requested
                .checked_add(DurationMs::new(offset))
                .map_err(|e| format!("freight crew retry clock: {e}"))?;
            candidates.push(at.min(deadline));
        }
        Ok(candidates)
    }
}

pub(crate) struct Dispatch {
    calendar: CrewCalendar,
    plan: CrewMovementPlan,
    terms: BTreeMap<EntityKey, CallTerms>,
    policy: WaitPolicy,
    version: u32,
}

impl Dispatch {
    /// Pin the incoming first-out calls before inserting any onward work.
    /// The calendar rechecks these exact employees, including future calls,
    /// after every proposed insertion. A new job cannot take their next duty.
    pub(crate) fn new(
        value: &Value,
        incoming: &MovementScript,
        yards: &[YardAnchorBinding],
        requested: &BTreeMap<EntityKey, Tick>,
        all_trains: &BTreeSet<EntityKey>,
        digest: Digest,
    ) -> Result<Option<Self>, String> {
        let card: Card =
            serde_json::from_value(value.clone()).map_err(|e| format!("freight crew card: {e}"))?;
        if (!card.reliefs.is_empty()
            || !card.relief_candidates.is_empty()
            || card
                .calls
                .iter()
                .any(|call| call.release_transport.is_some()))
            && card.wait_for_crew.is_some()
        {
            return Err(
                "crew relief and release transport require fixed calls without wait_for_crew"
                    .into(),
            );
        }
        let Some(policy) = card.wait_for_crew else {
            return Ok(None);
        };
        let policy = policy.validate()?;
        let version = card.version;
        let mut terms = BTreeMap::new();
        for call in card.calls {
            call.terms.validate()?;
            let train = super::super::physical::key(2, call.train)?;
            if !all_trains.contains(&train) || terms.insert(train, call.terms).is_some() {
                return Err("freight crew has an unknown or repeated train call".into());
            }
        }
        if terms.len() != all_trains.len() {
            return Err("freight crew needs one call for every physical train".into());
        }

        let incoming_trains: BTreeSet<_> =
            incoming.runs.iter().map(|run| run.train.serial()).collect();
        let mut fixed = value.clone();
        fixed["calls"]
            .as_array_mut()
            .ok_or("freight crew calls must be an array")?
            .retain(|row| {
                row["train"]
                    .as_u64()
                    .is_some_and(|id| incoming_trains.contains(&id))
            });
        let fixed: Card = serde_json::from_value(fixed)
            .map_err(|e| format!("incoming freight crew card: {e}"))?;
        let mut plan = bind_card(fixed, incoming, yards, requested, digest)?;
        plan.calls
            .sort_by_key(|call| (call.job.call_at, call.job.id, call.train));
        let mut roster = Roster::new(plan.employees.clone()).map_err(|e| e.to_string())?;
        let mut assignments = Vec::new();
        for call in &plan.calls {
            match roster
                .assign(&call.job, &plan.regimes)
                .map_err(|e| e.to_string())?
            {
                CallOutcome::Call {
                    engineer,
                    conductor,
                    ..
                } => assignments.push(CrewAssignment {
                    job: call.job.clone(),
                    engineer,
                    conductor,
                }),
                CallOutcome::Hold { rejections } => {
                    return Err(format!(
                        "incoming freight crew call for train {} is not covered: {rejections:?}",
                        call.train.serial(),
                    ));
                }
            }
        }
        let calendar = CrewCalendar::new(plan.employees.clone(), plan.regimes.clone(), assignments)
            .map_err(|e| format!("freight crew calendar: {e}"))?;
        Ok(Some(Self {
            calendar,
            plan,
            terms,
            policy,
            version,
        }))
    }

    pub(crate) fn candidates(&self, requested: Tick) -> Result<Vec<Tick>, String> {
        self.policy.candidates(requested)
    }

    pub(crate) fn preview(
        &self,
        train: EntityKey,
        operating_carrier: RailroadId,
        call_basis: Tick,
        passages: &[Passage],
    ) -> Result<Option<CrewAssignment>, String> {
        let first = passages.first().ok_or("onward crew has an empty route")?;
        let last = passages.last().ok_or("onward crew has an empty route")?;
        let terms = self
            .terms
            .get(&train)
            .ok_or("onward crew has no call terms")?;
        let mut job = terms.job_with_wait(
            AssignmentRef {
                id: AssignmentId::new(
                    u32::try_from(train.serial())
                        .map_err(|_| "freight crew train identity exceeds assignment ID range")?,
                ),
                version: self.version,
            },
            *self
                .plan
                .terminals
                .get(&first.from)
                .ok_or("freight crew origin has no yard mapping")?,
            *self
                .plan
                .terminals
                .get(&last.to)
                .ok_or("freight crew destination has no yard mapping")?,
            call_basis,
            first.enter,
            last.clear,
        )?;
        job.operating_carrier = operating_carrier;
        self.calendar
            .preview(&job)
            .map_err(|e| format!("freight crew candidate: {e}"))
    }

    pub(crate) fn reserve(
        &mut self,
        train: EntityKey,
        assignment: CrewAssignment,
    ) -> Result<(), String> {
        self.calendar
            .reserve(assignment.clone())
            .map_err(|e| format!("freight crew reservation: {e}"))?;
        self.plan.calls.push(TrainCrewJob {
            train,
            job: assignment.job,
        });
        Ok(())
    }

    pub(crate) fn finish(
        self,
        script: &MovementScript,
    ) -> Result<(CrewMovementPlan, Vec<TrainCrewAssignment>), String> {
        let admitted: BTreeSet<_> = script.runs.iter().map(|run| run.train).collect();
        let called: BTreeSet<_> = self.plan.calls.iter().map(|call| call.train).collect();
        if called != admitted
            || called.len() != self.plan.calls.len()
            || self
                .terms
                .keys()
                .any(|train| !admitted.contains(train) && !script.roster.is_forming(*train))
        {
            return Err("freight crew dispatch omitted a physical train".into());
        }
        let assignments = self
            .calendar
            .assignments()
            .iter()
            .map(|assignment| {
                let call = self
                    .plan
                    .calls
                    .iter()
                    .find(|call| call.job.id == assignment.job.id)
                    .ok_or("freight crew reservation has no physical train")?;
                Ok(TrainCrewAssignment {
                    train: call.train,
                    assignment: assignment.job.id,
                    engineer: assignment.engineer,
                    conductor: assignment.conductor,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok((self.plan, assignments))
    }
}
