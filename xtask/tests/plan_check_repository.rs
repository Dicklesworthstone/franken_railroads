//! BD-0003 case 5 (`plan_check_from_repository`): `cargo xtask plan-check`
//! runs the checker committed under `tools/plan-check`, with nothing from a
//! session scratchpad. The child's environment is cleared except `PATH`, and
//! `HOME` and `TMPDIR` name a directory that does not exist; the clean run
//! on the committed plan must still pass every rule. Planted: a repository
//! copy that holds the plan but not `tools/plan-check` must fail rather than
//! find a checker anywhere else.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fresh(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("{name}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// `xtask plan-check --repo <repo>` with a cleared environment: only `PATH`
/// is kept, and `HOME`/`TMPDIR` point at a path that does not exist.
fn isolated(repo: &Path) -> (Option<i32>, String, String) {
    let nowhere = fresh("no-scratch").join("absent");
    assert!(!nowhere.exists());
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("plan-check")
        .arg("--repo")
        .arg(repo)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").expect("PATH is set"))
        .env("HOME", &nowhere)
        .env("TMPDIR", &nowhere)
        .current_dir(env!("CARGO_TARGET_TMPDIR"))
        .output()
        .expect("spawn xtask");
    let (out, err) = (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    );
    eprintln!(
        "[plan-check --repo {}] exit {:?}\n{err}",
        repo.display(),
        o.status.code()
    );
    (o.status.code(), out, err)
}

fn summary(out: &str) -> Option<Value> {
    out.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .rfind(|v| v["check"] == "plan-check")
}

#[test]
fn plan_check_from_repository() {
    let (code, out, _) = isolated(&root());
    let s = summary(&out).expect("the clean run prints its summary line");
    eprintln!("summary: {s}");
    let rules: Vec<&str> = s["rules"]
        .as_array()
        .expect("summary lists its rules")
        .iter()
        .map(|r| r.as_str().unwrap())
        .collect();
    for n in (1..=33).chain([38]) {
        let want = format!("plan-check/rule-{n}");
        assert!(rules.contains(&want.as_str()), "{want} not run: {rules:?}");
    }
    assert_eq!(s["violations"], 0, "the committed plan is clean: {s}");
    assert_eq!(code, Some(0));

    // Planted: the plan without the committed checker beside it.
    let bare = fresh("plan-check-without-tool");
    fs::copy(
        root().join(xtask::plan_check::PLAN),
        bare.join(xtask::plan_check::PLAN),
    )
    .unwrap();
    assert!(!bare.join(xtask::plan_check::TOOL).exists());
    let (code, out, err) = isolated(&bare);
    assert_ne!(code, Some(0), "no checker in the repository must not pass");
    assert!(
        summary(&out).is_none(),
        "no checker ran, so no summary: {out}"
    );
    assert!(
        err.contains("plan_check.py"),
        "the failure names the missing repository checker: {err}"
    );
}
