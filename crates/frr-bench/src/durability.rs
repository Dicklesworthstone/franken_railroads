//! BD-0046.1. Native publication cost is measured separately from event
//! execution. Each size gets a fresh compartment. The timed path starts
//! with prepared input bytes and ends only after the durable commit returns.
//! For external objects this includes reservation, installation and sync.
//! The finite sample percentiles are descriptive, not population guarantees.
use crate::{
    host::{self, Pinning},
    receipt::WorkloadRef,
};
use frr_core::{
    Digest,
    ids::{AnchorRef, CellCommitRef, CellId, IdemKey},
};
use frr_harness::exit::HostAllocation;
use frr_store::{BlobRef, CellCommit, GENESIS_COMMIT_REF};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SCHEMA: &str = "frr.bench.durability/1";
pub const NAME: &str = "native-durability";
const TRIALS: usize = 100;
const SIZES: [(usize, &str); 3] = [(128, "inline"), (4096, "external"), (65536, "external")];

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Rates {
    p50_ns: u64,
    p99_ns: u64,
    /// Commits per second multiplied by 1000, rounded down.
    commits_per_second_milli: u64,
}

fn rates(samples: &[u64], wall_ns: u64) -> Result<Rates, String> {
    if samples.len() != TRIALS
        || samples.contains(&0)
        || samples.iter().map(|&n| u128::from(n)).sum::<u128>() > u128::from(wall_ns)
    {
        return Err("missing commits, zero latency or samples exceed wall time".into());
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let rank = |pct: usize| sorted[(pct * TRIALS).div_ceil(100) - 1];
    Ok(Rates {
        p50_ns: rank(50),
        p99_ns: rank(99),
        commits_per_second_milli: (TRIALS as u64 * 1_000_000_000_000) / wall_ns,
    })
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Class {
    object_bytes: usize,
    storage: String,
    commits: usize,
    wall_ns: u64,
    latencies_ns: Vec<u64>,
    rates: Rates,
    head: CellCommitRef,
    reopened: CellCommitRef,
    native: Value,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    schema: String,
    workload: WorkloadRef,
    host: HostAllocation,
    declared_allocation: String,
    applied_affinity: Option<String>,
    pinning: Pinning,
    load_samples_milli: Vec<u32>,
    host_contended: bool,
    classes: Vec<Class>,
}

fn cell(size: usize) -> CellId {
    CellId::from_digest(Digest::hash(
        format!("native-durability/v1/{size}").as_bytes(),
    ))
}

fn inputs(size: usize) -> Vec<(IdemKey, Vec<u8>)> {
    (0..TRIALS)
        .map(|i| {
            let key = Digest::hash(format!("native-durability/v1/{size}/{i}").as_bytes());
            let mut bytes = vec![0; size];
            blake3::Hasher::new()
                .update(key.as_bytes())
                .finalize_xof()
                .fill(&mut bytes);
            (IdemKey::from_digest(key), bytes)
        })
        .collect()
}

fn workload() -> WorkloadRef {
    let mut refs = Vec::new();
    for (size, storage) in SIZES {
        refs.extend_from_slice(storage.as_bytes());
        for (key, data) in inputs(size) {
            refs.extend_from_slice(&key.to_bytes());
            refs.extend_from_slice(BlobRef::for_bytes(&data).as_bytes());
        }
    }
    WorkloadRef {
        name: NAME.into(),
        version: 1,
        input_digest: Digest::hash(&refs).to_string(),
    }
}

// Rebuild the content addresses from the declared workload, independently
// of the driver's in-memory view and the durable reopen.
fn expected_head(size: usize) -> CellCommitRef {
    let mut previous = GENESIS_COMMIT_REF;
    for (i, (_, data)) in inputs(size).into_iter().enumerate() {
        previous = CellCommit {
            cell: cell(size),
            writer_epoch: 1,
            seq: (i + 1) as u64,
            previous: previous.digest(),
            read_anchor: AnchorRef::from_digest(previous.digest()),
            object_roots: vec![BlobRef::for_bytes(&data).digest()],
        }
        .commit_ref();
    }
    previous
}

// Receipts contain canonical ranges from host::format_cpu_list. Check their
// cardinality without expanding ranges or reading this validator's affinity.
fn core_count(list: &str) -> Result<u32, String> {
    let bad = || format!("invalid recorded CPU list {list:?}");
    let index = |s: &str| {
        s.parse::<u32>()
            .ok()
            .filter(|n| n.to_string() == s)
            .ok_or_else(bad)
    };
    let mut last: Option<u32> = None;
    let mut count = 0u32;
    for range in list.split(',') {
        let (start, end) = match range.split_once('-') {
            Some((a, b)) => {
                let (a, b) = (index(a)?, index(b)?);
                if a >= b {
                    return Err(bad());
                }
                (a, b)
            }
            None => {
                let n = index(range)?;
                (n, n)
            }
        };
        if last.is_some_and(|n| start <= n.saturating_add(1)) {
            return Err(bad());
        }
        count = count
            .checked_add(end - start)
            .and_then(|n| n.checked_add(1))
            .ok_or_else(bad)?;
        last = Some(end);
    }
    Ok(count)
}

pub(crate) fn consistent_allocation(
    declared: &str,
    applied: Option<&str>,
    pinning: Pinning,
    scheduled: u32,
) -> Result<bool, String> {
    let observed = applied.map(core_count).transpose()?;
    if declared == "unpinned" {
        return Ok(pinning == Pinning::None && observed.is_none_or(|n| n == scheduled));
    }
    let list = declared
        .strip_prefix("cores=")
        .ok_or("invalid allocation")?;
    Ok(core_count(list)? == scheduled
        && match pinning {
            Pinning::Enforced => applied == Some(list),
            Pinning::Advisory => applied.is_none(),
            Pinning::None => applied != Some(list),
        })
}

pub(crate) fn valid_native(n: &Value, commits: usize) -> bool {
    let profile = &n["profile"];
    profile["schema"] == "frr.native.durability/1"
        && profile["journal"] == "wal"
        && profile["synchronous"] == "full"
        && profile["scope"] == "process reopen only"
        && profile["power_loss_qualified"] == false
        && n["profile_digest"] == Digest::hash(profile.to_string().as_bytes()).to_string()
        && n["image_digest"]
            .as_str()
            .is_some_and(|s| s.parse::<Digest>().is_ok())
        && n["generation"].as_u64().is_some_and(|v| v > commits as u64)
}

pub(crate) fn verify(value: &Value) -> Result<(), String> {
    let r: Receipt = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    if r.schema != SCHEMA || r.workload != workload() || r.classes.len() != SIZES.len() {
        return Err("wrong durability workload, version, input or size classes".into());
    }
    let samples: Vec<_> = r.load_samples_milli.iter().copied().map(Some).collect();
    if samples.len() != SIZES.len() + 1
        || r.host.load_milli != r.load_samples_milli.iter().max().copied()
        || r.host_contended != host::host_contended(r.pinning, r.host.scheduled_cores, &samples)
        || !consistent_allocation(
            &r.declared_allocation,
            r.applied_affinity.as_deref(),
            r.pinning,
            r.host.scheduled_cores,
        )?
    {
        return Err("allocation, host contention or load samples disagree".into());
    }
    for (c, (size, storage)) in r.classes.iter().zip(SIZES) {
        if c.object_bytes != size
            || c.storage != storage
            || c.commits != TRIALS
            || c.rates != rates(&c.latencies_ns, c.wall_ns)?
            || c.head != c.reopened
            || c.head != expected_head(size)
        {
            return Err(format!(
                "invalid {size} byte samples, counters or recovered head"
            ));
        }
        if !valid_native(&c.native, TRIALS) {
            return Err(format!(
                "invalid native publication profile for {size} bytes"
            ));
        }
    }
    Ok(())
}

#[cfg(feature = "native-store")]
pub fn measure(allocation: &host::Allocation, out: &std::path::Path) -> Result<Value, String> {
    use asupersync::{Budget, runtime::RuntimeBuilder};
    use frr_runtime::{
        clock::MonotonicDeadlineClock, native_store::NativeCompartment, region::DaemonRegion,
    };
    use frr_store::{
        BlobStore, CanonicalBatch, CellFault, CellRead, CellWrite, IdemRowStore, InlineObject,
        Lease, ObjectStaging,
    };
    use std::fs;

    let hc = host::capture(allocation);
    let rt = RuntimeBuilder::current_thread()
        .blocking_threads(1, 1)
        .build()
        .map_err(|e| format!("runtime: {e:?}"))?;
    let daemon = DaemonRegion::new(&rt.handle().request_cx_with_budget(Budget::INFINITE))
        .map_err(|e| format!("daemon: {e:?}"))?;
    if out
        .join("receipt.json")
        .try_exists()
        .map_err(|e| e.to_string())?
    {
        return Err("choose a fresh durability output directory".into());
    }
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let mut classes = Vec::new();
    let sample =
        || host::sample_load_milli().ok_or_else(|| "no load sample for native store".to_string());
    let mut loads = vec![sample()?];
    for (size, storage) in SIZES {
        let path = out.join(format!("native-{size}"));
        fs::create_dir(&path).map_err(|e| format!("fresh compartment {}: {e}", path.display()))?;
        let id = cell(size);
        let inputs = inputs(size);
        let expected: Vec<_> = inputs
            .iter()
            .map(|(key, bytes)| (*key, BlobRef::for_bytes(bytes)))
            .collect();
        let owner = rt
            .block_on(NativeCompartment::open(&daemon, path.clone()))
            .map_err(|e| e.to_string())?;
        let ((head, wall_ns, latencies_ns), native) = rt
            .block_on(owner.run(&daemon, move |store| {
                let (mut writer, _) = store.acquire(id)?;
                let mut previous = GENESIS_COMMIT_REF;
                let clock = MonotonicDeadlineClock::system();
                let mut times = Vec::with_capacity(TRIALS);
                let start = clock.mark();
                for (key, bytes) in inputs {
                    let begin = clock.mark();
                    let blob = BlobRef::for_bytes(&bytes);
                    let batch = CanonicalBatch::new(vec![blob.digest()]);
                    let proposal = if storage == "inline" {
                        batch.with_inline(InlineObject::new(bytes))
                    } else {
                        let reservation = store
                            .reserve(id, vec![blob])
                            .map_err(|_| CellFault::Durability)?;
                        let staged = store
                            .install(&reservation, &bytes)
                            .map_err(|_| CellFault::Durability)?;
                        store.persist(&staged).map_err(|_| CellFault::Durability)?;
                        batch.with_staged(staged)
                    };
                    previous = writer.commit(CellWrite {
                        expected: previous,
                        proposal,
                        key,
                    })?;
                    times.push(
                        u64::try_from(clock.elapsed_since(begin).as_std().as_nanos())
                            .map_err(|_| CellFault::RegionLimit)?,
                    );
                }
                let wall = u64::try_from(clock.elapsed_since(start).as_std().as_nanos())
                    .map_err(|_| CellFault::RegionLimit)?;
                Ok((previous, wall, times))
            }))
            .map_err(|e| format!("{storage} {size} B publication: {e}"))?;
        loads.push(sample()?);
        if !owner.profile().verify_receipt(&native) {
            return Err("unverified native profile".into());
        }
        drop(owner);
        let fresh = rt
            .block_on(NativeCompartment::open(&daemon, path))
            .map_err(|e| e.to_string())?;
        let (reopened, stamp) = rt
            .block_on(fresh.run(&daemon, move |store| {
                for (key, blob) in expected {
                    let bytes = store.read(&blob).ok_or(CellFault::Durability)?;
                    if BlobRef::for_bytes(&bytes) != blob || store.lookup(&key).is_none() {
                        return Err(CellFault::Durability);
                    }
                }
                Ok(store.head(id))
            }))
            .map_err(|e| format!("reopen {size} B: {e}"))?;
        if !fresh.profile().verify_receipt(&stamp) || reopened != head {
            return Err(format!("durable reopen changed the {size} byte head"));
        }
        classes.push(Class {
            object_bytes: size,
            storage: storage.into(),
            commits: latencies_ns.len(),
            rates: rates(&latencies_ns, wall_ns)?,
            wall_ns,
            latencies_ns,
            head,
            reopened,
            native,
        });
    }
    let contended = host::host_contended(
        hc.pinning,
        hc.scheduled_cores,
        &loads.iter().copied().map(Some).collect::<Vec<_>>(),
    );
    let value = serde_json::to_value(Receipt {
        schema: SCHEMA.into(),
        workload: workload(),
        classes,
        host: HostAllocation {
            host: hc.host,
            scheduled_cores: hc.scheduled_cores,
            load_milli: loads.iter().copied().max(),
        },
        declared_allocation: hc.declared,
        applied_affinity: hc.applied_affinity,
        pinning: hc.pinning,
        load_samples_milli: loads,
        host_contended: contended,
    })
    .map_err(|e| e.to_string())?;
    verify(&value)?;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recorded_cpu_ranges_are_counted_once() {
        assert_eq!(core_count("0-3,6,8-11"), Ok(9));
        for list in ["", "x", "2,1", "1-1", "1,2", "0-3,3-5", "0-4294967295"] {
            assert!(core_count(list).is_err(), "{list}");
        }
        eprintln!("counted 9 scheduled cores, rejected duplicate, malformed and overflowing lists");
    }

    #[test]
    fn publication_percentiles_use_all_one_hundred_attempts() {
        let samples: Vec<_> = (1..=100).rev().collect();
        let result = rates(&samples, 2_000_000_000).unwrap();
        assert_eq!(
            (
                result.p50_ns,
                result.p99_ns,
                result.commits_per_second_milli
            ),
            (50, 99, 50_000)
        );
        assert!(rates(&samples[..99], 2_000_000_000).is_err());
        assert!(rates(&samples, 5049).is_err());
        assert!(rates(&[0; 100], 0).is_err());
        eprintln!(
            "100 ordered commits, 50/s, nearest rank 50 and 99; short and inconsistent samples rejected"
        );
    }
}
