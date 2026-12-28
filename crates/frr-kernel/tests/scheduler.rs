//! Transaction and checkpoint tests over an explicit synthetic integer model.
//! These fixtures exercise scheduling mechanics, not railroad operations.

use frr_core::key::{EntityKey, EntityKindRegistry, EventKey, Phase};
use frr_core::time::{ScenarioEpoch, Tick, UtcMillis};
use frr_core::{ContentHash, Digest};
use frr_kernel::KernelFault;
use frr_kernel::frontier::{Frontier, FrontierLimits};
use frr_kernel::scheduler::{CommittedOutput, Payload, Request, Scheduler, SchedulerConfig};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FixtureEvent {
    Increment { delta: i64, followup: bool },
    Marker { tag: u32 },
}

impl Payload for FixtureEvent {
    const SAME_TICK: &'static [u8] = &[0, 1];

    fn kind(&self) -> u8 {
        match self {
            Self::Increment { .. } => 0,
            Self::Marker { .. } => 1,
        }
    }

    fn encode(&self) -> Vec<u8> {
        let mut bytes = vec![self.kind()];
        match self {
            Self::Increment { delta, followup } => {
                bytes.extend_from_slice(&delta.to_be_bytes());
                bytes.push(u8::from(*followup));
            }
            Self::Marker { tag } => bytes.extend_from_slice(&tag.to_be_bytes()),
        }
        bytes
    }

    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        match (bytes.first(), bytes.len()) {
            (Some(0), 10) if bytes[9] <= 1 => Ok(Self::Increment {
                delta: i64::from_be_bytes(bytes[1..9].try_into().unwrap()),
                followup: bytes[9] == 1,
            }),
            (Some(1), 5) => Ok(Self::Marker {
                tag: u32::from_be_bytes(bytes[1..5].try_into().unwrap()),
            }),
            _ => Err(KernelFault::InvalidSnapshot(
                "invalid synthetic fixture payload",
            )),
        }
    }
}

fn entity(serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(2).unwrap(), serial).unwrap()
}

fn config_with(limits: FrontierLimits, edges: &[(u8, u8)]) -> SchedulerConfig {
    SchedulerConfig::new(
        ContentHash::hash(b"synthetic integer adapter/v1"),
        ScenarioEpoch::new(
            UtcMillis::new(1_000),
            Digest::hash(b"synthetic calendar/v1"),
        ),
        limits,
        edges.iter().copied(),
    )
    .unwrap()
}

fn config() -> SchedulerConfig {
    config_with(FrontierLimits::DEFAULT, &[(0, 0), (0, 1), (1, 0), (1, 1)])
}

fn integer(value: i64) -> Vec<u8> {
    value.to_be_bytes().to_vec()
}

fn read_integer(bytes: &[u8]) -> i64 {
    i64::from_be_bytes(bytes.try_into().unwrap())
}

fn machine_with(config: SchedulerConfig) -> Scheduler<FixtureEvent> {
    Scheduler::new(config, [(entity(1), integer(10)), (entity(2), integer(20))]).unwrap()
}

fn machine() -> Scheduler<FixtureEvent> {
    machine_with(config())
}

fn request(at: i64, phase: Phase, target: u64, payload: FixtureEvent) -> Request<FixtureEvent> {
    Request {
        at: Tick::new(at),
        phase,
        target: entity(target),
        payload,
    }
}

fn increment(delta: i64) -> FixtureEvent {
    FixtureEvent::Increment {
        delta,
        followup: false,
    }
}

fn add_event(machine: &mut Scheduler<FixtureEvent>, req: Request<FixtureEvent>) -> EventKey {
    machine
        .enqueue(machine.frontier(), entity(100), vec![req])
        .unwrap()[0]
}

fn state_bytes(machine: &Scheduler<FixtureEvent>) -> Vec<u8> {
    machine.checkpoint().bytes().to_vec()
}

fn noop(machine: &mut Scheduler<FixtureEvent>) -> Result<Option<EventKey>, KernelFault> {
    machine.dispatch(|_, _| Ok(()), |_, _| Ok(()))
}

fn fixture_step(machine: &mut Scheduler<FixtureEvent>) -> Result<Option<EventKey>, KernelFault> {
    machine.dispatch(
        |view, transaction| {
            match *view.payload() {
                FixtureEvent::Increment { delta, followup } => {
                    let old = read_integer(view.record(view.key().target).unwrap());
                    let new = old.checked_add(delta).ok_or(KernelFault::InvariantBreach {
                        po: 19,
                        at: view.key(),
                    })?;
                    transaction.write(view.key().target, integer(new));
                    transaction.observe(integer(new));
                    transaction.record_usage(integer(delta));
                    if followup {
                        transaction.schedule(request(
                            view.key().t.get(),
                            Phase::Release,
                            2,
                            FixtureEvent::Marker { tag: 77 },
                        ));
                    }
                }
                FixtureEvent::Marker { tag } => transaction.observe(tag.to_be_bytes().to_vec()),
            }
            Ok(())
        },
        |view, transaction| {
            for (_, value) in transaction.writes() {
                if value.len() != 8 {
                    return Err(KernelFault::InvariantBreach {
                        po: 19,
                        at: view.key(),
                    });
                }
            }
            Ok(())
        },
    )
}

#[test]
fn backward_child_rolls_back_records_outputs_queue_counters_and_frontier() {
    let mut machine = machine();
    let executing = add_event(&mut machine, request(10, Phase::Movement, 1, increment(3)));
    let before = state_bytes(&machine);
    let validator_called = Cell::new(false);
    let result = machine.dispatch(
        |_, transaction| {
            transaction.write(entity(1), integer(13));
            transaction.write(entity(2), integer(99));
            transaction.observe(b"must not publish".to_vec());
            transaction.record_usage(integer(3));
            // The first child advances a staged sequence; the second must roll it back.
            transaction.schedule(request(12, Phase::Grant, 2, increment(1)));
            transaction.schedule(request(9, Phase::Movement, 1, increment(1)));
            Ok(())
        },
        |_, _| {
            validator_called.set(true);
            Ok(())
        },
    );
    assert_eq!(result.as_ref().unwrap_err().refusal_code(), Some(522));
    assert!(
        matches!(result, Err(KernelFault::BackwardInsertion { .. })),
        "FX-KERN-7 must refuse backward child"
    );
    assert!(
        !validator_called.get(),
        "structural preflight failed before semantic validation"
    );
    assert_eq!(
        state_bytes(&machine),
        before,
        "no staged effect may survive the fault"
    );
    assert_eq!(
        machine.next().map(|(key, _)| key),
        Some(executing),
        "fault must not consume its event"
    );
    assert_eq!(
        machine.next_sequence(entity(1)),
        0,
        "staged child sequence must roll back"
    );
    assert!(machine.observations().is_empty() && machine.usage().is_empty());
    assert_eq!(machine.frontier(), Frontier::EMPTY);
}

#[test]
fn prepare_and_validation_failure_publish_nothing() {
    let mut machine = machine();
    let executing = add_event(&mut machine, request(10, Phase::Movement, 1, increment(3)));
    let before = state_bytes(&machine);
    let validated = Cell::new(false);
    let expected = KernelFault::InvariantBreach {
        po: 19,
        at: executing,
    };
    let result = machine.dispatch(
        |view, transaction| {
            transaction.write(entity(1), integer(13));
            transaction.schedule(request(11, Phase::Grant, 2, increment(1)));
            transaction.observe(integer(13));
            transaction.record_usage(integer(3));
            Err(KernelFault::InvariantBreach {
                po: 19,
                at: view.key(),
            })
        },
        |_, _| {
            validated.set(true);
            Ok(())
        },
    );
    assert_eq!(result, Err(expected.clone()));
    assert!(!validated.get(), "prepare refusal must skip the validator");
    assert_eq!(state_bytes(&machine), before);

    let result = machine.dispatch(
        |_, transaction| {
            transaction.write(entity(1), integer(13));
            transaction.write(entity(2), integer(22));
            transaction.schedule(request(11, Phase::Grant, 2, increment(2)));
            transaction.observe(integer(13));
            transaction.record_usage(integer(3));
            Ok(())
        },
        |view, transaction| {
            validated.set(true);
            assert_eq!(
                read_integer(view.record(entity(1)).unwrap()),
                10,
                "validator sees committed state only"
            );
            assert_eq!(read_integer(view.record(entity(2)).unwrap()), 20);
            assert_eq!(transaction.writes().count(), 2);
            assert_eq!(transaction.scheduled().len(), 1);
            assert_eq!(transaction.observations().len(), 1);
            assert_eq!(transaction.usage().len(), 1);
            Err(KernelFault::InvariantBreach {
                po: 19,
                at: view.key(),
            })
        },
    );
    assert!(validated.get());
    assert_eq!(result, Err(expected));
    assert_eq!(
        state_bytes(&machine),
        before,
        "validation failure leaves the entire checkpoint unchanged"
    );
}

#[test]
fn successful_event_commits_all_parts_after_validation() {
    let mut machine = machine();
    let executing = add_event(&mut machine, request(10, Phase::Grant, 1, increment(3)));
    let trace_before = machine.trace();
    let validated = Cell::new(false);
    let committed = machine
        .dispatch(
            |_, transaction| {
                transaction.write(entity(1), integer(13));
                transaction.write(entity(2), integer(24));
                transaction.schedule(request(12, Phase::Grant, 2, increment(1)));
                transaction.schedule(request(10, Phase::Movement, 2, increment(2)));
                transaction.observe(integer(13));
                transaction.record_usage(integer(3));
                Ok(())
            },
            |view, transaction| {
                assert_eq!(transaction.executing(), executing);
                assert_eq!(read_integer(view.record(entity(1)).unwrap()), 10);
                assert_eq!(
                    transaction
                        .writes()
                        .map(|(key, bytes)| (key, read_integer(bytes)))
                        .collect::<Vec<_>>(),
                    vec![(entity(1), 13), (entity(2), 24)]
                );
                validated.set(true);
                Ok(())
            },
        )
        .unwrap();
    assert!(validated.get());
    assert_eq!(committed, Some(executing));
    assert_eq!(machine.frontier().last(), Some(executing));
    assert_eq!(
        machine.pending_len(),
        2,
        "consume one event and publish both children"
    );
    assert_eq!(machine.next_sequence(entity(100)), 1);
    assert_eq!(
        machine.next_sequence(entity(1)),
        2,
        "both child keys mint from executing target's origin"
    );
    let next = machine.next().unwrap().0;
    assert_eq!(
        (next.t, next.round, next.phase, next.oseq),
        (Tick::new(10), 1, Phase::Movement, 1)
    );
    assert_eq!(next.origin, entity(1));
    assert_eq!(read_integer(machine.record(entity(1)).unwrap()), 13);
    assert_eq!(read_integer(machine.record(entity(2)).unwrap()), 24);
    assert_eq!(
        machine.observations(),
        &[CommittedOutput {
            source: executing,
            body: integer(13)
        }]
    );
    assert_eq!(
        machine.usage(),
        &[CommittedOutput {
            source: executing,
            body: integer(3)
        }]
    );
    assert_ne!(
        machine.trace(),
        trace_before,
        "committed event must advance the event trace"
    );
}

#[test]
fn first_event_child_uses_executing_key_not_previous_frontier() {
    let mut machine = machine();
    add_event(
        &mut machine,
        request(9, Phase::Observe, 2, FixtureEvent::Marker { tag: 1 }),
    );
    add_event(&mut machine, request(10, Phase::Grant, 1, increment(1)));
    noop(&mut machine).unwrap();
    assert_eq!(machine.frontier().last().unwrap().t, Tick::new(9));
    let parent = machine
        .dispatch(
            |view, transaction| {
                transaction.schedule(request(
                    view.key().t.get(),
                    Phase::Movement,
                    2,
                    increment(1),
                ));
                Ok(())
            },
            |_, _| Ok(()),
        )
        .unwrap()
        .unwrap();
    let child = machine.next().unwrap().0;
    assert_eq!(
        (child.t, child.round, child.phase),
        (Tick::new(10), 1, Phase::Movement),
        "FX-KERN-6: old frontier at tick 9 must not admit a round-zero child before its tick-10 parent"
    );
    assert!(child > parent);
}

#[test]
fn external_action_waits_for_pending_observe_in_committed_round() {
    let mut machine = machine();
    add_event(&mut machine, request(10, Phase::Decision, 1, increment(0)));
    let observation = add_event(
        &mut machine,
        request(10, Phase::Observe, 2, FixtureEvent::Marker { tag: 1 }),
    );
    noop(&mut machine).unwrap();
    let action = machine
        .enqueue(
            machine.frontier(),
            entity(200),
            vec![request(10, Phase::Grant, 1, increment(1))],
        )
        .unwrap()[0];
    assert_eq!(action.round, 1);
    assert_eq!(
        machine.next().map(|(key, _)| key),
        Some(observation),
        "FX-KERN-1: existing Observe(t,0) precedes external Grant(t,1)"
    );
    assert_eq!(noop(&mut machine).unwrap(), Some(observation));
    assert_eq!(noop(&mut machine).unwrap(), Some(action));
}

#[test]
fn external_batch_is_atomic_and_checks_boundary() {
    let mut machine = machine();
    add_event(&mut machine, request(10, Phase::Movement, 1, increment(1)));
    let stale = machine.frontier();
    noop(&mut machine).unwrap();
    let before = state_bytes(&machine);
    assert_eq!(
        machine.enqueue(
            stale,
            entity(200),
            vec![request(20, Phase::Grant, 2, increment(1))]
        ),
        Err(KernelFault::StaleBoundary)
    );
    assert_eq!(state_bytes(&machine), before);
    let result = machine.enqueue(
        machine.frontier(),
        entity(200),
        vec![
            request(12, Phase::Grant, 2, increment(1)),
            request(9, Phase::Movement, 1, increment(1)),
        ],
    );
    assert!(matches!(result, Err(KernelFault::BackwardInsertion { .. })));
    assert_eq!(
        state_bytes(&machine),
        before,
        "a bad batch member cannot publish earlier members"
    );
    assert_eq!(machine.next_sequence(entity(200)), 0);
    assert!(
        machine
            .enqueue(machine.frontier(), entity(200), vec![])
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        state_bytes(&machine),
        before,
        "empty batch must not mint an unused origin"
    );
}

#[test]
fn undeclared_same_tick_child_rolls_back_but_future_child_is_allowed() {
    let mut machine = machine_with(config_with(FrontierLimits::DEFAULT, &[(0, 0)]));
    add_event(&mut machine, request(10, Phase::Movement, 1, increment(1)));
    let before = state_bytes(&machine);
    let result = machine.dispatch(
        |_, transaction| {
            transaction.write(entity(1), integer(99));
            transaction.observe(integer(99));
            transaction.schedule(request(
                10,
                Phase::Observe,
                2,
                FixtureEvent::Marker { tag: 1 },
            ));
            Ok(())
        },
        |_, _| Ok(()),
    );
    assert_eq!(
        result,
        Err(KernelFault::ZeroTimeCycle {
            tick: Tick::new(10)
        })
    );
    assert_eq!(
        state_bytes(&machine),
        before,
        "undeclared 0→1 same-tick edge must not publish a write"
    );
    machine
        .dispatch(
            |_, transaction| {
                transaction.schedule(request(
                    11,
                    Phase::Observe,
                    2,
                    FixtureEvent::Marker { tag: 1 },
                ));
                Ok(())
            },
            |_, _| Ok(()),
        )
        .unwrap();
    assert_eq!(
        machine.next().unwrap().0.t,
        Tick::new(11),
        "same-tick declaration does not ban future events"
    );
}

#[test]
fn round_limit_runs_last_allowed_round_and_refuses_next_event_intact() {
    let config = config_with(
        FrontierLimits {
            r_max: 2,
            e_max: 10,
        },
        &[(0, 0)],
    );
    let mut machine = machine_with(config.clone());
    add_event(&mut machine, request(10, Phase::Movement, 1, increment(1)));
    for expected_round in 0..=2 {
        machine
            .dispatch(
                |view, transaction| {
                    let old = read_integer(view.record(entity(1)).unwrap());
                    transaction.write(entity(1), integer(old + 1));
                    transaction.schedule(request(10, Phase::Movement, 1, increment(1)));
                    Ok(())
                },
                |_, _| Ok(()),
            )
            .unwrap();
        assert_eq!(machine.frontier().last().unwrap().round, expected_round);
    }
    assert_eq!(
        read_integer(machine.record(entity(1)).unwrap()),
        13,
        "the last permitted round really committed"
    );
    assert_eq!(machine.next().unwrap().0.round, 3);
    let before = machine.checkpoint();
    let prepared = Cell::new(false);
    assert_eq!(
        machine.dispatch(
            |_, _| {
                prepared.set(true);
                Ok(())
            },
            |_, _| Ok(())
        ),
        Err(KernelFault::ZeroTimeCycle {
            tick: Tick::new(10)
        })
    );
    assert!(
        !prepared.get(),
        "event beyond the cap cannot invoke its handler"
    );
    assert_eq!(
        machine.checkpoint(),
        before,
        "cap failure preserves pending event and committed prefix"
    );
    let mut restored =
        Scheduler::<FixtureEvent>::restore(config, before.bytes(), before.digest()).unwrap();
    assert_eq!(
        noop(&mut restored),
        Err(KernelFault::ZeroTimeCycle {
            tick: Tick::new(10)
        }),
        "restore must preserve the same refusal point"
    );
    assert_eq!(restored.checkpoint(), before);
}

#[test]
fn event_limit_preflights_before_callbacks_and_resets_for_next_tick() {
    let config = config_with(
        FrontierLimits {
            r_max: 64,
            e_max: 1,
        },
        &[(0, 0)],
    );
    let mut machine = machine_with(config.clone());
    add_event(&mut machine, request(10, Phase::Movement, 1, increment(1)));
    add_event(&mut machine, request(10, Phase::Grant, 2, increment(1)));
    noop(&mut machine).unwrap();
    let before = state_bytes(&machine);
    assert_eq!(
        machine.dispatch(
            |_, _| panic!("event cap must run before prepare"),
            |_, _| panic!("event cap must run before validation")
        ),
        Err(KernelFault::ZeroTimeCycle {
            tick: Tick::new(10)
        })
    );
    assert_eq!(state_bytes(&machine), before);

    let mut later = machine_with(config);
    add_event(&mut later, request(10, Phase::Movement, 1, increment(1)));
    add_event(&mut later, request(11, Phase::Movement, 2, increment(1)));
    noop(&mut later).unwrap();
    noop(&mut later).unwrap();
    assert_eq!(later.frontier().events_this_tick(), 1);
    assert_eq!(later.frontier().last().unwrap().t, Tick::new(11));
}

#[test]
fn dispatch_consumes_events_in_release_builds_and_empty_dispatch_has_no_callbacks() {
    let mut machine = machine();
    let first = add_event(&mut machine, request(1, Phase::Movement, 1, increment(1)));
    let second = add_event(&mut machine, request(2, Phase::Movement, 2, increment(1)));
    assert_eq!(noop(&mut machine).unwrap(), Some(first));
    assert_eq!(
        machine.pending_len(),
        1,
        "pop must not be hidden inside debug_assert"
    );
    assert_eq!(noop(&mut machine).unwrap(), Some(second));
    assert_eq!(machine.pending_len(), 0);
    let before = state_bytes(&machine);
    assert_eq!(
        machine
            .dispatch(
                |_, _| panic!("no event to prepare"),
                |_, _| panic!("no event to validate")
            )
            .unwrap(),
        None
    );
    assert_eq!(state_bytes(&machine), before);
}

#[test]
fn configuration_identity_pins_limits_epoch_binding_and_edges() {
    let original = config();
    let reordered = config_with(FrontierLimits::DEFAULT, &[(1, 1), (1, 0), (0, 1), (0, 0)]);
    assert_eq!(
        original.identity(),
        reordered.identity(),
        "edge input order is not semantic identity"
    );
    let changed = [
        config_with(
            FrontierLimits {
                r_max: 63,
                e_max: 1 << 20,
            },
            &[(0, 0), (0, 1), (1, 0), (1, 1)],
        ),
        config_with(
            FrontierLimits {
                r_max: 64,
                e_max: 42,
            },
            &[(0, 0), (0, 1), (1, 0), (1, 1)],
        ),
        config_with(FrontierLimits::DEFAULT, &[(0, 0)]),
        SchedulerConfig::new(
            ContentHash::hash(b"different adapter"),
            original.epoch(),
            original.limits(),
            [(0, 0), (0, 1), (1, 0), (1, 1)],
        )
        .unwrap(),
        SchedulerConfig::new(
            ContentHash::hash(b"synthetic integer adapter/v1"),
            ScenarioEpoch::new(
                UtcMillis::new(1_001),
                Digest::hash(b"synthetic calendar/v1"),
            ),
            original.limits(),
            [(0, 0), (0, 1), (1, 0), (1, 1)],
        )
        .unwrap(),
    ];
    let machine = machine_with(original.clone());
    let checkpoint = machine.checkpoint();
    let empty_restored = Scheduler::<FixtureEvent>::restore(
        original.clone(),
        checkpoint.bytes(),
        checkpoint.digest(),
    )
    .unwrap();
    assert_eq!(
        empty_restored.checkpoint(),
        checkpoint,
        "empty frontier and its initial trace are restorable"
    );
    for candidate in changed {
        assert_ne!(original.identity(), candidate.identity());
        assert!(
            Scheduler::<FixtureEvent>::restore(candidate, checkpoint.bytes(), checkpoint.digest())
                .is_err(),
            "foreign replay inputs must not reinterpret a checkpoint"
        );
    }
    assert!(
        SchedulerConfig::new(
            ContentHash::hash(b"binding"),
            original.epoch(),
            original.limits(),
            [(0, 0), (0, 0)]
        )
        .is_err()
    );
    assert!(
        SchedulerConfig::new(
            ContentHash::hash(b"binding"),
            original.epoch(),
            original.limits(),
            [(0, 10)]
        )
        .is_err()
    );
    assert!(
        Scheduler::<FixtureEvent>::new(
            original,
            [(entity(1), integer(1)), (entity(1), integer(2))]
        )
        .is_err(),
        "duplicate initial records cannot silently overwrite one another"
    );
}

#[test]
fn checkpoint_ignores_record_order_heap_shape_and_arena_slots() {
    let mut left = machine();
    let mut right = Scheduler::<FixtureEvent>::new(
        config(),
        [(entity(2), integer(20)), (entity(1), integer(10))],
    )
    .unwrap();
    let a = request(20, Phase::Movement, 1, increment(3));
    let b = request(10, Phase::Observe, 2, FixtureEvent::Marker { tag: 77 });
    left.enqueue(left.frontier(), entity(100), vec![a.clone()])
        .unwrap();
    left.enqueue(left.frontier(), entity(200), vec![b.clone()])
        .unwrap();
    right
        .enqueue(right.frontier(), entity(200), vec![b])
        .unwrap();
    right
        .enqueue(right.frontier(), entity(100), vec![a])
        .unwrap();
    assert_eq!(
        left.checkpoint(),
        right.checkpoint(),
        "same pending events receive different arena slots but one semantic checkpoint"
    );
    assert_eq!(left.next(), right.next());
    let checkpoint = left.checkpoint();
    let restored =
        Scheduler::<FixtureEvent>::restore(config(), checkpoint.bytes(), checkpoint.digest())
            .unwrap();
    assert_eq!(
        restored.checkpoint(),
        checkpoint,
        "initialized pending work restores before the first commit"
    );
}

#[test]
fn restore_continuation_replays_records_trace_outputs_and_origin_sequences() {
    let mut uninterrupted = machine();
    // Insert the later event first so the first checkpoint has noncanonical arena order.
    add_event(
        &mut uninterrupted,
        request(7, Phase::Movement, 2, increment(5)),
    );
    add_event(
        &mut uninterrupted,
        request(
            5,
            Phase::Movement,
            1,
            FixtureEvent::Increment {
                delta: 3,
                followup: true,
            },
        ),
    );
    fixture_step(&mut uninterrupted).unwrap();
    let checkpoint = uninterrupted.checkpoint();
    let mut restored =
        Scheduler::<FixtureEvent>::restore(config(), checkpoint.bytes(), checkpoint.digest())
            .unwrap();
    assert_eq!(
        restored.checkpoint(),
        checkpoint,
        "restore must not encode freshly assigned arena slots"
    );
    while uninterrupted.next().is_some() {
        assert_eq!(
            fixture_step(&mut uninterrupted).unwrap(),
            fixture_step(&mut restored).unwrap()
        );
        assert_eq!(
            uninterrupted.checkpoint(),
            restored.checkpoint(),
            "each continuation boundary must agree, including required outputs"
        );
    }
    assert!(restored.next().is_none());
    assert_eq!(read_integer(restored.record(entity(1)).unwrap()), 13);
    assert_eq!(read_integer(restored.record(entity(2)).unwrap()), 25);
    assert_eq!(restored.observations().len(), 3);
    assert_eq!(restored.usage().len(), 2);
    assert_eq!(restored.trace(), uninterrupted.trace());
    assert_eq!(restored.next_sequence(entity(1)), 1);

    let request = request(8, Phase::Movement, 1, increment(2));
    let a = uninterrupted
        .enqueue(uninterrupted.frontier(), entity(1), vec![request.clone()])
        .unwrap();
    let b = restored
        .enqueue(restored.frontier(), entity(1), vec![request])
        .unwrap();
    assert_eq!(
        a, b,
        "minting must continue from restored counters, not restart at zero"
    );
    assert_eq!(a[0].oseq, 1);
}

fn unique_offset(bytes: &[u8], needle: &[u8]) -> usize {
    let offsets: Vec<_> = bytes
        .windows(needle.len())
        .enumerate()
        .filter_map(|(index, window)| (window == needle).then_some(index))
        .collect();
    assert_eq!(
        offsets.len(),
        1,
        "mutation must target exactly one known field"
    );
    offsets[0]
}

fn assert_invalid_checkpoint(config: SchedulerConfig, bytes: &[u8], context: &str) {
    assert!(
        Scheduler::<FixtureEvent>::restore(config, bytes, ContentHash::hash(bytes)).is_err(),
        "semantic decoder must refuse {context} even with a matching content digest"
    );
}

fn rewrite_event_key(
    bytes: &mut [u8],
    old: EventKey,
    replacement: EventKey,
    expected_copies: usize,
) {
    let needle = old.to_bytes();
    let offsets: Vec<_> = bytes
        .windows(needle.len())
        .enumerate()
        .filter_map(|(index, window)| (window == needle.as_slice()).then_some(index))
        .collect();
    assert_eq!(
        offsets.len(),
        expected_copies,
        "mutation must change every known copy of one event key"
    );
    for offset in offsets {
        bytes[offset..offset + needle.len()].copy_from_slice(&replacement.to_bytes());
    }
}

#[test]
fn restore_rejects_all_truncations_trailing_bytes_and_wrong_digest() {
    let mut machine = machine();
    add_event(&mut machine, request(10, Phase::Movement, 1, increment(3)));
    let checkpoint = machine.checkpoint();
    for length in 0..checkpoint.bytes().len() {
        assert_invalid_checkpoint(
            config(),
            &checkpoint.bytes()[..length],
            "truncated checkpoint",
        );
    }
    let mut trailing = checkpoint.bytes().to_vec();
    trailing.push(0);
    assert_invalid_checkpoint(config(), &trailing, "trailing byte");
    let mut corrupt = checkpoint.bytes().to_vec();
    let last = corrupt.len() - 1;
    corrupt[last] ^= 1;
    assert!(
        Scheduler::<FixtureEvent>::restore(config(), &corrupt, checkpoint.digest()).is_err(),
        "external digest binding detects changed bytes"
    );
    assert_eq!(
        machine.checkpoint(),
        checkpoint,
        "decoding failures cannot mutate the source machine"
    );
}

#[test]
fn restore_rejects_duplicate_origin_sequence_counter_rewind_and_bad_payload() {
    let mut machine = machine();
    let first = add_event(&mut machine, request(10, Phase::Movement, 1, increment(3)));
    let marker = FixtureEvent::Marker { tag: 0x9abc_def0 };
    let second = add_event(&mut machine, request(20, Phase::Observe, 2, marker));
    let checkpoint = machine.checkpoint();

    let mut duplicate = checkpoint.bytes().to_vec();
    let offset = unique_offset(&duplicate, &second.to_bytes());
    duplicate[offset + 27..offset + 35].copy_from_slice(&first.oseq.to_be_bytes());
    assert_invalid_checkpoint(
        config(),
        &duplicate,
        "same origin sequence under a different event key",
    );

    let mut rewound = checkpoint.bytes().to_vec();
    let mut counter = entity(100).to_bytes().to_vec();
    counter.extend_from_slice(&2_u64.to_be_bytes());
    let offset = unique_offset(&rewound, &counter);
    rewound[offset + 8..offset + 16].copy_from_slice(&1_u64.to_be_bytes());
    assert_invalid_checkpoint(
        config(),
        &rewound,
        "counter which would reuse a pending sequence",
    );

    let mut payload = checkpoint.bytes().to_vec();
    let offset = unique_offset(&payload, &marker.encode());
    payload[offset] = 99;
    assert_invalid_checkpoint(config(), &payload, "invalid typed event payload");
}

#[test]
fn restore_rejects_pending_event_behind_committed_frontier() {
    let mut machine = machine();
    add_event(&mut machine, request(10, Phase::Movement, 1, increment(3)));
    let future = add_event(
        &mut machine,
        request(20, Phase::Observe, 2, FixtureEvent::Marker { tag: 77 }),
    );
    noop(&mut machine).unwrap();
    let mut bytes = state_bytes(&machine);
    let offset = unique_offset(&bytes, &future.to_bytes());
    bytes[offset..offset + 8].copy_from_slice(&9_i64.to_be_bytes());
    assert_invalid_checkpoint(
        config(),
        &bytes,
        "pending event moved behind the committed frontier",
    );
}

#[test]
fn restore_rejects_nonzero_round_at_a_future_tick() {
    let mut machine = machine();
    add_event(&mut machine, request(10, Phase::Movement, 1, increment(1)));
    let future = add_event(&mut machine, request(20, Phase::Movement, 2, increment(1)));
    noop(&mut machine).unwrap();
    let mut bytes = state_bytes(&machine);
    let mut impossible = future;
    impossible.round = 1;
    rewrite_event_key(&mut bytes, future, impossible, 1);
    assert_invalid_checkpoint(
        config(),
        &bytes,
        "future-tick event whose round did not reset to zero",
    );
}

#[test]
fn restore_rejects_previous_tick_output_round_above_limit() {
    let config = config_with(FrontierLimits { r_max: 1, e_max: 5 }, &[(0, 0)]);
    let mut machine = machine_with(config.clone());
    let earlier = add_event(&mut machine, request(10, Phase::Movement, 1, increment(1)));
    add_event(&mut machine, request(20, Phase::Movement, 2, increment(1)));
    fixture_step(&mut machine).unwrap();
    fixture_step(&mut machine).unwrap();
    let mut bytes = state_bytes(&machine);
    let mut impossible = earlier;
    impossible.round = 2;
    // Both observation and usage must agree on the mutation, so duplicate
    // identity detection alone cannot catch this impossible committed round.
    rewrite_event_key(&mut bytes, earlier, impossible, 2);
    assert_invalid_checkpoint(
        config,
        &bytes,
        "previous-tick output beyond the committed round limit",
    );
}

#[test]
fn restore_rejects_frontier_count_below_known_commits_including_last() {
    let mut machine = machine();
    add_event(&mut machine, request(10, Phase::Movement, 1, increment(1)));
    let last = add_event(&mut machine, request(10, Phase::Grant, 2, increment(1)));
    fixture_step(&mut machine).unwrap();
    noop(&mut machine).unwrap(); // The last event emits nothing; it must still be counted.
    assert_eq!(machine.frontier().events_this_tick(), 2);
    let mut bytes = state_bytes(&machine);
    // The first copy of last is the frontier key, followed by u16 round, u32 count.
    let offset = bytes
        .windows(35)
        .position(|window| window == last.to_bytes().as_slice())
        .unwrap();
    bytes[offset + 37..offset + 41].copy_from_slice(&1_u32.to_be_bytes());
    assert_invalid_checkpoint(
        config(),
        &bytes,
        "frontier count below output-source and last-event identities",
    );
}

#[test]
fn restore_rejects_previous_tick_with_too_many_distinct_committed_events() {
    let config = config_with(
        FrontierLimits {
            r_max: 64,
            e_max: 2,
        },
        &[(0, 0)],
    );
    let mut machine = machine_with(config.clone());
    let earlier = add_event(&mut machine, request(9, Phase::Movement, 1, increment(1)));
    add_event(&mut machine, request(10, Phase::Movement, 1, increment(1)));
    add_event(&mut machine, request(10, Phase::Grant, 2, increment(1)));
    add_event(&mut machine, request(11, Phase::Movement, 1, increment(1)));
    for _ in 0..4 {
        fixture_step(&mut machine).unwrap();
    }
    let mut bytes = state_bytes(&machine);
    let mut impossible = earlier;
    impossible.t = Tick::new(10);
    rewrite_event_key(&mut bytes, earlier, impossible, 2);
    assert_invalid_checkpoint(
        config,
        &bytes,
        "three distinct output events in an earlier tick with event cap two",
    );
}

#[test]
fn restore_rejects_frontier_count_below_round_reachability() {
    let mut machine = machine();
    add_event(&mut machine, request(10, Phase::Movement, 1, increment(1)));
    // Three rounds commit without emitting any output. Output-key counting
    // alone therefore cannot establish the minimum event count of three.
    for _ in 0..2 {
        machine
            .dispatch(
                |_, transaction| {
                    transaction.schedule(request(10, Phase::Movement, 1, increment(1)));
                    Ok(())
                },
                |_, _| Ok(()),
            )
            .unwrap();
    }
    let last = noop(&mut machine).unwrap().unwrap();
    assert_eq!(last.round, 2);
    let mut bytes = state_bytes(&machine);
    let offset = unique_offset(&bytes, &last.to_bytes());
    bytes[offset + 37..offset + 41].copy_from_slice(&2_u32.to_be_bytes());
    assert_invalid_checkpoint(
        config(),
        &bytes,
        "round two reached with only two committed events",
    );
}

#[test]
fn restore_rejects_frontier_count_above_all_minted_minus_pending_events() {
    let mut machine = machine();
    let last = add_event(&mut machine, request(10, Phase::Movement, 1, increment(1)));
    add_event(&mut machine, request(20, Phase::Movement, 2, increment(1)));
    noop(&mut machine).unwrap();
    assert_eq!(machine.next_sequence(entity(100)), 2);
    assert_eq!(machine.pending_len(), 1);
    let mut bytes = state_bytes(&machine);
    let offset = unique_offset(&bytes, &last.to_bytes());
    bytes[offset + 37..offset + 41].copy_from_slice(&2_u32.to_be_bytes());
    assert_invalid_checkpoint(
        config(),
        &bytes,
        "two committed events when two were minted and one remains pending",
    );
}

#[test]
fn custom_registry_entity_keys_cannot_create_unrestorable_scheduler_state() {
    let registry = EntityKindRegistry::from_toml(
        "schema_version = 1\n[[kind]]\ncode = 250\nname = \"FixtureForeign\"\nowner_section = \"test\"\n",
    ).unwrap();
    let foreign = EntityKey::new_checked(registry.kind(250).unwrap(), 1).unwrap();
    assert!(
        Scheduler::<FixtureEvent>::new(config(), [(foreign, integer(1))]).is_err(),
        "typed keys from a custom registry must still match the scheduler's pinned key vocabulary"
    );
    let mut machine = machine();
    let before = state_bytes(&machine);
    assert!(
        machine
            .enqueue(
                machine.frontier(),
                foreign,
                vec![request(10, Phase::Movement, 1, increment(1))]
            )
            .is_err()
    );
    assert_eq!(state_bytes(&machine), before);
    let mut foreign_target = request(10, Phase::Movement, 1, increment(1));
    foreign_target.target = foreign;
    assert!(
        machine
            .enqueue(machine.frontier(), entity(100), vec![foreign_target])
            .is_err()
    );
    assert_eq!(state_bytes(&machine), before);

    add_event(&mut machine, request(10, Phase::Movement, 1, increment(1)));
    let before = state_bytes(&machine);
    assert!(
        machine
            .dispatch(
                |_, transaction| {
                    transaction.write(entity(1), integer(11));
                    transaction.write(foreign, integer(1));
                    transaction.observe(integer(11));
                    Ok(())
                },
                |_, _| Ok(())
            )
            .is_err()
    );
    assert_eq!(
        state_bytes(&machine),
        before,
        "foreign record write cannot partially commit"
    );
    assert!(
        machine
            .dispatch(
                |_, transaction| {
                    let mut child = request(11, Phase::Movement, 2, increment(1));
                    child.target = foreign;
                    transaction.schedule(child);
                    Ok(())
                },
                |_, _| Ok(())
            )
            .is_err()
    );
    assert_eq!(
        state_bytes(&machine),
        before,
        "foreign child target cannot be published"
    );
}

#[test]
fn origin_overflow_in_second_batch_member_preserves_first_and_counter() {
    let mut machine = machine();
    add_event(&mut machine, request(10, Phase::Movement, 1, increment(1)));
    noop(&mut machine).unwrap();
    // A structurally valid, explicitly synthetic boundary near u64 exhaustion.
    // This avoids executing 2^64 events merely to exercise overflow handling.
    let mut bytes = state_bytes(&machine);
    let mut counter = entity(100).to_bytes().to_vec();
    counter.extend_from_slice(&1_u64.to_be_bytes());
    let offset = unique_offset(&bytes, &counter);
    bytes[offset + 8..offset + 16].copy_from_slice(&(u64::MAX - 1).to_be_bytes());
    let mut restored =
        Scheduler::<FixtureEvent>::restore(config(), &bytes, ContentHash::hash(&bytes)).unwrap();
    let before = restored.checkpoint();
    let result = restored.enqueue(
        restored.frontier(),
        entity(100),
        vec![
            request(11, Phase::Movement, 1, increment(1)),
            request(12, Phase::Movement, 2, increment(1)),
        ],
    );
    assert!(
        matches!(result, Err(KernelFault::Overflow { .. })),
        "second staged sequence must refuse overflow"
    );
    assert_eq!(
        restored.checkpoint(),
        before,
        "first batch member must not publish when the second overflows"
    );
    assert_eq!(restored.next_sequence(entity(100)), u64::MAX - 1);
    assert_eq!(restored.pending_len(), 0);
}

#[test]
fn restore_rejects_noncanonical_payload_alias_even_when_adapter_decodes_it() {
    #[derive(Clone, Debug)]
    struct AliasFixture;
    impl Payload for AliasFixture {
        fn kind(&self) -> u8 {
            1
        }
        fn encode(&self) -> Vec<u8> {
            vec![1, 0xfa, 0xce, 0x47, 0x12]
        }
        fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
            if bytes.len() == 5
                && (bytes[0] == 1 || bytes[0] == 2)
                && bytes[1..] == [0xfa, 0xce, 0x47, 0x12]
            {
                Ok(Self)
            } else {
                Err(KernelFault::InvalidSnapshot("invalid alias fixture"))
            }
        }
    }
    let mut machine = Scheduler::<AliasFixture>::new(config(), []).unwrap();
    machine
        .enqueue(
            machine.frontier(),
            entity(100),
            vec![Request {
                at: Tick::new(10),
                phase: Phase::Observe,
                target: entity(1),
                payload: AliasFixture,
            }],
        )
        .unwrap();
    let mut bytes = machine.checkpoint().bytes().to_vec();
    let offset = unique_offset(&bytes, &AliasFixture.encode());
    bytes[offset] = 2;
    assert!(
        Scheduler::<AliasFixture>::restore(config(), &bytes, ContentHash::hash(&bytes)).is_err(),
        "decode success is insufficient: restore must also require exact re-encoding"
    );
}
