//! Terminal occupancy and reported dwell are different observations of
//! the same log. Times are local minutes from 2026-11-14 00:00.
use super::pack::Segment;
use super::pack::{UP, hash};
use frr_claim::{
    claim::registered_refusal_by_name,
    reduce::{Contribution, RecipeBody, reduce_ratio},
    scope::{EventRuleRef, ExclusionRuleRef},
};
use frr_core::{ContentHash, quantity::Rational, refusal::Refusal};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub car: String,
    pub at: i64,
    event: String,
    pub class: Option<String>,
    train: Option<String>,
    placement: Option<String>,
    on_track: bool,
}

impl Event {
    fn rule(&self) -> EventRuleRef {
        EventRuleRef::from_digest(hash(&self.event))
    }
}

pub fn inventory(trace: &[Event], at: i64) -> usize {
    let mut present = BTreeSet::new();
    for e in trace.iter().take_while(|e| e.at <= at) {
        if e.on_track {
            present.insert(&e.car);
        } else {
            present.remove(&e.car);
        }
    }
    present.len()
}

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub visits: Vec<(String, Rational)>,
    pub hours: Rational,
    pub dwell: Rational,
    pub physical: BTreeMap<String, Rational>,
}

fn included(body: &RecipeBody, start: &Event) -> bool {
    let class = start.class.as_deref().expect("visit classification");
    if cfg!(feature = "mut-recipe-up-include-runthrough") && class == "run-through" {
        eprintln!("MUTANT_ACTIVATED: mut-recipe-up-include-runthrough (count an excluded visit)");
        return true;
    }
    !body
        .exclusions
        .contains(&ExclusionRuleRef::from_digest(hash(class)))
}

fn reported_end(body: &RecipeBody, event: &Event) -> bool {
    if cfg!(feature = "mut-recipe-up-physical-end")
        && event.placement.as_deref() == Some("constructive")
    {
        eprintln!("MUTANT_ACTIVATED: mut-recipe-up-physical-end (wait for track clearance)");
        return false;
    }
    body.end_events.contains(&event.rule())
}

fn reported_visits<'a>(trace: &'a [Event], body: &RecipeBody) -> Vec<(&'a Event, i64)> {
    assert!(trace.windows(2).all(|w| w[0].at <= w[1].at));
    let mut active = BTreeMap::new();
    let mut visits = Vec::new();
    for e in trace {
        if body.start_events.contains(&e.rule()) {
            active.entry(&e.car).or_insert(e);
        } else if reported_end(body, e)
            && let Some(start) = active.remove(&e.car)
        {
            if start.class.as_deref() == Some("run-through") {
                assert!(start.train.is_some() && start.train == e.train);
            }
            // End-week assignment is a fixture hypothesis, independent of
            // which reporting week the publisher's 2019 label designated.
            if !(1..=7 * 24 * 60 - 1).contains(&e.at) || !included(body, start) {
                continue;
            }
            visits.push((start, e.at - start.at));
        }
    }
    visits
}

#[test]
fn visit_rules_and_end_week_edges() {
    let body = UP.body();
    let visit = |arrival: &str, departure: &str, class: &str, end| {
        let start = Event {
            car: "repeated-car".into(),
            at: end - 60,
            event: arrival.into(),
            class: Some(class.into()),
            train: None,
            placement: None,
            on_track: true,
        };
        let finish = Event {
            at: end,
            event: departure.into(),
            class: None,
            on_track: false,
            placement: (departure == "customer-placement").then(|| "actual".into()),
            ..start.clone()
        };
        [start, finish]
    };
    for start in ["train-arrival", "customer-release", "interchange-receipt"] {
        for end in [
            "train-departure",
            "customer-placement",
            "interchange-offering",
            "interchange-delivery",
        ] {
            let trace = visit(start, end, "regular", 1);
            let visits = reported_visits(&trace, &body);
            assert_eq!(visits.len(), 1, "{start} to {end}");
            assert_eq!(visits[0].1, 60);
        }
    }
    for class in ["stored", "bad-order", "maintenance-of-way"] {
        let trace = visit("train-arrival", "train-departure", class, 180);
        assert!(reported_visits(&trace, &body).is_empty(), "{class}");
        assert_eq!(inventory(&trace, 150), 1);
    }
    for (at, count) in [(0, 0), (1, 1), (10079, 1), (10080, 0)] {
        let trace = visit("train-arrival", "train-departure", "regular", at);
        assert_eq!(
            reported_visits(&trace, &body).len(),
            count,
            "end minute {at}"
        );
    }
    // A second start during one visit must not reset the dwell clock.
    // A new visit by the same car after it leaves is counted separately.
    let [first, end] = visit(
        "interchange-receipt",
        "interchange-offering",
        "regular",
        120,
    );
    let repeated = Event {
        at: 75,
        ..first.clone()
    };
    let [second, left] = visit("customer-release", "train-departure", "regular", 240);
    let trace = [first, repeated, end, second, left];
    let durations: Vec<_> = reported_visits(&trace, &body)
        .into_iter()
        .map(|(_, d)| d)
        .collect();
    assert_eq!(durations, [60, 60]);
    eprintln!(
        "UP 12 event pairs, 3 exclusion classes, both edges, repeat notifications and return visits"
    );
}

fn dwell_pair(start: &Event, minutes: i64, body: &RecipeBody) -> (Contribution, Contribution) {
    let key = format!("{}@{}", start.car, start.at);
    let pop = body.reporter_perimeter;
    // Convert only the extensive numerator to car-hours.
    let mut hours = UP.cell(&key, "car-minutes", minutes, pop).part;
    hours.value = frr_claim::reduce::Quantity::new(
        Rational::new(minutes.into(), 60).unwrap(),
        frr_core::ids::UnitRef::from_digest(hash("car-hours")),
        body.numerator.unwrap(),
    );
    (hours, UP.cell(&key, "visits", 1, pop).part)
}

#[test]
fn inventory_denominator_needs_paired_support() {
    let body = UP.body();
    let trace = UP.rows::<Event>();
    let start = |car: &str| {
        trace
            .iter()
            .find(|e| e.car == car && body.start_events.contains(&e.rule()))
            .unwrap()
    };
    let (c1, v1) = dwell_pair(start("C1"), 18 * 60, &body);
    let (c2, v2) = dwell_pair(start("C2"), 30 * 60, &body);
    let (excluded, v3) = dwell_pair(start("R1"), 0, &body);
    let num = [c1, c2, excluded];
    let den = [v1, v2, v3];

    // An extra unpaired denominator is a support error. It never tests
    // whether the answer discriminates the wrong divisor from the right one.
    let err = reduce_ratio(&num[..2], &den, &body).unwrap_err();
    super::pack::check_rc(&err, 151, frr_claim::claim::ROW_INVALID_SUPPORT_OPERATION);
    assert_eq!(
        reduce_ratio(&num, &den, &body).unwrap(),
        Rational::from_integer(16)
    );
    assert_eq!(
        reduce_ratio(&num[..2], &den[..2], &body).unwrap(),
        Rational::from_integer(24)
    );
    eprintln!("UP: unpaired inventory refused, 48/3 = 16 differs from 48/2 = 24");
}

pub fn report(trace: &[Event]) -> Report {
    let body = UP.body();
    let mut arrivals = BTreeMap::new();
    let mut physical = BTreeMap::new();
    let mut visits = Vec::new();
    let mut num = Vec::new();
    let mut den = Vec::new();
    let mut hours = Rational::ZERO;
    for e in trace {
        if e.on_track {
            arrivals.entry(&e.car).or_insert(e.at);
        } else if let Some(at) = arrivals.remove(&e.car) {
            let elapsed = Rational::new((e.at - at).into(), 60).unwrap();
            let total = physical.entry(e.car.clone()).or_insert(Rational::ZERO);
            *total = total.checked_add(elapsed).unwrap();
        }
    }
    let reported = reported_visits(trace, &body);
    for &(start, minutes) in &reported {
        let (part, visit) = dwell_pair(start, minutes, &body);
        let elapsed = part.value.value;
        visits.push((start.car.clone(), elapsed));
        hours = hours.checked_add(elapsed).unwrap();
        num.push(part);
        den.push(visit);
    }
    if cfg!(feature = "mut-recipe-up-inventory-denominator") {
        // Keep the reported hours fixed, but divide by all entrants. An
        // inventory-only entrant contributes zero reported hours and one
        // visit. Omitting its numerator would trip the support guard first.
        let mut seen: BTreeSet<_> = reported.iter().map(|(e, _)| (&e.car, e.at)).collect();
        for e in trace {
            if body.start_events.contains(&e.rule()) && seen.insert((&e.car, e.at)) {
                let (zero, entrant) = dwell_pair(e, 0, &body);
                num.push(zero);
                den.push(entrant);
                eprintln!(
                    "MUTANT_ACTIVATED: mut-recipe-up-inventory-denominator (inventory entrant {})",
                    e.car
                );
            }
        }
    }
    Report {
        visits,
        hours,
        dwell: reduce_ratio(&num, &den, &body).unwrap(),
        physical,
    }
}

// A publisher label is ordered as a civil date. It is never a mapping
// to a service week, arrival definition or commitment deadline.
pub fn definition(label: &str) -> Result<Segment, ContentHash> {
    let pin = UP.segment();
    let boundary = pin
        .publisher_label
        .as_deref()
        .unwrap()
        .strip_prefix("week of ")
        .unwrap();
    if label < boundary {
        Err(pin.predecessor.expect("earlier definition is opaque"))
    } else {
        Ok(pin)
    }
}

pub fn stitch(earlier: ContentHash, current: &Segment) -> Result<(), Box<Refusal>> {
    if current.predecessor != Some(earlier) || current.continuity.is_none() {
        return Err(registered_refusal_by_name(
            "Splice without continuity",
            "no continuity witness between publisher labels",
            "UP.EP724.dwell",
        ));
    }
    Ok(())
}
