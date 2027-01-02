//! Check the actual Cab parser and M0 mutation boundary for BD-0038.
use frr_cli::{Context, run_with_input};
use frr_core::ContentHash;
use frr_verbs::grammar::{Input, Readiness};
use serde_json::{Value, json};

// The Open fixture build has the Waybill and Gauge test dependencies.
// Reuse the exact admissions and member resolver the A2 tests exercise.
#[cfg(feature = "firewall-fixture")]
#[path = "../../frr-net/tests/support/admission.rs"]
pub mod admission;
#[cfg(feature = "firewall-fixture")]
#[path = "../../frr-net/tests/support/replay.rs"]
pub mod cases;
#[cfg(feature = "firewall-fixture")]
#[path = "../../frr-net/tests/support/narn.rs"]
mod narn_fixture;
#[cfg(feature = "firewall-fixture")]
use cases::{DAY, T0, hash, release};

#[cfg(feature = "native-replay-tests")]
#[path = "net_replay/native.rs"]
mod native;

#[cfg(feature = "firewall-fixture")]
fn writer_scope() -> frr_verbs::idem::KeyScope {
    frr_verbs::idem::KeyScope {
        principal: frr_core::ids::PrincipalId::new(17),
        compartment: "open".into(),
        session: "lineage".into(),
        world_generation: 3,
        verb: frr_verbs::VerbName("net.replay".into()),
    }
}

#[cfg(feature = "firewall-fixture")]
#[test]
fn cab_pair_prepares_the_bound_receipt_without_promoting_the_candidate() {
    use cases::{Grant, archive, evidence, ledger, pinned, request, span, test_pair};
    use frr_cli::journal::replay::{prepare, projection};
    use frr_core::refusal::RefusalCode;
    use frr_net::replay::{Outcome, Replay};
    use std::cell::Cell;
    let (a, b, _) = test_pair(narn_fixture::resolving(narn_fixture::lines_table()));
    let grant = Grant(Cell::new(true));
    let (left, right) = (pinned(&a, &grant), pinned(&b, &grant));
    let req = request();
    let archive = archive(1);
    let producer = Replay {
        predecessor: &left,
        successor: &right,
        request: &req,
        evidence: evidence(&archive),
    };
    let mut supports = Vec::new();
    for link in &a.narn.carrier.links {
        let (v, len) = frr_net::carrier::link_version(link, a.lines_rows.digest).unwrap();
        supports.push(span(v, 0, len.get()));
    }
    let old = ledger(&supports);
    let head = old.version();
    let ctx = Context {
        cwd: std::env::current_dir().unwrap(),
        state_home: None,
        stdout_tty: false,
        frr_robot: None,
    };
    let digest = |h: ContentHash| format!("b3:{h}");
    let (before, after) = (digest(a.manifest.id().0), digest(b.manifest.id().0));
    let args = [
        "net", "replay", "--old", &before, "--new", &after, "--key", "pinned-1",
    ]
    .map(str::to_owned);
    let parse = |args: &[String]| {
        let (out, input) = run_with_input(args, &ctx);
        // Running without a writer remains disconnected. Pass the checked
        // request to the same typed preparation API used at composition.
        assert_eq!(out.exit, 4);
        input.unwrap()
    };
    let (next, receipt) = prepare(&parse(&args), &producer, &old).unwrap();
    let report = receipt.report();
    let data = projection(&receipt);
    eprintln!(
        "fixture Cab bound {before} -> {after}, projection={data}, dispositions={:?}",
        report.counts
    );
    assert_eq!(report.transfers.len(), supports.len());
    assert_eq!(report.orphans, 0);
    assert!(
        report
            .transfers
            .values()
            .all(|t| matches!(t.outcome, Outcome::Mapped | Outcome::Queued))
    );
    assert_eq!(report.overall.jaccard.numerator, 18);
    assert_eq!(report.overall.jaccard.denominator, 18);
    assert_eq!(report.overall.precision.per_million(), None);
    assert_eq!(
        data,
        json!({
            "before":digest(hash(&head.canonical_bytes())),
            "after":digest(hash(&next.version().canonical_bytes())),
            "receipt":digest(hash(&receipt.canonical_bytes())),
            "human_queue":digest(hash(&report.queue_bytes())),
            "lineage_report":digest(hash(&receipt.report_bytes())),
            "pending":!report.human_queue.is_empty()
        })
    );
    let permuted = [
        "net", "replay", "--new", &after, "--key", "pinned-1", "--old", &before,
    ]
    .map(str::to_owned);
    let (second, repeated) = prepare(&parse(&permuted), &producer, &old).unwrap();
    assert_eq!(second, next);
    assert_eq!(projection(&repeated), data);
    assert_eq!(receipt, repeated);
    assert!(prepare(&parse(&args[..6]), &producer, &old).is_err());
    use frr_cli::journal::replay::{BoundReplay, published_projection};
    use frr_net::replay::store::ReplayHead;
    use frr_store::memory::MemoryStore;
    let scope = writer_scope();
    let mut store = MemoryStore::new();
    let world = hash(b"fixture twin");
    let start = ReplayHead::genesis(world, a.manifest.id(), old.clone());
    assert!(BoundReplay::bind(&parse(&args[..6]), &scope).is_err());
    let submit = BoundReplay::bind(&parse(&args), &scope).unwrap();
    let saved = submit.publish(&mut store, &producer, &start).unwrap();
    assert_eq!(published_projection(&saved), data);
    assert_eq!(saved.head().ledger(), &next);
    let mut store = store.reopen();
    let retry = BoundReplay::bind(&parse(&permuted), &scope).unwrap();
    assert_eq!(retry.publish(&mut store, &producer, &start).unwrap(), saved);
    assert_eq!(
        retry.recover(&store, &producer, world).unwrap().unwrap(),
        saved
    );
    for item in 0..4 {
        let mut other = scope.clone();
        match item {
            0 => other.principal = frr_core::ids::PrincipalId::new(18),
            1 => other.compartment.push('2'),
            2 => other.session.push('2'),
            _ => other.world_generation += 1,
        }
        let distinct = BoundReplay::bind(&parse(&args), &other).unwrap();
        assert!(
            distinct
                .recover(&store, &producer, world)
                .unwrap()
                .is_none()
        );
    }
    let mut wrong = scope.clone();
    wrong.verb = frr_verbs::VerbName("net.project".into());
    assert!(BoundReplay::bind(&parse(&args), &wrong).is_err());
    eprintln!(
        "Cab replay stored and recovered {:?} with all five scope dimensions checked",
        saved.head().commit()
    );
    let mut swapped = args;
    swapped.swap(3, 5);
    assert_eq!(
        prepare(&parse(&swapped), &producer, &old).unwrap_err().code,
        RefusalCode::from_registered(250).unwrap()
    );
    grant.0.set(false);
    assert!(retry.recover(&store, &producer, world).is_err());
    assert!(retry.publish(&mut store, &producer, &start).is_err());
    assert_eq!(
        prepare(&parse(&permuted), &producer, &old)
            .unwrap_err()
            .code,
        RefusalCode::from_registered(302).unwrap()
    );
    assert_eq!(old.version(), head);
    assert!(old.lineage().is_empty());
}

#[test]
fn journaled_replay_retries_the_same_pair_and_key() {
    use frr_cli::journal::{
        Client, ClientError, Journal, StatusMatch, Transport, TransportError, replay::SubmitError,
    };
    struct LostReply(Vec<Vec<u8>>);
    impl Transport for LostReply {
        fn send(&mut self, bytes: &[u8]) -> Result<Vec<u8>, TransportError> {
            self.0.push(bytes.to_vec());
            Err(TransportError::Timeout)
        }
        fn op_status(
            &mut self,
            _: Option<&str>,
            _: Option<&str>,
        ) -> Result<Vec<StatusMatch>, TransportError> {
            Err(TransportError::Unavailable(
                "no status server in journal test".into(),
            ))
        }
    }
    let home = std::env::temp_dir().join(format!(
        "frr-replay-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let journal = Journal::open(&home, "p", "open").unwrap();
    let mut client = Client {
        journal: &journal,
        transport: LostReply(vec![]),
        session: "test:session".into(),
        world_generation: 8,
    };
    let ctx = Context {
        cwd: home,
        state_home: None,
        stdout_tty: false,
        frr_robot: None,
    };
    let old = format!("b3:{}", ContentHash::hash(b"old"));
    let new = format!("b3:{}", ContentHash::hash(b"new"));
    let mut args = [
        "net", "replay", "--old", &old, "--new", &new, "--key", "explicit",
    ]
    .map(str::to_owned);
    for n in [6, 8] {
        let (_, input) = run_with_input(&args[..n], &ctx);
        let result = client.submit_replay(&input.unwrap(), Some(5));
        let Err(SubmitError::Client(ClientError::Transport {
            request_ref,
            error: TransportError::Timeout,
        })) = result
        else {
            panic!("expected lost reply, got {result:?}")
        };
        let record = journal.load(&request_ref).unwrap();
        let body: Value = serde_json::from_slice(&record.request).unwrap();
        assert_eq!(record.anchor, Some(5));
        assert_eq!(record.verb, "net.replay");
        assert!(body.get("token").is_none());
        assert_eq!(body["input"], json!({"key":record.key,"old":old,"new":new}));
        if n == 6 {
            assert_eq!(record.key.len(), 32)
        } else {
            assert_eq!(record.key, "explicit")
        }
        assert!(matches!(
            client.retry(&request_ref),
            Err(ClientError::Transport {
                error: TransportError::Timeout,
                ..
            })
        ));
        let sent = &client.transport.0;
        assert_eq!(
            &sent[sent.len() - 2..],
            &[record.request.clone(), record.request]
        );
        eprintln!("pair and key survived timeout and exact retry for {request_ref}");
    }
    args[5] = old;
    let (_, bad) = run_with_input(&args, &ctx);
    assert_eq!(
        client.submit_replay(&bad.unwrap(), None),
        Err(SubmitError::InvalidPair)
    );
    assert_eq!(client.transport.0.len(), 4);
}

#[test]
fn replay_parses_the_pinned_pair_but_never_mutates_offline() {
    let ctx = Context {
        cwd: std::env::current_dir().unwrap(),
        state_home: None,
        stdout_tty: false,
        frr_robot: None,
    };
    let old = format!("b3:{}", ContentHash::hash(b"old set"));
    let new = format!("b3:{}", ContentHash::hash(b"new set"));
    let args = [
        "net", "replay", "--old", &old, "--new", &new, "--key", "repeat-1",
    ]
    .map(str::to_owned);
    let (out, input) = run_with_input(&args, &ctx);
    let env: Value = serde_json::from_str(&out.stdout).unwrap();
    eprintln!("disconnected replay {} {}", out.exit, env);
    assert_eq!(out.exit, 4);
    assert_eq!(env["refusal"]["code"], "RC-612");
    assert_eq!(env["event"], "frr.net.replay/1");
    let complete = input.unwrap();
    assert_eq!(complete.readiness(), Readiness::Complete);
    assert_eq!(
        complete,
        Input::from_wire(
            complete.entry(),
            json!({"old":old,"new":new,"key":"repeat-1"})
        )
        .unwrap()
    );
    let (out, draft) = run_with_input(&args[..6], &ctx);
    assert_eq!(draft.unwrap().readiness(), Readiness::NeedsKey);
    assert_eq!(out.exit, 4);
    for invalid in [&args[..4], &args[0..5]] {
        let (out, request) = run_with_input(invalid, &ctx);
        assert_eq!(out.exit, 2);
        assert!(request.is_none());
    }
    for arg in ["latest", "../capture", "b3:", "42"] {
        let mut bad = args.clone();
        bad[5] = arg.to_owned();
        let (out, request) = run_with_input(&bad, &ctx);
        assert_eq!(out.exit, 2);
        assert!(request.is_none());
    }
}
