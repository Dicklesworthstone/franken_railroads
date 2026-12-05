//! BD-0054 client-side tests 9–13: key rules, the request journal, exact retry and restart recovery,
//! against the real journal directory and scripted transports.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use frr_cli::journal::{
    Client, ClientError, Journal, JournalError, KeyError, Recovery, StatusMatch, Transport,
    TransportError, check_key,
};
use frr_cli::{Context, run_guarded};
use serde_json::Value;

fn fresh_dir(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let d = std::env::temp_dir().join(format!(
        "frr-journal-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&d).expect("temp dir");
    d
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Call {
    Send(Vec<u8>),
    Status(Option<String>, Option<String>),
}

/// A transport that records every call and answers from a script.
struct Scripted {
    calls: Rc<RefCell<Vec<Call>>>,
    send_results: Vec<Result<Vec<u8>, TransportError>>,
    status: Vec<StatusMatch>,
    /// When set, `send` checks that the request is already journaled in this directory.
    journal_dir: Option<PathBuf>,
    journaled_at_send: Rc<RefCell<Option<bool>>>,
}

impl Scripted {
    fn new(send_results: Vec<Result<Vec<u8>, TransportError>>) -> Self {
        Self {
            calls: Rc::default(),
            send_results,
            status: vec![],
            journal_dir: None,
            journaled_at_send: Rc::default(),
        }
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn journaled(dir: &Path, request: &[u8]) -> bool {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|f| {
            std::fs::read_to_string(f.path())
                .ok()
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                .is_some_and(|v| v["request_hex"] == Value::String(hex(request)))
        })
}

impl Transport for Scripted {
    fn send(&mut self, request: &[u8]) -> Result<Vec<u8>, TransportError> {
        if let Some(d) = &self.journal_dir {
            *self.journaled_at_send.borrow_mut() = Some(journaled(d, request));
        }
        self.calls.borrow_mut().push(Call::Send(request.to_vec()));
        if self.send_results.is_empty() {
            Err(TransportError::Unavailable("script exhausted".into()))
        } else {
            self.send_results.remove(0)
        }
    }

    fn op_status(
        &mut self,
        request_ref: Option<&str>,
        key: Option<&str>,
    ) -> Result<Vec<StatusMatch>, TransportError> {
        self.calls.borrow_mut().push(Call::Status(
            request_ref.map(str::to_owned),
            key.map(str::to_owned),
        ));
        Ok(self.status.clone())
    }
}

const REQUEST: &[u8] = br#"{"verb":"decide.commit","dp":"dp:x","expect_rev":5}"#;

/// Test 9: without `--key` every `Fresh` intent gets its own random 128-bit key; a 129-byte or
/// non-printable `--key` is a usage error (exit 2).
#[test]
fn client_key_rules() {
    let home = fresh_dir("keys");
    let j = Journal::open(&home, "p1", "c1").unwrap();
    let mut c = Client {
        journal: &j,
        transport: Scripted::new(vec![Ok(vec![]), Ok(vec![])]),
        session: "s1".into(),
        world_generation: 1,
    };
    let (r1, _) = c.submit("decide.commit", REQUEST, None, None).unwrap();
    let (r2, _) = c.submit("decide.commit", REQUEST, None, None).unwrap();
    let (k1, k2) = (j.load(&r1).unwrap().key, j.load(&r2).unwrap().key);
    assert_ne!(k1, k2, "two intents, two keys");
    for k in [&k1, &k2] {
        assert_eq!(k.len(), 32, "128 bits as hex");
        assert!(k.bytes().all(|b| b.is_ascii_hexdigit()));
    }
    assert_eq!(check_key(&"k".repeat(128)), Ok(()));
    assert_eq!(check_key(&"k".repeat(129)), Err(KeyError::TooLong(129)));
    assert_eq!(check_key("ab\u{1}c"), Err(KeyError::NotPrintable));
    assert_eq!(check_key("a b"), Err(KeyError::NotPrintable));
    assert!(matches!(
        c.submit("decide.commit", REQUEST, Some(&"k".repeat(129)), None),
        Err(ClientError::BadKey(_))
    ));

    let ctx = Context {
        stdout_tty: false,
        frr_robot: None,
        cwd: home.clone(),
        state_home: Some(home.clone()),
    };
    let run = |args: &[&str]| {
        run_guarded(
            &args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
            &ctx,
        )
    };
    let long = "k".repeat(129);
    assert_eq!(run(&["decide", "commit", "dp:x", "--key", &long]).exit, 2);
    assert_eq!(
        run(&["decide", "commit", "dp:x", "--key", "ab\u{1}"]).exit,
        2
    );
    assert_eq!(
        run(&["decide", "commit", "dp:x", "--key", "retry-7"]).exit,
        4,
        "a valid key reaches the M0 refusal (RC-612)"
    );
}

/// Test 10: when the first socket write fails, the journal entry (canonical bytes, scoped key,
/// session, world generation) is already on disk.
#[test]
fn client_journals_before_send() {
    let home = fresh_dir("before-send");
    let j = Journal::open(&home, "p1", "c1").unwrap();
    let mut t = Scripted::new(vec![Err(TransportError::Unavailable(
        "injected fault at first write".into(),
    ))]);
    t.journal_dir = Some(j.dir().to_path_buf());
    let seen = t.journaled_at_send.clone();
    let mut c = Client {
        journal: &j,
        transport: t,
        session: "s9".into(),
        world_generation: 4,
    };
    let err = c
        .submit("decide.commit", REQUEST, Some("key-10"), Some(5))
        .unwrap_err();
    assert_eq!(*seen.borrow(), Some(true), "journaled before the write");
    let ClientError::Transport { request_ref, .. } = err else {
        panic!("{err:?}")
    };
    let e = j.load(&request_ref).unwrap();
    assert_eq!(
        (
            e.request.as_slice(),
            e.key.as_str(),
            e.session.as_str(),
            e.world_generation
        ),
        (REQUEST, "key-10", "s9", 4)
    );
}

/// Test 11: after a transport timeout, `retry` sends exactly the journaled bytes; an anchor older
/// than the current revision does not veto it. `frr retry <ref>` finds the entry (RC-612 at M0: no
/// frrd), and an unknown ref is a usage error.
#[test]
fn exact_retry_resends_original_bytes() {
    let home = fresh_dir("retry");
    let j = Journal::open(&home, "local", "default").unwrap();
    let t = Scripted::new(vec![Err(TransportError::Timeout), Ok(b"receipt".to_vec())]);
    let calls = t.calls.clone();
    let mut c = Client {
        journal: &j,
        transport: t,
        session: "s1".into(),
        world_generation: 1,
    };
    let Err(ClientError::Transport {
        request_ref,
        error: TransportError::Timeout,
    }) = c.submit("decide.commit", REQUEST, Some("key-11"), Some(5))
    else {
        panic!("expected a timeout");
    };
    assert_eq!(j.load(&request_ref).unwrap().anchor, Some(5));
    assert_eq!(c.retry(&request_ref).unwrap(), b"receipt");
    let sent: Vec<Vec<u8>> = calls
        .borrow()
        .iter()
        .filter_map(|x| {
            if let Call::Send(b) = x {
                Some(b.clone())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        sent,
        vec![REQUEST.to_vec(), REQUEST.to_vec()],
        "the retry resends the original bytes"
    );

    let ctx = Context {
        stdout_tty: false,
        frr_robot: None,
        cwd: home.clone(),
        state_home: Some(home.clone()),
    };
    let run = |args: &[&str]| {
        run_guarded(
            &args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
            &ctx,
        )
    };
    let o = run(&["retry", &request_ref]);
    assert_eq!(o.exit, 4);
    let env: Value = serde_json::from_str(o.stdout.trim()).unwrap();
    assert_eq!(env["refusal"]["code"], "RC-612");
    assert_eq!(
        env["data"]["request_ref"],
        Value::String(request_ref.clone())
    );
    assert_eq!(run(&["retry", "req-unknown"]).exit, 2);
}

/// Test 12: on `restart` the client reads `op.status --request-ref` before any fresh mutation; with
/// only a key every match comes back and recovery waits for the original scope.
#[test]
fn restart_reads_status_first() {
    let home = fresh_dir("restart");
    let j = Journal::open(&home, "p1", "c1").unwrap();
    let mut t = Scripted::new(vec![Err(TransportError::Restart)]);
    let original = StatusMatch {
        session: "s1".into(),
        world_generation: 1,
        disposition: "Committed".into(),
    };
    let other = StatusMatch {
        session: "s2".into(),
        world_generation: 2,
        disposition: "InProgress".into(),
    };
    t.status = vec![original.clone(), other.clone()];
    let calls = t.calls.clone();
    let mut c = Client {
        journal: &j,
        transport: t,
        session: "s1".into(),
        world_generation: 1,
    };
    let Err(ClientError::Transport {
        request_ref,
        error: TransportError::Restart,
    }) = c.submit("decide.commit", REQUEST, Some("key-12"), None)
    else {
        panic!("expected restart");
    };
    let before = calls.borrow().len();
    assert_eq!(
        c.recover(&request_ref).unwrap(),
        Recovery::Resolved(original.clone())
    );
    let after: Vec<Call> = calls.borrow()[before..].to_vec();
    assert_eq!(
        after,
        vec![Call::Status(Some(request_ref.clone()), None)],
        "status first, no fresh send"
    );
    match c.recover_by_key("key-12", None).unwrap() {
        Recovery::Pending(m) => assert_eq!(m, vec![original.clone(), other]),
        r => panic!("{r:?}"),
    }
    assert_eq!(
        c.recover_by_key("key-12", Some(("s1", 1))).unwrap(),
        Recovery::Resolved(original)
    );
    assert!(
        !calls.borrow()[before..]
            .iter()
            .any(|x| matches!(x, Call::Send(_))),
        "recovery never mutates"
    );
}

/// Test 13: the journal directory is created with mode 0700 and entries with 0600; a pre-existing
/// 0755 directory is refused.
#[cfg(unix)]
#[test]
fn journal_dir_mode_0700() {
    use std::os::unix::fs::PermissionsExt;
    let home = fresh_dir("mode");
    let j = Journal::open(&home, "p1", "c1").unwrap();
    assert_eq!(j.dir(), home.join("frr/journal/p1/c1"));
    assert_eq!(
        std::fs::metadata(j.dir()).unwrap().permissions().mode() & 0o777,
        0o700
    );
    let mut c = Client {
        journal: &j,
        transport: Scripted::new(vec![Ok(vec![])]),
        session: "s".into(),
        world_generation: 1,
    };
    let (r, _) = c
        .submit("decide.commit", REQUEST, Some("key-13"), None)
        .unwrap();
    let f = j.dir().join(format!("{r}.json"));
    assert_eq!(
        std::fs::metadata(f).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let open = home.join("frr/journal/p2/c1");
    std::fs::create_dir_all(&open).unwrap();
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(
        Journal::open(&home, "p2", "c1"),
        Err(JournalError::UnprotectedDir { mode: 0o755, .. })
    ));
}
