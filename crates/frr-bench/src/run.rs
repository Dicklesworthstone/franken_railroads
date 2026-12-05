//! The runner (BD-0045): executes a workload through BD-0043's admitted job path (a durable slice
//! reservation, then `SliceDispatcher::dispatch_slice` into a `WorldRunner`) one phase at a time, and
//! emits one benchmark receipt per run. Kernel time (inside the runner) and wall time (the whole admitted
//! dispatch) are measured separately per phase (§33.5).

use std::cell::{Cell, RefCell};
use std::num::NonZeroUsize;

use frr_core::Digest;
use frr_core::ids::{CellId, SnapshotRef, WorldId};
use frr_harness::exit::HostAllocation;
use frr_runtime::clock::{DeadlineDuration, MonotonicDeadlineClock};
use frr_runtime::job::{
    ReserveRequest, SliceDispatchConfig, SliceDispatcher, SliceLedger, SweepLimits, WorldAddr,
    WorldRunner, WorldSliceOutcome, WorldWork,
};
use frr_store::memory::MemoryStore;

use crate::host::{self, Allocation};
use crate::receipt::{
    BenchReceipt, CALIBRATION_BAND_PS, CALIBRATION_TARGET_PS, Calibration, Diagnostics,
    PhaseReport, SCHEMA, WorkloadRef,
};
use crate::workload::{self, Kind, Workload};

/// Calibration repetitions; the median delta is reported, every sample is kept.
pub const CALIBRATION_REPS: usize = 9;
const MARKER_ROOM: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunConfig {
    pub allocation: Allocation,
    /// The diagnostic byte budget (MF-5); at least `MARKER_ROOM`.
    pub diag_budget_bytes: usize,
}

/// Diagnostics kept within a byte budget; the overflow is counted and marked, never stored.
struct Bounded {
    budget: usize,
    text: String,
    emitted: usize,
    dropped: usize,
}

impl Bounded {
    fn new(budget: usize) -> Self {
        Self {
            budget: budget.max(MARKER_ROOM),
            text: String::new(),
            emitted: 0,
            dropped: 0,
        }
    }
    fn push(&mut self, line: &str) {
        self.emitted += line.len();
        if self.dropped == 0 && self.text.len() + line.len() + MARKER_ROOM <= self.budget {
            self.text.push_str(line);
        } else {
            self.dropped += line.len();
        }
    }
    fn finish(mut self) -> Diagnostics {
        if self.dropped > 0 {
            self.text
                .push_str(&format!("[truncated: {} bytes dropped]\n", self.dropped));
        }
        Diagnostics {
            budget_bytes: self.budget,
            emitted_bytes: self.emitted,
            truncated: self.dropped > 0,
            text: self.text,
        }
    }
}

/// The world runner a phase executes in: runs `event_limit` events of the workload, timing only the
/// event loop (kernel time).
struct BenchRunner<'a> {
    workload: &'a Workload,
    clock: &'a MonotonicDeadlineClock,
    base: u64,
    kernel_ns: Cell<u64>,
    outputs: RefCell<Vec<u8>>,
    diag: &'a RefCell<Bounded>,
}

impl WorldRunner for BenchRunner<'_> {
    fn run_slice(
        &self,
        _work: WorldWork,
        event_limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        let mut outs = self.outputs.borrow_mut();
        let start = self.clock.mark();
        let mut ran = 0;
        while ran < event_limit {
            if stop() {
                break;
            }
            let i = self.base + ran;
            let out = self.workload.event(i, self.clock);
            outs.extend_from_slice(&out.to_be_bytes());
            if let Some(line) = self.workload.diagnostic(i, out) {
                self.diag.borrow_mut().push(&line);
            }
            ran += 1;
        }
        self.kernel_ns
            .set(self.clock.elapsed_since(start).as_std().as_nanos() as u64);
        if ran < event_limit {
            return WorldSliceOutcome::Stopped {
                events: ran,
                resume: SnapshotRef::from_digest(Digest::hash(&ran.to_be_bytes())),
            };
        }
        WorldSliceOutcome::Finished {
            events: ran,
            output_root: Digest::hash(&outs),
        }
    }
}

/// A workload's phases through the admitted job path, without host capture.
struct Execution {
    phases: Vec<PhaseReport>,
    outputs: Vec<u8>,
    diagnostics: Diagnostics,
    /// From before the first reservation to after the last settlement.
    total_wall_ns: u64,
}

fn execute(
    w: &Workload,
    budget: usize,
    clock: &MonotonicDeadlineClock,
) -> Result<Execution, String> {
    let run_start = clock.mark();
    let cell = CellId::from_digest(Digest::hash(b"frr-bench slice ledger"));
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cell);
    let max_events = w.plan.startup.max(w.plan.warm).max(w.plan.sustained).max(1);
    let limits = SweepLimits {
        active_worlds: NonZeroUsize::MIN,
        queued_worlds: 1,
        retained_results: 4,
        working_bytes: 1 << 20,
        events_per_world: max_events,
        wall_limit_ms: 600_000,
    };
    let mut dispatcher = SliceDispatcher::new(limits, cell, 1 << 20);
    let diag = RefCell::new(Bounded::new(budget));
    let (mut phases, mut outputs, mut base) = (Vec::new(), Vec::new(), 0u64);
    for (name, events) in w.plan.phases() {
        if events == 0 {
            continue;
        }
        let phase_start = clock.mark();
        let run = Digest::hash(format!("{}#{name}#{}", w.input_digest(), w.version).as_bytes());
        let (grant, _commit) = ledger
            .reserve_slice(
                &mut store,
                ReserveRequest {
                    run,
                    initial_cap: events,
                    requested_events: events,
                    caller_resume: None,
                    now_monotonic_ms: 0,
                    run_expiry_ms: u64::MAX / 2,
                },
            )
            .map_err(|e| format!("{name}: reserve: {e:?}"))?;
        let runner = BenchRunner {
            workload: w,
            clock,
            base,
            kernel_ns: Cell::new(0),
            outputs: RefCell::new(Vec::new()),
            diag: &diag,
        };
        let work = WorldWork::new(
            WorldAddr::new(WorldId::new(1)),
            w.input_digest(),
            None,
            grant,
        );
        let report = dispatcher
            .dispatch_slice(
                &mut store,
                &runner,
                work,
                SliceDispatchConfig {
                    quantum: events,
                    working_bytes: 1_024,
                    result_bytes: 0,
                },
                || DeadlineDuration::ZERO,
                |_| {},
            )
            .map_err(|e| format!("{name}: dispatch: {e:?}"))?;
        let ran = match report.outcome {
            WorldSliceOutcome::Finished { events, .. } => events,
            other => return Err(format!("{name}: the phase did not finish: {other:?}")),
        };
        let wall_ns = clock.elapsed_since(phase_start).as_std().as_nanos() as u64;
        diag.borrow_mut().push(&format!(
            "phase {name}: {ran} events, kernel {} ns, wall {wall_ns} ns\n",
            runner.kernel_ns.get()
        ));
        outputs.extend_from_slice(&runner.outputs.borrow());
        phases.push(PhaseReport {
            phase: name.into(),
            events: ran,
            kernel_ns: runner.kernel_ns.get(),
            wall_ns,
        });
        base += ran;
    }
    Ok(Execution {
        phases,
        outputs,
        diagnostics: diag.into_inner().finish(),
        total_wall_ns: clock.elapsed_since(run_start).as_std().as_nanos() as u64,
    })
}

/// Per sustained event, in picoseconds: the sustained phase's kernel time. Mutant
/// `mut-bench-include-setup` charges the whole run's wall time (setup, startup and warm included) to it.
fn per_event_ps(x: &Execution) -> u64 {
    let sustained = x.phases.iter().find(|p| p.phase == "sustained");
    let events = sustained.map_or(1, |p| p.events.max(1));
    let ns = if cfg!(feature = "mut-bench-include-setup") {
        eprintln!(
            "MUTANT_ACTIVATED: mut-bench-include-setup (per-event figure from wall time including setup)"
        );
        x.total_wall_ns
    } else {
        sustained.map_or(0, |p| p.kernel_ns)
    };
    ns.saturating_mul(1000) / events
}

/// The spin handler's added cost per event over the null baseline, `reps` times, median reported.
pub fn calibrate(
    spin: &Workload,
    reps: usize,
    clock: &MonotonicDeadlineClock,
) -> Result<Calibration, String> {
    let null = workload::lookup("null").ok_or("no null workload")?;
    let (mut spins, mut nulls) = (Vec::with_capacity(reps), Vec::with_capacity(reps));
    for _ in 0..reps.max(1) {
        spins.push(per_event_ps(&execute(spin, MARKER_ROOM * 4, clock)?));
        nulls.push(per_event_ps(&execute(&null, MARKER_ROOM * 4, clock)?));
    }
    let deltas: Vec<u64> = spins
        .iter()
        .zip(&nulls)
        .map(|(s, n)| s.saturating_sub(*n))
        .collect();
    let mut sorted = deltas.clone();
    sorted.sort_unstable();
    let median = sorted[sorted.len() / 2];
    // Preemption on a shared host only ever lengthens a run, so the band is checked on the
    // least-disturbed run of each workload rather than on a median of noisy differences.
    let robust = spins
        .iter()
        .min()
        .copied()
        .unwrap_or(0)
        .saturating_sub(nulls.iter().min().copied().unwrap_or(0));
    Ok(Calibration {
        target_ps_per_event: CALIBRATION_TARGET_PS,
        band_ps: CALIBRATION_BAND_PS,
        within_band: (CALIBRATION_BAND_PS.0..=CALIBRATION_BAND_PS.1).contains(&robust),
        delta_ps_samples: deltas,
        delta_ps_median: median,
        delta_ps_robust: robust,
    })
}

/// One benchmark run: host capture, the phases through the admitted path, load sampled before, during
/// and after, the `host-contended` flag, and (for a spin workload) the calibration.
pub fn run(w: &Workload, cfg: &RunConfig) -> Result<BenchReceipt, String> {
    let clock = MonotonicDeadlineClock::system();
    let hc = host::capture(&cfg.allocation);
    let mut samples = vec![host::sample_load_milli()];
    let x = execute(w, cfg.diag_budget_bytes, &clock)?;
    samples.push(host::sample_load_milli());
    let calibration = match w.kind {
        Kind::Spin { .. } => Some(calibrate(w, CALIBRATION_REPS, &clock)?),
        _ => None,
    };
    samples.push(host::sample_load_milli());
    let contended = host::host_contended(hc.pinning, hc.scheduled_cores, &samples);
    let load_milli = if cfg!(feature = "mut-bench-drop-load") {
        eprintln!("MUTANT_ACTIVATED: mut-bench-drop-load (load_milli omitted from the receipt)");
        None
    } else {
        samples
            .iter()
            .copied()
            .collect::<Option<Vec<u32>>>()
            .and_then(|v| v.into_iter().max())
    };
    let mut r = BenchReceipt {
        schema: SCHEMA.into(),
        workload: WorkloadRef {
            name: w.name.into(),
            version: w.version,
            input_digest: w.input_digest().to_string(),
        },
        host: HostAllocation {
            host: hc.host.clone(),
            scheduled_cores: hc.scheduled_cores,
            load_milli,
        },
        declared_allocation: hc.declared.clone(),
        applied_affinity: hc.applied_affinity.clone(),
        pinning: hc.pinning,
        load_samples_milli: samples,
        host_contended: contended,
        phases: x.phases,
        outputs_digest: Digest::hash(&x.outputs).to_string(),
        diagnostics: x.diagnostics,
        calibration,
        digest: String::new(),
    };
    r.digest = r.compute_digest();
    Ok(r)
}
