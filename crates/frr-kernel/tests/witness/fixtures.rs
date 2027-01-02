//! Synthetic inputs. No jurisdictional fact is inferred from these numbers.
use super::yard::*;
use frr_assets::HandBrakeState;
use frr_core::{
    Blake3, ContentHash,
    key::{ConsistRevision, EntityKey, GrantId, LawVersionId, SegId},
    service::{EvidenceId, EvidenceRef},
};
use frr_crew::hos::LocRef;
use frr_kernel::{authority::*, legal::*};
use frr_net_schema::{GradeSupport, MethodCardId, ProfileDigest};
use frr_yard::event::BrakeTestId;
use std::collections::{BTreeMap, BTreeSet};

pub fn card(seed: u8) -> Blake3 {
    Blake3::hash(&[seed])
}
pub fn grant(n: u64) -> GrantId {
    GrantId::new_checked(n)
}
pub fn sight(mm: u64) -> VisibilityBasis {
    VisibilityBasis::restricted(mm, at(4))
}
pub fn interval(holder: EntityKey, from: u64, len: u64, moving: bool, ms: i64) -> OccupiedInterval {
    OccupiedInterval {
        unit: u(6),
        holder,
        from_mm: from,
        to_mm: from + len,
        moving,
        as_of: at(ms),
    }
}
pub fn cut() -> EntityKey {
    key(5, 42)
}
pub fn car() -> EntityKey {
    key(3, 12)
}
pub fn report(w: &mut AuthorityWorld, ms: i64, r: TrackReport) -> Vec<Recheck> {
    w.report_track(at(ms), u(6), r).unwrap()
}
pub fn follower(
    plan: StopPlan,
    visibility: VisibilityBasis,
    gap: Option<u64>,
) -> (AuthorityWorld, AuthorityRequest) {
    let mut w = world();
    let req = ask(&mut w, 1, &[6]);
    assert!(
        report(
            &mut w,
            2,
            TrackReport::Position(interval(req.train.key(), 0, 500_000, true, 2))
        )
        .is_empty()
    );
    report(&mut w, 3, TrackReport::Approach(req.train, plan));
    report(&mut w, 4, TrackReport::Visibility(visibility));
    if let Some(d) = gap {
        report(
            &mut w,
            5,
            TrackReport::Position(interval(cut(), 500_000 + d, 100_000, false, 5)),
        );
    }
    (w, req)
}

pub fn rule(n: u32) -> LawVersionId {
    LawVersionId::new_checked(n)
}
pub fn operative() -> HandBrakeState {
    HandBrakeState::Operative {
        evidence: EvidenceRef {
            id: EvidenceId::new(5),
            version: 1,
        },
    }
}
pub fn site() -> RuleView {
    RuleView {
        as_of: at(2),
        site: interval(cut(), 700_000, 100_000, false, 1),
        location: LocRef::OnLine(SegId::new_checked(2)),
        track: SecurementSite::Line,
        consist: ConsistRevision {
            train: train(1).key(),
            rev: 7,
            digest: card(81),
        },
        grade: GradeEnvelope {
            profile: ProfileDigest([73; 32]),
            max_grade_ppm: 8000,
            support: GradeSupport::Reconstructed {
                method: MethodCardId::from_digest(ContentHash::hash(b"yard grade")),
                smoothing_m: 100,
            },
        },
        air: AirState::PipeVented,
        brakes: BTreeMap::from([(car(), operative())]),
        qualified: BTreeSet::from([key(8, 1), key(8, 2)]),
        device: None,
        pih: false,
        loaded_hazmat_tanks: 0,
        condition: card(12),
        rules: SecurementRules {
            versions: vec![rule(1), rule(2)],
            procedure: rule(1),
            grade_limit_ppm: 10_000,
            minimum: 1,
            qualified: 1,
            per_brake_ms: 8_000,
            verification_ms: 12_000,
            emergency_exception: None,
            alternative: None,
            special: None,
        },
    }
}
pub fn proof(v: &RuleView) -> SecurementProof {
    let work = securement_work(&v.site, &v.consist, v).unwrap();
    SecurementProof {
        id: SecurementId(5),
        consist: v.consist,
        site: v.site,
        grade: v.grade,
        means: work.means,
        verification: Some(SecurementVerification {
            procedure: work.procedure,
            by: work.employees,
            at: at(3),
            air_released_hold: true,
        }),
        air: v.air,
        rules: v.rules.versions.clone(),
        adequacy: HoldingAdequacy::NotModelled,
        committed: at(4),
    }
}
pub fn secured() -> (AuthorityWorld, RuleView, SecurementProof) {
    let mut w = world();
    let view = site();
    let p = proof(&view);
    w.report_securement(at(2), view.clone()).unwrap();
    let result = w.unattend(at(5), cut(), &p).unwrap();
    assert!(result.compliant);
    assert_eq!(result.adequate, None);
    assert_eq!(w.securement().current(cut()), Some(&p));
    (w, view, p)
}
pub fn release() -> SecurementRelease {
    SecurementRelease {
        proof: SecurementId(5),
        at: at(8),
        charged: PneumaticChargeEvidence::Test(BrakeTestId(10)),
    }
}
