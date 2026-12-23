//! BDX-0058. Evaluator-only comparison of one versioned Shortline scenario.
//! Input bytes determine the book's evidence cut. Return those exact bytes
//! so each arm can also be run through the standalone assignment command.
use super::{assign, run_scenario_command};
use crate::ledger::sha256_hex;
use serde_json::{Value, json};
use std::{collections::BTreeMap, process::ExitCode};

pub(super) const SOURCE: &str = "18d803261fdaa649d9a50fdac19718db6a0c707f8cd0a519a906f1fe5197ab5e";
const SERVICES: [(&str, u8); 3] = [
    ("empty-feeder", 1),
    ("mill-loaded", 4),
    ("mill-late-loaded", 8),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Arm {
    lag: u8,
    wait: u8,
    mask: u8,
}

fn roster() -> impl DoubleEndedIterator<Item = Arm> {
    (0..3).flat_map(|lag| {
        (0..2).flat_map(move |wait| (0..16).map(move |mask| Arm { lag, wait, mask }))
    })
}

/// Resume and single-world requests do not go through the full comparator.
/// Reuse its exact input transformation and require the same pinned roster.
pub(super) fn order_input(source: &str, mask: u8, lag: u8, wait: u8) -> Result<String, String> {
    if sha256_hex(source.as_bytes()) != SOURCE {
        return Err("changed Shortline v1 baseline".into());
    }
    let arm = Arm { lag, wait, mask };
    if !roster().any(|candidate| candidate == arm) {
        return Err("invalid Shortline timing or mask".into());
    }
    arm.input(source)
}

impl Arm {
    fn id(self) -> String {
        format!(
            "shortline-v1-lag{}-wait{}-mask{:02}",
            self.lag, self.wait, self.mask
        )
    }

    fn input(self, source: &str) -> Result<String, String> {
        if self.mask == 0 && self.wait == 0 {
            return Ok(source.to_owned());
        }
        let mut v: Value = serde_json::from_str(source).map_err(|e| e.to_string())?;
        for (service, bit) in SERVICES {
            if self.mask & bit != 0 {
                let capacity = v["capacities"]
                    .as_array_mut()
                    .and_then(|rows| rows.iter_mut().find(|row| row["service"] == service))
                    .ok_or_else(|| format!("missing capacity for {service}"))?;
                let cars = capacity["cars"].as_u64().ok_or("invalid capacity")?;
                capacity["cars"] = json!(cars + 1);
            }
        }
        if self.mask & 2 != 0 {
            let car = v["inventory"]
                .as_array_mut()
                .and_then(|rows| rows.iter_mut().find(|row| row["car"] == 3))
                .ok_or("missing car 3")?;
            car["yard"] = json!(2);
            car["reported_ms"] = json!(self.lag);
        }
        if self.wait == 1 {
            let batches = v["batches"].as_array_mut().ok_or("missing batches")?;
            let orders = batches[0]["orders"]
                .as_array_mut()
                .ok_or("missing initial orders")?;
            let i = orders
                .iter()
                .position(|o| o["id"] == 101)
                .ok_or("missing order 101")?;
            let order = orders.remove(i);
            batches.insert(1, json!({"at_ms": self.wait, "orders": [order]}));
        }
        Ok(v.to_string())
    }

    fn replay(self, source: &str) -> Result<Value, String> {
        let input = self.input(source)?;
        let (report, status) = assign(input.as_bytes())?;
        if status != ExitCode::SUCCESS || report["unique_order_count"] != 3 {
            return Err("incomplete assignment report".into());
        }
        let scenario: Value = serde_json::from_str(&input).map_err(|e| e.to_string())?;
        let attempts = history(&scenario, &report)?;
        Ok(json!({
            "context_id": self.id(), "lag_ms": self.lag, "wait_ms": self.wait, "mask": self.mask,
            "scenario_json": input, "scenario_sha256": sha256_hex(input.as_bytes()),
            "attempts": attempts, "report": report,
        }))
    }
}

// There is one dated section per service in this pinned fixture. Attribute
// its debit to the first accepted assignment only. Reconcile with the book
// after *every* atomic batch. No path search or selection is repeated here.
pub(super) fn history(scenario: &Value, report: &Value) -> Result<Vec<Value>, String> {
    let mut left = BTreeMap::new();
    for c in scenario["capacities"]
        .as_array()
        .ok_or("missing capacities")?
    {
        left.insert(
            c["service"].as_str().ok_or("service")?,
            c["cars"].as_u64().ok_or("cars")?,
        );
    }
    let mut attempts = vec![];
    let batches = report["batches"].as_array().ok_or("missing results")?;
    let inputs = scenario["batches"].as_array().ok_or("missing inputs")?;
    if batches.len() != inputs.len() {
        return Err("missing batch".into());
    }
    for (input, batch) in inputs.iter().zip(batches) {
        let requests = input["orders"].as_array().ok_or("missing requests")?;
        let results = batch["orders"].as_array().ok_or("missing orders")?;
        if input["at_ms"] != batch["at_ms"] || results.len() != requests.len() {
            return Err("incomplete order batch".into());
        }
        for order in results {
            let request = requests
                .iter()
                .find(|r| order["order"].as_str() == Some(r["id"].to_string().as_str()))
                .ok_or("result lacks request")?;
            let before = left.clone();
            let state = if order["replayed"] == true {
                "replayed"
            } else if order["status"] == "awaiting_report" {
                "pending"
            } else {
                for car in order["assignments"]
                    .as_array()
                    .ok_or("missing assignments")?
                {
                    for trip in [&car["empty"], &car["loaded"]] {
                        if trip.is_null() {
                            continue;
                        }
                        for leg in trip["legs"].as_array().ok_or("missing legs")? {
                            let service = leg["name"].as_str().ok_or("leg service")?;
                            let places = left.get_mut(service).ok_or("unknown leg service")?;
                            *places = places.checked_sub(1).ok_or("overbooked service")?;
                        }
                    }
                }
                if order["unfilled_cars"] == 0 {
                    "filled"
                } else {
                    "accepted_shortfall"
                }
            };
            attempts.push(json!({
                "order": order["order"], "site": order["site"], "shipment": order["shipment"],
                "promise": order["promise"], "reported_ms": request["reported_ms"],
                "submitted_ms": input["at_ms"], "evaluated_at_ms": order["evaluated_at_ms"],
                "state": state, "remaining_before": before, "remaining_after": left,
            }));
        }
        let usage = batch["utilization"]
            .as_array()
            .ok_or("missing utilization")?;
        let mut observed = BTreeMap::new();
        for u in usage {
            observed.insert(
                u["service"].as_str().ok_or("usage service")?,
                u["available_cars"].as_u64().ok_or("available cars")?,
            );
        }
        if usage.len() != left.len() || observed != left {
            return Err(format!(
                "capacity mismatch at {} ms: {observed:?} vs {left:?}",
                batch["at_ms"]
            ));
        }
    }
    Ok(attempts)
}

pub(super) fn compare(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let actual = sha256_hex(bytes);
    if actual != SOURCE {
        return Err(format!(
            "Shortline v1 needs SHA-256 {SOURCE}, got {actual}. Version a changed scenario explicitly"
        ));
    }
    let source = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let mut cases = Vec::with_capacity(96);
    for arm in roster() {
        cases.push(
            arm.replay(source)
                .map_err(|e| format!("{}: {e}", arm.id()))?,
        );
    }
    Ok((
        json!({
            "schema": "frr.shortline-order-interventions/v1", "reality": "no-claim",
            "scope": "evaluator_only", "source_sha256": actual,
            "bits": {"F": 1, "S": 2, "E": 4, "L": 8}, "cases": cases,
        }),
        ExitCode::SUCCESS,
    ))
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    run_scenario_command("compare-car-orders", args, compare)
}

#[cfg(test)]
mod tests {
    use super::super::{Order, Reporter, Scenario, capacity_table, open_book};
    use super::*;
    use frr_core::{Digest, ids::EvidenceCutId, time::Tick};
    use frr_plan_solve::car_order::{CarOrderBook, OrderFault, OrderOutcome};
    use std::collections::BTreeSet;

    const FIXTURE: &str = include_str!("../../../fixtures/shortline/car-orders.json");

    fn arm(lag: u8, wait: u8, mask: u8) -> Arm {
        Arm { lag, wait, mask }
    }

    fn book(input: &str) -> (Scenario, CarOrderBook) {
        let scenario: Scenario = serde_json::from_str(input).unwrap();
        let (plan, dated) = scenario.timetable.expand().unwrap();
        let capacities = capacity_table(&scenario.timetable, &dated, &scenario.capacities).unwrap();
        let cut = EvidenceCutId::from_digest(Digest::hash(input.as_bytes()));
        let book = open_book(&scenario, plan, &dated, &capacities, cut).unwrap();
        (scenario, book)
    }

    #[test]
    fn arm_roster() {
        let (output, _) = compare(FIXTURE.as_bytes()).unwrap();
        let cases = output["cases"].as_array().unwrap();
        let valid = |rows: &[Value]| {
            rows.len() == 96
                && rows.iter().enumerate().all(|(i, r)| {
                    r["lag_ms"] == i / 32 && r["wait_ms"] == (i / 16) % 2 && r["mask"] == i % 16
                })
        };
        eprintln!(
            "checking all {} ordered keys, then missing and duplicated inactive-lag rows",
            cases.len()
        );
        assert!(valid(cases));
        assert_eq!(
            cases
                .iter()
                .map(|r| r["context_id"].as_str().unwrap())
                .collect::<BTreeSet<_>>()
                .len(),
            96
        );
        assert_eq!(cases[0]["report"], cases[32]["report"]);
        assert_eq!(cases[0]["report"], assign(FIXTURE.as_bytes()).unwrap().0);
        let mut bad = cases.clone();
        bad[32] = bad[0].clone();
        assert!(!valid(&bad));
        bad.remove(32);
        assert!(!valid(&bad));
        for input in ["{}", &format!("{FIXTURE}\n")] {
            assert!(compare(input.as_bytes()).unwrap_err().contains("SHA-256"));
        }
    }

    #[test]
    fn single_staged_identity() {
        for lag in 0..=2 {
            let mut v: Value =
                serde_json::from_str(&arm(lag, 0, 2).input(FIXTURE).unwrap()).unwrap();
            let rows = v["inventory"].as_array_mut().unwrap();
            let car = rows.iter().find(|r| r["car"] == 3).unwrap().clone();
            assert_eq!(
                (car["yard"].as_u64(), car["reported_ms"].as_u64()),
                (Some(2), Some(lag.into()))
            );
            assert_eq!(rows.iter().filter(|r| r["car"] == 3).count(), 1);
            let mut extra = car;
            extra["yard"] = json!(1);
            rows.push(extra);
            let error = assign(v.to_string().as_bytes()).unwrap_err();
            eprintln!("lag={lag} staged identity plant: {error}");
            assert!(error.contains("DuplicateCar"));
        }
    }

    #[test]
    fn first_submission_is_not_retry() {
        let (s, mut b) = book(&arm(1, 0, 2).input(FIXTURE).unwrap());
        let early: Vec<_> = s.batches[0].orders.iter().map(Order::request).collect();
        b.assign(&early, Tick::new(0)).unwrap();
        let before = b.utilization().clone();
        let result = b.assign(&[early[1]], Tick::new(1)).unwrap();
        let retry = &result.orders[0];
        assert!(retry.replayed);
        assert_eq!(retry.evaluated_at, Tick::new(0));
        assert!(matches!(
            retry.outcome,
            OrderOutcome::Planned { unfilled: 1, .. }
        ));
        assert_eq!(&before, b.utilization());
        let delayed = arm(1, 1, 2).replay(FIXTURE).unwrap();
        let later = &delayed["report"]["orders"][1];
        eprintln!(
            "cached shortfall at 0, fresh evaluation at 1: {}",
            later["assignments"][0]["car"]
        );
        assert_eq!(later["assignments"][0]["car"], "3");
        assert_eq!(later["evaluated_at_ms"], 1);
        assert_eq!(delayed["attempts"][2]["reported_ms"], 0);
        assert_eq!(
            arm(2, 1, 2).replay(FIXTURE).unwrap()["report"]["orders"][1]["unfilled_cars"],
            1
        );
    }

    #[test]
    fn batch_order_fidelity() {
        for key in roster() {
            let row = key.replay(FIXTURE).unwrap();
            let attempts = row["attempts"].as_array().unwrap();
            let observed = attempts
                .iter()
                .map(|a| {
                    (
                        a["order"].as_str().unwrap(),
                        a["submitted_ms"].as_u64().unwrap(),
                    )
                })
                .collect::<Vec<_>>();
            let mut expected = [
                ("100", 0),
                ("101", u64::from(key.wait)),
                ("102", 0),
                ("100", 120000),
                ("102", 120000),
            ];
            if key.wait == 1 {
                expected.swap(1, 2);
            }
            assert_eq!(observed, expected, "{key:?}");
            assert_eq!(row["report"]["requested_cars"], 3, "{key:?}");
            assert_eq!(row["report"]["orders"].as_array().unwrap().len(), 3);
            for (index, state) in [(2 - key.wait as usize, "pending"), (3, "replayed")] {
                let a = &attempts[index];
                assert_eq!(a["state"], state, "{key:?}");
                assert_eq!(a["remaining_before"], a["remaining_after"], "{key:?}");
                assert_eq!(attempts.iter().filter(|t| t["state"] == state).count(), 1);
            }
            let mut moved = observed.clone();
            moved[2 - key.wait as usize].1 = 1;
            assert_ne!(moved, expected, "moved pending request escaped");
            let mut double = row["report"].clone();
            let replay = double["batches"].as_array().unwrap().last().unwrap()["orders"][0].clone();
            double["orders"].as_array_mut().unwrap().push(replay);
            assert_ne!(double["orders"].as_array().unwrap().len(), 3);
        }
        eprintln!(
            "96 histories checked for order, pending, single replay and conserved residual capacity"
        );
    }

    #[test]
    fn isolated_capacity() {
        let mut forward: BTreeMap<_, _> = roster()
            .map(|key| (key, key.replay(FIXTURE).unwrap()))
            .collect();
        for (mask, expected) in [
            (0, ["2", "-", "4"]),
            (1, ["2", "3", "-"]),
            (5, ["2", "3", "4"]),
        ] {
            let orders = &forward[&arm(0, 0, mask)]["report"]["orders"];
            let assigned = |i: usize| orders[i]["assignments"][0]["car"].as_str().unwrap_or("-");
            assert_eq!(
                [assigned(0), assigned(1), assigned(2)],
                expected,
                "mask {mask}"
            );
        }
        for key in roster().rev() {
            assert_eq!(
                forward.remove(&key).unwrap(),
                key.replay(FIXTURE).unwrap(),
                "{key:?}"
            );
        }
        assert!(forward.is_empty());
        eprintln!(
            "forward vs reverse 96/96 identical, baseline, displacement and added early capacity checked"
        );
    }

    #[test]
    fn atomic_input_fault() {
        let (s, mut b) = book(FIXTURE);
        let orders: Vec<_> = s.batches[0].orders.iter().map(Order::request).collect();
        let (plan, dated) = s.timetable.expand().unwrap();
        let caps = capacity_table(&s.timetable, &dated, &s.capacities).unwrap();
        let reporter = Reporter {
            timetable: &s.timetable,
            dated: &dated,
            capacities: &caps,
        };
        let snapshot = |book: &CarOrderBook| {
            (
                book.utilization().clone(),
                book.last_built_at(),
                book.results()
                    .map(|r| reporter.order(r))
                    .collect::<Vec<_>>(),
                s.inventory
                    .iter()
                    .map(|c| book.assigned_order(c.facts().unwrap().car))
                    .collect::<Vec<_>>(),
            )
        };
        b.assign(&[orders[0]], Tick::new(1)).unwrap();
        let prior = snapshot(&b);
        let mut conflict = orders[0];
        conflict.priority += 1;
        assert_eq!(
            b.assign(&[orders[1], conflict], Tick::new(2)).unwrap_err(),
            OrderFault::OrderConflict(100)
        );
        assert_eq!(snapshot(&b), prior);
        assert_eq!(
            b.assign(&[orders[1]], Tick::new(0)).unwrap_err(),
            OrderFault::Backdated {
                previous: Tick::new(1),
                supplied: Tick::new(0)
            }
        );
        assert_eq!(snapshot(&b), prior);
        b.assign(&[orders[1]], Tick::new(2)).unwrap();
        assert!(b.result(101).is_some());
        eprintln!(
            "plan {:?}: both precise faults rolled back and valid submission committed",
            plan.digest
        );
    }
}
