//! The same post-mask action identities for F-02, SL1-M1-CAND and the oracle.
//! Nothing here takes an evaluator handle, a private reservation or a world.
use frr_core::{
    key::EntityKey,
    quantity::{Rational, Rounding},
    time::{Tick, TickInterval},
};
use frr_yard::{
    TrackId, YardState,
    maneuver::{ManeuverRules, ManeuverStep, ManeuverWitness, StepFacts},
};
use serde::Serialize;
use std::collections::BTreeSet;

pub const KINDS: [&str; 3] = ["commercial.rfq/1", "car.order/1", "crew.call/1"];
pub const MENUS: [&[&str]; 3] = [
    &[
        "list",
        "marked-c3-in-band",
        "band-ceiling",
        "decline-if-unserved",
    ],
    &["nearest-1", "nearest-2", "earliest-1", "earliest-2"],
    &["first-eligible", "second-eligible"],
];
pub const MAX_CALLS: [usize; 3] = [2, 6, 7];
pub const MAX_TERMINALS: u64 = 10_000_000;

/// Only reachable widths count. No symmetry, pruning, cache hit or early
/// stop earns a wider mask. The replacement DP would need its own review.
pub fn trajectory_bound(calls: [usize; 3]) -> Result<u64, &'static str> {
    let mut product = 1_u64;
    for ((n, limit), menu) in calls.into_iter().zip(MAX_CALLS).zip(MENUS) {
        if n > limit || menu.is_empty() {
            return Err("changed mini decision count or empty menu");
        }
        let factor = (menu.len() as u64)
            .checked_pow(n as u32)
            .ok_or("menu overflow")?;
        product = product
            .checked_mul(factor)
            .filter(|p| *p <= MAX_TERMINALS)
            .ok_or("independent finite-state program required")?;
    }
    Ok(product)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Ratio {
    pub numerator: u32,
    pub denominator: u32,
}

/// HYPOTHESIS, additional fraction of C3. Consumers take this from the
/// registered v1 definition. The worked USD example is not a price floor.
pub const RFQ_MARKUP: Ratio = Ratio {
    numerator: 1,
    denominator: 10,
};
pub const TIME_TO_PLACE: &str = "from decision to completion of the customer Spot step from the reported car location, published local schedule and serving-track ManeuverWitness; half-open order window; exclude infeasible cars before ranking; break ties by EntityKey, stable union by distance then time";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub list: u64,
    pub c3: u64,
    pub floor: u64,
    pub ceiling: u64,
    pub tariff_served: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quote {
    List(u64),
    MarkedC3(u64),
    Ceiling(u64),
    Decline,
}

/// Per-car cents. Retain the named answers at a clipping tie so leaf
/// membership still distinguishes a tariff decision from a C3 decision.
pub fn rfq(offer: Offer) -> Result<Vec<Quote>, &'static str> {
    let Offer {
        list,
        c3,
        floor,
        ceiling,
        tariff_served,
    } = offer;
    if floor == 0 || !(floor..=ceiling).contains(&list) {
        return Err("invalid mini tariff band or list rate");
    }
    let Ratio {
        numerator,
        denominator,
    } = RFQ_MARKUP;
    let (rate, _) = Rational::new(
        i128::from(c3) * (i128::from(numerator) + i128::from(denominator)),
        u128::from(denominator),
    )
    .and_then(|x| x.rounded(Rounding::HalfEven))
    .map_err(|_| "invalid C3 markup")?;
    let cents = rate.clamp(i128::from(floor), i128::from(ceiling)) as u64;
    let mut actions = vec![
        Quote::List(list),
        Quote::MarkedC3(cents),
        Quote::Ceiling(ceiling),
    ];
    if !tariff_served {
        actions.push(Quote::Decline);
    }
    Ok(actions)
}

/// Each delivered record names a suitable empty. Missing placement proof
/// means the car cannot be offered even when it is closest to the customer.
#[derive(Clone, Copy, Debug)]
pub struct ReportedEmpty {
    pub car: EntityKey,
    pub distance_mm: u64,
    pub spot_finish: Option<Tick>,
}

/// Read the placement time from a published local plan. Admission checks
/// the matching customer, service and return separately. A car is spotted
/// when the transfer finishes, even if power must work its way back later.
pub fn witnessed_spot(
    car: EntityKey,
    serving: TrackId,
    reported: &YardState,
    witness: &ManeuverWitness,
    rules: &ManeuverRules,
) -> Option<Tick> {
    let mut cursor = StepFacts::new(witness, reported, reported.layout(), rules).ok()?;
    let mut placed = None;
    for step in &witness.steps {
        cursor.advance().ok()?;
        if let ManeuverStep::Spot { cars, track } = step
            && *track == serving
            && cars.contains(&car)
            && placed.replace(cursor.time()).is_some()
        {
            return None;
        }
    }
    placed
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Fill(EntityKey),
    Decline,
}

pub fn car_order(
    at: Tick,
    window: TickInterval,
    reported: &[ReportedEmpty],
) -> Result<Vec<Order>, &'static str> {
    if window.is_empty() {
        return Err("empty or inverted mini order window");
    }
    let mut seen = BTreeSet::new();
    let mut eligible = Vec::new();
    for report in reported {
        if report.car.kind().code() != 3 || !seen.insert(report.car) {
            return Err("duplicate or non-car report");
        }
        if let Some(spot) = report.spot_finish
            && spot >= at
            && window.contains(spot)
        {
            eligible.push((report.car, report.distance_mm, spot));
        }
    }
    if eligible.is_empty() {
        return Ok(vec![Order::Decline]);
    }
    eligible.sort_unstable_by_key(|&(car, distance, _)| (distance, car));
    let mut actions: Vec<_> = eligible.iter().take(2).map(|e| Order::Fill(e.0)).collect();
    // Subtracting the common decision tick cannot change this order.
    // Comparing absolute ticks also covers intervals wider than i64::MAX.
    eligible.sort_unstable_by_key(|&(car, _, spot)| (spot, car));
    for (car, ..) in eligible.into_iter().take(2) {
        if !actions.contains(&Order::Fill(car)) {
            actions.push(Order::Fill(car));
        }
    }
    Ok(actions)
}

pub type Pair = [EntityKey; 2];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    Assign(Pair),
    HoldAndRaiseHosRisk,
}

/// Input is in board turn order, after checking both members through final
/// release. Never take the first two employees and pair them across turns.
pub fn crew_call(board: &[Pair]) -> Result<Vec<Call>, &'static str> {
    if board.is_empty() {
        return Ok(vec![Call::HoldAndRaiseHosRisk]);
    }
    let mut rosters = BTreeSet::new();
    if board.iter().any(|pair| {
        pair[0] == pair[1] || pair.iter().any(|e| e.kind().code() != 8) || !rosters.insert(*pair)
    }) {
        return Err("duplicate or incomplete mini roster");
    }
    Ok(board
        .iter()
        .take(MENUS[2].len())
        .copied()
        .map(Call::Assign)
        .collect())
}
