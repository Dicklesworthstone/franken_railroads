use std::fs;
use std::io::Write as _;
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use frr_core::ids::{Mode, PrincipalId};
use serde_json::{Value, json};

use super::*;
use crate::socket::{Peer, ProfileKind, Request, parse_request, registry};

const ME: Peer = Peer { uid: 501 };
const A: PrincipalId = PrincipalId::new(1);
const B: PrincipalId = PrincipalId::new(2);

/// A and B are run by the same uid; only their grants tell them apart.
fn principals() -> Principals {
    let mut p = Principals::default();
    p.entitle(A, "ca", ["desk:read", "world:read"]);
    p.entitle(B, "cb", ["desk:read"]);
    p.assign_world("w:a", "ca");
    p.assign_world("w:b", "cb");
    p
}

fn grant(principal: PrincipalId, compartment: &str, caps: &[&str]) -> Grant {
    Grant {
        peer_uid: ME.uid,
        principal,
        compartment: compartment.to_owned(),
        profile: ProfileKind::Deployed,
        caps: caps.iter().map(|c| (*c).to_owned()).collect(),
        expires_ms: 60_000,
    }
}

fn deployed(ttl_ms: u64) -> Sessions {
    Sessions::in_memory(ProfileKind::Deployed, ttl_ms)
}

fn hello(secret: &str) -> Value {
    json!({"versions": [1], "grant": secret})
}

fn code<T: std::fmt::Debug>(r: Result<T, Failure>) -> Option<u16> {
    r.expect_err("a refusal").code()
}

fn pending(world: &str, token: Option<&str>) -> Request<'static> {
    let mut line = json!({"v": 1, "req": "q:1", "verb": "desk.pending", "input": {"world": world}});
    if let Some(t) = token {
        line["token"] = json!(t);
    }
    parse_request(registry(), line.to_string().as_bytes()).expect("a registered request")
}

fn scratch(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("frrd-s-{}-{n}-{name}", std::process::id()));
    fs::create_dir_all(&dir).expect("scratch directory");
    dir
}

/// Test 1. A leaked grant cannot open a second session.
#[test]
fn hello_consumes_grant_once() {
    let p = principals();
    let mut s = deployed(TOKEN_TTL_MS);
    let g = s
        .provision(grant(A, "ca", &["desk:read"]))
        .expect("provision");
    let first = s
        .hello(&p, ME, &hello(&g), 1)
        .expect("the first hello opens");
    assert_eq!(first.session.principal, A);
    let before: Vec<SessionRecord> = s.records().cloned().collect();
    let second = s
        .hello(&p, ME, &hello(&g), 2)
        .expect_err("a replayed grant");
    assert_eq!(second.code(), Some(302));
    let reply = second.reply("h:2", Mode::Sim);
    assert_eq!(reply["exit"], json!(7));
    assert_eq!(reply["refusal"]["code"], json!("RC-302"));
    let after: Vec<SessionRecord> = s.records().cloned().collect();
    assert_eq!(after, before, "a refused hello changes nothing");
}

/// Test 2. A hello may narrow the grant, never widen it; the refused widening leaves the grant
/// unconsumed.
#[test]
fn hello_narrowing_only() {
    let p = principals();
    let mut s = deployed(TOKEN_TTL_MS);
    let g = s
        .provision(grant(A, "ca", &["desk:read", "world:read"]))
        .expect("provision");
    let wide = json!({"versions": [1], "grant": g, "caps": ["desk:read", "run:run"]});
    assert_eq!(code(s.hello(&p, ME, &wide, 1)), Some(302));
    assert!(!s.is_consumed(&g));
    assert_eq!(s.records().count(), 0);
    let narrow = json!({"versions": [1], "grant": g, "caps": ["desk:read"]});
    let opened = s.hello(&p, ME, &narrow, 2).expect("narrowing is accepted");
    let caps: Vec<&str> = opened.session.caps.iter().map(String::as_str).collect();
    assert_eq!(caps, ["desk:read"]);
    assert!(s.is_consumed(&g));
}

/// Test 3. Scope comes from the grant, never from the uid: A's grant cannot reach B's compartment
/// or name B, though both run as the same uid.
#[test]
fn hello_other_scope_refused() {
    let p = principals();
    let mut s = deployed(TOKEN_TTL_MS);
    let ga = s
        .provision(grant(A, "ca", &["desk:read"]))
        .expect("provision A");
    let gb = s
        .provision(grant(B, "cb", &["desk:read"]))
        .expect("provision B");
    let into_b = json!({"versions": [1], "grant": ga, "compartment": "cb"});
    assert_eq!(code(s.hello(&p, ME, &into_b, 1)), Some(302));
    let as_b = json!({"versions": [1], "grant": ga, "principal": B.get()});
    assert_eq!(code(s.hello(&p, ME, &as_b, 1)), Some(302));
    assert!(!s.is_consumed(&ga));
    assert_eq!(s.records().count(), 0, "zero state change");
    let a = s.hello(&p, ME, &hello(&ga), 2).expect("A opens");
    let b = s.hello(&p, ME, &hello(&gb), 2).expect("B opens");
    assert_eq!(
        (a.session.principal, a.session.compartment.as_str()),
        (A, "ca")
    );
    assert_eq!(
        (b.session.principal, b.session.compartment.as_str()),
        (B, "cb")
    );
    assert_ne!(a.session.id, b.session.id);
}

/// Test 4. No common version is RC-611 at exit 3, and the grant survives for a corrected hello.
#[test]
fn hello_no_common_version() {
    let p = principals();
    let mut s = deployed(TOKEN_TTL_MS);
    let g = s
        .provision(grant(A, "ca", &["desk:read"]))
        .expect("provision");
    let body = json!({"versions": [7, 9], "grant": g});
    let failure = s.hello(&p, ME, &body, 1).expect_err("no common version");
    assert_eq!(failure.code(), Some(611));
    assert_eq!(failure.reply("h:1", Mode::Sim)["exit"], json!(3));
    assert!(!s.is_consumed(&g));
    let opened = s.hello(&p, ME, &json!({"versions": [9, 1], "grant": g}), 2);
    assert_eq!(opened.expect("v1 is common").session.v, 1);
}

/// Test 5. A token is bound to its compartment and its peer; it is not a bearer credential.
#[test]
fn token_bound_scope() {
    let p = principals();
    let mut s = deployed(TOKEN_TTL_MS);
    let g = s
        .provision(grant(A, "ca", &["desk:read"]))
        .expect("provision");
    let a = s.hello(&p, ME, &hello(&g), 1).expect("A opens");
    let own_world = s.admit(&p, ME, &pending("w:a", Some(a.token.as_str())), 2);
    assert_eq!(own_world.expect("A's world").id, a.session.id);
    assert_eq!(
        code(s.admit(&p, ME, &pending("w:b", Some(a.token.as_str())), 2)),
        Some(302)
    );
    let other_peer = Peer { uid: ME.uid + 1 };
    assert_eq!(
        code(s.admit(&p, other_peer, &pending("w:a", Some(a.token.as_str())), 2)),
        Some(302)
    );
    assert_eq!(
        code(s.admit(&p, ME, &pending("w:a", Some("frrt1.forged")), 2)),
        Some(302)
    );
}

/// Test 6. A missing or expired token is RC-313 (exit 7, retry after refresh, a bootstrap intent),
/// never RC-302.
#[test]
fn token_missing_and_expired() {
    let p = principals();
    let mut s = deployed(100);
    let g = s
        .provision(grant(A, "ca", &["desk:read"]))
        .expect("provision");
    let a = s.hello(&p, ME, &hello(&g), 1).expect("A opens");
    let missing = s
        .admit(&p, ME, &pending("w:a", None), 2)
        .expect_err("no token");
    let expired = s
        .admit(&p, ME, &pending("w:a", Some(a.token.as_str())), 101)
        .expect_err("expired");
    for failure in [missing, expired] {
        assert_eq!(failure.code(), Some(313));
        let reply = failure.reply("q:1", Mode::Sim);
        assert_eq!(reply["exit"], json!(7));
        assert_eq!(reply["refusal"]["code"], json!("RC-313"));
        assert_eq!(reply["refusal"]["retry"]["kind"], json!("after_refresh"));
        let intent = &reply["next_actions"][0];
        assert_eq!(intent["intent"], json!("renew_or_bootstrap"));
        assert_eq!(
            intent["events"],
            json!(["frr.session.renew/1", "frr.session.hello/1"])
        );
    }
}

/// Test 7. Renewal keeps the session and retires the old token.
#[test]
fn renew_before_expiry() {
    let p = principals();
    let mut s = deployed(100);
    let g = s
        .provision(grant(A, "ca", &["desk:read"]))
        .expect("provision");
    let a = s.hello(&p, ME, &hello(&g), 1).expect("A opens");
    let renewed = s
        .renew(&p, ME, &json!({"token": a.token}), 50)
        .expect("renew");
    assert_eq!(renewed.session.id, a.session.id);
    assert_ne!(renewed.token, a.token);
    assert_eq!(renewed.session.expires_ms, 150);
    let admitted = s.admit(&p, ME, &pending("w:a", Some(renewed.token.as_str())), 120);
    assert_eq!(admitted.expect("the new token").id, a.session.id);
    assert_eq!(
        code(s.admit(&p, ME, &pending("w:a", Some(a.token.as_str())), 60)),
        Some(302),
        "the replaced token no longer admits"
    );
    let late = s.renew(&p, ME, &json!({"token": renewed.token}), 150);
    assert_eq!(code(late), Some(313), "after expiry only a new grant helps");
}

/// Test 8. A withdrawn principal can neither renew nor act.
#[test]
fn renew_after_withdrawal() {
    let mut p = principals();
    let mut s = deployed(TOKEN_TTL_MS);
    let g = s
        .provision(grant(A, "ca", &["desk:read"]))
        .expect("provision");
    let a = s.hello(&p, ME, &hello(&g), 1).expect("A opens");
    p.withdraw(A);
    let renewed = s.renew(&p, ME, &json!({"token": a.token}), 2);
    assert_eq!(code(renewed), Some(302));
    assert_eq!(
        code(s.admit(&p, ME, &pending("w:a", Some(a.token.as_str())), 2)),
        Some(302)
    );
}

/// Test 9. Sessions and consumed grants survive a restart.
#[test]
fn resume_after_restart() {
    let p = principals();
    let path = scratch("resume").join("sessions.journal");
    let (g, a) = {
        let mut s = Sessions::open(ProfileKind::Deployed, TOKEN_TTL_MS, &path).expect("open");
        let g = s
            .provision(grant(A, "ca", &["desk:read"]))
            .expect("provision");
        let a = s.hello(&p, ME, &hello(&g), 1).expect("A opens");
        (g, a)
    };
    let mut s = Sessions::open(ProfileKind::Deployed, TOKEN_TTL_MS, &path).expect("reopen");
    let resumed = s.admit(&p, ME, &pending("w:a", Some(a.token.as_str())), 2);
    assert_eq!(resumed.expect("the token resumes").id, a.session.id);
    assert!(s.is_consumed(&g));
    assert_eq!(code(s.hello(&p, ME, &hello(&g), 3)), Some(302));
    let renewed = s
        .renew(&p, ME, &json!({"token": a.token}), 3)
        .expect("renew");
    let s = Sessions::open(ProfileKind::Deployed, TOKEN_TTL_MS, &path).expect("reopen");
    let again = s.admit(&p, ME, &pending("w:a", Some(renewed.token.as_str())), 4);
    assert_eq!(again.expect("the renewed token resumes").id, a.session.id);
}

/// Test 10, the journal half: a hello is one line, so a crash mid-append leaves the grant
/// unconsumed and no session; reopening cuts the torn tail.
#[test]
fn torn_journal_tail_is_cut_on_reopen() {
    let p = principals();
    let path = scratch("torn").join("sessions.journal");
    let g = {
        let mut s = Sessions::open(ProfileKind::Deployed, TOKEN_TTL_MS, &path).expect("open");
        s.provision(grant(A, "ca", &["desk:read"]))
            .expect("provision")
    };
    let intact = fs::read(&path).expect("journal").len();
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .expect("journal");
    file.write_all(b"0123 {\"t\":\"open\",\"sess")
        .expect("torn append");
    drop(file);
    let mut s = Sessions::open(ProfileKind::Deployed, TOKEN_TTL_MS, &path).expect("reopen");
    assert_eq!(fs::read(&path).expect("journal").len(), intact);
    assert!(!s.is_consumed(&g));
    assert_eq!(s.records().count(), 0);
    let a = s
        .hello(&p, ME, &hello(&g), 1)
        .expect("the grant still opens");
    let lines = fs::read_to_string(&path).expect("journal");
    assert_eq!(lines.lines().count(), 2, "grant, then one open line");
    let s = Sessions::open(ProfileKind::Deployed, TOKEN_TTL_MS, &path).expect("reopen");
    assert_eq!(s.session(&a.session.id), Some(&a.session));
}

/// Test 12. The grant travels only by inherited descriptor.
#[test]
fn grant_not_in_argv_or_env() {
    let leaked = format!("{GRANT_PREFIX}00ff");
    let frr = || vec!["frr".to_owned(), "world.list".to_owned()];
    let mut argv = frr();
    argv.push(leaked.clone());
    assert_eq!(grant_channel(&argv, &[]), Err(LaunchError::GrantInArgv));
    let env = [("FRR_GRANT".to_owned(), leaked.clone())];
    assert_eq!(
        grant_channel(&frr(), &env),
        Err(LaunchError::GrantInEnv("FRR_GRANT".to_owned()))
    );
    let fd = [(BOOTSTRAP_FD_VAR.to_owned(), "7".to_owned())];
    assert_eq!(grant_channel(&frr(), &fd), Ok(Some(7)));
    let stdout = [(BOOTSTRAP_FD_VAR.to_owned(), "1".to_owned())];
    assert_eq!(
        grant_channel(&frr(), &stdout),
        Err(LaunchError::BadFd("1".to_owned()))
    );
    assert_eq!(grant_channel(&frr(), &[]), Ok(None));
    let file = scratch("fd").join("grant");
    fs::write(&file, format!("{leaked}\n")).expect("grant file");
    let open = fs::File::open(&file).expect("open grant");
    let fd = u32::try_from(open.as_raw_fd()).expect("a non-negative descriptor");
    assert_eq!(read_grant(fd).expect("read through /dev/fd"), leaked);
}

/// §37.4's launcher (BD-0164.2 declares it): a grant lives `grant_ttl_ms` from provisioning,
/// and its channel names the descriptor variable, never the grant.
#[test]
fn launcher_bounds_grant_life() {
    let launcher = BootstrapLauncher::new(
        Digest::hash(b"frr-launch"),
        GrantChannel::InheritedFd,
        5_000,
    )
    .expect("a launcher");
    assert_eq!(launcher.channel().variable(), BOOTSTRAP_FD_VAR);
    assert_eq!(
        BootstrapLauncher::new(Digest::hash(b"frr-launch"), GrantChannel::InheritedFd, 0),
        Err(frr_runtime::launch::LauncherError::ZeroGrantTtl)
    );
    let p = principals();
    let mut s = deployed(TOKEN_TTL_MS);
    let late = s
        .provision_by(&launcher, 1_000, grant(A, "ca", &["desk:read"]))
        .expect("provision");
    assert_eq!(code(s.hello(&p, ME, &hello(&late), 6_000)), Some(302));
    assert!(!s.is_consumed(&late), "a refused hello consumes nothing");
    let fresh = s
        .provision_by(&launcher, 1_000, grant(A, "ca", &["desk:read"]))
        .expect("provision");
    let opened = s
        .hello(&p, ME, &hello(&fresh), 5_999)
        .expect("inside the grant's life");
    assert_eq!(opened.session.principal, A);
}

/// Test 13. The journal holds digests, never token or grant bytes.
#[test]
fn token_not_stored_in_clear() {
    let p = principals();
    let path = scratch("clear").join("sessions.journal");
    let mut s = Sessions::open(ProfileKind::Deployed, TOKEN_TTL_MS, &path).expect("open");
    let g = s
        .provision(grant(A, "ca", &["desk:read"]))
        .expect("provision");
    let a = s.hello(&p, ME, &hello(&g), 1).expect("A opens");
    let renewed = s
        .renew(&p, ME, &json!({"token": a.token}), 2)
        .expect("renew");
    let dump = fs::read_to_string(&path).expect("journal");
    for secret in [&g, &a.token, &renewed.token] {
        assert!(
            !dump.contains(secret.as_str()),
            "a secret reached the journal"
        );
    }
    assert!(dump.contains(&renewed.session.token_digest.to_string()));
}

/// The development profile opens its one principal from the uid; any other uid needs a grant.
#[test]
fn development_hello_needs_the_owner_uid() {
    let p = principals();
    let mut s = Sessions::in_memory(ProfileKind::Development, TOKEN_TTL_MS)
        .with_development_principal(ME.uid, A);
    let body = json!({"versions": [1], "compartment": "ca"});
    let opened = s.hello(&p, ME, &body, 1).expect("the owner opens");
    assert_eq!(opened.session.principal, A);
    let stranger = Peer { uid: ME.uid + 1 };
    assert_eq!(code(s.hello(&p, stranger, &body, 1)), Some(302));
    let into_b = json!({"versions": [1], "compartment": "cb"});
    assert_eq!(code(s.hello(&p, ME, &into_b, 1)), Some(302));
    let mut deployed = deployed(TOKEN_TTL_MS);
    assert_eq!(code(deployed.hello(&p, ME, &body, 1)), Some(302));
}
