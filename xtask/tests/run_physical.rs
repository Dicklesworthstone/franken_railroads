//! Command-level coverage of the physical replay boundary and durable resume.

use serde_json::Value;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

fn scratch(name: &str) -> PathBuf {
    let serial = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "run-physical-{name}-{}-{serial}",
        std::process::id()
    ));
    fs::create_dir_all(&path).unwrap();
    path
}

fn command(seed: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
    command.args([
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
        None => output.stdout.clone(),
    };
    let report: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        panic!(
            "report must be JSON: {error}\n{}",
            String::from_utf8_lossy(&output.stdout)
        )
    });
    assert_eq!(report["schema"], "frr.physical-replay/v1");
    report
}

fn refusal(command: &mut Command) {
    let output = invoke(command);
    assert!(
        !output.status.success(),
        "{command:?} unexpectedly succeeded\nstdout={}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        !output.stderr.is_empty(),
        "a refusal must explain the failed input or output"
    );
}

fn decimal(value: &Value) -> u128 {
    value
        .as_str()
        .expect("integer quantities use decimal strings")
        .parse()
        .expect("quantity must be an unsigned decimal integer")
}

fn digest(value: &Value) {
    let text = value.as_str().expect("digest is a string");
    assert_eq!(text.len(), 64);
    assert!(
        text.bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    );
}

#[test]
fn full_report_is_deterministic_and_usage_accounts_for_every_passage() {
    let full = success(&mut command("42"));
    assert_eq!(
        full,
        success(&mut command("42")),
        "the complete report must replay identically"
    );
    assert_eq!(full["card"], "gen:shortline-mini/v1");
    assert_eq!(full["seed"], "42");
    assert_eq!(full["status"], "completed");
    assert_eq!(full["pending"].as_u64(), Some(0));
    assert_eq!(full["cars"].as_u64(), Some(28));
    assert!(full["events"].as_u64().unwrap() > 7);
    for field in ["topology_digest", "trace", "checkpoint_digest"] {
        digest(&full[field]);
    }
    assert_eq!(
        full["totals"]["gross_mass_distance_kg_mm"],
        "39980256000000"
    );
    assert_eq!(full["totals"]["train_distance_mm"], "53309008");
    assert_eq!(full["totals"]["car_distance_mm"], "746286112");

    let usage = full["usage"].as_array().unwrap();
    assert!(
        !usage.is_empty(),
        "completed movement must emit its committed usage"
    );
    let mut train_ids = BTreeSet::new();
    let mut distance = 0_u128;
    let mut gross_distance = 0_u128;
    let mut previous_tick = None;
    for row in usage {
        let train = row["train"].as_str().expect("stable train identity");
        assert!(!train.is_empty());
        train_ids.insert(train);
        for field in ["unit", "railroad"] {
            assert!(row[field].as_u64().unwrap() <= u64::from(u32::MAX));
        }
        let tick = row["tick_ms"].as_i64().unwrap();
        assert!(
            previous_tick.is_none_or(|previous| previous <= tick),
            "usage must follow commit order"
        );
        previous_tick = Some(tick);
        let leg = decimal(&row["distance_mm"]);
        let mass = decimal(&row["gross_kg"]);
        assert!(leg > 0 && mass > 0);
        distance += leg;
        gross_distance += leg * mass;
    }
    assert_eq!(train_ids.len(), 2);
    assert_eq!(distance, decimal(&full["totals"]["train_distance_mm"]));
    assert_eq!(
        gross_distance,
        decimal(&full["totals"]["gross_mass_distance_kg_mm"])
    );
}

#[test]
fn terminal_arrival_report_names_only_cars_whose_tails_committed() {
    let empty = success(command("42").args(["--max-events", "1"]));
    assert!(
        empty["car_arrivals"].as_array().unwrap().is_empty(),
        "an admitted schedule and a head entry are not arrival evidence"
    );
    let full = success(&mut command("42"));
    let arrivals = full["car_arrivals"].as_array().unwrap();
    assert_eq!(arrivals.len(), 28, "both actual consists must arrive once");
    let mut cars = BTreeSet::new();
    for arrival in arrivals {
        let car = arrival["car"].as_str().unwrap().parse::<u64>().unwrap();
        assert!(
            cars.insert(car),
            "duplicate committed arrival for car {car}"
        );
        let train = arrival["train"].as_str().unwrap();
        let last_head = full["usage"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|u| u["train"] == train)
            .map(|u| u["tick_ms"].as_i64().unwrap())
            .max()
            .unwrap();
        assert!(
            arrival["tick_ms"].as_i64().unwrap() > last_head,
            "arrival must follow this train's final head exit"
        );
        let anchor = arrival["terminal_anchor"].as_str().unwrap();
        assert_eq!(anchor.len(), 32);
        assert!(anchor.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(
            !arrival["committed_by"].is_null(),
            "arrival must retain its source event"
        );
    }
    assert_eq!(cars, (1..=28).collect());
}

#[test]
fn checkpoint_resume_preserves_trace_totals_and_full_usage_history() {
    let directory = scratch("resume");
    let checkpoint = directory.join("paused.snapshot");
    let pause_report = directory.join("paused.json");
    let final_report = directory.join("completed.json");
    let full = success(&mut command("42"));
    let paused = success(
        command("42")
            .args(["--max-events", "7", "--checkpoint"])
            .arg(&checkpoint)
            .arg("--report")
            .arg(&pause_report),
    );
    assert_eq!(paused["status"], "paused");
    assert_eq!(paused["events"].as_u64(), Some(7));
    assert!(paused["pending"].as_u64().unwrap() > 0);
    assert_eq!(paused["topology_digest"], full["topology_digest"]);
    assert_eq!(paused["cars"], full["cars"]);
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&pause_report).unwrap()).unwrap(),
        paused
    );
    let checkpoint_bytes = fs::read(&checkpoint).unwrap();
    assert!(!checkpoint_bytes.is_empty());

    let prefix = paused["usage"].as_array().unwrap();
    let complete = full["usage"].as_array().unwrap();
    assert!(
        !prefix.is_empty(),
        "this pause must retain already committed usage"
    );
    assert!(prefix.len() < complete.len());
    assert!(
        complete.starts_with(prefix),
        "pause output must be an exact committed prefix"
    );
    assert!(
        full["car_arrivals"]
            .as_array()
            .unwrap()
            .starts_with(paused["car_arrivals"].as_array().unwrap()),
        "paused arrival facts must be a committed prefix of the full history"
    );

    let resumed = success(
        command("42")
            .arg("--resume")
            .arg(&checkpoint)
            .arg("--report")
            .arg(&final_report),
    );
    assert_eq!(
        resumed, full,
        "resume must preserve cumulative events, trace, digests and every usage row"
    );
    assert_eq!(
        fs::read(&checkpoint).unwrap(),
        checkpoint_bytes,
        "resume must preserve its input cut"
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&final_report).unwrap()).unwrap(),
        full
    );
    assert_eq!(
        success(command("42").arg("--resume").arg(&checkpoint)),
        full,
        "replaying a saved cut must remain deterministic"
    );
}

#[test]
fn changed_seed_cannot_resume_a_foreign_checkpoint() {
    let directory = scratch("foreign");
    let checkpoint = directory.join("seed42.snapshot");
    success(
        command("42")
            .args(["--max-events", "7", "--checkpoint"])
            .arg(&checkpoint),
    );
    let bytes = fs::read(&checkpoint).unwrap();
    refusal(command("43").arg("--resume").arg(&checkpoint));
    assert_eq!(fs::read(&checkpoint).unwrap(), bytes);
}

#[test]
fn duplicate_flags_are_rejected_with_otherwise_valid_values() {
    let directory = scratch("duplicates");
    let checkpoint = directory.join("source.snapshot");
    success(
        command("42")
            .args(["--max-events", "7", "--checkpoint"])
            .arg(&checkpoint),
    );
    let cases = [
        ("--card", OsString::from("shortline-mini/v1")),
        ("--seed", OsString::from("42")),
        ("--max-events", OsString::from("7")),
        (
            "--checkpoint",
            directory.join("output.snapshot").into_os_string(),
        ),
        ("--resume", checkpoint.into_os_string()),
        ("--report", directory.join("output.json").into_os_string()),
    ];
    for (flag, value) in cases {
        refusal(command("42").arg(flag).arg(&value).arg(flag).arg(&value));
    }
}

#[test]
fn missing_output_parent_is_reported_for_checkpoint_and_report() {
    let directory = scratch("missing-parent");
    for flag in ["--checkpoint", "--report"] {
        let path = directory
            .join(flag.trim_start_matches('-'))
            .join("absent")
            .join("output");
        assert!(!path.parent().unwrap().exists());
        refusal(command("42").arg(flag).arg(&path));
        assert!(
            !path.exists(),
            "a failed output cannot appear to be a saved result"
        );
    }
}

#[test]
fn full_shortline_runs_beyond_the_mini_fixture() {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
    command.args(["run-physical", "--card", "shortline/v1", "--seed", "7"]);
    let report = success(&mut command);
    assert_eq!(report["card"], "gen:shortline/v1");
    assert_eq!(report["status"], "completed");
    assert_eq!(report["pending"], 0);
    assert_eq!(report["cars"], 28);
    // Sixty route miles, 900 m of terminal leads, and the short train's
    // additional 10 m on its selected passing siding.
    assert_eq!(report["totals"]["train_distance_mm"], "194931280");
    assert_eq!(
        report["totals"]["gross_mass_distance_kg_mm"],
        "146196960000000"
    );
    assert_eq!(report["totals"]["car_distance_mm"], "2728997920");
    eprintln!("the full 12-customer world executes both terminal-to-terminal runs");
}
