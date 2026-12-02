//! `frr-harness` CLI binary (BD-0048, plan §45.2; CLI name HYPOTHESIS).
//!
//! Usage: `frr-harness validate-log <run_dir>`

use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let (code, stdout, stderr) = frr_harness::e2elog::run_cli_args(&args);
    if !stdout.is_empty() {
        print!("{stdout}");
    }
    if !stderr.is_empty() {
        eprint!("{stderr}");
    }
    process::exit(code);
}
