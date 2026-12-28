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

fn principal() -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(1),
        kind: PrincipalKind::Heuristic,
        registry_head: Digest::hash(b"frr.gen.mini-check/v1"),
    }
}

pub(super) fn check(
    store: &Evaluator,
    world: &GeneratedWorld,
    report: &mut Value,
) -> Result<(), String> {
    let scorer = store.grant(principal(), Role::Scorer);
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
    let bound = crate::family_freeze::menus::trajectory_bound([
        card.rfq_days.len(),
        filled.len(),
        week.calls.len(),
    ])?;
    report["mini"] = json!({
        "days":card.days,"rfq_days":card.rfq_days,"orders":filled.len(),"witnessed_orders":ready,
        "return_jobs":week.calls.len(),"crew_leaves":crew_leaves,"trajectory_upper_bound":bound,
    });
    Ok(())
}

/// Both entry points regenerate the other card with this evaluator and seed.
/// Report the two sealed commitments so consumers can reject a law tag
/// copied from a different pair, even for the same layout or rotation.
pub(super) fn compare(
    store: &mut Evaluator,
    world: &GeneratedWorld,
    seed: u64,
    report: &mut Value,
) -> Result<(), String> {
    let is_mini = world.report.card == frr_gen::generated::mini::ID;
    let peer = if is_mini {
        "gen:shortline/v1"
    } else {
        frr_gen::generated::mini::ID
    };
    let other = generate_world(store, peer, seed).map_err(|e| e.to_string())?;
    let (mini, parent) = if is_mini {
        (world, &other)
    } else {
        (&other, world)
    };
    let scorer = store.grant(principal(), Role::Scorer);
    let paired = store
        .mini_comparison(&scorer, &mini.sealed, &parent.sealed)
        .map_err(|e| e.to_string())?;
    let physical = parent
        .report
        .physical_cards
        .as_ref()
        .ok_or("missing parent physical cards")?;
    // MiniCard::bind commits the full parent's operating card, including
    // these physical citations. Keep its topology distinct from the parent's.
    report["comparison"] = json!({
        "shortline_world": parent.report.world_commitment,
        "mini_world": mini.report.world_commitment,
        "shortline_card": parent.report.world_card_digest,
        "mini_card": mini.report.world_card_digest,
        "physical": physical,
    });
    report["shortline_yard_digest"] = json!(paired.shortline_yard_digest);
    report["hazard_digest"] = json!(if is_mini {
        paired.hazard_digest
    } else {
        paired.shortline_hazard_digest
    });
    report["shortline_hazard_digest"] = json!(paired.shortline_hazard_digest);
    if is_mini {
        report["mini"]["horizon_ms"] = json!(paired.window.end.get() - paired.window.start.get());
        report["mini"]["hazmat_car_mm"] = json!(paired.hazmat_car_mm);
    }
    Ok(())
}
