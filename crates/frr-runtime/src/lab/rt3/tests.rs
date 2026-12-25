#![cfg(test)]
use super::*;
use crate::admission::DenialReason;
use frr_core::refusal::{ExitCode, RetryClass, row};
use frr_store::{CellFault, memory::MemoryStore};

fn admitted() -> (Actor<MemoryStore>, Request) {
    let request = Request::new(117);
    let mut actor = Actor::new(MemoryStore::new());
    actor.admit(&request);
    (actor, request)
}

#[test]
fn duplicate_reservation_does_not_issue_a_second_permit() {
    let (mut actor, req) = admitted();
    for step in 0..=2 {
        let head = actor.store.head(cell());
        let epoch = actor.store.current_epoch(cell());
        let occupancy = actor.admission.metrics().occupancy;
        let denial = actor
            .admission
            .admit(&req.bound(), 2, &mut actor.store)
            .unwrap_err();
        assert!(
            matches!(denial.reason(), DenialReason::StoreReservationFault(reason)
            if reason == "request already reserved")
        );
        assert_eq!(actor.admission.metrics().occupancy, occupancy);
        assert_eq!(actor.store.head(cell()), head);
        assert_eq!(actor.store.current_epoch(cell()), epoch);
        eprintln!("repeated admission at step={step}, head={head:?}, permits={occupancy:?}");
        if step == 0 {
            actor.publish(&req, true);
        } else if step == 1 {
            actor = Actor::new(actor.store.reopen());
        }
    }
    actor.verify(&req, Fault::ReplyLoss, false).unwrap();
}

#[test]
fn acknowledgement_follows_publication() {
    let (mut actor, req) = admitted();
    assert_eq!(actor.delivery, None);
    actor.publish(&req, false);
    assert_eq!(
        actor.delivery,
        Some((req.receipt(), true)),
        "reply was not readable at delivery"
    );
    let head = actor.verify(&req, Fault::Duplicate, false).unwrap();
    eprintln!("receipt visible at delivery from {head:?}");
}

#[test]
fn retry_after_intervening_commit() {
    let (mut actor, req) = admitted();
    actor.publish(&req, true);
    let before = actor.store.head(cell());
    let original = actor.store.lookup(&req.bound().idem_key).unwrap();
    let other = Request::new(118);
    actor.admit(&other);
    actor.publish(&other, false);
    let after = actor.store.head(cell());
    assert_ne!(after, before);
    let reopened = Actor::new(actor.store.reopen());
    assert_eq!(
        reopened.resolve(&req, true, Some(before)),
        Reply::Committed(original.receipt)
    );
    assert_eq!(
        reopened.resolve(&other, true, None),
        Reply::Committed(other.receipt())
    );
    assert_eq!(
        reopened.resolve(&Request::new(119), true, Some(before)),
        Reply::Stale
    );
    assert_eq!(reopened.store.head(cell()), after);
    eprintln!("retry from {before:?} returned the earlier receipt at {after:?}, new write stale");
}

#[test]
fn retry_after_lease_transfer() {
    let (mut actor, req) = admitted();
    let proposal = actor.write(&req);
    let mut old_writer = actor.store.acquire(cell()).unwrap().0;
    actor.publish(&req, true);
    let head = actor.store.head(cell());
    let epoch = actor.store.acquire(cell()).unwrap().1;
    assert_eq!(old_writer.commit(proposal.clone()), Ok(head));
    let mut new_write = proposal;
    new_write.key = Request::new(118).bound().idem_key;
    assert_eq!(
        old_writer.commit(new_write),
        Err(CellFault::Fenced {
            current_epoch: epoch
        })
    );
    assert_eq!(
        actor.resolve(&req, true, None),
        Reply::Committed(req.receipt())
    );
    assert_eq!(actor.store.head(cell()), head);
    eprintln!("old lease replayed {head:?} in epoch {epoch}, new operation fenced");
}

#[test]
fn withheld_reply() {
    let (mut actor, request) = admitted();
    let issued = actor.write(&request);
    actor.publish(&request, true);
    assert_eq!(actor.delivery, None);
    let reopened = Actor::new(actor.store.reopen());
    let row = reopened.store.lookup(&issued.key).unwrap();
    assert_eq!(row.payload, issued.proposal.proposal_digest());
    assert_eq!(row.receipt, request.receipt());
    assert_eq!(reopened.resolve(&request, false, None), Reply::Withheld);
    let mut reconnected = request.clone();
    reconnected.client.surface = SessionSurface::Tui;
    assert_eq!(
        reopened.resolve(&reconnected, true, None),
        Reply::Committed(row.receipt)
    );
    let head = reopened.verify(&request, Fault::ReplyLoss, false).unwrap();
    eprintln!("client saw no delivery, reopened exact bytes at {head:?} after entitlement check");
}

#[test]
fn key_scope_and_payload_conflict() {
    let (mut actor, req) = admitted();
    let mut changed = req.clone();
    changed.destination_mm += 1;
    let code = RefusalCode::from_registered(609).unwrap();
    let policy = row(code).unwrap();
    assert_eq!(policy.exit, Some(ExitCode::CONFLICT));
    assert_eq!(policy.retry, RetryClass::Never);
    assert_eq!(actor.resolve(&changed, true, None), Reply::Conflict(code));
    actor.publish(&req, true);
    let head = actor.store.head(cell());
    assert_eq!(actor.resolve(&changed, true, None), Reply::Conflict(code));
    assert_eq!(actor.resolve(&changed, false, None), Reply::Withheld);
    let mut separate = vec![req.clone(); 5];
    separate[0].client.principal = PrincipalId::new(4);
    separate[1].compartment = CellId::from_digest(Digest::hash(b"other yard"));
    separate[2].client.session = SessionId(19);
    separate[3].generation += 1;
    separate[4].client.verb_version = SchemaId::new("move", 2).unwrap();
    for other in &separate {
        assert_eq!(actor.resolve(other, true, None), Reply::New, "{other:?}");
    }
    assert_eq!(actor.store.head(cell()), head);
    actor.admit(&separate[0]);
    actor.publish(&separate[0], false);
    assert_ne!(req.receipt(), separate[0].receipt());
    assert_eq!(
        actor.resolve(&req, true, None),
        Reply::Committed(req.receipt())
    );
    assert_eq!(
        actor.resolve(&separate[0], true, None),
        Reply::Committed(separate[0].receipt())
    );
    eprintln!("RC-609 rejected changed payload in progress and committed, five independent scopes");
}
