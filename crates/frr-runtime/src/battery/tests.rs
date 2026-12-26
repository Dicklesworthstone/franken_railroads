#![cfg(test)]
use super::*;

#[test]
fn manifest_rejects_missing_field() {
    for native in [false, true] {
        for field in [
            "seeds",
            "bounds",
            "trace_classes",
            "crash_cuts",
            "mutations",
        ] {
            let mut data = manifest::load(native);
            data["scenarios"][0]
                .as_object_mut()
                .unwrap()
                .remove(field)
                .unwrap();
            let why = manifest::validate(&data, native).unwrap_err();
            assert!(why.contains(field), "{why}");
            eprintln!("{why}");
        }
    }
}

#[test]
fn manifest_rejects_merged_fields() {
    let mut data = manifest::load(true);
    let row = &mut data["scenarios"][0];
    let moved = row.as_object_mut().unwrap().remove("mutations").unwrap();
    row["crash_cuts"]
        .as_array_mut()
        .unwrap()
        .extend(moved.as_array().unwrap().iter().cloned());
    assert!(manifest::validate(&data, true).is_err(), "{data}");
    eprintln!("mixed cut and mutant list rejected");
}

fn capture(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name);
    serde_json::from_reader(File::open(path).unwrap()).unwrap()
}

#[test]
fn declared_mutants_killed() {
    let mut report = if env::var_os("FRR_BATTERY_DIR").is_some() {
        let dir = output_dir();
        let result = mutations::run(
            &dir,
            env::var("E2E_PLANT").as_deref() == Ok("surviving_mutant"),
        );
        write(&dir.join("mutations.json"), &result);
        assert_eq!(result["passed"], true, "{}", result["failed"]);
        result["report"].clone()
    } else {
        capture("battery-mutants.json")
    };
    assert!(mutations::failures(&report).is_empty(), "{report}");
    for row in report["mutants"].as_array().unwrap() {
        eprintln!(
            "{} {} activations, killed by {}",
            row["id"], row["activation"], row["failed"]
        );
    }
    let original = report.clone();
    report["mutants"][0]["activation"] = json!(0);
    assert!(!mutations::failures(&report).is_empty());
    report = original.clone();
    report["baselines"][0]["ok"] = json!(false);
    assert!(!mutations::failures(&report).is_empty());
    report = original;
    report["mutants"][0]["failed"] = json!(["unrelated"]);
    assert!(!mutations::failures(&report).is_empty());
}

#[test]
fn surviving_mutant_fails_battery() {
    let report = capture("battery-survivor.json");
    let id = manifest::MUTANTS[0];
    let row = report["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == id)
        .unwrap();
    assert_eq!(row["verdict"], "Survived");
    assert_eq!(row["exit_code"], 0);
    assert!(row["activation"].as_u64().unwrap() > 0);
    let failures = mutations::failures(&report);
    eprintln!("compiled no-op caught: {failures:?}");
    assert_eq!(failures, [id]);
}

fn lost(dir: &Path, cut: &str, seed: u64) -> Value {
    let mut report = Report::new(dir, true);
    let row = report.manifest["scenarios"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == cut)
        .unwrap()
        .clone();
    report.add(&row, restart::interrupted(cut, seed, true));
    assert_eq!(report.items[0]["store"]["after"]["reservations"], 1);
    let [failure] = report.failures.as_slice() else {
        panic!("{:?}", report.items)
    };
    let path = dir.join(failure["path"].as_str().unwrap());
    let retained: Value = serde_json::from_reader(File::open(path).unwrap()).unwrap();
    assert_eq!(retained, failure["bundle"]);
    assert_eq!(retained["step"], "lost_obligation");
    assert_eq!(retained["seed"], seed);
    for field in [
        "schedule_trace_digest",
        "last_verified_checkpoint",
        "first_divergent_key",
    ] {
        assert!(
            retained[field].as_str().unwrap().parse::<Digest>().is_ok(),
            "{field}"
        );
    }
    retained
}

#[test]
fn planted_lost_obligation() {
    let proof = lost(&output_dir(), "mid_slice", 17);
    eprintln!("unsettled slice grant {proof}");
}

#[test]
fn bundle_replay_reproduces() {
    let first = lost(&output_dir(), "mid_drain", 44);
    assert_eq!(first["replay"]["skip_slice_settlement"], true);
    let replay = lost(
        &output_dir(),
        first["scenario"].as_str().unwrap(),
        first["seed"].as_u64().unwrap(),
    );
    assert_eq!(
        first, replay,
        "the same step, checkpoint, trace and original key must recur"
    );
}

#[test]
fn explored_bound_stated() {
    let dir = output_dir();
    let report = schedule::run(&dir);
    write(&dir.join("schedule.json"), &report);
    assert_eq!(report["passed"], true, "{}", report["failures"]);
    assert_eq!(report["seed_count"], 66);
    let rows = report["manifest"]["scenarios"].as_array().unwrap();
    assert_eq!(rows.len(), 8);
    for item in report["items"].as_array().unwrap() {
        let row = rows.iter().find(|r| r["id"] == item["scenario"]).unwrap();
        for field in [
            "bounds",
            "trace_classes",
            "seeds",
            "crash_cuts",
            "mutations",
        ] {
            assert_eq!(item[field], row[field], "{field} for {}", row["id"]);
        }
        assert!(evidence(item), "{item}");
    }
    let mut altered = report["manifest"].clone();
    altered["scenarios"][4]["bounds"]["max_steps"] = json!(0);
    assert!(manifest::validate(&altered, false).is_err());
}

#[test]
fn evidence_categories_complete() {
    let dir = output_dir();
    let plant = env::var("E2E_PLANT").as_deref() == Ok("lost_obligation");
    let mut report = restart::run(&dir, plant);
    for key in ["anchor_before", "anchor_after"] {
        report[key] = report["additional"][key].clone();
    }
    write(&dir.join("restart.json"), &report);
    assert_eq!(report["passed"], true, "{}", report["failures"]);
    let entries = report["items"].as_array().unwrap();
    assert_eq!(entries.len(), 14);
    for item in entries {
        assert!(evidence(item), "{item}");
        assert_eq!(item["restart"]["cut"], item["scenario"]);
        assert_eq!(item["restart"]["obligations_resolved"], true);
        if item.get("native").is_some() {
            for field in ["pid", "signal"] {
                let mut unrelated = item.clone();
                unrelated["native"][field] = json!(0);
                assert!(!evidence(&unrelated), "unverified writer {field} credited");
            }
        }
        for field in ["queue", "worker", "store", "restart"] {
            let mut broken = item.clone();
            broken.as_object_mut().unwrap().remove(field).unwrap();
            assert!(!evidence(&broken), "missing {field} must fail");
        }
    }
}

#[test]
fn slice_cases_declared() {
    let mut data = manifest::load(false);
    assert_eq!(data["slice_cases"], json!(crate::sweep::SLICE_CASES));
    for id in manifest::SLICES {
        assert!(
            data["scenarios"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["id"] == id)
        );
    }
    data["slice_cases"].as_array_mut().unwrap().pop();
    assert!(manifest::validate(&data, false).is_err());
    eprintln!("six slice cases plus {:?}", manifest::SLICES);
}
