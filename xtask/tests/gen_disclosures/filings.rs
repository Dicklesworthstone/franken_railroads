use super::*;
use frr_gen::{
    generated::generate_world,
    movement::accounting::{SupportInterval, account_movements},
};
use frr_net_schema::Measure;

const S: Series = Series::Tonnage;

fn schedule(reading: &Reading, schedule: u64) -> &Value {
    reading
        .rows
        .iter()
        .find(|r| r["schedule"] == schedule)
        .unwrap()
}

#[test]
fn span_split_toy_filing() {
    let mut store = Evaluator::default();
    let built = generate_world(&mut store, "gen:shortline/v1", 42).unwrap();
    let truth = store
        .open(&store.grant(person(2), Role::Scorer), &built.sealed)
        .unwrap();
    let movement = truth
        .movements
        .unwrap()
        .rows()
        .iter()
        .filter(|m| matches!(m.passage.span.start(), Measure::Linear { .. }))
        .max_by_key(|m| m.passage.span.length())
        .unwrap();
    let span = movement.passage.span;
    let (Measure::Linear { s: start }, Measure::Linear { s: end }) = (span.start(), span.end())
    else {
        panic!("linear Shortline movement")
    };
    let length = end.get() - start.get();
    let mid = Mm::new(start.get() + length / 3);
    let split = [
        SupportInterval {
            support: 1,
            link: span.link(),
            start,
            end: mid,
            track_count: 1,
        },
        SupportInterval {
            support: 2,
            link: span.link(),
            start: mid,
            end,
            track_count: 2,
        },
    ];
    let totals = account_movements(&split, [(span, movement.gross_mass)]).unwrap();
    let gross = movement.gross_mass.get();
    let mut inputs = Vec::new();
    for part in split {
        let row = totals[&part.support];
        let mm = part.end.get() - part.start.get();
        assert_eq!(row.route_length.get(), mm);
        assert_eq!(row.track_length.get(), mm * u64::from(part.track_count));
        assert_eq!(row.mass_distance.get(), i128::from(mm) * i128::from(gross));
        inputs.push(
            json!({"kind":"track","reporter":4,"year":2025,"segment":part.support,
            "track":{"class":1,"maintained_by":4,"track_mm":row.track_length.get(),
                "usage":"line","carried":"D","prior":null,"passenger_service":false}}),
        );
        inputs.push(
            json!({"kind":"movement","reporter":4,"year":2025,"segment":part.support,
            "operator":4,"mm":row.route_length.get(),"locomotive_kg":180_000,
            "trailing_kg":gross.checked_sub(180_000).unwrap(),"passenger_kg":0,"nonrevenue_kg":0}),
        );
    }
    // One third single track, the remainder double. Score directly from
    // the unsplit passage, not by summing rounded partial filings.
    let track = u128::from(2 * length - length / 3);
    let kg_mm = u128::from(gross) * u128::from(length);
    let nearest = |n: u128, d: u128| u64::try_from((n + d / 2) / d).unwrap();
    let miles = nearest(track * 1000, 1_609_344);
    let density = nearest(kg_mm * 1000, 907_184_740 * track);
    let operated = nearest(kg_mm * 1000, 907_184_740 * 1_609_344);
    let r = read(S, inputs);
    assert_eq!(r.rows.len(), 2);
    let freight = schedule(&r, 720);
    assert_eq!(freight["category"], "D");
    assert_eq!(freight["track_miles_x1000"], miles);
    assert_eq!(freight["million_gtm_per_track_mile_x1000"], density);
    assert!(operated > 0);
    assert_eq!(schedule(&r, 755)["line104_kgtm"], operated);
    record(
        "span_split_toy_filing",
        &[r],
        json!({
            "movement_seed":42,"movement_world":built.report.world_commitment,
            "gross_kg":gross,"length_mm":length,"track_mm":track,"gross_kg_mm":kg_mm,
            "miles_x1000":miles,"density_x1000":density,"line104_kgtm":operated
        }),
        &[],
    );
}

fn one_year() -> Reading {
    let mut input = facts(S);
    input[0]["track"]["prior"]["kg_per_mm"] = json!(907_184_740);
    read(S, input)
}

#[test]
fn r1_720_one_year_keeps_bin() {
    let first = one_year();
    let r = schedule(&first, 720);
    assert_eq!(r["category"], "C");
    assert_eq!(r["million_gtm_per_track_mile_x1000"], 6000);
    let mut absent = first.facts.clone();
    absent[0]["track"]["prior"] = Value::Null;
    let unknown = read(S, absent);
    assert!(schedule(&unknown, 720)["category"].is_null());
    assert_eq!(schedule(&unknown, 720)["history_unsupported"], true);
    record(
        "r1_720_one_year_keeps_bin",
        &[first, unknown],
        json!({"current":6000,"carried":"C","missing_history":null}),
        &[],
    );
}

#[test]
fn r1_720_two_years_changes_bin() {
    let first = one_year();
    let second = known(S);
    assert_eq!(
        schedule(&first, 720)["million_gtm_per_track_mile_x1000"],
        schedule(&second, 720)["million_gtm_per_track_mile_x1000"]
    );
    assert_eq!(schedule(&first, 720)["category"], "C");
    assert_eq!(schedule(&second, 720)["category"], "B");
    record(
        "r1_720_two_years_changes_bin",
        &[first, second],
        json!({"at_6000":["C","B"]}),
        &[],
    );
}

#[test]
fn r1_720_passenger_increment_no_change() {
    let mut rows = facts(S);
    let baseline = known(S);
    rows[1]["passenger_kg"] = json!(19_050_879_540_u64);
    let increased = read(S, rows);
    assert_eq!(schedule(&baseline, 720), schedule(&increased, 720));
    let passenger = |r: &Reading| {
        r.rows.iter().find(|v| v["category"] == "F").unwrap()["million_gtm_per_track_mile_x1000"]
            .as_u64()
            .unwrap()
    };
    assert_eq!(
        (passenger(&baseline), passenger(&increased)),
        (20_000, 21_000)
    );
    record(
        "r1_720_passenger_increment_no_change",
        &[baseline, increased],
        json!({"passenger":[20000,21000],"freight":6000}),
        &[],
    );
}

#[test]
fn r1_720_outside_scope_no_change() {
    let mut rows = facts(S);
    let registered = known(S);
    let (mut other, mut passage) = (rows[0].clone(), rows[1].clone());
    other["track"]["maintained_by"] = json!(7);
    other["segment"] = json!(3);
    passage["segment"] = json!(3);
    passage["operator"] = json!(7);
    rows.extend([other, passage]);
    let outside = read(S, rows.clone());
    assert_eq!(registered.rows, outside.rows);
    rows[4]["track"]["maintained_by"] = json!(4);
    let inside = read(S, rows);
    assert_eq!(schedule(&inside, 720)["track_miles_x1000"], 2000);
    assert_eq!(schedule(&outside, 720)["track_miles_x1000"], 1000);
    assert_eq!(schedule(&outside, 755), schedule(&inside, 755));
    record(
        "r1_720_outside_scope_no_change",
        &[registered, outside, inside],
        json!({"track_miles_x1000":[1000,1000,2000]}),
        &[],
    );
}

// This equality is for the one-mile common-population control ONLY.
// Host-maintained movements must never be reconciled against this product.
fn common_units(r: &Reading) -> bool {
    let freight = schedule(r, 720);
    let product = freight["track_miles_x1000"].as_u64().unwrap()
        * freight["million_gtm_per_track_mile_x1000"]
            .as_u64()
            .unwrap();
    product == 1000 * schedule(r, 755)["line104_kgtm"].as_u64().unwrap()
}

#[test]
fn r1_755_trackage_rights_720_fixed() {
    let mut input = facts(S);
    input[0]["track"]["passenger_service"] = json!(false);
    input[1]["passenger_kg"] = json!(0);
    let common = read(S, input[..2].to_vec());
    let host = read(S, input);
    assert_eq!(schedule(&common, 720), schedule(&host, 720));
    assert_eq!(schedule(&common, 755)["line104_kgtm"], 6000);
    assert_eq!(schedule(&host, 755)["line104_kgtm"], 7000);
    assert!(common_units(&common));
    let swap = planted(S, &common, |rows| {
        let filing = rows.iter_mut().find(|r| r["schedule"] == 755).unwrap();
        for field in [
            "line104_kgtm",
            "freight_locomotive_kgtm",
            "freight_trailing_kgtm",
        ] {
            filing[field] = json!(filing[field].as_u64().unwrap() * 1000);
        }
    });
    assert!(
        !common_units(&swap),
        "plain GTM labeled as thousand GTM passed"
    );
    record(
        "r1_755_trackage_rights_720_fixed",
        &[common, host, swap],
        json!({"enrolled_720":6000,"operated_755":[6000,7000],"swap_factor":1000}),
        &["unit_swap_same_population"],
    );
}
