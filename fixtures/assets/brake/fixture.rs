//! Synthetic equipment observations for FX-KERN-12 and §15.13. The unit
//! numbers, piston travel, measurements and classes are case inputs only.
use frr_assets::{brake::*, *};
use frr_claim::FixtureEvidence;
use frr_core::{
    key::{EntityKey, EntityKindRegistry, EventKey, LawVersionId, Phase},
    quantity::{MeasureUnitId, ReportUnit},
    service::{
        EvidenceId, MechanicalCaseId, MechanicalCaseRef, MechanicalDisposition,
        MechanicalDispositionRecord,
    },
    time::{ScenarioEpoch, Tick},
};

pub const HEAD: AssetId = AssetId::new_checked(1);
pub const MIDDLE: AssetId = AssetId::new_checked(2);
pub const REAR: AssetId = AssetId::new_checked(3);
pub const LOCO: AssetId = AssetId::new_checked(4);
pub const CARS: [AssetId; 3] = [HEAD, MIDDLE, REAR];
pub const FLEET: [AssetId; 4] = [LOCO, HEAD, MIDDLE, REAR];
pub const LEAK_UNIT: ReportUnit = ReportUnit::new(MeasureUnitId::from_registered(359));

pub fn entity(asset: AssetId) -> EntityKey {
    let code = if asset == LOCO { 7 } else { 3 };
    let kind = EntityKindRegistry::built_in().unwrap().kind(code).unwrap();
    EntityKey::new_checked(kind, asset.get() + 800).unwrap()
}

pub fn installation(asset: AssetId) -> Option<InstallationId> {
    (asset != LOCO).then(|| InstallationId::new_checked(asset.get() + 90))
}

pub fn key(t: i64, seq: u64) -> EventKey {
    let desk = EntityKey::new_checked(EntityKindRegistry::built_in().unwrap().kind(6).unwrap(), 4)
        .unwrap();
    EventKey {
        t: Tick::new(t),
        round: 0,
        phase: Phase::Observe,
        target: desk,
        origin: desk,
        oseq: seq,
    }
}

pub fn evidence(id: u32) -> EvidenceRef {
    EvidenceRef {
        id: EvidenceId::new(id),
        version: 1,
    }
}

fn stamp(position: u64) -> RecordTime {
    RecordTime {
        ledger_position: position,
        anchor: ContentHash::hash(&position.to_be_bytes()),
    }
}

pub struct Fleet {
    pub inventory: AssetRegistry,
    pub proof: FixtureEvidence,
}

impl Fleet {
    pub fn synthetic() -> Self {
        let mut inventory = AssetRegistry::default();
        for id in [HEAD, MIDDLE, REAR, LOCO] {
            let record = Asset {
                id,
                kind: if id == LOCO {
                    AssetKind::Locomotive
                } else {
                    AssetKind::FreightCar
                },
                parent: None,
                installed: installation(id),
                physical_spec: None,
                responsibility: None,
                valid: ValidWindow::new(
                    TimeBound::Exact(UtcMillis::new(1_000)),
                    TimeBound::Exact(UtcMillis::new(2_000)),
                )
                .unwrap(),
                recorded_at: stamp(id.get()),
            };
            inventory.register(record, None).unwrap();
        }
        Self {
            inventory,
            proof: FixtureEvidence::default(),
        }
    }

    pub fn store(&self) -> BrakeStore<'_> {
        BrakeStore::new(
            self.inventory.view(stamp(4)).unwrap(),
            &self.proof,
            ScenarioEpoch::new(
                UtcMillis::new(1_000),
                ContentHash::hash(b"BD-0359 fixture clock"),
            ),
            BrakeCatalog {
                vehicles: FLEET.map(|id| (id, entity(id))).into(),
                conventional: [71, 72].into(),
                leakage_units: [LEAK_UNIT.id()].into(),
            },
        )
        .unwrap()
    }
}

pub fn report(asset: AssetId, seq: u32, observation: BrakeObservation) -> BrakeEvent {
    BrakeEvent {
        asset,
        installation: installation(asset),
        at: key(50, u64::from(seq)),
        evidence: evidence(seq),
        observation,
    }
}

pub fn air(test: EvidenceRef) -> AirEquipment {
    AirEquipment {
        valve: ControlValveClass::Conventional(71),
        leakage: LeakageEvidence::Measured {
            value: 35,
            unit: LEAK_UNIT,
            test,
        },
        cylinder: CylinderCondition::InLimits {
            piston_travel_mm: 120,
        },
        ecp: EcpCapability::None,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LeakAt {
    Head,
    Rear,
}

/// Move the same measured leakage between end cars, holding consist order,
/// valve makeup and ECP capability fixed. No ECP link state is assumed.
pub fn mixed(leak_at: LeakAt) -> [BrakeEvent; 4] {
    let leaking = match leak_at {
        LeakAt::Head => HEAD,
        LeakAt::Rear => REAR,
    };
    FLEET.map(|id| {
        let seq = u32::try_from(id.get()).unwrap();
        let evidence = evidence(seq);
        let mut equipment = air(evidence);
        if id != leaking {
            equipment.leakage = LeakageEvidence::Class(if id == MIDDLE { 2 } else { 1 });
        }
        if id == MIDDLE || id == REAR {
            equipment.valve = if id == MIDDLE {
                ControlValveClass::EcpOverlay
            } else {
                ControlValveClass::EcpStandalone
            };
            equipment.ecp = EcpCapability::Capable { evidence };
        } else if id == LOCO {
            equipment.valve = ControlValveClass::Conventional(72);
        }
        report(
            id,
            seq,
            BrakeObservation::Inspection {
                air: equipment,
                hand_brake: HandBrakeState::Operative { evidence },
            },
        )
    })
}

pub fn defect_case() -> MechanicalCaseRef {
    MechanicalCaseRef {
        id: MechanicalCaseId::new(12),
        version: 2,
    }
}

/// At verification the middle car has a bad hand brake. A valid air test
/// on the rear car alone leaves that hand brake unproved.
pub fn verification() -> [(BrakeEvent, Option<MechanicalDispositionRecord>); 2] {
    let finding = FindingRef {
        case: defect_case(),
        evidence: evidence(5),
    };
    let bad = report(
        MIDDLE,
        5,
        BrakeObservation::HandBrake(HandBrakeState::Inoperative { finding }),
    );
    let held = MechanicalDispositionRecord {
        car: entity(MIDDLE),
        disposition: MechanicalDisposition::Held,
        case: finding.case,
        rule: LawVersionId::new_checked(35),
        at: bad.at,
        evidence: bad.evidence,
        supersedes: None,
    };
    [
        (bad, Some(held)),
        (
            report(REAR, 6, BrakeObservation::AirTest(air(evidence(6)))),
            None,
        ),
    ]
}
