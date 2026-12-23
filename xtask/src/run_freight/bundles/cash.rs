//! BDX-0065. Price completed work, then compare the customer books on a
//! common clock. All commercial and operating facts stay on the evaluator side.
mod audit;
mod comparison;
mod journal;
#[cfg(test)]
mod tests;

use super::{Arm, Boundary, Denial, FIXTURE, RunRequest, World, calendar::Customer};
use crate::{dispatch_freight::run_scenario_command, ledger::sha256_hex};
use frr_econ::pricing::{RateBasis, RateCard, price_episode};
use frr_ledger::{Management, Recognition, Settlement, project};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    process::ExitCode,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Contract {
    source: Customer,
    currency: String,
    delay: bool,
    rate: RateCard,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Example {
    opening_cents: i64,
    completed_ms: i64,
    common_cents: u64,
    low_cents: u64,
    high_cents: u64,
    switch_cents: u64,
    unpaid_cents: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Terms {
    physical_sha256: String,
    first_ms: i64,
    second_ms: i64,
    delayed_ms: i64,
    contracts: Vec<Contract>,
    example: Example,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Study {
    Cell { lag_ms: u8, wait_ms: u8 },
    Pair { arm: Arm },
    Substitution { reverse: bool, delay: bool },
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Cut {
    FirstCollection,
    #[default]
    Close,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    terms: Terms,
    study: Study,
    #[serde(default)]
    through: Cut,
    resume: Option<Value>,
}

fn cents(value: u64) -> Result<i64, String> {
    i64::try_from(value).map_err(|_| "amount exceeds signed USD cents".into())
}

fn plus(a: i64, b: i64) -> Result<i64, String> {
    a.checked_add(b).ok_or_else(|| "USD cent overflow".into())
}

fn difference(a: i64, b: i64) -> Result<i64, String> {
    a.checked_sub(b)
        .ok_or_else(|| "USD cent difference overflow".into())
}

impl Terms {
    fn contract(&self, id: u64) -> Result<&Contract, String> {
        self.contracts
            .iter()
            .find(|c| c.source.order == id)
            .ok_or_else(|| format!("no signed customer map for order {id}"))
    }

    fn validate(&self, world: &World) -> Result<(), String> {
        if sha256_hex(FIXTURE.as_bytes()) != self.physical_sha256 {
            return Err("unmatched physical basis".into());
        }
        if self.contracts.len() != world.accounts.len() {
            return Err("incomplete customer map".into());
        }
        for account in &world.accounts {
            let contract = self.contract(account.order)?;
            if contract.source != *account
                || contract.currency.len() != 3
                || !contract.currency.bytes().all(|c| c.is_ascii_uppercase())
            {
                return Err(format!(
                    "customer map or currency differs for order {}",
                    account.order
                ));
            }
        }
        if self.first_ms <= world.opening_ms.get()
            || self
                .first_ms
                .checked_add(2)
                .is_none_or(|at| at >= self.second_ms)
            || self.second_ms > world.horizon_ms.get()
            || self.delayed_ms <= world.horizon_ms.get()
            || self.example.completed_ms < world.opening_ms.get()
            || self.example.completed_ms >= self.first_ms
        {
            return Err("invalid inclusive collection calendar".into());
        }
        Ok(())
    }
}

/// The two cuts share the same external information and terms. A restart
/// reconstructs the prefix from those inputs and verifies every open item,
/// including unapplied cash, before projecting the remainder.
fn run_study(request: &Request, through: Cut, world: &World) -> Result<Value, String> {
    let terms = &request.terms;
    let until = match through {
        Cut::FirstCollection => plus(terms.first_ms, 1)?,
        Cut::Close => world.horizon_ms.get(),
    };
    let mut arms = Vec::new();
    let run = |mut arm: Arm| -> Result<comparison::Outcome, String> {
        // Only the no-investment control is exempt from staging. Pass
        // every intervention through the operating day's own validation.
        let exposure = arm.denial;
        if exposure == Denial::StageTrack && arm.mask == 0 {
            arm.denial = Denial::None;
        }
        let physical = super::execute(&RunRequest {
            world: world.clone(),
            case: arm,
            through: Boundary::Complete,
            resume: None,
        })?;
        let day: journal::CompletedDay =
            serde_json::from_value(physical).map_err(|e| format!("operating facts: {e}"))?;
        let source = json!({"case":arm,"outside_event":exposure,"input":day.input,
            "rule_encoding":arm.wait_ms*3,"clock_ms":world.horizon_ms.get()});
        let book = journal::Journal::operating(terms, &day, until)?;
        comparison::outcome(terms, until, source, book)
    };
    match request.study {
        Study::Cell { lag_ms, wait_ms } => {
            for mask in 0..16 {
                arms.push(run(Arm {
                    mask,
                    lag_ms,
                    wait_ms,
                    denial: Denial::None,
                })?);
            }
        }
        Study::Pair { arm } => {
            if arm.mask == 0 || arm.mask > 15 {
                return Err("comparison requires an intervention".into());
            }
            arms.push(run(Arm { mask: 0, ..arm })?);
            arms.push(run(arm)?);
        }
        Study::Substitution { reverse, delay } => {
            for substitute in [false, true] {
                let source = json!({"authored_exchange":true,"substitute":substitute,
                    "reverse":reverse,"delay":delay});
                let book =
                    journal::Journal::substitution(terms, substitute, reverse, delay, until)?;
                arms.push(comparison::outcome(terms, until, source, book)?);
            }
        }
    }
    let comparison = comparison::compare(&arms, through)?;
    Ok(
        json!({"schema":"frr.bundle-cash/v1","scope":"evaluator_only","reality":"no-claim",
        "currency":"USD","unit":"cent","authority":"synthetic_management",
        "basis":super::digest((terms,request.study))?,"study":request.study,
        "through":through,"through_ms":until,"horizon_ms":world.horizon_ms.get(),
        "allocation":"equal_whole_cents_per_order_with_unallocated_remainder",
        "arms":arms,"comparison":comparison}),
    )
}

fn report(request: &Request) -> Result<Value, String> {
    let fixture: RunRequest = serde_json::from_str(FIXTURE).map_err(|e| e.to_string())?;
    fixture.world.validate()?;
    request.terms.validate(&fixture.world)?;
    if let Some(saved) = &request.resume
        && (request.through != Cut::Close
            || *saved != run_study(request, Cut::FirstCollection, &fixture.world)?)
    {
        return Err("stale or altered settlement checkpoint".into());
    }
    run_study(request, request.through, &fixture.world)
}

fn evaluate(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let request: Request =
        serde_json::from_slice(bytes).map_err(|e| format!("settlement scenario: {e}"))?;
    Ok((report(&request)?, ExitCode::SUCCESS))
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    run_scenario_command("bundle-cash", args, evaluate)
}
