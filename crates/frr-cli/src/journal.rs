//! The client request journal and key rules (BD-0054; plan §31.9).
//!
//! Before a state-changing request is sent, the client stores its canonical bytes, the scoped key, the
//! session and the world generation under an opaque `request_ref` in a protected directory
//! (`$XDG_STATE_HOME/frr/journal/<principal>/<compartment>/`, mode 0700). After a transport timeout it
//! resends the original bytes unchanged (`frr retry <request_ref>`); the recorded anchor never vetoes
//! the retry locally. On `restart` it reads the disposition with `op.status` before any fresh
//! mutation. The client mints keys (the server never does): a random 128-bit key per `Fresh` intent,
//! or `--key`, printable and at most 128 bytes.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use frr_core::digest::Digest;
use frr_core::ids::IdemKey;
use serde_json::{Value, json};

pub mod replay;

/// The longest `--key` accepted, in bytes.
pub const MAX_KEY_BYTES: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalError {
    /// The journal directory exists with group or other permission bits.
    UnprotectedDir {
        path: String,
        mode: u32,
    },
    Io(String),
    NotFound {
        request_ref: String,
    },
    Corrupt(String),
}

impl std::fmt::Display for JournalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

/// Why a `--key` is refused (a usage error: exit 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyError {
    Empty,
    TooLong(usize),
    NotPrintable,
}

/// `--key`: printable ASCII, 1..=128 bytes.
pub fn check_key(k: &str) -> Result<(), KeyError> {
    if k.is_empty() {
        return Err(KeyError::Empty);
    }
    if k.len() > MAX_KEY_BYTES {
        return Err(KeyError::TooLong(k.len()));
    }
    if !k.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(KeyError::NotPrintable);
    }
    Ok(())
}

/// A fresh random 128-bit key (hex), drawn from the OS for each `Fresh` intent.
pub fn mint_key() -> Result<String, JournalError> {
    let mut b = [0u8; 16];
    fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut b))
        .map_err(|e| JournalError::Io(format!("/dev/urandom: {e}")))?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

/// The wire key for a key text.
pub fn idem_key(k: &str) -> IdemKey {
    IdemKey::from_digest(Digest::hash(k.as_bytes()))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    s.len()
        .is_multiple_of(2)
        .then(|| {
            (0..s.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
                .collect()
        })
        .flatten()
}

/// One journaled request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntry {
    pub request_ref: String,
    pub verb: String,
    pub key: String,
    pub session: String,
    pub world_generation: u64,
    /// The belief revision the request was prepared at; recorded, never a local veto.
    pub anchor: Option<u64>,
    /// The canonical request bytes, resent unchanged on an exact retry.
    pub request: Vec<u8>,
}

impl JournalEntry {
    fn to_json(&self) -> Value {
        json!({
            "request_ref": self.request_ref, "verb": self.verb, "key": self.key, "session": self.session,
            "world_generation": self.world_generation, "anchor": self.anchor, "request_hex": hex(&self.request),
        })
    }

    fn from_json(v: &Value) -> Option<Self> {
        Some(Self {
            request_ref: v["request_ref"].as_str()?.to_owned(),
            verb: v["verb"].as_str()?.to_owned(),
            key: v["key"].as_str()?.to_owned(),
            session: v["session"].as_str()?.to_owned(),
            world_generation: v["world_generation"].as_u64()?,
            anchor: v["anchor"].as_u64(),
            request: unhex(v["request_hex"].as_str()?)?,
        })
    }
}

/// The opaque local reference of a request: a digest over its scope, key and canonical bytes.
pub fn request_ref(
    verb: &str,
    key: &str,
    session: &str,
    world_generation: u64,
    request: &[u8],
) -> String {
    let mut b = Vec::new();
    for part in [
        verb.as_bytes(),
        key.as_bytes(),
        session.as_bytes(),
        &world_generation.to_be_bytes(),
    ] {
        b.extend_from_slice(&(part.len() as u64).to_be_bytes());
        b.extend_from_slice(part);
    }
    b.extend_from_slice(request);
    format!("req-{}", &Digest::hash(&b).to_string()[..32])
}

/// A journal directory for one principal and compartment.
#[derive(Debug, Clone)]
pub struct Journal {
    dir: PathBuf,
}

impl Journal {
    /// Open (creating with mode 0700) `<state_home>/frr/journal/<principal>/<compartment>/`. An
    /// existing directory with any group or other permission bit is refused.
    pub fn open(
        state_home: &Path,
        principal: &str,
        compartment: &str,
    ) -> Result<Self, JournalError> {
        let dir = state_home
            .join("frr")
            .join("journal")
            .join(principal)
            .join(compartment);
        let io = |e: std::io::Error| JournalError::Io(format!("{}: {e}", dir.display()));
        if dir.is_dir() {
            let mode = mode_of(&dir).map_err(io)?;
            if mode & 0o077 != 0 {
                return Err(JournalError::UnprotectedDir {
                    path: dir.display().to_string(),
                    mode,
                });
            }
        } else {
            create_private_dir(&dir).map_err(io)?;
        }
        Ok(Self { dir })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path(&self, request_ref: &str) -> PathBuf {
        self.dir.join(format!("{request_ref}.json"))
    }

    /// Write the entry (mode 0600) and flush it to disk before the caller sends anything.
    pub fn record(&self, e: &JournalEntry) -> Result<(), JournalError> {
        let p = self.path(&e.request_ref);
        let io = |err: std::io::Error| JournalError::Io(format!("{}: {err}", p.display()));
        let mut f = open_private_file(&p).map_err(io)?;
        f.write_all(e.to_json().to_string().as_bytes())
            .map_err(io)?;
        f.sync_all().map_err(io)
    }

    pub fn load(&self, request_ref: &str) -> Result<JournalEntry, JournalError> {
        let p = self.path(request_ref);
        let text = fs::read_to_string(&p).map_err(|_| JournalError::NotFound {
            request_ref: request_ref.into(),
        })?;
        let v: Value =
            serde_json::from_str(&text).map_err(|e| JournalError::Corrupt(e.to_string()))?;
        JournalEntry::from_json(&v)
            .ok_or_else(|| JournalError::Corrupt(format!("{request_ref}: missing fields")))
    }

    pub fn exists(&self, request_ref: &str) -> bool {
        self.path(request_ref).is_file()
    }
}

#[cfg(unix)]
fn mode_of(p: &Path) -> std::io::Result<u32> {
    use std::os::unix::fs::PermissionsExt;
    Ok(fs::metadata(p)?.permissions().mode() & 0o777)
}

#[cfg(unix)]
fn create_private_dir(p: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().recursive(true).mode(0o700).create(p)
}

#[cfg(unix)]
fn open_private_file(p: &Path) -> std::io::Result<fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(p)
}

#[cfg(not(unix))]
fn mode_of(_: &Path) -> std::io::Result<u32> {
    Err(std::io::Error::other("the journal needs unix permissions"))
}

#[cfg(not(unix))]
fn create_private_dir(_: &Path) -> std::io::Result<()> {
    Err(std::io::Error::other("the journal needs unix permissions"))
}

#[cfg(not(unix))]
fn open_private_file(_: &Path) -> std::io::Result<fs::File> {
    Err(std::io::Error::other("the journal needs unix permissions"))
}

/// What a transport reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    /// No reply arrived: the outcome is unknown and an exact retry is safe.
    Timeout,
    /// The session expired or the world generation changed: read the status first.
    Restart,
    Unavailable(String),
}

/// One `op.status` match: the scope it was recorded in and its disposition, as the server renders them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusMatch {
    pub session: String,
    pub world_generation: u64,
    pub disposition: String,
}

/// The connection to `frrd` (BD-0164); tests and M0 use their own.
pub trait Transport {
    fn send(&mut self, request: &[u8]) -> Result<Vec<u8>, TransportError>;
    /// `op.status --request-ref <ref>`, or `--key <key>` when `request_ref` is `None`.
    fn op_status(
        &mut self,
        request_ref: Option<&str>,
        key: Option<&str>,
    ) -> Result<Vec<StatusMatch>, TransportError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientError {
    /// Exit 2.
    BadKey(KeyError),
    Journal(JournalError),
    Transport {
        request_ref: String,
        error: TransportError,
    },
}

/// The outcome of a `restart` recovery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recovery {
    /// Exactly the original scope matched.
    Resolved(StatusMatch),
    /// Several (or no) authorized matches: recovery waits until the original scope is selected.
    Pending(Vec<StatusMatch>),
}

/// The client side of one session.
pub struct Client<'j, T: Transport> {
    pub journal: &'j Journal,
    pub transport: T,
    pub session: String,
    pub world_generation: u64,
}

impl<T: Transport> Client<'_, T> {
    /// Submit a state-changing request: check or mint the key, journal, then send.
    pub fn submit(
        &mut self,
        verb: &str,
        request: &[u8],
        key: Option<&str>,
        anchor: Option<u64>,
    ) -> Result<(String, Vec<u8>), ClientError> {
        let key = match key {
            Some(k) => {
                check_key(k).map_err(ClientError::BadKey)?;
                k.to_owned()
            }
            None => mint_key().map_err(ClientError::Journal)?,
        };
        let rref = request_ref(verb, &key, &self.session, self.world_generation, request);
        let entry = JournalEntry {
            request_ref: rref.clone(),
            verb: verb.into(),
            key,
            session: self.session.clone(),
            world_generation: self.world_generation,
            anchor,
            request: request.to_vec(),
        };
        self.journal.record(&entry).map_err(ClientError::Journal)?;
        let reply = self
            .transport
            .send(request)
            .map_err(|error| ClientError::Transport {
                request_ref: rref.clone(),
                error,
            })?;
        Ok((rref, reply))
    }

    /// `frr retry <request_ref>`: resend the journaled bytes unchanged (`exact-retry`).
    pub fn retry(&mut self, request_ref: &str) -> Result<Vec<u8>, ClientError> {
        let e = self
            .journal
            .load(request_ref)
            .map_err(ClientError::Journal)?;
        self.transport
            .send(&e.request)
            .map_err(|error| ClientError::Transport {
                request_ref: request_ref.into(),
                error,
            })
    }

    /// On `restart`: read the disposition with `op.status --request-ref` before any fresh mutation.
    pub fn recover(&mut self, request_ref: &str) -> Result<Recovery, ClientError> {
        let e = self
            .journal
            .load(request_ref)
            .map_err(ClientError::Journal)?;
        let found = self
            .transport
            .op_status(Some(request_ref), None)
            .map_err(|error| ClientError::Transport {
                request_ref: request_ref.into(),
                error,
            })?;
        Ok(select_original(found, &e.session, e.world_generation))
    }

    /// With only a key: every authorized match comes back, and recovery completes only once the
    /// original scope is selected.
    pub fn recover_by_key(
        &mut self,
        key: &str,
        original: Option<(&str, u64)>,
    ) -> Result<Recovery, ClientError> {
        let found =
            self.transport
                .op_status(None, Some(key))
                .map_err(|error| ClientError::Transport {
                    request_ref: String::new(),
                    error,
                })?;
        Ok(match original {
            Some((session, generation)) => select_original(found, session, generation),
            None => Recovery::Pending(found),
        })
    }
}

fn select_original(found: Vec<StatusMatch>, session: &str, generation: u64) -> Recovery {
    let mut hits: Vec<StatusMatch> = found
        .iter()
        .filter(|m| m.session == session && m.world_generation == generation)
        .cloned()
        .collect();
    if hits.len() == 1 {
        Recovery::Resolved(hits.remove(0))
    } else {
        Recovery::Pending(found)
    }
}
