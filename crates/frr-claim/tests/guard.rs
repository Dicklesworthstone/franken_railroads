//! Use-time guard tests: monitor suspension vs historical replay, caller
//! context rejection, dependency-head replacement, UU exactly-one enforcement,
//! non-leaking private refusals, and `FixtureEvidence::verify_gate_use`
//! custody/visibility checks (BD-0019.4 tests 7–9, 11–12, and 21; plan §8.2,
//! §8.3, §8.6, §40.2).

use std::collections::BTreeSet;

use frr_claim::cache::UseService;
use frr_claim::claim::{
    CanonicalClaim, ROW_CROSS_COMPANY_WALL_CODE, ROW_QUALIFICATION_MISSING_CODE,
    ROW_RECEIPT_SCOPE_MISMATCH_CODE, ROW_STALE_ANCHOR_CODE, ROW_UNIDENTIFIED_CODE,
};
use frr_claim::cut::{AsOf, CutInputManifest, InformationCut, resolve};
use frr_claim::guard::{
    ClaimGuardMeta, CurrentUseView, DependencyHeadStatus, EmitClaims, FixtureEvidence,
    FixtureGateUse, FixtureVerdict, UsePurpose,
};
use frr_claim::provenance::EvidenceRead;
use frr_claim::scope::{
    AccessScopeRef, AssessmentRef, AssetVersionRef, Availability, CalibrationStatus,
    CurrentUseViewRef, EstimandRef, LedgerPositionRef, PeriodRef, PermissionRevisionRef,
    PopulationRef, QualificationRef, QualificationStateRef, ReadSetRef, RedactionRef, RoleBinding,
    ScopeKey, SpatialSupport, SubjectRef, Support, VintageRef,
};
use frr_core::digest::ContentHash;
use frr_core::gauge_wire::CheckReceiptRef;
use frr_core::ids::{
    AnchorRef, BeliefRev, ClaimId, EvidenceCutId, PrincipalId, PrincipalKind, PrincipalRef,
    UnitRef, WorldGeneration,
};
use frr_core::lane::LicenceLane;
use frr_core::time::{DeliveryCursor, UtcMillis};

const T0: i64 = 1_750_000_000_000;

fn h(seed: u8) -> ContentHash {
    ContentHash::from_bytes([seed; 32])
}

fn principal(id: u32, seed: u8) -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(id),
        kind: PrincipalKind::Llm,
        registry_head: h(seed),
    }
}

fn scope(seed: u8) -> ScopeKey {
    ScopeKey::new(
        EstimandRef::new(h(seed), 1),
        Support::new(
            SpatialSupport::Point(SubjectRef::Asset(AssetVersionRef::new(h(seed + 1), 1))),
            PeriodRef::new(h(seed + 2), 1),
            PopulationRef::new(h(seed + 3), 1),
        ),
        VintageRef::new(h(seed + 4), 1),
        RoleBinding::NotEvidenceForFitOrScore,
    )
}

fn make_cut(ev: &mut FixtureEvidence, anchor: AnchorRef, cutoff: UtcMillis) -> EvidenceCutId {
    ev.insert_anchor(anchor, cutoff);
    ev.insert_cut_manifest(
        anchor,
        cutoff,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: anchor,
            eligible: ReadSetRef::new(h(99), 1),
            dependencies: vec![],
        },
    );
    let as_of = AsOf::new(anchor, cutoff, InformationCut::TwinRecord, None);
    let (cut, id) = resolve(&as_of, LicenceLane::Open, None, ev).expect("resolve cut");
    ev.insert_resolved_cut(id, cut, BTreeSet::new(), cutoff);
    id
}

fn make_claim(
    ev: &mut FixtureEvidence,
    cut_id: EvidenceCutId,
    body: &[u8],
    sc: ScopeKey,
    lane: LicenceLane,
    uu_term_count: u8,
) -> ClaimId {
    let canonical = CanonicalClaim::from_body(body.to_vec());
    let id = canonical.id();
    ev.insert_claim(
        canonical,
        ClaimGuardMeta {
            issued_at: cut_id,
            used_inputs: ev.resolved_cut(cut_id).unwrap().eligible(),
            scope: sc,
            unit: UnitRef::from_digest(h(50)),
            lane,
            availability: Availability::Current,
            decision_facing: true,
            uu_term_count,
            within_applicability_domain: true,
            od05_public_operator_split: false,
            freshness_window: None,
            redaction: RedactionRef::new(h(51), 1),
            qualification_state: QualificationStateRef::new(h(52), 1),
            expected_unit: None,
        },
    );
    id
}

/// Test 7 (BD-0019.4): monitor suspension stops new current use of a warmed
/// Claim, while historical replay of the earlier assessment still returns its
/// original witnesses unchanged.
#[test]
fn suspension_new_use_only() {
    let mut ev = FixtureEvidence::new();
    let anchor = AnchorRef::from_digest(h(7));
    let p = principal(7, 8);
    let sc = scope(70);
    let cutoff = UtcMillis::new(T0);
    let cut_id = make_cut(&mut ev, anchor, cutoff);
    let claim_id = make_claim(
        &mut ev,
        cut_id,
        b"claim-7-suspension",
        sc,
        LicenceLane::Open,
        1,
    );

    let ledger_v1 = LedgerPositionRef::new(h(71), 1);
    let ledger_v2 = LedgerPositionRef::new(h(72), 2);
    let view_v1 = CurrentUseViewRef::new(h(73), 1);
    let view_v2 = CurrentUseViewRef::new(h(74), 2);
    let perms = PermissionRevisionRef::new(h(75), 1);

    ev.insert_current_view(
        view_v1,
        CurrentUseView::new(
            p,
            AccessScopeRef::new(h(76), 1),
            UsePurpose::DecisionInput,
            None,
            perms,
            anchor,
            ledger_v1,
        ),
    );
    ev.insert_current_view(
        view_v2,
        CurrentUseView::new(
            p,
            AccessScopeRef::new(h(76), 1),
            UsePurpose::DecisionInput,
            None,
            perms,
            anchor,
            ledger_v2,
        ),
    );
    let qual_receipt = QualificationRef::new(h(78), 1);
    let alarm_claim = ClaimId::from_digest(h(79));
    ev.set_trusted_current_view(p, UsePurpose::DecisionInput, view_v1);
    ev.set_qualification_status(
        claim_id,
        ledger_v1,
        CalibrationStatus::Qualified {
            receipt: qual_receipt,
        },
    );

    let mut svc = UseService::new_cached();
    let use_v1 = UseService::build_current_use(
        cut_id,
        p,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        view_v1,
        UtcMillis::new(T0 + 1_000),
    );
    let initial = svc
        .assess(claim_id, &use_v1, &ev)
        .expect("initial current use passes");
    assert_eq!(initial.claim_refs(), &[claim_id]);

    // Persist the initial assessment for historical replay.
    let hist_ref = AssessmentRef::new(h(77), 1);
    ev.insert_assessment(hist_ref, initial.clone(), ledger_v1);

    // Monitor suspends qualification at ledger v2; advance trusted view to v2.
    ev.set_qualification_status(
        claim_id,
        ledger_v2,
        CalibrationStatus::Suspended {
            receipt: qual_receipt,
            alarm: alarm_claim,
        },
    );
    ev.set_trusted_current_view(p, UsePurpose::DecisionInput, view_v2);

    let use_v2 = UseService::build_current_use(
        cut_id,
        p,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        view_v2,
        UtcMillis::new(T0 + 2_000),
    );
    let err = svc
        .assess(claim_id, &use_v2, &ev)
        .expect_err("suspended qualification must block new current use");
    println!("[test 7] suspended new use refusal={}", err.code);
    assert_eq!(err.code.raw(), ROW_QUALIFICATION_MISSING_CODE);

    // Historical replay returns the original witnesses intact.
    let replay_req = UseService::build_historical_use(
        cut_id,
        p,
        UsePurpose::Render,
        sc,
        LicenceLane::Open,
        hist_ref,
    );
    let replayed = svc
        .assess(claim_id, &replay_req, &ev)
        .expect("historical replay survives monitor suspension");
    assert_eq!(replayed.witnesses(), initial.witnesses());
    assert_eq!(replayed.claim(), claim_id);
}

/// Test 8 (BD-0019.4): supplying an older `CurrentUseViewRef` or older
/// `dependency_heads` anchor in `UseContext::Current` is rejected (`RC-608`).
/// (Paired with `compile_fail` doctests in `guard.rs` proving `UseContext` is
/// not deserializable and `ClaimUse` rejects `AsOf`.)
#[test]
fn caller_context_rejected() {
    let mut ev = FixtureEvidence::new();
    let old_anchor = AnchorRef::from_digest(h(80));
    let new_anchor = AnchorRef::from_digest(h(81));
    let p = principal(8, 82);
    let sc = scope(80);
    let cutoff = UtcMillis::new(T0);
    let cut_id = make_cut(&mut ev, new_anchor, cutoff);
    ev.insert_anchor(old_anchor, UtcMillis::new(T0 - 10_000));
    ev.insert_anchor(new_anchor, cutoff);
    let claim_id = make_claim(
        &mut ev,
        cut_id,
        b"claim-8-caller-ctx",
        sc,
        LicenceLane::Open,
        1,
    );

    let perms_old = PermissionRevisionRef::new(h(83), 1);
    let perms_new = PermissionRevisionRef::new(h(84), 2);
    let old_view_ref = CurrentUseViewRef::new(h(85), 1);
    let new_view_ref = CurrentUseViewRef::new(h(86), 2);
    let stale_anchor_view_ref = CurrentUseViewRef::new(h(87), 3);

    ev.insert_current_view(
        old_view_ref,
        CurrentUseView::new(
            p,
            AccessScopeRef::new(h(88), 1),
            UsePurpose::DecisionInput,
            None,
            perms_old,
            new_anchor,
            LedgerPositionRef::new(h(89), 1),
        ),
    );
    ev.insert_current_view(
        new_view_ref,
        CurrentUseView::new(
            p,
            AccessScopeRef::new(h(88), 1),
            UsePurpose::DecisionInput,
            None,
            perms_new,
            new_anchor,
            LedgerPositionRef::new(h(89), 1),
        ),
    );
    ev.insert_current_view(
        stale_anchor_view_ref,
        CurrentUseView::new(
            p,
            AccessScopeRef::new(h(88), 1),
            UsePurpose::DecisionInput,
            None,
            perms_new,
            old_anchor,
            LedgerPositionRef::new(h(89), 1),
        ),
    );

    // Warm old_view_ref while it is still trusted, then advance trusted view
    // to new_view_ref so replaying old_view_ref proves the cache cannot serve a
    // superseded view.
    ev.set_trusted_current_view(p, UsePurpose::DecisionInput, old_view_ref);
    ev.set_trusted_dependency_head(p, UsePurpose::DecisionInput, new_anchor);

    let mut svc = UseService::new_cached();
    let stale_view_use = UseService::build_current_use(
        cut_id,
        p,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        old_view_ref,
        UtcMillis::new(T0 + 500),
    );
    svc.assess(claim_id, &stale_view_use, &ev)
        .expect("old_view_ref passes while it is the current trusted view");

    // Advance trusted view to new_view_ref.
    ev.set_trusted_current_view(p, UsePurpose::DecisionInput, new_view_ref);

    // 1. Caller attempts to replay older superseded view_ref -> rejected RC-608 (never a cache hit!).
    let err_old_view = svc
        .assess(claim_id, &stale_view_use, &ev)
        .expect_err("older CurrentUseViewRef must be rejected even after warm cache");
    println!("[test 8] old view refusal={}", err_old_view.code);
    assert_eq!(err_old_view.code.raw(), ROW_STALE_ANCHOR_CODE);

    // 2. Caller attempts to select an older anchor -> rejected RC-608.
    ev.set_trusted_current_view(p, UsePurpose::DecisionInput, stale_anchor_view_ref);
    let stale_anchor_use = UseService::build_current_use(
        cut_id,
        p,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        stale_anchor_view_ref,
        UtcMillis::new(T0 + 500),
    );
    let err_old_anchor = svc
        .assess(claim_id, &stale_anchor_use, &ev)
        .expect_err("older dependency_heads anchor must be rejected");
    println!("[test 8] old anchor refusal={}", err_old_anchor.code);
    assert_eq!(err_old_anchor.code.raw(), ROW_STALE_ANCHOR_CODE);
}

/// Test 9 (BD-0019.4): replacing a required right without changing clock or
/// qualification ledger fails current decision use (`RC-608`), while historical
/// replay survives, an undelivered correction leaves the actor's projection
/// byte-equal, and a new vintage for another week leaves the use eligible.
#[test]
fn dependency_head_replacement() {
    let mut ev = FixtureEvidence::new();
    let head_v1 = AnchorRef::from_digest(h(90));
    let head_replaced_right = AnchorRef::from_digest(h(91));
    let head_other_week = AnchorRef::from_digest(h(92));
    let p_dispatch = principal(9, 93);
    let p_actor = principal(10, 94);
    let sc = scope(90);
    let cutoff = UtcMillis::new(T0);
    let cut_id = make_cut(&mut ev, head_v1, cutoff);
    ev.insert_anchor(head_replaced_right, cutoff);
    ev.insert_anchor(head_other_week, cutoff);

    let claim_id = make_claim(
        &mut ev,
        cut_id,
        b"claim-9-dep-head",
        sc,
        LicenceLane::Open,
        1,
    );
    let ledger = LedgerPositionRef::new(h(95), 1);
    let perms = PermissionRevisionRef::new(h(96), 1);
    let caps = AccessScopeRef::new(h(97), 1);

    let view_v1 = CurrentUseViewRef::new(h(100), 1);
    let view_replaced = CurrentUseViewRef::new(h(101), 2);
    let view_other_week = CurrentUseViewRef::new(h(102), 3);
    let view_actor_undelivered = CurrentUseViewRef::new(h(103), 1);

    ev.insert_current_view(
        view_v1,
        CurrentUseView::new(
            p_dispatch,
            caps,
            UsePurpose::DecisionInput,
            None,
            perms,
            head_v1,
            ledger,
        ),
    );
    ev.insert_current_view(
        view_replaced,
        CurrentUseView::new(
            p_dispatch,
            caps,
            UsePurpose::DecisionInput,
            None,
            perms,
            head_replaced_right,
            ledger,
        ),
    );
    ev.insert_current_view(
        view_other_week,
        CurrentUseView::new(
            p_dispatch,
            caps,
            UsePurpose::DecisionInput,
            None,
            perms,
            head_other_week,
            ledger,
        ),
    );

    let actor_cursor = DeliveryCursor {
        principal: p_actor,
        generation: Some(WorldGeneration(1)),
        revision: BeliefRev(5),
    };
    ev.insert_current_view(
        view_actor_undelivered,
        CurrentUseView::new(
            p_actor,
            caps,
            UsePurpose::DecisionInput,
            Some(actor_cursor),
            perms,
            head_v1,
            ledger,
        ),
    );

    ev.set_dependency_status(claim_id, head_v1, DependencyHeadStatus::Current);
    ev.set_dependency_status(claim_id, head_replaced_right, DependencyHeadStatus::Stale);
    ev.set_dependency_status(claim_id, head_other_week, DependencyHeadStatus::Current);

    let eval_t = UtcMillis::new(T0 + 1_000);
    let mut svc = UseService::new_cached();

    // 1. Warm current guard at head_v1.
    let use_v1 = UseService::build_current_use(
        cut_id,
        p_dispatch,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        view_v1,
        eval_t,
    );
    let warmed = svc
        .assess(claim_id, &use_v1, &ev)
        .expect("initial current use passes");
    let hist_ref = AssessmentRef::new(h(104), 1);
    ev.insert_assessment(hist_ref, warmed.clone(), ledger);

    // Record actor's undelivered projection BEFORE the replacement.
    let actor_use = UseService::build_current_use(
        cut_id,
        p_actor,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        view_actor_undelivered,
        eval_t,
    );
    let actor_before_bytes = serde_json::to_vec(
        &svc.assess(claim_id, &actor_use, &ev)
            .expect("actor before replacement"),
    )
    .expect("serialize actor before");

    // 2. Replace required right (same eval_t, same ledger!) -> current decision use fails RC-608.
    let use_replaced = UseService::build_current_use(
        cut_id,
        p_dispatch,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        view_replaced,
        eval_t,
    );
    let err = svc
        .assess(claim_id, &use_replaced, &ev)
        .expect_err("replaced required right must fail current decision use");
    println!("[test 9] replaced right refusal={}", err.code);
    assert_eq!(err.code.raw(), ROW_STALE_ANCHOR_CODE);

    // 3. Historical replay survives unchanged.
    let replay_use = UseService::build_historical_use(
        cut_id,
        p_dispatch,
        UsePurpose::Render,
        sc,
        LicenceLane::Open,
        hist_ref,
    );
    let replayed = svc
        .assess(claim_id, &replay_use, &ev)
        .expect("historical replay survives replacement");
    assert_eq!(replayed, warmed);

    // 4. Undelivered correction leaves actor's projection byte-equal (CF-02).
    let mut fresh_actor_svc = UseService::new_uncached();
    let actor_after_bytes = serde_json::to_vec(
        &fresh_actor_svc
            .assess(claim_id, &actor_use, &ev)
            .expect("actor undelivered projection still valid"),
    )
    .expect("serialize actor after");
    assert_eq!(
        actor_before_bytes, actor_after_bytes,
        "undelivered correction must leave actor projection byte-equal"
    );

    // 5. New vintage for another week leaves the Claim eligible.
    let use_other_week = UseService::build_current_use(
        cut_id,
        p_dispatch,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        view_other_week,
        eval_t,
    );
    svc.assess(claim_id, &use_other_week, &ev)
        .expect("new vintage for another week must leave use eligible");
}

/// Test 11 (BD-0019.4): a decision-facing Claim with zero or two UU terms is
/// refused by Guard (3) (`RC-201`); exactly one UU term passes.
#[test]
fn uu_exactly_one() {
    let mut ev = FixtureEvidence::new();
    let anchor = AnchorRef::from_digest(h(110));
    let p = principal(11, 111);
    let sc = scope(110);
    let cutoff = UtcMillis::new(T0);
    let cut_id = make_cut(&mut ev, anchor, cutoff);

    let c_zero = make_claim(&mut ev, cut_id, b"claim-11-uu-0", sc, LicenceLane::Open, 0);
    let c_one = make_claim(&mut ev, cut_id, b"claim-11-uu-1", sc, LicenceLane::Open, 1);
    let c_two = make_claim(&mut ev, cut_id, b"claim-11-uu-2", sc, LicenceLane::Open, 2);

    let view_ref = CurrentUseViewRef::new(h(112), 1);
    ev.insert_current_view(
        view_ref,
        CurrentUseView::new(
            p,
            AccessScopeRef::new(h(113), 1),
            UsePurpose::DecisionInput,
            None,
            PermissionRevisionRef::new(h(114), 1),
            anchor,
            LedgerPositionRef::new(h(115), 1),
        ),
    );

    let req = UseService::build_current_use(
        cut_id,
        p,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        view_ref,
        UtcMillis::new(T0 + 1_000),
    );
    let mut svc = UseService::new_uncached();

    let err0 = svc
        .assess(c_zero, &req, &ev)
        .expect_err("0 UU terms must refuse");
    let err2 = svc
        .assess(c_two, &req, &ev)
        .expect_err("2 UU terms must refuse");
    svc.assess(c_one, &req, &ev)
        .expect("exactly 1 UU term must pass");

    println!("[test 11] uu=0 err={} uu=2 err={}", err0.code, err2.code);
    assert_eq!(err0.code.raw(), ROW_UNIDENTIFIED_CODE);
    assert_eq!(err2.code.raw(), ROW_UNIDENTIFIED_CODE);
}

/// Test 12 (BD-0019.4): a refusal for a private-lane input carries only code,
/// permitted count, and repair hint; no hidden `ClaimId` or private actuation
/// state appears anywhere in its serialized bytes.
#[test]
fn refusal_discloses_nothing_private() {
    let mut ev = FixtureEvidence::new();
    let anchor = AnchorRef::from_digest(h(120));
    let p = principal(12, 121);
    let sc = scope(120);
    let cutoff = UtcMillis::new(T0);
    let cut_id = make_cut(&mut ev, anchor, cutoff);

    let secret_payload = b"SECRET_ACTUATION_STATE_PARTNER_CONFIDENTIAL_TRAIN_909";
    let hidden_claim = make_claim(&mut ev, cut_id, secret_payload, sc, LicenceLane::Private, 1);

    let view_ref = CurrentUseViewRef::new(h(122), 1);
    ev.insert_current_view(
        view_ref,
        CurrentUseView::new(
            p,
            AccessScopeRef::new(h(123), 1),
            UsePurpose::Export,
            None,
            PermissionRevisionRef::new(h(124), 1),
            anchor,
            LedgerPositionRef::new(h(125), 1),
        ),
    );

    let req = UseService::build_current_use(
        cut_id,
        p,
        UsePurpose::Export,
        sc,
        LicenceLane::Open,
        view_ref,
        UtcMillis::new(T0 + 1_000),
    );
    let mut svc = UseService::new_uncached();

    let refusal = svc
        .assess(hidden_claim, &req, &ev)
        .expect_err("private Claim exported to Open lane must refuse");
    assert_eq!(refusal.code.raw(), ROW_CROSS_COMPANY_WALL_CODE);
    assert!(
        refusal.refs.is_empty(),
        "refusal must carry no hidden ClaimId refs"
    );
    assert!(
        refusal.basis.is_empty(),
        "refusal must carry no proprietary basis details"
    );

    let wire_json = serde_json::to_string(&refusal).expect("serialize refusal");
    let hidden_hex = format!("{}", hidden_claim.digest());
    println!("[test 12] sanitized refusal={wire_json}");
    assert!(
        !wire_json.contains(&hidden_hex),
        "hidden ClaimId hex leaked into refusal bytes"
    );
    assert!(
        !wire_json.contains("SECRET_ACTUATION_STATE"),
        "private actuation state leaked into refusal bytes"
    );
    assert!(
        !wire_json.contains("PARTNER_CONFIDENTIAL"),
        "private partner label leaked into refusal bytes"
    );
}

/// Test 21 (BD-0019.4): `FixtureEvidence::verify_gate_use` returns `selected`
/// verbatim when committed and visible, and refuses a decision not committed
/// by the requested ledger position or not visible to the principal.
#[test]
fn fixture_gate_use_roundtrip() {
    let mut ev = FixtureEvidence::new();
    let anchor = AnchorRef::from_digest(h(210));
    let p_allowed = principal(21, 211);
    let p_denied = principal(22, 212);
    let sc = scope(210);
    let cutoff = UtcMillis::new(T0);
    let cut_id = make_cut(&mut ev, anchor, cutoff);

    let decision = h(213);
    let use_spec = h(214);
    let subject = h(215);
    let check_a = CheckReceiptRef::new(h(216));
    let check_b = CheckReceiptRef::new(h(217));
    let selected = vec![check_a, check_b];

    let ledger_early = LedgerPositionRef::new(h(218), 5);
    let ledger_commit = LedgerPositionRef::new(h(219), 10);
    let ledger_after = LedgerPositionRef::new(h(220), 12);

    ev.insert_gate_use(FixtureGateUse {
        decision,
        use_spec,
        request_subject: subject,
        selected: selected.clone(),
        verdict: FixtureVerdict::Pass,
        committed_at: ledger_commit,
        visible_to: vec![p_allowed],
    });

    let perms = PermissionRevisionRef::new(h(221), 1);
    let caps = AccessScopeRef::new(h(222), 1);

    let view_ok = CurrentUseViewRef::new(h(223), 1);
    let view_early = CurrentUseViewRef::new(h(224), 1);
    let view_denied = CurrentUseViewRef::new(h(225), 1);

    ev.insert_current_view(
        view_ok,
        CurrentUseView::new(
            p_allowed,
            caps,
            UsePurpose::DecisionInput,
            None,
            perms,
            anchor,
            ledger_after,
        ),
    );
    ev.insert_current_view(
        view_early,
        CurrentUseView::new(
            p_allowed,
            caps,
            UsePurpose::DecisionInput,
            None,
            perms,
            anchor,
            ledger_early,
        ),
    );
    ev.insert_current_view(
        view_denied,
        CurrentUseView::new(
            p_denied,
            caps,
            UsePurpose::DecisionInput,
            None,
            perms,
            anchor,
            ledger_after,
        ),
    );

    let use_ok = UseService::build_current_use(
        cut_id,
        p_allowed,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        view_ok,
        UtcMillis::new(T0 + 1_000),
    );
    let use_early = UseService::build_current_use(
        cut_id,
        p_allowed,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        view_early,
        UtcMillis::new(T0 + 1_000),
    );
    let use_denied = UseService::build_current_use(
        cut_id,
        p_denied,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        view_denied,
        UtcMillis::new(T0 + 1_000),
    );

    // 1. Committed & visible -> returns exact selected receipts.
    let got = ev
        .verify_gate_use(decision, use_spec, subject, &use_ok)
        .expect("committed & visible gate use succeeds");
    assert_eq!(got, selected);

    // 2. Not committed by requested ledger position (5 < 10) -> refuses RC-608.
    let err_ledger = ev
        .verify_gate_use(decision, use_spec, subject, &use_early)
        .expect_err("uncommitted gate use must refuse");
    println!("[test 21] uncommitted ledger refusal={}", err_ledger.code);
    assert_eq!(err_ledger.code.raw(), ROW_STALE_ANCHOR_CODE);

    // 3. Not visible to principal -> refuses RC-303.
    let err_vis = ev
        .verify_gate_use(decision, use_spec, subject, &use_denied)
        .expect_err("invisible gate use must refuse");
    println!("[test 21] invisible principal refusal={}", err_vis.code);
    assert_eq!(err_vis.code.raw(), ROW_CROSS_COMPANY_WALL_CODE);

    // 4. Mismatched subject -> refuses RC-862.
    let err_scope = ev
        .verify_gate_use(decision, use_spec, h(250), &use_ok)
        .expect_err("mismatched subject must refuse");
    assert_eq!(err_scope.code.raw(), ROW_RECEIPT_SCOPE_MISMATCH_CODE);
}

/// Regression: historical replay refuses unauthorized other principals (fail
/// closed by default), revoked principals, `Private`->`Open` lane downgrade,
/// and `expected_scope` mismatches.
#[test]
fn historical_replay_enforces_lane_scope_and_principal_authz() {
    use frr_claim::claim::{
        ROW_ACCESS_BOUNDARY_CODE, ROW_INVALID_SUPPORT_OPERATION, lookup_row_by_name,
    };

    let mut ev = FixtureEvidence::new();
    let anchor = AnchorRef::from_digest(h(230));
    let p_owner = principal(30, 231);
    let p_other = principal(31, 232);
    let sc_a = scope(230);
    let sc_b = scope(240);
    let cutoff = UtcMillis::new(T0);

    // Resolve a Private-lane cut and warm a Private assessment for p_owner.
    ev.insert_anchor(anchor, cutoff);
    ev.insert_cut_manifest(
        anchor,
        cutoff,
        LicenceLane::Private,
        None,
        CutInputManifest {
            materialized_anchor: anchor,
            eligible: ReadSetRef::new(h(233), 1),
            dependencies: vec![],
        },
    );
    let as_of = AsOf::new(anchor, cutoff, InformationCut::TwinRecord, None);
    let (resolved, cut_id) =
        resolve(&as_of, LicenceLane::Private, None, &ev).expect("resolve private cut");
    ev.insert_resolved_cut(cut_id, resolved, BTreeSet::new(), cutoff);

    let claim_id = make_claim(
        &mut ev,
        cut_id,
        b"private-hist-claim",
        sc_a,
        LicenceLane::Private,
        1,
    );
    let view_ref = CurrentUseViewRef::new(h(234), 1);
    let ledger = LedgerPositionRef::new(h(235), 1);
    ev.insert_current_view(
        view_ref,
        CurrentUseView::new(
            p_owner,
            AccessScopeRef::new(h(236), 1),
            UsePurpose::DecisionInput,
            None,
            PermissionRevisionRef::new(h(237), 1),
            anchor,
            ledger,
        ),
    );

    let mut svc = UseService::new_uncached();
    let init_use = UseService::build_current_use(
        cut_id,
        p_owner,
        UsePurpose::DecisionInput,
        sc_a,
        LicenceLane::Private,
        view_ref,
        UtcMillis::new(T0 + 1_000),
    );
    let recorded = svc
        .assess(claim_id, &init_use, &ev)
        .expect("private initial use succeeds");
    let hist_ref = AssessmentRef::new(h(238), 1);
    ev.insert_assessment(hist_ref, recorded, ledger);

    // 1. Different principal cannot replay without explicit grant -> RC-301.
    let other_req = UseService::build_historical_use(
        cut_id,
        p_other,
        UsePurpose::Render,
        sc_a,
        LicenceLane::Private,
        hist_ref,
    );
    let err_other = svc
        .assess(claim_id, &other_req, &ev)
        .expect_err("unauthorized other principal must be refused");
    assert_eq!(err_other.code.raw(), ROW_ACCESS_BOUNDARY_CODE);

    // 2. Granting p_other allows replay; revoking blocks it again.
    ev.authorize_historical_retrieval(p_other, hist_ref);
    svc.assess(claim_id, &other_req, &ev)
        .expect("explicitly authorized principal can replay");
    ev.revoke_historical_retrieval(p_other, hist_ref);
    assert!(svc.assess(claim_id, &other_req, &ev).is_err());

    // 3. Replaying a Private assessment into an Open lane refuses RC-303.
    let open_downgrade = UseService::build_historical_use(
        cut_id,
        p_owner,
        UsePurpose::Render,
        sc_a,
        LicenceLane::Open,
        hist_ref,
    );
    let err_lane = svc
        .assess(claim_id, &open_downgrade, &ev)
        .expect_err("Private assessment replayed into Open lane must refuse");
    assert_eq!(err_lane.code.raw(), ROW_CROSS_COMPANY_WALL_CODE);

    // 4. Replaying under a mismatched expected_scope refuses RC-151.
    let wrong_scope = UseService::build_historical_use(
        cut_id,
        p_owner,
        UsePurpose::Render,
        sc_b,
        LicenceLane::Private,
        hist_ref,
    );
    let err_scope = svc
        .assess(claim_id, &wrong_scope, &ev)
        .expect_err("mismatched expected_scope must refuse");
    assert_eq!(
        err_scope.code,
        lookup_row_by_name(ROW_INVALID_SUPPORT_OPERATION)
            .expect("RC-151")
            .code
    );
}

/// Regression: missing `ClaimGuardMeta` fails closed in Guards (2)-(4) instead
/// of silently passing, and an inverted `GrantWindow` refuses cleanly without
/// panicking.
#[test]
fn missing_guard_meta_and_inverted_grant_fail_closed() {
    use frr_claim::claim::ROW_ACCESS_BOUNDARY_CODE;
    use frr_claim::guard::GrantWindow;

    let mut ev = FixtureEvidence::new();
    let anchor = AnchorRef::from_digest(h(245));
    let p = principal(35, 246);
    let sc = scope(245);
    let cutoff = UtcMillis::new(T0);
    let cut_id = make_cut(&mut ev, anchor, cutoff);

    // Insert canonical Claim WITHOUT ClaimGuardMeta.
    let bare = CanonicalClaim::from_body(b"bare-claim-no-meta".to_vec());
    let bare_id = bare.id();
    ev.insert_canonical_claim(bare);

    let perms = PermissionRevisionRef::new(h(247), 1);
    let view_ref = CurrentUseViewRef::new(h(248), 1);
    ev.insert_current_view(
        view_ref,
        CurrentUseView::new(
            p,
            AccessScopeRef::new(h(249), 1),
            UsePurpose::DecisionInput,
            None,
            perms,
            anchor,
            LedgerPositionRef::new(h(250), 1),
        ),
    );
    let req = UseService::build_current_use(
        cut_id,
        p,
        UsePurpose::DecisionInput,
        sc,
        LicenceLane::Open,
        view_ref,
        UtcMillis::new(T0 + 500),
    );
    let mut svc = UseService::new_uncached();
    let err_meta = svc
        .assess(bare_id, &req, &ev)
        .expect_err("Claim without ClaimGuardMeta must fail closed");
    assert_eq!(err_meta.code.raw(), 250);

    // Inverted GrantWindow refuses RC-301 cleanly with zero panic.
    let good_id = make_claim(
        &mut ev,
        cut_id,
        b"claim-inverted-grant",
        sc,
        LicenceLane::Open,
        1,
    );
    let inverted = GrantWindow {
        activate_at: UtcMillis::new(T0 + 5_000),
        expire_at: UtcMillis::new(T0 + 1_000),
    };
    assert!(inverted.checked_bounds().is_none());
    ev.set_grant_window(perms, p, UsePurpose::DecisionInput, good_id, inverted);
    let err_grant = svc
        .assess(good_id, &req, &ev)
        .expect_err("inverted GrantWindow must refuse without panicking");
    assert_eq!(err_grant.code.raw(), ROW_ACCESS_BOUNDARY_CODE);
}
