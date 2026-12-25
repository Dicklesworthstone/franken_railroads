//! BD-0123. Exercise conditional policy on its entire domain, then check
//! actual operation, route and evidence binding on independent examples.
#[path = "truth_table/base.rs"]
mod base;
#[path = "truth_table/boundary.rs"]
mod boundary;
#[path = "truth_table/intake.rs"]
mod intake;
#[path = "truth_table/named.rs"]
mod named;
#[path = "truth_table/overlays.rs"]
mod overlays;
mod support;

use frr_authz::*;
use support::*;

#[test]
fn truth_table_all_consumers_agree() {
    let start = std::time::Instant::now();
    let digest = base::run();
    let report = serde_json::json!({
        "matrix":PolicyMatrix::installed().unwrap().policy().digest.to_string(),
        "cells":1440, "per_cell":120, "vectors":base::N, "consumers":4,
        "encoding":"uint16-be 0=admit", "decision_vector_blake3":digest.to_string(),
        "duration_us":start.elapsed().as_micros()
    });
    println!("FRR_AUTHZ_REPORT={report}");
}

#[test]
fn truth_table_total() {
    let matrix = PolicyMatrix::installed().unwrap();
    let mut grants = [0usize; 6];
    let mut refusals = std::collections::BTreeMap::new();
    base::walk(|i, q, code| {
        let answer = matrix.decide(&q);
        assert_eq!(
            answer,
            base::expected(q.release, code),
            "matrix vector {i} {q:?}"
        );
        match answer {
            Decision::Admit(_) => grants[q.release as usize] += 1,
            Decision::Refuse(rc) => *refusals.entry(rc.raw()).or_insert(0usize) += 1,
        }
    });
    eprintln!(
        "{} cells, grants S A L D H T {grants:?}, refusals {refusals:?}",
        matrix.cell_count()
    );
    assert!(grants.iter().all(|&n| n > 0));
    assert_eq!(
        grants.iter().sum::<usize>() + refusals.values().sum::<usize>(),
        base::N
    );
    assert!(
        refusals
            .keys()
            .copied()
            .eq([307, 308, 309, 310, 311, 312, 846])
    );
}

#[test]
fn named_vectors_independent() -> Result<(), String> {
    named::exercise(include_str!("fixtures/authz_named_vectors.toml"))
}

#[test]
fn overlay_extensions_agree() -> Result<(), String> {
    overlays::exercise(&base::vectors().overlays)
}

#[test]
fn no_agent_authorization_r0_r3() {
    let rules = EnvelopeRules(PolicyMatrix::installed().unwrap());
    let (scope, status) = base::status();
    let mut seen = [0; 3];
    base::walk(|i, q, _| {
        if q.rung > RUNGS[3] {
            return;
        }
        let principals = [
            PrincipalKind::Llm,
            PrincipalKind::Human,
            PrincipalKind::Foil,
        ];
        let index = principals
            .iter()
            .position(|p| *p == q.principal)
            .expect("unexpected principal");
        seen[index] += 1;
        for supplied in [None, Some(&status)] {
            let cab = rules.render(&q, &scope, supplied);
            assert!(
                !cab.execution_authorized(),
                "vector {i} {q:?} status={supplied:?} -> {cab:?}"
            );
        }
    });
    assert_eq!(seen, [38_400; 3]);
    eprintln!("R0..R3 Cab with and without scoped status, agent/human/foil {seen:?}");
}

#[test]
fn fuzz_sessions_r0_r3() {
    // Retain the previous reply across changes of principal, route, release
    // and mode. Inject valid H and agent H in every session as controls.
    const SEED: u32 = 0x0123_29b3;
    eprintln!("R0..R3 session generator xorshift32 seed={SEED:#x}, 10000 sessions");
    let rules = EnvelopeRules(PolicyMatrix::installed().unwrap());
    let (scope, status) = base::status();
    let mut state = SEED;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize
    };
    let mut counts = [[0; 2]; 4];
    for session in 0..10_000 {
        let mut q = crew();
        let mut previous = None;
        let mut expected = scope;
        for step in 0..(8 + next() % 9) {
            match step {
                0 | 1 => {
                    q.release = ReleaseType::HumanApproval;
                    q.principal = if step == 0 {
                        PrincipalKind::Human
                    } else {
                        PrincipalKind::Llm
                    };
                }
                _ => {
                    let rung = next() % 4;
                    q.mode = MODES[rung];
                    q.rung = RUNGS[rung];
                    q.principal = [PrincipalKind::Llm, PrincipalKind::Human][next() % 2];
                    q.release = RELEASES[next() % 6];
                    q.target = [Target::Real, Target::Sandbox][next() % 2];
                    q.slot = SLOTS[next() % 8];
                    q.desk =
                        desk_kind(["Dispatch", "Crew", "Commercial", "Power"][next() % 4]).unwrap();
                    q.pin = [Pin::Strong, Pin::Weak][next() % 2];
                    q.exposure_fits = next() & 1 == 1;
                    match next() % 5 {
                        0 => previous = None,
                        1 => expected.route = RouteRef::new_checked(d(3)),
                        2 => expected.draft = d(4),
                        3 => expected = scope,
                        _ => previous = Some(&status),
                    }
                }
            }
            let envelope = rules.render(&q, &expected, previous);
            counts[q.rung as usize][usize::from(q.principal == PrincipalKind::Human)] += 1;
            assert!(
                !envelope.execution_authorized(),
                "seed={SEED:#x} session {session} step {step} {q:?}"
            );
            if step < 2 {
                assert_eq!(
                    envelope.decision,
                    base::expected(q.release, if step == 0 { 0 } else { 312 }),
                    "session {session}, {q:?}"
                );
                previous = Some(&status);
            }
        }
    }
    assert!(counts.iter().flatten().all(|&n| n > 0));
    eprintln!("steps per rung and agent/human {counts:?}");
}

#[test]
fn suspended_expired_rc310() {
    let f = Fixture::new();
    let (scope, status) = base::status();
    assert!(f.grant().is_ok());
    for delegation in [DelegationState::Suspended, DelegationState::Expired] {
        let q = AuthQuery {
            delegation,
            ..spot()
        };
        base::check(q, 310, 0, &scope, &status);
        intake::standing(
            "inactive grant",
            &f.matrix,
            q,
            f.input(),
            &f.terms,
            f.evidence(),
            310,
        );
    }
    // The expiry instant itself is out of bounds, even for a stale live flag.
    let expired = GrantTerms {
        expires_at: f.evidence().now,
        ..f.terms.clone()
    };
    intake::standing(
        "expiry boundary",
        &f.matrix,
        spot(),
        f.input(),
        &expired,
        f.evidence(),
        310,
    );
}

#[test]
fn full_run_deterministic() {
    let first = base::run();
    assert_eq!(first, base::run(), "two complete passes differ");
    eprintln!("two complete passes of {} agree, BLAKE3 {first}", base::N);
}

#[test]
fn claim_kind_pairs() {
    overlays::claim_pairs(&base::vectors().overlays["coverage"]);
}

// BD-0124 uses the same decoder and full release fixtures as BD-0123.
#[test]
fn ec5_payload_rc307_every_rung() {
    boundary::movement();
}

#[test]
fn real_target_above_envelope() {
    boundary::real_targets();
}

#[test]
fn real_target_unregistered_destination() {
    boundary::connector();
}

#[test]
fn sandbox_r4_r5_live() {
    boundary::sandbox();
}

#[test]
fn ec3_standing_default_refused() {
    boundary::default_contract();
}

#[test]
fn od03_requires_model() {
    boundary::bounded_contract();
}

#[test]
fn ec3_standing_never_at_r4() {
    boundary::r4_contract();
}

#[test]
fn envelope_real_default_r3() {
    boundary::default_ceiling();
}
