//! Quote, accept, order and allocate named empty cars in one synthetic replay.
mod commercial;
mod input;
mod report;

use frr_core::Digest;
use frr_plan_solve::empty::{
    SolveFault,
    orders::{OrderFault, bind_orders},
};
pub(crate) use input::Pool;
use input::Scenario;
use serde_json::json;
use std::{
    io::{self, Write},
    process::ExitCode,
};

const USAGE: &str = "cargo xtask fulfill-orders --scenario <scenario.json>";

fn fulfill(bytes: &[u8]) -> Result<(serde_json::Value, ExitCode), String> {
    let scenario: Scenario = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let (supply, cars, sites) = scenario.pool.supply()?;
    let commercial = commercial::prepare(
        scenario.carrier,
        scenario.pool.planning_at_ms,
        &scenario.messages,
    )?;
    let bound = bind_orders(
        &commercial.demands,
        &sites,
        scenario.pool.car_type,
        scenario.pool.planning_at_ms,
        &scenario.pool.policy(),
    )
    .map_err(|e| format!("commercial order binding: {e:?}"))?;
    let allocation = match bound.allocate(&supply, &cars) {
        Ok(allocation) => allocation,
        Err(OrderFault::Solve(SolveFault::Infeasible)) => {
            return Ok((
                json!({
                    "schema": "frr.commercial-empty-supply/v1", "status": "infeasible",
                    "reality": "no-claim", "input_digest": Digest::hash(bytes),
                    "binding_digest": bound.binding_digest(),
                    "commercial_decisions": commercial.outcomes,
                    "reason": "physical_supply_or_storage",
                }),
                ExitCode::from(3),
            ));
        }
        Err(error @ (OrderFault::Solve(SolveFault::Checker(_)) | OrderFault::Roster(_))) => {
            return Ok((
                json!({
                    "schema": "frr.commercial-empty-supply/v1", "status": "checker_failure",
                    "input_digest": Digest::hash(bytes), "fault": format!("{error:?}"),
                }),
                ExitCode::FAILURE,
            ));
        }
        Err(error) => return Err(format!("empty supply allocation: {error:?}")),
    };
    let supplied = bound
        .resolve(&allocation)
        .map_err(|e| format!("named order supply: {e:?}"))?;
    report::report(
        &scenario.pool,
        &commercial,
        &bound,
        &allocation,
        &supplied,
        Digest::hash(bytes),
    )
    .map(|report| (report, ExitCode::SUCCESS))
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let [flag, path] = args else {
        eprintln!("{USAGE}");
        return ExitCode::from(crate::EXIT_USAGE);
    };
    if flag != "--scenario" {
        eprintln!("{USAGE}");
        return ExitCode::from(crate::EXIT_USAGE);
    }
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("fulfill-orders: read {path}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let (report, status) = match fulfill(&bytes) {
        Ok(report) => report,
        Err(error) => {
            eprintln!("fulfill-orders: {error}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    let mut stdout = io::stdout().lock();
    if let Err(error) = serde_json::to_writer_pretty(&mut stdout, &report)
        .map_err(io::Error::other)
        .and_then(|()| writeln!(stdout))
    {
        eprintln!("fulfill-orders: write report: {error}");
        return ExitCode::FAILURE;
    }
    status
}
