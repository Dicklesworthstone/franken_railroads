//! Current-use `GuardCache` tests: warm/cold parity, expiry & activation
//! two-sided stability bounds, reverse-order independence, point-only guards,
//! refusal non-caching, and principal/purpose isolation (BD-0019.4 tests 1–6
//! and 10; plan §8.2, §8.6).

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use frr_claim::cache::UseService;
use frr_claim::claim::{CanonicalClaim, ROW_ACCESS_BOUNDARY_CODE, registered_refusal_by_code};
use frr_claim::cut::{AsOf, CutInputManifest, InformationCut, resolve};
use frr_claim::guard::{
    ClaimGuard, ClaimGuardMeta, ClaimUse, CurrentUseView, FixtureEvidence, GrantWindow, UseContext,
    UsePurpose,
};
use frr_claim::provenance::{EvidenceRead, GuardWitness};
use frr_claim::scope::{
    AccessScopeRef, AssetVersionRef, Availability, CurrentUseViewRef, EstimandRef, GuardId,
    GuardRevisionRef, LedgerPositionRef, PeriodRef, PermissionRevisionRef, PopulationRef,
    QualificationStateRef, ReadSetRef, RedactionRef, RoleBinding, ScopeKey, SpatialSupport,
    SubjectRef, Support, VintageRef,
};
use frr_core::digest::{Blake3, ContentHash};
use frr_core::ids::{
    AnchorRef, ClaimId, EvidenceCutId, PrincipalId, PrincipalKind, PrincipalRef, UnitRef,
};
use frr_core::lane::LicenceLane;
use frr_core::refusal::Refusal;
use frr_core::time::{Bound, Bounds, UtcMillis};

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

struct CountingGuard {
    calls: Arc<AtomicU64>,
    stable: Option<Bounds<UtcMillis>>,
    always_refuse: bool,
}

impl ClaimGuard for CountingGuard {
    fn check(
        &self,
        _claim: ClaimId,
        _use_at: &ClaimUse,
        _evidence: &dyn EvidenceRead,
    ) -> Result<GuardWitness, Box<Refusal>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.always_refuse {
            return Err(registered_refusal_by_code(
                ROW_ACCESS_BOUNDARY_CODE,
                "transient refusal must never be cached",
                "frr-claim::test::counting_refusal",
            ));
        }
        Ok(GuardWitness::new(
            GuardId::new(Blake3::hash(b"test.counting_guard"), 1),
            GuardRevisionRef::new(h(99), 1),
            Blake3::hash(b"counting:ok"),
            self.stable,
        ))
    }
}

struct FixtureSetup {
    ev: FixtureEvidence,
    claim_id: ClaimId,
    cut_id: EvidenceCutId,
    principal: PrincipalRef,
    scope: ScopeKey,
    view_ref: CurrentUseViewRef,
    permissions: PermissionRevisionRef,
}

fn base_fixture(grant: GrantWindow) -> FixtureSetup {
    let mut ev = FixtureEvidence::new();
    let anchor = AnchorRef::from_digest(h(1));
    let p = principal(1, 2);
    let sc = scope(10);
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
    let as_of = AsOf::new(anchor, cutoff, InformationCut::TwinRecord, None);
    let (resolved_cut, cut_id) =
        resolve(&as_of, LicenceLane::Open, None, &ev).expect("resolve cut");
    ev.insert_resolved_cut(cut_id, resolved_cut, BTreeSet::new(), cutoff);

    let canonical = CanonicalClaim::from_body(b"fixture-canonical-claim-body-v1".to_vec());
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
    let view = CurrentUseView::new(
        p,
        AccessScopeRef::new(h(32), 1),
        UsePurpose::DecisionInput,
        None,
        permissions,
        anchor,
        LedgerPositionRef::new(h(33), 1),
    );
    ev.insert_current_view(view_ref, view);
    ev.set_trusted_current_view(p, UsePurpose::DecisionInput, view_ref);
    ev.set_grant_window(permissions, p, UsePurpose::DecisionInput, claim_id, grant);

    FixtureSetup {
        ev,
        claim_id,
        cut_id,
        principal: p,
        scope: sc,
        view_ref,
        permissions,
    }
}

/// Test 1 (BD-0019.4): warm/cold parity inside `stable_during`, with rebuilt
/// assessment carrying the new `evaluated_at`.
#[test]
fn warm_cold_parity() {
    let grant = GrantWindow {
        activate_at: UtcMillis::new(T0),
        expire_at: UtcMillis::new(T0 + 10_000),
    };
    let setup = base_fixture(grant);
    let calls = Arc::new(AtomicU64::new(0));
    let mut cached = UseService::with_extra_guards(
        vec![Box::new(CountingGuard {
            calls: Arc::clone(&calls),
            stable: Some(Bounds::new(Bound::Unbounded, Bound::Unbounded).expect("bounds")),
            always_refuse: false,
        })],
        true,
    );
    let mut uncached = UseService::new_uncached();

    let t1 = UtcMillis::new(T0 + 1_000);
    let t2 = UtcMillis::new(T0 + 2_500);
    let use1 = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        setup.view_ref,
        t1,
    );
    let use2 = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        setup.view_ref,
        t2,
    );

    let cold = cached
        .assess(setup.claim_id, &use1, &setup.ev)
        .expect("cold pass");
    let warm = cached
        .assess(setup.claim_id, &use2, &setup.ev)
        .expect("warm hit pass");
    let reference = uncached
        .assess(setup.claim_id, &use2, &setup.ev)
        .expect("uncached reference");

    println!(
        "[test 1] calls={} hits={} misses={}",
        calls.load(Ordering::SeqCst),
        cached.cache().expect("cache").hits(),
        cached.cache().expect("cache").misses()
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1, "warm call must hit cache");
    assert_eq!(cached.cache().expect("cache").hits(), 1);
    assert_eq!(cold.freshness(), warm.freshness());
    assert_eq!(warm.freshness(), reference.freshness());
    assert_eq!(
        warm.use_at().context(),
        &UseContext::Current {
            view: setup.view_ref,
            evaluated_at: t2,
        },
        "rebuilt assessment must carry the actual evaluated_at (t2), never earlier t1"
    );
}

/// Test 2 (BD-0019.4): grant expiring at T passes at T - 1 ms and refuses at T
/// in BOTH cached and uncached services with no ledger commit.
#[test]
fn expiry_boundary() {
    let expiry = T0 + 5_000;
    let setup = base_fixture(GrantWindow {
        activate_at: UtcMillis::new(T0),
        expire_at: UtcMillis::new(expiry),
    });

    let mut cached = UseService::new_cached();
    let mut uncached = UseService::new_uncached();

    let before = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        setup.view_ref,
        UtcMillis::new(expiry - 1),
    );
    let at_expiry = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        setup.view_ref,
        UtcMillis::new(expiry),
    );

    cached
        .assess(setup.claim_id, &before, &setup.ev)
        .expect("warm at T - 1ms passes");
    let err_cached = cached
        .assess(setup.claim_id, &at_expiry, &setup.ev)
        .expect_err("cached at T must refuse");
    let err_uncached = uncached
        .assess(setup.claim_id, &at_expiry, &setup.ev)
        .expect_err("uncached at T must refuse");

    println!(
        "[test 2] cached_err={} uncached_err={}",
        err_cached.code, err_uncached.code
    );
    assert_eq!(err_cached.code, err_uncached.code);
    assert_eq!(err_cached.code.raw(), ROW_ACCESS_BOUNDARY_CODE);
}

/// Test 3 (BD-0019.4): grant activating at T refuses at T - 1 ms (not cached),
/// passes at T, and a success warmed at T + 5 s is NEVER reused for T - 1 ms.
#[test]
fn activation_two_sided() {
    let activate = T0 + 10_000;
    let setup = base_fixture(GrantWindow {
        activate_at: UtcMillis::new(activate),
        expire_at: UtcMillis::new(activate + 60_000),
    });

    let mut cached = UseService::new_cached();

    let before = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        setup.view_ref,
        UtcMillis::new(activate - 1),
    );
    let at_t = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        setup.view_ref,
        UtcMillis::new(activate),
    );
    let after = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        setup.view_ref,
        UtcMillis::new(activate + 5_000),
    );

    assert!(cached.assess(setup.claim_id, &before, &setup.ev).is_err());
    assert!(cached.assess(setup.claim_id, &at_t, &setup.ev).is_ok());
    assert!(cached.assess(setup.claim_id, &after, &setup.ev).is_ok());

    // Now re-query T - 1 ms AFTER warming at T + 5 s: two-sided lower bound must prevent reuse!
    let err = cached
        .assess(setup.claim_id, &before, &setup.ev)
        .expect_err("success warmed at T + 5s must never be reused for T - 1ms");
    println!("[test 3] pre-activation after warm refused={}", err.code);
    assert_eq!(err.code.raw(), ROW_ACCESS_BOUNDARY_CODE);
}

/// Test 4 (BD-0019.4): issuing the pre-activation and post-activation requests
/// of test 3 in reverse order gives identical dispositions and recorded times.
#[test]
fn reverse_order_requests() {
    let activate = T0 + 10_000;
    let setup = base_fixture(GrantWindow {
        activate_at: UtcMillis::new(activate),
        expire_at: UtcMillis::new(activate + 60_000),
    });

    let req_early = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        setup.view_ref,
        UtcMillis::new(activate - 1),
    );
    let req_late = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        setup.view_ref,
        UtcMillis::new(activate + 5_000),
    );

    // Order A: early then late.
    let mut svc_a = UseService::new_cached();
    let a_early = svc_a.assess(setup.claim_id, &req_early, &setup.ev);
    let a_late = svc_a.assess(setup.claim_id, &req_late, &setup.ev);

    // Order B: late then early.
    let mut svc_b = UseService::new_cached();
    let b_late = svc_b.assess(setup.claim_id, &req_late, &setup.ev);
    let b_early = svc_b.assess(setup.claim_id, &req_early, &setup.ev);

    println!(
        "[test 4] order A vs B early err={:?} / {:?}",
        a_early.is_err(),
        b_early.is_err()
    );
    assert_eq!(a_early.err().map(|r| r.code), b_early.err().map(|r| r.code));
    assert_eq!(a_late.expect("a_late"), b_late.expect("b_late"));
}

/// Test 5 (BD-0019.4): a guard with `stable_during: None` runs fresh on every
/// call (invocation counter increments).
#[test]
fn point_only_guard_runs_fresh() {
    let setup = base_fixture(GrantWindow {
        activate_at: UtcMillis::new(T0),
        expire_at: UtcMillis::new(T0 + 60_000),
    });
    let calls = Arc::new(AtomicU64::new(0));
    let mut svc = UseService::with_extra_guards(
        vec![Box::new(CountingGuard {
            calls: Arc::clone(&calls),
            stable: None,
            always_refuse: false,
        })],
        true,
    );

    let req = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        setup.view_ref,
        UtcMillis::new(T0 + 1_000),
    );

    svc.assess(setup.claim_id, &req, &setup.ev).expect("call 1");
    svc.assess(setup.claim_id, &req, &setup.ev).expect("call 2");
    svc.assess(setup.claim_id, &req, &setup.ev).expect("call 3");

    println!(
        "[test 5] point-only guard calls={}",
        calls.load(Ordering::SeqCst)
    );
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    assert_eq!(svc.cache().expect("cache").hits(), 0);
}

/// Test 6 (BD-0019.4): a refusal followed by an unchanged retry re-invokes the
/// guard (refusals are never cached).
#[test]
fn refusal_never_cached() {
    let setup = base_fixture(GrantWindow {
        activate_at: UtcMillis::new(T0),
        expire_at: UtcMillis::new(T0 + 60_000),
    });
    let calls = Arc::new(AtomicU64::new(0));
    let mut svc = UseService::with_extra_guards(
        vec![Box::new(CountingGuard {
            calls: Arc::clone(&calls),
            stable: Some(Bounds::new(Bound::Unbounded, Bound::Unbounded).expect("bounds")),
            always_refuse: true,
        })],
        true,
    );

    let req = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        setup.view_ref,
        UtcMillis::new(T0 + 1_000),
    );

    assert!(svc.assess(setup.claim_id, &req, &setup.ev).is_err());
    assert!(svc.assess(setup.claim_id, &req, &setup.ev).is_err());
    println!(
        "[test 6] refusing guard calls={}",
        calls.load(Ordering::SeqCst)
    );
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(svc.cache().expect("cache").entry_count(), 0);
}

/// Test 10 (BD-0019.4): a second principal and `UsePurpose::Export` on the same
/// public evidence use separate cache entries with zero cross-reuse.
#[test]
fn second_principal_and_purpose() {
    let grant = GrantWindow {
        activate_at: UtcMillis::new(T0),
        expire_at: UtcMillis::new(T0 + 60_000),
    };
    let mut setup = base_fixture(grant);
    let p2 = principal(2, 42);
    let anchor = AnchorRef::from_digest(h(1));

    // Register current view for principal 2 (DecisionInput) and principal 1 (Export).
    let view_p2_ref = CurrentUseViewRef::new(h(43), 1);
    setup.ev.insert_current_view(
        view_p2_ref,
        CurrentUseView::new(
            p2,
            AccessScopeRef::new(h(32), 1),
            UsePurpose::DecisionInput,
            None,
            setup.permissions,
            anchor,
            LedgerPositionRef::new(h(33), 1),
        ),
    );
    setup
        .ev
        .set_trusted_current_view(p2, UsePurpose::DecisionInput, view_p2_ref);
    setup.ev.set_grant_window(
        setup.permissions,
        p2,
        UsePurpose::DecisionInput,
        setup.claim_id,
        grant,
    );

    let view_export_ref = CurrentUseViewRef::new(h(44), 1);
    setup.ev.insert_current_view(
        view_export_ref,
        CurrentUseView::new(
            setup.principal,
            AccessScopeRef::new(h(32), 1),
            UsePurpose::Export,
            None,
            setup.permissions,
            anchor,
            LedgerPositionRef::new(h(33), 1),
        ),
    );
    setup
        .ev
        .set_trusted_current_view(setup.principal, UsePurpose::Export, view_export_ref);
    setup.ev.set_grant_window(
        setup.permissions,
        setup.principal,
        UsePurpose::Export,
        setup.claim_id,
        grant,
    );

    let calls = Arc::new(AtomicU64::new(0));
    let mut svc = UseService::with_extra_guards(
        vec![Box::new(CountingGuard {
            calls: Arc::clone(&calls),
            stable: Some(Bounds::new(Bound::Unbounded, Bound::Unbounded).expect("bounds")),
            always_refuse: false,
        })],
        true,
    );

    let t = UtcMillis::new(T0 + 1_000);
    let req_p1 = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        setup.view_ref,
        t,
    );
    let req_p2 = UseService::build_current_use(
        setup.cut_id,
        p2,
        UsePurpose::DecisionInput,
        setup.scope,
        LicenceLane::Open,
        view_p2_ref,
        t,
    );
    let req_export = UseService::build_current_use(
        setup.cut_id,
        setup.principal,
        UsePurpose::Export,
        setup.scope,
        LicenceLane::Open,
        view_export_ref,
        t,
    );

    svc.assess(setup.claim_id, &req_p1, &setup.ev)
        .expect("p1 cold");
    svc.assess(setup.claim_id, &req_p2, &setup.ev)
        .expect("p2 must miss p1 entry");
    svc.assess(setup.claim_id, &req_export, &setup.ev)
        .expect("export must miss decision entry");

    println!(
        "[test 10] calls={} cache_entries={}",
        calls.load(Ordering::SeqCst),
        svc.cache().expect("cache").entry_count()
    );
    assert_eq!(
        calls.load(Ordering::SeqCst),
        3,
        "no cross-reuse across principal or purpose"
    );
    assert_eq!(svc.cache().expect("cache").entry_count(), 3);
}

#[test]
fn stability_intersection_agrees_with_both_windows() {
    use Bound::{Closed, Open, Unbounded};
    use frr_claim::intersect_stability;
    let a = UtcMillis::new(T0);
    let b = UtcMillis::new(T0 + 2);
    let ends = [Unbounded, Open(a), Closed(a), Open(b), Closed(b)];
    let windows: Vec<_> = ends
        .into_iter()
        .flat_map(|lo| {
            ends.into_iter()
                .filter_map(move |hi| Bounds::new(lo, hi).ok())
        })
        .collect();
    let mut pairs = 0;
    for &x in &windows {
        for &y in &windows {
            let intersection = intersect_stability(x, y);
            assert_eq!(intersection, intersect_stability(y, x));
            let mut nonempty = false;
            for offset in -1..=3 {
                let t = UtcMillis::new(T0 + offset);
                let both = x.contains(&t) && y.contains(&t);
                nonempty |= both;
                assert_eq!(
                    intersection.is_some_and(|r| r.contains(&t)),
                    both,
                    "{x:?} ∩ {y:?} at {t:?}"
                );
            }
            assert_eq!(intersection.is_some(), nonempty, "{x:?} ∩ {y:?}");
            pairs += 1;
        }
    }
    eprintln!(
        "{pairs} pairs of open, closed and unbounded stability windows checked in both orders"
    );
}
