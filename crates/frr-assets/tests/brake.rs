//! BD-0359. Check the evidence boundary through the dated public store.
#[path = "../../../fixtures/assets/brake/fixture.rs"]
pub mod fixture;

use fixture::*;
use frr_assets::{AssetId, InstallationId, brake::*};
use frr_core::quantity::{MeasureUnitId, ReportUnit};

#[test]
fn handbrake_operative_requires_evidence() {
    let fleet = Fleet::synthetic();
    let mut store = fleet.store();
    let state = HandBrakeState::Operative {
        evidence: evidence(1),
    };
    let mut event = report(HEAD, 1, BrakeObservation::HandBrake(state));
    event.evidence.version += 1;
    assert_eq!(store.append(event, None), Err(BrakeError::EvidenceMismatch));
    assert!(store.history(HEAD).is_empty());
    event.evidence = evidence(1);
    store.append(event, None).unwrap();
    assert_eq!(store.operative_hand_brake(HEAD, event.at), Ok(evidence(1)));
    let air = report(REAR, 2, BrakeObservation::AirTest(air(evidence(2))));
    store.append(air, None).unwrap();
    let replay = BrakeEvent {
        at: key(55, 3),
        observation: BrakeObservation::HandBrake(HandBrakeState::Operative {
            evidence: air.evidence,
        }),
        ..air
    };
    assert_eq!(
        store.append(replay, None),
        Err(BrakeError::ReusedEvidence(air.evidence))
    );
    assert_eq!(
        store.operative_hand_brake(REAR, replay.at),
        Err(BrakeError::HandBrakeUnproved(REAR))
    );
    eprintln!(
        "unmatched version and reused air-test evidence both refused. Matching hand inspection counted."
    );
}

#[test]
fn unknown_never_serviceable() {
    for field in ["valve", "leakage", "cylinder", "hand", "ecp"] {
        let fleet = Fleet::synthetic();
        let mut store = fleet.store();
        let mut equipment = air(evidence(1));
        let mut hand = HandBrakeState::Operative {
            evidence: evidence(1),
        };
        match field {
            "valve" => equipment.valve = ControlValveClass::Unknown,
            "leakage" => equipment.leakage = LeakageEvidence::Unknown,
            "cylinder" => equipment.cylinder = CylinderCondition::Unknown,
            "ecp" => equipment.ecp = EcpCapability::Unknown,
            _ => hand = HandBrakeState::Unknown,
        }
        let event = report(
            HEAD,
            1,
            BrakeObservation::Inspection {
                air: equipment,
                hand_brake: hand,
            },
        );
        store.append(event, None).unwrap();
        let manual = store.operative_hand_brake(HEAD, event.at);
        let pneumatic = store.pneumatic_inputs_at(&[HEAD], event.at);
        eprintln!("unknown {field}, hand {manual:?}, pneumatic {pneumatic:?}");
        if field == "hand" {
            assert_eq!(manual, Err(BrakeError::HandBrakeUnproved(HEAD)));
            assert_eq!(pneumatic.unwrap()[0].hand_brake, HandBrakeState::Unknown);
        } else {
            assert_eq!(pneumatic, Err(BrakeError::PneumaticInputUnproved(HEAD)));
            assert_eq!(
                manual,
                Ok(evidence(1)),
                "independent hand test should stand"
            );
        }
    }
}

#[test]
fn condition_at_is_dated() {
    let fleet = Fleet::synthetic();
    let mut store = fleet.store();
    let first = report(
        HEAD,
        10,
        BrakeObservation::HandBrake(HandBrakeState::Operative {
            evidence: evidence(10),
        }),
    );
    let second = report(HEAD, 20, BrakeObservation::AirTest(air(evidence(20))));
    let before = store.append(first, None).unwrap().condition;
    let after = store.append(second, None).unwrap().condition;
    let work = BrakeEvent {
        at: key(51, 1),
        ..report(
            HEAD,
            21,
            BrakeObservation::Work(frr_assets::CompletedWorkId::new_checked(123)),
        )
    };
    let retired = store.append(work, None).unwrap().condition;
    assert_eq!(store.condition_at(HEAD, key(50, 9)), Ok(None));
    assert_eq!(store.condition_at(HEAD, first.at), Ok(Some(&before)));
    assert_eq!(store.condition_at(HEAD, key(50, 19)), Ok(Some(&before)));
    assert_eq!(store.condition_at(HEAD, second.at), Ok(Some(&after)));
    assert_eq!(store.condition_at(HEAD, key(51, 0)), Ok(Some(&after)));
    assert_eq!(store.condition_at(HEAD, work.at), Ok(Some(&retired)));
    assert_eq!(retired.last_test, None);
    assert_eq!(
        store.condition_at(HEAD, key(1_000, 1)),
        Err(BrakeError::MissingVehicle(HEAD))
    );
    assert_eq!(store.condition_at(MIDDLE, work.at), Ok(None));
    for stale in [work, first, second] {
        assert_eq!(store.append(stale, None), Err(BrakeError::NonIncreasingKey));
    }
    assert_eq!(store.history(HEAD).len(), 3);
    eprintln!(
        "two reports at tick 50, work at 51, vehicle expired at 1000. Every predecessor and duplicate checked."
    );
}

#[test]
fn record_has_no_pneumatic_state() {
    let fleet = Fleet::synthetic();
    let mut store = fleet.store();
    let event = mixed(LeakAt::Head)[1];
    // Exhaustive destructuring fails to compile on any new field.
    let BrakeEquipmentCondition {
        asset,
        installation,
        as_of,
        valve,
        leakage,
        cylinder,
        hand_brake,
        ecp,
        last_test,
    } = store.append(event, None).unwrap().condition;
    assert_eq!(
        (asset, installation, as_of),
        (HEAD, fixture::installation(HEAD), event.at)
    );
    assert_eq!(last_test, Some(evidence(1)));
    assert_eq!(
        hand_brake,
        HandBrakeState::Operative {
            evidence: evidence(1)
        }
    );
    assert_eq!(
        AirEquipment {
            valve,
            leakage,
            cylinder,
            ecp
        },
        air(evidence(1))
    );
    eprintln!("exact nine-field equipment record checked with a measured leak");
}

#[test]
fn binding_and_scope_checks_are_atomic() {
    let fleet = Fleet::synthetic();
    let mut store = fleet.store();
    let valid = report(HEAD, 1, BrakeObservation::AirTest(air(evidence(1))));
    let wrong = BrakeEvent {
        installation: Some(InstallationId::new_checked(999)),
        ..valid
    };
    assert_eq!(
        store.append(wrong, None),
        Err(BrakeError::WrongInstallation(HEAD))
    );
    let unknown = AssetId::new_checked(900);
    assert_eq!(
        store.append(
            BrakeEvent {
                asset: unknown,
                ..valid
            },
            None
        ),
        Err(BrakeError::MissingVehicle(unknown))
    );
    let unit = LEAK_UNIT;
    let test = evidence(1);
    let inputs = air(test);
    for (air, expected) in [
        (air(evidence(3)), BrakeError::EvidenceMismatch),
        (
            AirEquipment {
                ecp: EcpCapability::Capable {
                    evidence: evidence(2),
                },
                ..inputs
            },
            BrakeError::EvidenceMismatch,
        ),
        (
            AirEquipment {
                valve: ControlValveClass::Conventional(99),
                ..inputs
            },
            BrakeError::UnknownValve(99),
        ),
        (
            AirEquipment {
                leakage: LeakageEvidence::Measured {
                    value: -1,
                    unit,
                    test,
                },
                ..inputs
            },
            BrakeError::InvalidLeakage,
        ),
        (
            AirEquipment {
                leakage: LeakageEvidence::Measured {
                    value: 42,
                    unit: ReportUnit::new(MeasureUnitId::from_registered(5)),
                    test,
                },
                ..inputs
            },
            BrakeError::InvalidLeakage,
        ),
    ] {
        let bad = BrakeEvent {
            observation: BrakeObservation::AirTest(air),
            ..valid
        };
        eprintln!("reject {bad:?} as {expected:?} without consuming its evidence");
        assert_eq!(store.append(bad, None), Err(expected));
    }
    assert!(store.history(HEAD).is_empty());
    store.append(valid, None).unwrap();
    assert_eq!(
        store.pneumatic_inputs_at(&[HEAD, HEAD], valid.at),
        Err(BrakeError::DuplicateVehicle(HEAD))
    );
    assert_eq!(
        store.pneumatic_inputs_at(&[HEAD, REAR], valid.at),
        Err(BrakeError::MissingCondition(REAR))
    );
}

#[test]
fn fixtures_cover_pneumatic_cases() {
    for location in [LeakAt::Head, LeakAt::Rear] {
        let fleet = Fleet::synthetic();
        let mut store = fleet.store();
        for event in mixed(location) {
            store.append(event, None).unwrap();
        }
        let rows = store.pneumatic_inputs_at(&FLEET, key(51, 1)).unwrap();
        assert_eq!(rows.iter().map(|r| r.asset).collect::<Vec<_>>(), FLEET);
        assert_eq!(rows[0].installation, None);
        assert_eq!(rows[0].valve, ControlValveClass::Conventional(72));
        assert_eq!(rows[1].valve, ControlValveClass::Conventional(71));
        assert_eq!(rows[2].valve, ControlValveClass::EcpOverlay);
        assert_eq!(rows[3].valve, ControlValveClass::EcpStandalone);
        assert_eq!(rows[2].leakage, LeakageEvidence::Class(2));
        for (pos, row) in rows.iter().enumerate() {
            let test = row.last_test.unwrap();
            let ecp = if pos >= 2 {
                EcpCapability::Capable { evidence: test }
            } else {
                EcpCapability::None
            };
            assert_eq!(row.ecp, ecp);
            if pos == (if location == LeakAt::Head { 1 } else { 3 }) {
                assert_eq!(
                    row.leakage,
                    LeakageEvidence::Measured {
                        value: 35,
                        unit: LEAK_UNIT,
                        test
                    }
                );
            } else if pos != 2 {
                assert_eq!(row.leakage, LeakageEvidence::Class(1));
            }
        }
        eprintln!(
            "{location:?}, loco plus three cars. Checked position, class, unit, report, valve and ECP capability."
        );
    }
}

#[test]
fn disposition_must_name_the_observed_vehicle_and_event() {
    let fleet = Fleet::synthetic();
    let mut store = fleet.store();
    let (event, disposition) = verification()[0].clone();
    let held = disposition.unwrap();
    let mut another = held.clone();
    another.car = entity(REAR);
    let mut late = held.clone();
    late.at = key(51, 1);
    let mut foreign = held.clone();
    foreign.evidence = evidence(3);
    for wrong in [another, late, foreign] {
        assert_eq!(
            store.append(event, Some(wrong)),
            Err(BrakeError::DispositionMismatch)
        );
    }
    let positive = report(
        MIDDLE,
        5,
        BrakeObservation::HandBrake(HandBrakeState::Operative {
            evidence: event.evidence,
        }),
    );
    assert_eq!(
        store.append(positive, Some(held.clone())),
        Err(BrakeError::DispositionMismatch)
    );
    let previous = store.append(event, Some(held.clone())).unwrap().condition;
    assert!(previous.has_defect());
    assert_eq!(store.history(MIDDLE).len(), 1);
    assert_eq!(
        store.dispositions_at(MIDDLE, event.at).collect::<Vec<_>>(),
        [&held]
    );
    eprintln!(
        "refused a different vehicle, event, evidence and a case without a defect before routing exactly once"
    );
}
