//! The `frrd` binary end to end: a development hello, `op.status` from the ledger, RC-333 for a
//! verb the gym would serve, RC-313 without a token, and a session and modes that survive a
//! restart into a fresh runtime directory. Two of BD-0164's parent tests run here too: BD-0054's
//! `IdemStore` conformance suite on the journal `frrd` keeps, and the one-asupersync check.

use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use frr_core::digest::Digest;
use frr_core::ids::PrincipalId;
use frr_daemon::opstatus::{Ledger, idem_key};
use frr_daemon::session::{Grant, Sessions, TOKEN_TTL_MS};
use frr_daemon::socket::{ProfileKind, registry};
use frr_verbs::VerbName;
use frr_verbs::idem::{DurableDisposition, IdemStore, KeyScope, conformance};
use serde_json::{Value, json};

fn scratch(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("frrd-b-{}-{n}-{name}", std::process::id()));
    fs::create_dir_all(&dir).expect("scratch directory");
    dir
}

fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path).expect("metadata").mode() & 0o777
}

/// A running `frrd`; this test started it, so dropping it kills it.
struct Frrd(Child);

impl Drop for Frrd {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start(run: &Path, state: &Path) -> Frrd {
    start_with(run, state, &[])
}

fn start_with(run: &Path, state: &Path, extra: &[&str]) -> Frrd {
    let child = Command::new(env!("CARGO_BIN_EXE_frrd"))
        .arg("--runtime-dir")
        .arg(run)
        .arg("--state-dir")
        .arg(state)
        .args(["--compartment", "ca"])
        .args(extra)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .expect("frrd starts");
    let mut frrd = Frrd(child);
    let socket = run.join("frrd.sock");
    let deadline = Instant::now() + Duration::from_secs(60);
    while UnixStream::connect(&socket).is_err() {
        if let Some(status) = frrd.0.try_wait().expect("frrd status") {
            panic!("frrd exited before binding {}: {status}", socket.display());
        }
        assert!(
            Instant::now() < deadline,
            "frrd did not bind {}",
            socket.display()
        );
        thread::sleep(Duration::from_millis(20));
    }
    frrd
}

/// Send `lines` on one connection and read every reply until frrd closes it.
fn exchange(socket: &Path, lines: &[Value]) -> Vec<Value> {
    let mut stream = UnixStream::connect(socket).expect("connect");
    for line in lines {
        writeln!(stream, "{line}").expect("write");
    }
    stream
        .shutdown(std::net::Shutdown::Write)
        .expect("shutdown write");
    BufReader::new(stream)
        .lines()
        .map(|l| serde_json::from_str(&l.expect("a reply line")).expect("each reply is JSON"))
        .collect()
}

fn op_status(req: &str, token: Option<&str>) -> Value {
    let mut line = json!({"v": 1, "req": req, "verb": "op.status", "input": {"key": "K"}});
    if let Some(t) = token {
        line["token"] = json!(t);
    }
    line
}

#[test]
fn frrd_serves_sessions_and_op_status() {
    let dir = scratch("serve");
    let state = dir.join("state");
    let token = {
        let run = dir.join("run1");
        let _frrd = start(&run, &state);
        let socket = run.join("frrd.sock");
        assert_eq!((mode(&run), mode(&socket)), (0o700, 0o600));
        let hello = json!({"v": 1, "req": "h:1", "event": "frr.session.hello/1",
                           "body": {"versions": [1], "compartment": "ca"}});
        let opened = exchange(&socket, &[hello]);
        assert_eq!(opened.len(), 1, "{opened:?}");
        assert_eq!(opened[0]["event"], "frr.session.hello/1", "{}", opened[0]);
        let token = opened[0]["data"]["token"]
            .as_str()
            .expect("a token")
            .to_owned();

        let gym = json!({"v": 1, "req": "q:2", "verb": "world.list", "input": {}, "token": token});
        let replies = exchange(
            &socket,
            &[
                op_status("q:1", Some(token.as_str())),
                gym,
                op_status("q:3", None),
            ],
        );
        assert_eq!(replies.len(), 3, "{replies:?}");
        assert_eq!(replies[0]["event"], "frr.op.status/1", "{}", replies[0]);
        assert_eq!(replies[0]["data"]["status"], "unresolved");
        assert_eq!(replies[0]["data"]["reason"], "no_row");
        assert_eq!(replies[1]["refusal"]["code"], "RC-333", "{}", replies[1]);
        assert_eq!(replies[1]["exit"], 7);
        assert_eq!(replies[2]["refusal"]["code"], "RC-313", "{}", replies[2]);
        token
    };

    // The state directory carries the session across a restart; the runtime directory is new.
    let run = dir.join("run2");
    let _frrd = start(&run, &state);
    let socket = run.join("frrd.sock");
    assert_eq!((mode(&run), mode(&socket)), (0o700, 0o600));
    let replies = exchange(&socket, &[op_status("q:4", Some(token.as_str()))]);
    assert_eq!(
        replies[0]["data"]["status"], "unresolved",
        "the session survived the restart: {}",
        replies[0]
    );
    let journal = fs::read_to_string(state.join("sessions.journal")).expect("the session journal");
    assert!(
        !journal.contains(&token),
        "the token is never stored in clear"
    );
}

#[test]
fn frrd_refuses_a_bad_command_line() {
    let status = Command::new(env!("CARGO_BIN_EXE_frrd"))
        .args(["--runtime-dir", "/nonexistent-frrd-run"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .expect("frrd runs");
    assert_eq!(
        status.code(),
        Some(2),
        "a missing --state-dir is a usage error"
    );
}

/// BD-0164 parent test 6: BD-0054's `IdemStore` conformance suite passes against the durable
/// store `frrd` opened in its state directory. The suite's rows replay to the same state, and
/// `frrd` starts again on them.
#[test]
fn frrd_idemstore_conformance() {
    let dir = scratch("idem");
    let state = dir.join("state");
    drop(start(&dir.join("run1"), &state));
    let journal = state.join("idem.journal");
    assert!(journal.is_file(), "frrd created {}", journal.display());

    let mut ledger = Ledger::open(&journal, registry()).expect("frrd's journal opens");
    assert_eq!(conformance::run(&mut ledger), Ok(()));
    let after_suite = ledger.state_digest();
    drop(ledger);
    let replayed = Ledger::open(&journal, registry()).expect("the suite's rows replay");
    assert_eq!(
        replayed.state_digest(),
        after_suite,
        "the journal holds every row the suite wrote"
    );
    drop(replayed);

    let run = dir.join("run2");
    let _frrd = start(&run, &state);
    let replies = exchange(&run.join("frrd.sock"), &[op_status("q:1", None)]);
    assert_eq!(replies[0]["refusal"]["code"], "RC-313", "{}", replies[0]);
}

/// BD-0164 parent test 5 (PO-CAB-11): `frrd` links exactly one asupersync package, 0.7.0, so
/// `frr-mcp`'s `=0.6.2` pin and no second runtime reach it.
#[test]
fn frrd_one_asupersync_package() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .args([
            "tree",
            "-p",
            "frr-daemon",
            "-e",
            "normal,build",
            "--offline",
            "--locked",
            "--prefix",
            "none",
        ])
        .current_dir(&repo)
        .output()
        .expect("cargo tree runs");
    assert!(
        out.status.success(),
        "cargo tree: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ids: BTreeSet<String> = String::from_utf8(out.stdout)
        .expect("utf-8")
        .lines()
        .map(|l| l.trim().trim_end_matches(" (*)"))
        .filter(|l| l.starts_with("asupersync "))
        .map(str::to_owned)
        .collect();
    assert_eq!(
        ids,
        BTreeSet::from(["asupersync v0.7.0".to_owned()]),
        "frrd's closure: {ids:?}"
    );
}

fn hello(req: &str) -> Value {
    json!({"v": 1, "req": req, "event": "frr.session.hello/1",
           "body": {"versions": [1], "compartment": "ca"}})
}

/// BD-0164 parent test 4: an expired token is RC-313 with the renew-or-bootstrap intent, never
/// RC-302, and cannot renew; a renew while the token is current keeps the session and replaces
/// the token.
#[test]
fn frrd_expired_token() {
    let dir = scratch("expiry");
    let run = dir.join("run");
    let _frrd = start_with(&run, &dir.join("state"), &["--token-ttl-ms", "1500"]);
    let socket = run.join("frrd.sock");

    let first = exchange(&socket, &[hello("h:1")]);
    let old = first[0]["data"]["token"]
        .as_str()
        .expect("a token")
        .to_owned();
    thread::sleep(Duration::from_millis(2000));
    let renew_old = json!({"v": 1, "req": "r:1", "event": "frr.session.renew/1",
                           "body": {"token": old}});
    let expired = exchange(&socket, &[op_status("q:1", Some(old.as_str())), renew_old]);
    assert_eq!(expired.len(), 2, "{expired:?}");
    for reply in &expired {
        assert_eq!(reply["refusal"]["code"], "RC-313", "{reply}");
        assert_eq!(reply["exit"], 7, "{reply}");
    }
    let intent = &expired[0]["next_actions"][0];
    assert_eq!(intent["intent"], "renew_or_bootstrap", "{}", expired[0]);
    assert_eq!(
        intent["events"],
        json!(["frr.session.renew/1", "frr.session.hello/1"])
    );

    let fresh = exchange(&socket, &[hello("h:2")]);
    let (session, token) = (
        fresh[0]["data"]["session"].clone(),
        fresh[0]["data"]["token"]
            .as_str()
            .expect("a token")
            .to_owned(),
    );
    let renew = json!({"v": 1, "req": "r:2", "event": "frr.session.renew/1",
                       "body": {"token": token}});
    let renewed = exchange(&socket, &[renew]);
    assert_eq!(renewed[0]["event"], "frr.session.renew/1", "{}", renewed[0]);
    assert_eq!(renewed[0]["data"]["session"], session, "the same session");
    let new = renewed[0]["data"]["token"].as_str().expect("a new token");
    assert_ne!(new, token);
    let served = exchange(&socket, &[op_status("q:2", Some(new))]);
    assert_eq!(served[0]["data"]["status"], "unresolved", "{}", served[0]);
}

#[test]
fn frrd_refuses_a_token_ttl_beyond_a_day() {
    for ttl in ["0", "86400001", "soon"] {
        let status = Command::new(env!("CARGO_BIN_EXE_frrd"))
            .args(["--runtime-dir", "/nonexistent-frrd-run", "--state-dir"])
            .arg("/nonexistent-frrd-state")
            .args(["--compartment", "ca", "--token-ttl-ms", ttl])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status()
            .expect("frrd runs");
        assert_eq!(
            status.code(),
            Some(2),
            "--token-ttl-ms {ttl} is a usage error"
        );
    }
}

/// BD-0164 parent test 7 (PO-CAB-4): no error path `frrd` reaches answers exit 1, neither as the
/// process's status nor in a reply envelope.
#[test]
fn frrd_no_exit_1() {
    let dir = scratch("exit1");
    let file = dir.join("a-file");
    fs::write(&file, b"").expect("a plain file");
    let (run, state) = (dir.join("run"), dir.join("state"));
    let under_file = file.join("sub");
    let flags = |pairs: &[(&str, &Path)]| -> Vec<String> {
        pairs
            .iter()
            .flat_map(|(flag, path)| {
                let path = path.to_str().expect("utf-8 path").to_owned();
                [(*flag).to_owned(), path]
            })
            .collect()
    };
    // The bad-state case gets its own runtime directory: a failed start may leave its socket.
    let startup: [(Vec<String>, i32); 4] = [
        (vec![], 2),
        (vec!["--surprise".to_owned()], 2),
        (
            flags(&[
                ("--runtime-dir", dir.join("run-x").as_path()),
                ("--state-dir", under_file.as_path()),
            ]),
            5,
        ),
        (
            flags(&[
                ("--runtime-dir", under_file.as_path()),
                ("--state-dir", state.as_path()),
            ]),
            5,
        ),
    ];
    for (args, want) in startup {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_frrd"));
        cmd.args(&args);
        if args.len() > 2 {
            cmd.args(["--compartment", "ca"]);
        }
        let status = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status()
            .expect("frrd runs");
        assert_eq!(status.code(), Some(want), "frrd {args:?}");
    }

    let _frrd = start(&run, &state);
    let socket = run.join("frrd.sock");
    let opened = exchange(&socket, &[hello("h:1")]);
    let token = opened[0]["data"]["token"].as_str().expect("a token");
    let verb = |req: &str, verb: &str, input: Value, token: Option<&str>| {
        let mut line = json!({"v": 1, "req": req, "verb": verb, "input": input});
        if let Some(t) = token {
            line["token"] = json!(t);
        }
        line.to_string()
    };
    let lines = [
        "not json".to_owned(),
        json!({"v": 1}).to_string(),
        "x".repeat(frr_daemon::socket::MAX_LINE_BYTES + 1),
        verb("q:1", "no.such.verb", json!({}), Some(token)),
        verb("q:2", "world.list", json!({}), None),
        verb("q:3", "world.list", json!({}), Some("frr-token-forged")),
        verb("q:4", "world.list", json!({}), Some(token)),
        verb("q:5", "op.status", json!({}), Some(token)),
        json!({"v": 1, "req": "h:2", "event": "frr.session.hello/1",
               "body": {"versions": [99], "compartment": "ca"}})
        .to_string(),
        json!({"v": 1, "req": "h:3", "event": "frr.session.hello/1",
               "body": {"versions": [1], "compartment": "elsewhere"}})
        .to_string(),
        json!({"v": 1, "req": "r:1", "event": "frr.session.renew/1", "body": {}}).to_string(),
        json!({"v": 1, "req": "e:1", "event": "frr.session.nope/1", "body": {}}).to_string(),
    ];
    let mut stream = UnixStream::connect(&socket).expect("connect");
    for line in &lines {
        writeln!(stream, "{line}").expect("write");
    }
    stream
        .shutdown(std::net::Shutdown::Write)
        .expect("shutdown write");
    let replies: Vec<Value> = BufReader::new(stream)
        .lines()
        .map(|l| serde_json::from_str(&l.expect("a reply line")).expect("each reply is JSON"))
        .collect();
    assert_eq!(
        replies.len(),
        lines.len(),
        "one reply per line: {replies:?}"
    );
    let mut exits = BTreeSet::new();
    for reply in &replies {
        let exit = reply["exit"].as_u64().expect("every reply carries an exit");
        assert_ne!(exit, 1, "{reply}");
        exits.insert(exit);
    }
    assert!(
        exits.contains(&2) && exits.contains(&7),
        "both usage and refusal paths were reached: {exits:?}"
    );
}

/// BD-0164 parent test 1 (PO-CAB-9): two grants on one uid open two sessions with their own
/// principal and compartment. Under one key each sees only its own row; asking for the other's
/// request is RC-302 at exit 7; and the store is unchanged.
#[test]
fn frrd_two_principals_isolated() {
    let dir = scratch("two");
    let state = dir.join("state");
    fs::create_dir_all(&state).expect("state directory");
    let uid = fs::metadata(&state).expect("metadata").uid();
    let caps: BTreeSet<String> = registry()
        .verbs
        .iter()
        .flat_map(|entry| entry.verb.caps.0.iter().cloned())
        .collect();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock after 1970")
        .as_millis();
    let expires_ms = u64::try_from(now).expect("milliseconds fit") + 600_000;
    let (a, b) = (PrincipalId::new(1), PrincipalId::new(2));

    // The launcher's side, before frrd starts: one grant per principal on this uid, and one
    // committed row per scope under the same key.
    let secrets = {
        let journal = state.join("sessions.journal");
        let mut sessions = Sessions::open(ProfileKind::Development, TOKEN_TTL_MS, &journal)
            .expect("the session journal");
        [(a, "ca"), (b, "cb")].map(|(principal, compartment)| {
            let grant = Grant {
                peer_uid: uid,
                principal,
                compartment: compartment.to_owned(),
                profile: ProfileKind::Development,
                caps: caps.clone(),
                expires_ms,
            };
            sessions.provision(grant).expect("a grant")
        })
    };
    let ledger_path = state.join("idem.journal");
    let before = {
        let mut ledger = Ledger::open(&ledger_path, registry()).expect("the ledger");
        for (principal, compartment, session) in [(a, "ca", "s:a"), (b, "cb", "s:b")] {
            let scope = KeyScope {
                principal,
                compartment: compartment.to_owned(),
                session: session.to_owned(),
                world_generation: 1,
                verb: VerbName("decide.commit".to_owned()),
            };
            let receipt = json!({"event": "frr.decide.commit/1", "data": {"session": session}});
            ledger.record(
                &scope,
                &idem_key("K"),
                &Digest::hash(session.as_bytes()),
                DurableDisposition::Committed,
                receipt.to_string().as_bytes(),
            );
        }
        ledger.state_digest()
    };

    let run = dir.join("run");
    let frrd = start_with(&run, &state, &["--entitle", "2:cb"]);
    let socket = run.join("frrd.sock");
    let open = |req: &str, grant: &str| {
        let line = json!({"v": 1, "req": req, "event": "frr.session.hello/1",
                          "body": {"versions": [1], "grant": grant}});
        exchange(&socket, &[line]).remove(0)
    };
    let (ha, hb) = (open("h:a", &secrets[0]), open("h:b", &secrets[1]));
    for (hello, principal, compartment) in [(&ha, 1, "ca"), (&hb, 2, "cb")] {
        assert_eq!(hello["event"], "frr.session.hello/1", "{hello}");
        assert_eq!(hello["data"]["principal"], principal, "{hello}");
        assert_eq!(hello["data"]["compartment"], compartment, "{hello}");
    }
    let ta = ha["data"]["token"].as_str().expect("A's token");
    let tb = hb["data"]["token"].as_str().expect("B's token");

    let ra = exchange(&socket, &[op_status("q:a", Some(ta))]).remove(0);
    let rb = exchange(&socket, &[op_status("q:b", Some(tb))]).remove(0);
    for (reply, session) in [(&ra, "s:a"), (&rb, "s:b")] {
        assert_eq!(reply["data"]["status"], "resolved", "{reply}");
        assert_eq!(reply["data"]["request"]["session"], session, "{reply}");
    }
    let theirs = ra["data"]["request"]["request_ref"]
        .as_str()
        .expect("A's request reference");
    let cross = json!({"v": 1, "req": "q:x", "verb": "op.status",
                       "input": {"request_ref": theirs}, "token": tb});
    let cross = exchange(&socket, &[cross]).remove(0);
    assert_eq!(cross["refusal"]["code"], "RC-302", "{cross}");
    assert_eq!(cross["exit"], 7, "{cross}");
    assert!(!cross.to_string().contains("s:a"), "{cross}");

    drop(frrd);
    let after = Ledger::open(&ledger_path, registry()).expect("the ledger reopens");
    assert_eq!(after.state_digest(), before, "op.status changed the store");
}

/// BD-0164 parent test 2: a session, and the commit made under it, survive an `frrd` restart.
/// After the restart the old token is still served, op.status returns the original committed
/// disposition without adding a row, and a renew keeps the same session id.
///
/// `frrd` serves no committing verb yet (its dispatcher is Closed), so the commit is a row the
/// test writes into `frrd`'s own ledger while `frrd` is stopped. Re-sending the commit itself as
/// an exact retry waits for a committing verb.
#[test]
fn frrd_restart_resumes_session() {
    let dir = scratch("restart");
    let state = dir.join("state");
    let (session, token, principal) = {
        let run = dir.join("run1");
        let _frrd = start(&run, &state);
        let opened = exchange(&run.join("frrd.sock"), &[hello("h:1")]).remove(0);
        assert_eq!(opened["event"], "frr.session.hello/1", "{opened}");
        let data = &opened["data"];
        let principal = data["principal"].as_u64().expect("a principal");
        (
            data["session"].as_str().expect("a session id").to_owned(),
            data["token"].as_str().expect("a token").to_owned(),
            PrincipalId::new(u32::try_from(principal).expect("a u32 principal")),
        )
    };

    let ledger_path = state.join("idem.journal");
    let before = {
        let mut ledger = Ledger::open(&ledger_path, registry()).expect("the ledger");
        let scope = KeyScope {
            principal,
            compartment: "ca".to_owned(),
            session: session.clone(),
            world_generation: 1,
            verb: VerbName("decide.commit".to_owned()),
        };
        let receipt = json!({"event": "frr.decide.commit/1", "data": {"session": session}});
        ledger.record(
            &scope,
            &idem_key("K"),
            &Digest::hash(session.as_bytes()),
            DurableDisposition::Committed,
            receipt.to_string().as_bytes(),
        );
        ledger.state_digest()
    };

    let run = dir.join("run2");
    let frrd = start(&run, &state);
    let socket = run.join("frrd.sock");
    let status = exchange(&socket, &[op_status("q:1", Some(token.as_str()))]).remove(0);
    assert_eq!(status["data"]["status"], "resolved", "{status}");
    assert_eq!(
        status["data"]["request"]["session"],
        session.as_str(),
        "{status}"
    );
    assert_eq!(
        status["data"]["disposition"]["kind"], "committed",
        "{status}"
    );
    let renew = json!({"v": 1, "req": "r:1", "event": "frr.session.renew/1",
                       "body": {"token": token}});
    let renewed = exchange(&socket, &[renew]).remove(0);
    assert_eq!(renewed["event"], "frr.session.renew/1", "{renewed}");
    assert_eq!(
        renewed["data"]["session"],
        session.as_str(),
        "the same session"
    );

    drop(frrd);
    let after = Ledger::open(&ledger_path, registry()).expect("the ledger reopens");
    assert_eq!(after.state_digest(), before, "op.status added a row");
}

/// BD-0164 parent test 3: an admission denial through `frrd` is typed (RC-617, exit 4,
/// `retry: after{ms}` with ms > 0) and the denied request does not run.
///
/// Input deviation: `frrd` serves one connection at a time and runs no jobs yet (its dispatcher
/// is Closed), so every admitted call settles before the next one and the per-principal inflight
/// permit cannot saturate. The test exhausts the same principal's rate tokens instead (100 per
/// second in `AdmissionConfig::reference_default`), which goes through the same reserve-or-deny
/// step in front of the call.
#[test]
fn frrd_admission_refusal_typed() {
    const LINES: usize = 1000;
    let dir = scratch("admission");
    let run = dir.join("run");
    let _frrd = start(&run, &dir.join("state"));
    let socket = run.join("frrd.sock");
    let opened = exchange(&socket, &[hello("h:1")]).remove(0);
    let token = opened["data"]["token"]
        .as_str()
        .expect("a token")
        .to_owned();

    // A writer thread sends while this thread drains the replies, so no socket buffer fills.
    let stream = UnixStream::connect(&socket).expect("connect");
    let mut writer = stream.try_clone().expect("a second handle");
    let lines: Vec<String> = (0..LINES)
        .map(|n| op_status(&format!("q:{n}"), Some(token.as_str())).to_string())
        .collect();
    let sender = thread::spawn(move || {
        for line in lines {
            writeln!(writer, "{line}").expect("write");
        }
        writer
            .shutdown(std::net::Shutdown::Write)
            .expect("shutdown write");
    });
    let replies: Vec<Value> = BufReader::new(stream)
        .lines()
        .map(|l| serde_json::from_str(&l.expect("a reply line")).expect("each reply is JSON"))
        .collect();
    sender.join().expect("the writer");
    assert_eq!(replies.len(), LINES);

    let denied: Vec<&Value> = replies
        .iter()
        .filter(|r| r.get("refusal").is_some())
        .collect();
    assert!(
        !denied.is_empty(),
        "{LINES} op.status lines never ran out of rate tokens"
    );
    for reply in &denied {
        assert_eq!(reply["refusal"]["code"], "RC-617", "{reply}");
        assert_eq!(reply["exit"], 4, "{reply}");
        assert_eq!(reply["refusal"]["retry"]["kind"], "after", "{reply}");
        let ms = reply["refusal"]["retry"]["ms"].as_u64();
        assert!(ms.is_some_and(|ms| ms > 0), "retry after {ms:?}: {reply}");
        assert!(
            reply["data"]["status"].is_null(),
            "a denied line was answered: {reply}"
        );
    }
    let served = replies
        .iter()
        .filter(|r| r["data"]["status"] == "unresolved")
        .count();
    assert_eq!(
        served + denied.len(),
        LINES,
        "each line is served or denied"
    );
    assert!(
        served >= 100,
        "the first window's tokens were served: {served}"
    );

    thread::sleep(Duration::from_millis(1100));
    let again = exchange(&socket, &[op_status("q:again", Some(token.as_str()))]).remove(0);
    assert_eq!(
        again["data"]["status"], "unresolved",
        "a later window admits again: {again}"
    );
}
