#![cfg(test)]
//! PO-RT-3 bounded exploration. The exact transport scenario supplies
//! dispatch orders. DPOR below schedules the Rust operations themselves.
use super::*;
use asupersync::{
    lab::{
        LabConfig, LabRuntime, Scenario, ScenarioRunner,
        exact_explorer::ExactScheduleLimits,
        explorer::{DporExplorer, ExplorerConfig},
    },
    runtime::yield_now,
    types::Budget,
};
use frr_store::memory::MemoryStore;
use std::{
    cell::RefCell,
    collections::BTreeSet,
    sync::{Arc, Mutex},
};

// Each entry is a required root, not a maximum that can silently shrink
// when the DPOR search has no further backtrack points.
pub(crate) const SEEDS: [u64; 12] = [1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233];
pub(crate) const PER_ROOT: usize = 4;
pub(crate) const MAX_STEPS: u64 = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Publish,
    Interrupt,
}

struct Trial {
    actor: Actor<MemoryStore>,
    request: Request,
    fault: Fault,
    order: Vec<Action>,
}

impl Trial {
    fn new(seed: u64, fault: Fault) -> Self {
        let mut actor = Actor::new(MemoryStore::new());
        let request = Request::new(seed);
        actor.admit(&request);
        Self {
            actor,
            request,
            fault,
            order: Vec::new(),
        }
    }

    fn apply(&mut self, action: Action) {
        self.order.push(action);
        match action {
            Action::Publish => self
                .actor
                .publish(&self.request, self.fault == Fault::ReplyLoss),
            Action::Interrupt => {
                self.actor.interrupt(&self.request, self.fault);
                if self.fault == Fault::SupervisorRestart {
                    let interrupted = self.actor.active.is_some();
                    self.actor = Actor::new(self.actor.store.reopen());
                    assert_eq!(self.actor.recover(), usize::from(interrupted));
                    assert_eq!(self.actor.recover(), 0);
                }
            }
        }
    }

    fn check(&self) -> Result<CellCommitRef, &'static str> {
        let first = match self.order.as_slice() {
            [Action::Interrupt, Action::Publish] => true,
            [Action::Publish, Action::Interrupt] => false,
            _ => return Err("lost or repeated input"),
        };
        self.actor.verify(&self.request, self.fault, first)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Observation {
    pub(crate) seed: u64,
    fault: Fault,
    pub(crate) schedule: u64,
    pub(crate) trace: Digest,
    pub(crate) verdict: Result<CellCommitRef, &'static str>,
    #[cfg(all(unix, feature = "native-store"))]
    pub(crate) evidence: serde_json::Value,
}

#[cfg(all(unix, feature = "native-store"))]
fn snapshot(trial: &Trial) -> serde_json::Value {
    let actor = &trial.actor;
    let key = trial.request.bound().idem_key;
    let ledger = actor.admission.ledger();
    let reservation = ledger.lookup(&actor.store, &key);
    let open = reservation
        .as_ref()
        .is_some_and(|r| r.disposition == Disposition::Reserved);
    serde_json::json!({
        "heads": [actor.store.head(cell()).digest().to_string()],
        "idempotency_rows": usize::from(ledger.has_recorded_request(&actor.store, &key))
            + usize::from(actor.store.lookup(&key).is_some()),
        "reservations": usize::from(open),
        "object_reservations": actor.store.active_reservations(cell()).len(),
        "request_key": key.digest().to_string(),
        "disposition_seq": reservation.map(|r| r.seq)
    })
}

fn run(lab: &mut LabRuntime, fault: Fault, plant: bool) -> Observation {
    let seed = lab.config().seed;
    let mut trial = Trial::new(seed, fault);
    #[cfg(all(unix, feature = "native-store"))]
    let before = (snapshot(&trial), trial.actor.admission.metrics());
    if plant {
        // Leak the computed reply to the client while the only durable
        // fact is a reservation. The real mutation still runs afterwards.
        trial.actor.deliver(&trial.request);
    }
    let shared = Arc::new(Mutex::new(trial));
    let root = lab.state.create_root_region(Budget::INFINITE);
    let mut handles = Vec::new();
    // Vary which producer reaches its first scheduling point first.
    let mut inputs = [Action::Publish, Action::Interrupt];
    if seed % 2 == 1 {
        inputs.reverse();
    }
    for action in inputs {
        let state = Arc::clone(&shared);
        let (task, handle) = lab
            .state
            .create_task(root, Budget::INFINITE, async move {
                yield_now().await;
                state.lock().unwrap().apply(action);
            })
            .unwrap();
        lab.scheduler
            .lock()
            .schedule(task, Budget::INFINITE.priority);
        handles.push(handle);
    }
    let report = lab.run_until_quiescent_with_report();
    let schedule = report.trace_certificate.schedule_hash;
    let joined = handles
        .iter_mut()
        .all(|h| matches!(h.try_join(), Ok(Some(()))));
    let state = shared
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let trace = Digest::hash(
        format!(
            "{seed}/{fault:?}/{schedule}/{}/{:?}",
            report.trace_fingerprint, state.order
        )
        .as_bytes(),
    );
    let verdict =
        if !joined || !report.lab_test_passed() || report.steps_delta == 0 || report.trace_len == 0
        {
            eprintln!(
                "lab failure {seed} trace={trace} {:?}",
                report.invariant_violations
            );
            Err("task failure, empty trace, nonquiescence or lab oracle violation")
        } else {
            state.check()
        };
    #[cfg(all(unix, feature = "native-store"))]
    let evidence = {
        let metrics = state.actor.admission.metrics();
        let class = match state.order.first() {
            Some(Action::Publish) => "publish_first",
            Some(Action::Interrupt) => "interrupt_first",
            None => "missing",
        };
        let restarted =
            fault == Fault::SupervisorRestart && state.order.contains(&Action::Interrupt);
        let after = snapshot(&state);
        let settled = after["reservations"] == 0 && after["disposition_seq"] == 1;
        serde_json::json!({
            "trace_class":class,
            "queue":crate::battery::queue(&metrics, before.1.occupancy.interactive),
            "worker":crate::battery::worker(before.1.occupancy.interactive, metrics.occupancy.interactive),
            "store":{"before":before.0, "after":after},
            "restart":{"cut":restarted.then_some("supervisor_restart"),
                "reopen":if restarted {"memory"} else {"not_requested"}, "obligations_resolved":settled}
        })
    };
    let result = Observation {
        seed,
        fault,
        schedule,
        trace,
        verdict,
        #[cfg(all(unix, feature = "native-store"))]
        evidence,
    };
    eprintln!("BD-0046.2 schedule {result:?}");
    result
}

// A sender reserves its slot on the first dispatch and sends on the second.
// The receiver can attempt the exchange before or after that send. Drive
// the actor once per witnessed transcript, preserving that order. This
// two-party transport model cannot enumerate arbitrary daemon schedules.
fn transport(fault: Fault) {
    let scenario = Scenario::from_json(
        r#"{
        "id":"rt3-reserved-reply",
        "lab":{"seed":31,"worker_count":1},
        "participants":[
            {"name":"publish","role":"sender","properties":{"messages":1}},
            {"name":"client","role":"receiver","properties":{"capacity":1}}
        ]
    }"#,
    )
    .unwrap();
    let limits = ExactScheduleLimits::new(64, MAX_STEPS, 64, 256, 256);
    let report = ScenarioRunner::explore_schedules(&scenario, Some(31), limits, false).unwrap();
    assert!(
        report.passed(),
        "exact transport {fault:?}: {}",
        report.to_json()
    );
    let mut sides = BTreeSet::new();
    for replay in &report.runs {
        let run = &replay.execution;
        let dispatches: Vec<_> = run
            .execution
            .decisions()
            .iter()
            .map(|d| d.selected().task().unpack().0)
            .collect();
        // The runner allocates participants in scenario order.
        let tasks: BTreeSet<_> = dispatches.iter().copied().collect();
        assert_eq!(tasks.len(), 2);
        let sender = *tasks.first().unwrap();
        let publish = dispatches
            .iter()
            .enumerate()
            .filter(|(_, t)| **t == sender)
            .nth(1)
            .expect("send after reservation")
            .0;
        let client = dispatches.iter().position(|t| *t != sender).unwrap();
        let mut trial = Trial::new(report.seed, fault);
        let mut order = [Action::Publish, Action::Interrupt];
        if client < publish {
            order.reverse();
        }
        sides.insert(client < publish);
        let trace =
            Digest::hash(format!("{dispatches:?}/{}", run.lab.trace_fingerprint).as_bytes());
        eprintln!(
            "BD-0046.2 exact seed={} fault={fault:?} order={order:?} trace={trace}",
            report.seed
        );
        for action in order {
            trial.apply(action);
        }
        assert!(
            trial.check().is_ok(),
            "seed={} trace={trace} {:?}",
            report.seed,
            trial.check()
        );
    }
    assert_eq!(sides, BTreeSet::from([false, true]));
}

pub(crate) fn explore(fault: Fault, mut record: impl FnMut(u64, &Observation, u64, bool)) {
    let mut roots = Vec::new();
    let mut attempts = 0;
    for seed in SEEDS {
        let observations = RefCell::new(Vec::new());
        let mut explorer = DporExplorer::new_with_task_causality(
            ExplorerConfig::new(seed, PER_ROOT).max_steps(MAX_STEPS),
        );
        let report = explorer.explore(|lab| observations.borrow_mut().push(run(lab, fault, false)));
        let seen = observations.into_inner();
        assert_eq!(seen.len(), report.total_runs);
        assert_eq!(seen[0].seed, seed);
        roots.push(seen[0].seed);
        for (entry, lab) in seen.iter().zip(&report.runs) {
            record(seed, entry, lab.steps, lab.violations.is_empty());
            assert_eq!(entry.seed, lab.seed);
            assert!(lab.steps > 0 && lab.steps <= MAX_STEPS, "{entry:?}");
            assert!(
                entry.verdict.is_ok() && lab.violations.is_empty(),
                "{entry:?} {:?}",
                lab.violations
            );
        }
        assert!(!report.has_violations(), "{:?}", report.violation_seeds());
        attempts += report.total_runs;
    }
    assert_eq!(roots, SEEDS);
    eprintln!("DPOR {fault:?} roots={roots:?} max_per_root={PER_ROOT}, executed={attempts}");
    transport(fault);
}

fn battery(fault: Fault) {
    explore(fault, |_, _, _, _| {});
}

#[test]
fn failing_seeds_retained() {
    let execute = |plant| {
        let mut lab = LabRuntime::new(LabConfig::new(89).max_steps(MAX_STEPS));
        run(&mut lab, Fault::ReplyLoss, plant)
    };
    let control = execute(false);
    assert!(control.verdict.is_ok(), "{control:?}");
    let first = execute(true);
    assert_eq!(
        first.verdict,
        Err("premature, altered or withheld reply delivered")
    );
    assert_eq!(first.seed, 89);
    assert_eq!(first.schedule, control.schedule);
    assert_eq!(first, execute(true));
    eprintln!("reproduced planted failure {first:?}");
}

#[test]
fn dpor_duplicate() {
    battery(Fault::Duplicate);
}
#[test]
fn dpor_disconnect() {
    battery(Fault::Disconnect);
}
#[test]
fn dpor_cancel() {
    battery(Fault::Cancel);
}
#[test]
fn dpor_reply_loss() {
    battery(Fault::ReplyLoss);
}
#[test]
fn dpor_supervisor_restart() {
    battery(Fault::SupervisorRestart);
}
