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
