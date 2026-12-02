use frr_core::key::EntityKindRegistry;
use frr_core::time::{ScenarioEpoch, UtcMillis};
use frr_core::{ContentHash, Digest};
use frr_kernel::fork::{ForkRefusal, InjectAt, Intervention};
use frr_kernel::frontier::FrontierLimits;
use frr_kernel::scheduler::{Payload, Request, Scheduler, SchedulerConfig};
use frr_kernel::{EntityKey, KernelFault, Phase, Tick};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Event(u8, u64);

impl Payload for Event {
    fn kind(&self) -> u8 {
        self.0
    }

    fn encode(&self) -> Vec<u8> {
        let mut bytes = vec![self.0];
        bytes.extend_from_slice(&self.1.to_be_bytes());
        bytes
    }

    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        let (kind, id) = bytes
            .split_first()
            .ok_or(KernelFault::InvalidSnapshot("empty event"))?;
        let id = id
            .try_into()
            .map_err(|_| KernelFault::InvalidSnapshot("event id"))?;
        Ok(Self(*kind, u64::from_be_bytes(id)))
    }
}

fn entity(serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(2).unwrap(), serial).unwrap()
}

fn cut() -> Scheduler<Event> {
    let config = SchedulerConfig::new(
        ContentHash::hash(b"fork fixture"),
        ScenarioEpoch::new(UtcMillis::new(0), Digest::hash(b"calendar")),
        FrontierLimits::DEFAULT,
        [],
    )
    .unwrap();
    let mut w = Scheduler::new(config, [(entity(1), vec![])]).unwrap();
    let requests = [(Phase::Decision, 6), (Phase::Observe, 7)].map(|(phase, kind)| Request {
        at: Tick::new(42),
        target: entity(1),
        phase,
        payload: Event(kind, 0),
    });
    w.enqueue(w.frontier(), entity(2), requests.into()).unwrap();
    w.dispatch(|_, _| Ok(()), |_, _| Ok(())).unwrap();
    w
}

type Body = Option<EntityKey>;

fn intervention(id: u64, at: InjectAt, body: Body) -> Intervention<Body> {
    Intervention { id, at, body }
}

fn admit(id: u64, target: Body) -> Option<(Body, Event)> {
    Some((target, Event(9, id)))
}

#[test]
fn fork_at_tick_frontier_refused_atomically() {
    let w = cut();
    let before = w.checkpoint();
    for t in [41, 42] {
        let err = w
            .fork_interventions(
                vec![
                    vec![intervention(2, InjectAt::NextRound, None)],
                    vec![intervention(3, InjectAt::AtTick(Tick::new(t)), None)],
                ],
                admit,
            )
            .unwrap_err();
        assert_eq!(err.refusal_code(), Some(610));
        assert_eq!(
            err,
            ForkRefusal::InjectionBeforeFrontier {
                intervention: 3,
                requested: Tick::new(t),
                frontier: w.frontier(),
            }
        );
        assert_eq!(w.checkpoint(), before);
    }
}

#[test]
fn duplicate_unknown_target_and_non_intervention_payload_refused() {
    let w = cut();
    let valid = intervention(12, InjectAt::NextRound, Some(entity(1)));
    let err = w
        .fork_interventions(vec![vec![valid.clone(), valid.clone()]], admit)
        .unwrap_err();
    assert_eq!(err, ForkRefusal::DuplicateIntervention { intervention: 12 });
    assert_eq!(err.refusal_code(), Some(604));
    let wrong = intervention(13, InjectAt::NextRound, Some(entity(44)));
    assert_eq!(
        w.fork_interventions(vec![vec![wrong]], admit).unwrap_err(),
        ForkRefusal::IllTypedIntervention { intervention: 13 }
    );
    for payload in [None, Some((None, Event(8, 12)))] {
        let err = w
            .fork_interventions(vec![vec![valid.clone()]], |_, _| payload.clone())
            .unwrap_err();
        assert_eq!(err, ForkRefusal::IllTypedIntervention { intervention: 12 });
    }
}

#[test]
fn sibling_keys_use_manifest_ids_and_a_common_origin() {
    let w = cut();
    let low = intervention(1, InjectAt::NextRound, Some(entity(1)));
    let high = intervention(9, InjectAt::NextRound, Some(entity(1)));
    let future = intervention(22, InjectAt::AtTick(Tick::new(43)), None);
    let branches = w
        .fork_interventions(
            vec![
                vec![high.clone(), low.clone(), future.clone()],
                vec![future, low, high],
            ],
            admit,
        )
        .unwrap();
    assert_eq!(
        branches[0].checkpoint(),
        branches[1].checkpoint(),
        "input order cannot affect replay"
    );
    for mut branch in branches {
        let observe = branch
            .dispatch(|_, _| Ok(()), |_, _| Ok(()))
            .unwrap()
            .unwrap();
        assert_eq!((observe.phase, observe.round), (Phase::Observe, 0));
        let mut keys = Vec::new();
        for (id, seq) in [(1, 0), (9, 1), (22, 2)] {
            let (key, event) = branch.next().unwrap();
            assert_eq!(event, &Event(9, id));
            assert_eq!(
                (key.phase, key.origin.kind().code(), key.oseq),
                (Phase::Exogenous, 4, seq)
            );
            branch.dispatch(|_, _| Ok(()), |_, _| Ok(())).unwrap();
            keys.push(key);
        }
        assert_eq!(
            (keys[0].round, keys[0].t, keys[0].target),
            (1, Tick::new(42), entity(1))
        );
        assert_eq!(
            (keys[2].round, keys[2].t, keys[2].target),
            (0, Tick::new(43), keys[0].origin)
        );
    }
}

#[test]
fn refork_after_empty_control_and_restore_mints_fresh_origin() {
    let w = cut();
    let row = intervention(12, InjectAt::NextRound, None);
    let mut siblings = w
        .fork_interventions(vec![vec![], vec![row.clone()]], admit)
        .unwrap();
    let mut active = siblings.pop().unwrap();
    active.dispatch(|_, _| Ok(()), |_, _| Ok(())).unwrap();
    let first_origin = active.next().unwrap().0.origin;
    let control = siblings.pop().unwrap();
    let cp = control.checkpoint();
    let restored =
        Scheduler::<Event>::restore(control.config().clone(), cp.bytes(), cp.digest()).unwrap();
    assert_eq!(restored.checkpoint(), cp);
    let mut child = restored
        .fork_interventions(vec![vec![row]], admit)
        .unwrap()
        .pop()
        .unwrap();
    child.dispatch(|_, _| Ok(()), |_, _| Ok(())).unwrap();
    let new = child.next().unwrap().0;
    assert_eq!(new.origin.serial(), first_origin.serial() + 1);
    assert_eq!(new.oseq, 0);
}

#[test]
fn target_only_identity_is_reserved_before_and_after_dispatch() {
    let registry = EntityKindRegistry::built_in().unwrap();
    let target = EntityKey::new_checked(registry.kind(4).unwrap(), 0).unwrap();
    let mut w = cut();
    let requests = vec![
        Request {
            at: Tick::new(43),
            target,
            phase: Phase::Exogenous,
            payload: Event(8, 1),
        },
        Request {
            at: Tick::new(44),
            target: entity(1),
            phase: Phase::Movement,
            payload: Event(1, 2),
        },
    ];
    w.enqueue(w.frontier(), entity(2), requests).unwrap();
    for _ in 0..4 {
        // Exercise a pending target, then the last frontier, then a consumed
        // event with no record, children or observation to retain its serial.
        let cp = w.checkpoint();
        let restored =
            Scheduler::<Event>::restore(w.config().clone(), cp.bytes(), cp.digest()).unwrap();
        assert_eq!(restored.checkpoint(), cp);
        let row = intervention(10, InjectAt::AtTick(Tick::new(50)), None);
        let mut branch = restored
            .fork_interventions(vec![vec![row]], admit)
            .unwrap()
            .pop()
            .unwrap();
        loop {
            let (key, payload) = branch.next().unwrap();
            if payload.kind() == 9 {
                assert_eq!(key.origin.serial(), 1, "must not alias an existing target");
                break;
            }
            branch.dispatch(|_, _| Ok(()), |_, _| Ok(())).unwrap();
        }
        w.dispatch(|_, _| Ok(()), |_, _| Ok(())).unwrap();
    }
}
