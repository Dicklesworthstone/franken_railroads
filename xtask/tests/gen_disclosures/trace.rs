use super::*;
use sha2::{Digest as _, Sha256};
use std::collections::BTreeSet;

#[test]
fn traces_cover_operator_inputs() {
    let mut covered = BTreeSet::new();
    let mut cases = Vec::new();
    let mut reports = Vec::new();
    for instructions in catalogue().unwrap() {
        let s = instructions.series;
        let op = bind(s, &[CUT]);
        assert!(covered.insert(instructions.input.clone()));
        assert_eq!(op.card().input_schema.name(), instructions.input);
        assert_eq!(op.card().coverage, PrefixCoverage::Committed);
        assert!(op.card().parity.is_none());
        assert_eq!(
            format!("{:x}", Sha256::digest(fixture(s).as_bytes())),
            instructions.fixture_sha256
        );
        let reading = known(s);
        let basis = sample(s)["basis"].as_str().unwrap().to_owned();
        assert!(!basis.is_empty() && !reading.facts.is_empty() && !reading.rows.is_empty());
        cases.push(json!({
            "series":s, "schema":instructions.input, "card":reading.card,
            "fixture_sha256":instructions.fixture_sha256, "hand_score":basis,
            "trace":digest(&reading.facts), "table":reading.interpretation.canonical.0,
            "distribution_review_required":op.contract().sampling_and_masking.is_some()
        }));
        reports.push(reading);
    }
    assert_eq!(covered.len(), 13);
    record(
        "traces_cover_operator_inputs",
        &reports,
        json!({"traces":cases}),
        &[],
    );
}

#[test]
fn planted_route_substitution() {
    let legitimate = known(Series::Incidents);
    let mut altered = legitimate.facts.clone();
    let primary = &mut altered[0]["reporters"][0];
    assert_eq!(primary["basis"], "track");
    primary["basis"] = json!("route");
    let wrong = read(Series::Incidents, altered);
    let support = |r: &Reading| {
        let record = &r.rows[0];
        record["report_id"] == 17 && record["basis"] == "track" && record["tons_per_mile"] == 100
    };
    assert!(support(&legitimate));
    assert!(!support(&wrong));
    assert_eq!(wrong.rows[0]["tons_per_mile"], 200);
    assert_eq!(legitimate.rows[1], wrong.rows[1]);
    record(
        "planted_route_substitution",
        &[legitimate, wrong],
        json!({"report_id":17,"track":100,"route":200}),
        &["route_for_track"],
    );
}

#[test]
fn planted_form55_county() {
    let r = known(Series::TrainMiles);
    let month: SystemMonth = serde_json::from_value(r.rows[0].clone()).unwrap();
    let system = month
        .at_support(ReportSupport::SystemMonth, 4, 202603)
        .unwrap();
    assert_eq!(system.hq_labels.len(), 3);
    assert_eq!(system.freight_miles_x1000, 2000);
    for &county in &system.hq_labels {
        assert!(
            month.at_support(ReportSupport::County, 4, 202603).is_err(),
            "Class I HQ label {county} was admitted as freight geography"
        );
    }
    let mut allocated = r.rows[0].clone();
    allocated["county"] = json!(system.hq_labels.first().unwrap());
    let bytes = format!("{allocated}\n").into_bytes();
    let parser = decoder::registered(Series::TrainMiles, r.batch.rule());
    let bad = acquisition(&bytes, r.interpretation.schema.clone());
    let refusal = parser.parse(&bad, &Captured(bytes)).unwrap_err();
    assert_eq!(refusal.row, Some(1));
    record(
        "planted_form55_county",
        &[r],
        json!({"scope":"system_month","labels":3,"county":false}),
        &["county_allocation"],
    );
}

#[test]
fn planted_private_price() {
    let r = known(Series::Puws);
    let mut changed = r.facts.clone();
    for bill in &mut changed {
        bill["private_rate"] = json!(1);
    }
    let masked = read(Series::Puws, changed);
    assert_eq!(r.rows, masked.rows);
    let mut leaking = r.rows.clone();
    leaking[0]["private_price"] = r.facts[0]["private_rate"].clone();
    let mut bytes = Vec::new();
    for row in leaking {
        serde_json::to_writer(&mut bytes, &row).unwrap();
        bytes.push(b'\n');
    }
    let parser = decoder::registered(Series::Puws, r.batch.rule());
    let bad = acquisition(&bytes, r.interpretation.schema.clone());
    let denied = parser.parse(&bad, &Captured(bytes)).unwrap_err();
    assert_eq!(denied.row, Some(1));
    assert!(
        !denied
            .detail
            .contains(&r.facts[0]["private_rate"].to_string())
    );
    record(
        "planted_private_price",
        &[r, masked],
        json!({"same_projection":true,"denied_row":denied.row}),
        &["private_price"],
    );
}
