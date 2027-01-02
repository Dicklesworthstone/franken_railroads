//! A real driver reopen over test admissions. The ordinary offline
//! command cannot construct a writer, even with the same pair and key.
use super::*;
use asupersync::{Budget, runtime::RuntimeBuilder};
use cases::{Grant, archive, evidence, ledger, pinned, request, span, test_pair};
use frr_cli::journal::replay::{BoundReplay, published_projection};
use frr_net::replay::{Replay, store::ReplayHead};
use frr_runtime::{
    native_store::{NativeCompartment, NativeStore},
    region::DaemonRegion,
};
use frr_store::{CellRead, GENESIS_COMMIT_REF};
use std::{cell::Cell, fs, path::PathBuf};

fn dispatch(store: &mut NativeStore, retry: bool) -> Value {
    let rows = frr_ingest::CanonicalTable::new(
        narn_fixture::resolving(narn_fixture::lines_table())
            .rows
            .into_iter()
            .filter(|r| r.arc == 300_006)
            .collect(),
    );
    let (a, b, _) = test_pair(rows);
    let grant = Grant(Cell::new(true));
    let (left, right) = (pinned(&a, &grant), pinned(&b, &grant));
    let req = request();
    let archive = archive(1);
    let replay = Replay {
        predecessor: &left,
        successor: &right,
        request: &req,
        evidence: evidence(&archive),
    };
    let world = hash(b"native replay");
    let (v, n) =
        frr_net::carrier::link_version(&a.narn.carrier.links[0], a.lines_rows.digest).unwrap();
    let head = ReplayHead::genesis(world, a.manifest.id(), ledger(&[span(v, 0, n.get())]));
    let input = Input::from_wire(
        frr_cli::registry().lookup("net.replay").unwrap(),
        json!({"old":format!("b3:{}",a.manifest.id().0),
            "new":format!("b3:{}",b.manifest.id().0), "key":"native-replay"}),
    )
    .unwrap();
    let bound = BoundReplay::bind(&input, &writer_scope()).unwrap();
    let first = store.head(head.cell());
    let saved = bound.recover(store, &replay, world).unwrap();
    assert_eq!(retry, saved.is_some());
    assert_eq!(!retry, first == GENESIS_COMMIT_REF);
    let published = bound.publish(store, &replay, &head).unwrap();
    if let Some(original) = saved {
        assert_eq!(original, published);
        assert_eq!(first, store.head(head.cell()));
    }
    assert_eq!(store.head(head.cell()), published.head().commit());
    assert_eq!(published.head().release(), b.manifest.id());
    assert_eq!(
        published.head().ledger().version().seq,
        head.ledger().version().seq + 1
    );
    assert!(!published.pending());
    published_projection(&published)
}

#[test]
fn replay_retry_after_native_database_reopen() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "replay-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();
    let runtime = RuntimeBuilder::current_thread()
        .blocking_threads(1, 4)
        .build()
        .unwrap();
    let daemon =
        DaemonRegion::new(&runtime.handle().request_cx_with_budget(Budget::INFINITE)).unwrap();
    let open = |retry| {
        let owner = runtime
            .block_on(NativeCompartment::open(&daemon, dir.clone()))
            .unwrap();
        let (data, receipt) = runtime
            .block_on(owner.run(&daemon, move |store| Ok(dispatch(store, retry))))
            .unwrap();
        assert!(owner.profile().verify_receipt(&receipt));
        eprintln!(
            "Native replay retry={retry}, projection={data}, durable image={}",
            receipt["image_digest"]
        );
        (data, receipt)
    };
    let (projection, receipt) = open(false);
    assert!(dir.join("cells.db").is_file());
    let (replayed, reopened) = open(true);
    assert_eq!(projection, replayed);
    // Exclusive recovery persists the recovered image once. The retry
    // itself must add no transaction, lease epoch or reservation.
    let generation = receipt["generation"].as_i64().unwrap();
    assert_eq!(reopened["generation"], generation.checked_add(1).unwrap());
    assert_eq!(reopened["image_digest"], receipt["image_digest"]);
    assert_eq!(reopened["profile"], receipt["profile"]);
    assert_eq!(reopened["profile_digest"], receipt["profile_digest"]);
}
