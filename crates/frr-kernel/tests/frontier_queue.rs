//! BD-0105 causality and independent queue-oracle regression cases.

use frr_core::key::{EntityKey, EntityKindRegistry, EventKey, Phase};
use frr_core::time::{ScenarioEpoch, Tick, UtcMillis};
use frr_core::{ContentHash, Digest};
use frr_kernel::fault::KernelFault;
use frr_kernel::frontier::{
    ExternalRequest, Frontier, FrontierLimits, OriginCounter, assign_child, assign_external,
    check_dispatch,
};
use frr_kernel::queue::EventQueue;
use frr_kernel::scheduler::{Payload, Request, Scheduler, SchedulerConfig};
use std::collections::BTreeMap;

fn entity(serial: u64) -> EntityKey {
    let kinds = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(kinds.kind(2).unwrap(), serial).unwrap()
}

fn key(t: i64, round: u16, phase: Phase, target: u64, origin: u64, oseq: u64) -> EventKey {
    EventKey {
        t: Tick::new(t),
        round,
        phase,
        target: entity(target),
        origin: entity(origin),
        oseq,
    }
}

fn boundary(last: EventKey) -> Frontier {
    Frontier::from_parts(Some(last), last.round, 1).unwrap()
}

// A child of kind 1 is allowed at this tick. The config also lists 0 -> 2,
// which must not widen the handler's own declaration.
#[derive(Clone)]
struct Pulse(u8);

impl Payload for Pulse {
    const SAME_TICK: &'static [u8] = &[1];

    fn kind(&self) -> u8 {
        self.0
    }

    fn encode(&self) -> Vec<u8> {
        vec![self.0]
    }

    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        match bytes {
            [kind @ 0..=2] => Ok(Self(*kind)),
            _ => Err(KernelFault::InvalidSnapshot("pulse")),
        }
    }
}

fn pulse(t: i64, phase: Phase, target: u64, kind: u8) -> Request<Pulse> {
    Request {
        at: Tick::new(t),
        phase,
        target: entity(target),
        payload: Pulse(kind),
    }
}

fn crossing_tick() -> Scheduler<Pulse> {
    let config = SchedulerConfig::new(
        ContentHash::hash(b"FX-KERN-6/v1"),
        ScenarioEpoch::new(UtcMillis::new(0), Digest::hash(b"fixture calendar")),
        FrontierLimits::DEFAULT,
        [(0, 1), (0, 2)],
    )
    .unwrap();
    let mut world = Scheduler::new(config, [(entity(9), vec![8])]).unwrap();
    world
        .enqueue(
            Frontier::EMPTY,
            entity(9),
            vec![
                pulse(9, Phase::Observe, 9, 0),
                pulse(10, Phase::Grant, 9, 0),
            ],
        )
        .unwrap();
    world
        .dispatch(
            |_, txn| {
                txn.write(entity(9), vec![9]);
                txn.observe(vec![9]);
                txn.record_usage(vec![1]);
                Ok(())
            },
            |_, _| Ok(()),
        )
        .unwrap();
    assert_eq!(
        world.frontier(),
        boundary(key(9, 0, Phase::Observe, 9, 9, 0))
    );
    world
}

#[test]
fn kernel_fault_maps_registered_causality_codes() {
    let event = key(10, 0, Phase::Movement, 1, 1, 0);
    assert_eq!(
        KernelFault::BackwardInsertion { at: event }.refusal_code(),
        Some(522)
    );
    assert_eq!(KernelFault::StaleBoundary.refusal_code(), Some(522));
    assert_eq!(
        KernelFault::ZeroTimeCycle { tick: event.t }.refusal_code(),
        Some(523)
    );
    assert_eq!(KernelFault::Overflow { at: event }.refusal_code(), None);
    assert_eq!(
        KernelFault::InvariantBreach { po: 19, at: event }.refusal_code(),
        None
    );
    assert_eq!(
        KernelFault::DuplicateEvent {
            origin: event.origin,
            oseq: event.oseq
        }
        .refusal_code(),
        None
    );
    assert_eq!(KernelFault::CapacityExceeded.refusal_code(), None);
    assert_eq!(KernelFault::InvalidSnapshot("fixture").refusal_code(), None);
}

#[test]
fn key_order_is_lexicographic() {
    let ordered = [
        key(4, 9, Phase::Observe, 9, 9, 9),
        key(5, 0, Phase::Decision, 9, 9, 9),
        key(5, 1, Phase::Exogenous, 9, 9, 9),
        key(5, 1, Phase::Grant, 2, 2, 2),
        key(5, 1, Phase::Grant, 3, 1, 1),
        key(5, 1, Phase::Grant, 3, 2, 0),
        key(5, 1, Phase::Grant, 3, 2, 1),
        key(5, 1, Phase::Yard, 1, 1, 1),
    ];
    for pair in ordered.windows(2) {
        assert!(
            pair[0] < pair[1],
            "event order must use tick, round, phase, target, origin, sequence: {pair:?}"
        );
    }
    let phases = [
        Phase::Exogenous,
        Phase::InfraChange,
        Phase::Release,
        Phase::Movement,
        Phase::Grant,
        Phase::Yard,
        Phase::Crew,
        Phase::Decision,
        Phase::Observe,
    ];
    for (index, phase) in phases.into_iter().enumerate() {
        assert_eq!(
            u8::from(phase) as usize,
            index,
            "phase declaration index is authoritative"
        );
    }
}

#[test]
fn child_future_tick() {
    let executing = key(10, 7, Phase::Movement, 9, 9, 1);
    let mut origin = OriginCounter::new(entity(9));
    let child = assign_child(
        &executing,
        Tick::new(12),
        Phase::Grant,
        entity(2),
        &mut origin,
    )
    .unwrap();
    assert_eq!(
        child,
        key(12, 0, Phase::Grant, 2, 9, 0),
        "future tick starts at round zero"
    );
    assert_eq!(origin.next(), 1);
}

#[test]
fn child_later_phase_same_round() {
    let executing = key(10, 4, Phase::Movement, 9, 9, 1);
    let mut origin = OriginCounter::new(entity(9));
    let child = assign_child(
        &executing,
        Tick::new(10),
        Phase::Grant,
        entity(2),
        &mut origin,
    )
    .unwrap();
    assert_eq!(
        child,
        key(10, 4, Phase::Grant, 2, 9, 0),
        "later phase stays in executing round"
    );
    assert!(child > executing);
}

#[test]
fn child_equal_phase_next_round() {
    let executing = key(10, 4, Phase::Movement, 9, 9, 1);
    let mut origin = OriginCounter::new(entity(9));
    let child = assign_child(
        &executing,
        Tick::new(10),
        Phase::Movement,
        entity(2),
        &mut origin,
    )
    .unwrap();
    assert_eq!(
        child,
        key(10, 5, Phase::Movement, 2, 9, 0),
        "FX-KERN-3: smaller target must not place a child before its parent"
    );
    assert!(child > executing);
}

#[test]
fn child_earlier_phase_next_round() {
    let committed = boundary(key(9, 0, Phase::Observe, 9, 9, 0));
    let executing = key(10, 0, Phase::Grant, 9, 9, 1);
    check_dispatch(&committed, &executing).unwrap();
    let mut origin = OriginCounter::new(entity(9));
    let child = assign_child(
        &executing,
        Tick::new(10),
        Phase::Movement,
        entity(2),
        &mut origin,
    )
    .unwrap();
    assert_eq!(
        child,
        key(10, 1, Phase::Movement, 2, 9, 0),
        "FX-KERN-6: score against executing event even when committed frontier is at previous tick"
    );
    assert!(child > executing);

    // Exercise the call site too. Testing assign_child alone cannot tell
    // whether the dispatcher passed last or the event now executing.
    let mut world = crossing_tick();
    let parent = world
        .dispatch(
            |view, txn| {
                assert_eq!(view.key(), executing);
                txn.schedule(pulse(10, Phase::Movement, 2, 1));
                Ok(())
            },
            |_, _| Ok(()),
        )
        .unwrap();
    assert_eq!(parent, Some(executing));
    assert_eq!(
        world.next().unwrap().0,
        key(10, 1, Phase::Movement, 2, 9, 2)
    );
    eprintln!("FX-KERN-6 last tick 9, executing Grant at 10, Movement entered round 1");
}

#[test]
fn txn_refused_leaves_no_write() {
    let mut world = crossing_tick();
    let before = world.checkpoint();
    let trace = world.trace();
    for (at, kind, code) in [(8, 1, 522), (10, 2, 523)] {
        let fault = world
            .dispatch(
                |_, txn| {
                    txn.write(entity(9), vec![10]);
                    txn.observe(vec![10]);
                    txn.record_usage(vec![2]);
                    txn.schedule(pulse(12, Phase::Movement, 2, 1));
                    txn.schedule(pulse(at, Phase::Observe, 2, kind));
                    Ok(())
                },
                |_, _| panic!("structural preflight must reject the second child"),
            )
            .unwrap_err();
        assert_eq!(fault.refusal_code(), Some(code));
        assert_eq!(world.checkpoint(), before);
        assert_eq!(world.trace(), trace);
        assert_eq!(world.next().unwrap().0, key(10, 0, Phase::Grant, 9, 9, 1));
        assert_eq!(world.next_sequence(entity(9)), 2);
        assert_eq!(world.observations()[0].body, [9]);
        assert_eq!(world.usage()[0].body, [1]);
        eprintln!("RC-{code} preserved committed tick 9, prior outputs and full checkpoint");
    }
}

#[test]
fn txn_commits_all_parts_together() {
    let mut world = crossing_tick();
    let parent = world.next().unwrap().0;
    let committed = world
        .dispatch(
            |_, txn| {
                txn.write(entity(9), vec![10]);
                txn.observe(vec![10]);
                txn.record_usage(vec![2]);
                // Outside the handler's same-tick set but legal on a future tick.
                txn.schedule(pulse(11, Phase::Movement, 2, 2));
                Ok(())
            },
            |view, txn| {
                assert_eq!(view.key(), txn.executing());
                assert_eq!(view.record(entity(9)), Some(&[9][..]));
                assert_eq!(txn.writes().collect::<Vec<_>>(), [(entity(9), &[10][..])]);
                assert_eq!(txn.observations(), [vec![10]]);
                assert_eq!(txn.usage(), [vec![2]]);
                assert_eq!(txn.scheduled().len(), 1);
                Ok(())
            },
        )
        .unwrap();
    assert_eq!(committed, Some(parent));
    assert_eq!(world.frontier().last(), committed);
    assert_eq!(world.pending_len(), 1);
    assert_eq!(
        world.next().unwrap().0,
        key(11, 0, Phase::Movement, 2, 9, 2)
    );
    assert_eq!(world.next_sequence(entity(9)), 3);
    assert_eq!(world.record(entity(9)), Some(&[10][..]));
    assert_eq!(world.usage().len(), 2);
    assert_eq!(world.observations().len(), 2);
    assert_eq!(world.usage()[1].source, parent);
    assert_eq!(world.observations()[1].source, parent);
    assert_eq!(world.usage()[1].body, [2]);
    assert_eq!(world.observations()[1].body, [10]);
    eprintln!("tick 10 committed record, usage, observation, frontier and future child together");
}

#[test]
fn child_backward_refused_without_sequence_consumption() {
    let executing = key(10, 0, Phase::Movement, 9, 9, 1);
    let mut origin = OriginCounter::from_next(entity(9), 18);
    let before = origin;
    assert!(
        matches!(
            assign_child(
                &executing,
                Tick::new(9),
                Phase::Grant,
                entity(2),
                &mut origin
            ),
            Err(KernelFault::BackwardInsertion { .. })
        ),
        "earlier-tick child is an integrity fault"
    );
    assert_eq!(
        origin, before,
        "a refused child cannot consume an origin sequence"
    );
}

#[test]
fn external_never_current_round() {
    let committed = boundary(key(10, 4, Phase::Decision, 9, 9, 1));
    let mut origin = OriginCounter::new(entity(1));
    for phase in [
        Phase::Exogenous,
        Phase::Grant,
        Phase::Decision,
        Phase::Observe,
    ] {
        let event = assign_external(
            &committed,
            ExternalRequest {
                t: Tick::new(10),
                phase,
                target: entity(2),
            },
            &mut origin,
        )
        .unwrap();
        assert_eq!(
            event.round, 5,
            "even a later phase from an external actor enters a new round"
        );
        assert!(event > committed.last().unwrap());
    }
    let delayed = assign_external(
        &committed,
        ExternalRequest {
            t: Tick::new(13),
            phase: Phase::Grant,
            target: entity(2),
        },
        &mut origin,
    )
    .unwrap();
    assert_eq!(delayed.t, Tick::new(13));
    assert_eq!(
        delayed.round, 0,
        "organizational latency moves to a later tick at round zero"
    );
    let before = origin;
    assert!(matches!(
        assign_external(
            &committed,
            ExternalRequest {
                t: Tick::new(9),
                phase: Phase::Grant,
                target: entity(2)
            },
            &mut origin
        ),
        Err(KernelFault::BackwardInsertion { .. })
    ));
    assert_eq!(origin, before);
}

#[test]
fn dispatch_requires_strictly_greater() {
    let last = key(10, 0, Phase::Movement, 9, 9, 1);
    let committed = boundary(last);
    assert_eq!(
        check_dispatch(&committed, &last),
        Err(KernelFault::StaleBoundary),
        "same event must not dispatch twice"
    );
    assert_eq!(
        check_dispatch(&committed, &key(10, 0, Phase::Release, 9, 9, 2)),
        Err(KernelFault::StaleBoundary),
        "lower phase cannot cross committed boundary"
    );
    check_dispatch(&committed, &key(10, 1, Phase::Exogenous, 1, 1, 0)).unwrap();
}

#[test]
fn empty_frontier_has_no_reserved_tick_or_key() {
    let mut origin = OriginCounter::new(entity(0));
    let event = assign_external(
        &Frontier::EMPTY,
        ExternalRequest {
            t: Tick::new(i64::MIN),
            phase: Phase::Exogenous,
            target: entity(0),
        },
        &mut origin,
    )
    .unwrap();
    assert_eq!(event, key(i64::MIN, 0, Phase::Exogenous, 0, 0, 0));
    let mut frontier = Frontier::EMPTY;
    frontier.advance(&event, FrontierLimits::DEFAULT).unwrap();
    assert_eq!(
        frontier.last(),
        Some(event),
        "EMPTY precedes even the earliest representable tick"
    );
}

#[test]
fn oseq_monotone_per_origin_and_wider_than_u32() {
    let executing = key(10, 0, Phase::Movement, 9, 9, 1);
    let mut a = OriginCounter::from_next(entity(1), u64::from(u32::MAX));
    let mut b = OriginCounter::new(entity(2));
    let first = assign_child(&executing, Tick::new(12), Phase::Grant, entity(8), &mut a).unwrap();
    let second = assign_child(&executing, Tick::new(12), Phase::Grant, entity(8), &mut a).unwrap();
    let other = assign_child(&executing, Tick::new(12), Phase::Grant, entity(8), &mut b).unwrap();
    assert_eq!(
        second.oseq,
        1_u64 << 32,
        "sequence must not truncate at the u32 boundary"
    );
    assert_eq!(a.next(), (1_u64 << 32) + 1);
    let third = assign_child(&executing, Tick::new(12), Phase::Grant, entity(8), &mut a).unwrap();
    assert_eq!(third.oseq, (1_u64 << 32) + 1);
    assert_eq!(a.next(), (1_u64 << 32) + 2);
    eprintln!("one origin minted 2^32 + 1 without changing its neighbour");
    assert_eq!(other.oseq, 0, "another origin has an independent sequence");
    assert!(
        first < second && second < third && third < other,
        "origin identity orders before sequence"
    );
}

#[test]
fn assignment_overflow_leaves_counter_intact() {
    let executing = key(10, u16::MAX, Phase::Movement, 9, 9, 1);
    let mut origin = OriginCounter::new(entity(9));
    let before = origin;
    assert_eq!(
        assign_child(
            &executing,
            Tick::new(10),
            Phase::Movement,
            entity(2),
            &mut origin
        ),
        Err(KernelFault::ZeroTimeCycle {
            tick: Tick::new(10)
        }),
        "round overflow is refused before wrapping"
    );
    assert_eq!(origin, before);
    assert!(
        assign_child(
            &executing,
            Tick::new(10),
            Phase::Grant,
            entity(2),
            &mut origin
        )
        .is_ok(),
        "later phase does not need another round"
    );
    let committed = boundary(executing);
    let before = origin;
    assert_eq!(
        assign_external(
            &committed,
            ExternalRequest {
                t: Tick::new(10),
                phase: Phase::Observe,
                target: entity(2)
            },
            &mut origin
        ),
        Err(KernelFault::ZeroTimeCycle {
            tick: Tick::new(10)
        })
    );
    assert_eq!(origin, before);
    let future = assign_external(
        &committed,
        ExternalRequest {
            t: Tick::new(11),
            phase: Phase::Observe,
            target: entity(2),
        },
        &mut origin,
    )
    .unwrap();
    assert_eq!(
        future.round, 0,
        "future ticks remain available after round exhaustion"
    );

    let mut exhausted = OriginCounter::from_next(entity(9), u64::MAX);
    let before = exhausted;
    assert!(
        matches!(
            assign_child(
                &executing,
                Tick::new(11),
                Phase::Grant,
                entity(2),
                &mut exhausted
            ),
            Err(KernelFault::Overflow { .. })
        ),
        "sequence overflow cannot silently reuse sequence zero"
    );
    assert_eq!(exhausted, before);
}

#[test]
fn frontier_caps_are_atomic_and_reset_at_next_tick() {
    let limits = FrontierLimits { r_max: 1, e_max: 2 };
    let mut frontier = Frontier::EMPTY;
    frontier
        .advance(&key(10, 0, Phase::Movement, 1, 1, 0), limits)
        .unwrap();
    frontier
        .advance(&key(10, 1, Phase::Grant, 1, 1, 1), limits)
        .unwrap();
    assert_eq!(
        (frontier.rounds_this_tick(), frontier.events_this_tick()),
        (1, 2)
    );
    let before = frontier;
    assert_eq!(
        frontier.advance(&key(10, 1, Phase::Observe, 1, 1, 2), limits),
        Err(KernelFault::ZeroTimeCycle {
            tick: Tick::new(10)
        }),
        "third same-tick event exceeds the declared limit"
    );
    assert_eq!(frontier, before);
    frontier
        .advance(&key(11, 0, Phase::Exogenous, 1, 1, 2), limits)
        .unwrap();
    assert_eq!(
        (frontier.rounds_this_tick(), frontier.events_this_tick()),
        (0, 1),
        "new tick resets both counters"
    );
    let before = frontier;
    assert_eq!(
        frontier.advance(&key(11, 2, Phase::Exogenous, 1, 1, 3), limits),
        Err(KernelFault::ZeroTimeCycle {
            tick: Tick::new(11)
        }),
        "round cap is checked independently of event count"
    );
    assert_eq!(frontier, before);

    let mut exhausted =
        Frontier::from_parts(Some(key(10, 0, Phase::Movement, 1, 1, 0)), 0, u32::MAX).unwrap();
    let before = exhausted;
    assert_eq!(
        exhausted.advance(
            &key(10, 0, Phase::Grant, 1, 1, 1),
            FrontierLimits::REPRESENTABLE
        ),
        Err(KernelFault::ZeroTimeCycle {
            tick: Tick::new(10)
        }),
        "same-tick event count never wraps"
    );
    assert_eq!(exhausted, before);
}

#[test]
fn snapshot_frontier_rejects_inconsistent_counters() {
    assert_eq!(Frontier::from_parts(None, 0, 0).unwrap(), Frontier::EMPTY);
    assert!(
        Frontier::from_parts(None, 1, 0).is_err(),
        "empty frontier cannot carry a round"
    );
    assert!(
        Frontier::from_parts(None, 0, 1).is_err(),
        "empty frontier cannot carry committed events"
    );
    let last = key(10, 3, Phase::Movement, 1, 1, 0);
    assert!(
        Frontier::from_parts(Some(last), 3, 0).is_err(),
        "nonempty frontier must count its last event"
    );
    assert!(
        Frontier::from_parts(Some(last), 2, 4).is_err(),
        "stored round must match the key"
    );
    let restored = Frontier::from_parts(Some(last), 3, 4).unwrap();
    assert_eq!(restored.last(), Some(last));
}

#[test]
fn queue_duplicate_identity_is_not_hidden_by_different_key() {
    let event = key(10, 0, Phase::Movement, 1, 1, 4);
    let mut queue = EventQueue::new();
    queue.push(event, 10).unwrap();
    let before = queue.clone();
    let changed = key(12, 8, Phase::Observe, 19, 1, 4);
    for candidate in [event, changed] {
        assert_eq!(
            queue.push(candidate, 99),
            Err(KernelFault::DuplicateEvent {
                origin: entity(1),
                oseq: 4
            }),
            "(origin,sequence) is unique independently of tick, round, phase and target"
        );
        assert_eq!(
            queue, before,
            "duplicate refusal cannot overwrite pending payload"
        );
    }
    assert!(
        EventQueue::from_entries([(event, 10), (changed, 99)]).is_err(),
        "restore enforces the same uniqueness rule"
    );
    assert_eq!(queue.pop(), Some((event, 10)));
    assert!(!queue.contains_origin_sequence(entity(1), 4));
    assert!(queue.is_empty());
    assert_eq!(queue.pop(), None);
}

#[test]
fn no_arena_slot_in_key() {
    let entries: Vec<_> = (0..40_u64)
        .map(|seq| key(10, 0, Phase::Movement, 40 - seq, 1, seq))
        .collect();
    let mut forward = EventQueue::new();
    let mut rearranged = EventQueue::new();
    for (index, event) in entries.iter().copied().enumerate() {
        forward.push(event, index as u32).unwrap();
    }
    for (index, event) in entries.iter().copied().rev().enumerate() {
        rearranged.push(event, (index as u32 + 77) % 101).unwrap();
    }
    while let Some((event, _)) = forward.pop() {
        assert_eq!(
            rearranged.pop().map(|entry| entry.0),
            Some(event),
            "side-arena allocation and insertion history cannot affect dispatch order"
        );
    }
    assert!(rearranged.is_empty());
}

// A local deterministic test generator, never a runtime random input.
fn draw(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}

#[test]
fn queue_parity_property_over_one_thousand_seeds() {
    fn record(bytes: &mut Vec<u8>, (event, payload): (EventKey, u32)) {
        bytes.extend_from_slice(&event.to_bytes());
        bytes.extend_from_slice(&payload.to_be_bytes());
    }
    for seed in 0..1_000_u64 {
        let mut state = seed + 1;
        let mut queue = EventQueue::new();
        let mut reference = BTreeMap::new();
        let mut heap_trace = Vec::new();
        let mut oracle_trace = Vec::new();
        for sequence in 0..256_u64 {
            if draw(&mut state).is_multiple_of(3) && !reference.is_empty() {
                let got = queue.pop().unwrap();
                let expected = reference.pop_first().unwrap();
                assert_eq!(
                    got, expected,
                    "four-ary minimum disagrees with independent BTreeMap, seed={seed}, step={sequence}"
                );
                record(&mut heap_trace, got);
                record(&mut oracle_trace, expected);
            } else {
                let event = key(
                    (draw(&mut state) % 41) as i64 - 20,
                    (draw(&mut state) % 8) as u16,
                    Phase::try_from((draw(&mut state) % 9) as u8).unwrap(),
                    draw(&mut state) % 32,
                    draw(&mut state) % 16,
                    sequence,
                );
                let payload = (draw(&mut state) % 4096) as u32;
                queue.push(event, payload).unwrap();
                assert!(reference.insert(event, payload).is_none());
            }
            assert_eq!(
                queue.len(),
                reference.len(),
                "event was lost or duplicated, seed={seed}, step={sequence}"
            );
            assert_eq!(
                queue.peek(),
                reference
                    .first_key_value()
                    .map(|(event, payload)| (*event, *payload)),
                "peek disagrees with reference, seed={seed}, step={sequence}"
            );
        }
        let canonical: Vec<_> = reference
            .iter()
            .map(|(event, payload)| (*event, *payload))
            .collect();
        assert_eq!(
            queue.canonical_entries(),
            canonical,
            "canonical order disagrees with reference, seed={seed}"
        );
        let mut restored = EventQueue::from_entries(canonical.iter().copied().rev()).unwrap();
        assert_eq!(
            queue, restored,
            "semantic queue equality must ignore heap layout, seed={seed}"
        );
        while let Some(expected) = reference.pop_first() {
            let got = queue.pop();
            assert_eq!(got, Some(expected), "original queue tail, seed={seed}");
            record(&mut heap_trace, got.unwrap());
            record(&mut oracle_trace, expected);
            assert_eq!(
                restored.pop(),
                Some(expected),
                "restored queue tail, seed={seed}"
            );
        }
        assert!(
            queue.is_empty() && restored.is_empty(),
            "queue retained extra work, seed={seed}"
        );
        assert_eq!(
            Digest::hash(&heap_trace),
            Digest::hash(&oracle_trace),
            "pop trace digest, seed={seed}"
        );
    }
    eprintln!("1000 seeds x 256 operations, heap and BTreeMap match at every pop and trace digest");
}
