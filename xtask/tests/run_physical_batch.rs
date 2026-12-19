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
