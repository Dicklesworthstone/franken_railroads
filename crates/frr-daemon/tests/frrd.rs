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
use std::time::{Duration, Instant};

use frr_daemon::opstatus::Ledger;
use frr_daemon::socket::registry;
use frr_verbs::idem::conformance;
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
