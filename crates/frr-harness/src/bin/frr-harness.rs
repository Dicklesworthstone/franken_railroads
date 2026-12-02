//! `frr-harness` CLI binary (BD-0048 & BD-0049, plan §45.2; CLI name HYPOTHESIS).
//!
//! Usage:
//! - `frr-harness validate-log <run_dir>`
//! - `frr-harness e2e <plan|cab-step|artifact-step|skip|interrupt|finish|check-manifest> ...`

use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let (code, stdout, stderr) = if args.first().map(String::as_str) == Some("e2e") {
        frr_harness::runner::run_cli_args(&args[1..])
    } else {
        frr_harness::e2elog::run_cli_args(&args)
    };
    if !stdout.is_empty() {
        print!("{stdout}");
    }
    if !stderr.is_empty() {
        eprint!("{stderr}");
    }
    process::exit(code);
}
