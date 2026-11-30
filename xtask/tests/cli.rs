//! BD-0001 cases 1–3, run against the built `xtask` binary.

use std::process::{Command, Output};

const M0_CHECKS: [&str; 7] = [
    "check-deps",
    "check-det",
    "check-caps",
    "check-lifts",
    "registry-check",
    "loc",
    "plan-check",
];

fn xtask(args: &[&str]) -> Output {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .output()
        .expect("spawn xtask");
    eprintln!(
        "[xtask {:?}] status={:?}\nstdout:\n{}\nstderr:\n{}",
        args,
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

/// Case 1: `cargo xtask --list` prints every planned check from the table.
#[test]
fn xtask_dispatch_lists_checks() {
    let out = xtask(&["--list"]);
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    for name in M0_CHECKS {
        assert!(
            stdout
                .lines()
                .any(|l| l.split_whitespace().next() == Some(name)),
            "--list is missing {name}"
        );
    }
}

/// Case 2: every unimplemented check exits non-zero with the canonical
/// message; never exit 0. Landed checks (registry-check's ledger mode,
/// check-deps from BD-0002, loc from BD-0003.4, check-det from BD-0003.1,
/// check-lifts and the registries mode from BD-0003.3, check-caps from
/// BD-0003.2, plan-check from BD-0003.6) are proved by their own suites.
/// With plan-check landed no M0 check is unimplemented: the set is asserted
/// empty (so this case is not a silent zero-run) and `--list` must not mark
/// any check "not yet implemented".
#[test]
fn xtask_unimplemented_exits_nonzero() {
    let unlanded: Vec<&str> = M0_CHECKS
        .iter()
        .copied()
        .filter(|n| {
            !matches!(
                *n,
                "registry-check"
                    | "check-deps"
                    | "loc"
                    | "check-det"
                    | "check-lifts"
                    | "check-caps"
                    | "plan-check"
            )
        })
        .collect();
    assert!(unlanded.is_empty(), "unlanded M0 checks: {unlanded:?}");
    let list = String::from_utf8(xtask(&["--list"]).stdout).unwrap();
    assert!(!list.contains("not yet implemented"), "{list}");
    for name in unlanded {
        let out = xtask(&[name]);
        assert_eq!(out.status.code(), Some(3), "{name} must exit 3");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(
            stderr.contains(&format!("not yet implemented: {name}")),
            "{name}: wrong message: {stderr}"
        );
    }
    // registry-check's registries mode (BD-0003.3) is reached: its report,
    // not a refusal.
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = xtask(&[
        "registry-check",
        "registries",
        "--repo",
        repo.to_str().unwrap(),
    ]);
    assert!(!String::from_utf8_lossy(&out.stderr).contains("not yet implemented"));
    let r: serde_json::Value = serde_json::from_slice(&out.stdout).expect("registries report");
    assert_eq!(r["check"], "registries");
}

/// Case 3: `registry-check docs/delivery` reaches the ledger module (BD-0005.1),
/// distinct from the registries mode. BD-0005.1 has landed, so the proof is
/// the ledger report it writes (`check = "ledger"`), not a refusal.
#[test]
fn xtask_registry_check_ledger_routed() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let report = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("cli-ledger-{}.json", std::process::id()));
    let out = xtask(&[
        "registry-check",
        "docs/delivery",
        "--repo",
        repo.to_str().unwrap(),
        "--out",
        report.to_str().unwrap(),
    ]);
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(!stderr.contains("not yet implemented"), "{stderr}");
    let r: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&report).expect("ledger report written"))
            .unwrap();
    assert_eq!(r["check"], "ledger", "ledger mode reached");
    assert_ne!(
        out.status.code(),
        Some(1),
        "CV-4/CV-8: exit 1 is never used"
    );
}

#[test]
fn unknown_check_is_a_usage_error() {
    let out = xtask(&["no-such-check"]);
    assert_eq!(out.status.code(), Some(2));
    let out = xtask(&[]);
    assert_eq!(out.status.code(), Some(2));
    let out = xtask(&["registry-check"]);
    assert_eq!(out.status.code(), Some(2), "registry-check needs a target");
}
