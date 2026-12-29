use super::*;
use std::collections::{BTreeMap, BTreeSet};

const S: Series = Series::Service;
const WEEK: i64 = 7 * 86_400_000;

fn system(rows: &[Value], field: &str, dimension: &str) -> u64 {
    let values: Vec<_> = rows
        .iter()
        .filter(|r| r.get(dimension) == Some(&Value::Null))
        .map(|r| r[field].as_u64().unwrap())
        .collect();
    assert_eq!(values.len(), 1);
    values[0]
}

fn hours(r: &Reading) -> u64 {
    system(&r.rows, "hours_x1000", "terminal")
}

#[test]
fn ep724_16_2_3() {
    let clean = known(S);
    let mut elapsed = Vec::new();
    for f in &clean.facts {
        if f["kind"] == "visit" && f["run_through"] == false {
            elapsed.push(f["end_ms"].as_u64().unwrap() - f["start_ms"].as_u64().unwrap());
        }
    }
    elapsed.sort_unstable();
    assert_eq!(elapsed, [36_000_000, 72_000_000, 72_000_000]);
    let wrong = planted(S, &clean, |rows| {
        let terminal: Vec<_> = rows
            .iter()
            .filter(|r| r["terminal"].is_number())
            .map(|r| r["hours_x1000"].as_u64().unwrap())
            .collect();
        let average = terminal.iter().sum::<u64>() / terminal.len() as u64;
        let system = rows
            .iter_mut()
            .find(|r| r.get("terminal") == Some(&Value::Null))
            .unwrap();
        system["hours_x1000"] = json!(average);
    });
    let sum = elapsed.iter().sum::<u64>();
    let denominator = elapsed.len() as u64 * 3600;
    let expected = (sum + denominator / 2) / denominator;
    assert_eq!(expected, 16_667);
    assert_eq!(hours(&wrong), 15_000);
    assert_ne!(hours(&wrong), expected);
    let observed = if std::env::var("E2E_PLANT").as_deref() == Ok("average_of_means") {
        eprintln!(
            "MUTANT_ACTIVATED: average_of_means (system {} thousandths of an hour)",
            hours(&wrong)
        );
        &wrong
    } else {
        &clean
    };
    assert_eq!(
        hours(observed),
        expected,
        "system dwell must weight eligible visits"
    );
    record(
        "ep724_16_2_3",
        &[clean, wrong],
        json!({
            "eligible":elapsed.len(),"hours":[50,3],"hours_x1000":expected,"unweighted":15000
        }),
        &["average_of_means"],
    );
}

fn gauge_trace() -> (Digest, Vec<Value>, usize) {
    let trace = include_str!("../../../fixtures/gauge/recipes/up-ep724-dwell/trace.jsonl");
    let capture: toml::Value = toml::from_str(include_str!(
        "../../../fixtures/gauge/recipes/up-ep724-dwell/capture.toml"
    ))
    .unwrap();
    let mut framed = Vec::new();
    for file in [
        include_str!("../../../fixtures/gauge/recipes/up-ep724-dwell/recipe.toml"),
        include_str!("../../../fixtures/gauge/recipes/up-ep724-dwell/segment.toml"),
        trace,
    ] {
        framed.extend_from_slice(&(file.len() as u64).to_be_bytes());
        framed.extend_from_slice(file.as_bytes());
    }
    let pin = Digest::hash(&framed);
    assert_eq!(pin.to_string(), capture["inputs_blake3"].as_str().unwrap());
    let mut pending = BTreeMap::new();
    let mut inventory = BTreeSet::new();
    let mut visits = vec![facts(S).remove(0)];
    let mut last = 0;
    for line in trace.lines() {
        let event: Value = serde_json::from_str(line).unwrap();
        let car = event["car"].as_str().unwrap().to_owned();
        let at = event["at"].as_i64().unwrap();
        assert!(at >= last);
        last = at;
        // Track occupancy and reportable dwell have different end events.
        if at <= 3510 {
            if event["on_track"] == true {
                inventory.insert(car.clone());
            } else {
                inventory.remove(&car);
            }
        }
        let end = match event["event"].as_str().unwrap() {
            start @ ("train-arrival" | "customer-release") => {
                assert!(
                    pending
                        .insert(
                            car,
                            (at, start.replace('-', "_"), event["class"] == "run-through")
                        )
                        .is_none()
                );
                continue;
            }
            "customer-placement" if event["placement"] == "constructive" => {
                "constructive_placement"
            }
            "train-departure" if !pending.contains_key(&car) => {
                assert_eq!(car, "C2", "only C2 clears after placement");
                continue;
            }
            "train-departure" => "train_departure",
            other => panic!("unmapped trace event {other}"),
        };
        let (from, start, run_through) = pending.remove(&car).unwrap();
        visits.push(json!({
            "kind":"visit","day":at/1440,"terminal":8,"start":start,"end":end,
            "start_ms":from*60_000,"end_ms":at*60_000,"run_through":run_through,
            "stored":false,"bad_order":false,"maintenance":false
        }));
    }
    assert!(pending.is_empty());
    assert_eq!(
        inventory,
        BTreeSet::from(["C1".to_string(), "R1".to_string()])
    );
    (pin, visits, inventory.len())
}

#[test]
fn ep724_run_through_excluded() {
    let (pin, visits, inventory) = gauge_trace();
    let mut all = visits.clone();
    let mut eligible = Vec::new();
    for v in &mut all[1..] {
        if v["run_through"] == true {
            v["run_through"] = json!(false);
        } else {
            eligible
                .push((v["end_ms"].as_i64().unwrap() - v["start_ms"].as_i64().unwrap()) / 60_000);
        }
    }
    assert_eq!(eligible, [1080, 1800]);
    assert_eq!(inventory, 2);
    let read_week = |input| observations(S, vec![input], WEEK, None).pop().unwrap();
    let correct = read_week(visits);
    let included = read_week(all);
    assert_eq!((hours(&correct), hours(&included)), (24_000, 16_500));
    record(
        "ep724_run_through_excluded",
        &[correct, included],
        json!({
            "gauge_input":pin,"eligible_minutes":eligible,"inventory_at_3510":inventory,
            "hours_x1000":[24000,16500]
        }),
        &["include_run_through"],
    );
}

// Independent §10 fixture rule: earliest evidenced release at the cut
// with all seven covered days. Arrival order is immaterial. Discovery
// eligibility under this predicate gives no real Monitor authority.
fn weekly_outcome(reports: &[Reading], deadline: i64, minimum: u32) -> Option<u64> {
    reports
        .iter()
        .filter(|r| {
            let release = &r.batch.manifest().release;
            let header = &r.rows[0];
            header["reporter"] == "UP"
                && header["publisher_label"] == 20191211
                && header["method"] == "UP-2019-12-02"
                && release.delivered_ms <= deadline
                && header["days"].as_u64().unwrap().count_ones() >= minimum
        })
        .min_by_key(|r| r.batch.manifest().release.published_ms)
        .map(|r| r.rows[0]["revision"].as_u64().unwrap())
}

#[test]
fn ep724_partial_week_restatement() {
    let mut partial = facts(S);
    partial[0]["revision"] = json!(0);
    partial[0]["days"] = json!(1);
    partial[2]["day"] = json!(1);
    let mut complete = partial.clone();
    complete[0] = facts(S).remove(0);
    let mut reports = observations(S, vec![partial, complete], WEEK, None);
    let as_of = |r: &Reading| r.batch.manifest().release.delivered_ms;
    let (first, second) = (as_of(&reports[0]), as_of(&reports[1]));
    assert!(first < second);
    assert_eq!(reports[0].rows[0]["partial"], true);
    assert_eq!(reports[1].rows[0]["partial"], false);
    for (i, speed) in [20_000, 33_333].into_iter().enumerate() {
        let r = &reports[i];
        assert_eq!(r.rows[0]["release_cut_ms"], as_of(r) - 2);
        assert_eq!(system(&r.rows, "mph_x1000", "train_type"), speed);
        assert_eq!(hours(r), 16_667);
    }
    assert_ne!(
        reports[0].interpretation.canonical,
        reports[1].interpretation.canonical
    );
    assert_eq!(weekly_outcome(&reports, first, 7), None);
    assert_eq!(weekly_outcome(&reports, second - 1, 7), None);
    assert_eq!(weekly_outcome(&reports, second, 7), Some(1));
    assert_eq!(weekly_outcome(&reports, second, 1), Some(0));
    reports.reverse();
    assert_eq!(weekly_outcome(&reports, second, 7), Some(1));
    reports.reverse();
    record(
        "ep724_partial_week_restatement",
        &reports,
        json!({
            "minimum_days":7,"cuts":[first,second],"eligible":[null,1],
            "speed_mph_x1000":[20000,33333],"dwell_hours_x1000":16667
        }),
        &["partial_is_complete"],
    );
}
