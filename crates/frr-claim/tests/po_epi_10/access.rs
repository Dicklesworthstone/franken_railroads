//! Cases 7, 8 and 14. The cut, the consumed bytes and the producing
//! capability set vary independently. Each projection is rendered anew.
pub(super) use super::desk::{cursor, delivered_cut};
use super::{desk::*, h};
use frr_claim::*;
use frr_core::{
    ContentHash,
    ids::{AnchorRef, EvidenceCutId},
    lane::{LicenceLane, Taint},
    time::DeliveryCursor,
};

fn actor_cut(
    ev: &mut FixtureEvidence,
    recipient: DeliveryCursor,
) -> Result<EvidenceCutId, ClaimRefusal> {
    delivered_cut(ev, recipient, &[h(40)])
}

#[test]
fn public_archive_cannot_smuggle_unwitnessed_members() {
    use frr_core::time::{AvailabilityWitnessRef, Bound, Bounds};
    let mut ev = FixtureEvidence::new();
    let archive = twin().anchor();
    ev.insert_anchor(archive, at(0));
    let availability = AvailabilityWitnessRef::from_digest(h(43));
    ev.insert_availability_witness(
        availability,
        AvailabilityWitnessRecord {
            archive,
            released: Bounds::new(Bound::Closed(at(-2)), Bound::Closed(at(-1))).unwrap(),
            covered_inputs: [h(40)].into(),
        },
    );
    let ask = AsOf::new(
        archive,
        at(0),
        InformationCut::PublicHindcast {
            archive,
            availability,
        },
        None,
    );
    let lane = LicenceLane::Open;
    let witnessed = cut(&mut ev, &ask, lane, None, &[h(40)]).unwrap();
    let mut manifest = ev.resolve_cut_inputs(&ask, lane, None).unwrap();
    assert!(
        ev.resolved_cut(witnessed)
            .unwrap()
            .reconstructed_first_known()
    );
    // Keep the declared dependency list unchanged while slipping a private
    // member into the set that would actually become eligible for use.
    manifest.eligible = members(&mut ev, &[h(40), h(42)]);
    ev.insert_cut_manifest(archive, at(0), lane, None, manifest);
    let err =
        resolve(&ask, lane, None, &ev).expect_err("availability proof omits one eligible member");
    assert_eq!(err.row_name(), Some(ROW_HINDCAST_WITHOUT_WITNESS));
    assert_eq!(err.code().unwrap().raw(), 251);
    eprintln!("case 7 hindcast witness covers the actual read set and the dependency list");
}

fn session(ev: &mut FixtureEvidence, available: &[ContentHash]) -> ReadSetRef {
    let key = members(ev, available);
    let taint = Taint::new(
        Default::default(),
        available.contains(&h(42)),
        Default::default(),
    );
    ev.insert_producer_proof(ProducerAccessProof::bound(key, taint, h(91)));
    key
}

fn rejected(err: &ClaimRefusal) {
    assert_eq!(err.row_name(), Some(ROW_INFORMATION_CUT_INELIGIBLE));
    assert_eq!(err.refusal().unwrap().code.raw(), 250);
    assert_eq!(err.refusal().unwrap().exit.0, 3);
}

#[test]
fn eligible_bytes_still_require_session_access() {
    let mut ev = FixtureEvidence::new();
    let public = session(&mut ev, &[h(40)]);
    let broad = session(&mut ev, &[h(40), h(42)]);
    let allowed = cut(
        &mut ev,
        &twin(),
        LicenceLane::ShareAlike,
        None,
        &[h(40), h(42)],
    )
    .unwrap();
    let both = &[h(40), h(42)];
    assert_eq!(
        issue(&mut ev, allowed, both, broad)
            .unwrap()
            .licence()
            .lane(),
        LicenceLane::ShareAlike
    );
    rejected(
        &issue(&mut ev, allowed, both, public)
            .expect_err("a public session cannot have read the restricted artifact"),
    );
    eprintln!("case 8 eligible inputs also have to be readable in the producing session");
}

pub fn producer() {
    let mut ev = FixtureEvidence::new();
    let cursor_a = cursor(1, 4);
    let public = actor_cut(&mut ev, cursor_a).unwrap();
    // The same published input was not yet delivered to the second desk.
    rejected(&actor_cut(&mut ev, cursor(2, 4)).unwrap_err());
    let delivered = actor_cut(&mut ev, cursor(2, 5)).unwrap();
    assert_ne!(public, delivered);
    let open = session(&mut ev, &[h(40)]);
    let broad = session(&mut ev, &[h(40), h(42)]);
    let a = issue(&mut ev, public, &[h(40)], open).unwrap();
    let b = issue(&mut ev, public, &[h(40)], broad).unwrap();
    assert_eq!(a.provenance().cut(), b.provenance().cut());
    assert_eq!(a.provenance().used_inputs(), b.provenance().used_inputs());
    assert_ne!(
        a.provenance().producer_access(),
        b.provenance().producer_access()
    );
    assert_eq!(a.value(), b.value());
    assert_eq!(a.licence().lane(), LicenceLane::Open);
    assert_eq!(b.licence().lane(), LicenceLane::ShareAlike);
    assert!(b.licence().taint().share_alike());
    for access in [open, broad] {
        rejected(&issue(&mut ev, public, &[h(40), h(42)], access).unwrap_err());
    }
    let inclusive = cut(
        &mut ev,
        &twin(),
        LicenceLane::ShareAlike,
        None,
        &[h(40), h(42)],
    )
    .unwrap();
    let unused = issue(&mut ev, inclusive, &[h(40)], broad).unwrap();
    assert_eq!(unused.licence().lane(), LicenceLane::ShareAlike);
    let mut service = UseService::new_cached();
    let view = View {
        cursor: Some(cursor_a),
        ..View::standard()
    };
    for value in [&a, &b] {
        register(&mut ev, value, None);
        let r = Request::from_claim(&mut ev, value, view);
        let q = r.at(0);
        let first = compare(&ev, &mut service, r.id, &q).unwrap();
        let initial = recipient::project(value, &q, &ev).unwrap();
        assert_eq!(first, compare(&ev, &mut service, r.id, &q).unwrap());
        let again = recipient::project(value, &q, &ev).unwrap();
        assert_eq!(initial, again);
        assert_eq!(initial.body, value.canonical());
        let released = Request {
            lane: LicenceLane::Open,
            ..r
        }
        .at(0);
        let read = compare(&ev, &mut service, r.id, &released);
        let disclosure = recipient::project(value, &released, &ev);
        if value.id() == a.id() {
            assert_eq!(read.unwrap(), first);
            assert_eq!(disclosure.unwrap(), initial);
        } else {
            assert_eq!(read.unwrap_err().code.raw(), 306);
            assert_eq!(disclosure.unwrap_err().code.raw(), 303);
        }
    }
    eprintln!(
        "cases 7–8 open and ShareAlike stay distinct under one actor cut, foreign read refused for both, recipient records stable"
    );
}

fn projection(ev: &FixtureEvidence, c: &Claim<i64>, req: Request) -> Vec<u8> {
    let projection = recipient::project(c, &req.at(0), ev).unwrap();
    serde_json::to_vec(&projection).unwrap()
}

pub fn heads() {
    let mut case = Case::new();
    let initial = View {
        purpose: UsePurpose::DecisionInput,
        ..View::standard()
    };
    case.use_now = Request::from_claim(&mut case.ev, &case.claim, initial);
    let request = case.use_now;
    let (saved, receipt) = case.record();
    let old_bytes = case.claim.canonical();
    let ev = &mut case.ev;
    let right = AnchorRef::from_digest(h(182));
    let other_week = AnchorRef::from_digest(h(183));
    let conflict = AnchorRef::from_digest(h(184));
    for (head, status, code) in [
        (right, DependencyHeadStatus::Stale, Some(608)),
        (conflict, DependencyHeadStatus::Conflicted, Some(608)),
        (other_week, DependencyHeadStatus::Current, None),
    ] {
        ev.insert_anchor(head, at(0));
        ev.set_dependency_status(request.id, head, status);
        let now = Request::from_claim(ev, &case.claim, View { head, ..initial });
        assert_eq!(
            ev.current_view(now.view).unwrap().qualification_ledger(),
            initial.ledger
        );
        let observed = compare(ev, &mut case.warm, request.id, &now.at(0));
        assert_eq!(observed.err().map(|e| e.code.raw()), code, "{status:?}");
        let audit = Request {
            purpose: UsePurpose::Render,
            desk: principal(3),
            ..request
        };
        ev.authorize_historical_retrieval(audit.desk, saved);
        assert_eq!(
            compare(ev, &mut case.warm, request.id, &audit.replay(saved)).unwrap(),
            receipt
        );
    }
    assert_eq!(old_bytes, case.claim.canonical());

    // Reuse the *same* underlying head. A reply at the earlier delivery
    // cursor cannot reveal a later correction in any field of the projection.
    let prior = cursor(1, 4);
    let next = cursor(1, 5);
    let id = actor_cut(ev, prior).unwrap();
    let change = ContentHash::hash(b"corrected clearance for week 1");
    rejected(&scheduled_cut(&mut ev.clone(), prior, &[change], next).unwrap_err());
    let open = session(ev, &[h(40)]);
    let report = issue(ev, id, &[h(40)], open).unwrap();
    register(ev, &report, None);
    let actor = View {
        cursor: Some(prior),
        ..View::standard()
    };
    let delivered = Request::from_claim(ev, &report, actor);
    let visible = projection(ev, &report, delivered);
    for head in [other_week, right] {
        ev.set_dependency_status(
            report.id(),
            head,
            if head == right {
                DependencyHeadStatus::Stale
            } else {
                DependencyHeadStatus::Current
            },
        );
        ev.set_delivery_status(report.id(), head, prior, DependencyHeadStatus::Current);
        let update = Request::from_claim(ev, &report, View { head, ..actor });
        compare(ev, &mut case.warm, report.id(), &update.at(0)).unwrap();
        assert_eq!(visible, projection(ev, &report, update));
    }
    let current = Request::from_claim(
        ev,
        &report,
        View {
            cursor: Some(next),
            head: right,
            ..actor
        },
    );
    let changed = compare(ev, &mut case.warm, report.id(), &current.at(0)).unwrap_err();
    assert_eq!(changed.code.raw(), 608);
    assert_eq!(
        ev.dependency_head_status(report.id(), right, Some(prior)),
        DependencyHeadStatus::Current
    );
    assert_eq!(
        ev.dependency_head_status(report.id(), right, Some(cursor(2, 4))),
        DependencyHeadStatus::Stale
    );
    // The correction really arrives at revision 5. The same principal can
    // now use its own new report, and the old continuation cannot select it.
    let revised = scheduled_cut(ev, next, &[change], next).unwrap();
    let visible_inputs = session(ev, &[change]);
    let mut update = crate::common::base_leaf_request(
        revised,
        visible_inputs,
        visible_inputs,
        frr_core::time::SourceArtifactRef::from_digest(change),
    );
    update.supersedes = Some(report.id());
    update.value = ClaimValue::Exact(37);
    let corrected = Claim::source_leaf(update, ev).unwrap();
    assert_eq!(corrected.supersedes(), Some(report.id()));
    assert_ne!(report.value(), corrected.value());
    register(ev, &corrected, None);
    let corrected_view = View {
        cursor: Some(next),
        head: right,
        ..actor
    };
    let use_version = Request::from_claim(ev, &corrected, corrected_view);
    let first = compare(ev, &mut case.warm, corrected.id(), &use_version.at(0)).unwrap();
    assert_eq!(
        first,
        compare(ev, &mut case.warm, corrected.id(), &use_version.at(0)).unwrap()
    );
    assert_ne!(visible, projection(ev, &corrected, use_version));
    assert!(recipient::project(&corrected, &delivered.at(0), ev).is_err());
    eprintln!(
        "case 14 required right stale, conflict refused, other week eligible, unrelated or undelivered changes preserve {} actor bytes",
        visible.len()
    );
}
