//! The normal physical replay checks exact synthetic equipment before a grant.
//! Travel is at 1,000 mm/s; a 10 m span plus 2 m of cars clears at 12,000 ms.
use frr_core::{
    ContentHash,
    key::{ConsistRevision, EntityKey, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId},
    quantity::{Kg, Mm},
    time::{ScenarioEpoch, Tick, TickInterval, UtcMillis},
};
use frr_kernel::{
    entity::{Car, Consist, EntityRoster},
    movement::*,
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
    rights::TravelDirection,
};
use frr_plan::check::equipment::*;

fn entity(kind: u8, serial: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(kind).unwrap(),
        serial,
    )
    .unwrap()
}
fn window(start: i64, end: i64) -> TickInterval {
    TickInterval::new(Tick::new(start), Tick::new(end)).unwrap()
}
fn box_profile(half: i32, top: i32) -> Vec<Point> {
    [(-half, -100), (half, -100), (half, top), (-half, top)]
        .into_iter()
        .map(|(x_mm, z_mm)| Point { x_mm, z_mm })
        .collect()
}
fn fixture() -> (MovementScript, EquipmentPlan) {
    let train = entity(2, 1);
    let cars: Vec<_> = (1..=2)
        .map(|i| Car {
            key: entity(3, i),
            tare: Kg::new(600),
            load: Kg::new(400),
            length: Mm::new(1000),
        })
        .collect();
    let members: Vec<_> = cars.iter().map(|c| c.key).collect();
    let vehicles: Vec<_> = members
        .iter()
        .map(|&entity| VehicleBasis {
            entity,
            lading_revision: 3,
            kind: EquipmentKind::Car,
            length_mm: 1000,
            truck_centres_mm: 600,
            axles: vec![
                AxleLoad {
                    offset_mm: 100,
                    mass_kg: 500,
                },
                AxleLoad {
                    offset_mm: 900,
                    mass_kg: 500,
                },
            ],
            loaded_outline: box_profile(400, 1000),
        })
        .collect();
    let roster = EntityRoster::new(
        cars,
        [Consist {
            train,
            cars: members,
        }],
        [],
    )
    .unwrap();
    let scenario = ContentHash::hash(b"synthetic restriction fixture");
    let from = AnchorId::new(1);
    let to = AnchorId::new(2);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([2; 32])),
        from,
        to,
        1,
        Mm::ZERO,
        Mm::new(10000),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(scenario),
    };
    let span = SpanRef::linear(link, Mm::ZERO, Mm::new(10000), TrackSlot::Main(1)).unwrap();
    let interval = window(0, 12000);
    let infrastructure = EquipmentSpan {
        span,
        occupied: interval,
        restriction_revision: 13,
        restrictions_valid: interval,
        restrictions: vec![],
        rating: StructureRating {
            revision: 2,
            evidence: Evidence::ScenarioEnvelope(scenario),
            valid: interval,
            form: RatingForm::IndividualEquipmentTable(vec![EquipmentRatingRow {
                kind: EquipmentKind::Car,
                length_mm: 900..1100,
                normal_gross_kg: 1100,
                maximum_gross_kg: Some(1300),
                max_axle_kg: Some(550),
            }]),
            above_normal: vec![MovementCondition::SpecialMovement(4)],
            always: vec![MovementCondition::MaximumSpeedMmS(1000)],
        },
        clearance: Some(Clearance {
            evidence: Evidence::ScenarioEnvelope(scenario),
            outline: box_profile(500, 1200),
            tolerance_mm: 0,
            curve: Curve::Tangent,
        }),
    };
    let facts = EquipmentFacts {
        consist: ConsistRevision {
            train,
            rev: 5,
            digest: ContentHash::hash(b"train revision five"),
        },
        vehicles,
        route: vec![infrastructure],
        directions: vec![TravelDirection::Increasing],
        scenario,
    };
    let plan = EquipmentPlan {
        assignments: vec![EquipmentAssignment {
            proposed: facts.clone(),
            truth: facts,
            speed_mm_s: 1000,
            granted: Default::default(),
        }],
    };
    let unit = UnitId::new_checked(1);
    let script = MovementScript {
        input: scenario,
        epoch: ScenarioEpoch::new(UtcMillis::new(0), scenario),
        resources: vec![TrackResource {
            unit,
            span,
            from,
            to,
        }],
        roster,
        runs: vec![TrainRun {
            train,
            railroad: RailroadId::new_checked(1),
            steps: vec![RunStep {
                unit,
                from,
                to,
                enter: Tick::ZERO,
                exit: Tick::new(10000),
                clear: Tick::new(12000),
            }],
        }],
    };
    (script, plan)
}

#[test]
fn guarded_checkpoint_resumes_at_each_frontier_and_rejects_drift() {
    let (script, plan) = fixture();
    let mut full =
        MovementReplay::with_equipment(script.clone(), Default::default(), plan.clone()).unwrap();
    assert_eq!(full.run(3).unwrap().events, 3);
    let expected = full.checkpoint();
    let mut prefix =
        MovementReplay::with_equipment(script.clone(), Default::default(), plan.clone()).unwrap();
    for i in 0..=3 {
        let cp = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_equipment(
            script.clone(),
            Default::default(),
            plan.clone(),
            cp.bytes(),
            cp.digest(),
        )
        .unwrap();
        assert_eq!(restored.report().events, i);
        restored.run(3).unwrap();
        assert_eq!(restored.checkpoint().bytes(), expected.bytes());
        assert!(MovementReplay::restore(script.clone(), cp.bytes(), cp.digest()).is_err());
        let mut drift = plan.clone();
        // An unused threshold in a still-valid truth table is consequential input.
        let RatingForm::IndividualEquipmentTable(rows) =
            &mut drift.assignments[0].truth.route[0].rating.form
        else {
            unreachable!()
        };
        rows[0].maximum_gross_kg = Some(1400);
        assert!(
            MovementReplay::restore_with_equipment(
                script.clone(),
                Default::default(),
                drift,
                cp.bytes(),
                cp.digest()
            )
            .is_err()
        );
        prefix.step().unwrap();
    }
}

#[test]
fn truth_changes_refuse_before_authority_and_leave_frontier_retryable() {
    let (script, original) = fixture();
    for plant in 0..6 {
        let mut plan = original.clone();
        let a = &mut plan.assignments[0];
        match plant {
            0 => a.truth.vehicles[0].lading_revision += 1,
            1 => a.truth.vehicles[0].loaded_outline[2].z_mm += 450,
            2 => a.truth.route[0].restriction_revision += 1,
            3 => a.truth.directions[0] = TravelDirection::Decreasing,
            4 => a.truth.vehicles.swap(0, 1),
            _ => a.truth.route[0].occupied.end = Tick::new(12001),
        }
        let mut replay =
            MovementReplay::with_equipment(script.clone(), Default::default(), plan).unwrap();
        let before = replay.checkpoint();
        let report = replay.report();
        for _ in 0..2 {
            assert!(
                matches!(replay.step(), Err(MovementError::EquipmentEntry(_))),
                "plant {plant}"
            );
            assert_eq!(replay.checkpoint().bytes(), before.bytes());
            assert_eq!(replay.report(), report);
            assert_eq!(replay.usage().len(), 0);
            assert_eq!(replay.observations().len(), 0);
        }
    }
}

#[test]
fn agreeing_views_cannot_override_the_physical_car_roster() {
    let (script, original) = fixture();
    for plant in 0..3 {
        let mut plan = original.clone();
        let a = &mut plan.assignments[0];
        match plant {
            0 => a.proposed.vehicles.swap(0, 1), // equal masses and lengths
            1 => a.proposed.vehicles[0].axles[1].mass_kg += 10, // within rating, wrong actual gross
            _ => {
                a.proposed.vehicles[0].length_mm += 20;
                a.proposed.vehicles[1].length_mm -= 20;
            } // same total
        }
        a.truth = a.proposed.clone();
        let mut replay =
            MovementReplay::with_equipment(script.clone(), Default::default(), plan).unwrap();
        assert!(
            matches!(replay.step(), Err(MovementError::EquipmentEntry(_))),
            "plant {plant}"
        );
    }
}

#[test]
fn proposed_condition_wrong_direction_and_wrong_tail_interval_fail_at_construction() {
    let (script, original) = fixture();
    for plant in 0..4 {
        let mut plan = original.clone();
        let a = &mut plan.assignments[0];
        match plant {
            0 => a.proposed.route[0].rating.always = vec![MovementCondition::MaximumSpeedMmS(999)],
            1 => a.proposed.directions[0] = TravelDirection::Decreasing,
            2 => a.proposed.route[0].occupied.end = Tick::new(11999),
            _ => {
                a.speed_mm_s = 999;
            } // cannot declare an artificially slow guarded movement
        }
        assert!(
            matches!(
                MovementReplay::with_equipment(script.clone(), Default::default(), plan),
                Err(MovementError::EquipmentProposal(_))
            ),
            "plant {plant}"
        );
    }
}

#[test]
fn individually_rated_power_must_match_its_departure_mass_and_length() {
    let (mut script, mut plan) = fixture();
    let train = script.runs[0].train;
    let clear = Tick::new(13000);
    script.runs[0].steps[0].clear = clear;
    let assignment = &mut plan.assignments[0];
    let proposal = &mut assignment.proposed;
    let mut locomotive = proposal.vehicles[0].clone();
    locomotive.entity = entity(7, 1);
    locomotive.kind = EquipmentKind::Locomotive;
    proposal.vehicles.insert(0, locomotive);
    let span = &mut proposal.route[0];
    span.occupied.end = clear;
    span.rating.valid.end = clear;
    span.restrictions_valid.end = clear;
    let RatingForm::IndividualEquipmentTable(rows) = &mut span.rating.form else {
        unreachable!()
    };
    let mut power_row = rows[0].clone();
    power_row.kind = EquipmentKind::Locomotive;
    rows.push(power_row);
    assignment.truth = proposal.clone();
    let options = ReplayOptions {
        departures: Some(vec![DepartureConsist {
            train,
            cars: script.roster.consist(train).unwrap().cars.clone(),
            car_mass: Kg::new(2000),
            car_length: Mm::new(2000),
            locomotive_mass: Kg::new(1000),
            locomotive_length: Mm::new(1000),
            speed_mm_per_s: 1000,
        }]),
        ..Default::default()
    };
    let mut admitted =
        MovementReplay::with_equipment(script.clone(), options.clone(), plan.clone()).unwrap();
    assert_eq!(admitted.run(3).unwrap().events, 3);
    assert_eq!(admitted.usage().next().unwrap().1.gross_kg, 3000);
    // Both equipment views agree on 980 kg. The physical departure still
    // contains 1,000 kg of power.
    let assignment = &mut plan.assignments[0];
    assignment.proposed.vehicles[0].axles[0].mass_kg -= 20;
    assignment.truth = assignment.proposed.clone();
    let mut refused = MovementReplay::with_equipment(script, options, plan).unwrap();
    assert!(matches!(
        refused.step(),
        Err(MovementError::EquipmentEntry(_))
    ));
    assert_eq!(refused.report().events, 0);
}
