//! Read-only, key-ordered display for the offline viewer. Routes and static
//! assignments describe the scenario. Only dispatched keys enter the timeline.
use super::duties::{Actual, RateCard};
use frr_core::key::{EntityKey, EventKey, Phase};
use frr_kernel::movement::{FuelEventKind, MovementReplay, MovementReport, MovementStage};
use frr_ledger::crew::CrewPricing;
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
        let crew = crew.map(|c| {
            let mut fields = json!({
                "engineer":c.engineer.serial().to_string(), "conductor":c.conductor.serial().to_string(),
            });
            if report["crew"].get("actual").is_some() {
                fields["assignment"] = json!(c.assignment.id.get());
                fields["assignment_version"] = json!(c.assignment.version);
            }
            fields
        });
        rows.push(json!({
            "train": run.train, "origin":format!("{:032x}", first.from.get()),
            "route":route, "carrier": run.railroad.get(),
            "cars":input["cars"], "gross_kg":input["gross_kg"],
            "length_mm":input["length_mm"], "speed_mm_per_s":input["speed_mm_per_s"],
            "crew":crew,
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

fn rate_terms(replay: &MovementReplay, card: &RateCard) -> Value {
    let mut rates = BTreeMap::new();
    for crew in replay.crew_coverage() {
        for id in [crew.engineer, crew.conductor] {
            if let Some(r) = card.rates.iter().find(|r| r.employee == id) {
                let hourly = r
                    .activities
                    .iter()
                    .map(|a| (&a.activity, a.cents_per_hour.to_string()))
                    .collect::<BTreeMap<_, _>>();
                rates.insert(
                    id.serial(),
                    json!({
                        "employee":id.serial().to_string(),"id":r.id,"version":r.version,
                        "start_cents":r.start_cents.to_string(), "rounding":r.rounding,
                        "cents_per_hour":hourly
                    }),
                );
            }
        }
    }
    json!({"digest":card.digest,"rates":rates.into_values().collect::<Vec<_>>()})
}

fn release(pricing: &CrewPricing, k: EventKey, id: EntityKey) -> Value {
    let mut components = BTreeMap::new();
    let mut known = 0_i128;
    for item in &pricing.charges {
        if item.duty.employee == id && item.earned_by == k {
            components.insert(&item.kind, json!(item.cents.to_string()));
            known += i128::from(item.cents);
        }
    }
    let mut complete = true;
    for gap in &pricing.gaps {
        if gap.duty.employee == id && gap.duty.train == k.target {
            components.insert(&gap.kind, json!(gap.reason));
            complete = false;
        }
    }
    json!({
        "employee":id.serial().to_string(),"components":components,
        "known_component_cents":known.to_string(),
        "cost_cents":complete.then(||known.to_string())
    })
}

// The two employees share one Crew commit. A transition is the key that
// opens the next activity or closes the last one. It never comes from a
// projected end time and never appears twice in the exported sequence.
fn crew_events(replay: &MovementReplay, d: &Actual) -> Result<BTreeMap<EventKey, Value>, String> {
    let mut rows = BTreeMap::new();
    for assignment in replay.crew_coverage() {
        let train = assignment.train;
        let pair = [assignment.engineer, assignment.conductor];
        let mut journals = d.journals.iter().filter(|j| j.train == train);
        let Some(a) = journals.next() else { continue };
        let b = journals.next().ok_or("incomplete crew pair")?;
        if journals.next().is_some()
            || a.employee == b.employee
            || !pair.contains(&a.employee)
            || !pair.contains(&b.employee)
            || a.assignment != assignment.assignment
            || b.assignment != assignment.assignment
            || a.reported_by != b.reported_by
            || a.closed != b.closed
            || a.open != b.open
            || a.released_by != b.released_by
        {
            return Err("inconsistent meet crew journals".into());
        }
        let mut add = |k: EventKey, stage: Value, pay: Vec<Value>| {
            let action = json!({"kind":"crew","train":train,"stage":stage,"pay":pay});
            if k.phase != Phase::Crew || k.target != train || rows.insert(k, action).is_some() {
                return Err("unexpected crew key");
            }
            Ok(())
        };
        for interval in &a.closed {
            add(
                interval.opened_by,
                json!(interval.record.activity),
                Vec::new(),
            )?;
        }
        if let Some(open) = &a.open {
            add(open.opened_by, json!(open.activity), Vec::new())?;
        }
        if let Some(k) = a.released_by {
            let pay = d
                .pricing
                .as_ref()
                .map(|p| pair.map(|id| release(p, k, id)).to_vec())
                .unwrap_or_default();
            add(k, json!("released"), pay)?;
        }
    }
    // The independent verifier can also wake during an open interval. Its
    // committed timer is its own event, never a new activity or a release.
    // The kernel audits other assignments at the same time. Count checks
    // for the event's train only here and retain them all in the report.
    let mut checks = BTreeMap::new();
    for audit in &d.transition_audits {
        let k = audit.checked_by.ok_or("missing committed crew audit key")?;
        if k.target != audit.train {
            continue;
        }
        let counts = checks.entry(k).or_insert([0usize; 3]);
        counts[0] += 1;
        counts[1] += usize::from(audit.report.has_violation());
        counts[2] += usize::from(!audit.report.incomplete_history.is_empty());
    }
    for (k, [n, violations, incomplete]) in checks {
        let action = rows.entry(k).or_insert_with(|| {
            json!({
                "kind":"crew","train":k.target,"stage":"audit","pay":[]
            })
        });
        action["checks"] = json!({"count":n,"with_violation":violations,"incomplete":incomplete});
    }
    if rows.values().any(|a| a.get("checks").is_none()) {
        return Err("crew event missing a transition audit".into());
    }
    Ok(rows)
}

fn commits(
    replay: &MovementReplay,
    result: &MovementReport,
    duties: Option<&Actual>,
) -> Result<Vec<Value>, String> {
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
    if let Some(d) = duties {
        for (k, a) in crew_events(replay, d)? {
            add(k, a)?;
        }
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
    duties: Option<&Actual>,
    card: Option<&RateCard>,
) -> Result<Value, String> {
    let units:Vec<_>=replay.track_resources().iter().map(|r|json!({
        "unit":r.unit.get(), "from":format!("{:032x}",r.from.get()), "to":format!("{:032x}",r.to.get()),
        "length_mm":r.span.length().get().to_string()
    })).collect();
    let mut sheet = json!({
        "schema": if duties.is_some() {"frr.train-sheet/v2"} else {"frr.train-sheet/v1"},
        "card":report["card"],"seed":report["seed"], "operation":report["admission"]["operation"],
        "topology_digest":report["topology_digest"], "input_digest":report["input_digest"],
        "trace":result.trace, "checkpoint_digest":report["checkpoint_digest"],
        "status":report["status"],"events":result.events,"pending":result.pending,
        "frontier":result.frontier.map(key), "fuel_enabled":report.get("fuel").is_some(),
        "trains":trains(replay,report)?, "units":units, "commits":commits(replay,result,duties)?,
    });
    if duties.is_some() {
        sheet["crew_card_digest"] = report["crew"]["plan"]["card_digest"].clone();
        sheet["crew_pay"] = json!(card.map(|c| rate_terms(replay, c)));
    }
    Ok(sheet)
}
