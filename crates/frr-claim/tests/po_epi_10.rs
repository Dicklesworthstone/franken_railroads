//! BD-0023.2. PO-EPI-10 on the pure evidence ports, including
//! comparisons against uncached re-evaluation of each current use.
#[path = "po_epi_10/access.rs"]
mod access;
#[path = "po_epi_10/closure.rs"]
mod closure;
pub mod common;
#[path = "po_epi_10/counting.rs"]
mod counting;
#[path = "po_epi_10/desk.rs"]
mod desk;
#[path = "support/graph.rs"]
pub mod graph;
#[path = "po_epi_10/scope.rs"]
mod mutations;
#[path = "po_epi_10/timeline.rs"]
mod timeline;
#[path = "support/worked.rs"]
pub mod worked;

use common::h;
use desk::*;
use frr_claim::*;
use frr_core::ids::{AnchorRef, EvidenceCutId};

#[test]
fn stale_head_with_an_equal_or_unknown_time() {
    let mut case = Case::new();
    case.record();
    let query = case.use_now.at(0);
    let mut denied = Vec::new();
    for (seed, time) in [(13, Some(0)), (14, None), (15, Some(1))] {
        let replacement = AnchorRef::from_digest(h(seed));
        if let Some(time) = time {
            case.ev.insert_anchor(replacement, at(time));
        }
        case.ev
            .set_trusted_dependency_head(case.use_now.desk, case.use_now.purpose, replacement);
        denied.push(case.assess(&query).err().map(|e| e.code.raw()));
    }
    eprintln!("superseded heads, same timestamp / missing time / later timestamp: {denied:?}");
    assert_eq!(denied, [Some(608); 3]);
}

#[test]
fn historical_revocation_hides_receipt_contents() {
    let mut case = Case::new();
    let (receipt, original) = case.record();
    let audit = Request {
        desk: principal(2),
        ..case.use_now
    };
    case.ev.authorize_historical_retrieval(audit.desk, receipt);
    assert_eq!(case.assess(&audit.replay(receipt)).unwrap(), original);
    case.ev.revoke_historical_retrieval(audit.desk, receipt);
    let denied = case.assess(&audit.replay(receipt)).unwrap_err();
    assert_eq!(denied.code.raw(), 302);
    let wrong = Request {
        cut: EvidenceCutId::from_digest(h(210)),
        ..audit
    };
    let absent = AssessmentRef::from_digest(h(211));
    for request in [wrong.replay(receipt), audit.replay(absent)] {
        assert_eq!(
            case.assess(&request).unwrap_err(),
            denied,
            "revoked desk distinguished the receipt's cut or existence"
        );
    }
    assert_eq!(
        case.assess(&case.use_now.replay(receipt)).unwrap(),
        original
    );
    eprintln!(
        "authorized auditor and issuing desk replay the original, revoked auditor sees one refusal"
    );
}

#[test]
fn worked_claim_scope_mutations() {
    mutations::all_four();
}

#[test]
fn resolved_role_and_lane_are_distinct() {
    use frr_core::lane::LicenceLane;
    let mut case = Case::new();
    let ask = twin();
    let inputs = [h(40)];
    let role = Some(RolePlanRef::from_digest(h(204)));
    let retag = cut(&mut case.ev, &ask, LicenceLane::Open, role, &inputs).unwrap();
    let narrower = cut(&mut case.ev, &ask, LicenceLane::ShareAlike, None, &inputs).unwrap();
    let use_at = case.use_now;
    assert_ne!(retag, narrower);
    assert_ne!(use_at.cut, retag);
    assert_ne!(use_at.cut, narrower);
    case.record();
    for (key, code) in [(retag, 250), (narrower, 306)] {
        let request = Request { cut: key, ..use_at };
        let result = case.assess(&request.at(0));
        assert_eq!(result.unwrap_err().code.raw(), code);
    }
    eprintln!(
        "case 7 one anchor, same eligible data, distinct decisions for changed role and lane"
    );
}

#[test]
fn later_cut_preserves_only_eligible_reads() {
    use frr_core::lane::LicenceLane;
    let mut case = Case::new();
    let use_at = case.use_now;
    case.record();
    // Same role, an additional public input and a later cutoff are compatible.
    let later = AsOf::new(twin().anchor(), at(10), InformationCut::TwinRecord, None);
    let complete = cut(
        &mut case.ev,
        &later,
        LicenceLane::Open,
        None,
        &[h(40), h(41)],
    )
    .unwrap();
    let request = Request {
        cut: complete,
        ..use_at
    };
    let rechecked = case.assess(&request.at(10)).unwrap();
    assert_eq!(rechecked.use_at().cut(), complete);
    assert_eq!(
        case.assess(&request.at(11)).unwrap().claim(),
        rechecked.claim()
    );
    let incomplete = cut(&mut case.ev, &later, LicenceLane::Open, None, &[h(41)]).unwrap();
    let changed = Request {
        cut: incomplete,
        ..use_at
    };
    assert_eq!(case.assess(&changed.at(12)).unwrap_err().code.raw(), 250);
    // Even on a cache hit the named cut cannot resolve to a different body.
    let replacement = case.ev.resolved_cut(incomplete).unwrap();
    case.ev
        .insert_resolved_cut(complete, replacement, [h(41)].into(), at(0));
    assert_eq!(case.assess(&request.at(12)).unwrap_err().code.raw(), 525);
    eprintln!(
        "case 7 later eligible cut allowed, missing read RC-250, changed body under warm key RC-525"
    );
}

#[test]
fn omitted_source_is_still_a_consumed_input() {
    use frr_core::time::SourceArtifactRef;
    let case = Case::new();
    let p = case.claim.provenance();
    let req = common::base_leaf_request(
        p.cut(),
        p.used_inputs(),
        p.producer_access(),
        SourceArtifactRef::from_digest(h(211)),
    );
    let err = Claim::source_leaf(req, &case.ev).unwrap_err();
    assert_eq!(err.row_name(), Some(ROW_INFORMATION_CUT_INELIGIBLE));
    assert_eq!(err.refusal().unwrap().code.raw(), 250);
    eprintln!("case 7 rejected source omitted from the checked read set");
}

#[test]
fn a_source_leaf_cannot_bypass_parent_verification() {
    use frr_core::time::SourceArtifactRef;
    let case = Case::new();
    let p = case.claim.provenance();
    let src = SourceArtifactRef::from_digest(h(40));
    let mut req = common::base_leaf_request(p.cut(), p.used_inputs(), p.producer_access(), src);
    req.provenance = Provenance::new(
        vec![case.claim.id()],
        vec![src],
        None,
        p.cut(),
        p.used_inputs(),
        p.producer_access(),
        vec![],
    );
    let err = Claim::source_leaf(req, &case.ev)
        .expect_err("only derive can open parents and inherit their licence");
    assert_eq!(err.refusal().unwrap().code.raw(), 250);
    eprintln!("case 7 parents must be supplied to the derivation constructor");
}

#[test]
fn qualification_suspension_preserves_history() {
    timeline::suspend();
}

#[test]
fn report_and_grant_expiry() {
    timeline::expiry();
}

#[test]
fn activation_and_reverse_order() {
    timeline::order();
}

#[test]
fn point_only_never_reused() {
    timeline::point();
}

#[test]
fn stale_caller_context() {
    timeline::stale_permissions();
}

#[test]
fn producer_access_and_delivery() {
    access::producer();
}

#[test]
fn dependency_heads_and_recipient_bytes() {
    access::heads();
}

#[test]
fn train_speed_and_withheld_hours() {
    counting::trains();
}

#[test]
fn workload_and_sealed_cargo() {
    counting::freight();
}

#[test]
fn same_receipt_two_ledgers() {
    counting::receipt();
}

#[test]
fn equal_units_do_not_link_shipments() {
    counting::units();
}

#[test]
fn dependency_and_wire_closure() {
    closure::check();
}
