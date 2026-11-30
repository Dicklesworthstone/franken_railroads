//! Runs `e2e/week0_snapshot_tool.sh` (BD-0007.2) on the Week-0 runner against
//! this build's `frr-archive`: the green run exits 0 with 5 of 5 passed, and
//! the planted `E2E_PLANT=flip_blob_byte` run exits 2 with first failing step
//! `fixture_capture`. Needs bash and python3 (as the runner does).

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn run(run_id: &str, plant: Option<&str>) -> (i32, serde_json::Value) {
    let out_root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("e2e-{}", std::process::id()));
    let mut cmd = Command::new("bash");
    cmd.arg(repo().join("e2e/week0_snapshot_tool.sh"))
        .env("FRR_ARCHIVE_BIN", env!("CARGO_BIN_EXE_frr-archive"))
        .env("W0_OUT_ROOT", &out_root)
        .env("W0_RUN_ID", run_id)
        .env_remove("E2E_PLANT");
    if let Some(p) = plant {
        cmd.env("E2E_PLANT", p);
    }
    let out = cmd.output().unwrap();
    eprintln!("{}", String::from_utf8_lossy(&out.stderr));
    let log = out_root
        .join("week0_snapshot_tool")
        .join(run_id)
        .join("log.jsonl");
    let text = std::fs::read_to_string(&log).unwrap_or_else(|e| panic!("{}: {e}", log.display()));
    let summary = text
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .rfind(|r| r["tag"] == "summary")
        .expect("the runner writes a summary");
    (out.status.code().unwrap_or(-1), summary)
}

#[test]
fn week0_snapshot_tool_e2e_green_and_planted() {
    let (code, s) = run("green", None);
    assert_eq!(code, 0, "{s}");
    assert_eq!(
        (s["denominator"].as_u64(), s["passed"].as_u64()),
        (Some(5), Some(5)),
        "{s}"
    );
    assert_eq!(s["bead"], "BD-0007.2");

    let (code, s) = run("plant-flip-blob-byte", Some("flip_blob_byte"));
    assert_eq!(code, 2, "{s}");
    assert_eq!(s["first_failing"], "fixture_capture", "{s}");
    assert_eq!(
        (s["failed"].as_u64(), s["unexecuted"].as_u64()),
        (Some(1), Some(3)),
        "{s}"
    );
}
