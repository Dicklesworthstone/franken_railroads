//! BDX-0067. Bounded comparison for the closed, protected Shortline roster.
//! The normal allocator, operating book, and public desk cannot use this cache.
mod cache;
#[cfg(test)]
mod tests;

use super::super::{Stage, assign_observed, bundles, interventions, run_scenario_command};
use super::{Action, SOURCE, TimingRun, World, census, census_from, execute, observe, prepare};
use crate::ledger::sha256_hex;
use cache::{Cache, MAX_BYTES, Scope};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{process::ExitCode, time::Instant};

const OUTPUT: &str = "frr.shortline-reuse/v1";

#[derive(Debug, Deserialize)]
enum Schema {
    #[serde(rename = "frr.shortline-reuse-request/v1")]
    V1,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum View {
    Grid,
    Interactions,
    Policies,
}

impl View {
    fn count(self) -> usize {
        if self == Self::Policies { 192 } else { 96 }
    }

    fn slice(self, id: usize) -> usize {
        if self == Self::Policies {
            id % 12
        } else {
            id / 16
        }
    }
}

#[derive(Default, Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum CacheMode {
    #[default]
    Off,
    Reuse,
    Validate,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    schema: Schema,
    view: View,
    #[serde(default)]
    mode: CacheMode,
    visit: Option<Vec<usize>>,
    max_arms: Option<usize>,
    masks_per_slice: Option<usize>,
    retained_bytes: Option<usize>,
    #[serde(default)]
    evict_oldest: bool,
    #[serde(default)]
    profile: bool,
}

fn scope(projection: &'static str, submitted_ms: u8) -> Scope {
    Scope {
        world: interventions::SOURCE,
        actor: "shortline-evaluator/v1",
        permission: "protected-replay-only/v1",
        projection,
        policy: 1,
        cursor_ms: 0,
        submitted_ms,
    }
}

// Only requested diagnostics go to stderr. Neither elapsed time nor host
// state can select an arm, affect a hit, or enter the semantic result.
#[derive(Default, Serialize)]
struct Profile {
    parse_ns: u128,
    prepare_ns: u128,
    submit_ns: u128,
    project_ns: u128,
    interaction_ns: u128,
    serialize_ns: u128,
    measured_arms: usize,
}

impl Profile {
    fn assignment(&mut self, raw: &str) -> Result<(Value, ExitCode), String> {
        self.measured_arms += 1;
        let mut previous = Instant::now();
        assign_observed(raw.as_bytes(), |stage| {
            let now = Instant::now();
            let bucket = match stage {
                Stage::Parse => &mut self.parse_ns,
                Stage::Prepare => &mut self.prepare_ns,
                Stage::Submit => &mut self.submit_ns,
                Stage::Project => &mut self.project_ns,
            };
            *bucket += now.duration_since(previous).as_nanos();
            previous = now;
        })
    }
}

fn protected_grid(raw: &str, profile: &mut Option<Profile>) -> Result<Value, String> {
    let (report, status) = match profile {
        Some(clock) => clock.assignment(raw)?,
        None => super::super::assign(raw.as_bytes())?,
    };
    if status != ExitCode::SUCCESS || report["unique_order_count"] != 3 {
        return Err("incomplete assignment report".into());
    }
    let scenario = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    let attempts = interventions::history(&scenario, &report)?;
    let mut body = json!({"scenario_sha256":sha256_hex(raw.as_bytes())});
    body["report"] = report;
    body["attempts"] = Value::Array(attempts);
    Ok(body)
}

fn grid_arm(
    ordinal: usize,
    cache: &mut Cache,
    profile: &mut Option<Profile>,
) -> Result<Value, String> {
    let mask = (ordinal % 16) as u8;
    let wait = (ordinal / 16 % 2) as u8;
    let lag = (ordinal / 32) as u8;
    let raw = interventions::order_input(SOURCE, mask, lag, wait)?;
    let binding = scope("frr.car-orders/v1", wait);
    let mut row = cache.evaluate(ordinal, binding, &raw, || protected_grid(&raw, profile))?;
    // These fields identify the particular experiment, even when staging is
    // absent and a change in the lag parameter cannot affect the book.
    row["context_id"] = json!(format!("shortline-v1-lag{lag}-wait{wait}-mask{mask:02}"));
    row["mask"] = json!(mask);
    row["lag_ms"] = json!(lag);
    row["wait_ms"] = json!(wait);
    row["scenario_json"] = Value::String(raw);
    Ok(row)
}

fn policy_arm(ordinal: usize, cache: &mut Cache) -> Result<Value, String> {
    let world = World {
        mask: (ordinal / 12) as u8,
        encoding: (ordinal / 3 % 4) as u8,
        lag_ms: (ordinal % 3) as u8,
    };
    let opening = prepare(world)?;
    let raw = opening.raw.clone();
    let action = u8::from(opening.choice.action == Action::DeferOnce);
    let mut binding = scope("frr.shortline-order-timing/v1", action);
    binding.cursor_ms = opening.choice.cursor_ms;
    binding.policy = opening.choice.policy_version;
    // Rule encodings may coincide on this observation. Rebuild the actor
    // view from delivered facts every time, including the two later reports.
    let actor = json!({"input": opening.input, "decision": opening.choice,
        "subsequent": [observe(&opening.scenario,1)?, observe(&opening.scenario,2)?]});
    let mut row = cache.evaluate(ordinal, binding, &raw, || {
        let (mut full, _) = execute(world, TimingRun::Complete, opening)?;
        let body = full.as_object_mut().ok_or("missing timing projection")?;
        if body.remove("actor").as_ref() != Some(&actor)
            || body.remove("world") != Some(json!(world))
        {
            return Err("wrong trajectory binding".into());
        }
        Ok(full)
    })?;
    row["world"] = json!(world);
    row["actor"] = actor;
    Ok(row)
}

fn finish(
    view: View,
    mut rows: Vec<Value>,
    profile: &mut Option<Profile>,
) -> Result<Value, String> {
    if view == View::Policies {
        return census_from(|w| {
            let id = usize::from(w.mask) * 12 + usize::from(w.encoding) * 3 + usize::from(w.lag_ms);
            let row = rows[id].take();
            if row["world"] != json!(w) {
                return Err("mixed policy census".into());
            }
            Ok(row)
        });
    }
    let mut grid = json!({
        "schema":"frr.shortline-order-interventions/v1", "reality":"no-claim",
        "scope":"evaluator_only", "source_sha256":interventions::SOURCE,
        "bits":{"F":1,"S":2,"E":4,"L":8},
    });
    grid["cases"] = Value::Array(rows);
    if view == View::Grid {
        return Ok(grid);
    }
    let start = profile.as_ref().map(|_| Instant::now());
    let result = bundles::explain(&grid)?;
    if let (Some(at), Some(p)) = (start, profile) {
        p.interaction_ns = at.elapsed().as_nanos();
    }
    Ok(result)
}

fn cold(view: View) -> Result<(Value, ExitCode), String> {
    if view == View::Policies {
        return Ok((census()?, ExitCode::SUCCESS));
    }
    let (grid, code) = interventions::compare(SOURCE.as_bytes())?;
    if view == View::Interactions {
        return Ok((bundles::explain(&grid)?, code));
    }
    Ok((grid, code))
}

fn run_job(request: Request) -> Result<(Value, ExitCode), String> {
    let Request {
        schema: Schema::V1,
        view,
        mode,
        visit,
        max_arms,
        masks_per_slice,
        retained_bytes,
        evict_oldest,
        profile,
    } = request;
    if mode == CacheMode::Off {
        return cold(view);
    }
    let count = view.count();
    let order = visit.unwrap_or_else(|| (0..count).collect());
    let mut seen = vec![false; count];
    if order.len() != count
        || order
            .iter()
            .any(|&id| id >= count || std::mem::replace(&mut seen[id], true))
    {
        return Err("visit must be a permutation of the complete roster".into());
    }
    let arms = max_arms.unwrap_or(count).min(count);
    let masks = masks_per_slice.unwrap_or(16).min(16);
    let limit = retained_bytes.unwrap_or(MAX_BYTES).min(MAX_BYTES);
    let mut clock = profile.then(Profile::default);
    let mut cache = Cache::new(count, limit, mode == CacheMode::Validate);
    cache.evict_oldest = evict_oldest;
    let mut rows = vec![Value::Null; count];
    let mut slices = vec![0usize; count / 16];
    let mut stopped = None;
    for (i, ordinal) in order.into_iter().enumerate() {
        let slice = view.slice(ordinal);
        if i >= arms || slices[slice] >= masks {
            stopped = Some("work_budget");
            break;
        }
        let row = if view == View::Policies {
            policy_arm(ordinal, &mut cache)?
        } else {
            grid_arm(ordinal, &mut cache, &mut clock)?
        };
        if cache.work.first_difference.is_some() {
            stopped = Some("semantic_mismatch");
            break;
        }
        rows[ordinal] = row;
        slices[slice] += 1;
    }
    let done: usize = slices.iter().sum();
    let mut summary = json!({
        "schema": OUTPUT, "scope": "evaluator_only", "reality": "no-claim",
        "mode": mode, "view": view, "incumbent_changed": false,
        "source_sha256": interventions::SOURCE, "reason": stopped,
        "budget": {"arms": arms,"masks_per_slice": masks,"retained_bytes":limit},
        "coverage": {"enrolled": count, "completed": done, "missing": count-done, "slices": slices},
        "work": cache.work,
    });
    if stopped.is_some() || done != count {
        summary["status"] = json!("unresolved");
        // No partial tables or policy rankings are externally visible.
        return Ok((summary, ExitCode::from(crate::EXIT_USAGE)));
    }
    let output = finish(view, rows, &mut clock)?;
    if let Some(mut times) = clock {
        let now = Instant::now();
        serde_json::to_writer_pretty(std::io::sink(), &output).map_err(|e| e.to_string())?;
        times.serialize_ns = now.elapsed().as_nanos();
        eprintln!(
            "{}",
            json!({"schema":"frr.shortline-reuse-profile/v1","view":view,"phases":times})
        );
    }
    summary["status"] = json!("resolved");
    summary["result"] = output;
    Ok((summary, ExitCode::SUCCESS))
}

fn evaluate(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    if bytes == SOURCE.as_bytes() {
        return interventions::compare(bytes);
    }
    if bytes.len() > 16 * 1024 {
        return Err("oversized reuse request".into());
    }
    let value: Request = serde_json::from_slice(bytes).map_err(|_| "invalid reuse request")?;
    if !bytes.trim_ascii_start().starts_with(b"{") {
        return Err("expected named request".into());
    }
    run_job(value)
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    run_scenario_command("bundle-reuse", args, evaluate)
}
