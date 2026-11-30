//! `cargo xtask plan-check` (BD-0003.6; plan §44.4, §35.2 check row): runs
//! `tools/plan-check/plan_check.py`, the §44.4 checker committed to the
//! repository, under `python3 -I` (no user site, no script-directory
//! imports) against the committed plan.
//!
//! The checker owns parsing, rules and output (JSON lines, then a summary);
//! this wrapper resolves paths, passes `--out`, `--selftest [<plant>…]` and
//! the tracker modes (`--seed-out`, `--br-import`, `--round-trip`,
//! `--close-rules`; BD-0003.10) and the corpus run (`--corpus`,
//! `--known-answers`, `--only`; BD-0003.11) through and returns the checker's
//! exit status (0 clean, 2 usage or parse error, 3 failing violations, 137
//! for a planted `--interrupt-at`). A missing interpreter is exit 5. The
//! interpreter is `$PYTHON` when set, else `python3`.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

pub const EXIT_USAGE: u8 = 2;
pub const EXIT_IO: u8 = 5;
pub const TOOL: &str = "tools/plan-check/plan_check.py";
pub const PLAN: &str = "COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md";

/// The checker's command line for `repo` (relative paths resolve against it).
pub fn command(repo: &Path, plan: Option<&Path>, rest: &[String]) -> Command {
    let python = std::env::var_os("PYTHON").unwrap_or_else(|| "python3".into());
    let mut cmd = Command::new(python);
    let plan = plan.map_or_else(|| repo.join(PLAN), |p| repo.join(p));
    cmd.arg("-I")
        .arg(repo.join(TOOL))
        .arg("--plan")
        .arg(plan)
        .args(rest)
        .current_dir(repo);
    cmd
}

/// `cargo xtask plan-check [--repo <dir>] [--plan <md>] [--out <jsonl>]
/// [--selftest [<plant>…]] [--list-plants]`.
pub fn check(args: &[String]) -> ExitCode {
    let mut repo = PathBuf::from(".");
    let mut plan: Option<PathBuf> = None;
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--repo" | "--plan" | "--out" => {
                let Some(v) = it.next() else {
                    eprintln!("plan-check: {a} needs a value");
                    return ExitCode::from(EXIT_USAGE);
                };
                match a.as_str() {
                    "--repo" => repo = PathBuf::from(v),
                    "--plan" => plan = Some(PathBuf::from(v)),
                    _ => rest.extend([a.clone(), v.clone()]),
                }
            }
            _ => rest.push(a.clone()),
        }
    }
    let status = command(&repo, plan.as_deref(), &rest).status();
    match status {
        Ok(s) => ExitCode::from(
            s.code()
                .map_or(EXIT_IO, |c| u8::try_from(c).unwrap_or(EXIT_IO)),
        ),
        Err(e) => {
            eprintln!("plan-check: cannot run the Python interpreter: {e}");
            ExitCode::from(EXIT_IO)
        }
    }
}
