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
        SLICE_CASES, SweepError, SweepPool,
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
use frr_core::ids::{IdemKey, PrincipalId};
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

fn slice(lab: &mut LabRuntime, id: &str, dir: &Path, reconnect_as: Option<u32>) -> Value {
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
    // Vary submission order. Only the observed trace determines the class.
    let submit_observer_first = !seed.is_multiple_of(2);
    for observer in [submit_observer_first, !submit_observer_first] {
        let client = client.clone();
        let service = pool.clone();
        let owner = p.request.principal;
        let compartment = p.compartment;
        let order = order.clone();
        let (task, join) = lab
            .state
            .create_task(root, Budget::INFINITE, async move {
                yield_now().await;
                order.lock().unwrap().push(observer);
                if !observer {
                    // The protected query is a separate request by the job
                    // owner. A denied reconnect must neither lend this task
                    // the observer's identity nor suppress its admission.
                    let query = service.connect(job, owner, compartment)?;
                    let key = IdemKey::from_digest(Digest::hash(&seed.to_be_bytes()));
                    return query.query_active(key).map(|active| active == 1);
                }
                let mut slot = client.lock().unwrap();
                if reconnect {
                    let principal = reconnect_as.map_or(owner, PrincipalId::new);
                    drop(slot.take());
                    *slot = Some(service.connect(job, principal, compartment)?);
                }
                Ok(slot
                    .as_ref()
                    .is_some_and(|handle| handle.progress().active == 1))
            })
            .unwrap();
        lab.scheduler
            .lock()
            .schedule(task, Budget::INFINITE.priority);
        tasks.push((observer, join));
    }
    let lab_run = lab.run_until_quiescent_with_report();
    // Even a failed observer has a sibling whose result must be consumed.
    let mut observer_verified = false;
    let mut query_verified = false;
    let mut scope_denied = false;
    for (observer, mut task) in tasks {
        let result = task.try_join();
        if observer {
            observer_verified = matches!(result, Ok(Some(Ok(true))));
            scope_denied = matches!(result, Ok(Some(Err(SweepError::WrongScope))));
        } else {
            query_verified = matches!(result, Ok(Some(Ok(true))));
        }
    }
    let joined = observer_verified && query_verified;
    let order = order.lock().unwrap().clone();
    let class = match order.as_slice() {
        [true, false] => "observer_first",
        [false, true] => "query_first",
        _ => "missing",
    };
    let schedule = lab_run.trace_certificate.schedule_hash;
    let trace = Digest::hash(
        format!(
            "{seed}/{id}/{schedule}/{}/{order:?}",
            lab_run.trace_fingerprint
        )
        .as_bytes(),
    );
    let handle = client
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take();
    let failure = if handle.is_none() {
        Some("reconnect_failed")
    } else if !joined || !lab_run.lab_test_passed() || lab_run.trace_len == 0 {
        Some("scheduler_violation")
    } else {
        None
    };
    let mut item = json!({
        "scenario":id, "seed":seed, "steps":lab_run.steps_delta, "schedule":schedule,
        "schedule_trace_digest":trace.to_string(), "trace_class":class,
        "query_verified":query_verified, "reconnect_scope_denied":scope_denied,
        "checkpoint":checkpoint.digest().to_string(), "key":before["run"],
        "failure":failure, "replay":{"reconnect_as":reconnect_as}
    });
    if failure.is_some() {
        // Drain under the original owner only after saving the failed attempt.
        // A subsequent wait or cleanup error must not erase the replay.
        retain(dir, &item);
    }
    let handle = handle.unwrap_or_else(|| {
        pool.connect(job, p.request.principal, p.compartment)
            .unwrap()
    });
    paused.gate.release();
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
    let settled = after["reservations"] == 0
        && before["reservations"] == 3
        && before["request_count"] == 2
        && before["idempotency_rows"] == 2
        && after["idempotency_rows"] == 3
        && after["request_count"] == 3
        && query_verified;
    assert_eq!(before["run"], record.run.to_string());
    item.as_object_mut().unwrap().extend(json!({
        "worker":worker(held,metrics.occupancy.sweep_workers),
        "queue":queue(&metrics,report.progress.admitted),
        "store":{"before":before,"after":after},
        "restart":{"cut":crash.then_some("second_grant"),"reopen":"same_process","obligations_resolved":settled},
        "publication_verified":report.worlds().is_empty() && after["result_absent"]==true,
        "fence_verified":verified && metrics.occupancy.finalizer==0
    }).as_object().unwrap().clone());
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
                .push(slice(lab, row["id"].as_str().unwrap(), &report.dir, None))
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

#[test]
fn failed_reconnect_preserves_the_attempt_before_drain() {
    let mut classes = [2, 3].map(check_failed_reconnect);
    classes.sort();
    assert_eq!(classes, ["observer_first", "query_first"]);
}

fn check_failed_reconnect(seed: u64) -> String {
    let dir = directory();
    let mut lab =
        LabRuntime::new(asupersync::lab::LabConfig::new(seed).max_steps(schedules::MAX_STEPS));
    let wrong_owner = 8;
    assert_ne!(
        restart::scenario(seed).request.principal,
        PrincipalId::new(wrong_owner)
    );
    let item = slice(&mut lab, "reconnect", &dir, Some(wrong_owner));
    assert!(
        matches!(
            item["trace_class"].as_str(),
            Some("observer_first" | "query_first")
        ),
        "seed {seed} did not execute both participants: {item}"
    );
    assert_eq!(item["failure"], "reconnect_failed");
    assert_eq!(item["reconnect_scope_denied"], true, "{item}");
    assert_eq!(item["query_verified"], true, "{item}");
    assert_eq!(item["worker"]["permits_remaining"], 0);
    assert_eq!(item["restart"]["obligations_resolved"], true, "{item}");
    assert_eq!(item["publication_verified"], true);
    assert_eq!(item["fence_verified"], true);
    let mut retained = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("failure-")
        });
    let path = retained.next().expect("failed observer lost its replay");
    assert!(retained.next().is_none());
    let bundle: Value = serde_json::from_reader(File::open(&path).unwrap()).unwrap();
    assert_eq!(bundle["scenario"], "reconnect");
    assert_eq!(bundle["step"], "reconnect_failed");
    assert_eq!(bundle["seed"], seed);
    assert_eq!(bundle["replay"]["reconnect_as"], wrong_owner);
    assert_eq!(
        bundle["schedule_trace_digest"],
        item["schedule_trace_digest"]
    );
    assert_eq!(bundle["last_verified_checkpoint"], item["checkpoint"]);
    assert_eq!(
        bundle["first_divergent_key"],
        item["store"]["before"]["run"]
    );
    assert_eq!(path, dir.join(format!("failure-{}.json", digest(&bundle))));
    eprintln!("wrong owner denied, query committed, trace retained through drain {bundle}");
    item["trace_class"].as_str().unwrap().to_owned()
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
