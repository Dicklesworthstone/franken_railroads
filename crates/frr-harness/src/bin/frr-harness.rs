//! `frr-harness` CLI binary (BD-0048, BD-0049, BD-0293, BD-0320; CLI name HYPOTHESIS).
//!
//! Usage:
//! - `frr-harness validate-log <run_dir>`
//! - `frr-harness e2e <plan|cab-step|cab-digests|artifact-step|skip|interrupt|finish|check-manifest> ...`
//! - `frr-harness harn1 <verify-report|verify-record|verify-use> ...`
//! - `frr-harness exit-eval <milestone> [--ledger <dir>] [--report <path>]`
//! - `frr-harness tier <fixture|qualify|mutate|receipt> ... [--out <path>]` (BD-0051)

use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let (code, stdout, stderr) = match args.first().map(String::as_str) {
        Some("e2e") => frr_harness::runner::run_cli_args(&args[1..]),
        Some("harn1") => frr_harness::harn1::run_cli_args(&args[1..]),
        Some("exit-eval") => frr_harness::exit::run_cli_args(&args[1..]),
        Some("tier") => frr_harness::tier::run_cli_args(&args[1..]),
        Some("claim-lint") => frr_harness::claimlint::run_cli_args(&args[1..]),
        _ => frr_harness::e2elog::run_cli_args(&args),
    };
    if !stdout.is_empty() {
        print!("{stdout}");
    }
    if !stderr.is_empty() {
        eprint!("{stderr}");
    }
    process::exit(code);
}
