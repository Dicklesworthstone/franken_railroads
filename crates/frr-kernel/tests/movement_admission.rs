//! Issued operating rights on the same replay that owns the physical cars and slots.
//!
//! These are declared synthetic permissions, not evidence of real-world rights.
use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKind, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId},
    quantity::{CarMm, Kg, KgMm, Mm},
    time::{ScenarioEpoch, Tick, TickInterval, UtcMillis},
};
use frr_kernel::{
    Phase,
    entity::{Car, CarLocation, Consist, EntityRoster, SwitchWork},
    movement::{
        MovementError, MovementReplay, MovementScript, OperatingAssignment, OperatingPlan, RunStep,
        ScheduledSwitch, TrackResource, TrainRun,
    },
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
    rights::{
        DirectedSpan, EndpointBasis, EndpointConstraint, EndpointPair, FacilityId, LegSpec,
        OperatingAction, OperatingLeg, OperatingLegId, OperatingPermission, OperatingRightKind,
        PermissionSpec, PermissionState, RightId, RightsFinding, RightsPredicate,
        ScenarioRightsEvidence, TrScope, TravelDirection,
    },
};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(EntityKind::new_checked(kind, registry).unwrap(), serial).unwrap()
}

fn interval(start: i64, end: i64) -> TickInterval {
    TickInterval::new(Tick::new(start), Tick::new(end)).unwrap()
}

fn resource(id: u32, from: u128, to: u128, length: u64) -> TrackResource {
    let from = AnchorId::new(from);
    let to = AnchorId::new(to);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([17; 32])),
        from,
        to,
        u64::from(id),
        Mm::ZERO,
        Mm::new(length),
    )
    .unwrap();
    let link = LinkIdRegistry::default().mint(&birth).unwrap();
    let link = LinkVersionRef {
        link,
        geometry_version: GeometryVersionId::new(ContentHash::hash(&id.to_be_bytes())),
    };
    TrackResource {
        unit: UnitId::new_checked(id),
        span: SpanRef::linear(link, Mm::ZERO, Mm::new(length), TrackSlot::Main(1)).unwrap(),
        from,
        to,
    }
}

fn step(resource: &TrackResource, enter: i64, exit: i64, clear: i64) -> RunStep {
    RunStep {
        unit: resource.unit,
        from: resource.from,
        to: resource.to,
        enter: Tick::new(enter),
        exit: Tick::new(exit),
        clear: Tick::new(clear),
    }
}

fn fixture() -> (MovementScript, Vec<ScheduledSwitch>) {
    let resources = vec![resource(1, 1, 2, 10_000), resource(2, 2, 3, 20_000)];
    let custodian = RailroadId::new_checked(7);
    let cars = [
        Car {
            key: key(3, 1),
            tare: Kg::new(100),
            load: Kg::new(200),
            length: Mm::new(1_000),
        },
        Car {
            key: key(3, 2),
            tare: Kg::new(300),
            load: Kg::new(400),
            length: Mm::new(1_000),
        },
        Car {
            key: key(3, 3),
            tare: Kg::new(500),
            load: Kg::new(400),
            length: Mm::new(1_000),
        },
    ];
    let roster = EntityRoster::new(
        cars,
        [Consist {
            train: key(2, 1),
            cars: vec![key(3, 1), key(3, 2)],
        }],
        [(key(3, 3), custodian)],
    )
    .unwrap();
    let runs = vec![TrainRun {
        train: key(2, 1),
        railroad: RailroadId::new_checked(1),
        steps: vec![
            step(&resources[0], 0, 10, 15),
            step(&resources[1], 10, 30, 35),
        ],
    }];
    let switches = vec![ScheduledSwitch {
        at: Tick::new(-1),
        work: SwitchWork {
            train: key(2, 1),
            after: Some(key(3, 1)),
            set_out: vec![key(3, 2)],
            pick_up: vec![key(3, 3)],
            custodian,
        },
    }];
    (
        MovementScript {
            input: ContentHash::hash(b"declared freight rights fixture"),
            epoch: ScenarioEpoch::new(UtcMillis::new(0), ContentHash::hash(b"pinned calendar")),
            resources,
            roster,
            runs,
        },
        switches,
    )
}

fn plan_for(input: &MovementScript) -> OperatingPlan {
    let assignments = input
        .runs
        .iter()
        .enumerate()
        .map(|(index, run)| {
            let route: Vec<_> = run
                .steps
                .iter()
                .map(|step| {
                    let resource = input
                        .resources
                        .iter()
                        .find(|resource| resource.unit == step.unit)
                        .unwrap();
                    DirectedSpan {
                        span: resource.span,
                        direction: if step.from == resource.from {
                            TravelDirection::Increasing
                        } else {
                            TravelDirection::Decreasing
                        },
                    }
                })
                .collect();
            let permission = OperatingPermission::new(PermissionSpec {
                id: RightId::new(index as u128 + 1),
                kind: OperatingRightKind::DirectOperation,
                operating_carrier: run.railroad,
                commercial_carrier: None,
                route: route.clone(),
                actions: [OperatingAction::Transit].into_iter().collect(),
                traffic: ["freight".to_owned()].into_iter().collect(),
                valid: interval(-100, 100),
                endpoint_constraints: Vec::new(),
                evidence: ScenarioRightsEvidence {
                    declaration: ContentHash::hash(b"synthetic operator declaration"),
                    epoch: input.epoch.id(),
                },
            })
            .unwrap();
            let leg = OperatingLeg::new(
                LegSpec {
                    id: OperatingLegId::new(index as u128 + 1),
                    operating_carrier: run.railroad,
                    commercial_carrier: None,
                    route,
                    action: OperatingAction::Transit,
                    traffic: "freight".to_owned(),
                    window: TickInterval::new(run.steps[0].enter, run.steps.last().unwrap().clear)
                        .unwrap(),
                    leg_endpoints: None,
                    shipment_endpoints: None,
                },
                permission,
            )
            .unwrap();
            OperatingAssignment {
                train: run.train,
                leg,
                commercial_carrier: None,
                action: OperatingAction::Transit,
                traffic: "freight".to_owned(),
                leg_endpoints: None,
                shipment_endpoints: None,
            }
        })
        .collect();
    OperatingPlan { assignments }
}

fn reissue(
    assignment: &mut OperatingAssignment,
    change: impl FnOnce(&mut PermissionSpec, &mut LegSpec),
) {
    let mut permission = assignment.leg.permission().spec().clone();
    let mut leg = assignment.leg.spec().clone();
    change(&mut permission, &mut leg);
    assignment.leg = OperatingLeg::new(leg, OperatingPermission::new(permission).unwrap()).unwrap();
}

fn refused(
    input: MovementScript,
    switches: Vec<ScheduledSwitch>,
    plan: OperatingPlan,
    predicate: RightsPredicate,
) -> RightsFinding {
    let leg = plan.assignments[0].leg.spec().id;
    let right = plan.assignments[0].leg.permission().spec().id;
    let finding = match MovementReplay::with_operating_plan(input, switches, plan) {
        Err(MovementError::Rights(finding)) => finding,
        Err(other) => panic!("expected rights refusal {predicate:?}, got {other:?}"),
        Ok(_) => panic!("admitted a movement outside {predicate:?}"),
    };
    assert_eq!(finding.predicate, predicate);
    assert_eq!(finding.leg, leg);
    assert_eq!(finding.right, right);
    finding
}

fn add_opposing_train(input: &mut MovementScript, entry: i64) {
    let custodian = RailroadId::new_checked(2);
    input
        .roster
        .add_car(
            Car {
                key: key(3, 4),
                tare: Kg::new(1_000),
                load: Kg::new(1_000),
                length: Mm::new(1_000),
            },
            custodian,
        )
        .unwrap();
    input
        .roster
        .assemble(
            Consist {
                train: key(2, 2),
                cars: vec![key(3, 4)],
            },
            custodian,
        )
        .unwrap();
    let mut reverse = step(&input.resources[0], entry, entry + 10, entry + 15);
    std::mem::swap(&mut reverse.from, &mut reverse.to);
    input.runs.push(TrainRun {
        train: key(2, 2),
        railroad: custodian,
        steps: vec![reverse],
    });
}

#[test]
fn admitted_freight_uses_the_committed_cut_for_mass_and_usage() {
    let (input, switches) = fixture();
    let plan = plan_for(&input);
    let mut replay = MovementReplay::with_operating_plan(input, switches, plan).unwrap();
    let switch = replay.step().unwrap().unwrap();
    assert_eq!(switch.phase, Phase::Yard);
    assert_eq!(
        replay.roster().train_mass(key(2, 1)).unwrap(),
        Kg::new(1_200)
    );
    assert_eq!(
        replay.roster().location(key(3, 3)),
        Some(CarLocation::Train(key(2, 1)))
    );
    assert_eq!(
        replay.roster().location(key(3, 2)),
        Some(CarLocation::External(RailroadId::new_checked(7)))
    );
    assert_eq!(
        replay.usage().len(),
        0,
        "switching cannot credit line-haul movement"
    );
    let report = replay.run(100).unwrap();
    assert_eq!(report.events, 7);
    assert_eq!(report.pending, 0);
    assert_eq!(report.kg_mm, KgMm::new(36_000_000));
    assert_eq!(report.car_mm, CarMm::new(60_000));
    assert_eq!(report.distance_mm, 30_000);
    assert_eq!(report.cars, 3);
    let usage: Vec<_> = replay.usage().map(|(_, usage)| usage).collect();
    assert_eq!(usage.len(), 2);
    assert!(
        usage
            .iter()
            .all(|usage| usage.gross_kg == 1_200 && usage.railroad == RailroadId::new_checked(1))
    );
    assert_eq!(replay.roster().verify(), Ok(()));
    eprintln!("authorized freight moved the actual switched consist and credited each span once");
}

#[test]
fn commercial_carrier_cannot_stand_in_for_the_actual_haulage_operator() {
    let (mut input, switches) = fixture();
    let mut plan = plan_for(&input);
    let commercial = RailroadId::new_checked(2);
    plan.assignments[0].commercial_carrier = Some(commercial);
    reissue(&mut plan.assignments[0], |permission, leg| {
        permission.kind = OperatingRightKind::Haulage;
        permission.commercial_carrier = Some(commercial);
        leg.commercial_carrier = Some(commercial);
    });
    let mut control =
        MovementReplay::with_operating_plan(input.clone(), switches.clone(), plan.clone()).unwrap();
    assert_eq!(
        control.run(100).unwrap().pending,
        0,
        "the actual host may haul the commercial carrier's traffic"
    );
    input.runs[0].railroad = commercial;
    let finding = refused(input, switches, plan, RightsPredicate::OperatingCarrier);
    assert_eq!(finding.capable_carrier, Some(RailroadId::new_checked(1)));
    assert_eq!(finding.state, PermissionState::OutsideScope);
}

#[test]
fn direction_and_pinned_geometry_come_from_the_actual_run() {
    let (mut input, switches) = fixture();
    input.runs[0].steps.truncate(1);
    let plan = plan_for(&input);
    let first = &mut input.runs[0].steps[0];
    std::mem::swap(&mut first.from, &mut first.to);
    refused(input, switches, plan, RightsPredicate::Direction);

    let (mut input, switches) = fixture();
    let plan = plan_for(&input);
    let original = input.resources[0].span;
    let link = LinkVersionRef {
        link: original.link().link,
        geometry_version: GeometryVersionId::new(ContentHash::hash(b"replacement geometry")),
    };
    input.resources[0].span =
        SpanRef::linear(link, Mm::ZERO, original.length(), original.track()).unwrap();
    refused(input, switches, plan, RightsPredicate::Span);
}

#[test]
fn action_and_traffic_are_not_inferred_from_physical_reachability() {
    let (input, switches) = fixture();
    let mut plan = plan_for(&input);
    plan.assignments[0].action = OperatingAction::Pickup;
    refused(
        input.clone(),
        switches.clone(),
        plan,
        RightsPredicate::Action,
    );
    let mut plan = plan_for(&input);
    plan.assignments[0].traffic = "passenger".to_owned();
    refused(input, switches, plan, RightsPredicate::Traffic);
}

#[test]
fn a_script_cannot_silently_discard_the_rest_of_its_issued_operating_leg() {
    let (mut input, switches) = fixture();
    let plan = plan_for(&input);
    input.runs[0].steps.truncate(1);
    refused(input, switches, plan, RightsPredicate::Continuation);
}

#[test]
fn a_local_pickup_needs_local_scope_even_when_the_permission_lists_the_action() {
    let (input, switches) = fixture();
    let mut local = plan_for(&input);
    local.assignments[0].action = OperatingAction::Pickup;
    reissue(&mut local.assignments[0], |permission, leg| {
        permission.kind = OperatingRightKind::Trackage {
            scope: TrScope::Local,
        };
        permission.actions.insert(OperatingAction::Pickup);
        leg.action = OperatingAction::Pickup;
    });
    let mut control =
        MovementReplay::with_operating_plan(input.clone(), switches.clone(), local.clone())
            .unwrap();
    assert_eq!(control.run(100).unwrap().pending, 0);
    for (scope, state) in [
        (TrScope::Overhead, PermissionState::OutsideScope),
        (TrScope::Unspecified, PermissionState::Unresolved),
    ] {
        let mut restricted = local.clone();
        reissue(&mut restricted.assignments[0], |permission, _| {
            permission.kind = OperatingRightKind::Trackage { scope };
        });
        let finding = refused(
            input.clone(),
            switches.clone(),
            restricted,
            RightsPredicate::LocalScope,
        );
        assert_eq!(finding.state, state);
        assert_eq!(
            finding.capable_carrier, None,
            "an operator suggestion cannot repair missing service scope"
        );
    }
}

#[test]
fn permission_covers_the_whole_half_open_interval_through_actual_tail_clear() {
    let (input, switches) = fixture();
    let original = plan_for(&input);
    let mut boundary = original.clone();
    reissue(&mut boundary.assignments[0], |permission, _| {
        permission.valid = interval(0, 35)
    });
    let mut replay =
        MovementReplay::with_operating_plan(input.clone(), switches.clone(), boundary).unwrap();
    assert_eq!(
        replay.run(100).unwrap().pending,
        0,
        "clearance at the exclusive endpoint is allowed"
    );
    for (start, end) in [(0, 34), (1, 35), (-100, 0), (0, 30)] {
        let mut outside = original.clone();
        reissue(&mut outside.assignments[0], |permission, _| {
            permission.valid = interval(start, end)
        });
        refused(
            input.clone(),
            switches.clone(),
            outside,
            RightsPredicate::Validity,
        );
    }
    eprintln!(
        "head exit at 30 does not erase rights needed while the tail occupies track until 35"
    );
}

#[test]
fn a_different_scenario_epoch_cannot_reinterpret_the_same_tick_numbers() {
    let (mut input, switches) = fixture();
    let plan = plan_for(&input);
    input.epoch = ScenarioEpoch::new(UtcMillis::new(1), ContentHash::hash(b"pinned calendar"));
    refused(input, switches, plan, RightsPredicate::Epoch);
}

#[test]
fn actual_leg_and_shipment_endpoints_are_checked_separately_from_the_witness() {
    let endpoints = EndpointPair {
        origin: FacilityId::new(1),
        destination: FacilityId::new(2),
    };
    let different = EndpointPair {
        origin: FacilityId::new(1),
        destination: FacilityId::new(3),
    };
    for (basis, predicate) in [
        (EndpointBasis::OperatingLeg, RightsPredicate::LegEndpoints),
        (EndpointBasis::Shipment, RightsPredicate::ShipmentEndpoints),
    ] {
        let (input, switches) = fixture();
        let mut plan = plan_for(&input);
        reissue(&mut plan.assignments[0], |permission, leg| {
            permission.endpoint_constraints = vec![EndpointConstraint { basis, endpoints }];
            match basis {
                EndpointBasis::OperatingLeg => leg.leg_endpoints = Some(endpoints),
                EndpointBasis::Shipment => leg.shipment_endpoints = Some(endpoints),
            }
        });
        match basis {
            EndpointBasis::OperatingLeg => plan.assignments[0].leg_endpoints = Some(endpoints),
            EndpointBasis::Shipment => plan.assignments[0].shipment_endpoints = Some(endpoints),
        }
        let mut control =
            MovementReplay::with_operating_plan(input.clone(), switches.clone(), plan.clone())
                .unwrap();
        assert_eq!(control.run(100).unwrap().pending, 0);
        match basis {
            EndpointBasis::OperatingLeg => plan.assignments[0].leg_endpoints = Some(different),
            EndpointBasis::Shipment => plan.assignments[0].shipment_endpoints = Some(different),
        }
        refused(input, switches, plan, predicate);
    }
}

#[test]
fn an_unmapped_restricted_endpoint_stays_unresolved() {
    let (input, switches) = fixture();
    let mut plan = plan_for(&input);
    reissue(&mut plan.assignments[0], |permission, _| {
        permission.endpoint_constraints = vec![EndpointConstraint {
            basis: EndpointBasis::Shipment,
            endpoints: EndpointPair {
                origin: FacilityId::new(1),
                destination: FacilityId::new(2),
            },
        }];
    });
    let finding = refused(
        input,
        switches,
        plan,
        RightsPredicate::EndpointMapping(EndpointBasis::Shipment),
    );
    assert_eq!(finding.state, PermissionState::Unresolved);
    assert_eq!(finding.capable_carrier, None);
}

#[test]
fn valid_rights_do_not_free_an_occupied_approach_or_partially_commit_a_conflict() {
    let (mut input, switches) = fixture();
    add_opposing_train(&mut input, 14); // The first train's rear clears this unit at 15.
    let plan = plan_for(&input);
    let mut replay = MovementReplay::with_operating_plan(input, switches, plan).unwrap();
    replay.run(4).unwrap(); // Switch; enter first; head exit first; enter second.
    let checkpoint = replay.checkpoint();
    let report = replay.report();
    let roster = replay.roster().clone();
    let usage: Vec<_> = replay.usage().collect();
    assert_eq!(report.events, 4);
    assert_eq!(report.kg_mm, KgMm::new(12_000_000));
    for _ in 0..2 {
        assert!(matches!(replay.step(), Err(MovementError::Authority(_))));
        assert_eq!(
            replay.checkpoint(),
            checkpoint,
            "rejected entry must retain both the holder and pending request"
        );
        assert_eq!(replay.report(), report);
        assert_eq!(replay.roster(), &roster);
        assert_eq!(replay.usage().collect::<Vec<_>>(), usage);
    }
}

#[test]
fn every_committed_prefix_restores_the_rights_and_switched_physical_state() {
    let (input, switches) = fixture();
    let plan = plan_for(&input);
    let mut reference =
        MovementReplay::with_operating_plan(input.clone(), switches.clone(), plan.clone()).unwrap();
    reference.run(100).unwrap();
    let expected = reference.checkpoint();
    let mut prefix =
        MovementReplay::with_operating_plan(input.clone(), switches.clone(), plan.clone()).unwrap();
    for completed in 0..=7 {
        let cut = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_operating_plan(
            input.clone(),
            switches.clone(),
            plan.clone(),
            cut.bytes(),
            cut.digest(),
        )
        .unwrap();
        assert_eq!(restored.report().events, completed);
        restored.run(100).unwrap();
        assert_eq!(restored.checkpoint(), expected);
        assert_eq!(restored.roster(), reference.roster());
        prefix.step().unwrap();
    }
}

#[test]
fn checkpoint_binds_the_exact_issued_declaration_even_when_replacement_also_permits_the_run() {
    let (input, switches) = fixture();
    let plan = plan_for(&input);
    let mut replay =
        MovementReplay::with_operating_plan(input.clone(), switches.clone(), plan.clone()).unwrap();
    replay.run(4).unwrap();
    let cut = replay.checkpoint();
    let mut substituted = plan;
    reissue(&mut substituted.assignments[0], |permission, _| {
        permission.evidence.declaration =
            ContentHash::hash(b"another independently issued declaration");
    });
    let mut control =
        MovementReplay::with_operating_plan(input.clone(), switches.clone(), substituted.clone())
            .unwrap();
    assert_ne!(control.script_digest(), replay.script_digest());
    assert_eq!(
        control.run(100).unwrap().pending,
        0,
        "the substituted plan is valid in its own run"
    );
    assert!(
        MovementReplay::restore_with_operating_plan(
            input.clone(),
            switches.clone(),
            substituted,
            cut.bytes(),
            cut.digest(),
        )
        .is_err(),
        "a valid replacement cannot rewrite the permission at the saved frontier"
    );
    assert!(
        MovementReplay::restore_with_switches(input, switches, cut.bytes(), cut.digest()).is_err(),
        "a qualified checkpoint cannot silently drop its rights plan"
    );
}

#[test]
fn assignment_insertion_order_preserves_the_qualified_trace() {
    let (mut input, switches) = fixture();
    add_opposing_train(&mut input, 15); // Half-open reuse after the existing holder's release.
    let plan = plan_for(&input);
    let mut reordered = plan.clone();
    reordered.assignments.reverse();
    let mut first =
        MovementReplay::with_operating_plan(input.clone(), switches.clone(), plan).unwrap();
    input.runs.reverse();
    input.resources.reverse();
    let mut second = MovementReplay::with_operating_plan(input, switches, reordered).unwrap();
    assert_eq!(first.script_digest(), second.script_digest());
    first.run(100).unwrap();
    second.run(100).unwrap();
    assert_eq!(first.checkpoint(), second.checkpoint());
}

#[test]
fn retimed_departures_switches_and_rights_share_one_replay_and_restore_binding() {
    use frr_kernel::movement::{DepartureConsist, ReplayOptions};

    let (mut input, mut switches) = fixture();
    // Add the third car without setting one out: the departure really grows.
    switches[0].work.after = Some(key(3, 2));
    switches[0].work.set_out.clear();
    input.runs[0].steps = vec![
        step(&input.resources[0], 0, 10_000, 15_000),
        step(&input.resources[1], 10_000, 30_000, 35_000),
    ];
    let departure = DepartureConsist {
        train: key(2, 1),
        cars: vec![key(3, 1), key(3, 2), key(3, 3)],
        car_mass: Kg::new(1_900),
        car_length: Mm::new(3_000),
        locomotive_mass: Kg::new(100),
        locomotive_length: Mm::new(2_000),
        speed_mm_per_s: 1_000,
    };
    let mut plan = plan_for(&input);
    reissue(&mut plan.assignments[0], |permission, _| {
        permission.valid = interval(-100, 35_000);
    });
    let options = ReplayOptions {
        switches,
        handoffs: Vec::new(),
        possessions: Vec::new(),
        departures: Some(vec![departure]),
        operating_plan: Some(plan),
    };
    let mut complete = MovementReplay::with_options(input.clone(), options.clone()).unwrap();
    let report = complete.run(100).unwrap();
    assert_eq!(report.pending, 0);
    assert_eq!(report.events, 7);
    assert_eq!(report.kg_mm, KgMm::new(60_000_000));
    assert_eq!(report.car_mm, CarMm::new(90_000));
    assert_eq!(complete.usage().len(), 2);
    assert!(
        complete
            .usage()
            .all(|(_, movement)| movement.gross_kg == 2_000)
    );

    let mut prefix = MovementReplay::with_options(input.clone(), options.clone()).unwrap();
    assert_eq!(prefix.step().unwrap().unwrap().phase, Phase::Yard);
    assert_eq!(
        prefix.roster().train_length(key(2, 1)).unwrap(),
        Mm::new(3_000)
    );
    assert_eq!(prefix.usage().len(), 0);
    let cut = prefix.checkpoint();
    let mut resumed = MovementReplay::restore_with_options(
        input.clone(),
        options.clone(),
        cut.bytes(),
        cut.digest(),
    )
    .unwrap();
    resumed.run(100).unwrap();
    assert_eq!(resumed.checkpoint(), complete.checkpoint());
    assert_eq!(resumed.roster(), complete.roster());

    // Before the pickup, the shorter formation would clear at 34,000. Its
    // permission cannot authorize the retimed train's tail through 35,000.
    let mut expired = options.clone();
    reissue(
        &mut expired.operating_plan.as_mut().unwrap().assignments[0],
        |permission, _| {
            permission.valid = interval(-100, 34_000);
        },
    );
    assert!(matches!(
        MovementReplay::with_options(input.clone(), expired),
        Err(MovementError::Rights(RightsFinding {
            predicate: RightsPredicate::Validity,
            ..
        }))
    ));

    let mut other_departure = options.clone();
    other_departure.departures.as_mut().unwrap()[0].locomotive_mass = Kg::new(101);
    let independently_valid =
        MovementReplay::with_options(input.clone(), other_departure.clone()).unwrap();
    assert_ne!(independently_valid.script_digest(), prefix.script_digest());
    assert!(
        MovementReplay::restore_with_options(
            input.clone(),
            other_departure,
            cut.bytes(),
            cut.digest(),
        )
        .is_err(),
        "a different locomotive mass cannot replace the admitted departure at restore"
    );

    let mut other_witness = options;
    reissue(
        &mut other_witness.operating_plan.as_mut().unwrap().assignments[0],
        |permission, _| {
            permission.evidence.declaration =
                ContentHash::hash(b"replacement retimed operating declaration");
        },
    );
    let independently_valid =
        MovementReplay::with_options(input.clone(), other_witness.clone()).unwrap();
    assert_ne!(independently_valid.script_digest(), prefix.script_digest());
    assert!(
        MovementReplay::restore_with_options(input, other_witness, cut.bytes(), cut.digest(),)
            .is_err(),
        "a new rights witness cannot replace the one bound to the saved departure"
    );
    eprintln!(
        "pickup, locomotive mass, retimed tail clearance and operating rights survive restore together"
    );
}
