//! A real downward-only consumer of the shared equipment fixture. This
//! exercise stops at the D5 inputs, before any movement or proof decision.
#[path = "../../../fixtures/assets/brake/fixture.rs"]
pub mod fixture;

use fixture::*;
use frr_assets::{
    BrakeEquipmentCondition, ControlValveClass, CylinderCondition, EcpCapability, HandBrakeState,
    LeakageEvidence, brake::BrakeError,
};

#[test]
fn movement_reads_dated_brake_inputs_without_the_card() {
    let fleet = Fleet::synthetic();
    let mut store = fleet.store();
    for event in mixed(LeakAt::Head) {
        store.append(event, None).unwrap();
    }
    for (event, disposition) in verification() {
        store.append(event, disposition).unwrap();
    }
    let before = key(50, 4);
    let after = key(50, 6);
    let vehicles: Vec<BrakeEquipmentCondition> = store.pneumatic_inputs_at(&CARS, before).unwrap();
    assert_eq!(vehicles.len(), 3);
    assert_eq!(vehicles[0].valve, ControlValveClass::Conventional(71));
    assert_eq!(
        vehicles[0].cylinder,
        CylinderCondition::InLimits {
            piston_travel_mm: 120
        }
    );
    assert_eq!(vehicles[1].leakage, LeakageEvidence::Class(2));
    assert_eq!(
        vehicles[1].ecp,
        EcpCapability::Capable {
            evidence: evidence(2)
        }
    );
    assert_eq!(
        vehicles[2].hand_brake,
        HandBrakeState::Operative {
            evidence: evidence(3)
        }
    );
    let proved = |at| {
        CARS.into_iter()
            .filter_map(|id| store.operative_hand_brake(id, at).ok().map(|e| (id, e)))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        proved(before),
        [
            (HEAD, evidence(1)),
            (MIDDLE, evidence(2)),
            (REAR, evidence(3))
        ]
    );
    assert_eq!(proved(after), [(HEAD, evidence(1))]);
    assert!(matches!(
        store
            .condition_at(MIDDLE, after)
            .unwrap()
            .unwrap()
            .hand_brake,
        HandBrakeState::Inoperative { .. }
    ));
    assert_eq!(
        store.condition_at(REAR, after).unwrap().unwrap().hand_brake,
        HandBrakeState::Unknown
    );
    assert_eq!(
        store.pneumatic_inputs_at(&CARS, after),
        Err(BrakeError::PneumaticInputUnproved(MIDDLE))
    );
    eprintln!(
        "FX-KERN-12 input changed from three evidenced brakes to one. §15.13 input kept physical order and refused the unsupported car. Fixture BLAKE3 {}",
        frr_assets::ContentHash::hash(include_bytes!("../../../fixtures/assets/brake/fixture.rs"))
    );
}
