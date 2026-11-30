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
/// message; never exit 0.
#[test]
fn xtask_unimplemented_exits_nonzero() {
    for name in M0_CHECKS.iter().filter(|n| **n != "registry-check") {
        let out = xtask(&[name]);
        assert_eq!(out.status.code(), Some(3), "{name} must exit 3");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(
            stderr.contains(&format!("not yet implemented: {name}")),
            "{name}: wrong message: {stderr}"
        );
    }
    // registry-check's registries mode is not implemented before BD-0003.3.
    let out = xtask(&["registry-check", "registries"]);
    assert_eq!(out.status.code(), Some(3));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("not yet implemented: registry-check registries")
    );
}

/// Case 3: `registry-check docs/delivery` reaches the ledger module (BD-0005.1),
/// distinct from the registries mode. Until BD-0005.1 lands the ledger module
/// itself refuses; the message proves which module was reached.
#[test]
fn xtask_registry_check_ledger_routed() {
    let out = xtask(&["registry-check", "docs/delivery"]);
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.contains("(ledger mode)") && stderr.contains("BD-0005.1"),
        "ledger mode not reached: {stderr}"
    );
    assert_ne!(
        out.status.code(),
        Some(0),
        "the unimplemented ledger must not pass"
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
