//! Evaluator-side consumers for gen:shortline-mini/v1. The CLI releases
//! aggregate counts and pair-scoped comparison tags only.
mod crew;
mod switching;
#[cfg(test)]
mod tests;

use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    time::Tick,
};
use frr_gen::{
    generated::{GeneratedWorld, generate_world, mini::DAYS},
    world::{Evaluator, Role},
};
use serde_json::{Value, json};

pub(super) fn check(
    store: &mut Evaluator,
    world: &GeneratedWorld,
    report: &mut Value,
    discovery: Option<u64>,
) -> Result<(), String> {
    let scorer = store.grant(
        PrincipalRef {
            id: PrincipalId::new(1),
            kind: PrincipalKind::Heuristic,
            registry_head: Digest::hash(b"frr.gen.mini-check/v1"),
        },
        Role::Scorer,
    );
    let answer = store
        .open(&scorer, &world.sealed)
        .map_err(|_| "mini scorer grant refused")?;
    let t = answer.generated.ok_or("missing mini tables")?;
    let card = t.mini_card().map_err(|e| e.to_string())?;
    let week = crew::Week::build(t, world.report.world_card_digest)?;
    let crew_leaves = week.prove()?;
    let masks = switching::masks(t, answer.operating)?;
    let ready = masks.values().filter(|mask| mask.contains(&true)).count();
    // This is an all-accepted reference path. Prices above the actual
    // private reservation or declined RFQs cannot release an order.
    let end = Tick::new(i64::from(DAYS) * 86_400_000 - 1);
    let filled = t
        .released_orders(end, [Some(1); 2])
        .map_err(|e| e.to_string())?;
    let declined = t
        .released_orders(end, [None; 2])
        .map_err(|e| e.to_string())?;
    if card.rfq_days != [1, 4]
        || filled.len() != 6
        || !declined.is_empty()
        || masks.len() != filled.len()
        || ready != filled.len()
        || !filled.iter().all(|o| masks.contains_key(&o.key))
        || crew_leaves != 128
    {
        return Err("reference orders or crew calls missing from mini legal mask".into());
    }
    // Bound the desks with the filed limits, without enumerating a policy
    // or claiming that every price or car is feasible.
    let bound = crew_leaves * 4usize.pow((card.rfq_days.len() + filled.len()) as u32);
    report["mini"] = json!({
        "days":card.days,"rfq_days":card.rfq_days,"orders":filled.len(),"witnessed_orders":ready,
        "return_jobs":week.calls.len(),"crew_leaves":crew_leaves,"trajectory_upper_bound":bound,
    });
    if let Some(seed) = discovery {
        let parent = generate_world(store, "gen:shortline/v1", seed).map_err(|e| e.to_string())?;
        let paired = store
            .mini_comparison(&scorer, &world.sealed, &parent.sealed)
            .map_err(|e| e.to_string())?;
        report["shortline_yard_digest"] = json!(paired.shortline_yard_digest);
        report["hazard_digest"] = json!(paired.hazard_digest);
        report["shortline_hazard_digest"] = json!(paired.shortline_hazard_digest);
        report["mini"]["horizon_ms"] = json!(paired.window.end.get() - paired.window.start.get());
        report["mini"]["hazmat_car_mm"] = json!(paired.hazmat_car_mm);
    }
    Ok(())
}
