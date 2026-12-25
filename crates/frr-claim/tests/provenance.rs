//! BD-0019.2 Provenance & LIC-3 tests (`crates/frr-claim/tests/provenance.rs`):
//! Tests 4, 5, and 6.

mod common;

use std::collections::BTreeSet;

use common::{MemoryEvidenceReader, base_leaf_request, h};
use frr_claim::claim::Claim;
use frr_claim::provenance::{ProducerAccessProof, Provenance};
use frr_claim::scope::{ReadSetRef, RecipeRef};
use frr_core::lane::{LicenceLane, Taint};
use frr_core::time::SourceArtifactRef;

/// Test 4 (`provenance_used_outside_cut_fails`): cut eligible `{a, b}`,
/// used `{a, c}` -> construction is refused.
#[test]
fn provenance_used_outside_cut_fails() {
    let (mut reader, cut, _used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let src_c = SourceArtifactRef::from_digest(h(42)); // NOT in cut {a, b}!
    let used_ac = ReadSetRef::from_digest(h(43));
    let mut members = BTreeSet::new();
    members.insert(src_a.digest());
    members.insert(src_c.digest());
    reader.read_sets.insert(used_ac, members);

    let mut req = base_leaf_request(cut, used_ac, prod_access, src_a);
    req.provenance = Provenance::new(
        Vec::new(),
        vec![src_a, src_c],
        Some(RecipeRef::from_digest(h(64))),
        cut,
        used_ac,
        prod_access,
        Vec::new(),
    );

    let err = Claim::source_leaf(req, &reader)
        .expect_err("used_inputs outside resolved cut must be refused");
    assert!(
        err.to_string()
            .contains("outside the resolved evidence cut"),
        "unexpected refusal message: {err}"
    );
    assert_eq!(
        err.row_name(),
        Some(frr_claim::ROW_INFORMATION_CUT_INELIGIBLE)
    );
    assert_eq!(err.refusal().unwrap().code.raw(), 250);
    eprintln!("[test 4 provenance_used_outside_cut_fails] refused cleanly: {err}");
}

/// Test 5 (`producer_access_taints_unused_input`): eligible `{a, b}`, used `{a}`,
/// `producer_access` includes an unused ShareAlike input `r` -> output lane
/// `ShareAlike`; the identical Claim with an Open-only `producer_access` -> `Open`.
#[test]
fn producer_access_taints_unused_input() {
    let (mut reader, cut, used, open_access, src_a) = MemoryEvidenceReader::standard();

    // Control: Open-only producer_access yields Open lane.
    let open_req = base_leaf_request(cut, used, open_access, src_a);
    let open_claim =
        Claim::source_leaf(open_req, &reader).expect("open producer_access constructs");
    assert_eq!(open_claim.licence().lane(), LicenceLane::Open);
    assert!(!open_claim.licence().taint().share_alike());

    // Planted LIC-3 exposure: producer_access includes an unused ShareAlike input `r`.
    let sa_access = ReadSetRef::from_digest(h(55));
    let sa_taint = Taint::new(BTreeSet::new(), true, BTreeSet::new());
    reader.producer_proofs.insert(
        sa_access,
        ProducerAccessProof::bound(sa_access, sa_taint, h(56)),
    );
    let missing_members = base_leaf_request(cut, used, sa_access, src_a);
    let err = Claim::source_leaf(missing_members, &reader)
        .expect_err("even a bound session must resolve its inputs");
    assert_eq!(err.code().unwrap().raw(), 250);
    reader
        .read_sets
        .insert(sa_access, [src_a.digest(), h(57)].into());
    let mut sa_req = base_leaf_request(cut, used, sa_access, src_a);
    sa_req.declared_taint = Taint::default(); // Used input `a` itself is Open!
    let sa_claim =
        Claim::source_leaf(sa_req, &reader).expect("ShareAlike producer_access constructs");
    assert_eq!(sa_claim.licence().lane(), LicenceLane::ShareAlike);
    assert!(sa_claim.licence().taint().share_alike());
    assert_ne!(open_claim.id(), sa_claim.id());
    eprintln!(
        "[test 5 producer_access_taints_unused_input] Open-only -> {:?}; unused SA readable -> {:?}",
        open_claim.licence().lane(),
        sa_claim.licence().lane()
    );
}

/// Test 6 (`unproved_producer_access_not_open`): when `producer_access` is not
/// bound by Waybill's adapter, the Claim cannot earn `LicenceLane::Open`.
#[test]
fn unproved_producer_access_not_open() {
    let (reader, cut, used, _open_access, src_a) = MemoryEvidenceReader::standard();
    let unbound_access = ReadSetRef::from_digest(h(66)); // Absent from reader.producer_proofs!

    let req = base_leaf_request(cut, used, unbound_access, src_a);
    let err = Claim::source_leaf(req, &reader)
        .expect_err("unproved producer_access must never earn an Open Claim");
    assert!(
        err.to_string().contains("cannot earn an Open Claim"),
        "unexpected refusal message: {err}"
    );

    // Wire-boundary hardening: deserializing a forged LicenceScope claiming
    // `Open` while `taint.share_alike == true` is rejected.
    let forged = serde_json::json!({
        "lane": "Open",
        "taint": { "attribution": [], "share_alike": true, "private": [] },
        "attribution": []
    });
    assert!(
        serde_json::from_value::<frr_claim::scope::LicenceScope>(forged).is_err(),
        "forged Open LicenceScope with share_alike taint must fail deserialization"
    );
    eprintln!("[test 6 unproved_producer_access_not_open] refused cleanly: {err}");
}

/// Regression: `GuardReceiptSet::new` canonicalizes and deduplicates witnesses
/// independent of insertion order even when `(guard, revision, outcome)` match
/// and only `stable_during` differs.
#[test]
fn guard_receipt_set_order_independent_with_same_outcome() {
    use frr_claim::provenance::{GuardReceiptSet, GuardWitness};
    use frr_claim::scope::{GuardId, GuardRevisionRef};
    use frr_core::time::{Bound, Bounds, UtcMillis};

    let g = GuardId::new(h(70), 1);
    let rev = GuardRevisionRef::new(h(71), 1);
    let out = h(72);
    let w1 = GuardWitness::new(
        g,
        rev,
        out,
        Some(
            Bounds::new(
                Bound::Closed(UtcMillis::new(100)),
                Bound::Open(UtcMillis::new(200)),
            )
            .expect("bounds w1"),
        ),
    );
    let w2 = GuardWitness::new(
        g,
        rev,
        out,
        Some(
            Bounds::new(
                Bound::Closed(UtcMillis::new(300)),
                Bound::Open(UtcMillis::new(400)),
            )
            .expect("bounds w2"),
        ),
    );

    let set_ab = GuardReceiptSet::new(vec![w1, w2, w1]);
    let set_ba = GuardReceiptSet::new(vec![w2, w1, w2]);
    assert_eq!(set_ab, set_ba, "GuardReceiptSet order must be canonical");
    assert_eq!(set_ab.len(), 2, "duplicates must collapse cleanly");
}
