//! Canonical inputs, committed handoff facts and quantity-only custody usage.

use super::runtime::State;
use super::*;

fn count(bytes: &mut Vec<u8>, value: usize) {
    bytes.extend((value as u64).to_be_bytes());
}
fn optional_key(bytes: &mut Vec<u8>, key: Option<EventKey>) {
    bytes.push(u8::from(key.is_some()));
    if let Some(key) = key {
        bytes.extend(key.to_bytes());
    }
}
fn optional_tick(bytes: &mut Vec<u8>, at: Option<Tick>) {
    bytes.push(u8::from(at.is_some()));
    if let Some(at) = at {
        bytes.extend(at.to_bytes());
    }
}
fn evidence(bytes: &mut Vec<u8>, value: EvidenceRef) {
    bytes.extend(value.id.get().to_be_bytes());
    bytes.extend(value.version.to_be_bytes());
}
fn arrival(bytes: &mut Vec<u8>, value: CarArrival) {
    bytes.extend(value.car.to_bytes());
    bytes.extend(value.train.to_bytes());
    bytes.extend(value.at.to_bytes());
    bytes.extend(value.committed_by.to_bytes());
}
fn trigger(bytes: &mut Vec<u8>, value: &CustodyTrigger) {
    bytes.extend(value.interchange.to_bytes());
    bytes.extend(value.rule_version.to_be_bytes());
    bytes.push(match value.on {
        CustodyOn::PhysicalDelivery => 0,
        CustodyOn::ConfirmedReceipt => 1,
        CustodyOn::DeliveryWithDocumentation => 2,
    });
}

pub(super) fn input(bytes: &mut Vec<u8>, value: &AdmittedHandoff) {
    bytes.extend(value.epoch.to_bytes());
    bytes.extend(value.at.to_bytes());
    bytes.extend(value.source.to_bytes());
    let spec = &value.attempt;
    bytes.extend(spec.attempt.to_bytes());
    trigger(bytes, &spec.trigger);
    bytes.extend(spec.from.to_bytes());
    bytes.extend(spec.to.to_bytes());
    bytes.extend(spec.yard.to_bytes());
    bytes.extend(spec.offered_at.to_bytes());
    bytes.extend(spec.acknowledged_at.to_bytes());
    bytes.extend(spec.cutoff.to_bytes());
    bytes.extend(spec.capacity_cars.to_be_bytes());
    count(bytes, spec.members.len());
    for (member, bound) in spec.members.iter().zip(&value.members) {
        bytes.extend(member.car.to_bytes());
        bytes.extend(member.inbound.to_bytes());
        bytes.extend(member.lineage.to_bytes());
        count(bytes, member.required_documents.len());
        for &document in &member.required_documents {
            evidence(bytes, document);
        }
        count(bytes, member.documentation.len());
        for document in &member.documentation {
            bytes.extend(document.at.to_bytes());
            evidence(bytes, document.evidence);
        }
        optional_tick(bytes, member.received_at);
        arrival(bytes, bound.arrival);
        bytes.extend(bound.completion.yard.to_bytes());
        bytes.extend(bound.completion.server.to_be_bytes());
        bytes.extend(bound.completion.started.to_bytes());
        bytes.extend(bound.completion.completed.to_bytes());
        bytes.extend(bound.completion.queued_ms.to_be_bytes());
        bytes.extend(bound.completion.work_ms.to_be_bytes());
        bytes.extend(bound.set_out_at.to_bytes());
        optional_key(bytes, bound.set_out_by);
        optional_tick(bytes, bound.delivered_at);
    }
}

fn refusal(bytes: &mut Vec<u8>, cause: &HandoffRefusal) {
    match cause {
        HandoffRefusal::ReceivingCapacity => bytes.push(0),
        HandoffRefusal::Eligibility => bytes.push(1),
        HandoffRefusal::Embargo => bytes.push(2),
        HandoffRefusal::CustomsHeld { hold } => {
            bytes.push(3);
            bytes.extend(hold.get().to_be_bytes());
        }
    }
}
fn workflow(bytes: &mut Vec<u8>, value: &HandoffState) {
    match value {
        HandoffState::Offered {
            attempt,
            lineages,
            cutoff,
        } => {
            bytes.push(0);
            bytes.extend(attempt.to_bytes());
            count(bytes, lineages.len());
            for lineage in lineages {
                bytes.extend(lineage.to_bytes());
            }
            bytes.extend(cutoff.to_bytes());
        }
        HandoffState::Acknowledged {
            reservation,
            cutoff,
        } => {
            bytes.push(1);
            bytes.push(u8::from(reservation.is_some()));
            if let Some(reservation) = reservation {
                bytes.extend(reservation.to_bytes());
            }
            bytes.extend(cutoff.to_bytes());
        }
        HandoffState::Delivered { at } => {
            bytes.push(2);
            bytes.extend(at.to_bytes());
        }
        HandoffState::Received { at } => {
            bytes.push(3);
            bytes.extend(at.to_bytes());
        }
        HandoffState::Refused { cause, at } => {
            bytes.push(4);
            refusal(bytes, cause);
            bytes.extend(at.to_bytes());
        }
        HandoffState::Expired { at } => {
            bytes.push(5);
            bytes.extend(at.to_bytes());
        }
    }
}

pub(super) fn event(value: &HandoffEvent) -> Vec<u8> {
    let mut bytes = b"frr-kernel/handoff-event/v1\0".to_vec();
    bytes.extend(value.committed_by.to_bytes());
    bytes.extend(value.attempt.to_bytes());
    bytes.extend(value.interchange.to_bytes());
    match &value.kind {
        HandoffEventKind::Offered => bytes.push(0),
        HandoffEventKind::Acknowledged => bytes.push(1),
        HandoffEventKind::Refused(cause) => {
            bytes.push(2);
            refusal(&mut bytes, cause);
        }
        HandoffEventKind::Delivered { car, lineage } => {
            bytes.push(3);
            bytes.extend(car.to_bytes());
            bytes.extend(lineage.to_bytes());
        }
        HandoffEventKind::Documentation {
            car,
            lineage,
            evidence: proof,
        } => {
            bytes.push(4);
            bytes.extend(car.to_bytes());
            bytes.extend(lineage.to_bytes());
            evidence(&mut bytes, *proof);
        }
        HandoffEventKind::Received { car, lineage } => {
            bytes.push(5);
            bytes.extend(car.to_bytes());
            bytes.extend(lineage.to_bytes());
        }
        HandoffEventKind::Expired => bytes.push(6),
    }
    bytes.push(u8::from(value.applied));
    workflow(&mut bytes, &value.state);
    bytes
}

pub(super) fn transfer(value: &CustodyTransfer) -> Vec<u8> {
    let mut bytes = b"frr-kernel/custody-transfer/v1\0".to_vec();
    bytes.extend(value.car.to_bytes());
    bytes.extend(value.from.to_bytes());
    bytes.extend(value.to.to_bytes());
    bytes.extend(value.interchange.to_bytes());
    bytes.extend(value.lineage.to_bytes());
    bytes.extend(value.attempt.to_bytes());
    bytes.extend(value.yard.to_bytes());
    bytes.extend(value.at.to_bytes());
    arrival(&mut bytes, value.arrival);
    bytes.extend(value.set_out_by.to_bytes());
    bytes.extend(value.delivered_by.to_bytes());
    bytes.extend(value.committed_by.to_bytes());
    trigger(&mut bytes, &value.trigger);
    bytes
}

pub(super) fn state(value: &State) -> Vec<u8> {
    let mut bytes = b"frr-kernel/handoff-state/v1\0".to_vec();
    count(&mut bytes, value.attempts.len());
    for (id, state) in &value.attempts {
        bytes.extend(id.to_bytes());
        bytes.push(u8::from(state.workflow.is_some()));
        if let Some(state) = &state.workflow {
            workflow(&mut bytes, state);
        }
        count(&mut bytes, state.members.len());
        for member in &state.members {
            bytes.push(u8::from(member.delivery.is_some()));
            if let Some(delivery) = member.delivery {
                bytes.extend(delivery.set_out_by.to_bytes());
                bytes.extend(delivery.delivered_by.to_bytes());
            }
            count(&mut bytes, member.documents.len());
            for &document in &member.documents {
                evidence(&mut bytes, document);
            }
            optional_key(&mut bytes, member.received);
            bytes.push(u8::from(member.transfer.is_some()));
            if let Some(index) = member.transfer {
                count(&mut bytes, index);
            }
            bytes.push(u8::from(member.reserved));
        }
    }
    count(&mut bytes, value.events.len());
    for row in &value.events {
        super::super::wire::write_blob(&mut bytes, &event(row));
    }
    count(&mut bytes, value.transfers.len());
    for row in &value.transfers {
        super::super::wire::write_blob(&mut bytes, &transfer(row));
    }
    count(&mut bytes, value.intervals.len());
    for row in &value.intervals {
        bytes.extend(row.car.to_bytes());
        bytes.extend(row.custodian.to_bytes());
        bytes.extend(row.from.to_bytes());
        optional_key(&mut bytes, row.to);
    }
    bytes
}
