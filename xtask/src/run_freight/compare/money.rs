//! Compare booked amounts at the observation horizon. Only the commercial
//! producer prices work, and only the ledger applies settlements.
use super::*;

// Use decimal strings just like the time deltas. A difference of two i64
// balances, or a sum across legs, can exceed both i64 and JSON's safe integers.
fn pair(a: Option<i128>, b: Option<i128>) -> Value {
    json!({
        "baseline": a.map(|n| n.to_string()),
        "candidate": b.map(|n| n.to_string()),
        "candidate_minus_baseline": a.zip(b).map(|(a,b)| (b - a).to_string()),
    })
}

fn rows<'a>(report: &'a Value, field: &str) -> Result<&'a [Value], String> {
    report[field]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("missing commercial {field}"))
}

fn amount(value: &Value) -> Result<i128, String> {
    value
        .as_i64()
        .map(i128::from)
        .ok_or_else(|| "invalid commercial cents".into())
}

// Report both directions as gross magnitudes. A payable to one party cannot
// discharge another party's receivable. Widen before negating or summing.
fn split(rows: &[Value], field: &str) -> Result<(i128, i128), String> {
    let (mut positive, mut negative) = (0, 0);
    for row in rows {
        let n = amount(&row[field])?;
        positive += n.max(0);
        negative -= n.min(0);
    }
    Ok((positive, negative))
}

struct Invoice<'a> {
    release: &'a Value,
    cents: i128,
    legs: Vec<&'a str>,
}

fn invoices(report: &Value) -> Result<BTreeMap<String, Invoice<'_>>, String> {
    let mut cars = BTreeMap::new();
    for release in rows(report, "released_cars")? {
        let car = release["car"].as_str().ok_or("missing commercial car")?;
        let invoice = Invoice {
            release,
            cents: 0,
            legs: Vec::new(),
        };
        if cars.insert(car.to_owned(), invoice).is_some() {
            return Err(format!("duplicate commercial release for car {car}"));
        }
    }
    let mut total = 0;
    for charge in rows(report, "charges")? {
        let car = charge["car"]
            .as_u64()
            .ok_or("invalid charge car")?
            .to_string();
        let shipment = charge["shipment"].to_string();
        let invoice = cars
            .get_mut(&car)
            .ok_or("charge without commercial release")?;
        if invoice.release["shipment"] != shipment
            || invoice.release["arrival"].is_null()
            || invoice.release["arrival"] != charge["arrival"]
            || invoice.release["itinerary"] != charge["itinerary"]
        {
            return Err(format!("charge differs from delivery for car {car}"));
        }
        let cents = amount(&charge["line"]["amount_cents"])?;
        invoice.cents += cents;
        invoice
            .legs
            .push(charge["leg"].as_str().ok_or("missing charge leg")?);
        total += cents;
    }
    if total != amount(&report["recognized_cents"])? {
        return Err("charges differ from recognized freight".into());
    }
    Ok(cars)
}

fn attach_invoices(a: &Value, b: &Value, cars: &mut [Value]) -> Result<(), String> {
    let mut left = invoices(a)?;
    let mut right = invoices(b)?;
    for row in cars {
        let id = row["car"].as_str().ok_or("missing service car")?;
        let (a, b) = match (left.remove(id), right.remove(id)) {
            (None, None) => continue, // Ordinary freight can share these trains.
            (Some(a), Some(b)) => (a, b),
            _ => return Err(format!("different commercial cohorts for car {id}")),
        };
        for (side, invoice) in [("baseline", &a), ("candidate", &b)] {
            if invoice.release["shipment"] != row["shipment"]
                || invoice.release["promise"] != row["promise"]
                || invoice.release["arrival"] != row[side]["arrival_event"]
            {
                return Err(format!(
                    "{side} commercial delivery differs from service for car {id}"
                ));
            }
        }
        row["commercial"] = json!({
            "recognized_cents": pair(Some(a.cents), Some(b.cents)),
            "baseline_legs": a.legs, "candidate_legs": b.legs,
        });
    }
    if !left.is_empty() || !right.is_empty() {
        return Err("commercial release missing from paired service".into());
    }
    Ok(())
}

// A closing balance is a stock. Earlier closes already roll into the last
// period, even when the horizon falls between scheduled closes.
fn balances(report: &Value, until: Tick) -> Result<[i128; 6], String> {
    let period = rows(&report["management"], "periods")?
        .last()
        .ok_or("missing management close")?;
    if period["through_ms"] != until.get() {
        return Err("management horizon differs from freight horizon".into());
    }
    let (receivable, payable) = split(rows(period, "open_items")?, "closing_cents")?;
    let (receipts, payments) = split(rows(period, "unapplied")?, "remaining_cents")?;
    Ok([
        amount(&report["recognized_cents"])?,
        amount(&period["closing_cash_cents"])?,
        receivable,
        payable,
        receipts,
        payments,
    ])
}

fn coverage(r: &Value) -> Value {
    let mut summary = json!({
        "pending": r["pending"], "pricing_gaps": r["pricing_gaps"],
        "crew_pricing_gaps": r["crew_pay"]["pricing_gaps"],
        "pending_duties": r["crew_pay"]["pending_duties"],
        "handling_pricing_gaps": r["terminal_handling"]["pricing_gaps"],
        "pending_jobs": r["terminal_handling"]["pending_jobs"],
        "uncontracted_jobs": r["terminal_handling"]["uncontracted_jobs"],
        "excluded_jobs": r["terminal_handling"]["excluded_jobs"],
        "fuel_gaps": r["fuel"]["gaps"], "fuel_pending": r["fuel"]["pending"],
    });
    if let Some(collections) = r.get("collections") {
        summary["collections"] = collections.clone();
    }
    summary
}

pub(super) fn compare(
    a: &Value,
    b: &Value,
    until: Tick,
    cars: &mut [Value],
) -> Result<Value, String> {
    attach_invoices(a, b, cars)?;
    // The standalone report uses crew-specific totals for a payroll-only
    // program. Keep a null combined cost (e.g. unknown fuel basis) null.
    let scope = |r: &Value| match r.get("operating_cost_scope") {
        Some(scope) => scope.clone(),
        None if r.get("crew_pay").is_some() => json!(["actual_crew_pay"]),
        None => json!([]),
    };
    let expenses = scope(a);
    if expenses != scope(b) {
        return Err("operating cost scopes differ".into());
    }
    let mut out = json!({
        "scope": "synthetic_booked_amounts_at_horizon", "currency": "USD",
        "operating_cost_scope": expenses,
        "baseline": coverage(a), "candidate": coverage(b),
    });
    if a.get("liquidity").is_some() || b.get("liquidity").is_some() {
        let required = |r: &Value| {
            let cash = &r["liquidity"];
            if cash["through_ms"] != until.get() || cash["floor_cents"].as_i64().is_none() {
                return Err("missing or mismatched liquidity horizon or floor");
            }
            // Opening funds sufficient even if every tied payment clears first.
            cash["payments_first"]["extra_opening_cents"]
                .as_str()
                .and_then(|s| s.parse::<i128>().ok())
                .filter(|n| *n >= 0)
                .ok_or("invalid opening cash requirement")
        };
        let (left, right) = (required(a)?, required(b)?);
        if a["liquidity"]["floor_cents"] != b["liquidity"]["floor_cents"] {
            return Err("comparison needs identical cash floors".into());
        }
        out["baseline"]["liquidity"] = a["liquidity"].clone();
        out["candidate"]["liquidity"] = b["liquidity"].clone();
        out["extra_opening_cents"] = pair(Some(left), Some(right));
    }
    let names = [
        "recognized_cents",
        "closing_cash_cents",
        "receivables_cents",
        "payables_cents",
        "unapplied_receipts_cents",
        "unapplied_payments_cents",
    ];
    for ((key, left), right) in names
        .into_iter()
        .zip(balances(a, until)?)
        .zip(balances(b, until)?)
    {
        out[key] = pair(Some(left), Some(right));
    }
    for key in [
        "recognized_crew_cost_cents",
        "recognized_terminal_handling_cost_cents",
        "recognized_modeled_fuel_cost_cents",
        "recognized_operating_cost_cents",
        "revenue_less_recorded_operating_cost_cents",
    ] {
        let read = |r: &Value| {
            let field = match key {
                "recognized_operating_cost_cents" if r.get(key).is_none() => {
                    "recognized_crew_cost_cents"
                }
                "revenue_less_recorded_operating_cost_cents" if r.get(key).is_none() => {
                    "revenue_less_crew_cost_cents"
                }
                _ => key,
            };
            (!r[field].is_null()).then(|| amount(&r[field])).transpose()
        };
        out[key] = pair(read(a)?, read(b)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opposite_obligations_and_large_totals_survive_a_partial_close() {
        let ledger = frr_ledger::Management {
            close_ms: vec![10, 30],
            ..Default::default()
        };
        let items = [i64::MAX, -400, 10]
            .into_iter()
            .enumerate()
            .map(|(i, cents)| frr_ledger::Recognition {
                leg: format!("leg-{i}"),
                party: format!("party-{i}"),
                family: "freight".into(),
                at_ms: if i == 2 { 20 } else { 10 },
                cents,
            })
            .collect::<Vec<_>>();
        let statement = frr_ledger::project(&ledger, &items, 20).unwrap();
        let last = statement.periods.last().unwrap();
        assert!(!last.scheduled_close);
        let values = serde_json::to_value(&last.open_items).unwrap();
        let (due, owed) = split(values.as_array().unwrap(), "closing_cents").unwrap();
        eprintln!(
            "partial close through {} receivables {due}, payables {owed}",
            last.through_ms
        );
        assert_eq!((due, owed), (i128::from(i64::MAX) + 10, 400));
        let delta = pair(Some(i64::MAX.into()), Some(i64::MIN.into()));
        assert_eq!(delta["candidate_minus_baseline"], "-18446744073709551615");
        assert_eq!(
            pair(None, Some(0)),
            json!({
                "baseline":null, "candidate":"0", "candidate_minus_baseline":null
            })
        );
    }
}
