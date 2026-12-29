use super::*;

const S: Series = Series::Crossings;

fn daily(row: &Value) -> u64 {
    let d = &row["daily"];
    let total = ["through_day", "through_night", "switching", "transit"]
        .iter()
        .map(|k| d[*k].as_u64().unwrap())
        .sum::<u64>();
    assert_eq!(d["total"], total, "passengers overlap the movement classes");
    total
}

// Hand score the current, separate-track filings at this one crossing.
// A combined row is evidence at the crossing, never another component.
fn combined(rows: &[Value]) -> Option<u64> {
    let current = |r: &&Value| r["crossing"] == 88 && r["current"] == true;
    let filings: Vec<_> = rows
        .iter()
        .filter(current)
        .filter(|r| r["combined"] == false)
        .collect();
    let totals: Vec<_> = rows
        .iter()
        .filter(current)
        .filter(|r| r["combined"] == true)
        .collect();
    let [total] = totals.as_slice() else {
        return None;
    };
    let [a, b] = filings.as_slice() else {
        return None;
    };
    let sum = daily(a) + daily(b);
    (a["reporter"] != b["reporter"] && sum == daily(total)).then_some(sum)
}

fn carrier(row: &Value, reporter: u32) -> Option<u64> {
    (row["combined"] == false
        && row["operators"] == json!([reporter])
        && row["reporter"] == reporter
        && row["current"] == true)
        .then(|| daily(row))
}

#[test]
fn form71_combined_18_three_records() {
    let r = known(S);
    let counts: Vec<_> = r.rows.iter().map(daily).collect();
    assert_eq!(counts, [7, 11, 18]);
    assert_eq!(combined(&r.rows), Some(18));
    assert_ne!(combined(&r.rows), Some(counts.iter().sum()));
    record(
        "form71_combined_18_three_records",
        &[r],
        json!({"daily":counts,"combined":18}),
        &["double_count_combined"],
    );
}

#[test]
fn form71_attribute_18_to_one_refused() {
    let r = known(S);
    for (i, reporter) in [(0, 4), (1, 7)] {
        assert_eq!(carrier(&r.rows[i], reporter), Some(daily(&r.rows[i])));
        assert_eq!(carrier(&r.rows[2], reporter), None);
    }
    assert_eq!(r.rows[2]["reporter"], 4);
    record(
        "form71_attribute_18_to_one_refused",
        &[r],
        json!({"carrier_4":7,"carrier_7":11,"combined_only":18}),
        &["attribute_combined_to_primary"],
    );
}

fn shared() -> Value {
    let mut row = facts(S).remove(0);
    row["filing"]["operators"] = json!([4, 7]);
    row
}

#[test]
fn form71_shared_track_reporter() {
    let r = read(S, vec![shared()]);
    let [only] = r.rows.as_slice() else {
        panic!("duplicated the shared report")
    };
    assert_eq!(only["reporter"], 4);
    assert_eq!(only["operators"], json!([4, 7]));
    assert_eq!(only["tracks"], 1);
    assert_eq!(daily(only), 7);
    assert_eq!(carrier(only, 4), None);
    record(
        "form71_shared_track_reporter",
        &[r],
        json!({"reporter":4,"operators":[4,7],"movements":7}),
        &[],
    );
}

#[test]
fn form71_weekly_count_empty_daily() {
    let mut f = shared();
    let x = &mut f["filing"];
    x["weekly"] = json!(true);
    x["seasonal"] = json!(true);
    x["flows"][0]["count"] = json!(3);
    let r = read(S, vec![f]);
    assert_eq!(r.rows[0].get("daily"), Some(&Value::Null));
    assert_eq!(r.rows[0]["weekly"], 3);
    assert_eq!(r.rows[0]["seasonal"], true);
    record(
        "form71_weekly_count_empty_daily",
        &[r],
        json!({"daily":null,"weekly":3}),
        &[],
    );
}

#[test]
fn form71_revision_7_to_9_old_cut_new_cut() {
    let old = facts(S);
    let mut revised = old.clone();
    let mut next = old[0].clone();
    next["id"] = json!(4);
    next["filed_ms"] = json!(CUT + 100);
    next["filing"]["flows"][0]["count"] = json!(9);
    revised.push(next);
    let reports = cuts(S, vec![old, revised]);
    let early = &reports[0];
    let late = &reports[1];
    assert_eq!(combined(&early.rows), Some(18));
    assert_eq!(combined(&late.rows), None);
    assert_eq!(late.rows[0]["current"], false);
    assert_eq!(late.rows[2], early.rows[2]);
    assert_eq!(daily(&late.rows[3]) + daily(&late.rows[1]), 20);
    assert_eq!(carrier(&late.rows[3], 4), Some(9));
    assert_ne!(
        late.interpretation.canonical,
        early.interpretation.canonical
    );
    assert_eq!(early.rows.len(), 3);
    assert_eq!(carrier(&early.rows[0], 4), Some(7));
    record(
        "form71_revision_7_to_9_old_cut_new_cut",
        &reports,
        json!({"combined":[18,18],"current_sum":[18,20],"proven":[true,false]}),
        &["stale_sum"],
    );
}

#[test]
fn form71_mixed_crossing_16() {
    let mut f = shared();
    f["filing"]["flows"] = json!([
        {"movement":"through_day","count":8,"passenger":1,"timetable_mph":75},
        {"movement":"through_night","count":4,"passenger":1,"timetable_mph":50},
        {"movement":"switching","count":3,"passenger":0,"timetable_mph":10},
        {"movement":"transit","count":1,"passenger":1,"timetable_mph":20}
    ]);
    let full = read(S, vec![f]);
    let wrong = planted(S, &full, |rows| {
        let d = &mut rows[0]["daily"];
        for key in ["through_day", "through_night"] {
            d[key] = json!(d[key].as_u64().unwrap() - 1);
        }
        for key in ["passenger", "total"] {
            d[key] = json!(d[key].as_u64().unwrap() - 2);
        }
    });
    let (a, b) = (&full.rows[0], &wrong.rows[0]);
    for key in [
        "id",
        "crossing",
        "reporter",
        "tracks",
        "operators",
        "filed_ms",
        "count_year",
    ] {
        assert_eq!(a[key], b[key]);
    }
    assert_eq!((daily(a), daily(b)), (16, 14));
    assert_eq!(a["daily"]["passenger"], 3);
    let through = |r: &Value| {
        r["daily"]["through_day"].as_u64().unwrap() + r["daily"]["through_night"].as_u64().unwrap()
    };
    assert_eq!((through(a), through(b)), (12, 10));
    // Diagnostic Poisson(12) likelihoods in common units exp(-12)/12!.
    let weight = |k: u64| 12_u64.pow(k.try_into().unwrap()) * (k + 1..=12).product::<u64>();
    let weights = [weight(through(a)), weight(through(b))];
    assert_eq!(weights[0] * 11, weights[1] * 12);
    assert_ne!(weights[0], weights[1]);
    record(
        "form71_mixed_crossing_16",
        &[full, wrong],
        json!({"total":16,"through":[12,10],"poisson12_weights":weights}),
        &["freight_only_shortcut"],
    );
}
