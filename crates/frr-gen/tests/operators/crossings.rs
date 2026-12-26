fn through(n: u32, mph: u16) -> Value {
    json!({"movement":"through_day","count":n,"passenger":0,"timetable_mph":mph})
}
fn one_crossing() -> Value {
    facts(Series::Crossings).remove(0)
}

#[test]
fn form71_combined_18() {
    let r = known(Series::Crossings);
    assert_eq!(r[2]["daily"]["total"], 18);
    assert_eq!(
        r[2]["highest_timetable_mph"], 20,
        "the primary supplies the other fields"
    );
    assert_eq!(r[1]["tracksignaled"], false, "PTC-only sensitivity");
    assert_eq!(
        r[0]["tracksignaled"], true,
        "truthful Yes under continuation"
    );
    assert_eq!(r[0]["warning_activation"], false);
}

#[test]
fn form71_staggered_correction() {
    let s = Series::Crossings;
    let mut f = facts(s);
    let mut corrected = one_crossing();
    corrected["id"] = json!(4);
    corrected["filed_ms"] = json!(500);
    corrected["filing"]["flows"][0]["count"] = json!(9);
    f.push(corrected);
    f.reverse();
    let r = render(s, &f);
    assert_eq!(r[0]["current"], false);
    assert_eq!(r[2]["current"], true);
    assert_eq!(r[2]["daily"]["total"], 18);
    assert_eq!(r[3]["daily"]["total"], 9);
    eprintln!("Component 7 superseded by 9, combined record 18 unchanged at later cut");
}

#[test]
fn form71_mixed_crossing_16() {
    let mut x = one_crossing();
    let fields = &mut x["filing"];
    fields["operators"] = json!([4, 7]);
    fields["flows"] = json!([
        {"movement":"through_day","count":8,"passenger":1,"timetable_mph":75},
        {"movement":"through_night","count":4,"passenger":1,"timetable_mph":50},
        {"movement":"switching","count":3,"passenger":0,"timetable_mph":10},
        {"movement":"transit","count":1,"passenger":1,"timetable_mph":20}]);
    let r = render(Series::Crossings, &[x]);
    let d = &r[0]["daily"];
    assert_eq!(d["total"], 16);
    assert_eq!(d["passenger"], 3);
    let through = d["through_day"].as_u64().unwrap() + d["through_night"].as_u64().unwrap();
    assert_eq!(through, 12);
    assert_ne!(through, 10, "freight-only population");
    assert_eq!(r[0]["operators"], json!([4, 7]));
    assert_eq!(r[0]["highest_timetable_mph"], 75);
    assert_eq!(r[0]["typical_mph"], json!([10, 15]));
    eprintln!(
        "July 2016 mixed crossing: twelve through movements and sixteen total, including three passengers"
    );
}

#[test]
fn form71_zero_and_1mph_valid() {
    for mph in 0..=1 {
        let mut input = one_crossing();
        input["filing"]["flows"] = json!([through(if mph == 0 { 0 } else { 1 }, mph)]);
        input["filing"]["typical_mph"] = json!([mph, mph]);
        let r = render(Series::Crossings, &[input]);
        assert_eq!(r[0]["highest_timetable_mph"], mph);
        assert!(r[0]["daily"]["total"].is_number());
    }
    eprintln!("Kept both a no-traffic zero and an active one-mph report");
}

#[test]
fn form71_verification_copy_and_weekly_fields() {
    let mut first = one_crossing();
    first["filing"]["weekly"] = json!(true);
    first["filing"]["seasonal"] = json!(true);
    first["filing"]["flows"] = json!([through(3, 20)]);
    let link = |id: u32, filing: Value| json!({"id":id,"crossing":88,"reporter":4,"filed_ms":100*id,"filing":filing});
    let items = vec![
        first,
        link(2, json!({"event":"verify","prior":1,"year":2025})),
        link(3, json!({"event":"copy","prior":2,"batch":87})),
        link(4, json!({"event":"restamp","prior":3})),
    ];
    let r = render(Series::Crossings, &items);
    for (i, row) in r.iter().enumerate() {
        assert_eq!(row["count_year"], if i == 0 { 2024 } else { 2025 });
        assert_eq!(row["current"], i == 3);
        assert!(row["daily"].is_null());
        assert_eq!(row["weekly"], 3);
        assert_eq!(row["seasonal"], true);
    }
    assert_eq!(r[2]["batch"], 87);
    assert_eq!(r[3]["event"], "restamped");
    eprintln!("Weekly-only II.1.E survives a verified count, stale copy and restamp");
}

#[test]
fn signal_response_is_not_warning_activation_or_speed() {
    let mut x = one_crossing();
    x["filing"]["equipment"]["filing_error_ppm"] = json!(1000000);
    x["filing"]["warning_activation"] = json!(true);
    let r = render(Series::Crossings, &[x]);
    assert_eq!(r[0]["tracksignaled"], false);
    assert_eq!(r[0]["warning_activation"], true);
    assert_eq!(r[0]["highest_timetable_mph"], 20);
    eprintln!("An activated reporting error changed II.6 only");
}

#[test]
fn form54_joint_operation_two_reports() {
    let s = Series::Incidents;
    let r = known(s);
    for i in 0..2 {
        assert_eq!(r[i]["references"][0], r[1 - i]["report_id"]);
        assert_ne!(r[i]["report_id"], r[1 - i]["report_id"]);
    }
    for field in ["exposure", "hazard_ppm"] {
        let mut f = facts(s);
        f[0][field] = json!(0);
        assert!(render(s, &f).is_empty(), "ignored {field}");
    }
    let mut f = facts(s);
    f[0]["position_error_mm"] = json!(200);
    f[0]["density_error_ppm"] = json!(100000);
    let changed = render(s, &f);
    assert_eq!(changed, render(s, &f));
    assert_ne!(changed, r);
    for (new, prior) in changed.iter().zip(&r) {
        assert!(new["point_mm"].as_i64().unwrap().abs_diff(503001) <= 200);
        let value = prior["tons_per_mile"].as_u64().unwrap();
        assert!(new["tons_per_mile"].as_u64().unwrap().abs_diff(value) <= value / 10);
    }
}

#[test]
fn crossing_incompatible_and_future_revisions_refuse() {
    let s = Series::Crossings;
    for key in ["filed_ms", "crossing", "id"] {
        let mut f = facts(s);
        f[2][key] = json!(match key {
            "filed_ms" => CUT + 100,
            "id" => 1,
            _ => 89,
        });
        assert!(
            once(s, Purpose::Discovery, &f).is_err(),
            "accepted inconsistent {key}"
        );
    }
    let mut f = facts(s);
    f[2]["filing"]["components"] = json!([1, 1]);
    assert!(once(s, Purpose::Discovery, &f).is_err());
    eprintln!("No cross-crossing joins, future records, duplicate filing or duplicated component");
}
