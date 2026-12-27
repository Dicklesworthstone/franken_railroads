//! All database calls in these tests run on the actual drained pool.
use super::*;
use frr_core::ids::{AnchorRef, CellId, IdemKey};
use frr_store::{
    BlobStore, CanonicalBatch, CellRead, CellWrite, GENESIS_COMMIT_REF, IdemRowStore, InlineObject,
    Lease, Maintenance, ObjectStaging, ReclaimClosedReason, RetentionPolicy,
    suite::{self, DriverFactory, SuitePlan},
};

impl frr_store::memory::transaction::TestBackend for NativeBackend {}

fn runtime() -> (asupersync::runtime::Runtime, DaemonRegion) {
    let rt = asupersync::runtime::RuntimeBuilder::current_thread()
        .blocking_threads(1, 4)
        .build()
        .unwrap();
    let daemon = DaemonRegion::new(
        &rt.handle()
            .request_cx_with_budget(asupersync::Budget::INFINITE),
    )
    .unwrap();
    (rt, daemon)
}
pub(crate) fn directory() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "native-store-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    dir
}
pub(super) fn exercise<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let (rt, daemon) = runtime();
    rt.block_on(async { join(dispatch_task(&daemon, move || Ok(f()))?).await })
        .unwrap()
}
pub(super) fn cell() -> CellId {
    CellId::from_digest(Digest::hash(b"yard"))
}
pub(super) fn write() -> CellWrite {
    CellWrite {
        expected: GENESIS_COMMIT_REF,
        key: IdemKey::from_digest(Digest::hash(b"retry")),
        proposal: CanonicalBatch::new(vec![Digest::hash(b"arrival")])
            .with_inline(InlineObject::new(b"record".to_vec())),
    }
}
pub(super) fn session(owner: &NativeCompartment, plan: CrashPlan) -> NativeStore {
    Session::open(owner.connect(Stamp::default()).unwrap(), false, plan).unwrap()
}

pub(super) struct Factory;
impl DriverFactory for Factory {
    type Driver = NativeStore;
    fn create(&self, plan: CrashPlan) -> Self::Driver {
        session(&NativeCompartment::recover(directory()).unwrap(), plan)
    }
    fn crash_and_reopen(&self, driver: Self::Driver) -> Self::Driver {
        let path = driver.backend().owner.0.path.clone();
        drop(driver);
        session(
            &NativeCompartment::recover(path).unwrap(),
            CrashPlan::none(0),
        )
    }
}

// BD-0081.1. Emit the observations already checked here when collecting
// the store suite. Each libtest invocation writes its own immutable artifact.
pub(super) fn observe_suite(name: &str, data: Value) {
    if let Some(root) = std::env::var_os("FRR_STORE_SUITE_OUT") {
        let path = PathBuf::from(root).join(format!("{name}.json"));
        let report = json!({
            "schema":format!("frr.store.{name}/1"),
            "driver":crate::DRIVER_VERSION,
            "os":std::env::consts::OS,"arch":std::env::consts::ARCH,
            "observation":data,
        });
        serde_json::to_writer(File::create_new(path).unwrap(), &report).unwrap();
    }
}

// Bind the parity result to the actual profile of every created or reopened
// compartment, including those opened by injected crash cases.
#[derive(Default)]
struct ObservedFactory(std::cell::OnceCell<Value>);
impl ObservedFactory {
    fn observe(&self, driver: NativeStore) -> NativeStore {
        let profile = &driver.backend().owner.profile().0;
        assert_eq!(self.0.get_or_init(|| profile.clone()), profile);
        driver
    }
}
impl DriverFactory for ObservedFactory {
    type Driver = NativeStore;
    fn create(&self, plan: CrashPlan) -> Self::Driver {
        self.observe(Factory.create(plan))
    }
    fn crash_and_reopen(&self, driver: Self::Driver) -> Self::Driver {
        self.observe(Factory.crash_and_reopen(driver))
    }
}

#[test]
fn native_suite_binding() {
    // BD-0062. Change one boundary at a time. A direct in-memory run is
    // the owned semantic baseline, never evidence of durable publication.
    const SEED: u64 = 44;
    let fallback = suite::memory::run_full(SEED);
    let dispatched = exercise(|| suite::memory::run_full(SEED));
    let (report, profile) = exercise(|| {
        let factory = ObservedFactory::default();
        let results = suite::run_all(&factory, &SuitePlan::full(SEED));
        (results, factory.0.into_inner().unwrap())
    });
    observe_suite(
        "semantic",
        json!({
            "profile":profile,"memory":fallback,"drained_memory":dispatched,"native":report
        }),
    );
    let expected: usize = suite::SuiteCase::ALL
        .iter()
        .map(|c| c.applicable_crash_points().len())
        .sum();
    eprintln!(
        "{} of {expected} native transitions passed including injected cuts",
        report.passed_count()
    );
    assert_eq!(report.results.len(), expected);
    assert!(report.all_passed(), "{:?}", report.failures());
    for control in [&fallback, &dispatched] {
        assert_eq!(control.seed, SEED);
        assert_eq!(control.results.len(), expected);
        assert!(control.all_passed(), "{:?}", control.failures());
        assert_eq!(control.backlog_samples, report.backlog_samples);
    }
    let mut inputs = std::collections::BTreeSet::new();
    for ((direct, worker), native) in fallback
        .results
        .iter()
        .zip(&dispatched.results)
        .zip(&report.results)
    {
        let input = json!({"case":direct.case,"crash_point":direct.crash_point,"seed":SEED});
        let hash = Digest::hash(&serde_json::to_vec(&input).unwrap());
        assert!(inputs.insert(hash), "repeated store fixture {input}");
        assert_eq!(worker, direct, "drained dispatch changed {input}");
        assert_eq!(native, worker, "native store changed {input}");
        eprintln!(
            "{}",
            json!({"input":input,"fixture":format!("blake3:{hash}"),
            "memory":direct.verdict, "drained_memory":worker.verdict,"native":native.verdict})
        );
    }
}

#[test]
fn reopen() {
    exercise(|| {
        let dir = directory();
        let mut s = session(
            &NativeCompartment::recover(dir.clone()).unwrap(),
            CrashPlan::none(0),
        );
        let b = BlobRef::for_bytes(b"freight");
        let reservation = s.reserve(cell(), vec![b]).unwrap();
        let staged = s.install(&reservation, b"freight").unwrap();
        s.persist(&staged).unwrap();
        assert_eq!(fs::read(dir.join(b.to_string())).unwrap(), b"freight");
        assert_eq!(s.read(&b), None);
        let mut w = write();
        w.proposal = w.proposal.with_staged(staged);
        let head = s.acquire(cell()).unwrap().0.commit(w.clone()).unwrap();
        drop(s);
        let s = session(
            &NativeCompartment::recover(dir).unwrap(),
            CrashPlan::none(0),
        );
        let after = s.head(cell());
        let pin = s
            .pin(cell(), AnchorRef::from_digest(after.digest()))
            .unwrap();
        let prefix = pin.prefix();
        let roots = prefix.reachable_blobs();
        let intact = roots.iter().all(|b| {
            pin.read_blob(b)
                .is_some_and(|bytes| BlobRef::for_bytes(&bytes) == *b)
        });
        let prior = prefix.commits.first().map(|c| c.commit_ref());
        observe_suite(
            "reopen",
            json!({
                "profile":s.backend().owner.profile().0,
                "before":head.digest().to_string(),"after":after.digest().to_string(),
                "first":prior.map(|r|r.digest().to_string()),"commits":prefix.commits.len(),
                "objects":roots.len(),"intact":intact,"retry":s.lookup(&w.key).is_some(),
                "external":s.read(&b).map(|bytes|BlobRef::for_bytes(&bytes).to_string()),
            }),
        );
        assert!(intact && !roots.is_empty());
        assert_eq!(prior, Some(head));
        assert_eq!(s.head(cell()), head);
        assert_eq!(s.read(&b).unwrap(), b"freight");
        assert!(s.lookup(&w.key).is_some());
        eprintln!("reopened {head:?} and verified external blob {b} and key");
    });
}

#[test]
fn missing_external_object_closes_published_cell() {
    exercise(|| {
        let dir = directory();
        let mut s = session(
            &NativeCompartment::recover(dir.clone()).unwrap(),
            CrashPlan::none(0),
        );
        let bytes = b"external manifest";
        let blob = BlobRef::for_bytes(bytes);
        let reservation = s.reserve(cell(), vec![blob]).unwrap();
        let staged = s.install(&reservation, bytes).unwrap();
        s.persist(&staged).unwrap();
        let mut request = write();
        request.proposal = request.proposal.with_staged(staged);
        let head = s.acquire(cell()).unwrap().0.commit(request).unwrap();
        drop(s);
        // Retain the original file as evidence, outside its addressed path.
        fs::rename(dir.join(blob.to_string()), dir.join("displaced")).unwrap();
        let mut reopened = session(
            &NativeCompartment::recover(dir).unwrap(),
            CrashPlan::none(0),
        );
        assert_eq!(reopened.head(cell()), head);
        assert_eq!(reopened.read(&blob), None);
        assert_eq!(
            reopened.acquire(cell()).err(),
            Some(CellFault::CellCorrupted {
                cell: cell(),
                missing_blob: blob,
            })
        );
        eprintln!("missing external {blob} closed {head:?} without resetting the head");
    });
}

#[test]
fn missing_metadata_cannot_reset_an_initialized_compartment() {
    exercise(|| {
        let dir = directory();
        File::create_new(dir.join("initialized"))
            .unwrap()
            .sync_all()
            .unwrap();
        assert!(matches!(
            NativeCompartment::recover(dir),
            Err(CellFault::Durability)
        ));
        eprintln!("initialized compartment without metadata refused a new genesis");
    });
}

#[test]
fn rollback() {
    exercise(|| {
        let owner = NativeCompartment::recover(directory()).unwrap();
        let s = session(&owner, CrashPlan::none(0));
        let db = &s.backend().conn;
        let result = s.backend().transaction::<()>(|_| {
            db.execute("UPDATE publication SET generation=9876", [])
                .unwrap();
            Err(CellFault::Durability)
        });
        assert_eq!(result, Err(CellFault::Durability));
        let generation: i64 = db
            .query_row("SELECT generation FROM publication", [], |r| r.get(0))
            .unwrap();
        assert_eq!(generation, 1);
        eprintln!("unpublished generation rolled back to {generation}");
    });
}

#[test]
fn competing_lease_recovery() {
    exercise(|| {
        let owner = NativeCompartment::recover(directory()).unwrap();
        let mut a = session(&owner, CrashPlan::none(0));
        let mut b = session(&owner, CrashPlan::none(0));
        let (mut first, _) = a.acquire(cell()).unwrap();
        let (mut next, current_epoch) = b.acquire(cell()).unwrap();
        assert_eq!(
            first.commit(write()),
            Err(CellFault::Fenced { current_epoch })
        );
        next.commit(write()).unwrap();
        eprintln!("first writer fenced at {current_epoch} on distinct connections");
    });
}

#[test]
fn write_conflict() {
    exercise(|| {
        let owner = NativeCompartment::recover(directory()).unwrap();
        let mut a = session(&owner, CrashPlan::none(0));
        let (mut writer, _) = a.acquire(cell()).unwrap();
        let current = writer.commit(write()).unwrap();
        let mut other = write();
        other.key = IdemKey::from_digest(Digest::hash(b"other"));
        assert_eq!(
            writer.commit(other),
            Err(CellFault::StaleExpected { current })
        );
        assert_eq!(session(&owner, CrashPlan::none(0)).head(cell()), current);
        eprintln!("stale write could not replace {current:?}");
    });
}

#[test]
fn overlapping_transactions() {
    exercise(|| {
        let owner = NativeCompartment::recover(directory()).unwrap();
        let a = owner.connect(Stamp::default()).unwrap();
        let mut b = session(&owner, CrashPlan::none(0));
        let mut winner = None;
        let stale = a.transaction(|snapshot| {
            let (mut writer, _) = b.acquire(cell()).unwrap();
            winner = Some(writer.commit(write()).unwrap());
            Ok((Some(snapshot), ()))
        });
        assert_eq!(stale, Err(CellFault::Durability));
        let current = session(&owner, CrashPlan::none(0));
        assert_eq!(current.head(cell()), winner.unwrap());
        assert!(current.lookup(&write().key).is_some());
        eprintln!("overlapping connection could not overwrite {winner:?}");
    });
}

#[test]
fn exclusive_maintenance_across_connections() {
    exercise(|| {
        let owner = NativeCompartment::recover(directory()).unwrap();
        let mut a = session(&owner, CrashPlan::none(0));
        let mut b = session(&owner, CrashPlan::none(0));
        let policy = RetentionPolicy::complete_empty();
        let (mut writer, _) = a.acquire(cell()).unwrap();
        let first = writer.commit(write()).unwrap();
        let pin = a
            .pin(cell(), AnchorRef::from_digest(first.digest()))
            .unwrap();
        let mut second = write();
        second.expected = first;
        second.key = IdemKey::from_digest(Digest::hash(b"next"));
        second.proposal = CanonicalBatch::new(vec![Digest::hash(b"departure")]);
        writer.commit(second).unwrap();
        drop(writer);
        let busy = a.backend().maintenance_gate().read().unwrap();
        assert_eq!(
            b.reclaim(&policy).closed_reason,
            Some(ReclaimClosedReason::ActiveWriters)
        );
        drop(busy);
        let old = BlobRef::for_bytes(b"record");
        let protected = b.reclaim(&policy);
        assert!(protected.executed && !protected.reclaimed_blobs.contains(&old));
        assert_eq!(pin.read_blob(&old).unwrap(), b"record");
        drop(pin);
        assert_eq!(b.reclaim(&policy).reclaimed_blobs, [old]);
        eprintln!(
            "second connection waited for writer drain and protected pinned {old} until drop"
        );
    });
}

#[test]
fn reader_snapshot() {
    exercise(|| {
        let owner = NativeCompartment::recover(directory()).unwrap();
        let mut a = session(&owner, CrashPlan::none(0));
        let first = a.acquire(cell()).unwrap().0.commit(write()).unwrap();
        let pin = a
            .pin(cell(), AnchorRef::from_digest(first.digest()))
            .unwrap();
        let mut b = session(&owner, CrashPlan::none(0));
        let mut second = write();
        second.expected = first;
        second.key = IdemKey::from_digest(Digest::hash(b"second"));
        let head = b.acquire(cell()).unwrap().0.commit(second).unwrap();
        assert_ne!(first, head);
        assert_eq!(pin.prefix().head, first);
        assert_eq!(
            pin.read_blob(&BlobRef::for_bytes(b"record")).unwrap(),
            b"record"
        );
        eprintln!("reader at {first:?} survived publication {head:?}");
    });
}

#[test]
fn index_rebuild() {
    exercise(|| {
        let mut s = Factory.create(CrashPlan::none(0));
        let head = s.acquire(cell()).unwrap().0.commit(write()).unwrap();
        let s = Factory.crash_and_reopen(s);
        let prefix = s
            .resolve(cell(), AnchorRef::from_digest(head.digest()))
            .unwrap();
        assert_eq!(prefix.head, head);
        assert_eq!(prefix.commits.len(), 1);
        eprintln!("reconstructed anchor index from published commits");
    });
}

#[test]
fn profile_bound_into_receipts() {
    let (rt, daemon) = runtime();
    let owner = rt
        .block_on(NativeCompartment::open(&daemon, directory()))
        .unwrap();
    let (_, mut receipt) = rt
        .block_on(owner.run(&daemon, |s| s.acquire(cell())?.0.commit(write())))
        .unwrap();
    assert!(owner.profile().verify_receipt(&receipt));
    receipt.as_object_mut().unwrap().remove("profile_digest");
    assert!(!owner.profile().verify_receipt(&receipt));
    eprintln!("native receipt with missing profile digest refused");
}

#[test]
fn profile_names_install_semantics() {
    let p = exercise(|| {
        NativeCompartment::recover(directory())
            .unwrap()
            .profile()
            .clone()
    });
    assert_eq!(
        p.0["install"],
        json!([
            "write",
            "file_sync_all",
            "verify",
            "atomic_rename",
            "directory_sync_all"
        ])
    );
    let mut plant = p.clone();
    plant.0["install"].as_array_mut().unwrap().pop();
    assert_ne!(p.digest(), plant.digest());
    eprintln!("install and directory sync profile {}", p.digest());
}

#[test]
fn stale_worker_handle() {
    exercise(|| {
        let mut s = Factory.create(CrashPlan::none(0));
        let token = ACTIVE.get();
        ACTIVE.set(token + 1);
        assert_eq!(s.acquire(cell()).err(), Some(CellFault::RegionLimit));
        let blob = BlobRef::for_bytes(b"blocked");
        assert_eq!(s.backend().read_external(blob), Err(CellFault::RegionLimit));
        assert_eq!(
            s.backend().install_external(blob, b"blocked"),
            Err(CellFault::RegionLimit)
        );
        ACTIVE.set(token);
        assert_eq!(s.acquire(cell()).unwrap().1, 1);
        assert_eq!(s.backend().read_external(blob).unwrap(), None);
        eprintln!("foreign job denied metadata and external IO without consuming an epoch");
    });
}

#[test]
fn native_call_off_poll_thread() {
    let (rt, _) = runtime();
    rt.block_on(async {
        assert!(matches!(
            NativeCompartment::recover(PathBuf::new()),
            Err(CellFault::RegionLimit)
        ));
    });
    eprintln!("unadmitted poll-thread open rejected before touching the path");
}

#[test]
fn sweep_store_preserves_fencing_and_atomic_reopen() {
    let (rt, daemon) = runtime();
    let path = directory();
    let mut cells = crate::sweep::fixtures::cells();
    let outside = cells.results;
    cells.results = cell();
    rt.block_on(async {
        let owner = NativeCompartment::open(&daemon, path.clone()).await.unwrap();
        let (mut port, mut drain) = owner.sweep_store(&daemon, cells).await.unwrap();
        assert!(matches!(port.acquire(outside), Err(CellFault::RegionLimit)));
        assert_eq!(port.current_epoch(outside), 0);
        let (mut old, epoch) = port.acquire(cell()).unwrap();
        let (mut held, current_epoch) = port.acquire(cell()).unwrap();
        assert!(current_epoch > epoch);
        assert_eq!(old.commit(write()), Err(CellFault::Fenced { current_epoch }));
        let (rival, _) = owner.run(&daemon, |s| Ok(s.acquire(cell())?.1)).await.unwrap();
        assert!(rival > current_epoch);
        assert_eq!(held.commit(write()), Err(CellFault::Fenced {current_epoch:rival}));
        assert_eq!(port.head(cell()), GENESIS_COMMIT_REF);
        assert!(port.lookup(&write().key).is_none());
        assert!(port.read(&BlobRef::for_bytes(b"record")).is_none());
        let (mut live, renewed) = port.acquire(cell()).unwrap();
        assert!(renewed > rival);
        assert_eq!(port.current_epoch(cell()), renewed);
        let head = live.commit(write()).unwrap();
        assert_eq!(live.commit(write()).unwrap(), head, "same key and body are idempotent");
        let anchor = AnchorRef::from_digest(head.digest());
        let pin = port.pin(cell(), anchor).unwrap();
        assert_eq!(pin.head(), head);
        assert_eq!(port.resolve(cell(), anchor).unwrap().commits.len(), 1);
        let blob = BlobRef::for_bytes(b"record");
        assert_eq!(pin.read_blob(&blob).unwrap(), b"record");
        let row = port.lookup(&write().key).unwrap();
        let mut wrong = write();
        wrong.key = IdemKey::from_digest(Digest::hash(b"wrong predecessor"));
        assert_eq!(live.commit(wrong.clone()), Err(CellFault::StaleExpected { current:head }));
        assert!(port.lookup(&wrong.key).is_none());
        drop((pin,old,held,port));
        assert!(!drain.is_finished(), "the last leased writer still owns the dispatch");
        drop(live);
        let ((), receipt) = drain.join().await.unwrap().unwrap();
        assert!(owner.profile().verify_receipt(&receipt));
        drop(owner);
        let next = NativeCompartment::open(&daemon,path).await.unwrap();
        next.run(&daemon, move |s| {
            assert_eq!(s.head(cell()), head);
            assert_eq!(s.lookup(&write().key), Some(row));
            assert!(s.lookup(&wrong.key).is_none());
            assert_eq!(s.read(&blob).unwrap(), b"record");
            assert_eq!(s.current_epoch(cell()),renewed);
            Ok(())
        }).await.unwrap();
        eprintln!("native sweep result {head:?} reopened at epoch {renewed}, stale leases {epoch}/{current_epoch}, competing {rival}");
    });
}
