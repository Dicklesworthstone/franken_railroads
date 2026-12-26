#![cfg(test)]
//! BD-0046.2. Fresh owner, process, database and request per seed.
//! The parent has never held either the ticket or a reply cache.
use super::{
    NativeCompartment, NativeStore,
    process::{barrier, child_context, kill_writer},
    tests::{directory, exercise, session},
};
use crate::lab::rt3::{Actor, Fault, Request};
use frr_core::Digest;
use frr_store::memory::CrashPlan;
use std::path::PathBuf;

fn fresh(root: PathBuf, seed: u64) -> Actor<NativeStore> {
    let owner = NativeCompartment::recover(root).unwrap();
    Actor::new(session(&owner, CrashPlan::none(seed)))
}

fn writer(root: PathBuf, label: &'static str, fault: Fault, seed: u64) {
    exercise(move || {
        let mut actor = fresh(root.clone(), seed);
        let request = Request::new(seed);
        actor.admit(&request);
        let first = seed % 2 == 1;
        if first {
            actor.interrupt(&request, fault);
            if fault == Fault::SupervisorRestart {
                // No opportunity to settle or release the live ticket.
                barrier(&root, label, seed);
            }
        }
        actor.publish_at(&request, fault == Fault::ReplyLoss, || {
            if fault == Fault::SupervisorRestart {
                // Commit returned, no finalizer or delivery has run.
                barrier(&root, label, seed);
            }
        });
        if !first {
            actor.interrupt(&request, fault);
        }
        actor.verify(&request, fault, first).unwrap();
        barrier(&root, label, seed);
    });
}

fn restart(label: &'static str, fault: Fault) {
    if let Some((root, seed)) = child_context() {
        return writer(root, label, fault, seed);
    }
    let name = format!("native_store::restart::native_restart_{label}");
    for seed in 1..=20 {
        let first = seed % 2 == 1;
        let root = directory();
        eprintln!("native restart {label} seed={seed} fault_first={first}");
        let (pid, signal) = kill_writer(&root, label, seed, &name);
        exercise(move || {
            let request = Request::new(seed);
            let mut actor = fresh(root.clone(), seed);
            let aborted = actor.recover();
            assert_eq!(
                aborted,
                usize::from(first && fault == Fault::SupervisorRestart)
            );
            let head = actor.verify(&request, fault, first).unwrap();
            drop(actor);
            let mut second = fresh(root, seed);
            assert_eq!(second.recover(), 0, "second restart resettled a request");
            assert_eq!(second.verify(&request, fault, first), Ok(head));
            let trace =
                Digest::hash(format!("{label}/{seed}/{first}/{aborted}/{head:?}").as_bytes());
            eprintln!(
                "verified restart {label} seed={seed} pid={pid} signal={signal} aborted={aborted} head={head:?} trace={trace}"
            );
        });
    }
}

#[test]
fn native_restart_duplicate() {
    restart("duplicate", Fault::Duplicate);
}
#[test]
fn native_restart_disconnect() {
    restart("disconnect", Fault::Disconnect);
}
#[test]
fn native_restart_cancel() {
    restart("cancel", Fault::Cancel);
}
#[test]
fn native_restart_reply_loss() {
    restart("reply_loss", Fault::ReplyLoss);
}
#[test]
fn native_restart_supervisor_restart() {
    restart("supervisor_restart", Fault::SupervisorRestart);
}
