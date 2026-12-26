#[test]
fn nei_even_split_class_i() {
    let s = Series::Emissions;
    let r = known(s);
    assert_eq!(r[0]["gallons_x1000"], 90000);
    assert_eq!(r[1]["gallons_x1000"], 220000);
    let mut f = facts(s);
    f[4]["carriers"] = json!([3, 1, 2]);
    f[6]["exposure"] = json!(999999);
    assert_eq!(
        render(s, &f),
        r,
        "short-line activity displaced length weighting"
    );
    f[4]["clips"][1]["mm"] = json!(199);
    assert!(
        once(s, Purpose::Discovery, &f).is_err(),
        "lost a county share"
    );
    f = facts(s);
    f[4]["year"] = json!(2023);
    assert!(
        once(s, Purpose::Discovery, &f).is_err(),
        "same-year activity leaked"
    );
}

#[test]
fn dem_bridge_deck_removed() {
    let profile = frr_gen::profile::ShortlineProfile::load().unwrap();
    let r = known(Series::Terrain);
    for (i, z) in [48000, 38000, 28000, 38000].into_iter().enumerate() {
        let t = profile.sample(r[i]["s_mm"].as_u64().unwrap()).unwrap();
        assert_eq!(t.rail_mm, frr_core::quantity::Rational::from_integer(48000));
        assert_eq!(r[i]["dem_mm"], z);
        assert_eq!(r[i]["lidar"][0]["class"], "ground");
        assert_eq!(r[i]["lidar"].as_array().unwrap().len(), 1);
    }
}

#[test]
fn dem_culvert_and_tunnel_observe_distinct_surfaces() {
    use frr_core::ContentHash;
    use frr_net_schema::{ProfileSupport, StructureKind};
    let ref_profile = frr_gen::profile::ShortlineProfile::load().unwrap();
    let mut profile = ref_profile.rail_profile().clone();
    let knots = [
        (10_000_000_u64, 48_000_i32, 38_000_i32),
        (10_400_000, 48_000, 18_000),
    ];
    let mut elevation = b"frr.gen.shortline-elevations.v1\0".to_vec();
    for (at, z, _) in knots {
        elevation.extend(at.to_be_bytes());
        elevation.extend(z.to_be_bytes());
    }
    profile.elevations = ContentHash::hash(&elevation);
    for (kind, expected, count) in [
        (StructureKind::Tunnel, 28_100, 1),
        (StructureKind::Unknown, 48_100, 2),
        (StructureKind::Culvert, 48_100, 2),
    ] {
        let ProfileSupport::Structure(ref mut span) = profile.support[1].value else {
            panic!("bridge support missing")
        };
        span.kind = kind;
        let mut point = json!({"surface":{"source":"profile","record":profile.canonical_bytes(),"knots":knots},
            "samples_mm":[10_200_000],"resolution_mm":100,"vertical_error_mm":86});
        let row = render(Series::Terrain, std::slice::from_ref(&point));
        assert_eq!(row[0]["dem_mm"], expected);
        assert_eq!(row[0]["lidar"].as_array().unwrap().len(), count);
        point["surface"]["knots"][0][1] = json!(47999);
        assert!(once(Series::Terrain, Purpose::Discovery, &[point]).is_err());
    }
    eprintln!(
        "Underground rail absent, ambiguous structures treated as culverts, bias and resolution applied"
    );
}

#[test]
fn osm_thinning_declared() {
    let s = Series::Mapping;
    known(s);
    // 4096 positive and 4096 negative opportunities fixed before any draw.
    // Countermetric: false positives. Six binomial SD at p=.25 and p=.125
    // (167 and 127 respectively, rounded upward).
    let mut input = vec![
        json!({"kind":"law","region":7,"feature":1,"omission_ppm":250000,
        "position_mm":500,"false_positive_ppm":125000,"visibility_ppm":500000}),
    ];
    for id in 0..8192 {
        input.push(
            json!({"kind":"site","site":id,"region":7,"feature":1,"position_mm":id*1000,
            "present":id<4096,"unobstructed":id!=5}),
        );
    }
    let out = render(s, &input);
    let audit = |rows: &[Value]| {
        rows.iter()
            .filter(|r| r["layer"] == "audit")
            .cloned()
            .collect::<Vec<_>>()
    };
    let (mut true_count, mut false_count, mut shifted) = (0_u64, 0_u64, 0_u64);
    for row in out.iter().filter(|r| r["layer"] == "map") {
        let id = row["site"].as_i64().unwrap();
        let shift = row["position_mm"].as_i64().unwrap().abs_diff(id * 1000);
        assert!(shift <= 500);
        shifted += u64::from(shift != 0);
        if id < 4096 {
            true_count += 1;
        } else {
            false_count += 1;
        }
    }
    let labels = audit(&out);
    eprintln!(
        "4096 positives, 4096 negatives. Retained {true_count}, spurious {false_count}, shifted {shifted}, labels {}",
        labels.len()
    );
    assert!(true_count.abs_diff(3072) <= 167);
    assert!(false_count.abs_diff(512) <= 127);
    assert!(shifted > 3000 && labels.len().abs_diff(4096) <= 272);
    assert!(labels.iter().all(|r| r["site"] != 5));
    input[0]["omission_ppm"] = json!(1000000);
    input[0]["false_positive_ppm"] = json!(0);
    let no_map = render(s, &input);
    assert_eq!(labels, no_map, "visibility changed with the thinning rule");
}

#[test]
fn dot_gis_seeded_counties_only() {
    let s = Series::StateGis;
    let r = known(s);
    assert_eq!(r.len(), 2);
    assert!(
        r.iter()
            .all(|v| v["county"] == 19013 && v["vintage"] == 20221231)
    );
    let mut f = facts(s);
    f[0]["vintage"] = json!(20230101);
    f[0]["label_error_ppm"] = json!(0);
    assert_eq!(render(s, &f)[1]["track_class"], 6);
    f[0]["omission_ppm"] = json!(1000000);
    assert_eq!(render(s, &f).len(), 1);
}

#[test]
fn county_local_segment_ids_do_not_share_draws() {
    let s = Series::StateGis;
    let county = |id| {
        let mut data = vec![json!({"kind":"county","county":id,"vintage":20221231,
            "omission_ppm":500000,"label_error_ppm":500000,"osm_complete":false})];
        for segment in 0..256 {
            data.push(
                json!({"kind":"segment","county":id,"segment":segment,"as_of":20221010,
                "track_class":3,"control":1}),
            );
        }
        data
    };
    let one = county(19013);
    let two = county(19015);
    let a = render(s, &one);
    let b = render(s, &two);
    let ids = |rows: &[Value]| {
        rows.iter()
            .filter_map(|r| r["segment"].as_u64())
            .collect::<BTreeSet<_>>()
    };
    assert_ne!(
        ids(&a),
        ids(&b),
        "256 repeated local IDs shared a thinning mask"
    );
    let all = render(s, &[two, one].concat());
    for (id, isolated) in [(19013, a), (19015, b)] {
        let rows: Vec<_> = all
            .iter()
            .filter(|row| row["county"] == id)
            .cloned()
            .collect();
        assert_eq!(
            rows, isolated,
            "county {id} changed on joining or reordering layers"
        );
    }
    eprintln!(
        "256 local segment keys per county retained their individual omission and label draws"
    );
}

#[test]
fn anchors_own_support() {
    let s = Series::Anchors;
    let values = known(s);
    assert_eq!(values[1]["ambiguous"], true);
    assert!(values[1].get("trains").is_none());
    let mut bad = facts(s);
    bad[1]["upper_exclusive"] = json!(5);
    assert!(once(s, Purpose::Discovery, &bad).is_err());
    bad = facts(s);
    bad[2]["to"] = json!(20210229);
    assert!(once(s, Purpose::Discovery, &bad).is_err());
}
