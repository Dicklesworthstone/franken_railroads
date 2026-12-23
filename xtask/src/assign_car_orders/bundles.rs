//! Offline evaluator for the four Shortline supply and departure changes.
//! Compare only complete, replayable timing cells. A reservation is a plan.
use super::{Scenario, run_scenario_command};
use serde_json::{Value, json};
use std::{collections::BTreeMap, process::ExitCode};

const SOURCE: &[u8] = include_bytes!("../../../fixtures/shortline/car-orders.json");
const SCHEMA: &str = "frr.shortline-order-bundles/v1";
const BITS: [usize; 4] = [1, 2, 4, 8];
const MASKS: usize = 16;
const ORDERS: [&str; 3] = ["100", "101", "102"];
const FULL: i32 = 3;

type Table = [i32; MASKS];

fn subset(a: usize, b: usize) -> bool {
    a & b == a
}

fn subset_sum(terms: &Table, mask: usize, max_order: u32) -> Result<i32, String> {
    (0..=mask)
        .filter(|&s| subset(s, mask) && s.count_ones() <= max_order)
        .try_fold(0_i32, |sum, s| {
            sum.checked_add(terms[s])
                .ok_or_else(|| "signed subset sum overflow".to_string())
        })
}

fn invert(fills: &Table) -> Result<Table, String> {
    let mut terms = [0; MASKS];
    for (mask, &value) in fills.iter().enumerate() {
        // Every proper subset has a smaller numeric mask. The current
        // coefficient is still zero, including at the empty set.
        terms[mask] = value
            .checked_sub(subset_sum(&terms, mask, 4)?)
            .ok_or("signed subset difference overflow")?;
    }
    Ok(terms)
}

fn reconstruction(fills: &Table, terms: &Table) -> Result<Vec<Value>, String> {
    let mut rows = Vec::with_capacity(MASKS);
    for (mask, &value) in fills.iter().enumerate() {
        let recovered = subset_sum(terms, mask, 4)?;
        if recovered != value {
            return Err(format!(
                "mask {mask} reconstructs {recovered} instead of {value}"
            ));
        }
        let singles = subset_sum(terms, mask, 1)?;
        let pairs = subset_sum(terms, mask, 2)?;
        rows.push(json!({
            "mask": mask, "rank": mask.count_ones(), "coefficient": terms[mask], "reconstructed": recovered,
            "single_estimate": singles, "pair_estimate": pairs,
            "single_excess": singles.checked_sub(value).ok_or("single residual overflow")?,
            "pair_excess": pairs.checked_sub(value).ok_or("pair residual overflow")?,
        }));
    }
    Ok(rows)
}

fn marginals(fills: &Table) -> Result<Vec<Value>, String> {
    let mut results = Vec::new();
    for bit in BITS {
        for b in 0..MASKS {
            if b & bit != 0 {
                continue;
            }
            for a in (0..b).filter(|&a| subset(a, b)) {
                let gain = |s: usize| {
                    fills[s | bit]
                        .checked_sub(fills[s])
                        .ok_or("marginal difference overflow")
                };
                let smaller = gain(a)?;
                let larger = gain(b)?;
                results.push(json!({
                    "a": a, "b": b, "bit": bit, "gain_at_a": smaller,
                    "gain_at_b": larger, "violation": larger > smaller,
                }));
            }
        }
    }
    // For each added bit the three others can be outside B, in B only or
    // in both. Exclude all 2^3 equal-set cases for each bit.
    if results.len() != BITS.len() * (27 - 8) {
        return Err("incomplete strict marginal comparisons".into());
    }
    Ok(results)
}

fn minimal(winners: &[usize]) -> Vec<usize> {
    winners
        .iter()
        .copied()
        .filter(|&s| !winners.iter().any(|&t| s != t && subset(t, s)))
        .collect()
}

fn nearest(from: usize, winners: &[usize]) -> Vec<usize> {
    let distance = |to: usize| (to ^ from).count_ones();
    let minimum = winners.iter().copied().map(distance).min();
    winners
        .iter()
        .copied()
        .filter(|&to| Some(distance(to)) == minimum)
        .collect()
}

/// The original orders, once each. Do not count a pending request or the
/// second submission of an already planned order as another opportunity.
struct Outcome<'a> {
    mask: usize,
    context: &'a str,
    input_sha: &'a Value,
    orders: Vec<Value>,
    early: i32,
    late: i32,
}

impl<'a> Outcome<'a> {
    fn read(row: &'a Value, mask: usize) -> Result<Self, String> {
        let context = row["context_id"].as_str().ok_or("missing context")?;
        let input: Scenario =
            serde_json::from_str(row["scenario_json"].as_str().ok_or("missing input")?)
                .map_err(|e| format!("{context} input: {e}"))?;
        let report = &row["report"];
        let original = report["orders"]
            .as_array()
            .ok_or("missing original orders")?;
        let attempts = row["attempts"]
            .as_array()
            .ok_or("missing capacity history")?;
        if original.len() != ORDERS.len() {
            return Err(format!("{context} lacks three distinct original orders"));
        }
        let mut orders = Vec::new();
        let (mut early, mut late) = (0, 0);
        for (id, order) in ORDERS.into_iter().zip(original) {
            let reservations = order["assignments"]
                .as_array()
                .ok_or("missing reservations")?;
            if order["order"] != id
                || order["replayed"] != false
                || order["requested_cars"] != 1
                || reservations.len() > 1
                || order["assigned_cars"] != reservations.len()
                || order["unfilled_cars"] != 1 - reservations.len()
            {
                return Err(format!("{context} inconsistent original order {id}"));
            }
            let accepted = attempts
                .iter()
                .find(|a| {
                    a["order"] == id
                        && (a["state"] == "filled" || a["state"] == "accepted_shortfall")
                })
                .ok_or_else(|| format!("{context} order {id} was never evaluated"))?;
            let mut witness = json!({
                "order": id, "shipment": order["shipment"], "promise": order["promise"],
                "filled": !reservations.is_empty(), "evaluated_at_ms": order["evaluated_at_ms"],
                "remaining_before": accepted["remaining_before"], "rejected": order["rejected"],
            });
            if let Some(assignment) = reservations.first() {
                let car = assignment["car"]
                    .as_str()
                    .and_then(|id| id.parse::<u64>().ok())
                    .ok_or("missing assigned car")?;
                let stock = input
                    .inventory
                    .iter()
                    .find(|r| r.car == car)
                    .ok_or("assigned car absent from inventory")?;
                let loaded = &assignment["loaded"]["legs"][0];
                match loaded["name"].as_str() {
                    Some("mill-loaded") => early += 1,
                    Some("mill-late-loaded") => late += 1,
                    _ => return Err(format!("{context} unknown loaded service")),
                }
                witness["supply"] = json!({
                    "car": assignment["car"], "yard": stock.yard, "reported_ms": stock.reported_ms,
                    "available_ms": stock.available_ms, "supplied_ms": assignment["supplied_ms"],
                    "positioning": assignment["empty"]["legs"][0]["name"],
                    "loading_start_ms": assignment["loading_start_ms"],
                    "loaded_ready_ms": assignment["loaded_ready_ms"],
                    "service": loaded["name"], "cutoff_ms": loaded["cutoff_ms"],
                    "depart_ms": loaded["depart_ms"], "arrive_ms": loaded["arrive_ms"],
                });
            }
            orders.push(witness);
        }
        if report["assigned_cars"] != early + late {
            return Err(format!("{context} inconsistent fill total"));
        }
        Ok(Self {
            mask,
            context,
            input_sha: &row["scenario_sha256"],
            orders,
            early,
            late,
        })
    }

    fn filled(&self) -> i32 {
        self.early + self.late
    }

    fn summary(&self) -> Value {
        json!({
            "context_id": self.context, "mask": self.mask, "scenario_sha256": self.input_sha,
            "filled": self.filled(), "early": self.early, "late": self.late, "orders": self.orders,
        })
    }

    fn change_to(&self, target: &Self) -> Value {
        let mut gained = Vec::new();
        let mut displaced = Vec::new();
        let mut reassigned = Vec::new();
        let mut retimed = Vec::new();
        for ((id, old), new) in ORDERS.into_iter().zip(&self.orders).zip(&target.orders) {
            match (old["filled"] == true, new["filled"] == true) {
                (false, true) => gained.push(id),
                (true, false) => displaced.push(id),
                (true, true) => {
                    if old["supply"]["car"] != new["supply"]["car"] {
                        reassigned.push(id);
                    }
                    if old["supply"]["arrive_ms"] != new["supply"]["arrive_ms"] {
                        retimed.push(id);
                    }
                }
                _ => {}
            }
        }
        json!({
            "from": self.context, "to": target.context, "target_mask": target.mask,
            "add": target.mask & !self.mask, "remove": self.mask & !target.mask,
            "toggles": (self.mask ^ target.mask).count_ones(),
            "net": target.filled() - self.filled(),
            "early_delta": target.early - self.early, "late_delta": target.late - self.late,
            "gained": gained, "displaced": displaced, "reassigned": reassigned,
            "changed_arrival": retimed,
        })
    }
}

fn index(grid: &Value) -> Result<BTreeMap<&str, &Value>, String> {
    let mut rows = BTreeMap::new();
    for row in grid["cases"].as_array().ok_or("missing cases")? {
        let id = row["context_id"].as_str().ok_or("missing comparison key")?;
        if rows.insert(id, row).is_some() {
            return Err(format!("duplicate context {id}"));
        }
    }
    Ok(rows)
}

/// A saved comparison is a proposed observation, not a set of numbers to
/// trust. Bind the input, retry history, every receipt and reported result to
/// the same fresh native run. A change to row order alone has no effect.
fn verify(grid: &Value, native: &Value) -> Result<(), String> {
    let metadata = grid.as_object().ok_or("expected a comparison object")?;
    if metadata.len() != native.as_object().ok_or("missing native grid")?.len()
        || metadata
            .iter()
            .any(|(k, v)| k != "cases" && native.get(k) != Some(v))
    {
        return Err("expected the original Shortline mask definitions and baseline".into());
    }
    let provided = index(grid)?;
    let expected = index(native)?;
    for (id, original) in &expected {
        match provided.get(id) {
            None => return Err(format!("missing context {id}")),
            Some(row) if row != original => {
                return Err(format!("replay mismatch for context {id}"));
            }
            _ => {}
        }
    }
    if provided.len() != expected.len() {
        return Err("unexpected comparison context".into());
    }
    Ok(())
}

fn cell(lag: usize, wait: usize, rows: &[Outcome<'_>]) -> Result<Value, String> {
    if rows.len() != MASKS || rows.iter().enumerate().any(|(i, r)| i != r.mask) {
        return Err(format!("incomplete cell at lag {lag} wait {wait}"));
    }
    let fills: Table = std::array::from_fn(|i| rows[i].filled());
    let terms = reconstruction(&fills, &invert(&fills)?)?;
    let comparisons = marginals(&fills)?;
    let violations = comparisons
        .iter()
        .filter(|m| m["violation"] == true)
        .count();
    let winners: Vec<_> = (0..MASKS).filter(|&s| fills[s] == FULL).collect();
    let mut changes = Vec::new();
    let mut repairs = Vec::new();
    for from in rows {
        for bit in BITS {
            if from.mask & bit == 0 {
                changes.push(from.change_to(&rows[from.mask | bit]));
            }
        }
        if from.filled() < FULL {
            let edits: Vec<_> = nearest(from.mask, &winners)
                .into_iter()
                .map(|to| from.change_to(&rows[to]))
                .collect();
            repairs.push(json!({"mask": from.mask, "nearest": edits}));
        }
    }
    Ok(json!({
        "lag_ms": lag, "wait_ms": wait, "baseline": rows[0].context,
        "winners": winners, "minimal": minimal(&winners), "repairs": repairs,
        "terms": terms, "marginals": comparisons, "violations": violations,
        "changes": changes, "plans": rows.iter().map(Outcome::summary).collect::<Vec<_>>(),
    }))
}

pub(super) fn explain(native: &Value) -> Result<Value, String> {
    let records = index(native)?;
    if records.len() != 6 * MASKS {
        return Err("incomplete Shortline comparison".into());
    }
    let mut cells = Vec::new();
    let mut timing = Vec::new();
    let mut prior: BTreeMap<(usize, usize), Vec<Outcome<'_>>> = BTreeMap::new();
    for lag in 0..=2 {
        for wait in 0..=1 {
            let mut rows = Vec::with_capacity(MASKS);
            for mask in 0..MASKS {
                let key = format!("shortline-v1-lag{lag}-wait{wait}-mask{mask:02}");
                let row = records
                    .get(key.as_str())
                    .ok_or_else(|| format!("missing context {key}"))?;
                if row["mask"] != mask || row["lag_ms"] != lag || row["wait_ms"] != wait {
                    return Err(format!("mixed timing or mask at {key}"));
                }
                rows.push(Outcome::read(row, mask)?);
            }
            cells.push(cell(lag, wait, &rows)?);
            // Vary just one clock at a time. The before/after context ids
            // point at complete plan witnesses even when net fill is flat.
            for (&(other_lag, other_wait), other) in &prior {
                if (other_lag == lag && other_wait + 1 == wait)
                    || (other_wait == wait && other_lag + 1 == lag)
                {
                    timing.extend(other.iter().zip(&rows).map(|(a, b)| a.change_to(b)));
                }
            }
            prior.insert((lag, wait), rows);
        }
    }
    Ok(json!({
        "schema": SCHEMA, "status": "resolved", "scope": "evaluator_only",
        "reality": "no-claim", "source_sha256": native["source_sha256"], "bits": native["bits"],
        "interventions": {
            "F": "one more empty-feeder place",
            "S": "stage car 3 at the mill before opening",
            "E": "one more early loaded place",
            "L": "one more late loaded place",
        },
        "success": "all three original orders planned once",
        "minimal": "no proper successful subset",
        "nearest": "fewest toggled bits, including removals, with all ties in mask order",
        "costs": "unobserved, no cheapest alternative inferred",
        "cells": cells, "timing_changes": timing,
    }))
}

fn analyze(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let (native, status) = super::interventions::compare(SOURCE)?;
    if status != ExitCode::SUCCESS {
        return Err("incomplete native order intervention replay".into());
    }
    let comparison = if bytes == SOURCE {
        Ok(())
    } else {
        serde_json::from_slice(bytes)
            .map_err(|e| format!("comparison JSON: {e}"))
            .and_then(|grid| verify(&grid, &native))
    };
    match comparison.and_then(|_| explain(&native)) {
        Ok(report) => Ok((report, ExitCode::SUCCESS)),
        Err(reason) => Ok((
            json!({"schema": SCHEMA, "status": "unresolved", "reality": "no-claim",
                   "scope": "evaluator_only", "reason": reason, "cells": []}),
            ExitCode::from(crate::EXIT_USAGE),
        )),
    }
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    run_scenario_command("order-bundles", args, analyze)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::BTreeSet, sync::OnceLock};

    fn grid() -> &'static Value {
        static NATIVE: OnceLock<Value> = OnceLock::new();
        NATIVE.get_or_init(|| {
            let (grid, code) = super::super::interventions::compare(SOURCE).unwrap();
            assert_eq!(code, ExitCode::SUCCESS);
            grid
        })
    }

    fn cells() -> &'static [Value] {
        static EXPLAINED: OnceLock<Value> = OnceLock::new();
        EXPLAINED.get_or_init(|| explain(grid()).unwrap())["cells"]
            .as_array()
            .unwrap()
    }

    fn fills(cell: &Value) -> Table {
        std::array::from_fn(|i| {
            i32::try_from(cell["plans"][i]["filled"].as_i64().unwrap()).unwrap()
        })
    }

    #[test]
    fn exact_subset_inversion() {
        for cell in cells() {
            let original = fills(cell);
            let mut terms = invert(&original).unwrap();
            assert_eq!(reconstruction(&original, &terms).unwrap().len(), MASKS);
            assert_eq!(terms[7], -1);
            terms[7] = 0;
            let error = reconstruction(&original, &terms).unwrap_err();
            assert!(error.contains("mask 7"), "{error}");
            eprintln!(
                "{} dropping the negative F+S+E term: {error}",
                cell["baseline"]
            );
        }
        assert_eq!(cells()[0]["terms"][15]["pair_excess"], 3);
    }

    #[test]
    fn greedy_dead_end() {
        let timely = &cells()[0];
        let counts = fills(timely);
        let greedy: Vec<_> = BITS
            .into_iter()
            .filter(|&i| counts[i] > counts[0])
            .collect();
        assert!(greedy.is_empty(), "no singleton can raise total fill");
        assert_eq!(timely["winners"].as_array().unwrap().len(), 9);
        assert_eq!(timely["minimal"], json!([5, 6, 9, 10]));
        for a in [1, 2] {
            for b in [4, 8] {
                assert_eq!(counts[a | b], 3);
            }
        }
        eprintln!("pruning the zero-gain singletons loses all four two-change solutions");
    }

    #[test]
    fn all_nearest_edits() {
        let late = &cells()[2];
        assert_eq!(late["lag_ms"], 1);
        assert_eq!(late["wait_ms"], 0);
        assert_eq!(late["winners"], json!([5, 9, 13]));
        let repairs = late["repairs"].as_array().unwrap();
        let edits = |mask| {
            repairs.iter().find(|r| r["mask"] == mask).unwrap()["nearest"]
                .as_array()
                .unwrap()
        };
        let removal = edits(7);
        assert_eq!(removal.len(), 1);
        assert_eq!(removal[0]["remove"], 2);
        assert_eq!(removal[0]["add"], 0);
        assert_eq!(removal[0]["gained"], json!(["101"]));
        assert!(removal.iter().all(|r| r["remove"] != 0));
        assert_eq!(edits(0).len(), 2);
        assert_eq!(edits(0)[0]["target_mask"], 5);
        assert_eq!(edits(0)[1]["target_mask"], 9);
        eprintln!("additions alone cannot repair mask 7, remove S to recover 101");
    }

    #[test]
    fn displaced_request() {
        let timely = &cells()[0];
        let feeder = &timely["changes"][0];
        assert_eq!(feeder["add"], 1);
        assert_eq!(feeder["gained"], json!(["101"]));
        assert_eq!(feeder["displaced"], json!(["102"]));
        assert_eq!(feeder["net"], 0);
        assert_eq!(timely["changes"][2]["changed_arrival"], json!(["102"]));
        let gain_only = feeder["gained"].as_array().unwrap().len();
        assert_ne!(feeder["net"], gain_only, "lost the displaced order");
        assert_eq!(cells()[2]["plans"][7]["filled"], 2);
        assert_eq!(cells()[3]["plans"][7]["filled"], 3);
        assert_eq!(cells()[5]["plans"][7]["filled"], 2);
        eprintln!(
            "F trades orders without raising fill, E alone advances 102, waiting sees lag 1 only"
        );
    }

    #[test]
    fn timing_slice() {
        let native = grid();
        let mut reordered = native.clone();
        reordered["cases"].as_array_mut().unwrap().reverse();
        verify(&reordered, native).unwrap();
        let mut mixed = native.clone();
        mixed["cases"][7] = native["cases"][39].clone();
        mixed["cases"][7]["context_id"] = native["cases"][7]["context_id"].clone();
        assert!(
            verify(&mixed, native)
                .unwrap_err()
                .contains("replay mismatch")
        );
        assert!(explain(&mixed).unwrap_err().contains("mixed timing"));
        mixed["cases"][7]["lag_ms"] = json!(0);
        assert!(
            verify(&mixed, native).is_err(),
            "forged timing label passed"
        );
        eprintln!("same-context permutation accepted, delayed result with either label rejected");
    }

    #[test]
    fn strict_marginals() {
        let mut total = 0;
        for (index, cell) in cells().iter().enumerate() {
            let rows = cell["marginals"].as_array().unwrap();
            let mut seen = BTreeSet::new();
            let counts = fills(cell);
            for row in rows {
                let read = |name: &str| usize::try_from(row[name].as_u64().unwrap()).unwrap();
                let (a, b, bit) = (read("a"), read("b"), read("bit"));
                assert!(a != b && a & b == a && b & bit == 0 && BITS.contains(&bit));
                assert!(seen.insert((a, b, bit)));
                assert_eq!(row["gain_at_a"], counts[a + bit] - counts[a]);
                assert_eq!(row["gain_at_b"], counts[b + bit] - counts[b]);
            }
            assert_eq!(rows.len(), 76);
            assert_eq!(cell["violations"], [12, 12, 5, 12, 5, 5][index]);
            let including_equal = (0..MASKS)
                .flat_map(|b| (0..=b).map(move |a| (a, b)))
                .filter(|(a, b)| a & b == *a)
                .map(|(_, b)| BITS.iter().filter(|&&bit| bit & b == 0).count())
                .sum::<usize>();
            assert_eq!(including_equal, 108);
            assert_ne!(rows.len(), including_equal);
            total += rows.len();
        }
        assert_eq!(total, 456);
        eprintln!("six complete strict marginal sets, 76 comparisons each instead of 108");
    }
}
