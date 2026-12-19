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

pub mod suite;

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
    // Check consumer evidence without invoking Cargo or parsing the plan.
    if rest.iter().any(|a| a == "--admissions") {
        return match rest.as_slice() {
            [flag, path, extra @ ..]
                if flag == "--admissions"
                    && plan.is_none()
                    && (extra.is_empty() || extra == ["--gates"]) =>
            {
                suite::check(&repo, path, !extra.is_empty())
            }
            _ => {
                eprintln!("plan-check [--repo DIR] --admissions REGISTRY [--gates]");
                ExitCode::from(EXIT_USAGE)
            }
        };
    }
    #[cfg(feature = "mut-claim-dup-claimtype")]
    if !rest.iter().any(|a| a == "--workspace") {
        match materialize_dup_claimtype_workspace(&repo) {
            Ok(ws) => {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-claim-dup-claimtype (declared duplicate ClaimType in frr-claim/src/lib.rs)"
                );
                rest.push("--workspace".into());
                rest.push(ws.to_string_lossy().into_owned());
            }
            Err(e) => {
                eprintln!("plan-check: mut-claim-dup-claimtype setup failed: {e}");
                return ExitCode::from(EXIT_IO);
            }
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

#[cfg(feature = "mut-claim-dup-claimtype")]
fn materialize_dup_claimtype_workspace(repo: &Path) -> std::io::Result<PathBuf> {
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn copy_rs_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let path = entry.path();
            let target = dst.join(entry.file_name());
            if path.is_dir() {
                copy_rs_tree(&path, &target)?;
            } else if path.extension().is_some_and(|e| e == "rs") {
                fs::copy(&path, &target)?;
            }
        }
        Ok(())
    }

    let ws = std::env::temp_dir().join(format!(
        "frr-mut-claim-dup-claimtype-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::SeqCst)
    ));
    fs::create_dir_all(&ws)?;
    fs::write(
        ws.join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/frr-core\", \"crates/frr-claim\"]\n",
    )?;
    for name in ["frr-core", "frr-claim"] {
        let crate_dir = ws.join("crates").join(name);
        fs::create_dir_all(&crate_dir)?;
        fs::write(
            crate_dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n"),
        )?;
        copy_rs_tree(
            &repo.join("crates").join(name).join("src"),
            &crate_dir.join("src"),
        )?;
    }
    let claim_lib = ws.join("crates/frr-claim/src/lib.rs");
    let mut text = fs::read_to_string(&claim_lib)?;
    text.push_str("\npub enum ClaimType {\n    MutantDuplicateInFrrClaim,\n}\n");
    fs::write(&claim_lib, text)?;
    Ok(ws)
}
