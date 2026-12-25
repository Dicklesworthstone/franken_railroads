use super::*;
use asupersync::runtime::RuntimeBuilder;
use frr_core::{
    ids::{CellId, IdemKey, Mode, PrincipalId, ProviderLaneId, SchemaId, SnapshotRef, WorldId},
    key::CompartmentId,
};
use frr_runtime::{
    admission::{AdmissionConfig, AdmissionRequest, RequestClass, SessionId, SessionSurface},
    clock::MonotonicDeadlineClock,
    job::{JobReceipt, SweepLimits, WorldAddr, WorldRunner, WorldSliceOutcome, WorldWork},
    region::DaemonRegion,
    sweep::{SweepCells, SweepHandle, SweepPlan, SweepPool, SweepWorld},
};
use frr_store::memory::MemoryStore;
use std::{
    future::{Future, poll_fn},
    num::NonZeroUsize,
    sync::{Arc, Condvar, Mutex},
    task::{Poll, Waker},
    time::Duration,
};

type Fallible<T> = Result<T, Box<dyn std::error::Error>>;

fn cells() -> SweepCells {
    let id = |s: &str| CellId::from_digest(Digest::hash(s.as_bytes()));
    SweepCells {
        admission: id("t17.admission"),
        slices: id("t17.slices"),
        diagnostics: id("t17.diagnostics"),
        results: id("t17.results"),
    }
}

fn plan(s: &Stratum, i: u32, first: usize, last: usize) -> Fallible<SweepPlan> {
    let root = s.input(i, first);
    Ok(SweepPlan {
        request: AdmissionRequest {
            idem_key: IdemKey::from_digest(root),
            principal: PrincipalId::new(17),
            session: SessionId(1),
            surface: SessionSurface::Cli,
            provider_lane: ProviderLaneId::new(1),
            deployment_lane: NAME.into(),
            mode: Mode::Sim,
            read_set: root,
            verb_version: SchemaId::new("sweep.run", 1).map_err(|e| format!("{e:?}"))?,
            input_bytes: 0,
            projected_output_bytes: 0,
            active_worlds: 0,
            retained_results: 0,
            class: RequestClass::Batch,
        },
        compartment: CompartmentId::new_checked(17),
        limits: SweepLimits {
            active_worlds: NonZeroUsize::MIN,
            queued_worlds: QUEUED,
            retained_results: QUEUED + 1,
            working_bytes: WORKING,
            events_per_world: 2,
            wall_limit_ms: 30_000,
        },
        slice_quantum: 1,
        worlds: (first..=last)
            .map(|w| SweepWorld {
                address: WorldAddr::new(WorldId::new(w as u64 + 1)),
                input_root: s.input(i, w),
                working_bytes: WORKING,
                result_bytes: RESULT,
            })
            .collect(),
    })
}

// Only the blocking world runner waits on a condvar. Wake the async client
// at a real event boundary, with the worker and its byte charge still held.
#[derive(Default)]
struct Gate {
    entered: bool,
    client: Option<Waker>,
    released: bool,
    timed_out: bool,
    returned: Option<u64>,
}

struct Handler {
    clock: MonotonicDeadlineClock,
    gate: Mutex<Gate>,
    wake: Condvar,
    plant: bool,
}

struct Release(Arc<Handler>);
impl Drop for Release {
    fn drop(&mut self) {
        self.0.release();
    }
}

impl Handler {
    fn now(&self) -> u64 {
        self.clock.uptime().as_std().as_nanos() as u64
    }
    fn release(&self) {
        self.gate.lock().unwrap().released = true;
        self.wake.notify_all();
    }
    async fn ready(&self, handle: &SweepHandle<MemoryStore>) -> Fallible<()> {
        let mut terminal = Box::pin(handle.wait());
        poll_fn(|cx| {
            {
                let mut gate = self.gate.lock().unwrap();
                if gate.entered {
                    return Poll::Ready(Ok(()));
                }
                gate.client = Some(cx.waker().clone());
            }
            match terminal.as_mut().poll(cx) {
                Poll::Ready(report) => Poll::Ready(Err(format!(
                    "sweep ended before saturation: {report:?}"
                )
                .into())),
                Poll::Pending => Poll::Pending,
            }
        })
        .await
    }
}

impl WorldRunner for Handler {
    fn run_slice(
        &self,
        work: WorldWork,
        limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        let first = work.address == WorldAddr::new(WorldId::new(1));
        if limit == 0 || stop() {
            return WorldSliceOutcome::Stopped {
                events: 0,
                resume: SnapshotRef::from_digest(work.input_root),
            };
        }
        if first {
            let client = {
                let mut gate = self.gate.lock().unwrap();
                gate.entered = true;
                gate.client.take()
            };
            if let Some(waker) = client {
                waker.wake();
            }
            let (mut gate, _) = self
                .wake
                .wait_timeout_while(self.gate.lock().unwrap(), Duration::from_secs(5), |g| {
                    !g.released
                })
                .unwrap();
            gate.timed_out = !gate.released;
        }
        let mut root = work.input_root;
        let start = self.now();
        loop {
            for _ in 0..if first { SLOW } else { FAST } {
                root = Digest::hash(root.as_bytes());
            }
            // Potency fixture only. Delay the next poll past the 50 ms
            // comparison even after the caller has issued cancellation.
            if !self.plant || !first || self.now() - start >= 60_000_000 {
                break;
            }
        }
        let cancelled = stop();
        if first {
            self.gate.lock().unwrap().returned = Some(self.now());
        }
        if cancelled {
            WorldSliceOutcome::Stopped {
                events: 1,
                resume: SnapshotRef::from_digest(root),
            }
        } else {
            WorldSliceOutcome::Finished {
                events: 1,
                output_root: root,
            }
        }
    }
}

async fn probe(owner: &DaemonRegion, s: &Stratum, i: u32, plant: bool) -> Fallible<Probe> {
    let mut cfg = AdmissionConfig::reference_default();
    cfg.sweep_worker_pool_cap = 1;
    cfg.finalizer.max_inflight = 2;
    cfg.batch.max_inflight = 1;
    cfg.batch.max_active_worlds = 1;
    cfg.batch.max_queue = QUEUED;
    cfg.batch.max_input_bytes = WORKING;
    cfg.batch.max_retained_results = QUEUED + 1;
    let pool = SweepPool::new(
        MemoryStore::new(),
        cfg,
        cells(),
        RESULT * (QUEUED + 1) as u64,
    )?;
    let runner = Arc::new(Handler {
        clock: MonotonicDeadlineClock::system(),
        gate: Mutex::default(),
        wake: Condvar::new(),
        plant,
    });
    let _release = Release(runner.clone());
    let queued = s.kind == Kind::QueuedCancel;
    let busy = pool.start(
        owner,
        plan(s, i, 0, if queued { 0 } else { QUEUED })?,
        runner.clone(),
    )?;
    runner.ready(&busy).await?;
    let waiting = if queued {
        Some(pool.start(owner, plan(s, i, 1, QUEUED)?, runner.clone())?)
    } else {
        None
    };
    let target = waiting.as_ref().unwrap_or(&busy);
    let live = busy.progress();
    let pending = waiting.as_ref().map(|h| h.progress());
    let occupancy = pool.admission_metrics().occupancy;
    let census = Census {
        queued_worlds: live.enrolled - live.admitted
            + pending.as_ref().map_or(0, |p| p.enrolled - p.admitted),
        active_worlds: live.active,
        workers: occupancy.sweep_workers,
        finalizers: occupancy.finalizer,
        working_bytes: pool.byte_accounts().working_bytes,
        ..Census::default()
    };
    let root = s.input(i, 0);
    let mut p = Probe {
        index: i,
        input: root.to_string(),
        issue_ns: 0,
        arrival_ns: 0,
        cancel_accepted_ns: None,
        handler_return_ns: None,
        finalizer_ns: None,
        observed_ns: 0,
        disposition: Disposition::Invalid,
        disposition_ref: None,
        census,
    };
    p.issue_ns = runner.now();
    p.arrival_ns = runner.now();
    if s.kind == Kind::InteractiveUnderSweep {
        let reply = target.query_active(IdemKey::from_digest(root));
        p.observed_ns = runner.now();
        if let Ok(1) = reply {
            p.disposition = Disposition::EligibleResponse;
            p.disposition_ref = Some(Digest::hash(&1u64.to_be_bytes()).to_string());
        }
        runner.release();
        let report = busy.wait().await?;
        p.census.retained_results = report.worlds().len();
        p.census.retained_bytes = pool.byte_accounts().retained_result_bytes;
        // Verify the slow and fast worlds after the client interval. A short
        // reply is ineligible if the supposedly competing work was elided.
        if !matches!(report.receipt, JobReceipt::Complete { .. })
            || report.worlds().len() != QUEUED + 1
            || report.worlds().iter().enumerate().any(|(w, result)| {
                let input = s.input(i, w);
                let hashes = if w == 0 { SLOW } else { FAST };
                let output = (0..hashes).fold(input, |d, _| Digest::hash(d.as_bytes()));
                result.address != WorldAddr::new(WorldId::new(w as u64 + 1))
                    || result.input_root != input
                    || result.output_root != output
            })
        {
            p.disposition = Disposition::Invalid;
        }
    } else {
        let accepted = target.cancel()?;
        p.cancel_accepted_ns = Some(runner.now());
        if !queued {
            runner.release();
        }
        let report = target.wait().await?;
        p.observed_ns = runner.now();
        let progress = &report.progress;
        p.finalizer_ns = Some(u64::try_from(progress.measurements.finalizer_ns)?);
        let remaining = pool.admission_metrics().occupancy;
        if accepted
            && progress.active == 0
            && progress.admitted == usize::from(!queued)
            && remaining.finalizer == usize::from(queued)
            && remaining.sweep_workers == usize::from(queued)
            && matches!(report.receipt, JobReceipt::Cancelled { .. })
            && let Some(audit) = report.audit
        {
            p.disposition = Disposition::Cancelled;
            p.disposition_ref = Some(audit.digest().to_string());
        }
        if queued {
            busy.cancel()?;
            runner.release();
            let background = busy.wait().await?;
            if !matches!(background.receipt, JobReceipt::Cancelled { .. })
                || background.audit.is_none()
            {
                p.disposition = Disposition::Invalid;
            }
        } else {
            p.handler_return_ns = runner.gate.lock().unwrap().returned;
        }
    }
    let bytes = pool.byte_accounts();
    p.census.outstanding_after_join = pool.admission_metrics().occupancy != Default::default()
        || bytes.working_bytes != 0
        || bytes.retained_result_bytes != 0;
    if runner.gate.lock().unwrap().timed_out {
        p.disposition = Disposition::TimedOut;
    }
    Ok(p)
}

pub(super) fn exercise(s: &Stratum, plant: bool) -> Result<Run, String> {
    let rt = RuntimeBuilder::current_thread()
        .blocking_threads(1, 4)
        .build()
        .map_err(|e| e.to_string())?;
    let owner = DaemonRegion::new(
        &rt.handle()
            .request_cx_with_budget(asupersync::Budget::INFINITE),
    )
    .map_err(|e| format!("{e:?}"))?;
    let mut probes = Vec::with_capacity(s.enrolled as usize);
    for i in 0..s.enrolled {
        let p = rt
            .block_on(probe(&owner, s, i, plant && i < 2))
            .map_err(|e| format!("{:?} probe {i}: {e}", s.kind))?;
        probes.push(p);
    }
    let summary = assess(s.enrolled, &probes, None)?;
    let handler = if plant {
        "ignore-cancel"
    } else {
        "chained-blake3"
    };
    Ok(Run {
        kind: s.kind,
        handler: handler.into(),
        probes_digest: Run::fingerprint(&probes)?,
        probes,
        summary,
    })
}
