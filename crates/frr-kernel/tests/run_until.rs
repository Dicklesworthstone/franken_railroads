//! Exercise the scheduling boundary with canonical EventKind indices.

use frr_core::key::EntityKindRegistry;
use frr_core::time::{EventBudget, ScenarioEpoch, UtcMillis};
use frr_core::{ContentHash, Digest};
use frr_kernel::frontier::FrontierLimits;
use frr_kernel::run::{Boundary, StopReason, StopRule};
use frr_kernel::scheduler::{Payload, Request, Scheduler, SchedulerConfig};
use frr_kernel::{EntityKey, KernelFault, Phase, Tick};

#[derive(Clone, Copy)]
struct Event(u8);

impl Payload for Event {
    fn kind(&self) -> u8 {
        self.0
    }
    fn encode(&self) -> Vec<u8> {
        vec![self.0]
    }
    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        match bytes {
            [kind] if *kind < 10 => Ok(Self(*kind)),
            _ => Err(KernelFault::InvalidSnapshot("fixture payload")),
        }
    }
}

fn entity(serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(2).unwrap(), serial).unwrap()
}

fn world() -> Scheduler<Event> {
    let config = SchedulerConfig::new(
        ContentHash::hash(b"boundary fixture"),
        ScenarioEpoch::new(UtcMillis::new(0), Digest::hash(b"calendar")),
        FrontierLimits::DEFAULT,
        [],
    )
    .unwrap();
    Scheduler::new(config, []).unwrap()
}

fn request(t: i64, phase: Phase, kind: u8) -> Request<Event> {
    Request {
        at: Tick::new(t),
        target: entity(1),
        phase,
        payload: Event(kind),
    }
}

fn budget(max_events: u64) -> EventBudget {
    EventBudget {
        max_events,
        max_tick: None,
    }
}

fn run(world: &mut Scheduler<Event>, rule: StopRule, budget: EventBudget) -> Boundary {
    world
        .run_until(rule, budget, || false, |_, _| Ok(()), |_, _| Ok(()))
        .unwrap()
}

#[test]
fn decision_grant_next_round() {
    let mut w = world();
    let original = w
        .enqueue(
            w.frontier(),
            entity(2),
            vec![
                request(42, Phase::Decision, 6),
                request(42, Phase::Observe, 7),
            ],
        )
        .unwrap();
    let at = run(
        &mut w,
        StopRule {
            on_decision: true,
            until: None,
        },
        budget(2),
    );
    assert_eq!(at.reason, StopReason::DecisionPoint);
    assert_eq!(at.frontier.last(), Some(original[0]));
    let grant = w
        .enqueue(at.frontier, entity(3), vec![request(42, Phase::Grant, 0)])
        .unwrap()[0];
    assert_eq!(
        (grant.t, grant.round, grant.phase),
        (Tick::new(42), 1, Phase::Grant)
    );
    assert_eq!(
        run(&mut w, StopRule::default(), budget(1)).frontier.last(),
        Some(original[1])
    );
    assert_eq!(
        run(&mut w, StopRule::default(), budget(1)).frontier.last(),
        Some(grant)
    );
}

#[test]
fn cancel_polled_every_4096_across_restore_and_resume() {
    let mut w = world();
    let requests = (0..10_000)
        .map(|tick| request(tick, Phase::Movement, 1))
        .collect();
    w.enqueue(w.frontier(), entity(2), requests).unwrap();
    let mut reference = w.clone();
    let expected = run(&mut reference, StopRule::default(), budget(4096));
    assert_eq!(expected.reason, StopReason::Budget);
    let prefix = w
        .run_until(
            StopRule::default(),
            budget(4094),
            || panic!("early poll"),
            |_, _| Ok(()),
            |_, _| Ok(()),
        )
        .unwrap();
    assert_eq!(prefix.reason, StopReason::Budget);
    let cut = w.checkpoint();
    let mut w = Scheduler::<Event>::restore(w.config().clone(), cut.bytes(), cut.digest()).unwrap();
    let mut calls = 0;
    let cancelled = w
        .run_until(
            StopRule::default(),
            budget(10_000),
            || {
                calls += 1;
                true
            },
            |_, _| Ok(()),
            |_, _| Ok(()),
        )
        .unwrap();
    assert_eq!(calls, 1);
    assert_eq!(cancelled.reason, StopReason::Cancelled);
    assert_eq!(cancelled.frontier, expected.frontier);
    assert_eq!(
        w.checkpoint(),
        reference.checkpoint(),
        "cancellation must preserve the committed prefix and queue"
    );
    assert_eq!(
        run(&mut w, StopRule::default(), budget(10_000)).reason,
        StopReason::Quiescent
    );
}

#[test]
fn budgets_and_inclusive_tick_limit_leave_pending_work_intact() {
    let mut w = world();
    w.enqueue(
        w.frontier(),
        entity(2),
        vec![
            request(5, Phase::Movement, 1),
            request(6, Phase::Movement, 1),
        ],
    )
    .unwrap();
    let start = w.checkpoint();
    assert_eq!(
        run(&mut w, StopRule::default(), budget(0)).reason,
        StopReason::Budget
    );
    assert_eq!(w.checkpoint(), start);
    let limited = EventBudget {
        max_tick: Some(Tick::new(4)),
        ..budget(10)
    };
    assert_eq!(
        run(&mut w, StopRule::default(), limited).reason,
        StopReason::Budget
    );
    assert_eq!(w.checkpoint(), start);
    let at = run(
        &mut w,
        StopRule {
            until: Some(Tick::new(5)),
            on_decision: false,
        },
        budget(10),
    );
    assert_eq!(at.reason, StopReason::StopRule);
    assert_eq!(at.frontier.last().unwrap().t, Tick::new(5));
    assert_eq!(w.next().unwrap().0.t, Tick::new(6));
}

#[test]
fn failed_decision_transaction_never_publishes_a_boundary() {
    let mut w = world();
    w.enqueue(
        w.frontier(),
        entity(2),
        vec![request(42, Phase::Decision, 6)],
    )
    .unwrap();
    let before = w.checkpoint();
    let result = w.run_until(
        StopRule {
            until: None,
            on_decision: true,
        },
        budget(1),
        || panic!("early poll"),
        |_, txn| {
            txn.observe(vec![1]);
            Ok(())
        },
        |view, _| {
            Err(KernelFault::InvariantBreach {
                po: 19,
                at: view.key(),
            })
        },
    );
    assert!(matches!(
        result,
        Err(KernelFault::InvariantBreach { po: 19, .. })
    ));
    assert_eq!(w.checkpoint(), before);
}

#[test]
fn cancellation_on_decision_reports_both_after_commit() {
    let mut w = world();
    let mut requests: Vec<_> = (0..4095)
        .map(|tick| request(tick, Phase::Movement, 1))
        .collect();
    requests.push(request(4095, Phase::Decision, 6));
    requests.push(request(4095, Phase::Observe, 7));
    let keys = w.enqueue(w.frontier(), entity(2), requests).unwrap();
    let at = w
        .run_until(
            StopRule {
                on_decision: true,
                until: None,
            },
            budget(5000),
            || true,
            |_, _| Ok(()),
            |_, _| Ok(()),
        )
        .unwrap();
    assert_eq!(at.reason, StopReason::Cancelled);
    assert_eq!(at.decision, Some(keys[4095]));
    assert_eq!(at.frontier.last(), at.decision);
    assert_eq!(w.next().unwrap().0, keys[4096]);
}
