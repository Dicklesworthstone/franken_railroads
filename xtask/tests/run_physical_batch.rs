//! Exercise bounded physical ensembles through the real CLI and serial replay.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn scratch(name: &str) -> PathBuf {
    let serial = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "physical-batch-{name}-{}-{serial}",
        std::process::id()
    ));
    fs::create_dir_all(&directory).unwrap();
    directory
}

fn batch(seeds: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
    command.current_dir(repo_root()).args([
        "run-physical-batch",
        "--card",
        "shortline-mini/v1",
        "--seeds",
        seeds,
    ]);
    command
}

fn serial(seed: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
    command.current_dir(repo_root()).args([
        "run-physical",
        "--card",
        "shortline-mini/v1",
        "--seed",
        seed,
    ]);
    command
}

fn invoke(command: &mut Command) -> Output {
    command
        .output()
        .unwrap_or_else(|error| panic!("launching {command:?}: {error}"))
}

fn report(command: &mut Command, expected_exit: i32) -> Value {
    let report_path = command
        .get_args()
        .collect::<Vec<_>>()
        .windows(2)
        .find_map(|pair| (pair[0] == "--report").then(|| PathBuf::from(pair[1])));
    let output = invoke(command);
    assert_eq!(
        output.status.code(),
        Some(expected_exit),
        "{command:?}\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let bytes = match report_path {
        Some(path) => {
            assert!(
                output.stdout.is_empty(),
                "--report must keep its JSON in the requested file"
            );
            fs::read(path).expect("the command wrote its requested JSON report")
        }
        None => output.stdout,
    };
    serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        panic!(
            "{command:?} returned invalid JSON: {error}\n{}",
            String::from_utf8_lossy(&bytes)
        )
    })
}

fn assert_physical_matches(physical: &Value, independent: &Value) {
    for field in [
        "schema",
        "card",
        "seed",
        "status",
        "input_digest",
        "topology_digest",
        "events",
        "pending",
        "frontier_tick_ms",
        "cars",
        "trace",
        "checkpoint_digest",
        "totals",
    ] {
        assert!(
            physical.get(field).is_some(),
            "batch physical result omits {field}: {physical}"
        );
        assert_eq!(
            physical[field], independent[field],
            "batch and standalone physical replay differ in {field}"
        );
    }
}

fn assert_complete(value: &Value, seeds: &[&str]) {
    assert_eq!(value["schema"], "frr.physical-batch/v1");
    assert_eq!(value["status"], "completed");
    assert_eq!(value["receipt"]["kind"], "complete");
    let _: frr_core::Digest = serde_json::from_value(value["aggregate"].clone())
        .expect("a completed ensemble publishes its canonical aggregate digest");
    let worlds = value["worlds"].as_array().expect("complete world rows");
    assert_eq!(
        worlds.len(),
        seeds.len(),
        "every enrolled world is retained"
    );
    assert_eq!(
        worlds
            .iter()
            .map(|world| world["seed"].as_str().expect("canonical seed string"))
            .collect::<Vec<_>>(),
        seeds,
        "world order must follow numeric seed order, not completion order"
    );
    for world in worlds {
        assert_eq!(world["physical"]["status"], "completed");
        assert_eq!(world["physical"]["pending"], 0);
        assert!(world["physical"]["events"].as_u64().unwrap() > 5);
        assert_eq!(
            world["checkpoint"]["digest"],
            world["physical"]["checkpoint_digest"]
        );
    }
}

#[test]
fn bounded_worlds_match_serial_replays_across_seed_order_and_worker_count() {
    let first = report(
        batch("42,0,7").args(["--workers", "1", "--slice-events", "7"]),
        0,
    );
    let reordered = report(
        batch("7,42,0").args(["--workers", "1", "--slice-events", "7"]),
        0,
    );
    let parallel = report(
        batch("7,0,42").args(["--workers", "2", "--slice-events", "7"]),
        0,
    );
    for value in [&first, &reordered, &parallel] {
        assert_complete(value, &["0", "7", "42"]);
    }
    assert_eq!(first["worlds"], reordered["worlds"]);
    assert_eq!(first["receipt"], reordered["receipt"]);
    assert_eq!(first["aggregate"], reordered["aggregate"]);
    assert_eq!(first["worlds"], parallel["worlds"]);
    assert_eq!(
        first["aggregate"], parallel["aggregate"],
        "worker allocation cannot change the canonical physical aggregate"
    );
    // Runtime admission receipts bind worker limits; the independent physical
    // outputs, rather than admission identity, must agree across allocations.
    for world in first["worlds"].as_array().unwrap() {
        let seed = world["seed"].as_str().unwrap();
        let independent = report(&mut serial(seed), 0);
        assert_physical_matches(&world["physical"], &independent);
    }
    eprintln!(
        "three real worlds match independent serial replays under reordered seeds and one/two workers"
    );
}

#[test]
fn scoped_team_matches_drained_manifest_and_preserves_caps() {
    let mut reports = vec![];
    for compute in ["drained", "scoped-cpu"] {
        let out = invoke(batch("42,0,7").args([
            "--workers",
            "2",
            "--slice-events",
            "7",
            "--compute",
            compute,
        ]));
        assert!(
            out.status.success(),
            "{compute}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let value: Value = serde_json::from_slice(&out.stdout).unwrap();
        let metrics: Value = serde_json::from_slice(&out.stderr).unwrap();
        eprintln!("three worlds, two workers, {metrics}");
        assert_complete(&value, &["0", "7", "42"]);
        assert_eq!(metrics["compute"], compute);
        assert_eq!(metrics["finished"], 3);
        assert_eq!(metrics["teams"], if compute == "drained" { 0 } else { 2 });
        assert!(metrics["peak_active"].as_u64().unwrap() <= 2);
        assert!(metrics["elapsed_ns"].as_u64().unwrap() > 0);
        reports.push(value);
    }
    for field in [
        "worlds",
        "receipt",
        "aggregate",
        "runner_calls",
        "byte_accounts",
    ] {
        assert_eq!(reports[0][field], reports[1][field], "{field}");
    }
    let capped = report(
        batch("42").args([
            "--compute",
            "scoped-cpu",
            "--max-events",
            "5",
            "--slice-events",
            "2",
        ]),
        4,
    );
    assert_eq!(capped["checkpoints"][0]["slice_limits"], json!([2, 2, 1]));
    assert_eq!(capped["successful_manifest"], false);
    assert!(capped["aggregate"].is_null());
    let invalid = invoke(batch("42").args(["--compute", "inline"]));
    assert_eq!(invalid.status.code(), Some(2));
    assert!(invalid.stdout.is_empty());
}

#[test]
fn event_cap_survives_yields_and_exports_a_resumable_safe_checkpoint() {
    let directory = scratch("event-cap");
    let snapshots = directory.join("safe");
    let output_path = directory.join("capped.json");
    let capped = report(
        batch("42")
            .args([
                "--workers",
                "1",
                "--queued-worlds",
                "0",
                "--max-events",
                "5",
                "--slice-events",
                "2",
                "--checkpoint-dir",
            ])
            .arg(&snapshots)
            .arg("--report")
            .arg(&output_path),
        4,
    );
    assert_eq!(capped["schema"], "frr.physical-batch/v1");
    assert_eq!(capped["status"], "cancelled");
    assert_eq!(capped["receipt"]["kind"], "cancelled");
    assert!(capped["aggregate"].is_null());
    assert!(capped["worlds"].as_array().unwrap().is_empty());
    assert_eq!(capped["runner_calls"], 3);
    let checkpoints = capped["checkpoints"].as_array().unwrap();
    assert_eq!(
        checkpoints.len(),
        1,
        "the actual stopped world stays resumable"
    );
    let safe = &checkpoints[0];
    assert_eq!(safe["seed"], "42");
    assert_eq!(safe["slice_limits"], json!([2, 2, 1]));
    assert_eq!(safe["slice_count"], 3);
    assert_eq!(safe["slice_limits_truncated"], false);
    assert_eq!(safe["physical"]["status"], "paused");
    assert_eq!(safe["physical"]["events"], 5);
    assert!(safe["physical"]["pending"].as_u64().unwrap() > 0);
    let path = PathBuf::from(safe["checkpoint"]["path"].as_str().unwrap());
    assert_eq!(path, snapshots.join("seed-42.checkpoint"));
    let bytes = fs::read(&path).expect("a safe checkpoint survives process exit");
    assert_eq!(
        safe["checkpoint"]["bytes"].as_u64(),
        Some(bytes.len() as u64)
    );
    assert_eq!(
        safe["checkpoint"]["digest"],
        serde_json::to_value(frr_core::Digest::hash(&bytes)).unwrap()
    );

    let independent_snapshot = directory.join("serial-prefix.checkpoint");
    let prefix = report(
        serial("42")
            .args(["--max-events", "5", "--checkpoint"])
            .arg(&independent_snapshot),
        0,
    );
    assert_physical_matches(&safe["physical"], &prefix);
    assert_eq!(bytes, fs::read(independent_snapshot).unwrap());
    let resumed = report(serial("42").arg("--resume").arg(&path), 0);
    let uninterrupted = report(&mut serial("42"), 0);
    assert_eq!(
        resumed, uninterrupted,
        "a separately budgeted continuation must preserve every physical event and usage row"
    );
    assert_eq!(
        fs::read(path).unwrap(),
        bytes,
        "resume preserves its input cut"
    );
    eprintln!(
        "the world spent exactly 2+2+1 events, published no aggregate, and its actual snapshot resumed to the serial result"
    );
}

#[test]
fn authored_freight_ensemble_uses_the_same_force_checked_physical_path() {
    let freight = repo_root().join("fixtures/shortline/retimed-freight.json");
    let ensemble = report(
        batch("42")
            .args(["--workers", "1", "--slice-events", "3", "--freight"])
            .arg(&freight),
        0,
    );
    assert_complete(&ensemble, &["42"]);
    let independent = report(serial("42").arg("--freight").arg(&freight), 0);
    assert!(
        independent["model"]
            .as_str()
            .unwrap()
            .contains("ruling-grade")
    );
    assert_physical_matches(&ensemble["worlds"][0]["physical"], &independent);
    let fixed_speed = report(&mut serial("42"), 0);
    assert_ne!(
        ensemble["worlds"][0]["physical"]["totals"], fixed_speed["totals"],
        "the freight input must affect actual conserved movement, not only its label"
    );
    eprintln!("authored consists and ruling-grade admission match the independent freight replay");
}

#[test]
fn invalid_seed_sets_and_resource_bounds_are_refused_before_execution() {
    let too_many = (0..1025)
        .map(|seed| seed.to_string())
        .collect::<Vec<_>>()
        .join(",");
    for seeds in [
        "",
        "42,42",
        "42,",
        "-1",
        "42,no",
        "18446744073709551616",
        &too_many,
    ] {
        let mut command = batch(seeds);
        let output = invoke(&mut command);
        assert_eq!(
            output.status.code(),
            Some(2),
            "invalid seed set accepted: {seeds}\nstderr={}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            output.stdout.is_empty(),
            "usage refusal cannot publish an ensemble"
        );
        assert!(!output.stderr.is_empty());
    }
    for (flag, value) in [
        ("--workers", "0"),
        ("--workers", "65"),
        ("--max-events", "0"),
        ("--slice-events", "0"),
        ("--slice-events", "4097"),
        ("--wall-limit-ms", "0"),
        ("--working-bytes", "0"),
        ("--retained-bytes", "0"),
        ("--checkpoint-bytes", "0"),
        ("--queued-worlds", "18446744073709551616"),
    ] {
        let output = invoke(batch("42").args([flag, value]));
        assert_eq!(
            output.status.code(),
            Some(2),
            "invalid {flag}={value} accepted\nstderr={}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
    for args in [
        vec!["--workers", "1", "--queued-worlds", "0"],
        vec!["--working-bytes", "1"],
        vec!["--retained-bytes", "1"],
    ] {
        let refused = report(batch("0,7").args(args), 4);
        assert_eq!(refused["status"], "refused");
        assert!(refused["aggregate"].is_null());
        assert!(refused["worlds"].as_array().unwrap().is_empty());
        assert!(refused["checkpoints"].as_array().unwrap().is_empty());
        assert_eq!(
            refused["runner_calls"], 0,
            "denial cannot run a world inline"
        );
    }
    eprintln!("invalid seed identities and hard bounds refuse before physical execution");
}

const INPUTS: [(&str, &str); 4] = [
    ("freight", "fixtures/shortline/retimed-freight.json"),
    ("equipment", "fixtures/shortline/replay-equipment.json"),
    ("crew", "fixtures/shortline/replay-crews.json"),
    ("power", "fixtures/shortline/power-pool.json"),
];

fn guarded(command: &mut Command, operation: &str, files: &[(&str, &str)]) {
    command.args(["--operation", operation]);
    for (role, path) in files {
        command.arg(format!("--{role}")).arg(path);
    }
}

fn fixture(index: usize) -> Value {
    serde_json::from_slice(&fs::read(repo_root().join(INPUTS[index].1)).unwrap()).unwrap()
}

fn compare_assignments(world: &Value, standalone: &Value) {
    let actual = &world["assignments"];
    assert_eq!(actual["admission"], standalone["admission"]);
    assert_eq!(
        actual["equipment_scenario"],
        standalone["equipment"]["scenario_digest"]
    );
    assert_eq!(actual["power_plan"], standalone["power"]["plan_digest"]);
    assert!(actual["power_plan"].is_string() && actual["equipment_scenario"].is_string());
    assert_eq!(actual["crew"].as_array().unwrap().len(), 2);
    for i in 0..2 {
        for field in ["train", "engineer", "conductor"] {
            assert_eq!(
                actual["crew"][i][field], standalone["crew"]["coverage"][i][field],
                "{field} on train {i}"
            );
        }
    }
    assert_eq!(actual["crew"][0]["engineer"], "101");
    assert_eq!(actual["crew"][1]["conductor"], "202");
    assert_eq!(
        standalone["equipment"]["trains"][0]["locomotive_ids"],
        json!(["101"])
    );
    assert_eq!(
        standalone["equipment"]["trains"][1]["locomotive_ids"],
        json!(["201"])
    );
}

#[test]
fn guarded_physical_worlds_match_serial_under_both_executors() {
    let run = |seeds, workers, quantum, backend| {
        let mut command = batch(seeds);
        guarded(&mut command, "haulage", &INPUTS);
        report(
            command.args([
                "--workers",
                workers,
                "--slice-events",
                quantum,
                "--compute",
                backend,
            ]),
            0,
        )
    };
    let first = run("42,7", "1", "3", "drained");
    let second = run("7,42", "2", "7", "scoped-cpu");
    for value in [&first, &second] {
        assert_complete(value, &["7", "42"]);
        assert_eq!(value["successful_manifest"], true);
        assert_eq!(value["scenario"]["operation"], "haulage");
        let mut size = 0;
        for (role, name) in INPUTS {
            let bytes = fs::read(repo_root().join(name)).unwrap();
            size += bytes.len() as u64;
            assert_eq!(
                value["scenario"][role],
                json!(frr_core::Digest::hash(&bytes))
            );
        }
        assert_eq!(value["scenario"]["bytes"], size);
        assert_eq!(
            value["byte_accounts"]["world_working_projection"],
            40 * 1024 * 1024 + 32 * size
        );
        assert_eq!(value["byte_accounts"]["runtime_working"], 0);
    }
    assert_eq!(first["aggregate"], second["aggregate"]);
    for (i, seed) in ["7", "42"].into_iter().enumerate() {
        let mut command = serial(seed);
        guarded(&mut command, "haulage", &INPUTS);
        let independent = report(&mut command, 0);
        assert_eq!(independent["admission"]["legs"][0]["operating_carrier"], 1);
        assert_eq!(independent["admission"]["legs"][0]["commercial_carrier"], 2);
        for value in [&first, &second] {
            let world = &value["worlds"][i];
            assert_physical_matches(&world["physical"], &independent);
            compare_assignments(world, &independent);
            assert_eq!(world["input_root"], first["worlds"][i]["input_root"]);
            assert!(world["slice_count"].as_u64().unwrap() > 1);
        }
        eprintln!(
            "guarded haulage seed {seed}, {} events, trace {}, serial, drained and scoped-cpu agree",
            independent["events"], independent["trace"]
        );
    }
    assert_ne!(
        first["worlds"][0]["input_root"],
        first["worlds"][1]["input_root"]
    );
    // With no freight file a declared tenant can operate the fixed meet.
    let tenant = report(batch("42").args(["--operation", "trackage"]), 0);
    let direct = report(serial("42").args(["--operation", "trackage"]), 0);
    assert_physical_matches(&tenant["worlds"][0]["physical"], &direct);
    assert_eq!(
        tenant["worlds"][0]["assignments"]["admission"]["legs"][0]["operating_carrier"],
        2
    );
}

#[test]
fn guarded_checkpoint_resumes_only_under_its_admitted_inputs() {
    let directory = scratch("guarded-restart");
    let mut paused = batch("42");
    guarded(&mut paused, "haulage", &INPUTS);
    let limited = report(
        paused
            .args([
                "--max-events",
                "5",
                "--slice-events",
                "2",
                "--checkpoint-dir",
            ])
            .arg(&directory),
        4,
    );
    assert_eq!(limited["status"], "cancelled");
    assert_eq!(limited["successful_manifest"], false);
    assert_eq!(limited["worlds"], json!([]));
    assert!(limited["aggregate"].is_null());
    let row = &limited["checkpoints"][0];
    assert_eq!(row["slice_limits"], json!([2, 2, 1]));
    let safe = directory.join("seed-42.checkpoint");
    let snapshot = fs::read(&safe).unwrap();
    let serial_snapshot = directory.join("serial.snapshot");
    let rerun = |operation: &str, files: &[(&str, &str)]| {
        let mut cmd = serial("42");
        guarded(&mut cmd, operation, files);
        cmd
    };
    let direct = report(&mut rerun("haulage", &INPUTS), 0);
    let prefix = report(
        rerun("haulage", &INPUTS)
            .args(["--max-events", "5", "--checkpoint"])
            .arg(&serial_snapshot),
        0,
    );
    assert_eq!(snapshot, fs::read(serial_snapshot).unwrap());
    assert_physical_matches(&row["physical"], &prefix);
    compare_assignments(row, &prefix);
    assert_eq!(
        report(rerun("haulage", &INPUTS).arg("--resume").arg(&safe), 0),
        direct
    );

    let changed = directory.join("new-crew.json");
    let mut crew = fixture(2);
    crew["version"] = json!(2);
    fs::write(&changed, serde_json::to_vec(&crew).unwrap()).unwrap();
    let mut other = INPUTS;
    other[2].1 = changed.to_str().unwrap();
    let no_crew = [INPUTS[0], INPUTS[1], INPUTS[3]];
    for (operation, files) in [
        ("owner", &INPUTS[..]),
        ("haulage", &other[..]),
        ("haulage", &no_crew[..]),
    ] {
        // Each altered combination must work on its own. Only the foreign cut fails.
        let alternative = report(&mut rerun(operation, files), 0);
        assert_ne!(alternative["input_digest"], direct["input_digest"]);
        let refused = invoke(rerun(operation, files).arg("--resume").arg(&safe));
        assert_eq!(refused.status.code(), Some(1));
        assert!(refused.stdout.is_empty() && !refused.stderr.is_empty());
        let mut changed_batch = batch("42");
        guarded(&mut changed_batch, operation, files);
        let changed_run = report(&mut changed_batch, 0);
        assert_ne!(row["input_root"], changed_run["worlds"][0]["input_root"]);
        assert_physical_matches(&changed_run["worlds"][0]["physical"], &alternative);
    }
    assert_eq!(fs::read(safe).unwrap(), snapshot);
    eprintln!(
        "guarded 2+2+1 event export byte-matched serial and resumed exactly, wrong operation, revised and missing crew refused"
    );
}

#[test]
fn guard_rejections_preserve_only_the_last_safe_slice() {
    let directory = scratch("failed-guard");
    let mut equipment = fixture(1);
    equipment["entry_lading_revisions"] = json!({"18":2});
    let mut crew = fixture(2);
    let mut actual = crew["roster"].clone();
    actual["employees"][0]["mark_off"] = json!([{"start":-86_400_000,"end":86_400_000}]);
    crew["actual_roster"] = actual;
    let mut held = fixture(3);
    for unit in held["units"].as_array_mut().unwrap() {
        unit["serviceable"] = json!(false);
    }
    for (index, card, expected) in [
        (1, equipment, "StaleBasis"),
        (2, crew, "crew"),
        (3, held, "power pool has no complete eligible complement"),
    ] {
        let role = INPUTS[index].0;
        let replacement = directory.join(format!("{role}.json"));
        fs::write(&replacement, serde_json::to_vec(&card).unwrap()).unwrap();
        let mut files = INPUTS;
        files[index].1 = replacement.to_str().unwrap();
        let mut command = batch("42");
        guarded(&mut command, "haulage", &files);
        let failed = report(
            command.args(["--slice-events", "1", "--max-events", "2000"]),
            3,
        );
        assert_eq!(failed["status"], "failed", "{role} failure {failed}");
        assert_eq!(failed["successful_manifest"], false);
        assert_eq!(failed["worlds"], json!([]));
        assert_eq!(failed["aggregate"], Value::Null);
        assert_eq!(failed["errors"][0]["seed"], "42");
        let error = failed["errors"][0]["error"].as_str().unwrap();
        assert!(
            error.to_lowercase().contains(&expected.to_lowercase()),
            "{role} expected {expected}, got {error}"
        );
        if index == 3 {
            assert_eq!(failed["runner_calls"], 1);
            assert_eq!(failed["checkpoints"], json!([]));
        } else {
            // The pickup precedes the first attempted track entry. A failed
            // entry may neither advance the prior cut nor publish a result.
            let previous = &failed["checkpoints"][0];
            assert_eq!(previous["physical"]["events"], 1);
            assert_eq!(previous["physical"]["frontier_tick_ms"], -1);
            assert_eq!(previous["input_root"], failed["errors"][0]["input_root"]);
            assert_eq!(previous["error"], error);
            let mut serial_cut = serial("42");
            guarded(&mut serial_cut, "haulage", &files);
            let prefix = report(serial_cut.args(["--max-events", "1"]), 0);
            assert_physical_matches(&previous["physical"], &prefix);
        }
        eprintln!(
            "{role} refusal, no successful aggregate, {} callback(s), {error}",
            failed["runner_calls"]
        );
    }
    // The operator selected by trackage is carrier 2. Owner locomotives
    // cannot silently serve its trains even with a feasible force budget.
    let mut foreign = batch("42");
    guarded(&mut foreign, "trackage", &[INPUTS[0], INPUTS[3]]);
    let failure = report(&mut foreign, 3);
    assert!(
        failure["errors"][0]["error"]
            .as_str()
            .unwrap()
            .contains("power pool")
    );
    assert_eq!(failure["successful_manifest"], false);
    assert!(failure["aggregate"].is_null());
}

#[test]
fn bound_files_precede_work_and_cannot_be_output_targets() {
    let directory = scratch("guard-capture");
    let usage = |command: &mut Command| {
        let output = invoke(command);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{command:?}, {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stdout.is_empty() && !output.stderr.is_empty());
    };
    usage(batch("42").args(["--operation", "tenant"]));
    usage(batch("42").args(["--operation", "owner", "--operation", "haulage"]));
    usage(batch("42").args(["--power", INPUTS[3].1]));
    usage(batch("42").args(["--equipment", INPUTS[1].1, "--crew", INPUTS[1].1]));
    for (index, (role, path)) in INPUTS.into_iter().enumerate() {
        let copy = directory.join(format!("input-{role}.json"));
        let bytes = fs::read(repo_root().join(path)).unwrap();
        fs::write(&copy, &bytes).unwrap();
        let mut files = INPUTS;
        files[index].1 = copy.to_str().unwrap();
        let mut command = batch("42");
        guarded(&mut command, "owner", &files);
        usage(command.arg("--report").arg(&copy));
        assert_eq!(fs::read(&copy).unwrap(), bytes);
        let mut duplicate = batch("42");
        guarded(&mut duplicate, "owner", &files);
        usage(duplicate.arg(format!("--{role}")).arg(&copy));
        let raw = directory.join(role);
        fs::create_dir(&raw).unwrap();
        let checkpoint = raw.join("seed-42.checkpoint");
        fs::write(&checkpoint, &bytes).unwrap();
        files[index].1 = checkpoint.to_str().unwrap();
        let mut collision = batch("42");
        guarded(&mut collision, "owner", &files);
        usage(collision.arg("--checkpoint-dir").arg(&raw));
        assert_eq!(fs::read(checkpoint).unwrap(), bytes);
    }
    let oversize = directory.join("large.json");
    fs::write(&oversize, vec![b' '; 1024 * 1024 + 1]).unwrap();
    let invalid = invoke(batch("42").arg("--crew").arg(&oversize));
    assert_eq!(invalid.status.code(), Some(3));
    assert!(invalid.stdout.is_empty());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("crew input exceeds 1048576"));
    // One byte below the projection must reject before the first callback.
    let bytes: u64 = INPUTS
        .iter()
        .map(|(_, p)| fs::metadata(repo_root().join(p)).unwrap().len())
        .sum();
    let working = 40 * 1024 * 1024 + 32 * bytes;
    let mut command = batch("42");
    guarded(&mut command, "owner", &INPUTS);
    let denied = report(
        command.args(["--working-bytes", &(working - 1).to_string()]),
        4,
    );
    assert_eq!(denied["status"], "refused");
    assert_eq!(denied["runner_calls"], 0);
    assert!(denied["aggregate"].is_null());
    assert_eq!(denied["successful_manifest"], false);
    let mut malformed = batch("42");
    guarded(
        &mut malformed,
        "owner",
        &[INPUTS[0], ("power", INPUTS[2].1)],
    );
    let rejected = report(&mut malformed, 3);
    assert_eq!(rejected["successful_manifest"], false);
    assert!(
        rejected["errors"][0]["error"]
            .as_str()
            .unwrap()
            .contains("power scenario")
    );
    eprintln!(
        "four output aliases, duplicate roles, flag and size limits, malformed power and {working} byte admission threshold checked"
    );
}
