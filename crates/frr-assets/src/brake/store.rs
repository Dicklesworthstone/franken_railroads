use super::*;
use crate::{AssetKind, AssetRegistryView, AssetVersion};
use frr_claim::EvidenceRead;
use frr_core::{
    key::{EntityKey, EntityKindRegistry},
    quantity::MeasureUnitId,
    service::{MechanicalDisposition, MechanicalDispositionRecord},
    time::ScenarioEpoch,
};
use std::collections::{BTreeMap, BTreeSet};

/// Case-supplied registrations. The physical asset ID and kernel entity
/// serial are independent namespaces, even in a synthetic fleet.
pub struct BrakeCatalog {
    pub vehicles: BTreeMap<AssetId, EntityKey>,
    pub conventional: BTreeSet<u16>,
    pub leakage_units: BTreeSet<MeasureUnitId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrakePublication {
    pub event: BrakeEvent,
    pub condition: BrakeEquipmentCondition,
    pub disposition: Option<MechanicalDispositionRecord>,
}

/// Each per-asset slice is strictly ordered by the complete event key.
/// A changed installation ends the reach of older evidence even before the
/// first inspection of the replacement. The inventory cut stays pinned.
pub struct BrakeStore<'a> {
    inventory: AssetRegistryView<'a>,
    proof: &'a dyn EvidenceRead,
    epoch: ScenarioEpoch,
    catalog: BrakeCatalog,
    by_entity: BTreeMap<EntityKey, AssetId>,
    rows: BTreeMap<AssetId, Vec<BrakePublication>>,
    // Each ref identifies a unit observation, including its scope. A
    // hand-brake result cannot be loaded again under an air report's ID.
    used: BTreeSet<EvidenceRef>,
}

impl<'a> BrakeStore<'a> {
    pub fn new(
        inventory: AssetRegistryView<'a>,
        proof: &'a dyn EvidenceRead,
        epoch: ScenarioEpoch,
        catalog: BrakeCatalog,
    ) -> Result<Self, BrakeError> {
        let mut by_entity = BTreeMap::new();
        for (&asset, &vehicle) in &catalog.vehicles {
            if by_entity.insert(vehicle, asset).is_some() {
                return Err(BrakeError::DuplicateVehicle(asset));
            }
        }
        Ok(Self {
            inventory,
            proof,
            epoch,
            catalog,
            by_entity,
            rows: BTreeMap::new(),
            used: BTreeSet::new(),
        })
    }

    pub fn vehicle(
        &self,
        asset: AssetId,
        at: EventKey,
    ) -> Result<(EntityKey, &AssetVersion), BrakeError> {
        let &entity = self
            .catalog
            .vehicles
            .get(&asset)
            .ok_or(BrakeError::MissingVehicle(asset))?;
        let time = self.epoch.at(at.t).map_err(|_| BrakeError::ClockOverflow)?;
        let row = self
            .inventory
            .resolve_at(asset, time, self.proof)
            .map_err(BrakeError::Inventory)?
            .ok_or(BrakeError::MissingVehicle(asset))?;
        let kind = EntityKindRegistry::built_in()
            .ok()
            .and_then(|kinds| kinds.record(entity.kind().code()))
            .map(|k| k.name.as_str());
        match (row.record.kind, kind) {
            (AssetKind::FreightCar, Some("Car")) | (AssetKind::Locomotive, Some("Locomotive")) => {
                Ok((entity, row))
            }
            _ => Err(BrakeError::WrongVehicle(asset)),
        }
    }

    /// A movement knows kernel entity keys. Resolve them with the same
    /// crosswalk that validated each publication, without a serial-number cast.
    pub fn for_entity_at(
        &self,
        vehicle: EntityKey,
        at: EventKey,
    ) -> Result<&BrakeEquipmentCondition, BrakeError> {
        let &id = self
            .by_entity
            .get(&vehicle)
            .ok_or(BrakeError::UnregisteredEntity(vehicle))?;
        self.required(id, at)
    }

    /// Validate the report, scope and D5 routing together before changing
    /// either index. Only the controlling desk can return a unit to service.
    pub fn append(
        &mut self,
        event: BrakeEvent,
        disposition: Option<MechanicalDispositionRecord>,
    ) -> Result<&BrakePublication, BrakeError> {
        let (entity, vehicle) = self.vehicle(event.asset, event.at)?;
        if vehicle.installation != event.installation {
            return Err(BrakeError::WrongInstallation(event.asset));
        }
        if self
            .history(event.asset)
            .last()
            .is_some_and(|r| r.event.at >= event.at)
        {
            return Err(BrakeError::NonIncreasingKey);
        }
        if self.used.contains(&event.evidence) {
            return Err(BrakeError::ReusedEvidence(event.evidence));
        }
        let condition = event.project()?;
        if let ControlValveClass::Conventional(id) = condition.valve
            && !self.catalog.conventional.contains(&id)
        {
            return Err(BrakeError::UnknownValve(id));
        }
        if let LeakageEvidence::Measured { value, unit, .. } = condition.leakage
            && (value < 0 || !self.catalog.leakage_units.contains(&unit.id()))
        {
            return Err(BrakeError::InvalidLeakage);
        }
        if condition.has_defect() != disposition.is_some() {
            return Err(BrakeError::DispositionMismatch);
        }
        if let Some(d) = &disposition
            && (d.car != entity
                || d.at != event.at
                || d.evidence != event.evidence
                || d.disposition == MechanicalDisposition::InService
                || d.supersedes.is_some_and(|at| at >= event.at)
                || matches!(condition.hand_brake, HandBrakeState::Inoperative { finding } if d.case != finding.case))
        {
            return Err(BrakeError::DispositionMismatch);
        }
        self.used.insert(event.evidence);
        let rows = self.rows.entry(event.asset).or_default();
        rows.push(BrakePublication {
            event,
            condition,
            disposition,
        });
        Ok(rows.last().expect("just appended the complete brake event"))
    }

    pub fn history(&self, asset: AssetId) -> &[BrakePublication] {
        self.rows.get(&asset).map_or(&[], Vec::as_slice)
    }

    pub fn condition_at(
        &self,
        asset: AssetId,
        key: EventKey,
    ) -> Result<Option<&BrakeEquipmentCondition>, BrakeError> {
        let (_, vehicle) = self.vehicle(asset, key)?;
        let rows = self.history(asset);
        let n = rows.partition_point(|r| r.event.at <= key);
        Ok(rows[..n]
            .last()
            .filter(|r| r.condition.installation == vehicle.installation)
            .map(|r| &r.condition))
    }

    /// A later test or work report never erases an earlier case. This is an
    /// ordered input stream to D5, which decides which cases are still open.
    pub fn dispositions_at(
        &self,
        asset: AssetId,
        key: EventKey,
    ) -> impl Iterator<Item = &MechanicalDispositionRecord> {
        self.history(asset)
            .iter()
            .take_while(move |r| r.event.at <= key)
            .filter_map(|r| r.disposition.as_ref())
    }

    fn required(
        &self,
        asset: AssetId,
        key: EventKey,
    ) -> Result<&BrakeEquipmentCondition, BrakeError> {
        self.condition_at(asset, key)?
            .ok_or(BrakeError::MissingCondition(asset))
    }

    /// The evidence required to count this particular hand brake. This says
    /// nothing about the number of brakes needed, their application or grade.
    pub fn operative_hand_brake(
        &self,
        asset: AssetId,
        key: EventKey,
    ) -> Result<EvidenceRef, BrakeError> {
        match self.required(asset, key)?.hand_brake {
            HandBrakeState::Operative { evidence } => Ok(evidence),
            _ => Err(BrakeError::HandBrakeUnproved(asset)),
        }
    }

    /// Preserve physical order and leakage location. An unsupported unit
    /// requires a declared envelope elsewhere. Never silently drop it.
    pub fn pneumatic_inputs_at(
        &self,
        consist: &[AssetId],
        key: EventKey,
    ) -> Result<Vec<BrakeEquipmentCondition>, BrakeError> {
        let mut seen = BTreeSet::new();
        consist
            .iter()
            .map(|&asset| {
                if !seen.insert(asset) {
                    return Err(BrakeError::DuplicateVehicle(asset));
                }
                let row = self.required(asset, key)?;
                if !row.air_inputs_known() {
                    return Err(BrakeError::PneumaticInputUnproved(asset));
                }
                Ok(*row)
            })
            .collect()
    }
}
