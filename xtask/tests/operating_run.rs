//! Exercise declared operating identities through the actual replay command.

use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

const FREIGHT: &str = include_str!("../../fixtures/shortline/retimed-freight.json");
static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

fn scratch() -> PathBuf {
    let serial = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("operating-run-{}-{serial}", std::process::id(),));
    fs::create_dir_all(&directory).unwrap();
    directory
}

fn command(operation: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
    command.args([
        "run-physical",
        "--card",
        "shortline-mini/v1",
        "--seed",
        "42",
        "--operation",
        operation,
    ]);
    command
}

fn invoke(command: &mut Command) -> Output {
    command
        .output()
        .unwrap_or_else(|error| panic!("launching {command:?}: {error}"))
}

fn success(command: &mut Command) -> Value {
    let report_path = command
        .get_args()
        .collect::<Vec<_>>()
        .windows(2)
        .find_map(|pair| (pair[0] == "--report").then(|| PathBuf::from(pair[1])));
    let output = invoke(command);
    assert!(
        output.status.success(),
        "{command:?} failed: {:?}\nstdout={}\nstderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let bytes = match report_path {
        Some(path) => fs::read(path).expect("command wrote its requested report"),
        None => output.stdout,
    };
    let report: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        panic!(
            "report must be JSON: {error}\n{}",
            String::from_utf8_lossy(&bytes)
        )
    });
    assert_eq!(report["schema"], "frr.physical-replay/v1");
    report
}

fn check_identity(report: &Value, operation: &str, operator: u64, commercial: u64) {
    assert_eq!(report["admission"]["basis"], "declared_synthetic_rights");
    assert_eq!(report["admission"]["operation"], operation);
    let trains: BTreeSet<_> = report["trains"]
        .as_array()
        .unwrap()
        .iter()
        .map(|train| train["train"].as_str().unwrap())
        .collect();
    assert_eq!(trains.len(), 2);
    let legs = report["admission"]["legs"].as_array().unwrap();
    assert_eq!(legs.len(), trains.len());
    assert_eq!(
        legs.iter()
            .map(|leg| leg["train"].as_str().unwrap())
            .collect::<BTreeSet<_>>(),
        trains
    );
    for leg in legs {
        assert_eq!(leg["operating_carrier"].as_u64(), Some(operator));
        assert_eq!(leg["commercial_carrier"].as_u64(), Some(commercial));
        assert!(leg["examined_candidates"].as_u64().unwrap() > 0);
        for field in ["permission_digest", "leg_digest", "evidence_digest"] {
            let digest = leg[field].as_str().unwrap();
            assert_eq!(
                digest.len(),
                64,
                "{field} must bind the admitted declaration"
            );
            assert!(digest.bytes().all(|byte| byte.is_ascii_hexdigit()));
        }
    }
    for usage in report["usage"].as_array().unwrap() {
        assert_eq!(
            usage["railroad"].as_u64(),
            Some(operator),
            "movement usage belongs to the actual operator, including under haulage"
        );
        assert!(trains.contains(usage["train"].as_str().unwrap()));
    }
}

fn physical_usage(report: &Value) -> Vec<Value> {
    report["usage"]
        .as_array()
        .unwrap()
        .iter()
        .cloned()
        .map(|mut row| {
            assert!(row.as_object_mut().unwrap().remove("railroad").is_some());
            row
        })
        .collect()
}

#[test]
fn operating_modes_preserve_physics_and_bind_resume() {
    let directory = scratch();
    let owner = success(&mut command("owner"));
    let trackage = success(&mut command("trackage"));
    let haulage = success(&mut command("haulage"));
    for (report, mode, operator, commercial) in [
        (&owner, "owner", 1, 1),
        (&trackage, "trackage", 2, 2),
        (&haulage, "haulage", 1, 2),
    ] {
        assert_eq!(report["status"], "completed");
        assert_eq!(report["pending"], 0);
        check_identity(report, mode, operator, commercial);
        for field in [
            "model",
            "card",
            "seed",
            "topology_digest",
            "events",
            "pending",
            "frontier_tick_ms",
            "cars",
            "siding",
            "siding_train",
            "trains",
            "totals",
            "trace",
        ] {
            assert_eq!(
                report[field], owner[field],
                "{mode} changed physical field {field}"
            );
        }
        assert_eq!(
            physical_usage(report),
            physical_usage(&owner),
            "{mode} changed passage timing, distance, train identity or gross mass"
        );
    }
    assert!(!owner["usage"].as_array().unwrap().is_empty());
    assert_eq!(
        owner["totals"]["gross_mass_distance_kg_mm"],
        "39980256000000"
    );
    assert_eq!(owner["totals"]["train_distance_mm"], "53309008");
    assert_eq!(owner["totals"]["car_distance_mm"], "746286112");
    for field in ["input_digest", "checkpoint_digest"] {
        let bindings: BTreeSet<_> = [&owner, &trackage, &haulage]
            .into_iter()
            .map(|report| report[field].as_str().unwrap())
            .collect();
        assert_eq!(
            bindings.len(),
            3,
            "{field} must distinguish all three issued operating plans"
        );
    }

    let checkpoint = directory.join("trackage-prefix.snapshot");
    let paused = success(
        command("trackage")
            .args(["--max-events", "7", "--checkpoint"])
            .arg(&checkpoint),
    );
    assert_eq!(paused["status"], "paused");
    assert_eq!(paused["events"], 7);
    assert!(paused["pending"].as_u64().unwrap() > 0);
    check_identity(&paused, "trackage", 2, 2);
    let prefix = paused["usage"].as_array().unwrap();
    let complete = trackage["usage"].as_array().unwrap();
    assert!(!prefix.is_empty() && prefix.len() < complete.len());
    assert!(complete.starts_with(prefix));
    let snapshot_bytes = fs::read(&checkpoint).unwrap();
    let completed_report = directory.join("completed-trackage.json");
    let resumed = success(
        command("trackage")
            .arg("--resume")
            .arg(&checkpoint)
            .arg("--report")
            .arg(&completed_report),
    );
    assert_eq!(
        resumed, trackage,
        "resume must preserve the plan, cumulative usage, timing, trace and checkpoint digest"
    );
    assert_eq!(fs::read(&checkpoint).unwrap(), snapshot_bytes);

    let report_bytes = fs::read(&completed_report).unwrap();
    let protected_checkpoint = directory.join("preserved-output.snapshot");
    fs::write(&protected_checkpoint, b"previous checkpoint output").unwrap();
    let protected_bytes = fs::read(&protected_checkpoint).unwrap();
    let refused = invoke(
        command("owner")
            .arg("--resume")
            .arg(&checkpoint)
            .arg("--report")
            .arg(&completed_report)
            .arg("--checkpoint")
            .arg(&protected_checkpoint),
    );
    assert!(
        !refused.status.success(),
        "a different operating mode cannot reinterpret a saved run"
    );
    assert!(
        !refused.stderr.is_empty(),
        "the incompatible checkpoint needs an explanatory refusal"
    );
    assert_eq!(
        fs::read(&completed_report).unwrap(),
        report_bytes,
        "failed admission must not replace the caller's existing report"
    );
    assert_eq!(
        fs::read(&protected_checkpoint).unwrap(),
        protected_bytes,
        "failed admission must not replace the caller's existing checkpoint output"
    );
    assert_eq!(fs::read(&checkpoint).unwrap(), snapshot_bytes);

    // This input changes the actual departure consist before the first entry.
    // Its retimed movement and its rights plan must share one replay binding.
    let freight_path = directory.join("haulage-freight.json");
    fs::write(&freight_path, FREIGHT).unwrap();
    let freight = success(command("haulage").arg("--freight").arg(&freight_path));
    assert_eq!(freight["status"], "completed");
    check_identity(&freight, "haulage", 1, 2);
    assert_eq!(freight["trains"][0]["cars"], 10);
    assert_eq!(freight["trains"][0]["gross_kg"], "1380000");
    assert_eq!(freight["trains"][0]["length_mm"], "232000");
    assert_eq!(freight["trains"][0]["speed_mm_per_s"], "11080");
    assert_eq!(
        freight["totals"]["gross_mass_distance_kg_mm"],
        "48773092320000"
    );
    assert_eq!(freight["totals"]["car_distance_mm"], "506430576");
    for usage in freight["usage"].as_array().unwrap() {
        let train = freight["trains"]
            .as_array()
            .unwrap()
            .iter()
            .find(|train| train["train"] == usage["train"])
            .unwrap();
        assert_eq!(usage["gross_kg"], train["gross_kg"]);
    }
    let freight_cut = directory.join("after-haulage-pickup.snapshot");
    let after_pickup = success(
        command("haulage")
            .arg("--freight")
            .arg(&freight_path)
            .args(["--max-events", "1", "--checkpoint"])
            .arg(&freight_cut),
    );
    assert_eq!(after_pickup["frontier_tick_ms"], -1);
    assert_eq!(after_pickup["events"], 1);
    assert!(after_pickup["usage"].as_array().unwrap().is_empty());
    check_identity(&after_pickup, "haulage", 1, 2);
    assert_eq!(
        success(
            command("haulage")
                .arg("--freight")
                .arg(&freight_path)
                .arg("--resume")
                .arg(&freight_cut)
        ),
        freight,
        "departures, switching and rights must restore as one admitted scenario"
    );
    eprintln!(
        "three operating modes preserve the meet; rights bind resume; haulage freight restores after its real pickup"
    );
}
