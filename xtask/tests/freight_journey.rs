//! Run BDX-0041's actual comparison functions against the just-built CLI.
//! An expected refusal only passes when its cause and publication match.
use std::{fs, path::Path, process::Command};

fn run(group: &str) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../e2e/lib/freight_journey.py");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "freight-journey-{}-{}-{group}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let output = Command::new("python3")
        .arg("-IB")
        .arg(script)
        .args(["integration", env!("CARGO_BIN_EXE_xtask"), group])
        .current_dir(&dir)
        .output()
        .unwrap();
    eprintln!(
        "case={group} artifacts={} status={}\n{}\n{}",
        dir.display(),
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "{group}");
}

#[test]
fn event_basis_is_observed() {
    run("event_basis_is_observed");
}

#[test]
fn delayed_is_not_delivered() {
    run("delayed_is_not_delivered");
}

#[test]
fn wrong_cause_is_red() {
    run("wrong_cause_is_red");
}
