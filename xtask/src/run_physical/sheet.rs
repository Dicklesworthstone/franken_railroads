//! Read-only, key-ordered display for the offline viewer. Routes and static
//! assignments describe the scenario. Only dispatched keys enter the timeline.
use frr_core::key::{EventKey, Phase};
use frr_kernel::movement::{FuelEventKind, MovementReplay, MovementReport, MovementStage};
use serde_json::{Value, json};
use std::collections::BTreeMap;

// JS chart positions can be rounded. The event identity and cursor cannot.
fn key(k: EventKey) -> Value {
    json!({
        "t": k.t.get().to_string(), "round": k.round, "phase": k.phase,
        "target": k.target, "origin": k.origin, "oseq": k.oseq.to_string(),
    })
}

fn trains(replay: &MovementReplay, report: &Value) -> Result<Vec<Value>, String> {
    let mut rows = Vec::new();
    for run in replay.planned_runs() {
        let id = json!(run.train);
        let find = |list: &Value| list.as_array()?.iter().find(|r| r["train"] == id).cloned();
        let input = find(&report["trains"]).ok_or("sheet missing train")?;
        let power = find(&report["power"]["assignments"]);
        let crew = replay.crew_coverage().iter().find(|c| c.train == run.train);
        let first = run.steps.first().ok_or("sheet missing route")?;
        let route: Vec<_> = run.steps.iter().map(|s| s.unit.get()).collect();
        rows.push(json!({
            "train": run.train, "origin":format!("{:032x}", first.from.get()),
            "route":route, "carrier": run.railroad.get(),
            "cars":input["cars"], "gross_kg":input["gross_kg"],
            "length_mm":input["length_mm"], "speed_mm_per_s":input["speed_mm_per_s"],
            "crew": crew.map(|c| json!({
                "engineer":c.engineer.serial().to_string(), "conductor":c.conductor.serial().to_string(),
            })),
            "power":power.as_ref().map(|p| &p["units"]),
        }));
    }
    Ok(rows)
}

// Multiple locomotives can debit stock in the same commit. The elapsed
// interval starts at entry or at the last meter, never at an inferred frame.
fn quantity(kind: &FuelEventKind) -> Value {
    match kind {
        FuelEventKind::Acquired {
            supply,
            pad,
            millilitres,
        } => json!({
            "kind":"acquired", "supply":supply.to_string(), "pad":pad,
            "millilitres":millilitres.to_string(),
        }),
        FuelEventKind::Refuelled {
            refuel,
            pad,
            locomotive,
            millilitres,
        } => json!({
            "kind":"refuelled", "refuel":refuel.to_string(), "pad":pad,
            "locomotive":locomotive.serial().to_string(),"millilitres":millilitres.to_string(),
        }),
        FuelEventKind::Consumed {
            locomotive,
            train,
            unit,
            interval,
            millilitres,
            notch,
            ml_per_hour,
            ..
        } => json!({
            "kind":"consumed", "train":train, "unit":unit.get(),
            "locomotive":locomotive.serial().to_string(), "millilitres":millilitres.to_string(),
            "from_ms":interval.start.get().to_string(), "to_ms":interval.end.get().to_string(),
            "notch":notch, "ml_per_hour":ml_per_hour.to_string(),
        }),
    }
}

fn commits(replay: &MovementReplay, result: &MovementReport) -> Result<Vec<Value>, String> {
    let mut rows = BTreeMap::new();
    let mut add = |k: EventKey, action: Value| -> Result<(), String> {
        if rows.insert(k, (action, Vec::new())).is_some() {
            return Err("duplicate train sheet commit".into());
        }
        Ok(())
    };
    for (k, m) in replay.observations() {
        let stage = match m.stage {
            MovementStage::Enter => "enter",
            MovementStage::HeadExit => "head_exit",
            MovementStage::RearClear => "rear_clear",
        };
        add(
            k,
            json!({"kind":stage,"train":m.train,"step":m.step,"unit":m.unit.get()}),
        )?;
    }
    for row in replay.committed_switches() {
        let w = row.work;
        add(
            row.committed_by,
            json!({
                "kind":"switch","train":w.train,"at":format!("{:032x}", row.at.get()),
                "pick_up":w.pick_up.iter().map(|car| car.serial().to_string()).collect::<Vec<_>>(),
                "set_out":w.set_out.iter().map(|car| car.serial().to_string()).collect::<Vec<_>>(),
            }),
        )?;
    }
    for row in replay.possession_events() {
        let p = row.possession;
        add(
            row.committed_by,
            json!({
                "kind":"work","id":p.id.serial().to_string(),"stage":row.stage,
                "units":p.units.iter().map(|u|u.get()).collect::<Vec<_>>(),
            }),
        )?;
    }
    for &k in replay.fuel_action_keys() {
        let action = match k.phase {
            Phase::InfraChange => "supply",
            Phase::Grant => "refuel",
            Phase::Observe => "meter",
            _ => return Err("unknown fuel action in train sheet".into()),
        };
        add(k, json!({"kind":action}))?;
    }
    if u64::try_from(rows.len()) != Ok(result.events)
        || rows.keys().next_back().copied() != result.frontier
    {
        return Err("train sheet does not cover the entire committed prefix".into());
    }
    for event in replay.fuel_events() {
        let (_, fuel) = rows
            .get_mut(&event.committed_by)
            .ok_or("orphan fuel quantity")?;
        fuel.push(quantity(&event.kind));
    }
    Ok(rows
        .into_iter()
        .map(|(k, (action, fuel))| json!({"key":key(k),"action":action,"fuel":fuel}))
        .collect())
}

pub(super) fn project(
    replay: &MovementReplay,
    result: &MovementReport,
    report: &Value,
) -> Result<Value, String> {
    let units:Vec<_>=replay.track_resources().iter().map(|r|json!({
        "unit":r.unit.get(), "from":format!("{:032x}",r.from.get()), "to":format!("{:032x}",r.to.get()),
        "length_mm":r.span.length().get().to_string()
    })).collect();
    Ok(json!({
        "schema":"frr.train-sheet/v1",
        "card":report["card"],"seed":report["seed"], "operation":report["admission"]["operation"],
        "topology_digest":report["topology_digest"], "input_digest":report["input_digest"],
        "trace":result.trace, "checkpoint_digest":report["checkpoint_digest"],
        "status":report["status"],"events":result.events,"pending":result.pending,
        "frontier":result.frontier.map(key), "fuel_enabled":report.get("fuel").is_some(),
        "trains":trains(replay,report)?, "units":units, "commits":commits(replay,result)?,
    }))
}
