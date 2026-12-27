//! BD-0164.1: the `frrd` local socket (plan §31.4 "Socket authentication" check 1, §31.5, §31.6).
//!
//! Order on every connection: accept, read the peer's credentials from the kernel
//! (`SO_PEERCRED` on Linux, `getpeereid` on macOS and the BSDs, both through asupersync's
//! [`UnixStream::peer_cred`]), compare the uid with the [`Profile`], and only then read a byte.
//! A peer outside the profile is closed before its first envelope is read, so an unregistered
//! process never reaches the session layer.
//!
//! Each admitted connection gets its own [`SessionRegion`] (`1,1,0,1,0`), narrowed from the
//! caller's [`DaemonRegion`]. Lines are NDJSON envelopes, one request id per line
//! ([`MAX_LINE_BYTES`] each). A line that does not parse against its verb's schema, or names an
//! unknown verb, is a usage error: exit 2 and no refusal code (§31.6). A `Job`-ruled verb is
//! answered at once with a job handle on its own line, and the connection keeps serving.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io;
use std::net::Shutdown;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use asupersync::io::{AsyncReadExt, AsyncWriteExt};
use asupersync::net::unix::{UnixListener, UnixStream};
use frr_core::ids::{BeliefRev, Mode, SchemaId};
use frr_core::refusal::{self, Anchor, RefusalCode, RetryClass};
use frr_runtime::region::{DaemonRegion, SessionRegion};
use frr_verbs::grammar::Input;
use frr_verbs::registry::VerbEntry;
use frr_verbs::{Envelope, JobRule, Registry, ReqId};
use serde_json::{Value, json};

/// `registries/verbs.toml`, embedded exactly as `frr` embeds it (BD-0052).
pub const VERBS_TOML: &str = include_str!("../../../registries/verbs.toml");

/// The development socket's directory mode (§31.4 check 1).
pub const DIR_MODE: u32 = 0o700;
/// The development socket's mode (§31.4 check 1).
pub const SOCKET_MODE: u32 = 0o600;
/// The socket's file name inside the runtime directory (HYPOTHESIS: the plan names none).
pub const SOCKET_NAME: &str = "frrd.sock";
/// The longest accepted envelope line, newline excluded (HYPOTHESIS: 1 MiB; §31.5 names no cap,
/// but an unbounded line would let one client exhaust the daemon's memory).
pub const MAX_LINE_BYTES: usize = 1 << 20;
/// The longest accepted request id (HYPOTHESIS).
pub const MAX_REQ_BYTES: usize = 256;

/// The parsed embedded registry (a parse failure is a build defect).
pub fn registry() -> &'static Registry {
    static R: OnceLock<Registry> = OnceLock::new();
    R.get_or_init(|| Registry::parse(VERBS_TOML).expect("embedded registries/verbs.toml parses"))
}

/// Which peers may reach the session layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    kind: ProfileKind,
    allowed: BTreeSet<u32>,
}

/// The two profile shapes of §31.4 check 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileKind {
    /// One trusted local operator: only the daemon owner's uid. Same-uid development claims cover
    /// that operator only; they never separate two agents run by one user (that is the session
    /// capability's job, BD-0164.2).
    Development,
    /// The registered peer identities of one service boundary (r4).
    Deployed,
}

impl Profile {
    /// The development profile: the daemon owner's uid and nothing else.
    pub fn development(owner_uid: u32) -> Self {
        Self {
            kind: ProfileKind::Development,
            allowed: BTreeSet::from([owner_uid]),
        }
    }

    /// A deployed profile admitting exactly `allowed`.
    pub fn deployed(allowed: impl IntoIterator<Item = u32>) -> Self {
        Self {
            kind: ProfileKind::Deployed,
            allowed: allowed.into_iter().collect(),
        }
    }

    pub fn kind(&self) -> ProfileKind {
        self.kind
    }

    /// Whether a connection from `uid` may be read at all.
    pub fn admits(&self, uid: u32) -> bool {
        self.allowed.contains(&uid)
    }
}

/// This process's effective uid, read the same way a peer's is: from the kernel, across a
/// connected socket pair, so no `unsafe` libc call is needed.
pub fn own_uid() -> io::Result<u32> {
    let (ours, _theirs) = UnixStream::pair()?;
    Ok(ours.peer_cred()?.uid)
}

/// Why the listener could not start. Every variant is fatal: `frrd` never widens a mode or
/// adopts a directory it does not own.
#[derive(Debug)]
pub enum SetupError {
    Io {
        path: PathBuf,
        source: io::Error,
    },
    NotADirectory {
        path: PathBuf,
    },
    DirOwner {
        path: PathBuf,
        uid: u32,
        owner: u32,
    },
    DirMode {
        path: PathBuf,
        mode: u32,
    },
    /// A socket wider than 0600 already sits at the path: another local user could connect.
    WideSocket {
        path: PathBuf,
        mode: u32,
    },
    /// Something already sits at the socket path. A cleanly stopped listener removes its own
    /// socket, so this is a running daemon or a crash; `frrd` never deletes it for you.
    SocketExists {
        path: PathBuf,
        mode: u32,
    },
}

impl fmt::Display for SetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::NotADirectory { path } => write!(f, "{} is not a directory", path.display()),
            Self::DirOwner { path, uid, owner } => write!(
                f,
                "{} is owned by uid {uid}, not the daemon owner {owner}",
                path.display()
            ),
            Self::DirMode { path, mode } => write!(
                f,
                "{} has mode {mode:03o}; the runtime directory must be {DIR_MODE:03o}",
                path.display()
            ),
            Self::WideSocket { path, mode } => write!(
                f,
                "{} has mode {mode:03o}, wider than {SOCKET_MODE:03o}; refusing to start",
                path.display()
            ),
            Self::SocketExists { path, mode } => write!(
                f,
                "{} already exists (mode {mode:03o}); stop the running daemon or remove a stale socket",
                path.display()
            ),
        }
    }
}

impl std::error::Error for SetupError {}

fn io_err(path: &Path, source: io::Error) -> SetupError {
    SetupError::Io {
        path: path.to_owned(),
        source,
    }
}

/// Create the per-user runtime directory at mode 0700, or check an existing one: it must be a
/// directory owned by `owner` with exactly mode 0700.
pub fn prepare_runtime_dir(dir: &Path, owner: u32) -> Result<(), SetupError> {
    match fs::symlink_metadata(dir) {
        Ok(meta) if !meta.is_dir() => {
            return Err(SetupError::NotADirectory {
                path: dir.to_owned(),
            });
        }
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            fs::DirBuilder::new()
                .recursive(true)
                .mode(DIR_MODE)
                .create(dir)
                .map_err(|e| io_err(dir, e))?;
            // The requested mode passes through the umask; set it exactly.
            fs::set_permissions(dir, fs::Permissions::from_mode(DIR_MODE))
                .map_err(|e| io_err(dir, e))?;
        }
        Err(e) => return Err(io_err(dir, e)),
    }
    let meta = fs::symlink_metadata(dir).map_err(|e| io_err(dir, e))?;
    if meta.uid() != owner {
        return Err(SetupError::DirOwner {
            path: dir.to_owned(),
            uid: meta.uid(),
            owner,
        });
    }
    let mode = meta.mode() & 0o777;
    if mode != DIR_MODE {
        return Err(SetupError::DirMode {
            path: dir.to_owned(),
            mode,
        });
    }
    Ok(())
}

fn check_socket_path(path: &Path) -> Result<(), SetupError> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_err(path, e)),
        Ok(meta) => {
            let mode = meta.mode() & 0o777;
            let path = path.to_owned();
            if mode & !SOCKET_MODE != 0 {
                Err(SetupError::WideSocket { path, mode })
            } else {
                Err(SetupError::SocketExists { path, mode })
            }
        }
    }
}

/// One framed unit of input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame {
    /// A complete line, newline removed.
    Line(Vec<u8>),
    /// A line longer than the cap. Its bytes are dropped up to the next newline, so memory stays
    /// bounded by the cap whatever the peer sends.
    Oversize,
}

/// NDJSON framing: whole lines out, a partial line waits for its newline.
#[derive(Debug)]
pub struct Framer {
    cap: usize,
    buf: Vec<u8>,
    discarding: bool,
}

impl Framer {
    pub fn new(cap: usize) -> Self {
        Self {
            cap,
            buf: Vec::new(),
            discarding: false,
        }
    }

    /// Bytes of an unfinished line held so far.
    pub fn pending(&self) -> usize {
        self.buf.len()
    }

    /// Feed `bytes`, appending every frame they complete to `out`.
    pub fn push(&mut self, mut bytes: &[u8], out: &mut Vec<Frame>) {
        while !bytes.is_empty() {
            match bytes.iter().position(|&b| b == b'\n') {
                Some(at) => {
                    let (head, rest) = bytes.split_at(at);
                    bytes = &rest[1..];
                    if self.discarding {
                        self.discarding = false;
                    } else if self.buf.len() + head.len() > self.cap {
                        self.buf.clear();
                        out.push(Frame::Oversize);
                    } else {
                        self.buf.extend_from_slice(head);
                        out.push(Frame::Line(std::mem::take(&mut self.buf)));
                    }
                }
                None => {
                    if !self.discarding {
                        if self.buf.len() + bytes.len() > self.cap {
                            self.buf.clear();
                            self.discarding = true;
                            out.push(Frame::Oversize);
                        } else {
                            self.buf.extend_from_slice(bytes);
                        }
                    }
                    bytes = &[];
                }
            }
        }
    }
}

/// A checked verb request:
/// `{"v":1,"req":"<id>","verb":"<registered name>","input":{…},"token":"<session token>"}`.
///
/// HYPOTHESIS: §31.5 fixes the reply envelope; a request carries the same `v` and `req` and the
/// verb's registered wire input, checked by the same [`Input::from_wire`] the CLI's transport uses.
/// `token` is the session token from `frr.session.hello/1` (BD-0164.2); this layer only carries it.
pub struct Request<'r> {
    pub req: String,
    pub entry: &'r VerbEntry,
    pub input: Input<'r>,
    pub token: Option<String>,
}

/// The envelope-protocol messages, which are not registry verbs (§31.4 check 2).
pub const PROTOCOL_EVENTS: [&str; 2] = ["frr.session.hello/1", "frr.session.renew/1"];

/// An envelope-protocol message: `{"v":1,"req":"<id>","event":"frr.session.hello/1","body":{…}}`.
#[derive(Debug, Clone, PartialEq)]
pub struct Protocol {
    pub req: String,
    pub event: &'static str,
    pub body: Value,
}

/// One checked line.
pub enum Line<'r> {
    Verb(Request<'r>),
    Protocol(Protocol),
}

/// The kernel-observed identity of the connection a line arrived on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Peer {
    pub uid: u32,
}

/// A usage error (§31.6): exit 2, no refusal code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Usage {
    /// The request id, when the line carried a usable one.
    pub req: Option<String>,
    pub error: &'static str,
    pub detail: String,
}

impl Usage {
    pub fn new(req: Option<String>, error: &'static str, detail: impl Into<String>) -> Self {
        Self {
            req,
            error,
            detail: detail.into(),
        }
    }
}

/// Parse a verb request; a protocol message here is a usage error.
pub fn parse_request<'r>(registry: &'r Registry, line: &[u8]) -> Result<Request<'r>, Usage> {
    match parse_line(registry, line)? {
        Line::Verb(request) => Ok(request),
        Line::Protocol(message) => Err(Usage::new(
            Some(message.req),
            "malformed",
            "expected a verb request, not a protocol message",
        )),
    }
}

/// Parse one line against `registry`. Every failure is a [`Usage`], never a refusal.
pub fn parse_line<'r>(registry: &'r Registry, line: &[u8]) -> Result<Line<'r>, Usage> {
    let value: Value = serde_json::from_slice(line)
        .map_err(|e| Usage::new(None, "malformed", format!("not a JSON envelope: {e}")))?;
    let Some(obj) = value.as_object() else {
        return Err(Usage::new(
            None,
            "malformed",
            "an envelope must be a JSON object",
        ));
    };
    let req = obj
        .get("req")
        .and_then(Value::as_str)
        .filter(|r| !r.is_empty() && r.len() <= MAX_REQ_BYTES)
        .map(str::to_owned);
    let Some(req) = req else {
        return Err(Usage::new(
            None,
            "malformed",
            format!("`req` must be a request id of 1 to {MAX_REQ_BYTES} bytes"),
        ));
    };
    if obj.get("v").and_then(Value::as_u64) != Some(1) {
        return Err(Usage::new(Some(req), "malformed", "`v` must be 1"));
    }
    if let Some(event) = obj.get("event") {
        if let Some(k) = obj
            .keys()
            .find(|k| !matches!(k.as_str(), "v" | "req" | "event" | "body"))
        {
            let detail = format!("unknown protocol field `{k}`");
            return Err(Usage::new(Some(req), "malformed", detail));
        }
        let Some(event) = PROTOCOL_EVENTS
            .into_iter()
            .find(|e| event.as_str() == Some(*e))
        else {
            let detail = format!("`{event}` is not an envelope-protocol message");
            return Err(Usage::new(Some(req), "unknown_event", detail));
        };
        let body = obj.get("body").cloned().unwrap_or_else(|| json!({}));
        if !body.is_object() {
            return Err(Usage::new(
                Some(req),
                "malformed",
                "`body` must be an object",
            ));
        }
        return Ok(Line::Protocol(Protocol { req, event, body }));
    }
    if let Some(k) = obj
        .keys()
        .find(|k| !matches!(k.as_str(), "v" | "req" | "verb" | "input" | "token"))
    {
        let detail = format!("unknown envelope field `{k}`");
        return Err(Usage::new(Some(req), "malformed", detail));
    }
    let token = match obj.get("token") {
        None => None,
        Some(Value::String(t)) if !t.is_empty() && t.len() <= MAX_REQ_BYTES => Some(t.clone()),
        Some(_) => {
            return Err(Usage::new(
                Some(req),
                "malformed",
                "`token` must be a non-empty string",
            ));
        }
    };
    let Some(verb) = obj.get("verb").and_then(Value::as_str) else {
        return Err(Usage::new(
            Some(req),
            "malformed",
            "`verb` must name a registered verb",
        ));
    };
    let Some(entry) = registry.lookup(verb) else {
        let detail = format!("`{verb}` is not a registered verb");
        return Err(Usage::new(Some(req), "unknown_verb", detail));
    };
    let input = obj.get("input").cloned().unwrap_or_else(|| json!({}));
    match Input::from_wire(entry, input) {
        Ok(input) => Ok(Line::Verb(Request {
            req,
            entry,
            input,
            token,
        })),
        Err(detail) => Err(Usage::new(Some(req), "bad_input", detail)),
    }
}

/// A long call's handle, scoped to its connection (session scoping arrives with BD-0164.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobHandle {
    pub id: String,
    pub retry_after_ms: u32,
}

/// The mode an envelope for this verb reports (its first registered mode), as `frr` does.
pub fn verb_mode(entry: &VerbEntry) -> Mode {
    entry.verb.modes.iter().next().copied().unwrap_or(Mode::Sim)
}

pub(crate) fn envelope(event: &str, req: &str, mode: Mode, data: Value, exit: u8) -> Value {
    let event = SchemaId::new(event, 1).expect("frrd event names are lowercase dotted words");
    let anchor = Anchor {
        belief_rev: BeliefRev(0),
        snapshot: None,
    };
    let mut v =
        Envelope::new(event, ReqId(req.to_owned()), mode, anchor, data).to_json(Value::clone);
    // HYPOTHESIS: a socket reply has no process exit, so it carries the §31.6 code it would have.
    v["exit"] = json!(exit);
    v
}

/// The reply to a usage error: `frr.usage`, exit 2 and no `refusal` field.
pub fn usage_reply(usage: &Usage) -> Value {
    let data = json!({"error": usage.error, "detail": usage.detail});
    envelope(
        "frr.usage",
        usage.req.as_deref().unwrap_or(""),
        Mode::Sim,
        data,
        2,
    )
}

/// The immediate reply to a `Job`-ruled call (HYPOTHESIS: event `frr.job/1`).
pub fn job_reply(req: &str, entry: &VerbEntry, handle: &JobHandle) -> Value {
    let data = json!({
        "verb": entry.verb.name.0,
        "job": handle.id,
        "retry_after_ms": handle.retry_after_ms,
    });
    envelope("frr.job", req, verb_mode(entry), data, 0)
}

/// A refusal reply with its code's exit and retry class from the compiled catalogue
/// (`registries/refusals.toml`, BD-0014). `detail` explains this instance.
pub fn refusal_reply(req: &str, event: &str, mode: Mode, code: u16, detail: &str) -> Value {
    let row = RefusalCode::from_registered(code)
        .and_then(refusal::row)
        .unwrap_or_else(|| panic!("RC-{code} is not in the compiled refusal catalogue"));
    let exit = row
        .exit
        .map(|e| e.0)
        .unwrap_or_else(|| panic!("RC-{code} has no exit in the catalogue"));
    let retry = match row.retry {
        RetryClass::Exact => json!({"kind": "exact"}),
        RetryClass::AfterRefresh => json!({"kind": "after_refresh"}),
        RetryClass::After { ms } => json!({"kind": "after", "ms": ms}),
        RetryClass::Never => json!({"kind": "never"}),
    };
    let mut v = envelope(event, req, mode, json!({"why": detail}), exit);
    v["refusal"] = json!({
        "code": format!("RC-{code}"),
        "family": format!("{:?}", row.family),
        "meaning": row.meaning,
        "exit": exit,
        "retry": retry,
        "repair": row.repair_schema,
    });
    v
}

/// Where a checked line goes next. The session handshake, admission and verb dispatch
/// (BD-0164.2–BD-0164.4) implement it.
pub trait Dispatch {
    /// Runs on every checked verb request before it is served or given a job handle. An `Err`
    /// reply answers the request instead (the session and admission checks live here).
    fn admit(&self, _peer: Peer, _request: &Request<'_>) -> Result<(), Value> {
        Ok(())
    }
    /// An inline call: the reply envelope for this request.
    fn call(&self, peer: Peer, request: &Request<'_>) -> Value;
    /// A `Job`-ruled call, already answered with `handle`; its work continues off the connection.
    fn submit(&self, peer: Peer, handle: &JobHandle, request: &Request<'_>);
    /// An envelope-protocol message. Without a session layer there is no handshake to run.
    fn protocol(&self, _peer: Peer, message: &Protocol) -> Value {
        let detail = format!("no session layer serves `{}`", message.event);
        usage_reply(&Usage::new(
            Some(message.req.clone()),
            "unknown_event",
            detail,
        ))
    }
}

/// Counters for one listener's lifetime.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    /// Connections admitted by the peer check.
    pub accepted: u64,
    /// Connections closed by the peer check, unread.
    pub rejected: u64,
    /// Frames received, including oversize lines.
    pub lines: u64,
    /// Lines handed to the envelope parser.
    pub parsed: u64,
    /// Usage replies (exit 2).
    pub usage: u64,
    /// Job handles issued.
    pub jobs: u64,
}

/// The result of one accept.
pub enum Accepted {
    Admitted(Box<Connection>),
    /// Closed before a single byte was read.
    Refused {
        uid: u32,
    },
}

/// The listening socket.
pub struct Listener {
    inner: UnixListener,
    path: PathBuf,
    profile: Profile,
}

impl Listener {
    /// Bind `path` with mode 0600 under `profile`. Fails on anything already at `path`.
    pub async fn bind(
        _daemon: &DaemonRegion,
        path: &Path,
        profile: Profile,
    ) -> Result<Self, SetupError> {
        check_socket_path(path)?;
        let inner = UnixListener::bind(path)
            .await
            .map_err(|e| io_err(path, e))?;
        fs::set_permissions(path, fs::Permissions::from_mode(SOCKET_MODE))
            .map_err(|e| io_err(path, e))?;
        Ok(Self {
            inner,
            path: path.to_owned(),
            profile,
        })
    }

    /// The development profile: runtime directory `dir` at 0700, socket `dir/frrd.sock` at 0600,
    /// and only this process's uid admitted.
    pub async fn bind_development(daemon: &DaemonRegion, dir: &Path) -> Result<Self, SetupError> {
        let owner = own_uid().map_err(|e| io_err(dir, e))?;
        prepare_runtime_dir(dir, owner)?;
        Self::bind(daemon, &dir.join(SOCKET_NAME), Profile::development(owner)).await
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// Accept one connection and run the peer check on it before reading anything.
    pub async fn accept(&self, daemon: &DaemonRegion, stats: &mut Stats) -> io::Result<Accepted> {
        let (mut stream, _addr) = self.inner.accept().await?;
        let uid = stream.peer_cred()?.uid;
        if !self.profile.admits(uid) {
            if cfg!(feature = "mut-socket-parse-then-check") {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-socket-parse-then-check (a refused peer's first envelope was parsed)"
                );
                let mut buf = vec![0_u8; 8192];
                if let Ok(n) = stream.read(&mut buf).await
                    && n > 0
                {
                    stats.lines += 1;
                    let _ = parse_line(registry(), buf[..n].trim_ascii());
                    stats.parsed += 1;
                }
            }
            stats.rejected += 1;
            // Dropping the stream closes it either way; shutdown makes the close explicit.
            let _ = stream.shutdown(Shutdown::Both);
            return Ok(Accepted::Refused { uid });
        }
        let session = SessionRegion::new(daemon.cx())
            .map_err(|e| io::Error::other(format!("session region: {e:?}")))?;
        stats.accepted += 1;
        Ok(Accepted::Admitted(Box::new(Connection {
            stream,
            peer_uid: uid,
            session,
            framer: Framer::new(MAX_LINE_BYTES),
            next_job: 0,
        })))
    }
}

/// One admitted connection inside its own session region.
pub struct Connection {
    stream: UnixStream,
    peer_uid: u32,
    session: SessionRegion,
    framer: Framer,
    next_job: u64,
}

impl Connection {
    pub fn peer_uid(&self) -> u32 {
        self.peer_uid
    }

    pub fn session(&self) -> &SessionRegion {
        &self.session
    }

    /// Serve request lines until the peer closes its side. Each reply is one line, written in
    /// request order.
    pub async fn serve(
        &mut self,
        registry: &Registry,
        dispatch: &dyn Dispatch,
        stats: &mut Stats,
    ) -> io::Result<()> {
        let mut buf = vec![0_u8; 8192];
        let mut frames = Vec::new();
        loop {
            let n = self.stream.read(&mut buf).await?;
            if n == 0 {
                return Ok(());
            }
            self.framer.push(&buf[..n], &mut frames);
            let replies: Vec<Value> = frames
                .drain(..)
                .filter_map(|frame| self.answer(registry, dispatch, frame, stats))
                .collect();
            for reply in replies {
                let mut line = reply.to_string();
                line.push('\n');
                self.stream.write_all(line.as_bytes()).await?;
            }
            self.stream.flush().await?;
        }
    }

    fn answer(
        &mut self,
        registry: &Registry,
        dispatch: &dyn Dispatch,
        frame: Frame,
        stats: &mut Stats,
    ) -> Option<Value> {
        stats.lines += 1;
        let line = match frame {
            Frame::Oversize => {
                stats.usage += 1;
                let detail = format!("line longer than {MAX_LINE_BYTES} bytes");
                return Some(usage_reply(&Usage::new(None, "malformed", detail)));
            }
            // A blank line carries no request id and asks for nothing.
            Frame::Line(line) if line.iter().all(u8::is_ascii_whitespace) => return None,
            Frame::Line(line) => line,
        };
        stats.parsed += 1;
        let peer = Peer { uid: self.peer_uid };
        let request = match parse_line(registry, &line) {
            Ok(Line::Verb(request)) => request,
            Ok(Line::Protocol(message)) => return Some(dispatch.protocol(peer, &message)),
            Err(usage) => {
                stats.usage += 1;
                return Some(usage_reply(&usage));
            }
        };
        if let Err(reply) = dispatch.admit(peer, &request) {
            return Some(reply);
        }
        Some(match request.entry.verb.job {
            JobRule::Inline => dispatch.call(peer, &request),
            JobRule::Job { retry_after_ms } => {
                self.next_job += 1;
                let handle = JobHandle {
                    id: format!("job:{}", self.next_job),
                    retry_after_ms,
                };
                dispatch.submit(peer, &handle, &request);
                stats.jobs += 1;
                job_reply(&request.req, request.entry, &handle)
            }
        })
    }
}

#[cfg(test)]
mod tests;
