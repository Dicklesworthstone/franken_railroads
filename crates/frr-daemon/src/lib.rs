//! `frrd`, the Ballast daemon (BD-0164; plan §31.4–§31.6, §33).
//!
//! Every client of the gym (the `frr` CLI, `frr-mcp`, `frr-tui` and the Python annex) reaches
//! `frrd` through one local socket. The crate is built child by child:
//!
//! - [`socket`] (BD-0164.1): the Unix-socket listener inside `DaemonRegion`, the peer-credential
//!   check that runs before any envelope is parsed, NDJSON framing with one request id per line,
//!   usage errors at exit 2 and job handles for long calls.
//! - The session handshake (BD-0164.2), admission (BD-0164.3) and verb dispatch (BD-0164.4)
//!   arrive behind [`socket::Dispatch`]; this crate's listener never interprets a verb itself.
#![forbid(unsafe_code)]

pub mod socket;
