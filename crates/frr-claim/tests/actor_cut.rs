//! BD-0020 (MF-2): per-principal actor eligibility, tests `actor_*` 1-12. Mutants (test 13):
//! mut-mf2-admit-at-publication (tests 1, 10), mut-mf2-equal-ts-beyond-cursor (test 9),
//! mut-mf2-single-availability-time (tests 8, 10).

use std::collections::BTreeSet;

use frr_claim::cache::UseService;
use frr_claim::claim::{CanonicalClaim, ROW_ACCESS_BOUNDARY_CODE};
use frr_claim::cut::{
    AsOf, CutInputManifest, DatumVisibility, InformationCut, ROW_INFORMATION_CUT_INELIGIBLE,
    ReplayTarget, VisibilityBasisView, actor_eligibility, resolve,
};
use frr_claim::guard::{ClaimGuardMeta, CurrentUseView, FixtureEvidence, GrantWindow, UsePurpose};
use frr_claim::scope::{
    AccessScopeRef, AssetVersionRef, Availability, CurrentUseViewRef, EstimandRef,
    LedgerPositionRef, PeriodRef, PermissionRevisionRef, PopulationRef, QualificationStateRef,
    ReadSetRef, RedactionRef, RoleBinding, ScopeKey, SpatialSupport, SubjectRef, Support,
    VintageRef, VisibilityRelationRef,
};
use frr_core::digest::ContentHash;
use frr_core::ids::{
    AnchorRef, BeliefRev, PrincipalId, PrincipalKind, PrincipalRef, UnitRef, WorldGeneration,
    WorldId,
};
use frr_core::lane::LicenceLane;
use frr_core::time::{DeliveryCursor, Tick, UtcMillis};

const T0: i64 = 1_750_000_000_000;
const HOUR: i64 = 3_600_000;

fn h(seed: u8) -> ContentHash {
    ContentHash::from_bytes([seed; 32])
}

fn principal(id: u32) -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(id),
        kind: PrincipalKind::Llm,
        registry_head: h(200),
    }
}

fn cursor(p: u32, generation: Option<u64>, revision: u64) -> DeliveryCursor {
    DeliveryCursor {
        principal: principal(p),
        generation: generation.map(WorldGeneration),
        revision: BeliefRev(revision),
    }
}

fn actor(p: u32, delivery: Option<DeliveryCursor>) -> InformationCut {
    InformationCut::Actor {
        principal: principal(p),
        visibility: VisibilityRelationRef::new(h(7), 1),
        delivery,
    }
}

fn sim(generation: u64) -> ReplayTarget {
    ReplayTarget {
        world: Some(WorldId::new(1)),
        generation: Some(WorldGeneration(generation)),
        simulation: true,
    }
}

const LIVE: ReplayTarget = ReplayTarget {
    world: None,
    generation: None,
    simulation: false,
};

fn witnessed(c: DeliveryCursor, tick: i64) -> VisibilityBasisView {
    VisibilityBasisView::Cursor {
        witnessed: c,
        tick: Tick::new(tick),
    }
}

fn datum(seed: u8, published: i64, deliveries: Vec<(DeliveryCursor, i64)>) -> DatumVisibility {
    DatumVisibility {
        datum: h(seed),
        published: Tick::new(published),
        deliveries: deliveries
            .into_iter()
            .map(|(c, t)| (c, Tick::new(t)))
            .collect(),
        dated: Vec::new(),
    }
}

fn refused(r: Result<frr_claim::cut::ActorEligible, frr_claim::claim::ClaimRefusal>, what: &str) {
    let err = r.expect_err(what);
    eprintln!("{what}: {err:?}");
    assert_eq!(
        err.row_name(),
        Some(ROW_INFORMATION_CUT_INELIGIBLE),
        "{what}"
    );
}

/// Test 1.
#[test]
fn actor_cursor_same_principal_generation() {
    let dep = datum(1, 100, vec![(cursor(1, Some(3), 7), 700)]);
    let at7 = actor_eligibility(
        &actor(1, Some(cursor(1, Some(3), 7))),
        &sim(3),
        Some(&witnessed(cursor(1, Some(3), 7), 700)),
        UtcMillis::new(T0),
    )
    .unwrap();
    let at6 = actor_eligibility(
        &actor(1, Some(cursor(1, Some(3), 6))),
        &sim(3),
        Some(&witnessed(cursor(1, Some(3), 7), 700)),
        UtcMillis::new(T0),
    )
    .unwrap();
    eprintln!(
        "delivered at revision 7: cursor 7 admits {}, cursor 6 admits {}",
        at7.admits(&dep),
        at6.admits(&dep)
    );
    assert!(at7.admits(&dep));
    assert!(
        !at6.admits(&dep),
        "the cursor bounds the actor's information set"
    );
}

/// Test 2.
#[test]
fn actor_cursor_foreign_principal() {
    refused(
        actor_eligibility(
            &actor(1, Some(cursor(2, Some(3), 5))),
            &sim(3),
            Some(&witnessed(cursor(1, Some(3), 9), 900)),
            UtcMillis::new(T0),
        ),
        "P2's cursor offered for P1's cut",
    );
}

/// Test 3.
#[test]
fn actor_cursor_foreign_generation() {
    refused(
        actor_eligibility(
            &actor(1, Some(cursor(1, Some(3), 5))),
            &sim(4),
            Some(&witnessed(cursor(1, Some(3), 9), 900)),
            UtcMillis::new(T0),
        ),
        "generation 3 cursor for a generation 4 replay",
    );
}

/// Test 4.
#[test]
fn actor_cursor_not_witnessed() {
    refused(
        actor_eligibility(
            &actor(1, Some(cursor(1, Some(3), 12))),
            &sim(3),
            Some(&witnessed(cursor(1, Some(3), 9), 900)),
            UtcMillis::new(T0),
        ),
        "a cursor beyond the witnessed delivery position",
    );
}

/// Test 5.
#[test]
fn actor_dated_with_cursor_refused() {
    refused(
        actor_eligibility(
            &actor(1, Some(cursor(1, None, 5))),
            &LIVE,
            Some(&VisibilityBasisView::Dated(vec![])),
            UtcMillis::new(T0),
        ),
        "Dated basis with a cursor offered",
    );
}

/// Test 6.
#[test]
fn actor_dated_in_simulation_refused() {
    refused(
        actor_eligibility(
            &actor(1, None),
            &sim(3),
            Some(&VisibilityBasisView::Dated(vec![])),
            UtcMillis::new(T0),
        ),
        "Dated basis in a simulation cut",
    );
}

/// Test 7.
#[test]
fn actor_no_basis_refused() {
    refused(
        actor_eligibility(&actor(1, None), &LIVE, None, UtcMillis::new(T0)),
        "neither basis",
    );
}

/// Test 8: the correction is dated visible to desk A at cutoff - 1 h and to desk B at cutoff + 1 h.
#[test]
fn actor_dated_correction_desks_a_b() {
    let cutoff = UtcMillis::new(T0);
    let (a, b) = (principal(11), principal(12));
    let original = DatumVisibility {
        datum: h(40),
        published: Tick::new(0),
        deliveries: vec![],
        dated: vec![
            (a, UtcMillis::new(T0 - 48 * HOUR)),
            (b, UtcMillis::new(T0 - 48 * HOUR)),
        ],
    };
    let corrected = DatumVisibility {
        datum: h(41),
        published: Tick::new(0),
        deliveries: vec![],
        dated: vec![
            (a, UtcMillis::new(T0 - HOUR)),
            (b, UtcMillis::new(T0 + HOUR)),
        ],
    };
    let desk_a = actor_eligibility(
        &actor(11, None),
        &LIVE,
        Some(&VisibilityBasisView::Dated(vec![])),
        cutoff,
    )
    .unwrap();
    let desk_b = actor_eligibility(
        &actor(12, None),
        &LIVE,
        Some(&VisibilityBasisView::Dated(vec![])),
        cutoff,
    )
    .unwrap();
    eprintln!(
        "A: corrected {} | B: corrected {} original {}",
        desk_a.admits(&corrected),
        desk_b.admits(&corrected),
        desk_b.admits(&original)
    );
    assert!(
        desk_a.admits(&corrected),
        "desk A sees the corrected version"
    );
    assert!(
        !desk_b.admits(&corrected),
        "desk B does not see the correction before its dated visibility"
    );
    assert!(
        desk_b.admits(&original),
        "desk B still sees the earlier version"
    );
}

/// Test 9: two deliveries at tick 1000 with revisions 4 and 5.
#[test]
fn actor_same_tick_order() {
    let first = datum(50, 900, vec![(cursor(1, None, 4), 1000)]);
    let second = datum(51, 900, vec![(cursor(1, None, 5), 1000)]);
    let e = actor_eligibility(
        &actor(1, Some(cursor(1, None, 4))),
        &LIVE,
        Some(&witnessed(cursor(1, None, 5), 1000)),
        UtcMillis::new(T0),
    )
    .unwrap();
    assert!(e.admits(&first));
    assert!(
        !e.admits(&second),
        "equal ticks are ordered by revision, never by arrival"
    );
}

/// Test 10: one report delivered to carrier X at revision 2 and to carrier Y at revision 9.
#[test]
fn actor_bilateral_report() {
    let report = datum(
        60,
        100,
        vec![(cursor(21, None, 2), 200), (cursor(22, None, 9), 900)],
    );
    let y = actor_eligibility(
        &actor(22, Some(cursor(22, None, 8))),
        &LIVE,
        Some(&witnessed(cursor(22, None, 8), 800)),
        UtcMillis::new(T0),
    )
    .unwrap();
    let x = actor_eligibility(
        &actor(21, Some(cursor(21, None, 2))),
        &LIVE,
        Some(&witnessed(cursor(21, None, 2), 200)),
        UtcMillis::new(T0),
    )
    .unwrap();
    eprintln!(
        "Y at revision 8 admits {} | X at revision 2 admits {}",
        y.admits(&report),
        x.admits(&report)
    );
    assert!(
        !y.admits(&report),
        "Y has not been delivered the report by revision 8"
    );
    assert!(x.admits(&report));
}

fn grant_fixture() -> (
    FixtureEvidence,
    frr_core::ids::ClaimId,
    frr_core::ids::EvidenceCutId,
    PrincipalRef,
    ScopeKey,
    CurrentUseViewRef,
) {
    let mut ev = FixtureEvidence::new();
    let anchor = AnchorRef::from_digest(h(1));
    let p = principal(1);
    let sc = ScopeKey::new(
        EstimandRef::new(h(10), 1),
        Support::new(
            SpatialSupport::Point(SubjectRef::Asset(AssetVersionRef::new(h(11), 1))),
            PeriodRef::new(h(12), 1),
            PopulationRef::new(h(13), 1),
        ),
        VintageRef::new(h(14), 1),
        RoleBinding::NotEvidenceForFitOrScore,
    );
    let cutoff = UtcMillis::new(T0);
    ev.insert_anchor(anchor, cutoff);
    ev.insert_cut_manifest(
        anchor,
        cutoff,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: anchor,
            eligible: ReadSetRef::new(h(3), 1),
            dependencies: vec![],
        },
    );
    let (resolved, cut_id) = resolve(
        &AsOf::new(anchor, cutoff, InformationCut::TwinRecord, None),
        LicenceLane::Open,
        None,
        &ev,
    )
    .expect("cut");
    ev.insert_resolved_cut(cut_id, resolved, BTreeSet::new(), cutoff);
    let canonical = CanonicalClaim::from_body(b"bd-0020-grant-claim".to_vec());
    let claim_id = canonical.id();
    ev.insert_claim(
        canonical,
        ClaimGuardMeta {
            issued_at: cut_id,
            used_inputs: ReadSetRef::new(h(3), 1),
            scope: sc,
            unit: UnitRef::from_digest(h(20)),
            lane: LicenceLane::Open,
            availability: Availability::Current,
            decision_facing: true,
            uu_term_count: 1,
            within_applicability_domain: true,
            od05_public_operator_split: false,
            freshness_window: None,
            redaction: RedactionRef::new(h(21), 1),
            qualification_state: QualificationStateRef::new(h(22), 1),
            expected_unit: None,
        },
    );
    let permissions = PermissionRevisionRef::new(h(30), 1);
    let view_ref = CurrentUseViewRef::new(h(31), 1);
    ev.insert_current_view(
        view_ref,
        CurrentUseView::new(
            p,
            AccessScopeRef::new(h(32), 1),
            UsePurpose::DecisionInput,
            None,
            permissions,
            anchor,
            LedgerPositionRef::new(h(33), 1),
        ),
    );
    ev.set_trusted_current_view(p, UsePurpose::DecisionInput, view_ref);
    ev.set_grant_window(
        permissions,
        p,
        UsePurpose::DecisionInput,
        claim_id,
        GrantWindow {
            activate_at: UtcMillis::new(T0),
            expire_at: UtcMillis::new(T0 + 100_000),
        },
    );
    (ev, claim_id, cut_id, p, sc, view_ref)
}

/// Test 11: a warm success, then a grant withdrawal, refuses on the warm and the cold path.
#[test]
fn actor_withdrawn_grant_warm_hit() {
    let (mut ev, claim, cut, p, sc, view) = grant_fixture();
    let use_at = |t: i64| {
        UseService::build_current_use(
            cut,
            p,
            UsePurpose::DecisionInput,
            sc,
            LicenceLane::Open,
            view,
            UtcMillis::new(t),
        )
    };
    let mut cached = UseService::with_extra_guards(vec![], true);
    cached
        .assess(claim, &use_at(T0 + 1_000), &ev)
        .expect("cold success");
    cached
        .assess(claim, &use_at(T0 + 2_000), &ev)
        .expect("warm success");
    ev.withdraw_grant(p, cut);
    let warm = cached
        .assess(claim, &use_at(T0 + 3_000), &ev)
        .expect_err("withdrawn grant on the warm path");
    let cold = UseService::new_uncached()
        .assess(claim, &use_at(T0 + 3_000), &ev)
        .expect_err("withdrawn grant on the cold path");
    eprintln!(
        "warm: {} | cold: {}",
        warm.code.code_string(),
        cold.code.code_string()
    );
    for r in [&warm, &cold] {
        assert_eq!(r.code.raw(), ROW_ACCESS_BOUNDARY_CODE);
        assert_eq!(r.code.hundreds(), 3, "authority-and-walls family");
    }
}

/// Test 12.
#[test]
fn actor_cut_ids_differ_by_position() {
    let mut ev = FixtureEvidence::new();
    let anchor = AnchorRef::from_digest(h(1));
    let cutoff = UtcMillis::new(T0);
    ev.insert_anchor(anchor, cutoff);
    ev.insert_actor_basis(
        principal(1),
        VisibilityRelationRef::new(h(7), 1),
        VisibilityBasisView::Cursor {
            witnessed: cursor(1, None, 5),
            tick: Tick::new(1000),
        },
    );
    ev.insert_read_set(ReadSetRef::new(h(3), 1), BTreeSet::new());
    let manifest = CutInputManifest {
        materialized_anchor: anchor,
        eligible: ReadSetRef::new(h(3), 1),
        dependencies: vec![],
    };
    let id_at = |rev: u64, ev: &mut FixtureEvidence| {
        let as_of = AsOf::new(anchor, cutoff, actor(1, Some(cursor(1, None, rev))), None);
        ev.insert_actor_inputs(&as_of, LicenceLane::Open, None, manifest.clone());
        resolve(&as_of, LicenceLane::Open, None, ev)
            .expect("actor cut")
            .1
    };
    let (a4, a5, again) = (id_at(4, &mut ev), id_at(5, &mut ev), id_at(4, &mut ev));
    eprintln!("revision 4 {a4:?} | revision 5 {a5:?}");
    assert_ne!(a4, a5, "two delivery positions are two information sets");
    assert_eq!(
        a4, again,
        "the same actor and revision re-resolve to the same id"
    );
}
