#[test]
fn puws_masking_fixture() {
    let s = Series::Puws;
    let expected = known(s);
    assert_eq!(
        expected
            .iter()
            .map(|r| r["expansion"].as_u64().unwrap())
            .sum::<u64>(),
        10
    );
    let mut f = facts(s);
    for bill in &mut f {
        bill["shipper"] = json!("Another firm");
        bill["route"] = json!([10701]);
        bill["private_rate"] = json!(1);
    }
    let mut part = f[1].clone();
    part["cars"] = json!(1);
    part["revenue_cents"] = json!(2);
    f[1]["cars"] = json!(1);
    f[1]["revenue_cents"] = json!(1);
    f.push(part);
    f.reverse();
    assert_eq!(
        render(s, &f),
        expected,
        "splitting one bill or changing sealed fields leaked"
    );
}

#[test]
fn r1_700_no_siding_inventory() {
    let result = known(Series::Road);
    assert!(
        result
            .iter()
            .all(|r| r.get("segment").is_none() && r.get("track").is_none())
    );
    assert_eq!(result[0]["miles_x1000"][3], 1000);
    assert_eq!(result[1]["road_miles_x1000"], 1000);
    assert_eq!(result[2]["road_miles_x1000"], 2000);
}

#[test]
fn r1_720_two_year_reclass() {
    let s = Series::Tonnage;
    let current = known(s);
    let mut f = facts(s);
    f[0]["track"]["prior"]["kg_per_mm"] = json!(907184740);
    let first = render(s, &f);
    assert_eq!(first[0]["category"], "C");
    assert_eq!(first[0]["million_gtm_per_track_mile_x1000"], 6000);
    assert_eq!(current[0]["category"], "B");
    f[0]["track"]["prior"] = Value::Null;
    assert_eq!(render(s, &f)[0]["history_unsupported"], true);
    f[0]["track"]["prior"] = json!({"year":2023,"kg_per_mm":5443108440_u64});
    assert_eq!(
        once(s, Purpose::Discovery, &f),
        Err(RenderError::OutOfScope)
    );
    eprintln!("Same six-million density on either side of a two-year classification witness");
}

#[test]
fn r1_720_passenger_excluded() {
    let s = Series::Tonnage;
    let mut f = facts(s);
    let full = render(s, &f);
    f[1]["passenger_kg"] = json!(0);
    f[0]["track"]["passenger_service"] = json!(false);
    let only = render(s, &f);
    assert_eq!(only[0], full[0]);
    assert_eq!(full[1]["category"], "F");
    f[3]["trailing_kg"] = json!(0);
    let no_rights = render(s, &f);
    assert_eq!(no_rights[0], full[0]);
    assert_eq!(only[1]["line104_kgtm"], 7000);
    assert_eq!(no_rights[1]["line104_kgtm"], 6000);
    eprintln!("Passenger changes F, host-maintained traffic changes 755. Neither moves the B bin.");
}

#[test]
fn density_edges_and_switching_support() {
    let s = Series::Tonnage;
    let mut f = facts(s);
    f.truncate(2);
    f[1]["locomotive_kg"] = json!(0);
    for (mass, bin) in [
        (0, "D"),
        (907184739, "D"),
        (907184740, "C"),
        (4535923699_u64, "C"),
        (4535923700, "B"),
        (18143694799, "B"),
        (18143694800, "A"),
    ] {
        f[0]["track"]["prior"]["kg_per_mm"] = json!(mass);
        f[1]["trailing_kg"] = json!(mass);
        assert_eq!(render(s, &f)[0]["category"], bin, "boundary at {mass} kg");
    }
    f[0]["track"]["usage"] = json!("switching");
    assert_eq!(render(s, &f)[0]["category"], "E");
    f[0]["track"]["usage"] = json!("passenger_only");
    f[1]["trailing_kg"] = json!(0);
    let rows = render(s, &f);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["category"], "F");
    eprintln!("Checked both sides of all three cut points, switching and dedicated passenger");
}

#[test]
fn r1_720_755_bnsf_residual() {
    let b = &sample(Series::Tonnage)["bnsf_2025_kgtm"];
    let line = b["line104"].as_u64().unwrap();
    let correct = residual_ppm(b["sum_of_four_class_products"].as_u64().unwrap(), line).unwrap();
    let shortcut = residual_ppm(b["displayed_total_product"].as_u64().unwrap(), line).unwrap();
    assert_eq!(correct, -16);
    assert_eq!((shortcut + 500) / 1000, 308);
    assert!(shortcut > 300_000);
    assert!(residual_ppm(1, 0).is_err());
    eprintln!(
        "BNSF 2025 reported operands: {correct} ppm. Total-row multiplication plant: {shortcut} ppm."
    );
}

#[test]
fn integer_accumulation_i128() {
    let mut m = MassDistance::default();
    m.record(2_760_000, 1_000_000).unwrap();
    assert_eq!(m.kg_mm(), 2_760_000_000_000_i128);
    assert_eq!(m.thousand_gross_ton_miles().unwrap(), 2);
    let mut split = MassDistance::default();
    for _ in 0..10 {
        split.record(2_760_000, 100_000).unwrap();
    }
    assert_eq!(split, m);
    assert!(split.record(u64::MAX, u64::MAX).is_err());
    assert_eq!(split, m);
    eprintln!("One rounded unit conversion after ten exact increments: {m:?}");
}

#[test]
fn ep724_system_mean_16_2_3() {
    let s = Series::Service;
    let output = known(s);
    assert_eq!(output[4]["hours_x1000"], 16667);
    assert_ne!(output[4]["hours_x1000"], (20000 + 10000) / 2);
    assert_eq!(output[1]["mph_x1000"], 33333);
    let mut f = facts(s);
    for flag in ["stored", "bad_order", "maintenance"] {
        let mut event = f[4].clone();
        event[flag] = json!(true);
        f.push(event);
    }
    assert_eq!(render(s, &f)[4], output[4]);
    f[0]["publisher_label"] = json!(20191204);
    assert!(matches!(
        once(s, Purpose::Discovery, &f),
        Err(RenderError::UnverifiedSemantics { .. })
    ));
}

#[test]
fn ep724_largest_ten_do_not_define_system() {
    let s = Series::Service;
    let mut f = facts(s);
    for id in 20..30 {
        let mut visit = f[4].clone();
        visit["terminal"] = json!(id);
        visit["end_ms"] = json!(3_600_000);
        f.push(visit);
    }
    let r = render(s, &f);
    assert_eq!(r.len(), 15);
    assert_eq!(r[4]["hours_x1000"], 4615);
    assert_eq!(r[5]["terminal"], 9);
    assert!(!r.iter().any(|row| row["terminal"] == 29));
    eprintln!("Twelve terminals, all 13 visits (60 hours) in the system denominator, ten exposed");
}

#[test]
fn ep724_partial_week_restatement() {
    let s = Series::Service;
    let op = bind(s, &[CUT, CUT + 500]);
    let id = op.contract().operator;
    let card = op.card().clone();
    let mirror = Forward::register(vec![op]).unwrap();
    let (owner, sealed) = setup(&mirror);
    let clock = StepClock::default();
    let mut e = mirror
        .begin(&owner, &sealed, episode(Purpose::Discovery), &clock)
        .unwrap();
    let mut f = facts(s);
    f[0]["days"] = json!(1);
    f[0]["revision"] = json!(0);
    f[2]["day"] = json!(1);
    let p = e.commit(e.prefix(), CUT, &frame(&card, &f)).unwrap();
    let partial = e.render(id, window(CUT), p).unwrap();
    let mut change = delta(&card, 0, &facts(s)[0]);
    let Change::Insert(data) = change.change else {
        panic!("insert")
    };
    change.change = Change::Correct(data);
    let p = e.commit(p, CUT + 500, &[change]).unwrap();
    let full = e.render(id, window(CUT + 500), p).unwrap();
    assert_ne!(partial.digest(), full.digest());
    assert_eq!(rows(&partial)[0]["partial"], true);
    assert_eq!(rows(&partial)[1]["mph_x1000"], 20000);
    assert_eq!(rows(&full)[0]["partial"], false);
    assert_eq!(rows(&full)[1]["mph_x1000"], 33333);
    assert!(partial.manifest().release.published_ms < full.manifest().release.published_ms);
    eprintln!("One release identity per cut, old bytes remain accessible after correction");
}

#[test]
fn form55_county_label_no_spatial_use() {
    let export = known(Series::TrainMiles);
    let item: SystemMonth = serde_json::from_value(export[0].clone()).unwrap();
    assert_eq!(item.hq_labels.len(), 3);
    assert!(
        item.at_support(ReportSupport::SystemMonth, 4, 202603)
            .is_ok()
    );
    for support in [
        ReportSupport::Point,
        ReportSupport::Segment,
        ReportSupport::County,
        ReportSupport::State,
    ] {
        assert!(item.at_support(support, 4, 202603).is_err());
    }
    assert!(
        item.at_support(ReportSupport::SystemMonth, 4, 202604)
            .is_err()
    );
}

#[test]
fn tariff_fcs_effective_at_cut() {
    let s = Series::Tariffs;
    let expected = known(s);
    let mut f = facts(s);
    f[2]["contract"] = json!({"private_rate":8888});
    assert_eq!(render(s, &f), expected);
    f[0]["until_ms"] = json!(CUT + 1);
    assert!(
        once(s, Purpose::Discovery, &f).is_err(),
        "two live terms for one tariff"
    );
}
