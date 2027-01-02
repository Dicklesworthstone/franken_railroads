//! `frr`, the robot-first Cab binary at M0 (BD-0053; plan §31.4, §31.5, §31.8, §31.9).
//!
//! Every command is generated from the `frr-verbs` registry (BD-0052), embedded at build time, and
//! answers with exactly one envelope: NDJSON in robot mode (the default when stdout is not a
//! terminal; `--robot`/`--json` or `FRR_ROBOT=0|1` override), or a human rendering of the same data
//! with the same `data_digest`. stdout carries only that; diagnostics go to stderr.
//!
//! M0 has no `frrd` (BD-0164): every envelope carries the `degraded.read_only` warning, a mutating
//! request is refused with RC-612, and the release-only paths (`release.*`, `authority.mint`,
//! `delegation.*`) are refused with RC-312, never reported as unknown. Exit codes come only from
//! the compiled refusal catalogue (`registries/refusals.toml`, BD-0014); usage errors exit 2 with no
//! refusal code. [`run_guarded`] turns a panic into RC-543 (exit 8), so no path exits 1.
#![forbid(unsafe_code)]

pub mod doctor;
mod interpret;
pub mod journal;
pub mod meta;
mod net;
mod out;
mod query;
pub mod r1;
mod regime;
mod table;
pub mod xwalk;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;

pub use interpret::rebuild;
pub use net::{CoverageRead, MesoProjection, ParityRead, RightsRead, Roadbed};
pub use out::{Outcome, data_digest, refusal_exit};
pub use table::{criteria, registry};

/// The diagnostic every invocation writes to stderr while no `frrd` exists.
pub const DEGRADED_DIAGNOSTIC: &str =
    "frr: no frrd at M0; running read-only (mutating verbs are refused with RC-612)";

/// The process facts a run depends on, gathered once by the binary (tests build their own).
#[derive(Debug, Clone)]
pub struct Context {
    /// Whether stdout is a terminal.
    pub stdout_tty: bool,
    /// `FRR_ROBOT`, when set.
    pub frr_robot: Option<String>,
    /// The working directory; the repository root is found by walking up from it.
    pub cwd: PathBuf,
    /// `XDG_STATE_HOME`, else `$HOME/.local/state`; `frr`'s state directory is `<this>/frr`.
    pub state_home: Option<PathBuf>,
}

impl Context {
    /// Gather the context from the running process.
    pub fn from_process() -> Self {
        use std::io::IsTerminal;
        let nonempty = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
        let state_home = nonempty("XDG_STATE_HOME")
            .map(PathBuf::from)
            .or_else(|| nonempty("HOME").map(|h| PathBuf::from(h).join(".local").join("state")));
        Self {
            stdout_tty: std::io::stdout().is_terminal(),
            frr_robot: std::env::var("FRR_ROBOT").ok(),
            cwd: std::env::current_dir().unwrap_or_default(),
            state_home,
        }
    }

    /// The repository root: the nearest ancestor of `cwd` holding `registries/verbs.toml`.
    pub fn repo_root(&self) -> Option<PathBuf> {
        self.cwd
            .ancestors()
            .find(|d| d.join("registries").join("verbs.toml").is_file())
            .map(PathBuf::from)
    }
}

/// Keep the argv offsets until the command's own schema is known. An absent
/// value and an explicitly supplied empty string are different inputs.
#[derive(Debug, Clone)]
pub(crate) struct OptionArg {
    pub position: usize,
    pub name: String,
    pub value: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Req {
    pub words: Vec<String>,
    pub positions: Vec<usize>,
    pub options: Vec<OptionArg>,
    pub robot_flag: bool,
    pub help: bool,
    pub version: bool,
    pub bad_flag: Option<String>,
}

impl Req {
    fn value(&self, name: &str) -> Option<&str> {
        self.options
            .iter()
            .find(|o| o.name == name)?
            .value
            .as_deref()
    }
}

fn parse(argv: &[String]) -> Req {
    let mut r = Req::default();
    let mut args = argv.iter().enumerate().peekable();
    let mut seen = std::collections::BTreeSet::new();
    while let Some((i, arg)) = args.next() {
        let name = match arg.as_str() {
            "--json" => "--robot",
            "-h" => "--help",
            other => other,
        };
        if !name.starts_with('-') {
            r.words.push(arg.clone());
            r.positions.push(i + 1);
            continue;
        }
        if !seen.insert(name) {
            r.bad_flag
                .get_or_insert_with(|| format!("argument {} repeats {name}", i + 1));
        }
        match name {
            "--robot" => r.robot_flag = true,
            "--help" => r.help = true,
            "--version" => r.version = true,
            _ => {
                // Option arity is known even before the final command
                // word. The verb's own grammar still checks its scope.
                let (name, value) = if registry()
                    .verbs
                    .iter()
                    .any(|entry| frr_verbs::grammar::is_switch(entry, name))
                {
                    (name, None)
                } else if let Some((flag, v)) = name.split_once('=')
                    && (v.starts_with("--") || v == "-h")
                    && registry()
                        .verbs
                        .iter()
                        .any(|e| !e.forms.is_empty() && e.flags.iter().any(|f| f == flag))
                {
                    (flag, Some(v.to_owned()))
                } else {
                    (
                        name,
                        args.next_if(|(_, v)| !v.starts_with("--") && *v != "-h")
                            .map(|(_, value)| value.clone()),
                    )
                };
                r.options.push(OptionArg {
                    position: i + 1,
                    name: name.to_owned(),
                    value,
                });
            }
        }
    }
    r
}

/// Robot mode: `--robot`/`--json`, else `FRR_ROBOT=1|0`, else "stdout is not a terminal".
fn robot_mode(req: &Req, ctx: &Context) -> bool {
    if req.robot_flag {
        return true;
    }
    match ctx.frr_robot.as_deref() {
        Some("1") => true,
        Some("0") => false,
        _ => !ctx.stdout_tty,
    }
}

/// Run one `frr` invocation (without the panic guard; see [`run_guarded`]).
pub fn run(argv: &[String], ctx: &Context) -> Outcome {
    run_with_input(argv, ctx).0
}

/// Execute the ordinary route and return the value passed to the verb
/// handler. This is local client state only. It is never serialized into
/// a reply or included in diagnostics. Meta, usage and reserved paths
/// have no dispatch input.
pub fn run_with_input(
    argv: &[String],
    ctx: &Context,
) -> (Outcome, Option<frr_verbs::grammar::Input<'static>>) {
    dispatch(argv, ctx, None)
}

/// An embedding composition supplies the already authorized record reader.
/// No argument can grant a profile or open a store.
pub fn run_with_network(argv: &[String], ctx: &Context, reader: &dyn MesoProjection) -> Outcome {
    run_guarded_with(argv, ctx, || {
        dispatch(argv, ctx, Some(net::Reader::Compartment(reader))).0
    })
}

/// Dispatch against a deployment's resolved Roadbed cut. The caller
/// supplies the live reader and cache, never a release path from argv.
pub fn run_with_roadbed(argv: &[String], ctx: &Context, reader: Roadbed<'_>) -> Outcome {
    run_guarded_with(argv, ctx, || {
        dispatch(argv, ctx, Some(net::Reader::Roadbed(reader))).0
    })
}

/// Measure the release already selected by the deployment. Respondent
/// assignments and overlapping parents come from that same cut, never argv.
pub fn run_with_coverage(argv: &[String], ctx: &Context, reader: CoverageRead<'_>) -> Outcome {
    run_guarded_with(argv, ctx, || {
        dispatch(argv, ctx, Some(net::Reader::Coverage(reader))).0
    })
}

/// Compare exactly the registered R-1 snapshot with the earliest eligible
/// NARN capture. The host resolves both grants and the respondent roster.
pub fn run_with_rights_parity(argv: &[String], ctx: &Context, reader: ParityRead<'_>) -> Outcome {
    run_guarded_with(argv, ctx, || {
        dispatch(argv, ctx, Some(net::Reader::Rights(reader))).0
    })
}

/// Evaluate the host's exact service request against a fresh dated
/// projection and operating register. Argv supplies no access credentials.
pub fn run_with_rights_query(argv: &[String], ctx: &Context, reader: RightsRead<'_>) -> Outcome {
    run_guarded_with(argv, ctx, || {
        dispatch(argv, ctx, Some(net::Reader::Query(reader))).0
    })
}

fn dispatch(
    argv: &[String],
    ctx: &Context,
    network: Option<net::Reader<'_>>,
) -> (Outcome, Option<frr_verbs::grammar::Input<'static>>) {
    let req = parse(argv);
    let mut out = out::Out::new(robot_mode(&req, ctx), argv);
    out.diag(DEGRADED_DIAGNOSTIC);
    let mut input = None;
    table::dispatch(&req, ctx, &mut out, &mut input, network);
    (out.finish(), input)
}

/// Run `f` under the top-level handler: a panic becomes RC-543 "internal fault" (exit 8), and an
/// exit of 1 that escaped anyway is converted the same way, so `frr` never exits 1 (PO-CAB-4).
pub fn run_guarded_with(argv: &[String], ctx: &Context, f: impl FnOnce() -> Outcome) -> Outcome {
    if cfg!(feature = "mut-panic-default-101") {
        eprintln!("MUTANT_ACTIVATED: mut-panic-default-101 (unhandled panic)");
        return f();
    }
    let robot = robot_mode(&parse(argv), ctx);
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(o) if o.exit != 1 => o,
        Ok(o) => out::internal_fault(robot, argv, "a handler returned exit 1", Some(o.stderr)),
        Err(p) => {
            let msg = p
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| p.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "panic".into());
            out::internal_fault(robot, argv, &msg, None)
        }
    }
}

/// [`run`] under the top-level handler; this is what the binary calls.
pub fn run_guarded(argv: &[String], ctx: &Context) -> Outcome {
    run_guarded_with(argv, ctx, || run(argv, ctx))
}
