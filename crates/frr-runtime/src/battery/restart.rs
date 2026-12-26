#![cfg(test)]
//! Native kills only target the exact child stopped at this trial's
//! barrier. The snapshot sidecar belongs to the test observer and is
//! independently restored. The authoritative grants live in frr-store.
use super::*;
use crate::{
    admission::{ReservationDisposition, ReservationLedger},
    job::{
        JobReceipt, SliceJobError, SliceLedger, SliceLedgerRecord, SliceRunStatus, WorldRunner,
        WorldSliceGrant, WorldSliceOutcome, WorldWork,
    },
    native_store::{
        NativeCompartment,
        process::{barrier, child_context, kill_writer},
        rt2::process::observed_trial,
        tests::directory,
    },
    sweep::{
        SweepError, SweepPhase, SweepPlan, SweepPool,
        fixtures::{
            Gate, MovementRunner, ReleaseGate, cells, config, daemon, movement_runner, plan,
            runtime, script,
        },
    },
};
use frr_core::{ids::SnapshotRef, refusal::RefusalCode};
use frr_kernel::movement::MovementReplay;
use frr_store::{BlobStore, CellRead, GENESIS_COMMIT_REF, IdemRowStore, memory::CrashPoint};
use std::{
    fs,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

pub(super) fn scenario(seed: u64) -> SweepPlan {
    let mut p = plan(seed, 1);
    p.limits.events_per_world = 5;
    p
}

pub(super) struct Paused {
    pub inner: Arc<MovementRunner>,
    pub gate: Arc<Gate>,
    calls: AtomicUsize,
    crash: bool,
}

impl Paused {
    pub fn new(p: &SweepPlan, crash: bool) -> Arc<Self> {
        Arc::new(Self {
            inner: movement_runner(&p.worlds),
            gate: Arc::default(),
            calls: AtomicUsize::new(0),
            crash,
        })
    }
}

impl WorldRunner for Paused {
    fn run_slice(
        &self,
        work: WorldWork,
        limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        if self.calls.fetch_add(1, Ordering::SeqCst) != 1 {
            return self.inner.run_slice(work, limit, stop);
        }
        // Enter on the second poll, after the first event of grant two.
        // The worker still owns its permit and has returned no outcome.
        assert!(work.resume.is_some());
        let mut polls = 0;
        self.inner.run_slice(work, limit, &mut || {
            polls += 1;
            if polls == 2 {
                self.gate.hold();
                assert!(
                    !self.crash,
                    "BD-0081.3 controlled worker loss after grant two"
                );
            }
            stop()
        })
    }
}

pub(super) fn record<S: CellRead + BlobStore>(s: &S) -> SliceLedgerRecord {
    let mut runs = SliceLedger::new(cells().slices).try_load_all(s).unwrap();
    assert_eq!(runs.len(), 1);
    runs.pop_first().unwrap().1
}

pub(super) fn snapshot<S: CellRead + BlobStore + IdemRowStore>(s: &S) -> Value {
    let ids = cells();
    let admissions = ReservationLedger::new(ids.admission);
    let requests = admissions.load_all(s);
    let active = requests
        .values()
        .filter(|r| r.disposition == ReservationDisposition::Reserved)
        .count();
    let rows = requests
        .keys()
        .filter(|k| admissions.has_recorded_request(s, k))
        .count();
    let r = record(s);
    // idempotency_rows counts original request keys in this trial's
    // admission ledger, not unrelated internal transaction keys.
    json!({"heads":ids.ids().map(|c|s.head(c).digest().to_string()),
        "idempotency_rows":rows,"request_count":requests.len(),
        "reservations":active + usize::from(matches!(r.status,SliceRunStatus::Reserved{..})),
        "open_admissions":active,"generation":r.generation,"sequence":r.seq,"charged":r.consumed_total,
        "remaining":r.remaining_events,"run":r.run.to_string(),
        "result_absent":s.head(ids.results)==GENESIS_COMMIT_REF})
}

pub(super) fn second(s: &SliceLedgerRecord) -> SnapshotRef {
    let SliceRunStatus::Reserved {
        reserved_events: 2,
        resume: Some(checkpoint),
    } = s.status
    else {
        panic!("expected outstanding second grant, saw {s:?}")
    };
    assert_eq!(
        (s.seq, s.generation, s.consumed_total, s.remaining_events),
        (3, 2, 2, 3)
    );
    checkpoint
}

fn writer(root: PathBuf, seed: u64, draining: bool) {
    let rt = runtime();
    let d = daemon(&rt);
    rt.block_on(async {
        let owner = NativeCompartment::open(&d, root.clone()).await.unwrap();
        let (store, _dispatch) = owner.sweep_store(&d, cells()).await.unwrap();
        let pool = SweepPool::new(store, config(1), cells(), 1024 * 1024).unwrap();
        let p = scenario(seed);
        let paused = Paused::new(&p, false);
        let handle = pool.start(&d, p, paused.clone()).unwrap();
        let _release = ReleaseGate(paused.gate.clone());
        paused.gate.entered(&handle).await;
        if draining {
            assert!(handle.cancel().unwrap());
        }
        let progress = handle.progress();
        let metrics = pool.admission_metrics();
        let before = pool.inspect(snapshot);
        let checkpoint = second(&pool.inspect(record));
        assert_eq!(progress.active, 1);
        assert_eq!(metrics.occupancy.sweep_workers, progress.active);
        assert_eq!(metrics.occupancy.finalizer, 1);
        assert_eq!(
            progress.phase,
            if draining {
                SweepPhase::Draining
            } else {
                SweepPhase::Running
            }
        );
        assert_eq!(
            matches!(progress.receipt, Some(JobReceipt::Draining { .. })),
            draining
        );
        let (bytes, hash) = paused.inner.saved(checkpoint);
        assert_eq!(hash, checkpoint.digest());
        let mut out = File::create_new(root.join("verified-checkpoint")).unwrap();
        out.write_all(&bytes).unwrap();
        out.sync_all().unwrap();
        let cut = manifest::MID[usize::from(draining)];
        write(
            &root.join("interrupted.json"),
            &json!({
                "cut":cut,"checkpoint":hash.to_string(),"before":before,
                "queue":queue(&metrics,progress.admitted),"held":metrics.occupancy.sweep_workers,
                "phase":format!("{:?}",progress.phase)
            }),
        );
        barrier(&root, cut, seed)
    })
}

#[test]
fn kill_mid_slice() {
    check_interruption(false)
}
#[test]
fn kill_mid_drain() {
    check_interruption(true)
}

fn check_interruption(draining: bool) {
    if let Some((root, seed)) = child_context() {
        return writer(root, seed, draining);
    }
    let row = manifest::load(true)["scenarios"][5 + usize::from(draining)].clone();
    let mut run = Report::new(&directory(), true);
    run.add(&row, interrupted(row["id"].as_str().unwrap(), 44, false));
    assert!(run.failures.is_empty(), "{:?}", run.items);
}

// After process death nobody can return an outcome. Charge in full using
// the same ledger transition as SweepPool::retire; the old deadline is
// intentionally never translated into the new process's clock domain.
pub(super) fn interrupted(cut: &str, seed: u64, lose_grant: bool) -> Value {
    assert!(manifest::MID.contains(&cut));
    let root = directory();
    let name = format!("battery::restart::kill_{cut}");
    let (pid, signal) = kill_writer(&root, cut, seed, &name);
    let seen: Value =
        serde_json::from_reader(File::open(root.join("interrupted.json")).unwrap()).unwrap();
    assert_eq!(seen["cut"], cut);
    let before = &seen["before"];
    let bytes = fs::read(root.join("verified-checkpoint")).unwrap();
    let p = scenario(seed);
    let rt = runtime();
    let d = daemon(&rt);
    rt.block_on(async{
        let owner=NativeCompartment::open(&d,root.clone()).await.unwrap();
        let first=owner.run(&d,move|s|{
            let reopened=snapshot(s);
            let r=record(s);
            let checkpoint=second(&r);
            let replay=MovementReplay::restore(script(&scenario(seed).worlds[0]),&bytes,checkpoint.digest()).unwrap();
            assert_eq!(replay.report().events,2);
            let grant=WorldSliceGrant{run:r.run,generation:r.generation,resume:Some(checkpoint),reserved_events:2};
            let mut ledger=SliceLedger::new(cells().slices);
            ledger.validate_grant(s,&grant).unwrap();
            let failed=WorldSliceOutcome::failed(RefusalCode::RC_610,None).unwrap();
            let mut fenced=false;
            if !lose_grant {
                let (out,_,anchor)=ledger.settle_slice(s,&grant,&failed,false).unwrap();
                let stale=ledger.settle_slice(s,&grant,&failed,false);
                fenced=matches!(stale,Err(SliceJobError::StaleGeneration{..}))
                    && s.head(cells().slices)==anchor && (out.consumed_total,out.remaining_events)==(4,1)
                    && matches!(out.status,SliceRunStatus::Failed{indeterminate:true,retained_checkpoint:Some(c),..} if c==checkpoint);
            }
            let admissions=ReservationLedger::new(cells().admission);
            let resolved=admissions.recover_unresolved(s,"worker process stopped")?;
            let aborted=resolved.iter().all(|r|matches!(r.disposition,ReservationDisposition::Aborted{..}));
            Ok((reopened,snapshot(s),resolved.len(),aborted,checkpoint,fenced))
        }).await.unwrap();
        let ((reopened,settled,n,aborted,checkpoint,fenced),receipt)=first;
        assert!(owner.profile().verify_receipt(&receipt));
        drop(owner);
        // Reopen a second time. Check both idempotent reconciliation
        // and the public fresh-pool admission fence with the original key.
        let owner=NativeCompartment::open(&d,root).await.unwrap();
        let (second_pass,receipt)=owner.run(&d,|s|{
            let repeated=ReservationLedger::new(cells().admission).recover_unresolved(s,"repeat")?;
            Ok((snapshot(s),repeated.len()))
        }).await.unwrap();
        assert!(owner.profile().verify_receipt(&receipt));
        let (store,mut dispatch)=owner.sweep_store(&d,cells()).await.unwrap();
        let pool=SweepPool::new(store,config(1),cells(),1024*1024).unwrap();
        let runner=movement_runner(&p.worlds);
        let denied=matches!(pool.start(&d,p,runner),
            Err(SweepError::RecoveryRequired{checkpoint:Some(c),..}) if c==checkpoint);
        let after=pool.inspect(snapshot);
        let metrics=pool.admission_metrics();
        drop(pool);
        let ((),receipt)=dispatch.join().await.unwrap().unwrap();
        assert!(owner.profile().verify_receipt(&receipt));
        let durable=&reopened==before && settled==second_pass.0 && settled==after &&
            seen["checkpoint"]==checkpoint.digest().to_string();
        let resolved=durable && second_pass.1==0 && n==2 && aborted && before["open_admissions"]==n
            && before["idempotency_rows"]==n && after["idempotency_rows"]==n
            && after["request_count"]==n && after["reservations"]==0;
        // Replay identity excludes PID, store epoch timing and host clock.
        let trace=digest(&json!([seed,cut,seen["phase"],before["run"],before["generation"],
            before["sequence"],seen["checkpoint"],after["charged"],after["reservations"]]));
        let held=usize::try_from(seen["held"].as_u64().unwrap()).unwrap();
        json!({"scenario":cut,"seed":seed,"root_seed":seed,"steps":1,"pid":pid,"signal":signal,
            "checkpoint":seen["checkpoint"],"key":before["run"],"schedule_trace_digest":trace,
            "trace_class":"barrier_sigkill_reopen","queue":seen["queue"],
            "worker":worker(held,metrics.occupancy.sweep_workers),
            "store":{"before":before,"reopened":reopened,"after":after},
            "restart":{"cut":cut,"phase":seen["phase"],"reopen":if durable {"verified_twice"}else{"mismatch"},
                "obligations_resolved":resolved,"admissions_aborted":n,"repeated_settlements":second_pass.1},
            "publication_verified":after["result_absent"]==true && before["result_absent"]==true,
            "fence_verified":fenced && denied && metrics.occupancy.finalizer==0,
            "replay":{"skip_slice_settlement":lose_grant}})
    })
}

fn publication(cut: CrashPoint, seed: u64) -> Value {
    let (report, data) = observed_trial(cut, seed, false);
    let before = &data["before"];
    let after = &data["after"];
    // This token is thread-local to the writer, outside the sweep pool.
    // A killed process cannot run a drop hook. Bind retirement to wait(2)
    // for the same PID that observed the live token.
    let dispatch = &data["dispatch"];
    let held = usize::try_from(dispatch["admitted"].as_u64().unwrap()).unwrap();
    let reaped = dispatch["writer_pid"] == report["pid"] && report["signal"] == 9;
    let mut permits = worker(held, if reaped { 0 } else { held });
    permits["writer_pid"] = dispatch["writer_pid"].clone();
    permits["scope"] = json!("process_local_dispatch");
    permits["retirement"] = json!(reaped.then_some("writer_reaped"));
    let trace = digest(&json!([
        cut.as_str(),
        seed,
        report["anchor_before"],
        report["anchor_after"],
        report["disposition_verified"]
    ]));
    json!({"seed":seed,"root_seed":seed,"steps":1,"trace_class":"barrier_sigkill_reopen",
        "schedule_trace_digest":trace,"checkpoint":report["anchor_before"],"key":data["request_key"],
        "queue":{"scope":"direct_drained_dispatch","depth":0,"age_ms":data["dispatch"]["age_ms"],
            "admitted":held,"refused":usize::from(held==0)},
        "worker":permits,
        "store":{"before":before,"after":after},"native":report,
        "restart":{"cut":cut.as_str(),"reopen":if report["verified"]==true{"verified"}else{"mismatch"},
            "obligations_resolved":report["disposition_verified"]==true && after["reservations"]==0},
        "publication_verified":report["verified"]==true && before["idempotency_rows"]==1 &&
            after["idempotency_rows"]==if cut==CrashPoint::Acknowledgement{2}else{1},
        "fence_verified":after["epoch"].as_u64().unwrap()>before["epoch"].as_u64().unwrap()
            && report["anchor_after"]==report["expected"]})
}

pub(super) fn run(dir: &Path, plant: bool) -> Value {
    let mut report = Report::new(dir, true);
    for row in report.manifest["scenarios"].clone().as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        for seed in manifest::seeds(row) {
            let item = if let Some(cut) = CrashPoint::ALL.into_iter().find(|c| c.as_str() == id) {
                publication(cut, seed)
            } else {
                interrupted(id, seed, plant && id == "mid_slice" && seed == 17)
            };
            report.add(row, item);
        }
    }
    let anchors = |key: &str| {
        report
            .items
            .iter()
            .map(|i| i["store"][key]["heads"].clone())
            .collect::<Vec<_>>()
    };
    let before = anchors("before");
    let after = anchors("after");
    let state = json!({"anchor_before":digest(&json!(before)),"anchor_after":digest(&json!(after)),
        "scope":"process reopen only"});
    report.finish(state)
}
