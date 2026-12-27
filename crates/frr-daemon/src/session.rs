//! BD-0164.2: the session handshake (plan §31.4 "Socket authentication" check 2).
//!
//! The peer check (BD-0164.1) says which uid is on the line, never which principal. A trusted
//! launcher provisions a short-lived, single-use bootstrap grant bound to that uid, a principal, a
//! compartment, a profile and a capability set, and hands it to the client through an inherited
//! descriptor named by `FRR_BOOTSTRAP_FD`. The client's first line is `frr.session.hello/1`: it
//! consumes the grant, may narrow it, and names the protocol versions it speaks. `frrd` answers with
//! an opaque token bound to the session's scope. Every later verb request presents that token, and
//! [`Gate`] checks it before the inner dispatcher sees the request.
//!
//! Refusals: a missing or expired token is RC-313 with a bootstrap intent; a consumed grant, a
//! foreign token, a request outside the grant's scope or a withdrawn entitlement is RC-302; no
//! common protocol version is RC-611; a session-store failure is RC-613. A refused hello or renew
//! changes nothing.
//!
//! The table is durable in an append-only journal of checksummed lines. A hello writes the grant's
//! consumption and the new session as one line, so a crash leaves both or neither. The journal holds
//! token and grant digests only, never their bytes.

use std::cell::{RefCell, RefMut};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use frr_core::digest::Digest;
use frr_core::ids::{Mode, PrincipalId};
use frr_runtime::admission::SessionSurface;
use frr_runtime::launch::{BootstrapLauncher, GrantChannel};
use serde_json::{Value, json};

use crate::admit::Admit;
use crate::opstatus::{self, Ledger, OP_STATUS};
use crate::socket::{
    Dispatch, JobHandle, Peer, ProfileKind, Protocol, Request, Usage, envelope, refusal_reply,
    usage_reply, verb_mode,
};

/// The protocol versions this `frrd` speaks.
pub const PROTOCOL_VERSIONS: [u64; 1] = [1];
/// TARGET (§31.4): a session token lives 24 h unless renewed.
pub const TOKEN_TTL_MS: u64 = 24 * 60 * 60 * 1000;
/// The environment variable naming the inherited grant descriptor. It never holds the grant.
pub const BOOTSTRAP_FD_VAR: &str = GrantChannel::InheritedFd.variable();
/// Every grant starts with this, so a launch check can find one wherever it leaked.
pub const GRANT_PREFIX: &str = "frrg1.";
const TOKEN_PREFIX: &str = "frrt1.";

/// 32 bytes from the OS, hex-encoded behind `prefix`.
fn secret(prefix: &str) -> io::Result<String> {
    let mut bytes = [0u8; 32];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(format!("{prefix}{}", Digest::from_bytes(bytes)))
}

/// The principal registry: who is entitled now to act in which compartment with which capabilities,
/// and which compartment owns each world (HYPOTHESIS: one compartment per world).
#[derive(Debug, Clone, Default)]
pub struct Principals {
    entitled: BTreeMap<(PrincipalId, String), BTreeSet<String>>,
    worlds: BTreeMap<String, String>,
}

impl Principals {
    pub fn entitle<S: Into<String>>(
        &mut self,
        principal: PrincipalId,
        compartment: &str,
        caps: impl IntoIterator<Item = S>,
    ) {
        let caps: BTreeSet<String> = caps.into_iter().map(Into::into).collect();
        self.entitled
            .insert((principal, compartment.to_owned()), caps);
    }

    /// Withdraw every entitlement `principal` holds.
    pub fn withdraw(&mut self, principal: PrincipalId) {
        self.entitled.retain(|(p, _), _| *p != principal);
    }

    pub fn assign_world(&mut self, world: &str, compartment: &str) {
        self.worlds.insert(world.to_owned(), compartment.to_owned());
    }

    pub fn caps(&self, principal: PrincipalId, compartment: &str) -> Option<&BTreeSet<String>> {
        self.entitled.get(&(principal, compartment.to_owned()))
    }

    pub fn compartment_of(&self, world: &str) -> Option<&str> {
        self.worlds.get(world).map(String::as_str)
    }
}

/// What a bootstrap grant is bound to (§31.4 check 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    pub peer_uid: u32,
    pub principal: PrincipalId,
    pub compartment: String,
    pub profile: ProfileKind,
    pub caps: BTreeSet<String>,
    pub expires_ms: u64,
}

/// One session as the journal keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRecord {
    pub id: String,
    pub peer_uid: u32,
    pub principal: PrincipalId,
    pub compartment: String,
    pub caps: BTreeSet<String>,
    /// The protocol version hello selected.
    pub v: u64,
    /// The client surface hello named (`cli` when it named none). Admission quotas key on the
    /// principal, so a second surface does not multiply them.
    pub surface: SessionSurface,
    pub token_digest: Digest,
    pub expires_ms: u64,
}

/// A session opened or renewed: its record and the token, which only the client keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    pub session: SessionRecord,
    pub token: String,
}

/// Why a handshake or a token check did not admit.
#[derive(Debug)]
pub enum Failure {
    /// A malformed body: exit 2, no refusal code.
    Usage(String),
    Refused {
        code: u16,
        why: String,
    },
    /// The journal could not be written (RC-613).
    Store(io::Error),
}

impl Failure {
    pub(crate) fn refused(code: u16, why: impl Into<String>) -> Self {
        Self::Refused {
            code,
            why: why.into(),
        }
    }

    /// The refusal code, if this is a refusal.
    pub fn code(&self) -> Option<u16> {
        match self {
            Self::Usage(_) => None,
            Self::Refused { code, .. } => Some(*code),
            Self::Store(_) => Some(613),
        }
    }

    /// The reply envelope for this failure.
    pub fn reply(&self, req: &str, mode: Mode) -> Value {
        match self {
            Self::Usage(detail) => usage_reply(&Usage::new(
                Some(req.to_owned()),
                "bad_input",
                detail.clone(),
            )),
            Self::Refused { code, why } => {
                let mut v = refusal_reply(req, "frr.refusal", mode, *code, why);
                if *code == 313 {
                    // §31.4: one renew-or-bootstrap intent. HYPOTHESIS: a protocol intent names
                    // its events where a verb intent names a verb.
                    v["next_actions"] = json!([{
                        "intent": "renew_or_bootstrap",
                        "events": ["frr.session.renew/1", "frr.session.hello/1"],
                        "why": "renew while the token is current; after expiry a new bootstrap \
                                grant, or in the development profile a hello naming the \
                                compartment, opens a new session",
                    }]);
                }
                v
            }
            Self::Store(e) => {
                let why = format!("session store: {e}");
                refusal_reply(req, "frr.refusal", mode, 613, &why)
            }
        }
    }
}

/// The durable session journal: one record per line, `<blake3 hex of the json> <json>\n`.
#[derive(Debug)]
pub struct Journal {
    file: File,
    path: PathBuf,
}

impl Journal {
    /// Open or create the journal (mode 0600). Returns every intact record in order and cuts a
    /// torn tail, which only a crash mid-append leaves.
    pub fn open(path: &Path) -> io::Result<(Self, Vec<Value>)> {
        let mut file = OpenOptions::new()
            .read(true)
            .append(true)
            .create(true)
            .mode(0o600)
            .open(path)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let mut records = Vec::new();
        let mut good = 0;
        for line in bytes.split_inclusive(|b| *b == b'\n') {
            let Some(record) = decode_line(line) else {
                break;
            };
            records.push(record);
            good += line.len();
        }
        if good < bytes.len() {
            file.set_len(good as u64)?;
        }
        let path = path.to_owned();
        Ok((Self { file, path }, records))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn append(&mut self, record: &Value) -> io::Result<()> {
        let body = serde_json::to_string(record).map_err(io::Error::other)?;
        let line = format!("{} {body}\n", Digest::hash(body.as_bytes()));
        self.file.write_all(line.as_bytes())?;
        self.file.sync_data()
    }
}

fn decode_line(line: &[u8]) -> Option<Value> {
    let text = std::str::from_utf8(line.strip_suffix(b"\n")?).ok()?;
    let (sum, body) = text.split_once(' ')?;
    if sum != Digest::hash(body.as_bytes()).to_string() {
        return None;
    }
    serde_json::from_str(body).ok()
}

/// The session table, durable when it was opened on a [`Journal`].
#[derive(Debug)]
pub struct Sessions {
    profile: ProfileKind,
    ttl_ms: u64,
    journal: Option<Journal>,
    grants: BTreeMap<Digest, Grant>,
    consumed: BTreeSet<Digest>,
    sessions: BTreeMap<String, SessionRecord>,
    by_token: BTreeMap<Digest, String>,
    last: u64,
    development: Option<(u32, PrincipalId)>,
}

impl Sessions {
    /// A table that does not survive a restart (tests and throwaway daemons).
    pub fn in_memory(profile: ProfileKind, ttl_ms: u64) -> Self {
        Self {
            profile,
            ttl_ms,
            journal: None,
            grants: BTreeMap::new(),
            consumed: BTreeSet::new(),
            sessions: BTreeMap::new(),
            by_token: BTreeMap::new(),
            last: 0,
            development: None,
        }
    }

    /// The table replayed from the journal at `path`.
    pub fn open(profile: ProfileKind, ttl_ms: u64, path: &Path) -> io::Result<Self> {
        let (journal, records) = Journal::open(path)?;
        let mut sessions = Self::in_memory(profile, ttl_ms);
        for record in &records {
            sessions.replay(record).map_err(|e| {
                let detail = format!("{}: {e}", path.display());
                io::Error::new(io::ErrorKind::InvalidData, detail)
            })?;
        }
        sessions.journal = Some(journal);
        Ok(sessions)
    }

    /// The development profile may open its one registered principal's session from the
    /// authenticated uid alone, with a hello that carries no grant (§31.4 check 2).
    pub fn with_development_principal(mut self, uid: u32, principal: PrincipalId) -> Self {
        assert_eq!(
            self.profile,
            ProfileKind::Development,
            "only the development profile opens a session without a grant"
        );
        self.development = Some((uid, principal));
        self
    }

    pub fn session(&self, id: &str) -> Option<&SessionRecord> {
        self.sessions.get(id)
    }

    pub fn records(&self) -> impl Iterator<Item = &SessionRecord> {
        self.sessions.values()
    }

    /// Whether the grant `secret` has opened a session.
    pub fn is_consumed(&self, secret: &str) -> bool {
        self.consumed.contains(&Digest::hash(secret.as_bytes()))
    }

    /// The launcher's side: record `grant` and return the secret it passes to the client.
    pub fn provision(&mut self, grant: Grant) -> io::Result<String> {
        let secret = secret(GRANT_PREFIX)?;
        let digest = Digest::hash(secret.as_bytes());
        if let Some(journal) = &mut self.journal {
            journal.append(&grant_json(&digest, &grant))?;
        }
        self.grants.insert(digest, grant);
        Ok(secret)
    }

    /// [`Self::provision`] for `launcher`: the grant stops being presentable `grant_ttl_ms` after
    /// `now_ms`, whatever expiry the caller set. Its secret travels only by the launcher's channel.
    pub fn provision_by(
        &mut self,
        launcher: &BootstrapLauncher,
        now_ms: u64,
        mut grant: Grant,
    ) -> io::Result<String> {
        grant.expires_ms = launcher.grant_expires_ms(now_ms);
        self.provision(grant)
    }

    /// `frr.session.hello/1`. The body names `versions` and either a `grant` or, in the development
    /// profile, a `compartment`; it may narrow `principal`, `compartment` and `caps`.
    pub fn hello(
        &mut self,
        principals: &Principals,
        peer: Peer,
        body: &Value,
        now_ms: u64,
    ) -> Result<Opened, Failure> {
        let v = common_version(body)?;
        let surface = match body.get("surface") {
            None => SessionSurface::Cli,
            Some(name) => name.as_str().and_then(surface_from).ok_or_else(|| {
                Failure::Usage("`surface` is one of `cli`, `tui` or `mcp`".into())
            })?,
        };
        let presented = match body.get("grant") {
            None => None,
            Some(Value::String(g)) => Some(g.as_str()),
            Some(_) => return Err(Failure::Usage("`grant` must be a string".into())),
        };
        let (mut grant, consume) = match presented {
            Some(secret) => {
                let digest = Digest::hash(secret.as_bytes());
                let Some(grant) = self.grants.get(&digest) else {
                    return Err(Failure::refused(302, "not a grant this daemon provisioned"));
                };
                if self.consumed.contains(&digest) {
                    return Err(Failure::refused(302, "the grant was already consumed"));
                }
                if now_ms >= grant.expires_ms {
                    return Err(Failure::refused(302, "the grant expired before hello"));
                }
                if grant.peer_uid != peer.uid {
                    let why = "the grant is bound to another peer identity";
                    return Err(Failure::refused(302, why));
                }
                if grant.profile != self.profile {
                    return Err(Failure::refused(302, "the grant names another profile"));
                }
                (grant.clone(), Some(digest))
            }
            None => (
                self.development_grant(principals, peer, body, now_ms)?,
                None,
            ),
        };
        // One mutation under two IDs: BD-0164.2's unit kill and BD-0164's frrd kill.
        let uid_principal = if cfg!(feature = "mut-hello-uid-principal") {
            Some("mut-hello-uid-principal")
        } else if cfg!(feature = "mut-frrd-uid-principal") {
            Some("mut-frrd-uid-principal")
        } else {
            None
        };
        if let Some(id) = uid_principal {
            eprintln!("MUTANT_ACTIVATED: {id} (principal selected from the uid)");
            let first = self
                .grants
                .values()
                .filter(|g| g.peer_uid == peer.uid)
                .min_by_key(|g| g.principal);
            if let Some(first) = first {
                grant.principal = first.principal;
                grant.compartment = first.compartment.clone();
            }
        }
        let caps = narrowed(&grant, body)?;
        match principals.caps(grant.principal, &grant.compartment) {
            Some(entitled) if caps.is_subset(entitled) => {}
            _ => {
                let why = "the principal's current entitlement does not cover the requested scope";
                return Err(Failure::refused(302, why));
            }
        }
        let token = secret(TOKEN_PREFIX).map_err(Failure::Store)?;
        let record = SessionRecord {
            id: format!("s:{}", self.last + 1),
            peer_uid: peer.uid,
            principal: grant.principal,
            compartment: grant.compartment,
            caps,
            v,
            surface,
            token_digest: Digest::hash(token.as_bytes()),
            expires_ms: now_ms.saturating_add(self.ttl_ms),
        };
        let mut line = json!({"t": "open", "session": session_json(&record)});
        if let Some(digest) = consume {
            line["consume"] = json!(digest.to_string());
        }
        self.write(&line)?;
        if let Some(digest) = consume {
            self.consumed.insert(digest);
        }
        self.put(record.clone());
        Ok(Opened {
            session: record,
            token,
        })
    }

    /// `frr.session.renew/1`: a new token for the same session while the old one is current and
    /// the entitlement holds.
    pub fn renew(
        &mut self,
        principals: &Principals,
        peer: Peer,
        body: &Value,
        now_ms: u64,
    ) -> Result<Opened, Failure> {
        let Some(token) = body.get("token").and_then(Value::as_str) else {
            return Err(Failure::Usage(
                "a renew presents its current `token`".into(),
            ));
        };
        let session = self.lookup(peer, token)?;
        if now_ms >= session.expires_ms {
            let why = "the session token expired; a new grant opens a new session";
            return Err(Failure::refused(313, why));
        }
        match principals.caps(session.principal, &session.compartment) {
            Some(entitled) if session.caps.is_subset(entitled) => {}
            _ => {
                let why = "the principal's entitlement was withdrawn";
                return Err(Failure::refused(302, why));
            }
        }
        let mut record = session.clone();
        let token = secret(TOKEN_PREFIX).map_err(Failure::Store)?;
        record.token_digest = Digest::hash(token.as_bytes());
        record.expires_ms = now_ms.saturating_add(self.ttl_ms);
        self.write(&json!({"t": "renew", "session": session_json(&record)}))?;
        self.put(record.clone());
        Ok(Opened {
            session: record,
            token,
        })
    }

    /// Check a verb request's token against its bound scope: the peer, expiry, the current
    /// entitlement, the verb's capabilities and the compartment of any world it names.
    pub fn admit(
        &self,
        principals: &Principals,
        peer: Peer,
        request: &Request<'_>,
        now_ms: u64,
    ) -> Result<&SessionRecord, Failure> {
        let Some(token) = request.token.as_deref() else {
            let why = "no session token; open a session with frr.session.hello/1";
            return Err(Failure::refused(313, why));
        };
        let session = self.lookup(peer, token)?;
        if now_ms >= session.expires_ms {
            if cfg!(feature = "mut-frrd-expiry-as-302") {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-frrd-expiry-as-302 (an expired token refused as a breach)"
                );
                return Err(Failure::refused(302, "the session token expired"));
            }
            return Err(Failure::refused(313, "the session token expired"));
        }
        let Some(entitled) = principals.caps(session.principal, &session.compartment) else {
            return Err(Failure::refused(
                302,
                "the principal's entitlement was withdrawn",
            ));
        };
        let verb = &request.entry.verb;
        for cap in &verb.caps.0 {
            if !session.caps.contains(cap) || !entitled.contains(cap) {
                let why = format!("`{}` needs `{cap}`, outside the session", verb.name.0);
                return Err(Failure::refused(302, why));
            }
        }
        let world = request.input.fields().get("world").and_then(Value::as_str);
        if let Some(world) = world
            && principals.compartment_of(world) != Some(session.compartment.as_str())
        {
            let why = format!(
                "world `{world}` is outside compartment `{}`",
                session.compartment
            );
            return Err(Failure::refused(302, why));
        }
        Ok(session)
    }

    fn lookup(&self, peer: Peer, token: &str) -> Result<&SessionRecord, Failure> {
        let digest = Digest::hash(token.as_bytes());
        let found = self
            .by_token
            .get(&digest)
            .and_then(|id| self.sessions.get(id));
        let Some(session) = found else {
            // HYPOTHESIS: records outlive their tokens' expiry, so an unknown token was never
            // issued here (or was replaced by a renew) and is not an honest expiry.
            return Err(Failure::refused(302, "not a current session token"));
        };
        if session.peer_uid != peer.uid {
            let why = "the token belongs to another peer identity";
            return Err(Failure::refused(302, why));
        }
        Ok(session)
    }

    fn development_grant(
        &self,
        principals: &Principals,
        peer: Peer,
        body: &Value,
        now_ms: u64,
    ) -> Result<Grant, Failure> {
        let Some((uid, principal)) = self.development else {
            return Err(Failure::refused(302, "no bootstrap grant presented"));
        };
        if uid != peer.uid {
            let why = "the development principal belongs to another uid";
            return Err(Failure::refused(302, why));
        }
        let Some(compartment) = body.get("compartment").and_then(Value::as_str) else {
            let detail = "a development hello names its `compartment`";
            return Err(Failure::Usage(detail.into()));
        };
        let caps = principals
            .caps(principal, compartment)
            .cloned()
            .unwrap_or_default();
        Ok(Grant {
            peer_uid: uid,
            principal,
            compartment: compartment.to_owned(),
            profile: ProfileKind::Development,
            caps,
            expires_ms: now_ms.saturating_add(1),
        })
    }

    fn write(&mut self, line: &Value) -> Result<(), Failure> {
        match &mut self.journal {
            Some(journal) => journal.append(line).map_err(Failure::Store),
            None => Ok(()),
        }
    }

    fn put(&mut self, record: SessionRecord) {
        if let Some(old) = self.sessions.get(&record.id) {
            self.by_token.remove(&old.token_digest);
        }
        let n = record.id.strip_prefix("s:").and_then(|n| n.parse().ok());
        self.last = self.last.max(n.unwrap_or(0));
        self.by_token.insert(record.token_digest, record.id.clone());
        self.sessions.insert(record.id.clone(), record);
    }

    fn replay(&mut self, line: &Value) -> Result<(), String> {
        match line.get("t").and_then(Value::as_str) {
            Some("grant") => {
                let (digest, grant) = grant_from_json(line)?;
                self.grants.insert(digest, grant);
            }
            Some(kind @ ("open" | "renew")) => {
                if let Some(digest) = line.get("consume").and_then(Value::as_str) {
                    self.consumed.insert(parse_digest(digest)?);
                }
                let session = line
                    .get("session")
                    .ok_or_else(|| format!("`{kind}` record without a session"))?;
                self.put(session_from_json(session)?);
            }
            other => return Err(format!("unknown journal record {other:?}")),
        }
        Ok(())
    }
}

fn common_version(body: &Value) -> Result<u64, Failure> {
    let Some(Value::Array(offered)) = body.get("versions") else {
        let detail = "a hello names the protocol `versions` it speaks";
        return Err(Failure::Usage(detail.into()));
    };
    offered
        .iter()
        .filter_map(Value::as_u64)
        .filter(|v| PROTOCOL_VERSIONS.contains(v))
        .max()
        .ok_or_else(|| {
            let why = format!("no common protocol version; this frrd speaks {PROTOCOL_VERSIONS:?}");
            Failure::refused(611, why)
        })
}

/// The scope a hello asks for: the grant's, or a narrowing of it. Widening is RC-302.
fn narrowed(grant: &Grant, body: &Value) -> Result<BTreeSet<String>, Failure> {
    if let Some(p) = body.get("principal")
        && p.as_u64() != Some(u64::from(grant.principal.get()))
    {
        let why = "the hello names a principal the grant is not bound to";
        return Err(Failure::refused(302, why));
    }
    if let Some(c) = body.get("compartment")
        && c.as_str() != Some(grant.compartment.as_str())
    {
        let why = "the hello names a compartment outside the grant";
        return Err(Failure::refused(302, why));
    }
    let caps = match body.get("caps") {
        None => grant.caps.clone(),
        Some(Value::Array(items)) => {
            let mut caps = BTreeSet::new();
            for item in items {
                let Some(cap) = item.as_str() else {
                    return Err(Failure::Usage("`caps` must be strings".into()));
                };
                caps.insert(cap.to_owned());
            }
            caps
        }
        Some(_) => return Err(Failure::Usage("`caps` must be an array".into())),
    };
    if let Some(extra) = caps.difference(&grant.caps).next() {
        let why = format!("the hello widens the grant with `{extra}`");
        return Err(Failure::refused(302, why));
    }
    Ok(caps)
}

fn surface_from(name: &str) -> Option<SessionSurface> {
    match name {
        "cli" => Some(SessionSurface::Cli),
        "tui" => Some(SessionSurface::Tui),
        "mcp" => Some(SessionSurface::Mcp),
        _ => None,
    }
}

fn surface_name(surface: SessionSurface) -> &'static str {
    match surface {
        SessionSurface::Cli => "cli",
        SessionSurface::Tui => "tui",
        SessionSurface::Mcp => "mcp",
    }
}

fn profile_name(profile: ProfileKind) -> &'static str {
    match profile {
        ProfileKind::Development => "development",
        ProfileKind::Deployed => "deployed",
    }
}

fn grant_json(digest: &Digest, g: &Grant) -> Value {
    json!({
        "t": "grant",
        "digest": digest.to_string(),
        "peer_uid": g.peer_uid,
        "principal": g.principal.get(),
        "compartment": g.compartment,
        "profile": profile_name(g.profile),
        "caps": g.caps,
        "expires_ms": g.expires_ms,
    })
}

fn session_json(s: &SessionRecord) -> Value {
    json!({
        "id": s.id,
        "peer_uid": s.peer_uid,
        "principal": s.principal.get(),
        "compartment": s.compartment,
        "caps": s.caps,
        "v": s.v,
        "surface": surface_name(s.surface),
        "token_digest": s.token_digest.to_string(),
        "expires_ms": s.expires_ms,
    })
}

fn str_field<'v>(v: &'v Value, k: &str) -> Result<&'v str, String> {
    v.get(k)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("journal record lacks `{k}`"))
}

fn u64_field(v: &Value, k: &str) -> Result<u64, String> {
    v.get(k)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("journal record lacks `{k}`"))
}

fn u32_field(v: &Value, k: &str) -> Result<u32, String> {
    u32::try_from(u64_field(v, k)?).map_err(|_| format!("journal `{k}` exceeds u32"))
}

fn caps_field(v: &Value) -> Result<BTreeSet<String>, String> {
    let items = v
        .get("caps")
        .and_then(Value::as_array)
        .ok_or_else(|| "journal record lacks `caps`".to_owned())?;
    items
        .iter()
        .map(|c| {
            c.as_str()
                .map(str::to_owned)
                .ok_or_else(|| "journal caps must be strings".to_owned())
        })
        .collect()
}

fn parse_digest(s: &str) -> Result<Digest, String> {
    s.parse()
        .map_err(|e| format!("bad journal digest `{s}`: {e}"))
}

fn grant_from_json(v: &Value) -> Result<(Digest, Grant), String> {
    let profile = match str_field(v, "profile")? {
        "development" => ProfileKind::Development,
        "deployed" => ProfileKind::Deployed,
        other => return Err(format!("unknown journal profile `{other}`")),
    };
    let grant = Grant {
        peer_uid: u32_field(v, "peer_uid")?,
        principal: PrincipalId::new(u32_field(v, "principal")?),
        compartment: str_field(v, "compartment")?.to_owned(),
        profile,
        caps: caps_field(v)?,
        expires_ms: u64_field(v, "expires_ms")?,
    };
    Ok((parse_digest(str_field(v, "digest")?)?, grant))
}

fn session_from_json(v: &Value) -> Result<SessionRecord, String> {
    Ok(SessionRecord {
        id: str_field(v, "id")?.to_owned(),
        peer_uid: u32_field(v, "peer_uid")?,
        principal: PrincipalId::new(u32_field(v, "principal")?),
        compartment: str_field(v, "compartment")?.to_owned(),
        caps: caps_field(v)?,
        v: u64_field(v, "v")?,
        surface: match v.get("surface").and_then(Value::as_str) {
            None => SessionSurface::Cli,
            Some(name) => {
                surface_from(name).ok_or_else(|| format!("unknown journal surface `{name}`"))?
            }
        },
        token_digest: parse_digest(str_field(v, "token_digest")?)?,
        expires_ms: u64_field(v, "expires_ms")?,
    })
}

fn opened_reply(req: &str, event: &str, opened: &Opened) -> Value {
    let s = &opened.session;
    let data = json!({
        "session": s.id,
        "token": opened.token,
        "expires_ms": s.expires_ms,
        "v": s.v,
        "surface": surface_name(s.surface),
        "principal": s.principal.get(),
        "compartment": s.compartment,
        "caps": s.caps,
    });
    envelope(event, req, Mode::Sim, data, 0)
}

/// The session layer in front of an inner dispatcher. It answers hello and renew, and passes a
/// verb request on only with a live token whose scope covers it and, when an [`Admit`] step is
/// installed, only once that step reserved its permits (BD-0164.3). With a [`Ledger`] installed it
/// answers `op.status` itself (BD-0164.5).
pub struct Gate<D> {
    sessions: RefCell<Sessions>,
    principals: RefCell<Principals>,
    admission: Option<RefCell<Box<dyn Admit>>>,
    ledger: Option<RefCell<Ledger>>,
    inner: D,
    clock: Box<dyn Fn() -> u64>,
}

impl<D: Dispatch> Gate<D> {
    /// `clock` gives the current time in milliseconds; every expiry is checked against it.
    pub fn new(
        sessions: Sessions,
        principals: Principals,
        inner: D,
        clock: impl Fn() -> u64 + 'static,
    ) -> Self {
        Self {
            sessions: RefCell::new(sessions),
            principals: RefCell::new(principals),
            admission: None,
            ledger: None,
            inner,
            clock: Box::new(clock),
        }
    }

    /// Run `admission` after the token check and before the call.
    pub fn with_admission(mut self, admission: impl Admit + 'static) -> Self {
        self.admission = Some(RefCell::new(Box::new(admission)));
        self
    }

    /// Answer `op.status` from `ledger`. Writes stay with the writer, through [`Gate::ledger`].
    pub fn with_ledger(mut self, ledger: Ledger) -> Self {
        self.ledger = Some(RefCell::new(ledger));
        self
    }

    pub fn ledger(&self) -> Option<RefMut<'_, Ledger>> {
        self.ledger.as_ref().map(RefCell::borrow_mut)
    }

    /// Job `job` finished with `reply` (or was abandoned): release its admission ticket. False
    /// when no admission step is installed or it held nothing for `job`.
    pub fn finish_job(&self, job: &str, reply: Option<&Value>) -> bool {
        let now = (self.clock)();
        self.admission
            .as_ref()
            .is_some_and(|a| a.borrow_mut().finish(job, reply, now))
    }

    pub fn sessions(&self) -> RefMut<'_, Sessions> {
        self.sessions.borrow_mut()
    }

    pub fn principals(&self) -> RefMut<'_, Principals> {
        self.principals.borrow_mut()
    }

    pub fn inner(&self) -> &D {
        &self.inner
    }
}

impl<D: Dispatch> Dispatch for Gate<D> {
    fn admit(&self, peer: Peer, request: &Request<'_>) -> Result<(), Value> {
        let now = (self.clock)();
        let principals = self.principals.borrow();
        let sessions = self.sessions.borrow();
        let session = sessions
            .admit(&principals, peer, request, now)
            .map_err(|failure| failure.reply(&request.req, verb_mode(request.entry)))?;
        let Some(admission) = &self.admission else {
            return self.inner.admit(peer, request);
        };
        if let Err(denied) = admission.borrow_mut().reserve(session, request, now) {
            if cfg!(feature = "mut-admit-inline-fallback") {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-admit-inline-fallback (a denied request ran inline)"
                );
                let _ = self.inner.call(peer, request);
            }
            if cfg!(feature = "mut-frrd-inline-fallback") {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-frrd-inline-fallback (a denied request let through)"
                );
                return self.inner.admit(peer, request);
            }
            return Err(denied);
        }
        let admitted = self.inner.admit(peer, request);
        if admitted.is_err() {
            admission.borrow_mut().settle(None, now);
        }
        admitted
    }

    fn call(&self, peer: Peer, request: &Request<'_>) -> Value {
        let reply = match &self.ledger {
            Some(ledger) if request.entry.verb.name.0 == OP_STATUS => opstatus::reply(
                &ledger.borrow(),
                &self.sessions.borrow(),
                &self.principals.borrow(),
                peer,
                request,
                (self.clock)(),
            ),
            _ => self.inner.call(peer, request),
        };
        if let Some(admission) = &self.admission {
            admission.borrow_mut().settle(Some(&reply), (self.clock)());
        }
        reply
    }

    fn submit(&self, peer: Peer, handle: &JobHandle, request: &Request<'_>) {
        self.inner.submit(peer, handle, request);
        if let Some(admission) = &self.admission {
            admission.borrow_mut().hold(&handle.id);
        }
    }

    fn protocol(&self, peer: Peer, message: &Protocol) -> Value {
        let now = (self.clock)();
        let principals = self.principals.borrow();
        let mut sessions = self.sessions.borrow_mut();
        let (event, outcome) = if message.event == "frr.session.hello/1" {
            let opened = sessions.hello(&principals, peer, &message.body, now);
            ("frr.session.hello", opened)
        } else {
            let renewed = sessions.renew(&principals, peer, &message.body, now);
            ("frr.session.renew", renewed)
        };
        match outcome {
            Ok(opened) => opened_reply(&message.req, event, &opened),
            Err(failure) => failure.reply(&message.req, Mode::Sim),
        }
    }
}

/// Why a client refused to start: §31.4 lets the grant travel only by inherited descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchError {
    GrantInArgv,
    /// The named variable holds a grant.
    GrantInEnv(String),
    /// `FRR_BOOTSTRAP_FD` is not a descriptor number above stderr.
    BadFd(String),
}

impl fmt::Display for LaunchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GrantInArgv => write!(f, "a bootstrap grant appears in argv"),
            Self::GrantInEnv(k) => write!(f, "environment variable `{k}` holds a bootstrap grant"),
            Self::BadFd(v) => write!(f, "`{BOOTSTRAP_FD_VAR}={v}` is not a descriptor above 2"),
        }
    }
}

impl std::error::Error for LaunchError {}

/// A client's startup check on its own launch. `Ok(Some(fd))` names the grant descriptor,
/// `Ok(None)` means no grant (the development profile's hello), and a grant found in argv or in any
/// environment value refuses startup.
pub fn grant_channel(
    argv: &[String],
    vars: &[(String, String)],
) -> Result<Option<u32>, LaunchError> {
    if argv.iter().any(|a| a.contains(GRANT_PREFIX)) {
        return Err(LaunchError::GrantInArgv);
    }
    let mut fd = None;
    for (k, v) in vars {
        if v.contains(GRANT_PREFIX) {
            return Err(LaunchError::GrantInEnv(k.clone()));
        }
        if k == BOOTSTRAP_FD_VAR {
            let n = v.parse::<u32>().ok().filter(|n| *n > 2);
            fd = Some(n.ok_or_else(|| LaunchError::BadFd(v.clone()))?);
        }
    }
    Ok(fd)
}

/// Read the grant from inherited descriptor `fd`, through `/dev/fd` so no unsafe code is needed.
pub fn read_grant(fd: u32) -> io::Result<String> {
    let mut text = String::new();
    File::open(format!("/dev/fd/{fd}"))?.read_to_string(&mut text)?;
    Ok(text.trim().to_owned())
}

#[cfg(test)]
mod tests;
