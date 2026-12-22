//! Each train has independent state. Only the queue variant enforces global
//! causal order. Matching per-train reductions is a workload control, never
//! evidence that tasks or fibers can replace the kernel.
use super::{Day, Event, Train};
use asupersync::{
    channel::mpsc,
    cx::fiber,
    runtime::{RuntimeBuilder, yield_now},
};
use frr_core::Digest;
use frr_kernel::{
    EventKey, Tick,
    frontier::{Frontier, FrontierLimits, OriginCounter, assign_child},
};
use frr_runtime::clock::MonotonicDeadlineClock;

#[cfg(not(feature = "mut-spike-unstable-tie"))]
pub use frr_kernel::queue::EventQueue as Agenda;

#[cfg(feature = "mut-spike-unstable-tie")]
mod unstable {
    use frr_kernel::{EventKey, KernelFault};
    use std::{cmp::Reverse, collections::BinaryHeap};
    type Entry = Reverse<((i64, u16, u8), u32, EventKey)>;
    #[derive(Default)]
    pub struct Agenda(BinaryHeap<Entry>);
    impl Agenda {
        pub fn new() -> Self {
            eprintln!(
                "MUTANT_ACTIVATED: mut-spike-unstable-tie (binary heap compares arena slot before target)"
            );
            Self::default()
        }
        pub fn push(&mut self, k: EventKey, i: u32) -> Result<(), KernelFault> {
            self.0
                .push(Reverse(((k.t.get(), k.round, k.phase.into()), i, k)));
            Ok(())
        }
        pub fn pop(&mut self) -> Option<(EventKey, u32)> {
            self.0.pop().map(|Reverse((_, i, k))| (k, i))
        }
    }
}
#[cfg(feature = "mut-spike-unstable-tie")]
pub use unstable::Agenda;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Variant {
    Queue,
    Spin,
    Task,
    Fiber,
    Soa,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct Output {
    pub events: u64,
    pub state: String,
    pub time_steps: u64,
}

#[derive(Clone, Copy, Default)]
struct State {
    value: u64,
    count: u32,
}

impl State {
    fn apply(&mut self, event: Event) {
        self.value =
            self.value.rotate_left(7) ^ (u64::from(event.second) << 8 | event.phase as u64);
        self.count += 1;
    }
}

fn queue(day: &Day, spin: bool, stop: &mut dyn FnMut() -> bool) -> Result<Vec<State>, String> {
    let mut agenda = Agenda::new();
    let mut states = vec![State::default(); day.trains.len()];
    let mut frontier = Frontier::EMPTY;
    let clock = MonotonicDeadlineClock::system();
    for (i, train) in day.trains.iter().enumerate() {
        let event = train.events[0];
        agenda
            .push(
                EventKey {
                    t: Tick::new(i64::from(event.second) * 1000),
                    round: 0,
                    phase: event.phase,
                    target: train.entity,
                    origin: train.entity,
                    oseq: 0,
                },
                i as u32,
            )
            .map_err(|e| format!("{e:?}"))?;
    }
    if spin && cfg!(feature = "mut-spike-spin-elided") {
        eprintln!("MUTANT_ACTIVATED: mut-spike-spin-elided (no observable handler work)");
    }
    let mut committed = 0_u64;
    while let Some((key, slot)) = agenda.pop() {
        if committed.is_multiple_of(4096) && stop() {
            return Err("queue deadline".into());
        }
        let train = &day.trains[slot as usize];
        let state = &mut states[slot as usize];
        if key.origin != train.entity || key.oseq != u64::from(state.count) {
            return Err("payload arena identity mismatch".into());
        }
        frontier
            .advance(&key, FrontierLimits::DEFAULT)
            .map_err(|e| format!("{e:?}"))?;
        if spin && !cfg!(feature = "mut-spike-spin-elided") {
            let before = clock.mark();
            while clock.elapsed_since(before).as_std().as_nanos() < 1000 {
                std::hint::spin_loop();
            }
        }
        state.apply(train.events[state.count as usize]);
        committed += 1;
        if let Some(next) = train.events.get(state.count as usize) {
            let mut counter = OriginCounter::from_next(train.entity, u64::from(state.count));
            let child = assign_child(
                &key,
                Tick::new(i64::from(next.second) * 1000),
                next.phase,
                train.entity,
                &mut counter,
            )
            .map_err(|e| format!("{e:?}"))?;
            agenda.push(child, slot).map_err(|e| format!("{e:?}"))?;
        }
    }
    Ok(states)
}

// Each entity owns a bounded mailbox. The current-thread executor cannot
// run a receiver before the producer fills the declared train schedule.
async fn task_chunk(
    handle: &asupersync::runtime::RuntimeHandle,
    trains: &[Train],
) -> Result<Vec<State>, String> {
    let mut tasks = Vec::with_capacity(trains.len());
    for train in trains {
        let n = train.events.len();
        let (tx, mut rx) = mpsc::channel(n);
        for event in &train.events {
            tx.try_send(*event)
                .map_err(|_| "bounded train mailbox refused event")?;
        }
        drop(tx);
        tasks.push(
            handle
                .try_spawn(async move {
                    let mut state = State::default();
                    for _ in 0..n {
                        state.apply(rx.try_recv().map_err(|_| "missing mailbox event")?);
                        yield_now().await;
                    }
                    Ok::<_, String>(state)
                })
                .map_err(|e| format!("task admission: {e:?}"))?,
        );
    }
    let mut states = Vec::with_capacity(tasks.len());
    for task in tasks {
        states.push(task.await?);
    }
    Ok(states)
}

async fn fiber_chunk(trains: &[Train]) -> Result<Vec<State>, String> {
    fiber::scope(|scope| async move {
        let mut handles = Vec::with_capacity(trains.len());
        for train in trains {
            handles.push(scope.spawn(async move {
                let mut state = State::default();
                for &event in &train.events {
                    state.apply(event);
                    yield_now().await;
                }
                state
            }));
        }
        let mut states = Vec::with_capacity(handles.len());
        for h in handles {
            states.push(h.await.map_err(|e| format!("fiber: {e:?}"))?)
        }
        Ok(states)
    })
    .await
}

fn cooperative(
    day: &Day,
    tasks: bool,
    stop: &mut dyn FnMut() -> bool,
) -> Result<Vec<State>, String> {
    let rt = RuntimeBuilder::current_thread()
        .build()
        .map_err(|e| e.to_string())?;
    let handle = rt.handle();
    let mut states = Vec::with_capacity(day.trains.len());
    for chunk in day.trains.chunks(32) {
        if stop() {
            return Err("task/fiber deadline".into());
        }
        states.extend(if tasks {
            rt.block_on(task_chunk(&handle, chunk))?
        } else {
            rt.block_on(fiber_chunk(chunk))?
        });
    }
    Ok(states)
}

// One-second ticks, scanning all active trains. Index, next deadline and
// state are separate columns. A completed train remains active for the
// rest of its declared six-hour window.
fn stepped(day: &Day, stop: &mut dyn FnMut() -> bool) -> Result<(Vec<State>, u64), String> {
    let mut states = vec![State::default(); day.trains.len()];
    let mut due: Vec<_> = day.trains.iter().map(|t| t.events[0].second).collect();
    let mut starts: Vec<_> = (0..day.trains.len()).collect();
    starts.sort_unstable_by_key(|&i| due[i]);
    let mut first = 0;
    let mut last = 0;
    let mut steps = 0_u64;
    for second in 0..day.card.seconds {
        if second % 16 == 0 && stop() {
            return Err("time-step deadline".into());
        }
        while last < starts.len() && due[starts[last]] == second {
            last += 1
        }
        while first < last
            && day.trains[starts[first]].events[0].second + day.card.active_seconds <= second
        {
            first += 1
        }
        steps += (last - first) as u64;
        for &i in &starts[first..last] {
            while due[i] == second {
                let train = &day.trains[i];
                let state = &mut states[i];
                state.apply(train.events[state.count as usize]);
                due[i] = train
                    .events
                    .get(state.count as usize)
                    .map_or(u32::MAX, |e| e.second);
            }
        }
    }
    Ok((states, steps))
}

pub fn execute(
    day: &Day,
    variant: Variant,
    stop: &mut dyn FnMut() -> bool,
) -> Result<Output, String> {
    let (states, time_steps) = match variant {
        Variant::Queue | Variant::Spin => (queue(day, variant == Variant::Spin, stop)?, 0),
        Variant::Task | Variant::Fiber => (cooperative(day, variant == Variant::Task, stop)?, 0),
        Variant::Soa => stepped(day, stop)?,
    };
    if states.len() != day.trains.len() {
        return Err("missing train".into());
    }
    let mut hash = blake3::Hasher::new();
    let mut events = 0;
    for (train, state) in day.trains.iter().zip(states) {
        if train.events.len() != state.count as usize {
            return Err("incomplete train".into());
        }
        events += u64::from(state.count);
        hash.update(&train.entity.to_bytes());
        hash.update(&state.count.to_be_bytes());
        hash.update(&state.value.to_be_bytes());
    }
    Ok(Output {
        events,
        state: Digest::from_bytes(*hash.finalize().as_bytes()).to_string(),
        time_steps,
    })
}
