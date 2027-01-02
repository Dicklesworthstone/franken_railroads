//! Unit controls for the collector. No test produces an ISA filing.
use super::*;

fn bench_build(native: bool) -> String {
    let message = |kind: &str, name: &str| {
        json!({
            "reason":"compiler-artifact","package_id":"path+file:///checkout/crates/frr-bench#0.1.0",
            "target":{"kind":[kind],"name":name},"executable":format!("/debug/{name}"),
            "profile":{"opt_level":"0","test":kind=="test"},
            "features":if native {vec!["default","native-store"]}else{vec!["default"]}
        })
    };
    format!(
        "{}\n{}\n",
        message("test", "durability"),
        message("bin", "frr-bench")
    )
}

#[test]
fn default_and_native_require_their_own_paired_bin_and_test() -> Result<()> {
    let native = bench_build(true);
    let default = bench_build(false);
    for (suite, good, wrong) in [
        (SUITES[0], &default, &native),
        (SUITES[1], &native, &default),
    ] {
        assert_eq!(binaries(suite, good)?.len(), 2);
        assert!(binaries(suite, wrong).is_err());
        assert!(binaries(suite, good.lines().next().unwrap()).is_err());
        assert!(binaries(suite, &good.repeat(2)).is_err());
        for changed in [
            good.replace("/crates/frr-bench#", "/crates/substitute#"),
            good.replace("default", "mut-rt2-gc-heads-only"),
            good.replace("/debug/", "../debug/"),
            good.replace("\"opt_level\":\"0\"", "\"opt_level\":\"3\""),
        ] {
            assert!(binaries(suite, &changed).is_err(), "{suite}: {changed}");
        }
        eprintln!(
            "{suite}: rejected wrong feature set, unpaired or duplicate targets, package, mutation, path and profile substitutions"
        );
    }
    Ok(())
}

#[test]
fn producers_cover_the_reviewed_runtime_inventory_once() -> Result<()> {
    let registry = ObligationRegistry::load_from_str(OBLIGATIONS_TOML)?;
    let rules: toml::Value = toml::from_str(include_str!("../../../mutations/registry.toml"))?;
    let mut ids = BTreeSet::new();
    let mut suites = BTreeSet::new();
    for ((po, owner), expected) in PARTS.into_iter().zip([2, 1, 4, 3, 1]) {
        let row = row(&registry, po)?;
        let selected = mutations(row, owner);
        assert_eq!(selected.len(), expected);
        for id in selected {
            assert!(ids.insert(id));
            let rules = rules["mutant"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|m| m["id"].as_str() == Some(id))
                .collect::<Vec<_>>();
            assert_eq!(rules.len(), 1);
            assert_eq!(rules[0]["bead"].as_str(), Some(owner));
        }
        for name in &row.tests {
            suites.insert(name.as_str().split_once("::").unwrap().0);
        }
        eprintln!("{po}: {expected} named controls assigned to {owner}");
    }
    assert_eq!(ids.len(), 11);
    assert_eq!(suites, BTreeSet::from(SUITES));
    Ok(())
}

fn envelope() -> Lane {
    let mut lane = Lane {
        host: HOSTS[0].into(),
        parent: "unit-1".into(),
        profile: "debug".into(),
        candidate: "1".repeat(40),
        toolchain: "host: x86_64-unknown-linux-gnu\nrelease: 1.100.0\n".into(),
        binaries: BTreeMap::new(),
        files: BTreeMap::new(),
    };
    for suite in SUITES {
        lane.binaries.insert(suite.into(), digest(suite.as_bytes()));
        if suite.contains("durability") {
            let key = format!("{suite}-bin");
            lane.binaries.insert(key.clone(), digest(key.as_bytes()));
        }
        for role in ["list", "stdout"] {
            lane.files.insert(format!("{role}:{suite}"), String::new());
        }
    }
    for (po, owner) in PARTS {
        lane.files.insert(format!("{po}-{owner}"), String::new());
    }
    lane
}

#[test]
fn runtime_inputs_require_the_full_same_run_and_host() -> Result<()> {
    let mut lane = envelope();
    let check = |lane: &Lane| bind(lane, &"1".repeat(40), "unit-1", HOSTS[0]);
    check(&lane)?;
    assert!(bind(&lane, &lane.candidate, "unit-2", HOSTS[0]).is_err());
    assert!(bind(&lane, &lane.candidate, "unit-1", HOSTS[1]).is_err());
    assert!(bind(&lane, &"2".repeat(40), "unit-1", HOSTS[0]).is_err());
    for key in lane.files.keys() {
        let mut omitted = lane.clone();
        omitted.files.remove(key);
        assert!(check(&omitted).is_err(), "accepted missing {key}");
    }
    lane.binaries.insert(
        format!("{}-bin", SUITES[1]),
        lane.binaries[&format!("{}-bin", SUITES[0])].clone(),
    );
    assert!(check(&lane).is_err());
    eprintln!(
        "checked parent, host, revision, all 15 stream omissions and a reused bench executable"
    );
    Ok(())
}

// Synthetic inputs confined to this format test. Only the real resolver
// runs here. Neither test data nor its output enters the hosted pair.
fn example_lane(host: &str, registry: &ObligationRegistry) -> Result<Lane> {
    let mut lane = envelope();
    lane.host = host.into();
    lane.parent = "unit-fixture".into();
    let (arch, os) = host.split_once('-').unwrap();
    let rules: toml::Value = toml::from_str(include_str!("../../../mutations/registry.toml"))?;
    let all = rules["mutant"].as_array().unwrap();
    let mut suites: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
    for (po, owner) in PARTS {
        let row = row(registry, po)?;
        for test in &row.tests {
            let (suite, name) = test.as_str().split_once("::").unwrap();
            suites.entry(suite).or_default().insert(name);
        }
        let mut runs = vec![];
        let mut controls = BTreeSet::new();
        for rule in all {
            let id = rule["id"].as_str().unwrap();
            if rule["bead"].as_str() != Some(owner)
                || !row.mutations.iter().any(|m| m.as_str() == id)
            {
                continue;
            }
            controls.insert((
                rule["package"].as_str().unwrap(),
                rule["test"].as_str().unwrap(),
            ));
            let mut item = serde_json::to_value(rule)?;
            item["failed"] = item["kills"].clone();
            item["verdict"] = json!("Killed");
            item["exit_code"] = json!(101);
            item["activation"] = json!(1);
            runs.push(item);
        }
        let baselines = controls
            .into_iter()
            .map(|(package, test)| json!({"package":package,"test":test,"exit_code":0,"ok":true}))
            .collect::<Vec<_>>();
        lane.files.insert(format!("{po}-{owner}"),json!({
            "schema":"frr-mutation-report/1","commit":lane.candidate,"host":{"arch":arch,"os":os},
            "baselines":baselines,"mutants":runs,
            "summary":{"registered":all.len(),"killed":runs.len(),"survived":0,"invalid_run":0}
        }).to_string());
    }
    for (suite, names) in suites {
        let n = names.len();
        let mut list = String::new();
        let mut output = format!("running {n} test{}\n", if n == 1 { "" } else { "s" });
        for name in names {
            list.push_str(&format!("{name}: test\n"));
            output.push_str(&format!("test {name} ... ok\n"));
        }
        output.push_str(&format!(
            "test result: ok. {n} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n"
        ));
        lane.files.insert(format!("stdout:{suite}"), output);
        lane.files.insert(format!("list:{suite}"), list);
    }
    Ok(lane)
}

#[test]
fn runtime_review_resolves_ten_receipts_and_rejects_a_swapped_slice() -> Result<()> {
    let mut base: toml::Value = toml::from_str(OBLIGATIONS_TOML)?;
    for item in base["obligation"].as_array_mut().unwrap() {
        item["status"] = toml::Value::String("pending".into());
        item.as_table_mut().unwrap().remove("receipts");
    }
    let initial = toml::to_string(&base)?;
    let registry = ObligationRegistry::load_from_str(&initial)?;
    let mut pair = [
        example_lane(HOSTS[0], &registry)?,
        example_lane(HOSTS[1], &registry)?,
    ];
    let scratch = env::temp_dir().join(format!(
        "runtime-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    fs::create_dir(&scratch)?;
    let root = scratch.join("control");
    resolve(&pair, &root, &initial)?;
    let audit: Value = serde_json::from_slice(&fs::read(root.join("audit.json"))?)?;
    assert_eq!(audit["report"]["substantiated"], 4);
    let receipts = audit["report"]["inputs"]
        .as_object()
        .unwrap()
        .keys()
        .filter(|key| key.starts_with("docs/delivery/receipts/"))
        .count();
    assert_eq!(receipts, 10);
    let other = pair[1].files["PO-RT-1-BD-0046.3"].clone();
    pair[1].files.insert("PO-RT-1-BD-0080".into(), other);
    let failed = scratch.join("substituted");
    let error = resolve(&pair, &failed, &initial).unwrap_err().to_string();
    assert!(
        error.contains("missing baseline frr-runtime/lib:sweep::tests"),
        "{error}"
    );
    assert!(!failed.join("audit.json").exists());
    eprintln!(
        "Isolated format test for 4 POs and 10 receipts. Replacing the slice report with the drain report failed: {error}"
    );
    Ok(())
}
