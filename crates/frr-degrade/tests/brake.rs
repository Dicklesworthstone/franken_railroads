//! BD-0359. Mechanical publication into the same store read by movement.
#[path = "../../../fixtures/assets/brake/fixture.rs"]
pub mod fixture;

use fixture::*;
use frr_assets::brake::*;
use frr_core::{
    key::LawVersionId,
    service::{MechanicalDisposition, MechanicalDispositionRecord},
};
use frr_degrade::{
    AssetId, AssetKind, CardQuery, CompiledPrior, CompletedWorkId, ContentHash, Family, History,
    LoadedLaw, PRIOR_SOURCES, PriorSource, Regime, Timing, WorkScopeRef, brake::DefectCase,
};

fn mechanical() -> &'static PriorSource {
    PRIOR_SOURCES
        .iter()
        .find(|s| s.family == Family::Mechanical)
        .unwrap()
}

fn car_prior() -> CompiledPrior {
    mechanical()
        .compile(AssetKind::FreightCar, Regime::Reference)
        .unwrap()
}

fn loaded(prior: &CompiledPrior, id: AssetId) -> LoadedLaw<'_> {
    let query = CardQuery {
        version: prior.card.version,
        asset: id,
        kind: prior.kind(),
        installation: installation(id).unwrap(),
        scope: WorkScopeRef::new_checked(ContentHash::hash(b"synthetic brake test")),
        world: 359,
        regime: Regime::Reference,
        history: History::Original,
        timing: Timing::AtomicAtEnd,
        drivers: prior.card.drivers.iter().map(|d| (*d, 0)).collect(),
    };
    prior.load(&query, None).unwrap()
}

fn route() -> DefectCase {
    DefectCase {
        case: defect_case(),
        rule: LawVersionId::new_checked(35),
        disposition: MechanicalDisposition::Held,
        supersedes: None,
    }
}

#[test]
fn card_publishes_record() {
    let fleet = Fleet::synthetic();
    let mut store = fleet.store();
    let prior = car_prior();
    for event in mixed(LeakAt::Rear) {
        if event.asset == LOCO {
            mechanical()
                .publish_vehicle_brake(&mut store, AssetKind::Locomotive, event, None)
                .unwrap();
        } else {
            let law = loaded(&prior, event.asset);
            let row = law.publish_brake(&mut store, event, None).unwrap();
            assert_eq!(row.event, event);
            assert_eq!(row.disposition, None);
        }
        let history = store.history(event.asset);
        assert_eq!(history.len(), 1);
        assert_eq!(
            store.condition_at(event.asset, event.at),
            Ok(Some(&history[0].condition))
        );
        assert_eq!(
            store.operative_hand_brake(event.asset, event.at),
            Ok(event.evidence)
        );
        eprintln!(
            "mechanical card -> one row for {:?} at {:?}",
            event.asset, event.at
        );
    }
    let inputs = store.pneumatic_inputs_at(&FLEET, key(51, 1)).unwrap();
    assert_eq!(inputs.len(), 4);
    assert_eq!(
        inputs[3].leakage,
        LeakageEvidence::Measured {
            value: 35,
            unit: LEAK_UNIT,
            test: evidence(3)
        }
    );
}

#[test]
fn airtest_sets_handbrake_mutant_fails() {
    let fleet = Fleet::synthetic();
    let mut store = fleet.store();
    let prior = car_prior();
    let law = loaded(&prior, HEAD);
    let air_only = report(HEAD, 10, BrakeObservation::AirTest(air(evidence(10))));
    let row = law
        .publish_brake(&mut store, air_only, None)
        .unwrap()
        .condition;
    eprintln!(
        "single-car air test {:?} can establish measured leakage only in the air scope",
        row.last_test
    );
    assert_eq!(row.leakage, air(evidence(10)).leakage);
    assert_eq!(
        store.operative_hand_brake(HEAD, air_only.at),
        Err(BrakeError::HandBrakeUnproved(HEAD)),
        "an air test credited a hand brake at securement"
    );
    let manual = report(
        HEAD,
        11,
        BrakeObservation::HandBrake(HandBrakeState::Operative {
            evidence: evidence(11),
        }),
    );
    law.publish_brake(&mut store, manual, None).unwrap();
    assert_eq!(
        store.operative_hand_brake(HEAD, manual.at),
        Ok(evidence(11))
    );
}

#[test]
fn field_scope_not_inherited() {
    let fleet = Fleet::synthetic();
    let mut store = fleet.store();
    let prior = car_prior();
    let law = loaded(&prior, REAR);
    let both = mixed(LeakAt::Head)[3];
    law.publish_brake(&mut store, both, None).unwrap();
    let (air_only, _) = verification()[1].clone();
    let next = law
        .publish_brake(&mut store, air_only, None)
        .unwrap()
        .condition;
    assert_eq!(next.last_test, Some(evidence(6)));
    assert_eq!(
        next.hand_brake,
        HandBrakeState::Unknown,
        "single-car air test inherited or invented an operative hand brake"
    );
    assert_eq!(store.operative_hand_brake(REAR, both.at), Ok(both.evidence));
    let manual = report(
        REAR,
        7,
        BrakeObservation::HandBrake(HandBrakeState::Operative {
            evidence: evidence(7),
        }),
    );
    let partial = law
        .publish_brake(&mut store, manual, None)
        .unwrap()
        .condition;
    assert_eq!(partial.last_test, Some(evidence(7)));
    assert_eq!(partial.valve, ControlValveClass::Unknown);
    assert_eq!(partial.ecp, EcpCapability::Unknown);
    assert_eq!(partial.cylinder, CylinderCondition::Unknown);
    assert_eq!(partial.leakage, LeakageEvidence::Unknown);
    eprintln!("joint inspection, air only, hand only. No field survived outside its scope.");
}

#[test]
fn defective_handbrake_routes_to_disposition() {
    let fleet = Fleet::synthetic();
    let mut store = fleet.store();
    let prior = car_prior();
    let law = loaded(&prior, MIDDLE);
    let (bad, expected) = verification()[0].clone();
    assert_eq!(
        law.publish_brake(&mut store, bad, None),
        Err(BrakeError::DispositionMismatch)
    );
    let mut wrong = route();
    wrong.case.version += 1;
    assert_eq!(
        law.publish_brake(&mut store, bad, Some(wrong)),
        Err(BrakeError::DispositionMismatch)
    );
    assert!(store.history(MIDDLE).is_empty());
    let published = law.publish_brake(&mut store, bad, Some(route())).unwrap();
    assert_eq!(published.disposition, expected);
    let held = expected.unwrap();
    assert_eq!(
        MechanicalDispositionRecord::from_bytes(&held.to_bytes()),
        Ok(held.clone())
    );
    assert_eq!(
        store.operative_hand_brake(MIDDLE, bad.at),
        Err(BrakeError::HandBrakeUnproved(MIDDLE))
    );
    let work = report(
        MIDDLE,
        9,
        BrakeObservation::Work(CompletedWorkId::new_checked(8)),
    );
    let after = law.publish_brake(&mut store, work, None).unwrap();
    assert_eq!(after.condition.last_test, None);
    assert_eq!(after.condition.hand_brake, HandBrakeState::Unknown);
    assert_eq!(store.dispositions_at(MIDDLE, key(50, 4)).count(), 0);
    assert_eq!(
        store.dispositions_at(MIDDLE, work.at).collect::<Vec<_>>(),
        [&held]
    );
    eprintln!(
        "one held case at {:?}, retained through completed work without a return-to-service record",
        held.at
    );
}

#[test]
fn cylinder_defect_keeps_the_car_and_case() {
    let fleet = Fleet::synthetic();
    let mut store = fleet.store();
    let prior = car_prior();
    let law = loaded(&prior, HEAD);
    let bad = report(
        HEAD,
        8,
        BrakeObservation::Inspection {
            air: AirEquipment {
                cylinder: CylinderCondition::OutOfLimits {
                    piston_travel_mm: 300,
                },
                ..air(evidence(8))
            },
            hand_brake: HandBrakeState::Unknown,
        },
    );
    for wrong in [
        None,
        Some(DefectCase {
            disposition: MechanicalDisposition::InService,
            ..route()
        }),
        Some(DefectCase {
            supersedes: Some(bad.at),
            ..route()
        }),
    ] {
        assert_eq!(
            law.publish_brake(&mut store, bad, wrong),
            Err(BrakeError::DispositionMismatch)
        );
    }
    let row = law.publish_brake(&mut store, bad, Some(route())).unwrap();
    let held = row.disposition.as_ref().unwrap();
    assert_eq!(
        (held.car, held.at, held.evidence, held.case),
        (entity(HEAD), bad.at, bad.evidence, defect_case())
    );
    eprintln!(
        "out-of-limits cylinder routed to {:?}, separate from desk event target {:?}",
        held.car, bad.at.target
    );
    assert_eq!(
        store.pneumatic_inputs_at(&[HEAD], bad.at),
        Err(BrakeError::PneumaticInputUnproved(HEAD))
    );
}

#[test]
fn unrelated_card_cannot_publish_vehicle_facts() {
    let fleet = Fleet::synthetic();
    let mut store = fleet.store();
    let prior = car_prior();
    let [loco, head, middle, _] = mixed(LeakAt::Rear);
    let law = loaded(&prior, HEAD);
    assert_eq!(
        law.publish_brake(&mut store, middle, None),
        Err(BrakeError::WrongVehicle(MIDDLE))
    );
    let changed = BrakeEvent {
        installation: middle.installation,
        ..head
    };
    assert_eq!(
        law.publish_brake(&mut store, changed, None),
        Err(BrakeError::WrongInstallation(HEAD))
    );
    assert_eq!(
        mechanical().publish_vehicle_brake(&mut store, AssetKind::FreightCar, head, None),
        Err(BrakeError::WrongInstallation(HEAD))
    );
    assert_eq!(
        mechanical().publish_vehicle_brake(&mut store, AssetKind::FreightCar, loco, None),
        Err(BrakeError::WrongVehicle(LOCO))
    );
    let other = PRIOR_SOURCES
        .iter()
        .find(|s| s.family != Family::Mechanical)
        .unwrap();
    assert_eq!(
        other.publish_vehicle_brake(&mut store, AssetKind::Locomotive, loco, None),
        Err(BrakeError::WrongVehicle(LOCO))
    );
    assert!(FLEET.iter().all(|&asset| store.history(asset).is_empty()));
    eprintln!(
        "wrong family, vehicle, vehicle kind, installation and unscoped installed report all refused"
    );
}
