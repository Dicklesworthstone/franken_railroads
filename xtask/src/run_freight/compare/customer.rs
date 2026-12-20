//! Compare the published customer-work prefixes. The private unloading
//! schedule knows future completions and must never supply a missing event.
use super::*;

fn index(work: Option<&Value>) -> Result<BTreeMap<String, Value>, String> {
    let mut cars = BTreeMap::new();
    let Some(work) = work else { return Ok(cars) };
    for job in work["cars"].as_array().ok_or("missing unloading cars")? {
        let id = job["car"].as_str().ok_or("missing unloading car")?;
        if cars.insert(id.to_owned(), job.clone()).is_some() {
            return Err(format!("duplicate unloading job for car {id}"));
        }
    }
    // A delivered report alone says nothing about the car's mechanical
    // eligibility. Carry only stock actually exported by the allocator adapter.
    for stock in work["inventory"]
        .as_array()
        .ok_or("missing return inventory")?
    {
        let id = stock["car"]
            .as_u64()
            .ok_or("missing inventory car")?
            .to_string();
        let job = cars.get_mut(&id).ok_or("inventory without unloading job")?;
        if job["reported_event"].is_null() || job.get("inventory").is_some() {
            return Err(format!("unreported or duplicate inventory for car {id}"));
        }
        job["inventory"] = stock.clone();
    }
    Ok(cars)
}

fn summary(work: Option<&Value>) -> Value {
    let Some(r) = work else { return Value::Null };
    json!({
        "pending": r["pending"], "occupied_spots": r["occupied_spots"],
        "placed_cars": r["placed_cars"], "unloaded_cars": r["unloaded_cars"],
        "reported_empty_cars": r["reported_empty_cars"], "unloaded_kg": r["unloaded_kg"],
        "inventory_rows": r["inventory"].as_array().map(Vec::len),
    })
}

fn timing(a: &Value, b: &Value, event: &str) -> Option<i128> {
    let start = a[event]["t"].as_i64()?;
    let end = b[event]["t"].as_i64()?;
    Some(i128::from(end) - i128::from(start))
}

pub(super) fn compare(
    a: Option<&Value>,
    b: Option<&Value>,
    cars: &mut [Value],
) -> Result<Value, String> {
    let mut left = index(a)?;
    let mut right = index(b)?;
    let mut observed = 0;
    let mut same_site = 0;
    let mut stages = [
        ("placed_event", "placement", 0usize, 0i128),
        ("completed_event", "physical_empty", 0, 0),
        ("reported_event", "empty_report", 0, 0),
    ];
    for car in cars {
        let id = car["car"].as_str().ok_or("missing service car")?;
        let baseline = left.remove(id);
        let candidate = right.remove(id);
        let (pairing, matched) = match (&baseline, &candidate) {
            (None, None) => continue,
            (Some(_), None) => ("baseline_only", None),
            (None, Some(_)) => ("candidate_only", None),
            (Some(x), Some(y)) if x["site"] != y["site"] => ("different_sites", None),
            (Some(x), Some(y)) => ("same_site", Some((x, y))),
        };
        for (side, row) in [("baseline", &baseline), ("candidate", &candidate)] {
            if let Some(row) = row
                && (row["shipment"] != car["shipment"]
                    || row["promise"] != car["promise"]
                    || row["arrival_event"] != car[side]["arrival_event"])
            {
                return Err(format!(
                    "{side} unloading differs from terminal service for car {id}"
                ));
            }
        }
        observed += 1;
        let mut changes = json!({});
        same_site += usize::from(matched.is_some());
        for (field, name, count, total) in &mut stages {
            let delta = matched.and_then(|(x, y)| timing(x, y, field));
            if let Some(delta) = delta {
                *count += 1;
                *total = total
                    .checked_add(delta)
                    .ok_or("customer time difference overflow")?;
            }
            changes[*name] = json!(delta.map(|n| n.to_string()));
        }
        car["unloading"] = json!({
            "pairing": pairing, "baseline": baseline, "candidate": candidate,
            "candidate_minus_baseline_ms": changes,
        });
    }
    if !left.is_empty() || !right.is_empty() {
        return Err("unloading job absent from paired service".into());
    }
    let mut out = json!({
        "baseline": summary(a), "candidate": summary(b),
        "cars_with_jobs": observed, "same_site": same_site,
    });
    for (_, name, count, total) in stages {
        out[name] = json!({
            "paired": count, "without_pair": observed - count,
            "paired_total_delta_ms": (count != 0).then(|| total.to_string()),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_prefix_and_a_measured_tie_have_distinct_denominators() {
        let bytes = include_bytes!("../../../../fixtures/shortline/customer-cycle-journey.json");
        let run = |until| {
            execute(
                bytes,
                &Options {
                    scenario: "customer-cycle-journey.json",
                    until: Tick::new(until),
                    checkpoint: None,
                    resume: None,
                },
            )
            .unwrap()
        };
        let full = run(100_000_000);
        let first = full["unloading"]["cars"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["completed_event"]["t"].as_i64().unwrap())
            .min()
            .unwrap();
        for until in [first - 1, first, 100_000_000] {
            let input = run(until);
            let work = &input["unloading"];
            let mut cars: Vec<_> = input["terminal_service"]["cars"]
                .as_array()
                .unwrap()
                .iter()
                .map(|car| {
                    json!({
                        "car":car["car"], "shipment":car["shipment"], "promise":car["promise"],
                        "baseline":car, "candidate":car,
                    })
                })
                .collect();
            let paired = compare(Some(work), Some(work), &mut cars).unwrap();
            let done = if until < first {
                0
            } else if until == first {
                1
            } else {
                2
            };
            let reported = if until == 100_000_000 { 2 } else { 0 };
            eprintln!("t={until} complete={done}, reported={reported}, comparing identical runs");
            for (stage, n) in [("physical_empty", done), ("empty_report", reported)] {
                assert_eq!(paired[stage]["paired"], n);
                assert_eq!(paired[stage]["without_pair"], 2 - n);
                assert_eq!(
                    paired[stage]["paired_total_delta_ms"],
                    json!((n > 0).then_some("0"))
                );
            }
            if until == first {
                let mut early = work.clone();
                early["inventory"] = full["unloading"]["inventory"].clone();
                assert!(
                    index(Some(&early)).is_err(),
                    "accepted stock before the release report"
                );
            }
        }
    }
}
