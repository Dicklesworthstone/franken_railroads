//! BDX-0061. The evaluator owns the inventory, submission clock and ledger.
//! The desk receives a single opening observation and has one decision.
mod desk;
pub(crate) mod reuse;
#[cfg(test)]
mod tests;

use super::{
    CarOrderBook, Digest, EvidenceCutId, Reporter, Scenario, Tick, capacity_table, interventions,
    open_book, run_scenario_command,
};
use crate::ledger::sha256_hex;
use desk::{Action, Decision, Input, Location, Observation, Rule};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    io::{self, Read, Write},
    process::ExitCode,
};

const SOURCE: &str = include_str!("../../../fixtures/shortline/car-orders.json");

/// This adapter has no scenario/path argument. Neither a rejected field's
/// name nor its value, count or byte offset belongs in a public diagnostic.
fn public_decision(raw: &[u8]) -> Result<Decision, &'static str> {
    const INVALID: &str = "invalid public decision input";
    if raw.len() > 4096 {
        return Err(INVALID);
    }
    let input: Input = serde_json::from_slice(raw).map_err(|_| INVALID)?;
    // Struct deserialization also accepts positional arrays. Only the named
    // public fields are part of this wire protocol.
    if serde_json::from_slice::<Value>(raw).map_err(|_| INVALID)? != json!(input) {
        return Err(INVALID);
    }
    desk::decide(input)
}

pub(crate) fn run_desk(args: &[String]) -> ExitCode {
    if !matches!(args, [flag] if flag == "--stdin") {
        println!("cargo xtask decide-order --stdin");
        return if matches!(args, [flag] if flag == "--help" || flag == "-h") {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(crate::EXIT_USAGE)
        };
    }
    let mut raw = Vec::new();
    if io::stdin().lock().take(4097).read_to_end(&mut raw).is_err() {
        eprintln!("cannot read public input");
        return ExitCode::FAILURE;
    }
    let Ok(choice) = public_decision(&raw) else {
        eprintln!("invalid public decision input");
        return ExitCode::from(crate::EXIT_USAGE);
    };
    let mut out = io::stdout().lock();
    if serde_json::to_writer(&mut out, &choice).is_err() || writeln!(out).is_err() {
        eprintln!("cannot write decision");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct World {
    mask: u8,
    encoding: u8,
    lag_ms: u8,
}

fn rule(encoding: u8) -> Rule {
    let choose = |bit: u8| {
        if encoding & bit == 0 {
            Action::SubmitNow
        } else {
            Action::DeferOnce
        }
    };
    Rule {
        if_reported: choose(1),
        if_missing: choose(2),
    }
}

// A report arriving exactly on the cursor is available. Never construct
// an observation by filtering the observer's JSON for supposedly safe keys.
fn observe(scenario: &Scenario, cursor_ms: u8) -> Result<Observation, String> {
    let mut delivered = scenario
        .inventory
        .iter()
        .filter(|c| c.car == 3 && c.reported_ms <= i64::from(cursor_ms));
    let car_3 = match delivered.next().map(|c| c.yard) {
        None => Location::Unreported,
        Some(1) => Location::Yard1,
        Some(2) => Location::Yard2,
        _ => return Err("unexpected reported yard".into()),
    };
    if delivered.next().is_some() {
        return Err("duplicate delivered car 3".into());
    }
    Ok(Observation { cursor_ms, car_3 })
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Checkpoint {
    world: World,
    scenario_sha256: String,
    input: Input,
    decision: Decision,
    opening: Value,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Pause {
        world: World,
    },
    Resume {
        world: World,
        at_ms: u8,
        checkpoint: Checkpoint,
    },
}

enum TimingRun<'a> {
    Complete,
    Pause,
    Resume { at_ms: u8, saved: &'a Checkpoint },
}

/// Probe the exact request after *both* possible deliveries. Keep this fork
/// out of the five real attempts, even if somebody changes retry semantics.
fn probe_retry(book: &CarOrderBook, reporter: &Reporter<'_>) -> Result<Value, String> {
    let original = book.result(101).ok_or("missing 101")?;
    let mut expected = reporter.order(original);
    expected["replayed"] = json!(true);
    let mut fork = book.clone();
    let retry = fork
        .assign(&[original.request], Tick::new(2))
        .map_err(|err| format!("retry: {err:?}"))?;
    let [result] = retry.orders.as_slice() else {
        return Err("wrong retry count".into());
    };
    let observed = reporter.order(result);
    if observed != expected
        || fork.utilization() != book.utilization()
        || retry.utilization != *book.utilization()
    {
        return Err("retry changed order 101 or capacity".into());
    }
    Ok(
        json!({"at_ms": 2, "order": observed, "utilization": reporter.utilization(&retry.utilization)}),
    )
}

fn rollout(world: World, mode: TimingRun<'_>) -> Result<Value, String> {
    run_book(world, mode).map(|(view, _)| view)
}

/// Keep the actual debited book behind the evaluator boundary. The two
/// fixed rules deliver the original zero/one submission experiment without
/// selecting a rule after reading the car's reporting delay.
pub(crate) fn operating_arm(
    mask: u8,
    lag_ms: u8,
    wait_ms: u8,
) -> Result<(Value, CarOrderBook), String> {
    let encoding = match wait_ms {
        0 => 0,
        1 => 3,
        _ => return Err("invalid submission tick".into()),
    };
    run_book(
        World {
            mask,
            lag_ms,
            encoding,
        },
        TimingRun::Complete,
    )
}

struct Opening {
    raw: String,
    scenario: Scenario,
    input: Input,
    choice: Decision,
}

// The same delivered observation drives both the complete replay and the
// optional comparison. Selection always precedes any protected lookup.
fn prepare(world: World) -> Result<Opening, String> {
    if world.mask >= 16 || world.lag_ms >= 3 || world.encoding >= 4 {
        return Err("invalid timing world".into());
    }
    let opening = interventions::order_input(SOURCE, world.mask, world.lag_ms, 0)?;
    let initial: Scenario = serde_json::from_str(&opening).map_err(|e| e.to_string())?;
    let input = Input {
        rule: rule(world.encoding),
        observation: observe(&initial, 0)?,
    };
    let choice = desk::decide(input)?;
    let wait = u8::from(choice.action == Action::DeferOnce);
    let (raw, scenario) = if wait == 0 {
        (opening, initial)
    } else {
        let deferred = interventions::order_input(SOURCE, world.mask, world.lag_ms, wait)?;
        let scenario = serde_json::from_str(&deferred).map_err(|e| e.to_string())?;
        (deferred, scenario)
    };

    Ok(Opening {
        raw,
        scenario,
        input,
        choice,
    })
}

fn run_book(world: World, mode: TimingRun<'_>) -> Result<(Value, CarOrderBook), String> {
    execute(world, mode, prepare(world)?)
}

fn execute(
    world: World,
    mode: TimingRun<'_>,
    opening: Opening,
) -> Result<(Value, CarOrderBook), String> {
    let Opening {
        raw,
        scenario,
        input,
        choice,
    } = opening;
    let wait = u8::from(choice.action == Action::DeferOnce);
    let (plan, dated) = scenario.timetable.expand()?;
    let capacities = capacity_table(&scenario.timetable, &dated, &scenario.capacities)?;
    let cut = EvidenceCutId::from_digest(Digest::hash(raw.as_bytes()));
    let mut book = open_book(&scenario, plan, &dated, &capacities, cut)?;
    let reporter = Reporter {
        timetable: &scenario.timetable,
        dated: &dated,
        capacities: &capacities,
    };

    // This is event-sourced restoration. Reconstruct just the committed prefix
    // on a fresh ledger, verify every field, then consume the suffix once.
    let (first, rest) = scenario.batches.split_first().ok_or("missing opening")?;
    let checkpoint = Checkpoint {
        world,
        scenario_sha256: sha256_hex(raw.as_bytes()),
        input,
        decision: choice,
        opening: reporter.submit(&mut book, first)?,
    };
    let decision = match mode {
        TimingRun::Pause => {
            return Ok((
                json!({"scope": "evaluator_only", "checkpoint": checkpoint}),
                book,
            ));
        }
        TimingRun::Resume { at_ms, saved } => {
            if saved != &checkpoint {
                return Err("stale or altered timing checkpoint".into());
            }
            if at_ms != 1 {
                return Err("expired or premature submission cursor".into());
            }
            &saved.decision
        }
        TimingRun::Complete => &checkpoint.decision,
    };
    let mut batches = vec![checkpoint.opening];
    let mut retry = None;
    for batch in rest {
        if batch.at_ms > 1 {
            retry = Some(probe_retry(&book, &reporter)?);
        }
        batches.push(reporter.submit(&mut book, batch)?);
    }
    let result = book.result(101).ok_or("no first submission")?;
    if result.evaluated_at.get() != i64::from(wait)
        || result.request.reported_at.get() != 0
        || book.results().count() != 3
    {
        return Err("changed first submission or final order coverage".into());
    }
    let filled = book
        .results()
        .filter(|r| matches!(&r.outcome, super::OrderOutcome::Planned { unfilled: 0, .. }))
        .count();
    Ok((
        json!({
            "world": world, "scenario_sha256": checkpoint.scenario_sha256,
            "actor": {"input": input, "decision": decision,
                      "subsequent": [observe(&scenario, 1)?, observe(&scenario, 2)?]},
            "submitted_ms": wait, "distinct_fills": filled,
            "batches": batches, "retry": retry.ok_or("missing retry probe")?,
        }),
        book,
    ))
}

pub(super) fn census() -> Result<Value, String> {
    census_from(|world| rollout(world, TimingRun::Complete))
}

fn census_from(
    mut trajectory: impl FnMut(World) -> Result<Value, String>,
) -> Result<Value, String> {
    let mut trajectories = Vec::with_capacity(192);
    let mut policies = Vec::with_capacity(64);
    for mask in 0..16 {
        let mut reached = Vec::new();
        for encoding in 0..4 {
            // Freeze the rule before revealing any lag. Compare only actions
            // reached under this same investment, across all three states.
            let mut actions = [0_u8; 3];
            for lag_ms in 0..3 {
                let row = trajectory(World {
                    mask,
                    encoding,
                    lag_ms,
                })?;
                actions[usize::from(lag_ms)] = match row["submitted_ms"].as_u64() {
                    Some(0) => 0,
                    Some(1) => 1,
                    _ => return Err("invalid submission time".into()),
                };
                trajectories.push(row);
            }
            let representative = reached
                .iter()
                .position(|a| a == &actions)
                .unwrap_or(reached.len());
            reached.push(actions);
            policies.push(
                json!({"mask": mask, "encoding": encoding, "rule": rule(encoding),
                "submitted_ms": actions, "representative": representative}),
            );
        }
    }
    Ok(json!({
        "schema": "frr.shortline-order-timing/v1", "scope": "evaluator_only",
        "reality": "no-claim", "source_sha256": interventions::SOURCE,
        "policies": policies, "trajectories": trajectories,
    }))
}

fn evaluate(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let result = if bytes == SOURCE.as_bytes() {
        census()?
    } else {
        let request: Request =
            serde_json::from_slice(bytes).map_err(|_| "invalid timing request or baseline")?;
        match request {
            Request::Pause { world } => rollout(world, TimingRun::Pause)?,
            Request::Resume {
                world,
                at_ms,
                checkpoint,
            } => rollout(
                world,
                TimingRun::Resume {
                    at_ms,
                    saved: &checkpoint,
                },
            )?,
        }
    };
    Ok((result, ExitCode::SUCCESS))
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    run_scenario_command("order-timing", args, evaluate)
}
