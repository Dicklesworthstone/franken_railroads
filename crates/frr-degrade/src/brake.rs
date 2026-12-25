//! Mechanical inspection reports are observations. A latent failure draw,
//! brake readiness or a completed repair cannot substitute for a hand test.
use crate::{AssetKind, EventKey, Family, LoadedLaw, PRIOR_SOURCES, PriorSource};
use frr_assets::brake::{BrakeError, BrakeEvent, BrakePublication, BrakeStore};
use frr_core::{
    key::LawVersionId,
    service::{MechanicalCaseRef, MechanicalDisposition, MechanicalDispositionRecord},
};

/// D5 supplies the controlling case and applicable rule. This card routes
/// defects and never issues a movement refusal or a return to service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefectCase {
    pub case: MechanicalCaseRef,
    pub rule: LawVersionId,
    pub disposition: MechanicalDisposition,
    pub supersedes: Option<EventKey>,
}

impl LoadedLaw<'_> {
    /// An installed component's report must match the loaded mechanical law.
    pub fn publish_brake<'s>(
        &self,
        store: &'s mut BrakeStore<'_>,
        event: BrakeEvent,
        defect: Option<DefectCase>,
    ) -> Result<&'s BrakePublication, BrakeError> {
        if self.query.asset != event.asset {
            return Err(BrakeError::WrongVehicle(event.asset));
        }
        if event.installation != Some(self.query.installation) {
            return Err(BrakeError::WrongInstallation(event.asset));
        }
        self.prior
            .source()
            .publish(store, self.query.kind, event, defect)
    }
}

impl PriorSource {
    /// A fleet register may identify just the vehicle. Accept its direct
    /// observations without inventing a component ID to seed a hazard law.
    pub fn publish_vehicle_brake(
        &'static self,
        store: &mut BrakeStore<'_>,
        kind: AssetKind,
        event: BrakeEvent,
        defect: Option<DefectCase>,
    ) -> Result<(), BrakeError> {
        if event.installation.is_some() {
            return Err(BrakeError::WrongInstallation(event.asset));
        }
        self.publish(store, kind, event, defect).map(|_| ())
    }

    fn publish<'s>(
        &self,
        store: &'s mut BrakeStore<'_>,
        kind: AssetKind,
        event: BrakeEvent,
        defect: Option<DefectCase>,
    ) -> Result<&'s BrakePublication, BrakeError> {
        let (car, vehicle) = store.vehicle(event.asset, event.at)?;
        if self.family != Family::Mechanical
            || !PRIOR_SOURCES.contains(self)
            || vehicle.record.kind != kind
        {
            return Err(BrakeError::WrongVehicle(event.asset));
        }
        let disposition = defect.map(|d| MechanicalDispositionRecord {
            car,
            disposition: d.disposition,
            case: d.case,
            rule: d.rule,
            at: event.at,
            evidence: event.evidence,
            supersedes: d.supersedes,
        });
        #[cfg(feature = "mut-airtest-sets-handbrake")]
        let event = {
            use frr_assets::brake::{BrakeObservation, HandBrakeState};
            if let BrakeObservation::AirTest(air) = event.observation {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-airtest-sets-handbrake treated air report {:?} as a hand test",
                    event.evidence
                );
                BrakeEvent {
                    observation: BrakeObservation::Inspection {
                        air,
                        hand_brake: HandBrakeState::Operative {
                            evidence: event.evidence,
                        },
                    },
                    ..event
                }
            } else {
                event
            }
        };
        store.append(event, disposition)
    }
}
