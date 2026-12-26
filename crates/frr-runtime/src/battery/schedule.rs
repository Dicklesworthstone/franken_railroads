#![cfg(test)]
//! DPOR controls real actor operations. For native sweeps it controls
//! observer and query order while grant two is held at a poll boundary.
//! It does not control the OS scheduler or enumerate worker instructions.
use super::*;
use crate::{
    job::{JobReceipt, SliceRunStatus},
    lab::rt3::schedules,
    native_store::{NativeCompartment, tests::directory},
    sweep::{
        SLICE_CASES, SweepPool,
        fixtures::{ReleaseGate, cells, config, daemon, runtime},
    },
};
use asupersync::{
    lab::{
        LabRuntime,
        explorer::{DporExplorer, ExplorerConfig},
    },
    runtime::yield_now,
    types::Budget,
};
use frr_core::ids::IdemKey;
use std::{
    cell::RefCell,
    process::Command,
    sync::{Arc, Mutex},
};

fn protocols(report: &mut Report, row: &Value) {
    let (_, fault) = manifest::PROTOCOL
        .into_iter()
        .find(|(p, _)| row["id"] == *p)
        .unwrap();
    schedules::explore(fault, |root, obs, steps, clean| {
        let mut item = obs.evidence.clone();
        let failure = obs
            .verdict
            .err()
            .or((!clean).then_some("scheduler_violation"));
        let before = &obs.evidence["store"]["before"];
        item.as_object_mut().unwrap().extend(
            json!({
                "seed":obs.seed,"root_seed":root,"steps":steps,"schedule":obs.schedule,
                "schedule_trace_digest":obs.trace.to_string(),"checkpoint":before["heads"][0],
                "key":before["request_key"],"failure":failure,
                "publication_verified":obs.verdict.is_ok(),"fence_verified":obs.verdict.is_ok()
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        report.add(row, item);
    });
}

fn slice(lab: &mut LabRuntime, id: &str) -> Value {
    let seed = lab.config().seed;
    let rt = runtime();
    let d = daemon(&rt);
    let owner = rt
        .block_on(NativeCompartment::open(&d, directory()))
        .unwrap();
    let (store, mut dispatch) = rt.block_on(owner.sweep_store(&d, cells())).unwrap();
    let pool = SweepPool::new(store, config(1), cells(), 1024 * 1024).unwrap();
    let p = restart::scenario(seed);
    let crash = id == "crash_after_second_grant";
    let reconnect = id == "reconnect";
    let paused = restart::Paused::new(&p, crash);
    let handle = pool.start(&d, p.clone(), paused.clone()).unwrap();
    let _release = ReleaseGate(paused.gate.clone());
    rt.block_on(paused.gate.entered(&handle));
    let checkpoint = restart::second(&pool.inspect(restart::record));
    let before = pool.inspect(restart::snapshot);
    let held = pool.admission_metrics().occupancy.sweep_workers;
    let job = handle.id();
    let client = Arc::new(Mutex::new(Some(handle)));
    let order = Arc::new(Mutex::new(Vec::new()));
    let root = lab.state.create_root_region(Budget::INFINITE);
    let mut tasks = Vec::new();
    for observer in [seed % 2 == 1, seed % 2 == 0] {
        let client = client.clone();
        let service = pool.clone();
        let principal = p.request.principal;
        let compartment = p.compartment;
        let order = order.clone();
        let (task, join) = lab
            .state
            .create_task(root, Budget::INFINITE, async move {
                yield_now().await;
                order.lock().unwrap().push(observer);
                let mut slot = client.lock().unwrap();
                if observer {
                    if reconnect {
                        drop(slot.take().unwrap());
                        *slot = Some(service.connect(job, principal, compartment).unwrap());
                    }
                    assert_eq!(slot.as_ref().unwrap().progress().active, 1);
                } else {
                    let key = IdemKey::from_digest(Digest::hash(&seed.to_be_bytes()));
                    assert_eq!(slot.as_ref().unwrap().query_active(key).unwrap(), 1);
                }
            })
            .unwrap();
        lab.scheduler
            .lock()
            .schedule(task, Budget::INFINITE.priority);
        tasks.push(join);
    }
    let lab_run = lab.run_until_quiescent_with_report();
    let joined = tasks
        .iter_mut()
        .all(|j| matches!(j.try_join(), Ok(Some(()))));
    let order = order.lock().unwrap().clone();
    let class = match order.as_slice() {
        [true, false] => "observer_first",
        [false, true] => "query_first",
        _ => "missing",
    };
    paused.gate.release();
    let handle = client.lock().unwrap().take().unwrap();
    let report = rt.block_on(handle.wait()).unwrap();
    let record = pool.inspect(restart::record);
    let after = pool.inspect(restart::snapshot);
    let metrics = pool.admission_metrics();
    let verified = if crash {
        matches!(report.receipt, JobReceipt::Failed { .. })
            && matches!(record.status, SliceRunStatus::Failed{indeterminate:true,retained_checkpoint:Some(c),..} if c==checkpoint)
            && (
                record.generation,
                record.consumed_total,
                record.remaining_events,
            ) == (2, 4, 1)
    } else {
        matches!(report.receipt, JobReceipt::Cancelled { .. })
            && matches!(
                record.status,
                SliceRunStatus::Checkpointed {
                    last_consumed: 1,
                    ..
                }
            )
            && (
                record.generation,
                record.consumed_total,
                record.remaining_events,
            ) == (3, 5, 0)
    };
    let schedule = lab_run.trace_certificate.schedule_hash;
    let trace = Digest::hash(
        format!(
            "{seed}/{id}/{schedule}/{}/{order:?}",
            lab_run.trace_fingerprint
        )
        .as_bytes(),
    );
    let settled = after["reservations"] == 0
        && before["reservations"] == 3
        && after["idempotency_rows"] == 3
        && after["request_count"] == 3;
    let item = json!({"seed":seed,"steps":lab_run.steps_delta,"schedule":schedule,
        "schedule_trace_digest":trace.to_string(),"trace_class":class,"checkpoint":checkpoint.digest().to_string(),
        "key":record.run.to_string(),"worker":worker(held,metrics.occupancy.sweep_workers),
        "queue":queue(&metrics,report.progress.admitted),
        "store":{"before":before,"after":after},
        "restart":{"cut":crash.then_some("second_grant"),"reopen":"same_process","obligations_resolved":settled},
        "publication_verified":report.worlds().is_empty() && after["result_absent"]==true,
        "fence_verified":verified && metrics.occupancy.finalizer==0,
        "failure":(!(joined && lab_run.lab_test_passed() && lab_run.trace_len>0)).then_some("scheduler_violation")
    });
    drop((report, handle, pool));
    let ((), receipt) = rt.block_on(dispatch.join()).unwrap().unwrap();
    assert!(owner.profile().verify_receipt(&receipt));
    item
}

fn slices(report: &mut Report, row: &Value) {
    for root in manifest::seeds(row) {
        let mut dpor = DporExplorer::new_with_task_causality(
            ExplorerConfig::new(root, schedules::PER_ROOT).max_steps(schedules::MAX_STEPS),
        );
        let items = RefCell::new(Vec::new());
        let result = dpor.explore(|lab| {
            items
                .borrow_mut()
                .push(slice(lab, row["id"].as_str().unwrap()))
        });
        let items = items.into_inner();
        assert_eq!(items.len(), result.total_runs);
        assert_eq!(items[0]["seed"], root);
        for (mut item, witness) in items.into_iter().zip(&result.runs) {
            assert_eq!(item["seed"], witness.seed);
            item["root_seed"] = json!(root);
            if !witness.violations.is_empty() {
                item["failure"] = json!("scheduler_violation");
            }
            report.add(row, item);
        }
        assert!(!result.has_violations(), "{:?}", result.violation_seeds());
    }
}

fn rerun_cases() -> Vec<Value> {
    SLICE_CASES.iter().map(|case|{
        let name=format!("sweep::tests::{case}");
        let out=Command::new(env::current_exe().unwrap()).args(["--exact",&name,"--test-threads=1"])
            .output().unwrap();
        let stdout=String::from_utf8(out.stdout).unwrap();
        let stderr=String::from_utf8_lossy(&out.stderr);
        eprintln!("{stdout}{stderr}");
        assert!(out.status.success() && stdout.contains(&format!("test {name} ... ok")) &&
            stdout.contains("test result: ok. 1 passed; 0 failed"),"{name} missing or failed");
        json!({"case":case,"test":name,"exit":out.status.code(),"transcript_blake3":Digest::hash(stdout.as_bytes()).to_string()})
    }).collect()
}

pub(super) fn run(dir: &Path) -> Value {
    let mut report = Report::new(dir, false);
    for row in report.manifest["scenarios"].clone().as_array().unwrap() {
        if manifest::SLICES.contains(&row["id"].as_str().unwrap()) {
            slices(&mut report, row);
        } else {
            protocols(&mut report, row);
        }
    }
    report.finish(json!({"slice_cases":rerun_cases(),
        "scope":"DPOR over actor operations and native sweep observers, not OS schedules"}))
}
