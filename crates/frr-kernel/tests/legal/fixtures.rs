//! The authority fixtures use decoded network data and the production
//! operating-leg admission, coverage and reservation implementations.
use frr_claim::{EvidenceColour, TimeBound, ValidWindow};
use frr_core::{
    ContentHash,
    ids::{ClaimId, ScenarioEpochId},
    key::{EntityKindRegistry, RailroadId, SegId, UnitId},
    quantity::Mm,
    time::{TickInterval, UtcMillis},
};
use frr_kernel::{EntityKey, EventKey, Phase, Tick, authority::*, legal::*};
use frr_mow::MovementClassSet;
use frr_net_schema::{
    AuthorityRegime, BlockProtection, ControlState, Dim, Enforcement, InterlockingSchema, Known,
    OperatingStatus, PtcEvidence, ScopedRuleReceiptRef, SignalPresentation, SpanRef, Tri,
    TwinVersion, rights::*,
};
use std::collections::BTreeSet;

pub const LEN: u64 = 2_000_000;
pub fn key(kind: u8, serial: u64) -> EntityKey {
    let table = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(table.kind(kind).unwrap(), serial).unwrap()
}
pub fn train(n: u64) -> TrainKey {
    TrainKey::try_from(key(2, n)).unwrap()
}
pub fn t(ms: i64) -> Tick {
    Tick::new(ms)
}
pub fn at(ms: i64) -> EventKey {
    EventKey {
        t: t(ms),
        round: 0,
        phase: Phase::Grant,
        target: key(1, 1),
        origin: key(1, 1),
        oseq: 1,
    }
}
pub fn u(id: u32) -> UnitId {
    UnitId::new_checked(id)
}
pub fn carrier(n: u32) -> RailroadId {
    RailroadId::new_checked(n)
}
pub fn hash(seed: u8) -> ContentHash {
    ContentHash::hash(&[seed])
}
pub fn net() -> TwinVersion {
    TwinVersion {
        seq: 3,
        root: hash(3),
    }
}
pub fn epoch() -> ScenarioEpochId {
    ScenarioEpochId::new_checked(hash(7))
}
pub fn span(n: u32, x: u64, y: u64) -> SpanRef {
    let mut b = b"frr.net.span.v1\0".to_vec();
    b.extend(u128::from(n).to_be_bytes());
    b.extend([2; 32]);
    b.push(0);
    b.extend(x.to_be_bytes());
    b.extend(y.to_be_bytes());
    b.extend([1, 1]);
    SpanRef::from_bytes(&b).unwrap()
}
pub fn dim<T>(value: T) -> Dim<T> {
    Dim {
        value: Known::Known(value),
        status: OperatingStatus::InService,
        evidence: vec![ClaimId::new_checked(hash(8))],
        valid: ValidWindow::new(
            TimeBound::Exact(UtcMillis::new(-10)),
            TimeBound::Exact(UtcMillis::new(10_000)),
        )
        .unwrap(),
    }
}
pub fn control() -> ControlState {
    ControlState {
        authority: dim(AuthorityRegime::SignalIndication),
        protection: dim(BlockProtection::Traffic),
        signals: dim(SignalPresentation::Wayside),
        interlocking: dim(InterlockingSchema::ControlledPoints),
        enforcement: dim(Enforcement {
            ptc: PtcEvidence {
                installed: Tri::Yes,
                operational: Tri::Yes,
                approved_for: Some(ScopedRuleReceiptRef(frr_core::key::Sha256([2; 32]))),
            },
            cab_ats_atc: Tri::No,
        }),
    }
}

pub fn track(n: u32) -> Track {
    let shared = matches!(n, 4 | 5 | 6);
    let siding = matches!(n, 4 | 5 | 7);
    let mut control = control();
    if shared {
        control.authority = dim(AuthorityRegime::YardLimits);
    }
    let mut unit = AuthorityUnit {
        id: u(n),
        length_mm: LEN,
        tracks: if shared { 3 } else { 1 },
        control,
        method: MethodOfOperation::Unresolved,
        method_colour: EvidenceColour::Unrated,
        capacity: if shared { 3 } else { 1 },
        aspect_class: AspectClass::ThreeAspect,
        dispatcher: carrier(1),
        ptc: PtcTerritory::Unknown,
        timing_segment: SegId::new_checked(if shared {2} else {n}),
        coverage: ResourceCoverage {
            spans: vec![span(n, 0, LEN)],
            valid: VersionRange {
                from: 2,
                to: Some(4),
            },
        },
    };
    unit.refresh_projection([EvidenceColour::Estimated; 5]);
    Track {
        unit,
        clear_length: Mm::new(LEN),
        usage: if siding {
            TrackUse::Siding
        } else if shared {
            TrackUse::Yard
        } else {
            TrackUse::Through
        },
    }
}

pub fn rules(tracks: Vec<Track>) -> AuthorityRules {
    AuthorityRules::new(
        net(),
        OperatingClock {
            epoch: epoch(),
            tick_zero: UtcMillis::new(0),
        },
        tracks,
        vec![SegmentLayout {
            ends: SegmentSpec {
                id: SegId::new_checked(1),
                forward_exit: u(4),
                reverse_exit: u(5),
            },
            units: vec![u(1), u(2), u(3)],
        }],
        vec![RouteLock {
            interlocking: IlId(1),
            conflict_set: BTreeSet::from([u(8), u(9)]),
        }],
    )
    .unwrap()
}
/// The synthetic yard uses the shortline's actual stop row. No
/// floating-point integration or estimated duration is used by the guard.
pub fn stop_plan() -> StopPlan {
    use frr_core::timing::{AdhesionClass,BoundUse,ExitState,TrainClassId};
    let table=super::shortline::filed_table();
    let pin=super::shortline::PIN.parse().unwrap();
    let &(key,_,_)=table.bounds.iter().find(|(k,p,_)|
        k.seg==SegId::new_checked(2) && k.class==TrainClassId(3) && k.adhesion==AdhesionClass::DRY
        && k.exit==ExitState::Stop && *p==BoundUse::Stopping).unwrap();
    let row=TimingRows::read(&table,pin).unwrap().lookup(key,BoundUse::Stopping).unwrap();
    StopPlan{row,max_mm_s:6700,min_decel_mm_s2:300,reaction_ms:10000,error_mm:0,
        classes:MovementClassSet(1),basis:SeparationBasis::Intervals}
}

/// Each 500 m train has an independent reserved interval. The 200 m
/// gaps exceed the tested follower stopping distance of 141,817 mm.
pub fn protect(w:&mut AuthorityWorld,id:u32,count:u64){
    let plan=stop_plan();
    let mut k=at(5);
    let unit=u(id);
    w.report_track(k,unit,TrackReport::Visibility(VisibilityBasis::restricted(400_000,k))).unwrap();
    for i in 0..count{
        let from_mm=i*700_000;
        let train=train(i+1);
        k.oseq+=1;
        w.report_track(k,unit,TrackReport::Position(OccupiedInterval{unit,holder:train.key(),from_mm,to_mm:from_mm+500_000,moving:true,as_of:k})).unwrap();
        k.oseq+=1;
        w.report_track(k,unit,TrackReport::Approach(train,plan)).unwrap();
    }
}

pub fn world() -> AuthorityWorld {
    AuthorityWorld::new(rules((1..=12).map(track).collect()))
}

pub fn movement(units: &[u32]) -> OperatingMove {
    movement_until(units,t(500))
}
pub fn movement_until(units:&[u32],clear_by:Tick)->OperatingMove {
    let path = units
        .iter()
        .copied()
        .map(|n| PathStep {
            unit: u(n),
            direction: Direction::Forward,
            path: vec![DirectedSpan {
                span: span(n, 0, LEN),
                direction: TravelDirection::Increasing,
            }],
            stand_clear: matches!(n, 4 | 5 | 7),
            dispatcher: carrier(1),
            authority: if matches!(n, 4 | 5 | 6) {
                AuthorityRegime::YardLimits
            } else {
                AuthorityRegime::SignalIndication
            },
            signal_clear: true,
        })
        .collect::<Vec<_>>();
    let route = path
        .iter()
        .flat_map(|p| p.path.iter().copied())
        .collect::<Vec<_>>();
    let permission = OperatingPermission::new(PermissionSpec {
        id: RightId::new(1),
        kind: OperatingRightKind::DirectOperation,
        operating_carrier: carrier(2),
        commercial_carrier: None,
        route: route.clone(),
        actions: BTreeSet::from([OperatingAction::Transit, OperatingAction::Pickup]),
        traffic: BTreeSet::from(["grain".to_owned()]),
        valid: TickInterval::new(t(0),clear_by).unwrap(),
        endpoint_constraints: vec![],
        evidence: ScenarioRightsEvidence {
            declaration: hash(23),
            epoch: epoch(),
        },
    })
    .unwrap();
    let leg = OperatingLeg::new(
        LegSpec {
            id: OperatingLegId::new(2),
            operating_carrier: carrier(2),
            commercial_carrier: None,
            route,
            action: OperatingAction::Transit,
            traffic: "grain".into(),
            window: TickInterval::new(t(0),clear_by).unwrap(),
            leg_endpoints: None,
            shipment_endpoints: None,
        },
        permission,
    )
    .unwrap();
    OperatingMove {
        leg,
        operating_carrier: carrier(2),
        commercial_carrier: None,
        traffic: "grain".into(),
        action: OperatingAction::Transit,
        leg_endpoints: None,
        shipment_endpoints: None,
        path,
        class: MovementClassSet(1),
        length_mm: 500_000,
        clear_by,
        cut: None,
    }
}
pub fn issue(w: &mut AuthorityWorld, n: u64, m: OperatingMove) -> AuthorityRequest {
    let req = AuthorityRequest {
        train: train(n),
        units: m.path.iter().map(|s| s.unit).collect(),
        purpose: Purpose::Run,
    };
    let limit = EnforcementLimit {
        through: m.path.len(),
        expires: t(500),
    };
    w.issue(
        at(i64::try_from(n).unwrap()),
        train(n),
        m,
        Some(limit),
        None,
    )
    .unwrap();
    req
}
pub fn ask(w: &mut AuthorityWorld, n: u64, units: &[u32]) -> AuthorityRequest {
    issue(w, n, movement(units))
}
pub fn set(w: &AuthorityWorld, ms: i64, reqs: &[AuthorityRequest]) -> LegalSet {
    legal_set(&w.view(at(ms)).unwrap(), reqs, w.rules())
}
pub fn refused(w: &mut AuthorityWorld, ms: i64, req: &AuthorityRequest) -> PrivateReason {
    let before = w.clone();
    let preview = set(w, ms, std::slice::from_ref(req));
    let reason = w.reserve(at(ms), req).unwrap_err();
    assert_eq!(preview.refused, [(req.id(), reason.clone())]);
    assert!(preview.grants.is_empty());
    assert_eq!(*w, before);
    eprintln!(
        "preview and reservation refused {req:?} => {reason:?}, truth {:?}",
        reason.truth_code()
    );
    reason
}
