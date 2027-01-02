//! BD-0164.1 unit tests 1–7 over a real Unix socket: the listener runs on an asupersync
//! current-thread runtime inside a `DaemonRegion`, the client is a plain blocking std socket on its
//! own thread.
use std::cell::RefCell;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener as StdListener, UnixStream as StdStream};
use std::path::{Path, PathBuf};
use std::thread;

use asupersync::Budget;
use asupersync::runtime::{Runtime, RuntimeBuilder};
use frr_core::ids::PrincipalId;
use frr_daemon::session::{Gate, Principals, Sessions, TOKEN_TTL_MS};
use frr_daemon::socket::{
    Accepted, DIR_MODE, Dispatch, JobHandle, Listener, MAX_LINE_BYTES, Peer, Profile, ProfileKind,
    Request, SOCKET_MODE, SOCKET_NAME, SetupError, Stats, VERBS_TOML, own_uid, registry,
};
use frr_runtime::region::DaemonRegion;
use frr_verbs::Registry;
use serde_json::{Value, json};

fn runtime() -> Runtime {
    RuntimeBuilder::current_thread()
        .blocking_threads(1, 1)
        .build()
        .expect("current-thread runtime")
}

fn daemon(rt: &Runtime) -> DaemonRegion {
    DaemonRegion::new(&rt.handle().request_cx_with_budget(Budget::INFINITE))
        .expect("DaemonRegion constructs")
}

#[path = "support/socket_dir.rs"]
mod socket_dir;
use socket_dir::scratch;

#[test]
fn long_worker_temp_paths_still_bind_private_sockets() {
    let base = std::env::temp_dir().join("é".repeat(70));
    let dir = socket_dir::scratch_in(&base, "deep");
    assert!(!dir.starts_with(&base));
    assert_eq!(mode(&dir), DIR_MODE);
    let rt = runtime();
    let daemon = daemon(&rt);
    rt.block_on(async {
        let listener = Listener::bind_development(&daemon, &dir.join("run1"))
            .await
            .expect("short private path binds");
        assert_eq!(mode(listener.path()), SOCKET_MODE);
        eprintln!(
            "{}-byte base, {}-byte bound socket",
            base.as_os_str().len(),
            listener.path().as_os_str().len()
        );
    });
}

fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path).expect("metadata").mode() & 0o777
}

/// Echoes inline calls and records submitted jobs.
#[derive(Default)]
struct Echo {
    submitted: RefCell<Vec<String>>,
}

impl Dispatch for Echo {
    fn call(&self, _peer: Peer, request: &Request<'_>) -> Value {
        json!({"v": 1, "event": "test.echo/1", "req": request.req, "exit": 0,
               "data": {"verb": request.entry.verb.name.0}})
    }

    fn submit(&self, _peer: Peer, handle: &JobHandle, request: &Request<'_>) {
        self.submitted
            .borrow_mut()
            .push(format!("{} {}", handle.id, request.req));
    }
}

/// Accept one admitted connection and serve it to EOF.
async fn serve_one(
    listener: &Listener,
    daemon: &DaemonRegion,
    registry: &Registry,
    dispatch: &dyn Dispatch,
) -> Stats {
    let mut stats = Stats::default();
    match listener.accept(daemon, &mut stats).await.expect("accept") {
        Accepted::Admitted(mut conn) => conn
            .serve(registry, dispatch, &mut stats)
            .await
            .expect("serve"),
        Accepted::Refused { uid } => panic!("own uid {uid} refused"),
    }
    stats
}

/// Write `input`, close the write side, and return every reply line.
fn exchange(path: PathBuf, input: Vec<u8>) -> thread::JoinHandle<Vec<Value>> {
    thread::spawn(move || {
        let mut s = StdStream::connect(path).expect("connect");
        s.write_all(&input).expect("write");
        s.shutdown(std::net::Shutdown::Write)
            .expect("shutdown write");
        let mut text = String::new();
        s.read_to_string(&mut text).expect("read replies");
        text.lines()
            .map(|l| serde_json::from_str(l).expect("each reply is one JSON line"))
            .collect()
    })
}

fn request(req: &str, verb: &str) -> String {
    format!("{{\"v\":1,\"req\":\"{req}\",\"verb\":\"{verb}\",\"input\":{{}}}}\n")
}

/// Test 1. The connection is closed before the first envelope is read; the parse counter stays 0.
#[test]
fn socket_rejects_unregistered_peer() {
    let rt = runtime();
    let daemon = daemon(&rt);
    let own = own_uid().expect("uid");
    let path = scratch("reject").join(SOCKET_NAME);
    rt.block_on(async {
        let profile = Profile::deployed([own.wrapping_add(1)]);
        let listener = Listener::bind(&daemon, &path, profile).await.expect("bind");
        let client = thread::spawn({
            let path = path.clone();
            move || {
                let mut s = StdStream::connect(path).expect("connect");
                // The write may land in the kernel buffer or fail once the daemon closes; either way
                // no reply may come back.
                let _ = s.write_all(request("q:1", "world.list").as_bytes());
                let mut rest = Vec::new();
                let _ = s.read_to_end(&mut rest);
                rest
            }
        });
        let mut stats = Stats::default();
        let accepted = listener.accept(&daemon, &mut stats).await.expect("accept");
        assert!(matches!(accepted, Accepted::Refused { uid } if uid == own));
        drop(accepted);
        assert!(
            client.join().expect("client").is_empty(),
            "no reply to a refused peer"
        );
        assert_eq!(
            (stats.rejected, stats.accepted, stats.lines, stats.parsed),
            (1, 0, 0, 0)
        );
    });
}

/// Test 2. Runtime dir 0700 and socket 0600 on a clean start; startup fails on a wider
/// pre-existing socket.
#[test]
fn socket_dev_modes() {
    let rt = runtime();
    let daemon = daemon(&rt);
    let dir = scratch("modes").join("run");
    rt.block_on(async {
        let listener = Listener::bind_development(&daemon, &dir)
            .await
            .expect("clean development start");
        assert_eq!(mode(&dir), DIR_MODE);
        assert_eq!(mode(listener.path()), SOCKET_MODE);
        assert_eq!(listener.path(), dir.join(SOCKET_NAME));
        assert!(listener.profile().admits(own_uid().expect("uid")));
        drop(listener);
        assert!(
            fs::symlink_metadata(dir.join(SOCKET_NAME)).is_err(),
            "a stopped listener removes its own socket"
        );
        Listener::bind_development(&daemon, &dir)
            .await
            .expect("a clean restart reuses the 0700 directory");
    });

    let wide = scratch("wide").join("run");
    fs::create_dir_all(&wide).expect("dir");
    fs::set_permissions(&wide, fs::Permissions::from_mode(DIR_MODE)).expect("chmod dir");
    let stale = wide.join(SOCKET_NAME);
    drop(StdListener::bind(&stale).expect("plant a socket"));
    fs::set_permissions(&stale, fs::Permissions::from_mode(0o666)).expect("widen it");
    rt.block_on(async {
        let err = Listener::bind_development(&daemon, &wide).await.err();
        assert!(
            matches!(err, Some(SetupError::WideSocket { mode: 0o666, .. })),
            "{err:?}"
        );
    });
    assert_eq!(
        mode(&stale),
        0o666,
        "frrd never touches the socket it refused"
    );
}

fn peer_check_reads_the_connecting_uid() {
    let rt = runtime();
    let daemon = daemon(&rt);
    let own = own_uid().expect("uid");
    let path = scratch("peer").join(SOCKET_NAME);
    rt.block_on(async {
        let listener = Listener::bind(&daemon, &path, Profile::development(own))
            .await
            .expect("bind");
        let client = thread::spawn({
            let path = path.clone();
            move || drop(StdStream::connect(path).expect("connect"))
        });
        let mut stats = Stats::default();
        match listener.accept(&daemon, &mut stats).await.expect("accept") {
            Accepted::Admitted(conn) => assert_eq!(conn.peer_uid(), own),
            Accepted::Refused { uid } => panic!("refused own uid {uid}"),
        }
        client.join().expect("client");
    });
}

/// Test 3 (Linux lane): `SO_PEERCRED` returns the connecting uid.
#[cfg(target_os = "linux")]
#[test]
fn socket_peer_check_linux() {
    peer_check_reads_the_connecting_uid();
}

/// Test 3 (macOS lane): `getpeereid` returns the connecting uid.
#[cfg(target_os = "macos")]
#[test]
fn socket_peer_check_macos() {
    peer_check_reads_the_connecting_uid();
}

/// Test 4. Two envelopes on two lines answer with their own ids, a partial line waits, and a line
/// over the cap is refused as malformed (exit 2, no refusal code).
#[test]
fn socket_ndjson_framing() {
    let rt = runtime();
    let daemon = daemon(&rt);
    let path = scratch("frame").join(SOCKET_NAME);
    let echo = Echo::default();
    rt.block_on(async {
        let listener = Listener::bind(&daemon, &path, Profile::development(own_uid().unwrap()))
            .await
            .expect("bind");
        let client = thread::spawn({
            let path = path.clone();
            move || {
                let s = StdStream::connect(path).expect("connect");
                let mut w = s.try_clone().expect("clone");
                let mut r = BufReader::new(s);
                let partial = request("q:c", "world.list");
                let (head, tail) = partial.split_at(10);
                let first = format!(
                    "{}{}{head}",
                    request("q:a", "world.list"),
                    request("q:b", "world.show")
                );
                w.write_all(first.as_bytes()).expect("write");
                let mut lines = Vec::new();
                for _ in 0..2 {
                    let mut line = String::new();
                    r.read_line(&mut line).expect("reply");
                    lines.push(line);
                }
                // Both replies arrived while the third line is still partial.
                w.write_all(tail.as_bytes()).expect("finish partial");
                let mut over = vec![b'x'; MAX_LINE_BYTES + 1];
                over.push(b'\n');
                w.write_all(&over).expect("oversize");
                w.write_all(request("q:d", "world.list").as_bytes())
                    .expect("after oversize");
                w.shutdown(std::net::Shutdown::Write).expect("shutdown");
                let mut rest = String::new();
                r.read_to_string(&mut rest).expect("rest");
                lines.extend(rest.lines().map(|l| format!("{l}\n")));
                lines
                    .iter()
                    .map(|l| serde_json::from_str::<Value>(l).expect("JSON line"))
                    .collect::<Vec<_>>()
            }
        });
        let stats = serve_one(&listener, &daemon, registry(), &echo).await;
        let replies = client.join().expect("client");
        let reqs: Vec<&str> = replies.iter().map(|v| v["req"].as_str().unwrap()).collect();
        assert_eq!(reqs, ["q:a", "q:b", "q:c", "", "q:d"]);
        assert_eq!(replies[1]["data"]["verb"], "world.show");
        let over = &replies[3];
        assert_eq!(
            (over["event"].as_str(), over["exit"].as_u64()),
            (Some("frr.usage/1"), Some(2))
        );
        assert!(over.get("refusal").is_none());
        assert_eq!((stats.lines, stats.parsed, stats.usage), (5, 4, 1));
    });
}

/// Test 5. A schema-invalid request is a usage error: exit 2, no refusal code.
#[test]
fn socket_malformed_exit2() {
    let rt = runtime();
    let daemon = daemon(&rt);
    let path = scratch("malformed").join(SOCKET_NAME);
    let echo = Echo::default();
    rt.block_on(async {
        let listener = Listener::bind(&daemon, &path, Profile::development(own_uid().unwrap()))
            .await
            .expect("bind");
        let bad =
            b"{\"v\":1,\"req\":\"q:1\",\"verb\":\"world.list\",\"input\":{\"nope\":1}}\nnot json\n";
        let client = exchange(path.clone(), bad.to_vec());
        let stats = serve_one(&listener, &daemon, registry(), &echo).await;
        let replies = client.join().expect("client");
        assert_eq!(replies.len(), 2);
        for (reply, (req, error)) in replies
            .iter()
            .zip([("q:1", "bad_input"), ("", "malformed")])
        {
            assert_eq!(reply["exit"], 2);
            assert!(reply.get("refusal").is_none());
            assert_eq!(
                (reply["req"].as_str(), reply["data"]["error"].as_str()),
                (Some(req), Some(error))
            );
        }
        assert_eq!(stats.usage, 2);
    });
}

/// Test 6. A verb absent from `registries/verbs.toml` is a usage error and is never dispatched.
#[test]
fn socket_unknown_verb_exit2() {
    let rt = runtime();
    let daemon = daemon(&rt);
    let path = scratch("unknown").join(SOCKET_NAME);
    let echo = Echo::default();
    rt.block_on(async {
        let listener = Listener::bind(&daemon, &path, Profile::development(own_uid().unwrap()))
            .await
            .expect("bind");
        let client = exchange(path.clone(), request("q:1", "world.teleport").into_bytes());
        serve_one(&listener, &daemon, registry(), &echo).await;
        let replies = client.join().expect("client");
        assert_eq!(replies.len(), 1);
        assert_eq!(replies[0]["exit"], 2);
        assert_eq!(replies[0]["data"]["error"], "unknown_verb");
        assert!(replies[0].get("refusal").is_none());
        assert_ne!(
            replies[0]["event"], "test.echo/1",
            "an unknown verb never reaches dispatch"
        );
    });
}

/// Test 7. A `Job`-ruled verb is answered with a job handle on its own line, and the connection
/// keeps serving other request ids.
#[test]
fn socket_long_call_job_handle() {
    let needle = "name = \"world.list\"\n";
    assert!(VERBS_TOML.contains(needle));
    let text = VERBS_TOML.replacen(needle, &format!("{needle}job_retry_after_ms = 250\n"), 1);
    let jobs = Registry::parse(&text).expect("registry with one Job-ruled verb");
    let rt = runtime();
    let daemon = daemon(&rt);
    let path = scratch("job").join(SOCKET_NAME);
    let echo = Echo::default();
    rt.block_on(async {
        let listener = Listener::bind(&daemon, &path, Profile::development(own_uid().unwrap()))
            .await
            .expect("bind");
        let input = format!(
            "{}{}{}",
            request("q:1", "world.list"),
            request("q:2", "world.show"),
            request("q:3", "world.list")
        );
        let client = exchange(path.clone(), input.into_bytes());
        let stats = serve_one(&listener, &daemon, &jobs, &echo).await;
        let replies = client.join().expect("client");
        let reqs: Vec<&str> = replies.iter().map(|v| v["req"].as_str().unwrap()).collect();
        assert_eq!(reqs, ["q:1", "q:2", "q:3"]);
        assert_eq!(replies[0]["event"], "frr.job/1");
        assert_eq!(
            replies[0]["data"],
            json!({"verb": "world.list", "job": "job:1", "retry_after_ms": 250})
        );
        assert_eq!(
            replies[1]["event"], "test.echo/1",
            "an inline call is served between jobs"
        );
        assert_eq!(replies[2]["data"]["job"], "job:2");
        assert_eq!(*echo.submitted.borrow(), ["job:1 q:1", "job:2 q:3"]);
        assert_eq!(stats.jobs, 2);
    });
}

/// BD-0038. Use the actual registry row over the socket. The dispatch
/// recorder only observes admission and scheduling, never a replay result.
#[test]
fn replay_requires_both_release_digests_and_a_wire_key() {
    let rt = runtime();
    let daemon = daemon(&rt);
    let path = scratch("replay").join(SOCKET_NAME);
    let echo = Echo::default();
    rt.block_on(async {
        let listener = Listener::bind(&daemon, &path, Profile::development(own_uid().unwrap()))
            .await
            .unwrap();
        let mut bytes = Vec::new();
        let pair = json!({
            "old": format!("b3:{}", "a".repeat(64)),
            "new": format!("b3:{}", "b".repeat(64)),
            "key": "frozen"
        });
        for field in ["old", "new", "key", "complete"] {
            let mut input = pair.clone();
            input.as_object_mut().unwrap().remove(field);
            let record = json!({"v":1,"req":field,"verb":"net.replay","input":input});
            bytes.extend_from_slice(record.to_string().as_bytes());
            bytes.push(b'\n');
        }
        let client = exchange(path.clone(), bytes);
        let stats = serve_one(&listener, &daemon, registry(), &echo).await;
        let replies = client.join().unwrap();
        eprintln!("release-pair NDJSON replies {replies:?}");
        assert_eq!(replies.len(), 4);
        for (row, missing) in replies.iter().zip(["old", "new", "key"]) {
            assert_eq!(row["req"], missing);
            assert_eq!(row["exit"], 2);
            assert_eq!(row["data"]["error"], "bad_input");
        }
        assert_eq!(replies[3]["event"], "frr.job/1");
        assert_eq!(replies[3]["data"]["verb"], "net.replay");
        assert_eq!(*echo.submitted.borrow(), ["job:1 complete"]);
        assert_eq!((stats.jobs, stats.usage), (1, 3));
    });
}

/// BD-0164.2 over a real socket: a development hello opens a session, its token admits a verb, a
/// request without a token is RC-313 and one naming another compartment's world is RC-302.
#[test]
fn session_gate_over_the_socket() {
    let rt = runtime();
    let daemon = daemon(&rt);
    let own = own_uid().expect("uid");
    let dir = scratch("gate").join("run");
    rt.block_on(async {
        let listener = Listener::bind_development(&daemon, &dir)
            .await
            .expect("bind");
        let mut principals = Principals::default();
        principals.entitle(PrincipalId::new(1), "ca", ["desk:read"]);
        principals.assign_world("w:a", "ca");
        principals.assign_world("w:b", "cb");
        let journal = dir.join("sessions.journal");
        let sessions = Sessions::open(ProfileKind::Development, TOKEN_TTL_MS, &journal)
            .expect("journal")
            .with_development_principal(own, PrincipalId::new(1));
        let gate = Gate::new(sessions, principals, Echo::default(), || 1_000);
        let client = thread::spawn({
            let path = listener.path().to_owned();
            move || {
                let mut w = StdStream::connect(path).expect("connect");
                let mut lines = BufReader::new(w.try_clone().expect("clone"));
                let mut ask = |line: Value| -> Value {
                    w.write_all(format!("{line}\n").as_bytes()).expect("write");
                    let mut reply = String::new();
                    lines.read_line(&mut reply).expect("read");
                    serde_json::from_str(&reply).expect("one JSON reply")
                };
                let hello = ask(json!({"v": 1, "req": "h:1", "event": "frr.session.hello/1",
                                       "body": {"versions": [1], "compartment": "ca"}}));
                let token = hello["data"]["token"].as_str().expect("a token").to_owned();
                let pending = |req: &str, world: &str, token: Option<&str>| {
                    let mut line = json!({"v": 1, "req": req, "verb": "desk.pending",
                                          "input": {"world": world}});
                    if let Some(t) = token {
                        line["token"] = json!(t);
                    }
                    line
                };
                let ok = ask(pending("q:1", "w:a", Some(token.as_str())));
                let missing = ask(pending("q:2", "w:a", None));
                let foreign = ask(pending("q:3", "w:b", Some(token.as_str())));
                (hello, ok, missing, foreign)
            }
        });
        serve_one(&listener, &daemon, registry(), &gate).await;
        let (hello, ok, missing, foreign) = client.join().expect("client");
        assert_eq!(hello["event"], "frr.session.hello/1");
        assert_eq!(hello["exit"], 0);
        assert_eq!(hello["data"]["session"], "s:1");
        assert_eq!(ok["event"], "test.echo/1");
        assert_eq!(ok["req"], "q:1");
        assert_eq!(missing["refusal"]["code"], "RC-313");
        assert_eq!(missing["exit"], 7);
        assert_eq!(foreign["refusal"]["code"], "RC-302");
        let journal = fs::read_to_string(&journal).expect("journal");
        let token = hello["data"]["token"].as_str().expect("a token");
        assert!(
            !journal.contains(token),
            "the journal keeps the digest only"
        );
    });
}
