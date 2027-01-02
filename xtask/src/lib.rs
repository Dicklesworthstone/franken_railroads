//! Workspace automation for FrankenRailroads, run as `cargo xtask <check>`.
//!
//! Every check is one row of [`CHECKS`]. Later beads add rows, or give an
//! existing row its implementation; they never edit the dispatcher itself.
//! A registered check without an implementation exits with
//! [`EXIT_NOT_IMPLEMENTED`] and prints `not yet implemented: <check>`, so CI
//! can never mistake an absent check for a pass (BD-0001).

pub mod adr_freeze;
mod assign_car_orders;
mod assign_yard_tracks;
mod audit_crew_duty;
pub mod authz;
mod ballast;
mod border_and_disruption;
pub mod caps;
pub mod ci_lane;
pub mod contracts;
pub mod deny;
pub mod deps;
pub mod det;
mod dispatch_crews;
mod dispatch_freight;
mod distribute_empties;
mod equipment_route;
pub mod family_freeze;
pub mod fetch_split;
pub mod frankensim_spike;
mod fulfill_orders;
pub mod gate_record;
mod gen_topology;
mod gen_world;
pub mod kernel_closure;
pub mod ledger;
pub mod lic;
pub mod lifts;
pub mod loc;
pub mod micro_t2a;
pub mod mutants;
pub mod owner_decisions;
pub mod plan_check;
mod plan_trip;
mod public_corridor;
mod recover_freight;
pub mod refusals;
pub mod registry;
mod run_freight;
mod run_physical;
mod run_physical_batch;
pub mod selftest;
pub mod verbs;
mod yard_capacity;

use std::io::Write;
use std::process::ExitCode;

/// Exit status of a check that is registered but not implemented yet.
pub const EXIT_NOT_IMPLEMENTED: u8 = 3;
/// Exit status of a usage error: unknown check, missing or bad arguments.
pub const EXIT_USAGE: u8 = 2;

/// Signature of a check implementation: it receives the arguments that follow
/// the check name.
pub type RunFn = fn(&[String]) -> ExitCode;

/// One row of the registered subcommand table.
pub struct Check {
    /// Subcommand name, as typed after `cargo xtask`.
    pub name: &'static str,
    /// The bead that owns (implements) the check.
    pub owner: &'static str,
    /// One-line description printed by `--list`.
    pub about: &'static str,
    /// `None` until the owning bead lands; the dispatcher then refuses with
    /// [`EXIT_NOT_IMPLEMENTED`].
    pub run: Option<RunFn>,
}

/// The registered subcommand table. The seven M0 checks are registered from
/// day one (BD-0001); `registry-check` already routes its ledger mode.
pub const CHECKS: &[Check] = &[
    Check {
        name: "adr-freeze-check",
        owner: "BD-0028",
        about: "check Waybill v1 declarations, wire ownership and licence rules against the ADR",
        run: Some(adr_freeze::run),
    },
    Check {
        name: "assign-car-orders",
        owner: "BD-0169.3",
        about: "fill named car orders with shared-capacity empty positioning and loaded itineraries",
        run: Some(assign_car_orders::run),
    },
    Check {
        name: "compare-car-orders",
        owner: "BDX-0058",
        about: "replay the 96 Shortline capacity, staging, report lag and submission cases",
        run: Some(assign_car_orders::interventions::run),
    },
    Check {
        name: "order-bundles",
        owner: "BDX-0060",
        about: "explain the smallest successful Shortline changes and the orders they displace",
        run: Some(assign_car_orders::bundles::run),
    },
    Check {
        name: "order-timing",
        owner: "BDX-0061",
        about: "replay Shortline submission rules and resume a protected opening checkpoint",
        run: Some(assign_car_orders::timing::run),
    },
    Check {
        name: "bundle-reuse",
        owner: "BDX-0067",
        about: "compare Shortline plans with bounded, job-local reuse of exact protected inputs",
        run: Some(assign_car_orders::timing::reuse::run),
    },
    Check {
        name: "decide-order",
        owner: "BDX-0061",
        about: "choose when to submit order 101 from the delivered opening report on stdin",
        run: Some(assign_car_orders::timing::run_desk),
    },
    Check {
        name: "report-warning",
        owner: "BDX-0062",
        about: "price a synthetic Shortline delay warning against advance capacity and staging",
        run: Some(assign_car_orders::warning::run),
    },
    Check {
        name: "execute-bundles",
        owner: "BDX-0064",
        about: "operate the Shortline bundle through loading, delivery and a funded return",
        run: Some(run_freight::bundles::run),
    },
    Check {
        name: "bundle-cash",
        owner: "BDX-0065",
        about: "compare completed Shortline work, customer collections and outstanding obligations",
        run: Some(run_freight::bundles::cash::run),
    },
    Check {
        name: "compare-freight",
        owner: "BD-0175.2",
        about: "compare arrivals, empty returns and cash with matched demand or extra terminal or customer capacity",
        run: Some(run_freight::compare::run),
    },
    Check {
        name: "run-freight",
        owner: "BD-0169.3",
        about: "execute booked cutoffs and deliver committed misses to resumable freight recovery",
        run: Some(run_freight::run),
    },
    Check {
        name: "recover-freight",
        owner: "BD-0169.3",
        about: "recover delivered missed connections while retaining bookings, history and original promises",
        run: Some(recover_freight::run),
    },
    Check {
        name: "check-equipment-route",
        owner: "BD-0352",
        about: "compare a loaded freight consist against each proposed route's dated ratings and clearance",
        run: Some(equipment_route::run),
    },
    Check {
        name: "assign-yard-tracks",
        owner: "BD-0097.2",
        about: "allocate dated block jobs to usable yard tracks while preserving fixed commitments",
        run: Some(assign_yard_tracks::run),
    },
    Check {
        name: "yard-capacity",
        owner: "BD-0096.3",
        about: "check dated yard-track capacity against overlapping jobs and outages",
        run: Some(yard_capacity::run),
    },
    Check {
        name: "audit-crew-duty",
        owner: "BD-0093",
        about: "audit factual crew journals and unfinished duty against authored limits",
        run: Some(audit_crew_duty::run),
    },
    Check {
        name: "dispatch-crews",
        owner: "BD-0092",
        about: "call named crews for dated trains before assigning freight to available slots",
        run: Some(dispatch_crews::run),
    },
    Check {
        name: "dispatch-freight",
        owner: "BD-0169.3",
        about: "book released freight cars on priority-ordered, capacity-constrained dated itineraries",
        run: Some(dispatch_freight::run),
    },
    Check {
        name: "fulfill-orders",
        owner: "BD-0169.2",
        about: "turn accepted quotes into shipment-linked orders and conserved named empty-car supply",
        run: Some(fulfill_orders::run),
    },
    Check {
        name: "distribute-empties",
        owner: "BD-0097.1",
        about: "allocate one pool of empty freight cars to dated yard orders and check its exact cost",
        run: Some(distribute_empties::run),
    },
    Check {
        name: "plan-trip",
        owner: "BD-0097.3",
        about: "plan and independently check a released car's earliest dated delivery",
        run: Some(plan_trip::run),
    },
    Check {
        name: "replay-corridor",
        owner: "BDX-0080",
        about: "replay a structural corridor with assumed train and service inputs",
        run: Some(public_corridor::run),
    },
    Check {
        name: "run-physical",
        owner: "BD-0108.1",
        about: "execute a generated meet with physical reservations, usage and checkpoint/resume",
        run: Some(run_physical::run),
    },
    Check {
        name: "run-physical-batch",
        owner: "BD-0080",
        about: "run bounded offline physical ensembles with shared admission, event slices and ordered results",
        run: Some(run_physical_batch::run),
    },
    Check {
        name: "gen-topology",
        owner: "BD-0328",
        about: "generate a synthetic Shortline track layout and physical routes",
        run: Some(gen_topology::run),
    },
    Check {
        name: "gen-world",
        owner: "BD-0328",
        about: "build and seal a synthetic Shortline world from a registered parameter card",
        run: Some(gen_world::run),
    },
    Check {
        name: "sealed-launch",
        owner: "BD-0330",
        about: "verify a consumer's selected seal before opening a generated world",
        run: Some(gate_record::launch::check),
    },
    Check {
        name: "family-freeze",
        owner: "BD-0273",
        about: "register and check the Shortline mini action space and pre-intake discovery pool",
        run: Some(family_freeze::run),
    },
    Check {
        name: "check-deps",
        owner: "BD-0002",
        about: "layer table, dependency bans and build-unit receipts (§35.2)",
        run: Some(deps::check),
    },
    Check {
        name: "audit-fetch-split",
        owner: "BD-0034",
        about: "audit Waybill and model dependencies for network access (PO-SRC-5)",
        run: Some(fetch_split::check),
    },
    Check {
        name: "check-kernel-closure",
        owner: "BD-0058/BD-0117",
        about: "check PO-KERN-2 under every shipped kernel feature selection",
        run: Some(kernel_closure::check),
    },
    Check {
        name: "border-replay",
        owner: "BDX-0126",
        about: "emit physical crossings and typed disturbances or resume saved scheduler cuts",
        run: Some(border_and_disruption::run),
    },
    Check {
        name: "check-det",
        owner: "BD-0003.1",
        about: "determinism registry and banned nondeterminism sources",
        run: Some(det::check),
    },
    Check {
        name: "check-caps",
        owner: "BD-0003.2",
        about: "region CapSet ceilings and constructor sites (registries/regions.toml)",
        run: Some(caps::check),
    },
    Check {
        name: "check-lifts",
        owner: "BD-0003.3",
        about: "registered lifts (registries/lifts.toml)",
        run: Some(lifts::check),
    },
    Check {
        name: "ballast-battery",
        owner: "BD-0081",
        about: "replay schedules, native restart trials and mutation kills with the dry workload",
        run: Some(ballast::check),
    },
    Check {
        name: "gate-record",
        owner: "BD-0059",
        about: "render or check a registered gate decision from indexed CV-7 receipts",
        run: Some(gate_record::check),
    },
    Check {
        name: "registry-check",
        owner: "BD-0003.3",
        about: "registry schemas; `registry-check docs/delivery` checks the gate ledger (BD-0005.1)",
        run: Some(registry_check),
    },
    Check {
        name: "loc",
        owner: "BD-0003.4",
        about: "per-crate LOC caps (registries/loc_caps.toml)",
        run: Some(loc::check),
    },
    Check {
        name: "deny",
        owner: "BD-0003.5",
        about: "cargo-deny policy (deny.toml) with the pinned offline advisory snapshot",
        run: Some(deny::check),
    },
    Check {
        name: "plan-check",
        owner: "BD-0003.6",
        about: "the §44.4 plan checker (tools/plan-check/plan_check.py)",
        run: Some(plan_check::check),
    },
    Check {
        name: "selftest",
        owner: "BD-0003.11",
        about: "the planted-violation corpus's xtask checks (Corpus A); `plan-check --corpus` runs the plan rules' plants",
        run: Some(selftest::check),
    },
    Check {
        name: "ci-lane",
        owner: "BD-0004",
        about: "run a §35.4 CI lane and write its frr-ci-lane-report/1 JSON report",
        run: Some(ci_lane::check_lane),
    },
    Check {
        name: "ci-merge",
        owner: "BD-0004",
        about: "evaluate per-change CI lane reports against registries/ci_expected_red.toml",
        run: Some(ci_lane::check_merge),
    },
    Check {
        name: "gate-epi-7",
        owner: "BDX-0019",
        about: "verify mandatory claim-lint wiring and evaluate both-ISA lane reports over a first-parent Git window",
        run: Some(ci_lane::claim::check),
    },
    Check {
        name: "micro-t2a",
        owner: "BD-0085.3",
        about: "compile and verify the Shortline-1 T2a timing and tonnage table",
        run: Some(micro_t2a::check),
    },
    Check {
        name: "mutants",
        owner: "BD-0047",
        about: "run registered §39.6 feature-gated potency mutants and write frr-mutation-report/1",
        run: Some(mutants::check),
    },
    Check {
        name: "gen-authz",
        owner: "BD-0122",
        about: "generate or verify Interlocking consumers, schemas, docs and truth-table vectors",
        run: Some(authz::check),
    },
    Check {
        name: "gen-refusals",
        owner: "BD-0014",
        about: "regenerate or verify the BD-0014 refusal catalogue, exit/family tables, docs and surface lists",
        run: Some(refusals::run),
    },
    Check {
        name: "check-contracts",
        owner: "BD-0333.2",
        about: "typed-equation unit lint, state-machine witness replay and oracle independence (registries/{equations,state_machines,known_answers}.toml)",
        run: Some(contracts::check),
    },
    Check {
        name: "frankensim-spike",
        owner: "BD-0060",
        about: "frankensim dependency spike checks: ADR front matter, steps receipt digest, and workspace Cargo edge scan",
        run: Some(frankensim_spike::check),
    },
    Check {
        name: "verbs-report",
        owner: "BD-0052",
        about: "load and validate the Cab verb registry (registries/verbs.toml), check or write schemas/, and write a JSON report",
        run: Some(verbs::check),
    },
    Check {
        name: "licence-resolution",
        owner: "BD-0064",
        about: "run the licence resolution known answers (fixtures/registries/licence_resolution.toml) through frr_verbs::seeds and write a JSON report",
        run: Some(verbs::licence_resolution),
    },
];

/// Look up a registered check by name.
pub fn find(name: &str) -> Option<&'static Check> {
    CHECKS.iter().find(|c| c.name == name)
}

/// Where `registry-check <path>` is routed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryRoute {
    /// `docs/delivery`: the gate ledger, checked by [`ledger`] (BD-0005.1, W0).
    Ledger,
    /// Any other path: the `registries/` schema mode (BD-0003.3, M0).
    Registries(String),
}

/// Route a `registry-check` argument. Only the exact ledger root goes to the
/// ledger module; everything else stays in the registries mode.
pub fn route_registry_check(arg: &str) -> RegistryRoute {
    let trimmed = arg.trim_start_matches("./").trim_end_matches('/');
    if trimmed == "docs/delivery" {
        RegistryRoute::Ledger
    } else {
        RegistryRoute::Registries(arg.to_string())
    }
}

fn registry_check(args: &[String]) -> ExitCode {
    let Some(target) = args.first() else {
        eprintln!("usage: cargo xtask registry-check <docs/delivery | registries[/<file>]>");
        return ExitCode::from(EXIT_USAGE);
    };
    match route_registry_check(target) {
        RegistryRoute::Ledger => ledger::check(target, &args[1..]),
        RegistryRoute::Registries(path) => registry::check(&path, &args[1..]),
    }
}

/// Refuse a registered-but-absent check: print the canonical message and
/// return [`EXIT_NOT_IMPLEMENTED`].
pub fn not_implemented(what: &str, owner: &str) -> ExitCode {
    eprintln!("not yet implemented: {what} (owner {owner})");
    ExitCode::from(EXIT_NOT_IMPLEMENTED)
}

fn print_list(out: &mut impl Write) -> std::io::Result<()> {
    for c in CHECKS {
        let state = if c.run.is_some() {
            "routed"
        } else {
            "not yet implemented"
        };
        writeln!(
            out,
            "{:<16} {:<10} {:<20} {}",
            c.name, c.owner, state, c.about
        )?;
    }
    Ok(())
}

fn print_usage(out: &mut impl Write) -> std::io::Result<()> {
    writeln!(out, "usage: cargo xtask <check> [args...]")?;
    writeln!(out, "       cargo xtask --list")?;
    writeln!(out)?;
    print_list(out)
}

/// Dispatch `args` (everything after the program name).
pub fn run(args: &[String]) -> ExitCode {
    let Some(first) = args.first() else {
        let _ = print_usage(&mut std::io::stderr());
        return ExitCode::from(EXIT_USAGE);
    };
    match first.as_str() {
        "--list" | "list" => match print_list(&mut std::io::stdout()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("xtask: cannot write the check list: {e}");
                ExitCode::FAILURE
            }
        },
        "-h" | "--help" | "help" => {
            let _ = print_usage(&mut std::io::stdout());
            ExitCode::SUCCESS
        }
        name => match find(name) {
            Some(check) => match check.run {
                Some(f) => f(&args[1..]),
                None => not_implemented(check.name, check.owner),
            },
            None => {
                eprintln!("xtask: unknown check `{name}`");
                let _ = print_usage(&mut std::io::stderr());
                ExitCode::from(EXIT_USAGE)
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const M0_CHECKS: [&str; 7] = [
        "check-deps",
        "check-det",
        "check-caps",
        "check-lifts",
        "registry-check",
        "loc",
        "plan-check",
    ];

    #[test]
    fn table_registers_the_seven_m0_checks() {
        for name in M0_CHECKS {
            assert!(find(name).is_some(), "{name} missing from CHECKS");
        }
    }

    #[test]
    fn table_names_are_unique() {
        for (i, a) in CHECKS.iter().enumerate() {
            for b in &CHECKS[i + 1..] {
                assert_ne!(a.name, b.name, "duplicate check row");
            }
        }
    }

    #[test]
    fn routed_checks_are_exactly_the_landed_ones() {
        for c in CHECKS {
            let landed = matches!(
                c.name,
                "registry-check"
                    | "adr-freeze-check"
                    | "check-deps"
                    | "audit-fetch-split"
                    | "check-kernel-closure"
                    | "border-replay"
                    | "ballast-battery"
                    | "gate-record"
                    | "loc"
                    | "check-det"
                    | "deny"
                    | "check-lifts"
                    | "check-caps"
                    | "plan-check"
                    | "selftest"
                    | "ci-lane"
                    | "ci-merge"
                    | "gate-epi-7"
                    | "micro-t2a"
                    | "mutants"
                    | "gen-topology"
                    | "gen-world"
                    | "sealed-launch"
                    | "family-freeze"
                    | "run-physical"
                    | "replay-corridor"
                    | "run-physical-batch"
                    | "plan-trip"
                    | "distribute-empties"
                    | "fulfill-orders"
                    | "audit-crew-duty"
                    | "dispatch-crews"
                    | "dispatch-freight"
                    | "assign-car-orders"
                    | "compare-car-orders"
                    | "order-bundles"
                    | "order-timing"
                    | "bundle-reuse"
                    | "decide-order"
                    | "report-warning"
                    | "execute-bundles"
                    | "bundle-cash"
                    | "recover-freight"
                    | "run-freight"
                    | "compare-freight"
                    | "yard-capacity"
                    | "assign-yard-tracks"
                    | "check-equipment-route"
                    | "gen-authz"
                    | "gen-refusals"
                    | "check-contracts"
                    | "frankensim-spike"
                    | "verbs-report"
                    | "licence-resolution"
            );
            assert_eq!(c.run.is_some(), landed, "{}", c.name);
        }
    }

    #[test]
    fn ledger_root_routes_to_ledger() {
        assert_eq!(route_registry_check("docs/delivery"), RegistryRoute::Ledger);
        assert_eq!(
            route_registry_check("docs/delivery/"),
            RegistryRoute::Ledger
        );
        assert_eq!(
            route_registry_check("./docs/delivery"),
            RegistryRoute::Ledger
        );
    }

    #[test]
    fn other_paths_stay_in_registries_mode() {
        for p in [
            "registries",
            "registries/lifts.toml",
            "docs",
            "docs/delivery/gates",
            "docs/deliveryx",
        ] {
            assert_eq!(
                route_registry_check(p),
                RegistryRoute::Registries(p.to_string()),
                "{p}"
            );
        }
    }

    #[test]
    fn list_output_names_every_row() {
        let mut buf = Vec::new();
        print_list(&mut buf).unwrap();
        let text = String::from_utf8(buf).unwrap();
        for c in CHECKS {
            assert!(text.lines().any(|l| l.starts_with(c.name)), "{}", c.name);
        }
    }
}
