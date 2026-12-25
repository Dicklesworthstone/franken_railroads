//! §18.3 synthetic movement inputs and a separate moving-load calculation.
#[path = "../../../fixtures/assets/structure_rating/fixture.rs"]
mod fixture;
#[path = "structure_rating/oracle.rs"]
mod oracle;

use RatingGap::{ConversionMissing, OpenFinding, OutsideSupport, RatingMissing};
use RatingOutcome::{Refused, WithConditions, WithinNormal};
use fixture::{RID, card, crossing, cut, event, rating};
use frr_assets::{
    influence::{InfluenceCardRef, LoadEffectKind},
    rating::*,
    *,
};
use frr_claim::FixtureEvidence;
use frr_core::{
    key::{Sha256, SnapshotId},
    quantity::Mm,
    service::EvidenceId,
    time::{Tick, TickInterval},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, TrackSlot,
};

const MASS: u32 = 129_727;

fn span() -> SpanRef {
    let key = LinkBirthKey::generated(
        SnapshotId(Sha256([11; 32])),
        AnchorId::new(1),
        AnchorId::new(2),
        3,
        Mm::ZERO,
        Mm::new(50_000),
    )
    .unwrap();
    SpanRef::linear(
        LinkVersionRef {
            link: LinkIdRegistry::default().mint(&key).unwrap(),
            geometry_version: GeometryVersionId::new(card().digest()),
        },
        Mm::new(1_000),
        Mm::new(26_000),
        TrackSlot::Main(1),
    )
    .unwrap()
}
fn evidence(id: u32) -> EvidenceRef {
    EvidenceRef {
        id: EvidenceId::new(id),
        version: 1,
    }
}
fn authoritative() -> StructureRating {
    StructureRating {
        status: RatingStatus::Authoritative {
            evidence: evidence(9),
        },
        ..rating(span())
    }
}
fn window(a: i64, b: i64) -> TickInterval {
    TickInterval::new(Tick::new(a), Tick::new(b)).unwrap()
}
fn string(length_mm: u32, gross_kg: u32) -> Vec<RatedUnit> {
    (0..6)
        .map(|position| RatedUnit {
            position,
            selector: EquipmentSelector::Car,
            length_mm,
            truck_centres_mm: if length_mm == 18_290 {
                13_410
            } else {
                length_mm - 4870
            },
            gross_kg,
            axles: vec![],
        })
        .collect()
}

fn check(length: u32, kg: u32) -> RatingOutcome {
    let outcome = evaluate_rating(&rating(span()), &string(length, kg));
    eprintln!("six cars {length} mm, {kg} kg each: {outcome:?}");
    outcome
}

#[test]
fn fixture_25m_40ft_string_refused() {
    assert_eq!(check(12_190, MASS), Refused { governing: 0 });
}

#[test]
fn fixture_25m_60ft_string_passes() {
    assert_eq!(check(18_290, MASS), WithinNormal);
}

#[test]
fn ordinary_consist_control_passes() {
    let ordinary = authoritative();
    assert_eq!(ordinary.require_scope(RatingScope::Authoritative), Ok(()));
    let units = string(12_190, 90_000);
    eprintln!(
        "ordinary evidenced load {:?} within normal",
        ordinary.status
    );
    assert_eq!(evaluate_rating(&ordinary, &units), WithinNormal);
}

#[test]
fn fixture_rows_rederived() {
    let rows = fixture::rows();
    let (short, short_mid) = oracle::scan(25_000, 12_190, 7320);
    let (long, long_mid) = oracle::scan(25_000, 18_290, 13_410);
    short.check_tenths(83_436);
    long.check_tenths(64_297);
    short_mid.check_tenths(81_977);
    long_mid.check_tenths(63_991);
    oracle::scan(10_000, 12_190, 7320).0.check_tenths(17_075);
    oracle::scan(10_000, 18_290, 13_410).0.check_tenths(17_048);
    // Compare against the absolute maximum. The authored synthetic row
    // rounds 116610.819... to the nearest kg. The engineering floor differs.
    assert!(short.exceeds(129_727) && !long.exceeds(129_727));
    assert!(!short.exceeds(116_610) && short.exceeds(116_611));
    assert_eq!(short.nearest_kg(), 116_611);
    assert_eq!(u128::from(rows[0].normal_gross_kg), short.nearest_kg());
    // HYPOTHESIS only for interpolated lengths. The nominated 60 ft
    // geometry above has a stated 13,410 mm truck-centre distance.
    for l in 13_706..=13_708 {
        let m = oracle::scan(25_000, l, l - 2 * 2435).0;
        assert_eq!(m.exceeds(129_727), l < 13_708, "break at {l}");
    }
    assert_eq!(rows[0].length_mm, (12_190, 13_708));
    assert_eq!(rows[1].length_mm, (13_708, u32::MAX));
    assert_eq!(rows[1].normal_gross_kg, 129_727);
}

#[test]
fn short_car_outside_table_insufficient() {
    assert_eq!(check(10_000, 116_611), OutsideSupport.into());
}

#[test]
fn row_boundary_half_open() {
    assert_eq!(check(13_707, MASS), Refused { governing: 0 });
    assert_eq!(check(13_708, MASS), WithinNormal);
    assert_eq!(check(u32::MAX, MASS), OutsideSupport.into());
}

#[test]
fn gross_only_rating_mutant_fails() {
    let short = string(12_190, MASS);
    let long = string(18_290, MASS);
    let gross = |units: &[RatedUnit]| units.iter().map(|u| u.gross_kg).sum::<u32>();
    assert_eq!(gross(&short), gross(&long));
    let table = rating(span());
    assert_ne!(
        evaluate_rating(&table, &short),
        evaluate_rating(&table, &long),
        "equal gross collapsed to one class"
    );
}

fn book(r: StructureRating) -> RatingBook {
    let mut b = RatingBook::default();
    b.append(event(0, 1), r).unwrap();
    b
}

fn finding() -> ReRatingObligation {
    ReRatingObligation {
        structure: AssetId::new_checked(11),
        at: event(20, 1),
        finding: evidence(7),
    }
}

#[test]
fn open_e_finding_gives_insufficiency() {
    let mut b = book(authoritative());
    let scope = RatingScope::Authoritative;
    let second = StructureRatingId(18);
    let mut adjacent = authoritative();
    adjacent.id = second;
    let current = adjacent.interval.span;
    adjacent.interval.span = SpanRef::linear(
        current.link(),
        current.start().offset(),
        current.end().offset(),
        TrackSlot::Main(2),
    )
    .unwrap();
    b.append(event(0, 2), adjacent).unwrap();
    b.possibly_adverse(finding()).unwrap();
    let at = finding().at;
    assert!(b.findings_at(finding().structure, event(20, 0)).is_empty());
    assert_eq!(b.findings_at(finding().structure, at), &[finding()]);
    assert!(b.select(RID, at, window(18, 20), scope).is_ok());
    assert_eq!(b.select(RID, at, window(20, 21), scope), Err(OpenFinding));
    assert_eq!(b.select(RID, at, window(19, 21), scope), Err(OpenFinding));
    let old = b.revision(RID, 1, at).unwrap();
    eprintln!("possibly adverse at {at:?} closed {:?}", old.rating.valid);
    assert_eq!(old.closed_by, Some(at));
    assert_eq!(old.rating.valid.1, Some(at.t));
    let mut interim = authoritative();
    interim.revision = 2;
    interim.speed_mm_s = Some(1500);
    interim.valid.0 = at.t;
    b.append(event(20, 2), interim.clone()).unwrap();
    assert_eq!(
        b.select(second, event(20, 2), window(20, 21), scope),
        Err(OpenFinding)
    );
    assert_eq!(b.select(RID, at, window(20, 21), scope), Err(OpenFinding));
    assert_eq!(
        b.select(RID, event(20, 2), window(20, 21), scope)
            .unwrap()
            .rating,
        interim
    );
}

#[test]
fn condition_as_rating_mutant_fails() {
    let original = authoritative();
    let mut b = book(original.clone());
    b.possibly_adverse(finding()).unwrap();
    let before = b.revision(RID, 1, event(20, 0)).unwrap();
    assert_eq!(
        before.rating, original,
        "condition rewrote the as-known rating"
    );
    let after = b.revision(RID, 1, event(20, 1)).unwrap();
    assert_eq!(
        after.rating.form, original.form,
        "finding manufactured capacity"
    );
    assert_eq!(after.closed_by, Some(finding().at));
    assert!(b.revision(RID, 2, event(20, 1)).is_none());
}

#[test]
fn scenario_envelope_never_authoritative() {
    let b = book(rating(span()));
    let q = |scope| b.select(RID, event(0, 1), window(10, 20), scope);
    assert!(q(RatingScope::Scenario(card())).is_ok());
    assert_eq!(q(RatingScope::Authoritative), Err(OutsideSupport));
    assert_eq!(
        q(RatingScope::Scenario(CardId::from_digest(
            ContentHash::hash(b"other")
        ))),
        Err(OutsideSupport)
    );
}

#[test]
fn estimated_never_authoritative() {
    let mut r = rating(span());
    r.status = RatingStatus::Estimated;
    assert_eq!(
        r.require_scope(RatingScope::Authoritative),
        Err(OutsideSupport)
    );
    assert_eq!(
        r.require_scope(RatingScope::Scenario(card())),
        Err(OutsideSupport)
    );
    assert_eq!(
        evaluate_rating(&r, &string(18_290, MASS)),
        OutsideSupport.into()
    );
    assert_eq!(
        evaluate_rating(&r, &string(18_290, MASS + 1)),
        Refused { governing: 0 }
    );
}

#[test]
fn between_normal_and_maximum_attaches_conditions() {
    let mut r = rating(span());
    let RatingForm::EquipmentTable(rows) = &mut r.form else {
        unreachable!()
    };
    rows[1].maximum_gross_kg = Some(132_000);
    assert_eq!(
        evaluate_rating(&r, &string(18_290, 132_000)),
        OutsideSupport.into()
    );
    let above = MovementConditionRef(9);
    let always = MovementConditionRef(27);
    r.conditions.above_normal.push(above);
    assert_eq!(
        evaluate_rating(&r, &string(18_290, 132_000)),
        WithConditions(vec![above])
    );
    r.conditions.special.push(always);
    assert_eq!(
        evaluate_rating(&r, &string(18_290, MASS)),
        WithConditions(vec![always])
    );
    assert_eq!(
        evaluate_rating(&r, &string(18_290, MASS + 1)),
        WithConditions(vec![always, above])
    );
    assert_eq!(
        evaluate_rating(&r, &string(18_290, 132_001)),
        Refused { governing: 0 }
    );
}

#[test]
fn above_normal_no_maximum_refuses() {
    assert_eq!(check(18_290, MASS + 1), Refused { governing: 0 });
}

#[test]
fn standard_load_without_conversion_refused() {
    let mut r = rating(span());
    r.form = RatingForm::StandardLoadSystem {
        system: 42,
        normal: 100,
        maximum: Some(120),
    };
    let mut units = string(18_290, MASS);
    assert_eq!(evaluate_rating(&r, &units), ConversionMissing.into());
    let mut conversions = LoadConversions::default();
    let receipt = ConversionReceipt {
        system: 42,
        units: units.clone(),
        level: 100,
        governing: 2,
        evidence: evidence(6),
    };
    conversions.register(receipt.clone()).unwrap();
    assert_eq!(conversions.register(receipt), Err(OutsideSupport));
    assert_eq!(conversions.evaluate(&r, &units), WithinNormal);
    units[3].length_mm += 1;
    assert_eq!(conversions.evaluate(&r, &units), ConversionMissing.into());
    conversions
        .register(ConversionReceipt {
            system: 42,
            units: units.clone(),
            level: 121,
            governing: 3,
            evidence: evidence(8),
        })
        .unwrap();
    assert_eq!(conversions.evaluate(&r, &units), Refused { governing: 3 });
}

#[test]
fn revision_append_only_closes_prior() {
    let initial = rating(span());
    let mut b = book(initial.clone());
    let at = event(15, 2);
    let mut next = initial.clone();
    next.valid = (at.t, Some(Tick::new(35)));
    next.speed_mm_s = Some(2000);
    assert_eq!(
        b.append(at, next.clone()),
        Err(RatingError::InvalidRevision)
    );
    next.revision = 2;
    b.append(at, next.clone()).unwrap();
    assert_eq!(b.append(at, next.clone()), Err(RatingError::OutOfOrder));
    assert!(b.revision(RID, 2, event(15, 1)).is_none());
    assert_eq!(b.revision(RID, 1, event(15, 1)).unwrap().rating, initial);
    let old = b.revision(RID, 1, at).unwrap();
    assert_eq!(old.rating.valid, (Tick::new(0), Some(at.t)));
    assert_eq!(old.closed_by, Some(at));
    let q = |a, b_end| b.select(RID, at, window(a, b_end), RatingScope::Scenario(card()));
    assert_eq!(q(14, 15), Ok(old));
    assert_eq!(q(14, 16), Err(OutsideSupport));
    assert_eq!(q(15, 35).unwrap().rating, next);
    assert_eq!(q(15, 36), Err(OutsideSupport));
    eprintln!("as-known prefix and half-open switch at {at:?}");
}

#[test]
fn influence_form_refused_at_m1() {
    let mut r = rating(span());
    r.form = RatingForm::InfluenceEnvelope {
        card: InfluenceCardRef(card().digest()),
        limits: vec![EffectLimit {
            effect: LoadEffectKind::Moment,
            location_mm: 12_500,
            normal: 7500,
            maximum: None,
        }],
    };
    assert_eq!(
        evaluate_rating(&r, &string(18_290, MASS)),
        OutsideSupport.into()
    );
}

#[test]
fn missing_rating_is_insufficiency() {
    let mut r = rating(span());
    r.status = RatingStatus::Missing;
    assert_eq!(
        evaluate_rating(&r, &string(18_290, MASS)),
        RatingMissing.into()
    );
    assert_eq!(
        book(r).select(
            RID,
            event(10, 1),
            window(10, 11),
            RatingScope::Authoritative
        ),
        Err(RatingMissing)
    );
}

#[test]
fn declared_combinations_are_distinct_from_cars_and_locomotives() {
    let mut r = rating(span());
    let combination = EquipmentSelector::Combination(4);
    let mut row = fixture::rows()[1];
    row.selector = combination;
    let mut locomotive = row;
    locomotive.selector = EquipmentSelector::Locomotive;
    locomotive.normal_gross_kg = 115_000;
    r.form = RatingForm::EquipmentTable(vec![row, locomotive]);
    let mut u = string(18_290, MASS);
    u.truncate(2);
    assert_eq!(evaluate_rating(&r, &u), OutsideSupport.into());
    u[0].selector = combination;
    u[1].selector = EquipmentSelector::Locomotive;
    assert_eq!(evaluate_rating(&r, &u), Refused { governing: 1 });
    u[1].gross_kg = 115_000;
    assert_eq!(evaluate_rating(&r, &u), WithinNormal);
    u[0].selector = EquipmentSelector::Combination(5);
    assert_eq!(evaluate_rating(&r, &u), OutsideSupport.into());
    u.reverse();
    assert_eq!(evaluate_rating(&r, &u), OutsideSupport.into());
}

#[test]
fn axle_cap_and_heavy_spacing_need_actual_proof() {
    let mut r = rating(span());
    let mut row = fixture::rows()[1];
    row.max_axle_kg = Some(34_000);
    r.form = RatingForm::EquipmentTable(vec![row]);
    let mut u = string(18_290, MASS);
    u.truncate(3);
    assert_eq!(evaluate_rating(&r, &u), OutsideSupport.into());
    assert_eq!(
        evaluate_with_axle_peaks(&r, &u, &[33_000, 34_001, 33_000]),
        Refused { governing: 1 }
    );
    r.conditions.spacing = Some(SpacingCondition {
        min_gap_mm: 18_290,
        applies_above_kg: 115_000,
    });
    assert_eq!(
        evaluate_with_axle_peaks(&r, &u, &[34_000; 3]),
        Refused { governing: 1 }
    );
    u[1].gross_kg = 115_000;
    assert_eq!(evaluate_with_axle_peaks(&r, &u, &[34_000; 3]), WithinNormal);
    u[1].length_mm -= 1;
    assert_eq!(
        evaluate_with_axle_peaks(&r, &u, &[34_000; 3]),
        Refused { governing: 2 }
    );
}

#[test]
fn occupation_binds_registry_cut_mapping_slot_and_renewal() {
    let span = span();
    let mut reg = fixture::registry(span);
    let b = book(rating(span));
    let (mut asset, mut mapped) = fixture::bridge(span);
    let retired = asset.installed.unwrap();
    asset.installed = Some(InstallationId::new_checked(13));
    asset.recorded_at = cut(2);
    asset.valid =
        ValidWindow::new(TimeBound::Exact(UtcMillis::new(22)), asset.valid.end()).unwrap();
    mapped.id = MappingVersionId(5);
    mapped.installation = asset.installed;
    mapped.recorded_at = cut(2);
    mapped.valid = asset.valid;
    mapped.lineage = MappingLineage::Renewal {
        retired: vec![retired],
        work: CompletedWorkId::new_checked(8),
    };
    reg.renew(asset, mapped).unwrap();
    let proof = FixtureEvidence::new();
    let q = |pos, a, end| {
        b.resolve(
            RID,
            crossing(window(a, end)),
            &reg.view(cut(pos)).unwrap(),
            &proof,
        )
    };
    assert_eq!(q(1, 20, 24).unwrap().carried(), span);
    assert_eq!(q(2, 20, 22).unwrap().asset_revision(), 1);
    assert_eq!(q(2, 20, 23), Err(OutsideSupport));
    assert_eq!(q(2, 22, 23), Err(OutsideSupport));
    let different = SpanRef::linear(
        span.link(),
        span.start().offset(),
        span.end().offset(),
        TrackSlot::Main(2),
    )
    .unwrap();
    let other = book(rating(different));
    assert_eq!(
        other.resolve(
            RID,
            crossing(window(1, 2)),
            &reg.view(cut(1)).unwrap(),
            &proof
        ),
        Err(OutsideSupport)
    );
    eprintln!("bridge renewal at 22, old view admits, new view splits, wrong slot rejected");
}

#[test]
fn overlapping_rows_do_not_select_the_largest_allowance() {
    let mut r = rating(span());
    let mut rows = fixture::rows();
    rows[1].length_mm.0 = 12_190;
    r.form = RatingForm::EquipmentTable(rows);
    assert_eq!(
        evaluate_rating(&r, &string(12_190, MASS)),
        OutsideSupport.into(),
        "ambiguous block must not fall back to the most permissive match"
    );
    assert_eq!(evaluate_rating(&r, &[]), OutsideSupport.into());
}
