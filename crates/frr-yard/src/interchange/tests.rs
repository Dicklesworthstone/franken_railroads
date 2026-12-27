#![cfg(test)]
use super::*;
use crate::fixture::test_support::{operations::*, *};
use frr_core::service::EvidenceId;

fn carrier(i: u32) -> RailroadId {
    RailroadId::new_checked(i)
}
pub(crate) fn id(i: u64) -> HandoffAttemptId {
    HandoffAttemptId::new_checked(i)
}
pub(crate) fn line(i: u64) -> HandoffLineageId {
    HandoffLineageId::new_checked(i + 100)
}
pub(crate) fn doc(i: u32) -> EvidenceRef {
    EvidenceRef {
        id: EvidenceId::new(i),
        version: 2,
    }
}
pub(crate) fn cutoff() -> Tick {
    Tick::new(LAST + 10_000)
}

pub(crate) fn prepare(y: &mut YardState, i: u64, on: CustodyOn) -> YardEvent {
    let keys = vec![car(2), car(1)];
    let cut = cut(70 + i);
    let order = y.name_cut(cut, keys).unwrap();
    let source = CutAccess {
        track: track(3),
        end: TrackEnd::A,
        cut,
        expected_order: order,
    };
    y.prepare_handoff(
        id(i),
        source,
        (carrier(1), carrier(2)),
        (track(11), TrackEnd::A, lead(1)),
        cutoff(),
        [
            (car(2), line(2), on.clone(), vec![doc(2)]),
            (car(1), line(1), on, vec![doc(1), doc(3)]),
        ],
    )
    .unwrap()
}
pub(crate) fn ack(i: u64, g: Option<GrantId>) -> YardEvent {
    YardEvent::InterchangeAcknowledged {
        attempt: id(i),
        reservation: g,
        cutoff: cutoff(),
    }
}
pub(crate) fn delivery(i: u64) -> YardEvent {
    YardEvent::InterchangeDelivered {
        cut: cut(70 + i),
        to: carrier(2),
        attempt: id(i),
    }
}
pub(crate) fn receipt(i: u64) -> YardEvent {
    YardEvent::InterchangeReceived {
        cut: cut(70 + i),
        from: carrier(1),
        attempt: id(i),
    }
}
pub(crate) fn document(i: u64, c: u64, proof: u32) -> YardEvent {
    YardEvent::InterchangeDocumentation {
        attempt: id(i),
        car: car(c),
        lineage: line(c),
        evidence: doc(proof),
    }
}

fn start(trigger: CustodyOn) -> (YardState, Inputs) {
    let (mut yard, input) = sorted(false);
    let offer = prepare(&mut yard, 1, trigger);
    let (mut yard, out) = transition(&yard, &input, at(LAST), &offer).unwrap();
    let expected = HandoffState::Offered {
        attempt: id(1),
        lineages: vec![line(2), line(1)],
        cutoff: cutoff(),
    };
    assert_eq!(yard.handoff_state(id(1)), Some(&expected));
    assert_eq!(
        out.obs.as_slice(),
        [YardObs::Handoff {
            attempt: id(1),
            state: expected
        }]
    );
    assert!(out.cars.is_empty());
    assert_eq!(
        transition(&yard, &input, at(LAST + 1), &delivery(1)),
        Err(YardFault::InvalidHandoff(id(1)))
    );
    let dst = yard.track_slot(track(11)).unwrap();
    yard.tracks[dst].reserved_by = Some(grant(88));
    let (yard, _) = transition(&yard, &input, at(LAST + 1), &ack(1, Some(grant(88)))).unwrap();
    assert_eq!(
        yard.handoff_state(id(1)),
        Some(&HandoffState::Acknowledged {
            reservation: Some(grant(88)),
            cutoff: cutoff()
        })
    );
    (yard, input)
}

#[test]
fn interchange_happy_path() {
    for (trigger, when) in [
        (CustodyOn::PhysicalDelivery, 2),
        (CustodyOn::ConfirmedReceipt, 5),
    ] {
        let (yard, input) = start(trigger.clone());
        assert!(transition(&yard, &input, at(LAST + 2), &receipt(1)).is_err());
        let (delivered, out) = transition(&yard, &input, at(LAST + 2), &delivery(1)).unwrap();
        let dst = yard.track_slot(track(11)).unwrap();
        assert_eq!(
            delivered.handoff_state(id(1)),
            Some(&HandoffState::Delivered {
                at: Tick::new(LAST + 2)
            })
        );
        assert_eq!(out.cars.len(), 2);
        assert_eq!(delivered.tracks[dst].cars, [car(1), car(2)]);
        assert_eq!(delivered.tracks[dst].used_mm, 42_000);
        assert_eq!(delivered.tracks[dst].reserved_by, None);
        assert!(
            delivered.tracks[yard.track_slot(track(3)).unwrap()]
                .cars
                .is_empty()
        );
        let (confirmed, received) =
            transition(&delivered, &input, at(LAST + 5), &receipt(1)).unwrap();
        assert_eq!(
            confirmed.handoff_state(id(1)),
            Some(&HandoffState::Received {
                at: Tick::new(LAST + 5)
            })
        );
        assert_eq!(confirmed.tracks, delivered.tracks);
        assert!(received.cars.is_empty());
        for n in [1, 2] {
            assert_eq!(
                confirmed.custody_due(car(n), line(n)),
                Some((id(1), at(LAST + when)))
            );
            assert_eq!(delivered.custody_due(car(n), line(n)).is_some(), when == 2);
        }
        assert_eq!(
            out.obs
                .iter()
                .chain(&received.obs)
                .filter(|o| matches!(o, YardObs::CustodyDue { .. }))
                .count(),
            2
        );
        assert!(transition(&confirmed, &input, at(LAST + 6), &receipt(1)).is_err());
        eprintln!(
            "{trigger:?} retained distinct offer, acknowledgment, physical delivery and confirmation, two custody keys"
        );
    }
}

#[test]
fn interchange_refused_and_expired() {
    let (mut yard, input) = sorted(false);
    let first = prepare(&mut yard, 1, CustodyOn::PhysicalDelivery);
    let (yard, _) = transition(&yard, &input, at(LAST), &first).unwrap();
    let cause = HandoffRefusal::ReceivingCapacity;
    let refuse = YardEvent::InterchangeRefused {
        attempt: id(1),
        cause: cause.clone(),
    };
    let (mut refused, out) = transition(&yard, &input, at(LAST + 1), &refuse).unwrap();
    assert_eq!(
        refused.handoff_state(id(1)),
        Some(&HandoffState::Refused {
            cause,
            at: Tick::new(LAST + 1)
        })
    );
    assert_eq!(refused.tracks, yard.tracks);
    assert!(out.cars.is_empty());
    assert!(transition(&refused, &input, at(LAST + 2), &ack(1, None)).is_err());
    let second = prepare(&mut refused, 2, CustodyOn::PhysicalDelivery);
    let (yard, _) = transition(&refused, &input, at(LAST + 2), &second).unwrap();
    let (yard, _) = transition(&yard, &input, at(LAST + 3), &ack(2, None)).unwrap();
    let expired = YardEvent::InterchangeExpired { attempt: id(2) };
    assert_eq!(
        transition(&yard, &input, at(cutoff().get()), &expired),
        Err(YardFault::InvalidTiming)
    );
    let (last_tick, _) = transition(&yard, &input, at(cutoff().get()), &delivery(2)).unwrap();
    assert!(matches!(
        last_tick.handoff_state(id(2)),
        Some(HandoffState::Delivered { .. })
    ));
    let late = at(cutoff().get() + 1);
    let (after, out) = transition(&yard, &input, late, &expired).unwrap();
    assert_eq!(
        after.handoff_state(id(2)),
        Some(&HandoffState::Expired { at: late.t })
    );
    assert!(transition(&after, &input, late, &delivery(2)).is_err());
    assert_eq!(after.tracks, refused.tracks);
    assert!(out.cars.is_empty() && after.handoffs.due.is_empty());
    eprintln!(
        "capacity refusal leaves custody intact, retry can deliver at cutoff or expire strictly after"
    );
}

#[test]
fn documentation_changes_no_occupancy() {
    let (yard, input) = start(CustodyOn::DeliveryWithDocumentation);
    let d = document(1, 2, 2);
    let (filed, out) = transition(&yard, &input, at(LAST + 2), &d).unwrap();
    assert_eq!(
        filed.handoff_document(id(1), car(2), line(2), doc(2)),
        Some(at(LAST + 2))
    );
    assert_eq!(filed.handoff_state(id(1)), yard.handoff_state(id(1)));
    assert_eq!(filed.tracks, yard.tracks);
    assert!(out.cars.is_empty() && out.state.writes.is_empty());
    assert!(filed.handoffs.due.is_empty());
    let (same, dup) = transition(&filed, &input, at(LAST + 3), &d).unwrap();
    assert_eq!(filed, same);
    assert_eq!(dup, YardOutputs::default());
    let (arrived, _) = transition(&filed, &input, at(LAST + 4), &delivery(1)).unwrap();
    assert_eq!(
        arrived.custody_due(car(2), line(2)),
        Some((id(1), at(LAST + 4)))
    );
    assert_eq!(arrived.custody_due(car(1), line(1)), None);
    let (partial, _) = transition(&arrived, &input, at(LAST + 5), &document(1, 1, 1)).unwrap();
    assert_eq!(partial.custody_due(car(1), line(1)), None);
    for wrong in [
        document(2, 1, 3),
        document(1, 1, 2),
        YardEvent::InterchangeDocumentation {
            attempt: id(1),
            car: car(1),
            lineage: line(2),
            evidence: doc(3),
        },
    ] {
        assert!(matches!(
            transition(&partial, &input, at(LAST + 6), &wrong),
            Err(YardFault::InvalidHandoff(_))
        ));
    }
    let (done, out) = transition(&partial, &input, at(LAST + 6), &document(1, 1, 3)).unwrap();
    assert_eq!(done.tracks, arrived.tracks);
    assert_eq!(
        done.custody_due(car(1), line(1)),
        Some((id(1), at(LAST + 6)))
    );
    assert_eq!(
        out.obs
            .iter()
            .filter(|o| matches!(o, YardObs::CustodyDue { .. }))
            .count(),
        1
    );
    let (confirmed, _) = transition(&done, &input, at(LAST + 7), &receipt(1)).unwrap();
    assert_eq!(confirmed.handoffs.due, done.handoffs.due);
    eprintln!(
        "pre-filed documentation joined at physical setout, second member waited for both required documents"
    );
}

#[test]
fn customs_held_not_crossed() {
    let (yard, mut input) = start(CustodyOn::PhysicalDelivery);
    let hold = CustomsHoldId::new(15);
    input.cars.get_mut(&car(1)).unwrap().customs = Some(hold);
    let before = yard.clone();
    assert_eq!(
        transition(&yard, &input, at(LAST + 2), &delivery(1)),
        Err(YardFault::CustomsHeld { car: car(1), hold })
    );
    assert_eq!(yard, before);
    let refuse = YardEvent::InterchangeRefused {
        attempt: id(1),
        cause: HandoffRefusal::CustomsHeld { hold },
    };
    let (refused, _) = transition(&yard, &input, at(LAST + 3), &refuse).unwrap();
    assert_eq!(
        refused.tracks[refused.track_slot(track(11)).unwrap()].reserved_by,
        None
    );
    assert!(refused.handoffs.due.is_empty());
    input.cars.get_mut(&car(1)).unwrap().customs = None;
    assert!(transition(&yard, &input, at(LAST + 4), &refuse).is_err());
    let (delivered, out) = transition(&yard, &input, at(LAST + 4), &delivery(1)).unwrap();
    assert_eq!(out.cars.len(), 2);
    assert_eq!(delivered.handoffs.due.len(), 2);
    eprintln!(
        "hold applied after acknowledgment prevented any movement, live release admitted both cars"
    );
}

#[test]
fn split_cut_expiry_preserves_the_delivered_member_only() {
    let (mut yard, input) = start(CustodyOn::ConfirmedReceipt);
    yard.name_cut(cut(81), vec![car(2)]).unwrap();
    yard.name_cut(cut(82), vec![car(1)]).unwrap();
    yard.name_cut(cut(83), vec![car(3)]).unwrap();
    let movement = |i| YardEvent::InterchangeDelivered {
        cut: cut(i),
        to: carrier(2),
        attempt: id(1),
    };
    let confirmation = |i| YardEvent::InterchangeReceived {
        cut: cut(i),
        from: carrier(1),
        attempt: id(1),
    };
    assert!(transition(&yard, &input, at(LAST + 2), &movement(82)).is_err());
    let (partial, out) = transition(&yard, &input, at(LAST + 2), &movement(81)).unwrap();
    assert_eq!(
        out.cars.as_slice(),
        [(car(2), CarMove::ToInterchange(carrier(2)))]
    );
    assert_eq!(
        partial.member_state(id(1), car(2), line(2)),
        Some(HandoffState::Delivered {
            at: Tick::new(LAST + 2)
        })
    );
    assert!(partial.handoffs.due.is_empty());
    assert!(transition(&partial, &input, at(LAST + 3), &confirmation(82)).is_err());
    assert!(transition(&partial, &input, at(LAST + 3), &confirmation(83)).is_err());
    let (full, _) = transition(&partial, &input, at(LAST + 3), &movement(82)).unwrap();
    assert!(matches!(
        full.handoff_state(id(1)),
        Some(HandoffState::Delivered { .. })
    ));
    let late = at(cutoff().get() + 1);
    let expiry = YardEvent::InterchangeExpired { attempt: id(1) };
    let (expired, _) = transition(&partial, &input, late, &expiry).unwrap();
    let dst = expired.track_slot(track(11)).unwrap();
    assert_eq!(expired.tracks[dst].reserved_by, None);
    assert_eq!(expired.tracks[dst].used_mm, 22_000);
    assert_eq!(
        expired.member_state(id(1), car(1), line(1)),
        Some(HandoffState::Expired { at: late.t })
    );
    let (confirmed, _) =
        transition(&expired, &input, at(late.t.get() + 1), &confirmation(81)).unwrap();
    assert_eq!(confirmed.handoffs.due.len(), 1);
    assert!(confirmed.custody_due(car(1), line(1)).is_none());
    assert!(confirmed.custody_due(car(2), line(2)).is_some());
    let mut changed = partial;
    changed.tracks[dst].reserved_by = Some(grant(99));
    assert_eq!(
        transition(&changed, &input, at(LAST + 3), &movement(82)),
        Err(YardFault::MissingClaim(track(11)))
    );
    let (expired, _) = transition(&changed, &input, late, &expiry).unwrap();
    assert_eq!(expired.tracks[dst].reserved_by, Some(grant(99)));
    eprintln!(
        "split cut retained one member, only the remaining member expired, replacement grant survived"
    );
}
