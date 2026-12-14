//! Coordinate a finite power calendar with the physical route compiler.
//!
//! Incoming trains retain their exact assignments and intervals. Each later
//! admission must fit the whole locomotive duty, including turnaround, between
//! existing commitments. Only the final joint track/power choice is reserved.

use super::*;
use frr_gen::movement::corridor::Passage;
use frr_plan_solve::power::PowerScheduler;

pub(crate) struct Dispatch {
    card: Card,
    scheduler: PowerScheduler,
    duties: BTreeMap<EntityKey, Duty>,
    assignments: Option<BTreeMap<EntityKey, PowerAssignment>>,
    prior: Option<Continuation>,
}

impl Dispatch {
    pub(crate) fn new(
        value: &Value,
        incoming: &MovementScript,
        departures: &[DepartureConsist],
        incoming_complements: &BTreeMap<EntityKey, (u32, u32)>,
        all_complements: &BTreeMap<EntityKey, (u32, u32)>,
        yards: &[YardAnchorBinding],
    ) -> Result<Option<Self>, String> {
        Self::new_with_prior(
            value,
            incoming,
            departures,
            incoming_complements,
            all_complements,
            yards,
            None,
        )
    }

    pub(crate) fn new_with_prior(
        value: &Value,
        incoming: &MovementScript,
        departures: &[DepartureConsist],
        incoming_complements: &BTreeMap<EntityKey, (u32, u32)>,
        all_complements: &BTreeMap<EntityKey, (u32, u32)>,
        yards: &[YardAnchorBinding],
        prior: Option<&Continuation>,
    ) -> Result<Option<Self>, String> {
        let card: Card = serde_json::from_value(value.clone())
            .map_err(|e| format!("freight power card: {e}"))?;
        if !card.wait_for_power {
            return Ok(None);
        }
        let mut duties = BTreeMap::new();
        for duty in &card.duties {
            let train = key(2, duty.train)?;
            if duties.insert(train, duty.clone()).is_some() {
                return Err("freight power has duplicate train duties".into());
            }
            if all_complements.get(&train) != Some(&(duty.locomotives, duty.powered)) {
                return Err(format!(
                    "freight power complement for train {} differs from the force-checked makeup",
                    duty.train
                ));
            }
        }
        if duties.len() != all_complements.len() {
            return Err("freight power duties must match every physical train".into());
        }
        let assignments = card
            .assignments
            .as_ref()
            .map(
                |rows| -> Result<BTreeMap<EntityKey, PowerAssignment>, String> {
                    let mut assignments = BTreeMap::new();
                    for row in rows {
                        let train = key(2, row.train)?;
                        let units = row
                            .units
                            .iter()
                            .map(|unit| {
                                Ok(PowerUse {
                                    locomotive: key(7, unit.locomotive)?,
                                    powered: unit.powered,
                                })
                            })
                            .collect::<Result<Vec<_>, String>>()?;
                        if !duties.contains_key(&train)
                            || assignments
                                .insert(train, PowerAssignment { train, units })
                                .is_some()
                        {
                            return Err("freight power has unknown or repeated assignments".into());
                        }
                    }
                    if assignments.len() != duties.len() {
                        return Err("freight power needs one explicit assignment per train".into());
                    }
                    Ok(assignments)
                },
            )
            .transpose()?;
        let incoming_trains: BTreeSet<_> = incoming.runs.iter().map(|run| run.train).collect();
        let mut fixed = card.clone();
        fixed.duties.retain(|duty| {
            // Identities were checked above; retaining by serial avoids a
            // fallible conversion inside a predicate.
            incoming_trains
                .iter()
                .any(|train| train.serial() == duty.train)
        });
        if let Some(rows) = &mut fixed.assignments {
            rows.retain(|row| {
                incoming_trains
                    .iter()
                    .any(|train| train.serial() == row.train)
            });
        }
        let fixed = bind_card(
            fixed,
            incoming,
            departures,
            incoming_complements,
            yards,
            prior,
        )?;
        if let Some(assignments) = &assignments {
            for (train, assignment) in assignments {
                validate_unissued_assignment(&duties[train], assignment, &fixed.fleet)?;
            }
        }
        let scheduler =
            PowerScheduler::new(fixed).map_err(|e| format!("freight power calendar: {e}"))?;
        Ok(Some(Self {
            card,
            scheduler,
            duties,
            assignments,
            prior: prior.cloned(),
        }))
    }

    pub(crate) fn duty(
        &self,
        train: EntityKey,
        carrier: RailroadId,
        passages: &[Passage],
    ) -> Result<PowerDuty, String> {
        let request = self
            .duties
            .get(&train)
            .ok_or("freight power is missing an onward duty")?;
        let first = passages.first().ok_or("onward power has an empty route")?;
        let last = passages.last().ok_or("onward power has an empty route")?;
        Ok(PowerDuty {
            train,
            carrier,
            from: first.from,
            to: last.to,
            occupied: TickInterval {
                start: first.enter,
                end: last.clear,
            },
            locomotives: request.locomotives,
            powered: request.powered,
            turnaround: DurationMs::new(request.turnaround_ms),
        })
    }

    pub(crate) fn earliest(&self, duty: &PowerDuty) -> Result<Tick, String> {
        self.scheduler
            .earliest(duty, self.assignment(duty.train))
            .map_err(|e| format!("freight power calendar: {e}"))?
            .ok_or_else(|| {
                format!(
                    "freight power has no future complete eligible complement for train {} at its origin without displacing a committed duty",
                    duty.train.serial()
                )
            })
    }

    pub(crate) fn reserve(&mut self, duty: PowerDuty) -> Result<(), String> {
        let assignment = self.assignment(duty.train).cloned();
        self.scheduler
            .reserve(duty, assignment.as_ref())
            .map_err(|e| format!("freight power admission: {e}"))?;
        Ok(())
    }

    fn assignment(&self, train: EntityKey) -> Option<&PowerAssignment> {
        self.assignments.as_ref().and_then(|rows| rows.get(&train))
    }

    /// Recheck the complete final schedule and its exact chosen identities
    /// against the original card and force-checked departure consists.
    pub(crate) fn finish(
        mut self,
        script: &MovementScript,
        departures: &[DepartureConsist],
        complements: &BTreeMap<EntityKey, (u32, u32)>,
        yards: &[YardAnchorBinding],
    ) -> Result<PowerPlan, String> {
        self.card.assignments = Some(
            self.scheduler
                .plan()
                .assignments
                .iter()
                .map(|row| Assignment {
                    train: row.train.serial(),
                    units: row
                        .units
                        .iter()
                        .map(|unit| Use {
                            locomotive: unit.locomotive.serial(),
                            powered: unit.powered,
                        })
                        .collect(),
                })
                .collect(),
        );
        bind_card(
            self.card,
            script,
            departures,
            complements,
            yards,
            self.prior.as_ref(),
        )
    }
}
