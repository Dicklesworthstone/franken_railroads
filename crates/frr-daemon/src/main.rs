//! `frrd`, the Ballast daemon process (BD-0164), in the development profile.
//!
//! `frrd --runtime-dir <dir> --state-dir <dir> --compartment <name>... [--principal <n>]
//! [--entitle <principal>:<compartment>]... [--token-ttl-ms <ms>]` binds
//! `frrd.sock` in the runtime directory (0700, socket 0600). It keeps the session journal and
//! the idempotency ledger in the state directory, so sessions and dispositions survive a restart,
//! and it serves one connection at a time until it is killed. `--token-ttl-ms` shortens a token's
//! life below §31.4's 24 h; it never lengthens it.
//!
//! A session opens with a development hello naming one of the compartments. In each of them the
//! owner's one principal holds every capability the registry names (HYPOTHESIS: the plan fixes no
//! development entitlement). `--entitle` gives another principal the same capabilities in one
//! compartment; such a principal opens a session only with a grant its launcher provisioned in the
//! session journal. Requests pass the token check and admission; `op.status` is then
//! answered from the ledger, and every other verb is refused with RC-333 until gym serving
//! (BD-0164.4) is wired. The deployed profile waits on a grant-provisioning launcher.

use std::collections::BTreeSet;
use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use asupersync::Budget;
use asupersync::runtime::RuntimeBuilder;
use frr_core::digest::Digest;
use frr_core::ids::{CellId, PrincipalId};
use frr_daemon::admit::Admission;
use frr_daemon::opstatus::{Ledger, OP_STATUS};
use frr_daemon::session::{Gate, Principals, Sessions, TOKEN_TTL_MS};
use frr_daemon::socket::{
    Accepted, Dispatch, JobHandle, Listener, Peer, ProfileKind, Request, Stats, own_uid,
    refusal_reply, registry, verb_mode,
};
use frr_runtime::admission::AdmissionConfig;
use frr_runtime::region::DaemonRegion;
use frr_store::memory::MemoryStore;
use serde_json::Value;

const USAGE: &str = "usage: frrd --runtime-dir <dir> --state-dir <dir> --compartment <name> \
                     [--compartment <name>]... [--principal <n>] [--entitle <principal>:<compartment>]... \
                     [--token-ttl-ms <ms>]";
/// The session journal, in the state directory.
pub const SESSIONS_JOURNAL: &str = "sessions.journal";
/// The idempotency ledger, in the state directory.
pub const LEDGER_JOURNAL: &str = "idem.journal";
const EXIT_USAGE: u8 = 2;
const EXIT_IO: u8 = 5;
/// RC-333: the verb's surface is closed pending a prerequisite.
const RC_SURFACE_CLOSED: u16 = 333;

#[derive(Debug)]
struct Args {
    runtime_dir: PathBuf,
    state_dir: PathBuf,
    compartments: Vec<String>,
    principal: PrincipalId,
    token_ttl_ms: u64,
    entitlements: Vec<(PrincipalId, String)>,
}

fn parse(argv: &[String]) -> Result<Args, String> {
    let mut runtime_dir = None;
    let mut state_dir = None;
    let mut compartments = Vec::new();
    let mut principal = PrincipalId::new(1);
    let mut token_ttl_ms = TOKEN_TTL_MS;
    let mut entitlements = Vec::new();
    let mut it = argv.iter();
    while let Some(flag) = it.next() {
        let mut value = || {
            it.next()
                .cloned()
                .ok_or_else(|| format!("`{flag}` needs a value"))
        };
        match flag.as_str() {
            "--runtime-dir" => runtime_dir = Some(PathBuf::from(value()?)),
            "--state-dir" => state_dir = Some(PathBuf::from(value()?)),
            "--compartment" => compartments.push(value()?),
            "--principal" => {
                let n = value()?;
                let n = n
                    .parse()
                    .map_err(|_| format!("`--principal` takes a number, not `{n}`"))?;
                principal = PrincipalId::new(n);
            }
            "--entitle" => {
                let v = value()?;
                let scope = v.split_once(':').and_then(|(p, c)| {
                    let p = p.parse::<u32>().ok()?;
                    (!c.is_empty()).then(|| (PrincipalId::new(p), c.to_owned()))
                });
                let scope = scope.ok_or_else(|| {
                    format!("`--entitle` takes <principal>:<compartment>, not `{v}`")
                })?;
                entitlements.push(scope);
            }
            "--token-ttl-ms" => {
                let n = value()?;
                token_ttl_ms = n
                    .parse::<u64>()
                    .ok()
                    .filter(|ms| (1..=TOKEN_TTL_MS).contains(ms))
                    .ok_or_else(|| {
                        format!(
                            "`--token-ttl-ms` takes 1 to {TOKEN_TTL_MS} milliseconds, not `{n}`"
                        )
                    })?;
            }
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    let runtime_dir = runtime_dir.ok_or("`--runtime-dir` is required")?;
    let state_dir = state_dir.ok_or("`--state-dir` is required")?;
    if compartments.is_empty() {
        return Err("name at least one `--compartment`".into());
    }
    Ok(Args {
        runtime_dir,
        state_dir,
        compartments,
        principal,
        token_ttl_ms,
        entitlements,
    })
}

/// Every verb but `op.status` is refused, after the token check and admission, until gym serving
/// (BD-0164.4) is wired.
struct Closed;

impl Closed {
    fn refusal(request: &Request<'_>) -> Value {
        let why = format!(
            "`{}` is not served by this frrd: verb dispatch into the gym (BD-0164.4) is not wired",
            request.entry.verb.name.0
        );
        let mode = verb_mode(request.entry);
        refusal_reply(&request.req, "frr.refusal", mode, RC_SURFACE_CLOSED, &why)
    }
}

impl Dispatch for Closed {
    fn admit(&self, _peer: Peer, request: &Request<'_>) -> Result<(), Value> {
        if request.entry.verb.name.0 == OP_STATUS {
            Ok(())
        } else {
            Err(Self::refusal(request))
        }
    }

    /// Reached only by `op.status` without a ledger, which `frrd` always installs.
    fn call(&self, _peer: Peer, request: &Request<'_>) -> Value {
        Self::refusal(request)
    }

    /// Never reached: `admit` refuses every verb that could run as a job.
    fn submit(&self, _peer: Peer, _handle: &JobHandle, _request: &Request<'_>) {}
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

fn gate(args: &Args, owner: u32) -> Result<Gate<Closed>, String> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&args.state_dir)
        .map_err(|e| format!("{}: {e}", args.state_dir.display()))?;
    let journal = args.state_dir.join(SESSIONS_JOURNAL);
    let sessions = if cfg!(feature = "mut-frrd-memory-sessions") {
        eprintln!("MUTANT_ACTIVATED: mut-frrd-memory-sessions (the session table kept in memory)");
        Sessions::in_memory(ProfileKind::Development, args.token_ttl_ms)
    } else {
        Sessions::open(ProfileKind::Development, args.token_ttl_ms, &journal)
            .map_err(|e| format!("{}: {e}", journal.display()))?
    };
    let sessions = sessions.with_development_principal(owner, args.principal);
    let path = args.state_dir.join(LEDGER_JOURNAL);
    let ledger = Ledger::open(&path, registry()).map_err(|e| format!("{}: {e}", path.display()))?;
    let caps: BTreeSet<String> = registry()
        .verbs
        .iter()
        .flat_map(|entry| entry.verb.caps.0.iter().cloned())
        .collect();
    let mut principals = Principals::default();
    for compartment in &args.compartments {
        principals.entitle(args.principal, compartment, caps.iter().cloned());
    }
    for (principal, compartment) in &args.entitlements {
        principals.entitle(*principal, compartment, caps.iter().cloned());
    }
    // HYPOTHESIS: admission keeps its reservations in memory until the durable store is wired.
    let cell = CellId::from_digest(Digest::hash(b"frrd-admission-ledger"));
    let admission = Admission::new(
        AdmissionConfig::reference_default(),
        cell,
        MemoryStore::new(),
    )
    .map_err(|e| format!("admission: {e:?}"))?;
    Ok(Gate::new(sessions, principals, Closed, now_ms)
        .with_admission(admission)
        .with_ledger(ledger))
}

async fn serve(daemon: &DaemonRegion, dir: &Path, gate: &Gate<Closed>) -> Result<(), String> {
    let listener = Listener::bind_development(daemon, dir)
        .await
        .map_err(|e| e.to_string())?;
    eprintln!(
        "frrd: serving {} (development profile)",
        listener.path().display()
    );
    let mut stats = Stats::default();
    loop {
        match listener.accept(daemon, &mut stats).await {
            Ok(Accepted::Admitted(mut conn)) => {
                if let Err(e) = conn.serve(registry(), gate, &mut stats).await {
                    eprintln!("frrd: connection from uid {}: {e}", conn.peer_uid());
                }
            }
            Ok(Accepted::Refused { uid }) => eprintln!("frrd: refused a peer with uid {uid}"),
            Err(e) => eprintln!("frrd: accept: {e}"),
        }
    }
}

fn run(args: &Args) -> Result<(), String> {
    let owner = own_uid().map_err(|e| format!("own uid: {e}"))?;
    let gate = gate(args, owner)?;
    let rt = RuntimeBuilder::current_thread()
        .blocking_threads(1, 1)
        .build()
        .map_err(|e| format!("runtime: {e:?}"))?;
    let daemon = DaemonRegion::new(&rt.handle().request_cx_with_budget(Budget::INFINITE))
        .map_err(|e| format!("daemon region: {e:?}"))?;
    rt.block_on(serve(&daemon, &args.runtime_dir, &gate))
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let args = match parse(&argv) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("frrd: {e}\n{USAGE}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("frrd: {e}");
            ExitCode::from(EXIT_IO)
        }
    }
}
