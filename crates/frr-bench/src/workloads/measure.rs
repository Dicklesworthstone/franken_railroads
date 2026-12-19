//! Measure only the committed run. Generation, job admission, settlement,
//! host inspection and formatting are outside the interval.
use super::{Card, Day, SEED, Variant, execute, variants::Output};
use crate::host::{self, Allocation};
use frr_core::{
    Digest,
    ids::{CellId, WorldId},
    refusal::RefusalCode,
};
use frr_runtime::{
    clock::MonotonicDeadlineClock,
    job::{
        ReserveRequest, SliceDispatchConfig, SliceDispatcher, SliceLedger, SweepLimits, WorldAddr,
        WorldRunner, WorldSliceOutcome, WorldWork,
    },
};
use frr_store::memory::MemoryStore;
use rustix::time::{ClockId, clock_gettime};
use serde_json::{Value, json};
use std::{cell::RefCell, num::NonZeroUsize};

fn nanos(clock: ClockId) -> u64 {
    let t = clock_gettime(clock);
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}

#[cfg(feature = "mut-spike-time-seed")]
pub(super) fn cpu_ns() -> u64 {
    nanos(ClockId::ProcessCPUTime)
}

#[derive(serde::Serialize)]
pub struct Sample {
    pub output: Output,
    pub core_ns: u64,
    pub wall_ns: u64,
}

struct Trial {
    card: Card,
    variant: Variant,
    cpu_clock: ClockId,
    sample: RefCell<Option<Result<Sample, String>>>,
}

fn timed(
    day: &Day,
    variant: Variant,
    stop: &mut dyn FnMut() -> bool,
    clock: ClockId,
) -> Result<Sample, String> {
    let wall = MonotonicDeadlineClock::system();
    let start = wall.mark();
    let before = nanos(clock);
    let output = execute(day, variant, stop)?;
    let core_ns = nanos(clock)
        .checked_sub(before)
        .filter(|&t| t != 0)
        .ok_or("no charged CPU interval")?;
    Ok(Sample {
        output,
        core_ns,
        wall_ns: wall.elapsed_since(start).as_std().as_nanos() as u64,
    })
}

impl WorldRunner for Trial {
    fn run_slice(
        &self,
        _work: WorldWork,
        limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        let result = (|| {
            if limit != u64::from(self.card.events) {
                return Err("partial day grant".into());
            }
            let day = self.card.generate()?;
            let sample = timed(&day, self.variant, stop, self.cpu_clock)?;
            if sample.output.events != limit {
                return Err("incomplete day".into());
            }
            Ok(sample)
        })();
        let outcome = match &result {
            Ok(s) => WorldSliceOutcome::Finished {
                events: s.output.events,
                output_root: Digest::hash(s.output.state.as_bytes()),
            },
            Err(_) => WorldSliceOutcome::failed(RefusalCode::RC_610, None)
                .expect("registered job failure"),
        };
        *self.sample.borrow_mut() = Some(result);
        outcome
    }
}

pub fn admitted(card: Card, variant: Variant) -> Result<Sample, String> {
    admit_timed(card, variant, ClockId::ProcessCPUTime)
}

fn admit_timed(card: Card, variant: Variant, cpu_clock: ClockId) -> Result<Sample, String> {
    let total = u64::from(card.events);
    let cell = CellId::from_digest(Digest::hash(b"frr.t-kern-1.spike/cell"));
    let mut store = MemoryStore::new();
    let mut ledger = SliceLedger::new(cell);
    let bytes = 128 * 1024 * 1024;
    let limits = SweepLimits {
        active_worlds: NonZeroUsize::MIN,
        queued_worlds: 1,
        retained_results: 1,
        working_bytes: bytes,
        events_per_world: total,
        wall_limit_ms: 600_000,
    };
    let mut dispatcher = SliceDispatcher::new(limits, cell, bytes + 1024);
    let clock = MonotonicDeadlineClock::system();
    let start = clock.mark();
    let (grant, _) = ledger
        .reserve_slice(
            &mut store,
            ReserveRequest {
                run: Digest::hash(format!("{}#{variant:?}", card.digest()).as_bytes()),
                initial_cap: total,
                requested_events: total,
                caller_resume: None,
                now_monotonic_ms: 0,
                run_expiry_ms: 600_000,
            },
        )
        .map_err(|e| format!("reserve: {e:?}"))?;
    let trial = Trial {
        card,
        variant,
        cpu_clock,
        sample: RefCell::new(None),
    };
    let work = WorldWork::new(WorldAddr::new(WorldId::new(1)), card.digest(), None, grant);
    let report = dispatcher
        .dispatch_slice(
            &mut store,
            &trial,
            work,
            SliceDispatchConfig {
                quantum: total,
                working_bytes: bytes,
                result_bytes: 1024,
            },
            || clock.elapsed_since(start),
            |_| {},
        )
        .map_err(|e| format!("dispatch: {e:?}"))?;
    let sample = trial.sample.into_inner().ok_or("missing day")??;
    if !matches!(report.outcome, WorldSliceOutcome::Finished { events, .. } if events == total) {
        return Err(format!("settlement: {:?}", report.outcome));
    }
    Ok(sample)
}

// Matched pairs alternate order. Use the median signed difference, never
// a best run. Unit tests use the calling thread to exclude parallel tests.
pub fn calibrate() -> Result<Value, String> {
    let card = Card::new("subdivision", SEED)?;
    let mut pairs = Vec::new();
    let mut deltas = Vec::new();
    for i in 0..9 {
        let run = |v| admit_timed(card, v, ClockId::ThreadCPUTime);
        let (a, b) = if i % 2 == 0 {
            (run(Variant::Queue)?, run(Variant::Spin)?)
        } else {
            let spin = run(Variant::Spin)?;
            (run(Variant::Queue)?, spin)
        };
        if a.output != b.output || a.output.events != u64::from(card.events) {
            return Err("spin changed workload".into());
        }
        let delta_ps = (b.core_ns as i64 - a.core_ns as i64) * 1000 / i64::from(card.events);
        deltas.push(delta_ps);
        pairs.push(json!({"null_ns":a.core_ns,"spin_ns":b.core_ns,"delta_ps":delta_ps,"spin_first":i%2==1}));
    }
    deltas.sort_unstable();
    Ok(
        json!({"workload_digest":card.digest().to_string(),"events":card.events,"pairs":pairs,
        "median_delta_ps":deltas[4],"within_band":(800000..=1200000).contains(&deltas[4])}),
    )
}

fn peak_kib() -> Result<u64, String> {
    std::fs::read_to_string("/proc/self/status")
        .map_err(|e| format!("peak RSS unavailable: {e}"))?
        .lines()
        .find_map(|line| {
            line.strip_prefix("VmHWM:")?
                .split_whitespace()
                .next()?
                .parse()
                .ok()
        })
        .ok_or_else(|| "missing process peak RSS".into())
}

fn action_result(action: &str, args: &[String]) -> Result<Value, String> {
    match (action, args) {
        ("host", []) => Ok(json!({})),
        ("cards", []) => {
            let mut cards = Vec::new();
            for name in ["subdivision", "region", "continental"] {
                let card = Card::new(name, SEED)?;
                let day = card.generate()?;
                cards.push(json!({
                    "card": card, "workload_digest": card.digest().to_string(),
                    "generated": day.event_count(), "phase_counts": day.mix
                }));
            }
            Ok(json!({"workloads": cards}))
        }
        ("calibrate", []) => calibrate(),
        ("run", [name, kind]) => {
            let variant = match kind.as_str() {
                "queue" => Variant::Queue,
                "task" => Variant::Task,
                "fiber" => Variant::Fiber,
                "soa" => Variant::Soa,
                _ => return Err(format!("unknown spike variant {kind}")),
            };
            let card = Card::new(name, SEED)?;
            let sample = admitted(card, variant)?;
            let n = sample.output.events as f64;
            let core = sample.core_ns as f64;
            Ok(json!({
                "workload": name, "workload_digest": card.digest().to_string(), "variant": variant,
                "simulated_days": 1, "sample": sample, "peak_rss_kib": peak_kib()?,
                "events_per_core_second": n * 1e9 / core, "us_per_event": core / n / 1e3,
                "core_seconds_per_day": core / 1e9,
                "events_per_wall_second": n * 1e9 / sample.wall_ns as f64
            }))
        }
        _ => Err("invalid spike action or arity".into()),
    }
}

/// Output is raw benchmark evidence. The runner binds each process to the
/// same binary digest and an enforced scheduled allocation before comparison.
pub fn command(args: &[String]) -> Result<u8, (u8, String)> {
    let [spec, action, rest @ ..] = args else {
        return Err((
            2,
            "spike <allocation> host|cards|calibrate|run <world> <variant>".into(),
        ));
    };
    let allocation = Allocation::parse(spec).map_err(|e| (2, e))?;
    let capture = host::capture(&allocation);
    let before = host::sample_load_milli();
    let data = action_result(action, rest).map_err(|e| (5, e))?;
    let loads = [before, host::sample_load_milli()];
    let contended = host::host_contended(capture.pinning, capture.scheduled_cores, &loads);
    println!(
        "{}",
        json!({"schema":"frr.t-kern-1.spike/1","reality":"no-claim","label":"HYPOTHESIS",
        "host":capture,"load_milli":loads,"host_contended":contended,"result":data,"debug_assertions":cfg!(debug_assertions)})
    );
    Ok(0)
}
