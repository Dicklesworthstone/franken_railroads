#![cfg(test)]
//! Kill only the child launched in this trial, with its native session,
//! transaction and worker still live. No simulated CrashPlan is armed.
use super::*;
use frr_store::CellCommit;
use std::{
    env,
    fs::File,
    io::Write,
    os::unix::process::ExitStatusExt,
    path::Path,
    process::{self, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

fn site(cut: CrashPoint) -> Event {
    match cut {
        CrashPoint::ObjectStaging => Event::ObjectStaging,
        CrashPoint::Persistence => Event::Persistence,
        CrashPoint::FenceCheck => Event::FenceCheck,
        CrashPoint::MetadataCommit => Event::MetadataCommit,
        CrashPoint::Acknowledgement => Event::Acknowledgement,
    }
}

fn ready(root: &Path, cut: CrashPoint, seed: u64, pid: u32) -> PathBuf {
    root.join(format!("barrier-{}-{seed}-{pid}", cut.as_str()))
}

// An empty barrier is atomic. It is unique to this child and created only
// after reaching the target operation. EOF bounds the wait if the parent dies.
fn barrier(root: &Path, cut: CrashPoint, seed: u64) -> ! {
    File::create_new(ready(root, cut, seed, process::id())).unwrap();
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    panic!("parent disappeared before SIGKILL at {cut:?}");
}

fn writer(root: PathBuf, cut: CrashPoint, seed: u64) {
    exercise(move || {
        let mut store = open(root.clone());
        let prior = store.head(cell());
        assert_ne!(prior, GENESIS_COMMIT_REF);
        let mut lease = store.acquire(cell()).unwrap().0;
        let staged = stage(&mut store, &payload(seed));
        if cut == CrashPoint::ObjectStaging {
            barrier(&root, cut, seed);
        }
        let stop = move |e| {
            if e == site(cut) {
                barrier(&root, cut, seed);
            }
        };
        // Only arm a persistence probe during install. The following
        // transaction checks this writer's fence over the latest generation,
        // prepares the SQL update and commits it before returning the ACK.
        if cut == CrashPoint::Persistence {
            instrument(stop, || store.persist(&staged).unwrap());
        } else {
            store.persist(&staged).unwrap();
            let write = request(seed, prior, staged);
            instrument(stop, || lease.commit(write).unwrap());
        }
        panic!("writer passed {cut:?} without stopping");
    });
}

fn interrupt(root: &Path, cut: CrashPoint, seed: u64) -> u32 {
    let name = format!(
        "native_store::rt2::process::native_process_kill_{}",
        cut.as_str()
    );
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["--exact", &name, "--nocapture", "--test-threads=1"])
        .env("FRR_RT2_WRITER_DIR", root)
        .env("FRR_RT2_WRITER_SEED", seed.to_string())
        .env_remove("FRR_RT2_OUTPUT")
        .stdin(Stdio::piped())
        .spawn()
        .expect("launch writer child");
    let pid = child.id();
    let marker = ready(root, cut, seed, pid);
    let started = Instant::now();
    let reached = loop {
        if let Some(status) = child.try_wait().unwrap() {
            panic!("writer pid={pid} exited {status} before cut {cut:?}, seed={seed}");
        }
        if marker.is_file() {
            break true;
        }
        if started.elapsed() > Duration::from_secs(30) {
            break false;
        }
        thread::sleep(Duration::from_millis(2));
    };
    child.kill().expect("kill owned writer");
    let status = child.wait().expect("reap owned writer");
    assert!(reached, "writer pid={pid} timed out before {cut:?}");
    assert_eq!(status.signal(), Some(9), "expected SIGKILL of pid={pid}");
    pid
}

pub(super) fn trial(cut: CrashPoint, seed: u64, missing: bool) -> Value {
    let root = directory();
    let setup = root.clone();
    let before = exercise(move || {
        let mut store = open(setup);
        let head = store.acquire(cell()).unwrap().0.commit(write()).unwrap();
        assert_eq!(store.head(cell()), head);
        head
    });
    let pid = interrupt(&root, cut, seed);
    let bytes = payload(seed);
    let blob = BlobRef::for_bytes(&bytes);
    let published = cut == CrashPoint::Acknowledgement;
    if missing {
        assert!(published);
        // Negative control on this trial's own scratch store, retaining
        // the exact displaced bytes as evidence.
        let displaced = root.join("missing-control");
        assert!(!displaced.exists());
        fs::rename(root.join(blob.to_string()), displaced).unwrap();
    }
    exercise(move || {
        let store = open(root);
        let after = store.head(cell());
        let expected = if published {
            CellCommit {
                cell: cell(),
                writer_epoch: store.current_epoch(cell()),
                seq: 2,
                previous: before.digest(),
                read_anchor: AnchorRef::from_digest(before.digest()),
                object_roots: vec![blob.digest()],
            }
            .commit_ref()
        } else {
            before
        };
        let pin = store.pin(cell(), AnchorRef::from_digest(after.digest()));
        let intact = pin.is_some_and(|pin| {
            let prefix = pin.prefix();
            prefix.commits.len() == if published { 2 } else { 1 }
                && prefix.commits[0].commit_ref() == before
                && prefix
                    .commits
                    .last()
                    .is_some_and(|last| last.commit_ref() == after)
                && prefix.reachable_blobs().into_iter().all(|b| {
                    pin.read_blob(&b)
                        .is_some_and(|v| BlobRef::for_bytes(&v) == b)
                })
        });
        let row = store.lookup(&key(seed));
        let disposition = if published {
            row.is_some_and(|row| {
                row.state == IdemState::Committed
                    && row.disposition == b"committed"
                    && row.receipt == seed.to_be_bytes()
            }) && store.read(&blob).as_deref() == Some(bytes.as_slice())
        } else {
            row.is_none() && store.read(&blob).is_none()
        };
        let verified = after == expected
            && intact
            && disposition
            && store.active_reservations(cell()).is_empty()
            && store.lookup(&write().key).is_some()
            && store.read(&BlobRef::for_bytes(b"record")).as_deref() == Some(b"record");
        eprintln!(
            "native SIGKILL at {cut:?}, pid={pid}, seed={seed}, {before:?} -> {after:?}, verified={verified}"
        );
        json!({
            "cut":cut.as_str(), "seed":seed, "pid":pid, "signal":9,
            "anchor_before":before.digest().to_string(), "anchor_after":after.digest().to_string(),
            "expected":expected.digest().to_string(), "head":after,
            "prefix_verified":intact, "disposition_verified":disposition,
            "profile_digest":store.backend().owner.profile().digest(), "verified":verified
        })
    })
}

fn scenario(cut: CrashPoint) {
    if let Some(root) = env::var_os("FRR_RT2_WRITER_DIR") {
        let seed = env::var("FRR_RT2_WRITER_SEED").unwrap().parse().unwrap();
        return writer(PathBuf::from(root), cut, seed);
    }
    if let Some(output) = env::var_os("FRR_RT2_OUTPUT") {
        // This is the artifact_step producer. Each log record names one
        // actual before/after pair. The independent unit run covers 20 seeds.
        let missing = env::var("FRR_RT2_PLANT").as_deref() == Ok("missing");
        let report = trial(cut, 44, missing);
        let mut file = File::create_new(output).unwrap();
        writeln!(file, "{report}").unwrap();
        assert_eq!(report["verified"], true, "{report}");
        return;
    }
    for seed in 1..=20 {
        let report = trial(cut, seed, false);
        assert_eq!(report["verified"], true, "{report}");
    }
}

#[test]
fn native_process_kill_object_staging() {
    scenario(CrashPoint::ObjectStaging);
}
#[test]
fn native_process_kill_persistence() {
    scenario(CrashPoint::Persistence);
}
#[test]
fn native_process_kill_fence_check() {
    scenario(CrashPoint::FenceCheck);
}
#[test]
fn native_process_kill_metadata_commit() {
    scenario(CrashPoint::MetadataCommit);
}
#[test]
fn native_process_kill_acknowledgement() {
    scenario(CrashPoint::Acknowledgement);
}
#[test]
fn displaced_published_blob_fails_process_invariants() {
    let report = trial(CrashPoint::Acknowledgement, 17, true);
    assert_eq!(report["anchor_after"], report["expected"]);
    assert_eq!(report["verified"], false, "{report}");
    assert_eq!(report["prefix_verified"], false, "{report}");
}
