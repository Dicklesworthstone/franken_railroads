//! Physical execution stays behind the admitted, capability-free slice boundary.
use super::{Descriptor, Options, Projection};
use crate::run_physical::{ReplayInputs, duties, fuel::Meter, prepare, work::Tracker};
use frr_core::{Digest, ids::SnapshotRef, refusal::RefusalCode};
use frr_kernel::movement::{MovementReplay, MovementReport};
use frr_runtime::job::{
    ByteAccounts, RegisteredRefusalCode, WorldAddr, WorldRunner, WorldSliceOutcome, WorldWork,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicU64, Ordering},
    },
};

const SLICE_HISTORY: usize = 16;
const ERROR_CHARS: usize = 1_024;

struct Snapshot {
    bytes: Vec<u8>,
    card: &'static str,
    digest: Digest,
    input: Digest,
    topology: Digest,
    report: MovementReport,
    fuel: Option<Value>,
    maintenance: Option<Value>,
    duties: Option<Value>,
}

#[derive(Default)]
struct State {
    replay: Option<MovementReplay>,
    meter: Option<Meter>,
    work: Option<Tracker>,
    latest: Option<Arc<Snapshot>>,
    topology: Option<Digest>,
    card: Option<&'static str>,
    assignments: Option<Value>,
    slice_limits: Vec<u64>,
    slice_count: u64,
    error: Option<String>,
    exported: Option<PathBuf>,
}

struct World {
    descriptor: Descriptor,
    state: Mutex<State>,
}

/// These reservations deliberately outlive runtime working-byte retirement:
/// cancellation may happen between callbacks, leaving a replay or safe snapshot
/// owned by this adapter until the drained result is exported. The reservation
/// also covers old/new checkpoint coexistence and report construction.
struct Retention {
    accounts: ByteAccounts,
    bytes: u64,
}

impl Drop for Retention {
    fn drop(&mut self) {
        let _ = self.accounts.release_retained(self.bytes, &mut |_| {});
    }
}

pub(super) struct PhysicalRunner {
    // Drop the actual retained data before releasing its reservation.
    worlds: BTreeMap<WorldAddr, World>,
    card: String,
    inputs: ReplayInputs,
    checkpoint_bytes: u64,
    max_events: u64,
    failure_code: RegisteredRefusalCode,
    calls: AtomicU64,
    retention: Retention,
}

fn locked(state: &Mutex<State>) -> MutexGuard<'_, State> {
    // A worker panic must not erase an earlier safe checkpoint during export.
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl PhysicalRunner {
    pub(super) fn new(
        options: &Options,
        descriptors: &[Descriptor],
        inputs: ReplayInputs,
        projection: Projection,
    ) -> Result<Self, String> {
        let mut accounts = ByteAccounts::new(0, projection.caller_retained);
        accounts
            .transfer_to_retained(0, projection.caller_retained, &mut |_| {})
            .map_err(|error| error.to_string())?;
        let retention = Retention {
            accounts,
            bytes: projection.caller_retained,
        };
        Ok(Self {
            worlds: descriptors
                .iter()
                .map(|descriptor| {
                    (
                        descriptor.address,
                        World {
                            descriptor: descriptor.clone(),
                            state: Mutex::new(State::default()),
                        },
                    )
                })
                .collect(),
            card: options.card.clone(),
            inputs,
            checkpoint_bytes: options.checkpoint_bytes,
            max_events: options.max_events,
            failure_code: RegisteredRefusalCode::new(RefusalCode::RC_610)
                .map_err(|error| error.to_string())?,
            calls: AtomicU64::new(0),
            retention,
        })
    }

    pub(super) fn calls(&self) -> u64 {
        self.calls.load(Ordering::SeqCst)
    }

    pub(super) fn retained_bytes(&self) -> u64 {
        self.retention.accounts.snapshot().retained_result_bytes
    }

    fn failed(&self, state: &mut State, events: u64, error: impl AsRef<str>) -> WorldSliceOutcome {
        state.error = Some(error.as_ref().chars().take(ERROR_CHARS).collect());
        state.replay = None;
        WorldSliceOutcome::Failed {
            code: self.failure_code,
            events: Some(events),
        }
    }

    /// Call only after `SweepHandle::wait`: no worker can still own a callback.
    /// A between-slice cancellation may leave a replay here; its last checkpoint
    /// stays reserved and available after the unused replay is retired.
    pub(super) fn retire_and_export(&self, directory: Option<&Path>) -> Result<(), String> {
        for world in self.worlds.values() {
            locked(&world.state).replay = None;
        }
        let Some(directory) = directory else {
            return Ok(());
        };
        fs::create_dir_all(directory).map_err(|error| {
            format!(
                "create checkpoint directory {}: {error}",
                directory.display()
            )
        })?;
        for world in self.worlds.values() {
            let mut state = locked(&world.state);
            let Some(snapshot) = &state.latest else {
                continue;
            };
            let path = directory.join(format!("seed-{}.checkpoint", world.descriptor.seed));
            let mut output = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map_err(|error| format!("create checkpoint {}: {error}", path.display()))?;
            output
                .write_all(&snapshot.bytes)
                .and_then(|()| output.flush())
                .map_err(|error| format!("write checkpoint {}: {error}", path.display()))?;
            state.exported = Some(path);
        }
        Ok(())
    }

    pub(super) fn rows(&self, completed: Option<&[WorldAddr]>) -> Vec<Value> {
        self.worlds
            .iter()
            .filter_map(|(address, world)| {
                if completed.is_some_and(|addresses| !addresses.contains(address)) {
                    return None;
                }
                let state = locked(&world.state);
                let snapshot = state.latest.as_ref()?;
                let report = &snapshot.report;
                let mut row = json!({
                    "seed": world.descriptor.seed.to_string(),
                    "input_root": world.descriptor.input_root,
                    "assignments": state.assignments,
                    "physical": {
                        "schema": "frr.physical-replay/v1",
                        "card": snapshot.card,
                        "seed": world.descriptor.seed.to_string(),
                        "status": if report.pending == 0 { "completed" } else { "paused" },
                        "input_digest": snapshot.input,
                        "topology_digest": snapshot.topology,
                        "events": report.events,
                        "pending": report.pending,
                        "frontier_tick_ms": report.frontier.map(|key| key.t.get()),
                        "cars": report.cars,
                        "trace": report.trace,
                        "checkpoint_digest": snapshot.digest,
                        "totals": {
                            "gross_mass_distance_kg_mm": report.kg_mm.get().to_string(),
                            "train_distance_mm": report.distance_mm.to_string(),
                            "car_distance_mm": report.car_mm.get().to_string(),
                        },
                    },
                    "slice_limits": state.slice_limits,
                    "slice_count": state.slice_count,
                    "slice_limits_truncated": state.slice_count > SLICE_HISTORY as u64,
                    "checkpoint": {
                        "path": state.exported,
                        "digest": snapshot.digest,
                        "bytes": snapshot.bytes.len(),
                    },
                    "error": state.error,
                });
                if let Some(summary) = &snapshot.fuel {
                    row["physical"]["fuel"] = summary.clone();
                }
                if let Some(summary) = &snapshot.maintenance {
                    row["physical"]["maintenance"] = summary.clone();
                }
                if let Some(summary) = &snapshot.duties {
                    row["physical"]["crew_duties"] = summary.clone();
                }
                Some(row)
            })
            .collect()
    }

    pub(super) fn errors(&self) -> Vec<Value> {
        self.worlds
            .values()
            .filter_map(|world| {
                let state = locked(&world.state);
                state.error.as_ref().map(|error| {
                    json!({
                        "seed": world.descriptor.seed.to_string(), "error": error,
                        "input_root": world.descriptor.input_root,
                    })
                })
            })
            .collect()
    }

    /// This digest commits physical outputs only, independent of admission
    /// configuration and completion order. The runtime receipt separately binds
    /// the limits that authorized those outputs.
    pub(super) fn aggregate(
        &self,
        results: &[frr_runtime::sweep::WorldResult],
    ) -> Result<Digest, String> {
        if results.len() != self.worlds.len() {
            return Err("completed sweep omitted an enrolled world".into());
        }
        // A rate change reprices the same replay. Bind the card even when
        // rounded amounts happen to coincide. Unpriced jobs keep v1.
        let mut bytes = if let Some(card) = &self.inputs.crew_pay {
            let mut domain = b"frr.physical-batch/aggregate/v2\0".to_vec();
            domain.extend_from_slice(card.digest.as_bytes());
            domain
        } else {
            b"frr.physical-batch/aggregate/v1\0".to_vec()
        };
        for world in self.worlds.values() {
            let state = locked(&world.state);
            let snapshot = state
                .latest
                .as_ref()
                .ok_or("completed world has no safe checkpoint")?;
            let result = results
                .iter()
                .find(|result| result.address == world.descriptor.address)
                .ok_or("completed sweep omitted a physical world")?;
            if snapshot.report.pending != 0
                || result.input_root != world.descriptor.input_root
                || result.output_root != snapshot.report.trace
                || result.attempts != snapshot.report.events
            {
                return Err("runtime result does not match the completed physical replay".into());
            }
            bytes.extend_from_slice(&world.descriptor.seed.to_be_bytes());
            bytes.extend_from_slice(snapshot.input.as_bytes());
            bytes.extend_from_slice(snapshot.topology.as_bytes());
            bytes.extend_from_slice(snapshot.report.trace.as_bytes());
            bytes.extend_from_slice(snapshot.digest.as_bytes());
            bytes.extend_from_slice(&snapshot.report.events.to_be_bytes());
        }
        Ok(Digest::hash(&bytes))
    }
}

impl WorldRunner for PhysicalRunner {
    fn run_slice(
        &self,
        work: WorldWork,
        event_limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let Some(world) = self.worlds.get(&work.address) else {
            return WorldSliceOutcome::Failed {
                code: self.failure_code,
                events: Some(0),
            };
        };
        let mut state = locked(&world.state);
        if world.state.is_poisoned() {
            return self.failed(&mut state, 0, "physical worker previously panicked");
        }
        state.slice_count += 1;
        if state.slice_limits.len() < SLICE_HISTORY {
            state.slice_limits.push(event_limit);
        }
        let expected = state
            .latest
            .as_ref()
            .map(|snapshot| SnapshotRef::from_digest(snapshot.digest));
        if work.has_grant()
            || work.input_root != world.descriptor.input_root
            || work.resume != expected
        {
            return self.failed(
                &mut state,
                0,
                "admitted world identity or safe checkpoint mismatch",
            );
        }
        if state.replay.is_none() {
            if state.latest.is_some() {
                return self.failed(
                    &mut state,
                    0,
                    "terminal physical world cannot spend another slice",
                );
            }
            // No generated topology, script, or replay exists before this
            // admitted callback. Prefix restoration would re-execute uncharged
            // events, so live replays stay bounded and charged between slices.
            let prepared = match prepare(&self.card, world.descriptor.seed, &self.inputs, None) {
                Ok(prepared) => prepared,
                Err(error) => return self.failed(&mut state, 0, error),
            };
            state.topology = Some(prepared.topology.digest());
            state.card = Some(prepared.topology.card);
            state.assignments = Some(prepared.assignments());
            state.meter = prepared.meter;
            state.work = prepared.work.map(|program| program.tracker);
            state.replay = Some(prepared.replay);
        }
        let mut attempts = 0;
        let mut stopped = false;
        while attempts < event_limit {
            if stop() {
                stopped = true;
                break;
            }
            let result = state
                .replay
                .as_mut()
                .expect("admitted replay exists")
                .step_with_context();
            match result {
                Ok(Some(_)) => attempts += 1,
                Ok(None) => break,
                Err(error) => {
                    // A failed event attempt also consumes the durable grant;
                    // the preceding slice's verified checkpoint remains safe.
                    return self.failed(&mut state, attempts + 1, error.to_string());
                }
            }
        }
        let State {
            replay,
            meter,
            work,
            ..
        } = &mut *state;
        let replay = replay.as_ref().expect("admitted replay exists");
        let report = replay.report();
        let checkpoint = replay.checkpoint();
        if checkpoint.bytes().len() as u64 > self.checkpoint_bytes {
            return self.failed(
                &mut state,
                attempts,
                "physical checkpoint exceeds --checkpoint-bytes; previous safe checkpoint retained",
            );
        }
        // Publish the meter and raw checkpoint as one cut. On a refusal
        // the preceding snapshot keeps its own immutable summary.
        let fuel = match meter
            .as_mut()
            .map(|meter| meter.snapshot(replay))
            .transpose()
        {
            Ok(value) => value,
            Err(error) => return self.failed(&mut state, attempts, error),
        };
        let maintenance = work.as_mut().map(|tracker| tracker.snapshot(replay));
        let duties = match duties::actual(replay, &report, self.inputs.crew_pay.as_ref()) {
            Ok(value) => value.map(|d| d.summary),
            Err(error) => return self.failed(&mut state, attempts, error),
        };
        let input = replay.script_digest();
        let digest = checkpoint.digest();
        let pending = report.pending;
        let output_root = report.trace;
        let capped = report.events >= self.max_events;
        state.latest = Some(Arc::new(Snapshot {
            bytes: checkpoint.bytes().to_vec(),
            digest,
            card: state.card.expect("admitted card exists"),
            input,
            fuel,
            maintenance,
            duties,
            topology: state.topology.expect("admitted topology exists"),
            report,
        }));
        if pending == 0 {
            state.replay = None;
            WorldSliceOutcome::Finished {
                events: attempts,
                output_root,
            }
        } else if stopped || stop() {
            state.replay = None;
            WorldSliceOutcome::Stopped {
                events: attempts,
                resume: SnapshotRef::from_digest(digest),
            }
        } else {
            if capped {
                state.replay = None;
            }
            WorldSliceOutcome::Yielded {
                events: attempts,
                resume: SnapshotRef::from_digest(digest),
            }
        }
    }
}
