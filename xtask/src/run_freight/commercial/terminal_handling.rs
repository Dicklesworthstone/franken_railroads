//! Turn authenticated terminal work into explicitly contracted service payables.
//! Queueing is not billable work, and unfinished work carries no forecast cost.

use super::*;
use frr_core::key::YardId;
use frr_kernel::terminal::{TerminalCompletion, TerminalStart};
use frr_ledger::crew::PayRounding;
use frr_ledger::handling::{ActualHandling, TerminalHandlingContract, price_terminal_handling};

#[derive(Deserialize, PartialEq, Eq)]
#[serde(from = "ScenarioTerms")]
pub(super) struct Terms {
    contracts: Vec<TerminalHandlingContract>,
}

// Physical scenario rows name a yard by number. Ledger rows retain their
// kind tag. Only this input boundary accepts the two representations.
#[derive(Deserialize)]
#[serde(untagged)]
enum ScenarioYard {
    Number(u32),
    Tagged(YardId),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScenarioTerms {
    contracts: Vec<ScenarioContract>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScenarioContract {
    yard: ScenarioYard,
    payer: RailroadId,
    payee: String,
    id: String,
    version: u32,
    per_job_cents: u64,
    cents_per_hour: u64,
    rounding: PayRounding,
}

impl From<ScenarioTerms> for Terms {
    fn from(input: ScenarioTerms) -> Self {
        let contracts = input
            .contracts
            .into_iter()
            .map(|row| TerminalHandlingContract {
                yard: match row.yard {
                    ScenarioYard::Number(number) => YardId::new(number),
                    ScenarioYard::Tagged(yard) => yard,
                },
                payer: row.payer,
                payee: row.payee,
                id: row.id,
                version: row.version,
                per_job_cents: row.per_job_cents,
                cents_per_hour: row.cents_per_hour,
                rounding: row.rounding,
            })
            .collect();
        Self { contracts }
    }
}

pub(in crate::run_freight) struct Actual<'a> {
    pub starts: &'a [TerminalStart],
    pub completions: &'a [TerminalCompletion],
}

pub(super) struct Expenses {
    pub report: Value,
    pub cost_cents: i64,
    pub complete: bool,
    pub pending: bool,
}

/// The observer has already authenticated arrivals against the visible
/// movement prefix. Preserve that exact evidence while joining terminal work.
fn observed_jobs(actual: Actual<'_>, until: Tick) -> Result<Vec<ActualHandling>, String> {
    let mut starts = BTreeMap::new();
    for start in actual.starts {
        if start.event.t > until {
            return Err("terminal handling start exceeds observation horizon".into());
        }
        let key = (
            start.arrival.car,
            start.arrival.train,
            start.yard,
            start.event,
        );
        if starts.insert(key, start).is_some() {
            return Err("duplicate terminal handling start".into());
        }
    }
    let mut completions = BTreeMap::new();
    for completion in actual.completions {
        if completion.started.t > until || completion.completed.t > until {
            return Err("terminal handling completion exceeds observation horizon".into());
        }
        let key = (
            completion.arrival.car,
            completion.arrival.train,
            completion.yard,
            completion.started,
        );
        let start = starts
            .get(&key)
            .ok_or("terminal handling completion has no observed start")?;
        if completion.arrival != start.arrival || completion.server != start.server {
            return Err("terminal handling completion differs from its observed start".into());
        }
        if completions.insert(key, completion).is_some() {
            return Err("duplicate terminal handling completion".into());
        }
    }
    let mut jobs = starts
        .into_iter()
        .map(|(key, start)| {
            let completion = completions.get(&key);
            ActualHandling {
                car: start.arrival.car,
                train: start.arrival.train,
                yard: start.yard,
                server: start.server,
                arrival: start.arrival.committed_by,
                started: start.event,
                completed: completion.map(|row| row.completed),
                work_ms: completion.map_or(0, |row| row.work_ms),
            }
        })
        .collect::<Vec<_>>();
    jobs.sort_by_key(ActualHandling::id);
    Ok(jobs)
}

impl Terms {
    pub(super) fn recognize(
        &self,
        carrier: RailroadId,
        physical: Option<&physical::Prepared>,
        actual: Option<Actual<'_>>,
        until: Tick,
        recognized: &mut Vec<Recognition>,
    ) -> Result<Expenses, String> {
        let physical = physical.ok_or("terminal handling requires physical execution")?;
        if self
            .contracts
            .iter()
            .any(|contract| !physical.yards.iter().any(|yard| yard.yard == contract.yard))
        {
            return Err("terminal handling contract has no physical yard mapping".into());
        }
        let actual = actual.ok_or("terminal handling requires observed physical work")?;
        let jobs = observed_jobs(actual, until)?;
        let pricing = price_terminal_handling(&jobs, &self.contracts, carrier, until)
            .map_err(|e| e.to_string())?;
        let mut total = 0_i64;
        let mut payables = Vec::new();
        for charge in &pricing.charges {
            total = total
                .checked_add(charge.cents)
                .ok_or("terminal handling costs exceed management cents")?;
            payables.push(Recognition {
                leg: charge.leg.clone(),
                party: charge.payee.clone(),
                family: "terminal_handling".into(),
                at_ms: charge.earned_at.get(),
                cents: charge
                    .cents
                    .checked_neg()
                    .ok_or("terminal handling payable overflow")?,
            });
        }
        let pending = !pricing.pending.is_empty();
        let complete = pricing.gaps.is_empty() && !pending;
        recognized.extend(payables);
        Ok(Expenses {
            cost_cents: total,
            complete,
            pending,
            report: json!({
                "scope": "explicitly_contracted_terminal_handling_services",
                "basis": "authored_synthetic_usd_contracts",
                "recognition": "at_committed_handling_completion",
                "carrier": carrier,
                "as_of_ms": until,
                "recognized_cents": total,
                "pending": pending,
                "complete_for_started_work": complete,
                "jobs": jobs,
                "charges": pricing.charges,
                "pricing_gaps": pricing.gaps,
                "pending_jobs": pricing.pending,
                "uncontracted_jobs": pricing.uncontracted,
                "excluded_jobs": pricing.excluded,
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use frr_kernel::movement::CarArrival;
    use frr_net_schema::AnchorId;

    #[test]
    fn numeric_contract_round_trip() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../fixtures/shortline/terminal-handling-journey.json"
        ))
        .unwrap();
        let input = &fixture["commercial"]["terminal_handling"];
        assert_eq!(input["contracts"][0]["yard"], 2);
        let terms: Terms = serde_json::from_value(input.clone()).unwrap();
        let canonical = json!({"contracts": terms.contracts});
        assert_eq!(canonical["contracts"][0]["yard"], "0d00000002");
        assert_eq!(
            serde_json::from_value::<Terms>(canonical)
                .unwrap()
                .contracts,
            terms.contracts
        );
        assert!(
            serde_json::from_value::<TerminalHandlingContract>(input["contracts"][0].clone())
                .is_err()
        );
        eprintln!(
            "numeric yard 2 accepted at scenario boundary and preserved as tagged ledger yard"
        );
    }

    fn evidence() -> (TerminalStart, TerminalCompletion) {
        let train = physical::key(2, 1).unwrap();
        let yard = physical::key(1, 2).unwrap();
        let arrival = CarArrival {
            car: physical::key(3, 1).unwrap(),
            train,
            at: AnchorId::new(3),
            committed_by: EventKey {
                t: Tick::new(10),
                round: 0,
                phase: Phase::Release,
                origin: train,
                target: train,
                oseq: 1,
            },
        };
        let event = EventKey {
            t: Tick::new(20),
            round: 0,
            phase: Phase::Yard,
            origin: yard,
            target: yard,
            oseq: 1,
        };
        let start = TerminalStart {
            arrival,
            yard: YardId::new(2),
            server: 0,
            event,
        };
        let completion = TerminalCompletion {
            arrival,
            yard: start.yard,
            server: start.server,
            started: event,
            completed: EventKey {
                t: Tick::new(50),
                oseq: 2,
                ..event
            },
            queued_ms: 10,
            work_ms: 30,
        };
        (start, completion)
    }

    fn observe(
        starts: &[TerminalStart],
        completions: &[TerminalCompletion],
        until: i64,
    ) -> Result<Vec<ActualHandling>, String> {
        observed_jobs(
            Actual {
                starts,
                completions,
            },
            Tick::new(until),
        )
    }

    #[test]
    fn terminal_cost_evidence_requires_an_exact_unique_start_completion_join() {
        let (start, completion) = evidence();
        let completed = observe(&[start], &[completion], 50).unwrap();
        assert_eq!(completed.len(), 1);
        assert_eq!(completed[0].arrival, start.arrival.committed_by);
        assert_eq!(completed[0].completed, Some(completion.completed));
        assert_eq!(completed[0].work_ms, 30);
        assert!(observe(&[], &[completion], 50).is_err());
        assert!(observe(&[start, start], &[completion], 50).is_err());
        assert!(observe(&[start], &[completion, completion], 50).is_err());

        let mut wrong_arrival = completion;
        wrong_arrival.arrival.at = AnchorId::new(4);
        assert!(observe(&[start], &[wrong_arrival], 50).is_err());
        wrong_arrival = completion;
        wrong_arrival.arrival.committed_by.oseq += 1;
        assert!(observe(&[start], &[wrong_arrival], 50).is_err());
        let mut wrong_server = completion;
        wrong_server.server += 1;
        assert!(observe(&[start], &[wrong_server], 50).is_err());
        let mut wrong_start = completion;
        wrong_start.started.oseq += 1;
        assert!(observe(&[start], &[wrong_start], 50).is_err());
        eprintln!(
            "terminal financial evidence rejects orphan, repeated and mismatched physical completion records"
        );
    }

    #[test]
    fn terminal_cost_evidence_cannot_publish_future_work_or_forecast_quantity() {
        let (start, completion) = evidence();
        assert!(observe(&[start], &[], 19).is_err());
        let pending = observe(&[start], &[], 20).unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].started, start.event);
        assert_eq!(pending[0].completed, None);
        assert_eq!(pending[0].work_ms, 0);
        assert!(observe(&[start], &[completion], 49).is_err());
        let closed = observe(&[start], &[completion], 50).unwrap();
        assert_eq!(closed[0].completed, Some(completion.completed));
        assert_eq!(closed[0].work_ms, 30);
        eprintln!(
            "terminal starts and completions obey inclusive horizons and pending jobs expose no forecast work quantity"
        );
    }
}
