//! The railroad commands of `cargo xtask`, built for a browser tab.
//!
//! Each module below is a symbolic link to the command's own source file in
//! `xtask/src`, so the site compiles the code the terminal runs. The dispatcher takes the same arguments as `cargo xtask <command>`, reads the
//! same scenario files and writes the same reports; the page supplies a small
//! in-memory file system through WASI. Commands that need threads, a database
//! or the network are left out.
#![allow(dead_code)]

use std::process::ExitCode;

/// Exit status of a usage error, as in `xtask`.
pub const EXIT_USAGE: u8 = 2;

mod assign_car_orders;
mod assign_yard_tracks;
mod audit_crew_duty;
mod dispatch_crews;
mod dispatch_freight;
mod distribute_empties;
mod equipment_route;
mod fulfill_orders;
mod gen_topology;
mod plan_trip;
mod public_corridor;
mod recover_freight;
mod run_freight;
mod run_physical;
mod yard_capacity;

/// The one helper the commands borrow from the evidence ledger, which reads
/// the repository and stays out of this build.
mod ledger {
    use sha2::{Digest, Sha256};
    pub fn sha256_hex(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = args.split_first() else {
        eprintln!("usage: <command> [options]");
        return ExitCode::from(EXIT_USAGE);
    };
    match command.as_str() {
        "assign-car-orders" => assign_car_orders::run(rest),
        "assign-yard-tracks" => assign_yard_tracks::run(rest),
        "audit-crew-duty" => audit_crew_duty::run(rest),
        "check-equipment-route" => equipment_route::run(rest),
        "compare-freight" => run_freight::compare::run(rest),
        "dispatch-crews" => dispatch_crews::run(rest),
        "dispatch-freight" => dispatch_freight::run(rest),
        "distribute-empties" => distribute_empties::run(rest),
        "fulfill-orders" => fulfill_orders::run(rest),
        "gen-topology" => gen_topology::run(rest),
        "plan-trip" => plan_trip::run(rest),
        "recover-freight" => recover_freight::run(rest),
        "replay-corridor" => public_corridor::run(rest),
        "run-freight" => run_freight::run(rest),
        "run-physical" => run_physical::run(rest),
        "yard-capacity" => yard_capacity::run(rest),
        other => {
            eprintln!("unknown command: {other}");
            ExitCode::from(EXIT_USAGE)
        }
    }
}
