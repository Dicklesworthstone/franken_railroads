//! `frr`, the robot-first Cab binary at M0 (BD-0053; plan §31.4, §31.5, §31.8, §31.9).
//!
//! Every command is generated from the `frr-verbs` registry (BD-0052), embedded at build time, and
//! answers with exactly one envelope: NDJSON in robot mode (the default when stdout is not a
//! terminal; `--robot`/`--json` or `FRR_ROBOT=0|1` override), or a human rendering of the same data
//! with the same `data_digest`. stdout carries only that; diagnostics go to stderr.
//!
//! M0 has no `frrd` (BD-0164): every envelope carries the `degraded.read_only` warning, a mutating
//! verb is refused with RC-612, and the release-only paths (`release.*`, `authority.mint`,
//! `delegation.*`) are refused with RC-312, never reported as unknown. Exit codes come only from
//! the compiled refusal catalogue (`registries/refusals.toml`, BD-0014); usage errors exit 2 with no
//! refusal code. [`run_guarded`] turns a panic into RC-543 (exit 8), so no path exits 1.
#![forbid(unsafe_code)]

pub mod doctor;
pub mod journal;
pub mod meta;
mod out;
mod table;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;

pub use out::{Outcome, data_digest};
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

/// A parsed command line: leading words, global flags and verb flags.
#[derive(Debug, Clone, Default)]
pub(crate) struct Req {
    pub words: Vec<String>,
    pub robot_flag: bool,
    pub help: bool,
    pub version: bool,
    pub max_tokens: Option<u32>,
    pub cluster: Option<String>,
    pub section: Option<String>,
    /// `--key`: the client-supplied idempotency key (checked before anything is sent).
    pub key: Option<String>,
    pub bad_flag: Option<String>,
}

fn parse(argv: &[String]) -> Req {
    let mut r = Req::default();
    let mut i = 0;
    while i < argv.len() {
        let a = argv[i].as_str();
        let value = argv.get(i + 1).filter(|v| !v.starts_with("--")).cloned();
        match a {
            "--robot" | "--json" => r.robot_flag = true,
            "--help" | "-h" => r.help = true,
            "--version" => r.version = true,
            "--max-tokens" | "--cluster" | "--section" => {
                let Some(v) = value else {
                    r.bad_flag = Some(format!("{a} needs a value"));
                    i += 1;
                    continue;
                };
                match a {
                    "--max-tokens" => match v.parse() {
                        Ok(n) => r.max_tokens = Some(n),
                        Err(_) => r.bad_flag = Some(format!("--max-tokens `{v}` is not a count")),
                    },
                    "--cluster" => r.cluster = Some(v),
                    _ => r.section = Some(v),
                }
                i += 2;
                continue;
            }
            "--key" => {
                r.key = Some(argv.get(i + 1).cloned().unwrap_or_default());
                i += 2;
                continue;
            }
            _ if a.starts_with("--") => {
                // A verb flag: it takes the next token as its value unless that is another flag.
                i += if value.is_some() { 2 } else { 1 };
                continue;
            }
            _ => r.words.push(a.to_owned()),
        }
        i += 1;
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
    let req = parse(argv);
    let mut out = out::Out::new(robot_mode(&req, ctx), argv);
    out.diag(DEGRADED_DIAGNOSTIC);
    table::dispatch(&req, ctx, &mut out);
    out.finish()
}

/// Run `f` under the top-level handler: a panic becomes RC-543 "internal fault" (exit 8), and an
/// exit of 1 that escaped anyway is converted the same way, so `frr` never exits 1 (PO-CAB-4).
pub fn run_guarded_with(argv: &[String], ctx: &Context, f: impl FnOnce() -> Outcome) -> Outcome {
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
