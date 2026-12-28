//! BD-0081.1. Four append clients share one native publication root with
//! eight query clients. Each wave submits a write per cell and reads bytes
//! acknowledged by an earlier wave. A single writer lane protects the CAS
//! on the publication row. Readers take independent native snapshots.
//! Times cover dispatch through drain. No setup or final reopen is timed.
use crate::{
    durability,
    host::{self, Pinning},
    receipt::WorkloadRef,
};
use frr_core::Digest;
use frr_harness::exit::HostAllocation;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const NAME: &str = "native-backlog";
pub const SCHEMA: &str = "frr.bench.backlog/1";
const N: usize = 4;
const M: usize = 8;
const WAVES: usize = 8;
const SEED: u64 = 81_001;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Op {
    client: usize,
    lane: usize,
    version: usize,
}

fn trace(seed: u64) -> Vec<Op> {
    let mut ops = Vec::new();
    for wave in 1..=WAVES {
        for client in 0..N + M {
            let draw = Digest::hash(format!("{NAME}/{seed}/{wave}/{client}").as_bytes());
            let (lane, version) = if client < N {
                (client, wave)
            } else {
                (
                    usize::from(draw.as_bytes()[0]) % N,
                    usize::from(draw.as_bytes()[1]) % wave,
                )
            };
            ops.push(Op {
                client,
                lane,
                version,
            });
        }
    }
    ops
}

fn workload(ops: &[Op]) -> Result<WorkloadRef, String> {
    let bytes =
        serde_json::to_vec(&(NAME, 1, SEED, N, M, WAVES, ops)).map_err(|e| e.to_string())?;
    Ok(WorkloadRef {
        name: NAME.into(),
        version: 1,
        input_digest: Digest::hash(&bytes).to_string(),
    })
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Measurements {
    wall_ns: u64,
    appends_per_second_milli: u64,
    query_p50_ns: u64,
    query_p99_ns: u64,
    /// [elapsed ns, submitted but not yet acknowledged appends].
    backlog: Vec<[u64; 2]>,
}

// The dispatched operations and their recorded intervals have the same
// shape. Neither side may silently drop a partial or extra wave.
fn complete_waves<T>(items: &[T]) -> Result<&[[T; N + M]], String> {
    let (waves, remainder) = items.as_chunks::<{ N + M }>();
    if !remainder.is_empty() || waves.len() != WAVES {
        return Err("incomplete append/query waves".into());
    }
    Ok(waves)
}

fn summarize(times: &[[u64; 2]]) -> Result<Measurements, String> {
    let waves = complete_waves(times)?;
    let (mut events, mut queries) = (Vec::new(), Vec::new());
    let (mut wall_ns, mut overlap) = (0, false);
    for wave in waves {
        let mut latest = 0;
        let mut earliest = u64::MAX;
        for (client, &[start, end]) in wave.iter().enumerate() {
            if start < wall_ns || end <= start {
                return Err("invalid dispatch or drain times".into());
            }
            latest = latest.max(start);
            earliest = earliest.min(end);
            if client < N {
                events.extend([(start, true), (end, false)]);
            } else {
                queries.push(end - start);
            }
        }
        overlap |= latest < earliest;
        wall_ns = wave.iter().map(|t| t[1]).max().ok_or("empty wave")?;
    }
    if !overlap {
        return Err("no wave had all appenders and readers in flight".into());
    }
    events.sort_unstable();
    let mut pending = 0u64;
    let mut backlog = Vec::new();
    for (time, submitted) in events {
        pending = if submitted { pending + 1 } else { pending - 1 };
        backlog.push([time, pending]);
    }
    queries.sort_unstable();
    let percentile = |p: usize| queries[(p * queries.len()).div_ceil(100) - 1];
    Ok(Measurements {
        wall_ns,
        appends_per_second_milli: (N * WAVES) as u64 * 1_000_000_000_000 / wall_ns,
        query_p50_ns: percentile(50),
        query_p99_ns: percentile(99),
        backlog,
    })
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    schema: String,
    driver: String,
    arch: String,
    workload: WorkloadRef,
    seed: u64,
    appenders: usize,
    readers: usize,
    trace: Vec<Op>,
    intervals_ns: Vec<[u64; 2]>,
    measurements: Measurements,
    host: HostAllocation,
    declared_allocation: String,
    applied_affinity: Option<String>,
    pinning: Pinning,
    load_samples_milli: Vec<u32>,
    host_contended: bool,
    native: Value,
}

pub(crate) fn verify(value: &Value) -> Result<(), String> {
    let r: Receipt = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    complete_waves(&r.trace)?;
    if r.schema != SCHEMA
        || r.driver != frr_runtime::DRIVER_VERSION
        || r.arch.trim().is_empty()
        || r.seed != SEED
        || (r.appenders, r.readers) != (N, M)
        || r.trace != trace(SEED)
        || r.workload != workload(&r.trace)?
        || r.measurements != summarize(&r.intervals_ns)?
    {
        return Err("native backlog trace or measurements disagree".into());
    }
    let samples: Vec<_> = r.load_samples_milli.iter().copied().map(Some).collect();
    if r.host.host.trim().is_empty()
        || r.host.host == "unknown-host"
        || r.host.scheduled_cores == 0
        || samples.len() != WAVES + 1
        || r.host.load_milli != r.load_samples_milli.iter().max().copied()
        || r.host_contended != host::host_contended(r.pinning, r.host.scheduled_cores, &samples)
        || !durability::consistent_allocation(
            &r.declared_allocation,
            r.applied_affinity.as_deref(),
            r.pinning,
            r.host.scheduled_cores,
        )?
        || !durability::valid_native(&r.native, N * (WAVES + 1))
        || r.native["profile"]["fsqlite"] != "0.5.1"
    {
        return Err("invalid backlog allocation, load or durable reopen".into());
    }
    Ok(())
}

#[cfg(feature = "native-store")]
pub fn measure(allocation: &host::Allocation, out: &std::path::Path) -> Result<Value, String> {
    use asupersync::{Budget, runtime::RuntimeBuilder};
    use frr_core::ids::{CellId, IdemKey};
    use frr_runtime::{
        clock::MonotonicDeadlineClock,
        native_store::{NativeCompartment, NativeStore},
        region::DaemonRegion,
    };
    use frr_store::{
        BlobRef, BlobStore, CanonicalBatch, CellFault, CellRead, CellWrite, IdemRowStore,
        InlineObject, Lease,
    };
    use std::{
        fs,
        future::poll_fn,
        sync::{Arc, Mutex},
        task::Poll,
    };

    fn access(
        store: &mut NativeStore,
        lane: usize,
        version: usize,
        append: bool,
    ) -> Result<(), CellFault> {
        let cell = CellId::from_digest(Digest::hash(format!("{NAME}/{lane}").as_bytes()));
        let id = Digest::hash(format!("{NAME}/{SEED}/{lane}/{version}").as_bytes());
        let key = IdemKey::from_digest(id);
        let bytes = id.as_bytes().to_vec();
        let blob = BlobRef::for_bytes(&bytes);
        if append {
            let (mut writer, _) = store.acquire(cell)?;
            let expected = store.head(cell);
            let proposal =
                CanonicalBatch::new(vec![blob.digest()]).with_inline(InlineObject::new(bytes));
            writer.commit(CellWrite {
                expected,
                proposal,
                key,
            })?;
        } else if store.read(&blob).as_ref() != Some(&bytes) || store.lookup(&key).is_none() {
            return Err(CellFault::Durability);
        }
        Ok(())
    }

    let ops = trace(SEED);
    let waves = complete_waves(&ops)?;
    let hc = host::capture(allocation);
    let rt = RuntimeBuilder::current_thread()
        .blocking_threads(N + M, N + M)
        .build()
        .map_err(|e| format!("runtime: {e:?}"))?;
    let daemon = DaemonRegion::new(&rt.handle().request_cx_with_budget(Budget::INFINITE))
        .map_err(|e| format!("daemon: {e:?}"))?;
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::create_dir(out).map_err(|e| format!("new backlog directory: {e}"))?;
    let path = out.join("native");
    fs::create_dir(&path).map_err(|e| e.to_string())?;
    let store = rt
        .block_on(NativeCompartment::open(&daemon, path.clone()))
        .map_err(|e| e.to_string())?;
    rt.block_on(store.run(&daemon, |s| {
        (0..N).try_for_each(|lane| access(s, lane, 0, true))
    }))
    .map_err(|e| e.to_string())?;
    let publication = Arc::new(Mutex::new(()));
    let sample = || host::sample_load_milli().ok_or("missing backlog load");
    let mut loads = vec![sample()?];
    let mut times = Vec::new();
    let clock = MonotonicDeadlineClock::system();
    let now = || clock.uptime().as_std().as_nanos() as u64;
    for wave in waves {
        let mut tasks = Vec::new();
        for &op in wave {
            let lock = publication.clone();
            let job = store.run(&daemon, move |s| {
                let append = op.client < N;
                let _permit = append
                    .then(|| lock.lock())
                    .transpose()
                    .map_err(|_| CellFault::Durability)?;
                access(s, op.lane, op.version, append)
            });
            tasks.push((times.len(), Box::pin(job)));
            times.push([u64::MAX, 0]);
        }
        // A failed operation cannot cancel or detach its peers.
        let mut errors = Vec::new();
        rt.block_on(poll_fn(|cx| {
            tasks.retain_mut(|(i, f)| {
                if times[*i][0] == u64::MAX {
                    times[*i][0] = now();
                }
                let Poll::Ready(result) = f.as_mut().poll(cx) else {
                    return true;
                };
                times[*i][1] = now();
                match result {
                    Ok(((), stamp)) if store.profile().verify_receipt(&stamp) => {}
                    other => errors.push(format!("operation {i}: {other:?}")),
                }
                false
            });
            if tasks.is_empty() {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        }));
        if !errors.is_empty() {
            return Err(errors.join(", "));
        }
        loads.push(sample()?);
    }
    drop(store);
    let reopen = rt
        .block_on(NativeCompartment::open(&daemon, path))
        .map_err(|e| e.to_string())?;
    let ((), native) = rt
        .block_on(reopen.run(&daemon, |s| {
            for lane in 0..N {
                for version in 0..=WAVES {
                    access(s, lane, version, false)?;
                }
            }
            Ok(())
        }))
        .map_err(|e| e.to_string())?;
    if !reopen.profile().verify_receipt(&native) {
        return Err("backlog reopen profile changed".into());
    }
    let receipt = serde_json::to_value(Receipt {
        schema: SCHEMA.into(),
        driver: frr_runtime::DRIVER_VERSION.into(),
        arch: std::env::consts::ARCH.into(),
        workload: workload(&ops)?,
        seed: SEED,
        appenders: N,
        readers: M,
        trace: ops,
        measurements: summarize(&times)?,
        intervals_ns: times,
        host: HostAllocation {
            host: hc.host,
            scheduled_cores: hc.scheduled_cores,
            load_milli: loads.iter().copied().max(),
        },
        declared_allocation: hc.declared,
        applied_affinity: hc.applied_affinity,
        pinning: hc.pinning,
        host_contended: host::host_contended(
            hc.pinning,
            hc.scheduled_cores,
            &loads.iter().copied().map(Some).collect::<Vec<_>>(),
        ),
        load_samples_milli: loads,
        native,
    })
    .map_err(|e| e.to_string())?;
    verify(&receipt)?;
    Ok(receipt)
}
