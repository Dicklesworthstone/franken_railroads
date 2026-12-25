//! Independently authored equipment-table fixtures. Loads and limits describe
//! this synthetic card, in kg and mm, and confer no real bridge rating.
use frr_core::{
    Digest,
    key::{ConsistRevision, EntityKey, EntityKind, EntityKindRegistry, Sha256, SnapshotId},
    quantity::Mm,
    time::{Tick, TickInterval},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};
use frr_plan::check::equipment::*;
use std::collections::BTreeSet;

fn card() -> Digest {
    Digest::hash(b"synthetic-bridge-fixture")
}
fn key(kind: u8, id: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKind::new_checked(kind, EntityKindRegistry::built_in().unwrap()).unwrap(),
        id,
    )
    .unwrap()
}
fn train() -> ConsistRevision {
    ConsistRevision {
        train: key(2, 1),
        rev: 1,
        digest: Digest::hash(b"ordered-train"),
    }
}
fn time(start: i64, end: i64) -> TickInterval {
    TickInterval::new(Tick::new(start), Tick::new(end)).unwrap()
}
fn rect(left: i32, right: i32, bottom: i32, top: i32) -> Vec<Point> {
    vec![(left, bottom), (right, bottom), (right, top), (left, top)]
        .into_iter()
        .map(|(x_mm, z_mm)| Point { x_mm, z_mm })
        .collect()
}
fn consist(length: u32) -> Vec<VehicleBasis> {
    (0..6)
        .map(|id| VehicleBasis {
            entity: key(3, id),
            lading_revision: 1,
            kind: EquipmentKind::Car,
            length_mm: length,
            truck_centres_mm: if length == 12_190 { 7320 } else { 13_410 },
            axles: [
                (1000, 32432),
                (2780, 32432),
                (length - 2780, 32432),
                (length - 1000, 32431),
            ]
            .into_iter()
            .map(|(offset_mm, mass_kg)| AxleLoad { offset_mm, mass_kg })
            .collect(),
            loaded_outline: rect(-1600, 1600, 300, 4300),
        })
        .collect()
}
fn span(id: u64) -> EquipmentSpan {
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([1; 32])),
        AnchorId::new(0),
        AnchorId::new(1),
        id,
        Mm::ZERO,
        Mm::new(25000),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(card()),
    };
    let row = |length_mm, normal_gross_kg| EquipmentRatingRow {
        kind: EquipmentKind::Car,
        length_mm,
        normal_gross_kg,
        maximum_gross_kg: None,
        max_axle_kg: Some(33000),
    };
    EquipmentSpan {
        span: SpanRef::linear(link, Mm::ZERO, Mm::new(25000), TrackSlot::Main(1)).unwrap(),
        occupied: time(20, 30),
        restriction_revision: 1,
        restrictions_valid: time(0, 100),
        restrictions: vec![],
        rating: StructureRating {
            revision: 3,
            evidence: Evidence::ScenarioEnvelope(card()),
            valid: time(0, 100),
            form: RatingForm::IndividualEquipmentTable(vec![
                row(10000..15000, 118000),
                row(15000..20000, 132000),
            ]),
            always: vec![],
            above_normal: vec![],
        },
        clearance: Some(Clearance {
            evidence: Evidence::ScenarioEnvelope(card()),
            outline: rect(-2300, 2300, -500, 5000),
            tolerance_mm: 0,
            curve: Curve::Tangent,
        }),
    }
}

#[test]
fn equal_gross_different_lengths_and_a_less_restrictive_bypass() {
    let long = consist(18290);
    let short = consist(12190);
    let bridge = span(1);
    let mut bypass = span(2);
    let RatingForm::IndividualEquipmentTable(rows) = &mut bypass.rating.form else {
        unreachable!()
    };
    rows[0].normal_gross_kg = 132000;
    for cars in [&short, &long] {
        assert!(
            check_equipment_route(train(), cars, std::slice::from_ref(&bypass), card()).is_ok()
        );
    }
    let direct = [bypass, bridge];
    assert!(check_equipment_route(train(), &long, &direct, card()).is_ok());
    let err = check_equipment_route(train(), &short, &direct, card()).unwrap_err();
    assert_eq!(
        err,
        EquipmentFault {
            span: Some(Box::new(direct[1].span)),
            position: Some(0),
            issue: EquipmentIssue::GrossMass {
                actual_kg: 129727,
                maximum_kg: 118000
            }
        }
    );
}

#[test]
fn conditional_load_requires_speed_and_special_permit_and_checks_axle_position() {
    let long = consist(18290);
    let mut route = [span(1)];
    let RatingForm::IndividualEquipmentTable(rows) = &mut route[0].rating.form else {
        unreachable!()
    };
    rows[1].normal_gross_kg = 128000;
    rows[1].maximum_gross_kg = Some(135000);
    assert_eq!(
        check_equipment_route(train(), &long, &route, card())
            .unwrap_err()
            .issue,
        EquipmentIssue::ConditionsMissing
    );
    route[0].rating.above_normal = vec![
        MovementCondition::MaximumSpeedMmS(2000),
        MovementCondition::SpecialMovement(7),
    ];
    let receipt = check_equipment_route(train(), &long, &route, card()).unwrap();
    assert_eq!(
        receipt
            .check_conditions(0, 2001, &[7].into())
            .unwrap_err()
            .issue,
        EquipmentIssue::RequestedSpeed {
            requested_mm_s: 2001,
            maximum_mm_s: 2000
        }
    );
    assert_eq!(
        receipt
            .check_conditions(0, 2000, &BTreeSet::new())
            .unwrap_err()
            .issue,
        EquipmentIssue::MissingSpecialMovement(7)
    );
    assert!(receipt.check_conditions(0, 2000, &[7].into()).is_ok());
    let mut unbalanced = long;
    unbalanced[2].axles[1].mass_kg += 2000;
    unbalanced[2].axles[0].mass_kg -= 2000;
    let err = check_equipment_route(train(), &unbalanced, &route, card()).unwrap_err();
    assert_eq!(
        (err.position, err.issue),
        (
            Some(2),
            EquipmentIssue::AxleLoad {
                axle: 1,
                actual_kg: 34432,
                maximum_kg: 33000
            }
        )
    );
}

#[test]
fn restrictions_cover_the_whole_pass_and_end_at_the_half_open_boundary() {
    let cars = consist(18290);
    let mut route = [span(1)];
    route[0].restrictions = vec![
        DatedRestriction {
            valid: time(10, 20),
            limit: Restriction::Closed,
        },
        DatedRestriction {
            valid: time(30, 40),
            limit: Restriction::Closed,
        },
    ];
    assert!(check_equipment_route(train(), &cars, &route, card()).is_ok());
    route[0].restrictions.push(DatedRestriction {
        valid: time(29, 31),
        limit: Restriction::MaximumGrossKg(125000),
    });
    assert_eq!(
        check_equipment_route(train(), &cars, &route, card())
            .unwrap_err()
            .issue,
        EquipmentIssue::GrossMass {
            actual_kg: 129727,
            maximum_kg: 125000
        }
    );
    route[0].restrictions_valid = time(20, 29);
    assert_eq!(
        check_equipment_route(train(), &cars, &route, card())
            .unwrap_err()
            .issue,
        EquipmentIssue::RestrictionsUnknown
    );
}

#[test]
fn ordered_heavy_car_spacing_and_entry_evidence_are_rechecked() {
    let mut cars = consist(18290);
    cars.truncate(3);
    for a in &mut cars[1].axles {
        a.mass_kg = 1000;
    }
    let mut route = [span(1)];
    route[0].rating.always = vec![MovementCondition::HeavyCarSpacing {
        above_kg: 100000,
        minimum_gap_mm: 18000,
    }];
    let receipt = check_equipment_route(train(), &cars, &route, card()).unwrap();
    let entry = |facts: &[VehicleBasis], s: &EquipmentSpan| {
        receipt.recheck_at_entry(
            0,
            Tick::new(20),
            train(),
            facts,
            s,
            card(),
            100,
            &BTreeSet::new(),
        )
    };
    assert!(entry(&cars, &route[0]).is_ok());
    let mut changed = route[0].clone();
    changed.rating.revision += 1;
    assert_eq!(
        entry(&cars, &changed).unwrap_err().issue,
        EquipmentIssue::StaleBasis
    );
    let mut updated = cars.clone();
    updated[0].lading_revision += 1;
    assert!(entry(&updated, &route[0]).is_err());
    updated = cars.clone();
    updated.swap(1, 2);
    assert!(entry(&updated, &route[0]).is_err());
    assert_eq!(
        check_equipment_route(train(), &updated, &route, card())
            .unwrap_err()
            .issue,
        EquipmentIssue::Spacing {
            previous: 0,
            actual_gap_mm: 0,
            minimum_gap_mm: 18000
        }
    );
}

#[test]
fn swept_clearance_tests_both_throws_cant_and_the_profile_not_just_height() {
    let car = consist(18290);
    let mut route = [span(1)];
    let curve = Curve::Arc {
        signed_radius_mm: 174600,
        cant_mm: 0,
        rail_centres_mm: 1500,
    };
    let check = |free: Vec<Point>, curve, margin| {
        let mut s = span(1);
        let c = s.clearance.as_mut().unwrap();
        c.outline = free;
        c.curve = curve;
        c.tolerance_mm = margin;
        check_equipment_route(train(), &car, &[s], card())
            .map(|_| ())
            .map_err(|e| e.issue)
    };
    assert_eq!(check(rect(-1729, 1711, 0, 4500), curve, 0), Ok(()));
    assert!(matches!(
        check(rect(-1728, 1711, 0, 4500), curve, 0),
        Err(EquipmentIssue::ClearanceExceeded { .. })
    ));
    assert!(matches!(
        check(rect(-1729, 1710, 0, 4500), curve, 0),
        Err(EquipmentIssue::ClearanceExceeded { .. })
    ));
    assert!(matches!(
        check(rect(-1729, 1711, 0, 4500), curve, 1),
        Err(EquipmentIssue::ClearanceExceeded { .. })
    ));
    // At ~5.71° cant the roof moves toward the inner wall by over 400 mm.
    assert!(matches!(
        check(
            rect(-1800, 1800, -500, 5000),
            Curve::Arc {
                signed_radius_mm: 174600,
                cant_mm: 150,
                rail_centres_mm: 1500
            },
            0
        ),
        Err(EquipmentIssue::ClearanceExceeded { .. })
    ));
    // Chamfered roof: bounding-box-only tests would pass the over-wide load.
    let tunnel = vec![
        Point {
            x_mm: -2000,
            z_mm: 0,
        },
        Point {
            x_mm: 2000,
            z_mm: 0,
        },
        Point {
            x_mm: 2000,
            z_mm: 3200,
        },
        Point {
            x_mm: 1000,
            z_mm: 4600,
        },
        Point {
            x_mm: -1000,
            z_mm: 4600,
        },
        Point {
            x_mm: -2000,
            z_mm: 3200,
        },
    ];
    assert!(matches!(
        check(tunnel, Curve::Tangent, 0),
        Err(EquipmentIssue::ClearanceExceeded { .. })
    ));
    route[0].clearance = None;
    assert_eq!(
        check_equipment_route(train(), &car, &route, card())
            .unwrap_err()
            .issue,
        EquipmentIssue::ClearanceUnknown
    );
}

#[test]
fn unsupported_and_unevidenced_ratings_do_not_admit() {
    let cars = consist(18290);
    for form in [
        RatingForm::CombinationTable,
        RatingForm::StandardLoadSystem,
        RatingForm::InfluenceEnvelope,
    ] {
        let mut s = span(1);
        s.rating.form = form;
        assert_eq!(
            check_equipment_route(train(), &cars, &[s], card())
                .unwrap_err()
                .issue,
            EquipmentIssue::OutsideSupport
        );
    }
    for (e, reason) in [
        (Evidence::Missing, EquipmentIssue::EvidenceMissing),
        (Evidence::Estimated, EquipmentIssue::OutsideSupport),
        (
            Evidence::ScenarioEnvelope(Digest::hash(b"other")),
            EquipmentIssue::OutsideSupport,
        ),
    ] {
        let mut s = span(1);
        s.rating.evidence = e;
        assert_eq!(
            check_equipment_route(train(), &cars, &[s], card())
                .unwrap_err()
                .issue,
            reason
        );
    }
}

#[test]
fn ordered_passage_distinguishes_tail_overlap_from_stale_entry_or_relabelled_car() {
    let mut cars = consist(18290);
    let mut route = [span(1), span(2)];
    route[1].occupied = time(25, 40);
    let receipt = check_equipment_route(train(), &cars, &route, card()).unwrap();
    assert_eq!(
        receipt
            .recheck_at_entry(
                1,
                Tick::new(26),
                train(),
                &cars,
                &route[1],
                card(),
                100,
                &BTreeSet::new()
            )
            .unwrap_err()
            .issue,
        EquipmentIssue::StaleBasis
    );
    route[1].occupied = time(19, 40);
    assert_eq!(
        check_equipment_route(train(), &cars, &route, card())
            .unwrap_err()
            .issue,
        EquipmentIssue::InvalidRouteOrder
    );
    route[1].occupied = time(25, 28);
    assert_eq!(
        check_equipment_route(train(), &cars, &route, card())
            .unwrap_err()
            .issue,
        EquipmentIssue::InvalidRouteOrder
    );
    route[1].occupied = time(30, 40);
    cars[0].kind = EquipmentKind::Locomotive;
    assert_eq!(
        check_equipment_route(train(), &cars, &route, card())
            .unwrap_err()
            .issue,
        EquipmentIssue::InvalidVehicleBasis
    );
    let mut fake_train = train();
    fake_train.train = cars[0].entity;
    assert_eq!(
        check_equipment_route(fake_train, &cars, &route, card())
            .unwrap_err()
            .issue,
        EquipmentIssue::InvalidConsist
    );
}

#[test]
fn extreme_geometry_returns_scoped_insufficiency_without_arithmetic_wrap() {
    let cars = consist(18290);
    let mut s = span(1);
    let profile = s.clearance.as_mut().unwrap();
    profile.outline = rect(i32::MIN, i32::MAX, i32::MIN, i32::MAX);
    profile.tolerance_mm = u32::MAX;
    assert_eq!(
        check_equipment_route(train(), &cars, &[s], card())
            .unwrap_err()
            .issue,
        EquipmentIssue::OutsideSupport
    );
}

#[path = "../../../fixtures/assets/structure_rating/fixture.rs"]
mod bridge;

mod dated {
    use super::*;
    use bridge::{RID, crossing, cut, event};
    use frr_assets::{MappingLineage, MappingVersionId, rating as asset};
    use frr_claim::FixtureEvidence;

    fn scenario() -> Digest {
        bridge::card().digest()
    }
    fn passage() -> EquipmentSpan {
        let mut s = span(71);
        s.clearance.as_mut().unwrap().evidence = Evidence::ScenarioEnvelope(scenario());
        s
    }
    fn cars(length: u32) -> Vec<VehicleBasis> {
        let mut units = consist(length);
        for unit in &mut units {
            let near = (length - unit.truck_centres_mm) / 2;
            let far = length - near;
            for (axle, offset) in
                unit.axles
                    .iter_mut()
                    .zip([near - 890, near + 890, far - 890, far + 890])
            {
                axle.offset_mm = offset;
            }
        }
        units
    }
    fn select(s: &mut EquipmentSpan, r: asset::StructureRating) -> Result<(), EquipmentIssue> {
        let reg = bridge::registry(s.span);
        let mut book = asset::RatingBook::default();
        book.append(event(0, 1), r).unwrap();
        let resolved = book
            .resolve(
                RID,
                crossing(s.occupied),
                &reg.view(cut(1)).unwrap(),
                &FixtureEvidence::new(),
            )
            .map_err(EquipmentIssue::Insufficient)?;
        s.rating = StructureRating::from_asset(resolved)?;
        Ok(())
    }

    #[test]
    fn table_40ft_refused_governing() {
        let mut crossing = passage();
        let source = bridge::rating(crossing.span);
        select(&mut crossing, source).unwrap();
        let short = cars(12_190);
        let route = [crossing];
        let fault = check_equipment_route(train(), &short, &route, scenario()).unwrap_err();
        eprintln!("PO-ASSET-10 short string fault {fault:?}");
        assert_eq!(fault.issue, EquipmentIssue::StructureRefused);
        assert_eq!(fault.position, Some(0));
        assert_eq!(fault.span.as_deref(), Some(&route[0].span));
    }

    #[test]
    fn table_60ft_admits() {
        let mut crossing = passage();
        let source = bridge::rating(crossing.span);
        select(&mut crossing, source).unwrap();
        let long = cars(18_290);
        let route = [crossing];
        let receipt = check_equipment_route(train(), &long, &route, scenario()).unwrap();
        assert!(receipt.admissions()[0].conditions.is_empty());
        eprintln!(
            "PO-ASSET-10 long string {:?}, basis {}",
            receipt.admissions(),
            equipment_basis_digest(train(), &long, &route, scenario())
        );
        receipt
            .recheck_at_entry(
                0,
                Tick::new(20),
                train(),
                &long,
                &route[0],
                scenario(),
                3000,
                &BTreeSet::new(),
            )
            .unwrap();
        let mut restricted = route[0].clone();
        restricted.restrictions.push(DatedRestriction {
            valid: time(29, 33),
            limit: Restriction::MaximumAxleKg(32_431),
        });
        assert!(matches!(
            check_equipment_route(train(), &long, &[restricted], scenario())
                .unwrap_err()
                .issue,
            EquipmentIssue::AxleLoad {
                axle: 0,
                maximum_kg: 32_431,
                ..
            }
        ));
    }

    #[test]
    fn conditions_come_from_the_resolved_record() {
        let mut s = passage();
        let mut source = bridge::rating(s.span);
        let asset::RatingForm::EquipmentTable(rows) = &mut source.form else {
            unreachable!()
        };
        rows[1].normal_gross_kg = 125_000;
        rows[1].maximum_gross_kg = Some(130_000);
        rows[1].max_axle_kg = Some(33_000);
        source.speed_mm_s = Some(2700);
        source
            .conditions
            .above_normal
            .push(asset::MovementConditionRef(31));
        source
            .conditions
            .special
            .push(asset::MovementConditionRef(8));
        source.conditions.spacing = Some(asset::SpacingCondition {
            min_gap_mm: 10,
            applies_above_kg: 130_000,
        });
        select(&mut s, source).unwrap();
        s.rating.above_normal.clear();
        s.rating.always.clear();
        let mut long = cars(18_290);
        let route = [s];
        let receipt = check_equipment_route(train(), &long, &route, scenario())
            .unwrap()
            .into_owned();
        let granted = BTreeSet::from([8, 31]);
        assert!(matches!(
            receipt
                .check_conditions(0, 2701, &granted)
                .unwrap_err()
                .issue,
            EquipmentIssue::RequestedSpeed {
                maximum_mm_s: 2700,
                ..
            }
        ));
        assert_eq!(
            receipt
                .check_conditions(0, 2700, &BTreeSet::from([8]))
                .unwrap_err()
                .issue,
            EquipmentIssue::MissingSpecialMovement(31)
        );
        assert_eq!(
            receipt
                .check_conditions(0, 2700, &BTreeSet::from([31]))
                .unwrap_err()
                .issue,
            EquipmentIssue::MissingSpecialMovement(8)
        );
        receipt.check_conditions(0, 2700, &granted).unwrap();
        assert!(
            receipt.admissions()[0]
                .conditions
                .contains(&MovementCondition::HeavyCarSpacing {
                    above_kg: 130_000,
                    minimum_gap_mm: 10
                })
        );
        long[4].axles[0].mass_kg += 600;
        long[4].axles[1].mass_kg -= 600;
        let fault = check_equipment_route(train(), &long, &route, scenario()).unwrap_err();
        assert_eq!(
            (fault.position, fault.issue),
            (Some(4), EquipmentIssue::StructureRefused)
        );
    }

    #[test]
    fn stale_mapping_and_relabelled_crossings_cannot_reuse_receipts() {
        let mut s = passage();
        let mut old = bridge::rating(s.span);
        select(&mut s, old.clone()).unwrap();
        let long = cars(18_290);
        let route = [s.clone()];
        let prior = check_equipment_route(train(), &long, &route, scenario()).unwrap();
        let digest = equipment_basis_digest(train(), &long, &route, scenario());
        let mut reg = bridge::registry(s.span);
        let (_, mut new_mapping) = bridge::bridge(s.span);
        new_mapping.lineage = MappingLineage::Remapped { prior: old.mapping };
        new_mapping.id = MappingVersionId(5);
        old.mapping = new_mapping.id;
        new_mapping.recorded_at = cut(2);
        reg.remap(new_mapping).unwrap();
        let mut book = asset::RatingBook::default();
        book.append(event(0, 1), bridge::rating(s.span)).unwrap();
        let read = |b: &asset::RatingBook| {
            b.resolve(
                RID,
                crossing(s.occupied),
                &reg.view(cut(2)).unwrap(),
                &FixtureEvidence::new(),
            )
        };
        assert_eq!(read(&book), Err(asset::RatingGap::OutsideSupport));

        // A different registry with identical row values and revision
        // numbers must still produce a different checkpoint identity.
        let mut other = asset::RatingBook::default();
        other.append(event(0, 1), old).unwrap();
        let mut changed = s.clone();
        changed.rating = StructureRating::from_asset(read(&other).unwrap()).unwrap();
        check_equipment_route(train(), &long, std::slice::from_ref(&changed), scenario()).unwrap();
        assert_ne!(
            digest,
            equipment_basis_digest(train(), &long, std::slice::from_ref(&changed), scenario())
        );
        assert_eq!(
            prior
                .recheck_at_entry(
                    0,
                    Tick::new(20),
                    train(),
                    &long,
                    &changed,
                    scenario(),
                    3000,
                    &BTreeSet::new()
                )
                .unwrap_err()
                .issue,
            EquipmentIssue::StaleBasis
        );
        let mut wrong_span = s.clone();
        wrong_span.span = span(91).span;
        let mut wrong_time = s.clone();
        wrong_time.occupied = time(21, 30);
        wrong_time.rating.valid = wrong_time.occupied;
        let mut wrong_revision = s.clone();
        wrong_revision.rating.revision += 1;
        for bad in [wrong_span, wrong_time, wrong_revision] {
            assert_eq!(
                check_equipment_route(train(), &long, &[bad], scenario())
                    .unwrap_err()
                    .issue,
                EquipmentIssue::StaleBasis
            );
        }
        let mut relabelled = s;
        relabelled.rating.evidence = Evidence::ScenarioEnvelope(card());
        relabelled.clearance.as_mut().unwrap().evidence = Evidence::ScenarioEnvelope(card());
        assert_eq!(
            check_equipment_route(train(), &long, &[relabelled], card())
                .unwrap_err()
                .issue,
            EquipmentIssue::StaleBasis
        );
    }

    #[test]
    fn unresolved_structure_profile_does_not_disappear() {
        let mut crossing = passage();
        let mut r = bridge::rating(crossing.span);
        r.clearance = Some(asset::StructureClearance {
            profile: asset::ClearanceProfileRef(card()),
            evidence: frr_assets::ClaimRef::from_digest(scenario()),
        });
        assert_eq!(
            select(&mut crossing, r),
            Err(EquipmentIssue::ClearanceUnknown)
        );
    }

    #[test]
    fn m1_influence_declarations_present() {
        use frr_assets::influence::{
            AxleLoad, InfluenceCardRef, LoadEffectInterval, LoadEffectKind,
        };
        let axle = AxleLoad {
            offset_mm: 1545,
            kg: 32_432,
        };
        let effect = LoadEffectInterval {
            effect: LoadEffectKind::Shear,
            location_mm: 0,
            lo: 0,
            hi: 1700,
            governing_axle: 0,
        };
        let reference = InfluenceCardRef(scenario());
        assert_eq!(reference.0, scenario());
        eprintln!("M1 declaration check {axle:?} {effect:?} {reference:?}");
    }

    #[test]
    fn outcome_maps_one_to_one() {
        use asset::RatingOutcome as R;
        let c = vec![asset::MovementConditionRef(31)];
        assert_eq!(
            SpanVerdict::from(R::WithinNormal),
            SpanVerdict::WithinNormal
        );
        assert_eq!(
            SpanVerdict::from(R::WithConditions(c.clone())),
            SpanVerdict::WithConditions(c)
        );
        assert_eq!(
            SpanVerdict::from(R::Refused { governing: 7 }),
            SpanVerdict::Refused { governing: 7 }
        );
        for missing in [
            EvidenceGap::RatingMissing,
            EvidenceGap::OutsideSupport,
            EvidenceGap::ConversionMissing,
            EvidenceGap::OpenFinding,
        ] {
            assert_eq!(
                SpanVerdict::from(R::Insufficient { missing }),
                SpanVerdict::Insufficient { missing }
            );
        }
    }
}

#[path = "../../../fixtures/assets/brake/fixture.rs"]
pub mod brake_fixture;

#[test]
fn admitted_route_reads_brakes_in_vehicle_order() {
    use brake_fixture as b;
    use frr_assets::brake::{BrakeError, HandBrakeState, LeakageEvidence};
    let fleet = b::Fleet::synthetic();
    let mut store = fleet.store();
    for event in b::mixed(b::LeakAt::Rear) {
        store.append(event, None).unwrap();
    }
    let mut cars = consist(18_290);
    cars.truncate(3);
    for (vehicle, id) in cars.iter_mut().zip(b::CARS.into_iter().rev()) {
        vehicle.entity = b::entity(id);
    }
    let mut bridge = span(9);
    bridge.occupied = time(50, 60);
    let route = [bridge];
    let proposal = check_equipment_route(train(), &cars, &route, card())
        .unwrap()
        .into_owned();
    let first = b::key(50, 4);
    assert_eq!(
        proposal.brake_equipment_at(&store, b::key(49, 1)),
        Err(BrakeError::MissingCondition(b::REAR))
    );
    let at_entry = proposal.brake_equipment_at(&store, first).unwrap();
    assert_eq!(
        at_entry.iter().map(|r| r.asset).collect::<Vec<_>>(),
        [b::REAR, b::MIDDLE, b::HEAD]
    );
    assert_eq!(
        at_entry[0].leakage,
        LeakageEvidence::Measured {
            value: 35,
            unit: b::LEAK_UNIT,
            test: b::evidence(3)
        }
    );
    for (event, case) in b::verification() {
        store.append(event, case).unwrap();
    }
    let verified = proposal.brake_equipment_at(&store, b::key(50, 6)).unwrap();
    assert_eq!(verified[0].hand_brake, HandBrakeState::Unknown);
    assert!(matches!(
        verified[1].hand_brake,
        HandBrakeState::Inoperative { .. }
    ));
    assert_eq!(
        proposal.brake_equipment_at(&store, first).unwrap(),
        at_entry
    );
    cars[1].entity = key(3, b::MIDDLE.get());
    let missing = check_equipment_route(train(), &cars, &route, card()).unwrap();
    assert_eq!(
        missing.brake_equipment_at(&store, first),
        Err(BrakeError::UnregisteredEntity(cars[1].entity))
    );
    eprintln!(
        "checked route in reverse order, preserved the located leak and refused an unmapped vehicle with the same serial as an asset ID"
    );
}
