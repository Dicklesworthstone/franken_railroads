//! `frrd`, the Ballast daemon (BD-0164; plan §31.4–§31.6, §33).
//!
//! Every client of the gym (the `frr` CLI, `frr-mcp`, `frr-tui` and the Python annex) reaches
//! `frrd` through one local socket. The crate is built child by child:
//!
//! - [`socket`] (BD-0164.1): the Unix-socket listener inside `DaemonRegion`, the peer-credential
//!   check that runs before any envelope is parsed, NDJSON framing with one request id per line,
//!   usage errors at exit 2 and job handles for long calls.
//! - [`session`] (BD-0164.2): bootstrap grants, the `frr.session.hello/1` and
//!   `frr.session.renew/1` handshake, tokens bound to principal, compartment, capabilities and
//!   peer, the durable session journal, and [`session::Gate`], which checks a token before any
//!   verb request reaches the dispatcher behind it.
//! - [`admit`] (BD-0164.3): the runtime's admission controller at the session boundary. Rate
//!   token and permits come before any work; a denial is RC-617 or the verb's terminal code, and a
//!   mutating verb on a read-only store is RC-612.
//! - [`opstatus`] (BD-0164.5): the durable idempotency ledger and `op.status`, which reports an
//!   earlier request's disposition to its own principal and compartment in any later session.
//!   Only the writer certifies `FinalNoMutation`, after fencing and draining the old scope.
//! - Verb dispatch (BD-0164.4) arrives behind [`socket::Dispatch`]; the listener never interprets
//!   a verb itself.
#![forbid(unsafe_code)]

pub mod admit;
pub mod opstatus;
pub mod session;
pub mod socket;
