//! Static yard and plan data. All orientation is from track end A to B.
use super::*;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalComplexId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockToTrackPlanRef {
    pub id: u32,
    pub version: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockToTrackPlan {
    pub version: u32,
    pub assign: Vec<BlockTrackAssignment>,
    pub overflow: OverflowRule,
    pub formulation: TrackFormulation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverflowRule {
    Rehump,
    MultiStage,
    Hold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum YardKind {
    Hump,
    Flat,
    Intermodal,
    Interchange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum YardDataBasis {
    Synthetic,
    Digitized,
    Partner,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct YardSpec {
    pub id: YardId,
    pub kind: YardKind,
    pub complex: TerminalComplexId,
    pub receiving: Vec<TrackSpec>,
    pub bowl: Vec<TrackSpec>,
    pub departure: Vec<TrackSpec>,
    pub interchange: Vec<TrackSpec>,
    pub staging: Vec<TrackSpec>,
    pub rip: Vec<TrackSpec>,
    pub sort: SortSpec,
    pub servers: Vec<ServerPool>,
    pub leads: Vec<LeadSpec>,
    pub plan: BlockToTrackPlanRef,
    pub basis: YardDataBasis,
    pub colour: EvidenceColour,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum TrackRole {
    Receiving,
    Bowl,
    Departure,
    Interchange,
    Staging,
    Rip,
    RunThrough,
    Lead,
    Industry,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrackSpec {
    pub id: TrackId,
    pub role: TrackRole,
    pub clear_mm: u64,
    pub unit: UnitId,
    pub access: Vec<(TrackEnd, LeadId)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SortSpec {
    Hump {
        per_car: IntQuantileTable,
        push_engines: u8,
        trim_leads: u8,
    },
    Flat {
        leads: u8,
        per_cut: CutTimeTable,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CutTimeTable {
    pub cars: Vec<u16>,
    pub cuts: Vec<u16>,
    pub cells: Vec<IntQuantileTable>,
    pub digest: Blake3,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerPool {
    pub role: ServerRole,
    pub count_by_shift: [u8; 3],
    pub service: IntQuantileTable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum ServerRole {
    InboundInspect,
    AirTest,
    Trim,
    Rip,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeadSpec {
    pub id: LeadId,
    pub serves: Vec<TrackId>,
    pub conflicts: Vec<LeadId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpecFault {
    Document(String),
    FixtureIdentity,
    InvalidTrack(TrackId),
    InvalidLead(LeadId),
    InvalidPool(ServerRole),
    MissingInspection,
    ServiceTime,
    CutTable,
    Sort,
    DrawRegistry,
    InvalidShift,
}

impl CutTimeTable {
    pub fn new(
        cars: Vec<u16>,
        cuts: Vec<u16>,
        cells: Vec<IntQuantileTable>,
    ) -> Result<Self, SpecFault> {
        let digest = Self::digest(&cars, &cuts, &cells)?;
        Ok(Self {
            cars,
            cuts,
            cells,
            digest,
        })
    }

    fn digest(cars: &[u16], cuts: &[u16], cells: &[IntQuantileTable]) -> Result<Blake3, SpecFault> {
        if cars.len().checked_mul(cuts.len()) != Some(cells.len()) {
            return Err(SpecFault::CutTable);
        }
        let mut bytes = b"frr.yard.cut-time.v1\0".to_vec();
        for axis in [cars, cuts] {
            if axis.first() != Some(&1) || axis.windows(2).any(|w| w[0] >= w[1]) {
                return Err(SpecFault::CutTable);
            }
            bytes.extend_from_slice(&(axis.len() as u64).to_be_bytes());
            for key in axis {
                bytes.extend_from_slice(&key.to_be_bytes());
            }
        }
        for cell in cells {
            if cell.values()[0] <= 0 {
                return Err(SpecFault::ServiceTime);
            }
            bytes.extend_from_slice(cell.content().as_bytes());
        }
        Ok(Blake3::hash(&bytes))
    }

    /// Last breakpoint at or below each argument, row-major by car count.
    pub fn lookup(&self, cars: u16, cuts: u16) -> Option<&IntQuantileTable> {
        let row = self.cars.partition_point(|&x| x <= cars).checked_sub(1)?;
        let column = self.cuts.partition_point(|&x| x <= cuts).checked_sub(1)?;
        self.cells
            .get(row.checked_mul(self.cuts.len())?.checked_add(column)?)
    }
}

impl YardSpec {
    fn groups(&self) -> [(TrackRole, &[TrackSpec]); 6] {
        [
            (TrackRole::Receiving, &self.receiving),
            (TrackRole::Bowl, &self.bowl),
            (TrackRole::Departure, &self.departure),
            (TrackRole::Interchange, &self.interchange),
            (TrackRole::Staging, &self.staging),
            (TrackRole::Rip, &self.rip),
        ]
    }

    pub fn tracks(&self) -> impl Iterator<Item = &TrackSpec> {
        self.groups().into_iter().flat_map(|(_, tracks)| tracks)
    }

    pub fn validate(&self) -> Result<(), SpecFault> {
        let mut leads = BTreeMap::new();
        for lead in &self.leads {
            if leads.insert(lead.id, lead).is_some() || lead.serves.is_empty() {
                return Err(SpecFault::InvalidLead(lead.id));
            }
        }
        let mut ids = BTreeSet::new();
        let mut served = BTreeSet::new();
        for (role, tracks) in self.groups() {
            for track in tracks {
                if !ids.insert(track.id)
                    || track.role != role
                    || track.clear_mm == 0
                    || track.access.is_empty()
                {
                    return Err(SpecFault::InvalidTrack(track.id));
                }
                let mut access = BTreeSet::new();
                for &(end, id) in &track.access {
                    if !access.insert((end, id))
                        || !leads.get(&id).is_some_and(|l| l.serves.contains(&track.id))
                    {
                        return Err(SpecFault::InvalidTrack(track.id));
                    }
                    served.insert((id, track.id));
                }
            }
        }
        for lead in &self.leads {
            let mut conflicts = BTreeSet::new();
            if lead.serves.iter().any(|&t| !served.remove(&(lead.id, t)))
                || lead.conflicts.iter().any(|id| {
                    *id == lead.id
                        || !conflicts.insert(*id)
                        || !leads
                            .get(id)
                            .is_some_and(|l| l.conflicts.contains(&lead.id))
                })
            {
                return Err(SpecFault::InvalidLead(lead.id));
            }
        }
        let mut roles = BTreeSet::new();
        for pool in &self.servers {
            if !roles.insert(pool.role) || pool.service.values()[0] <= 0 {
                return Err(SpecFault::InvalidPool(pool.role));
            }
        }
        if !roles.contains(&ServerRole::InboundInspect) {
            return Err(SpecFault::MissingInspection);
        }
        match &self.sort {
            SortSpec::Hump {
                per_car,
                push_engines,
                trim_leads,
            } => {
                if self.kind != YardKind::Hump
                    || *push_engines == 0
                    || *trim_leads == 0
                    || per_car.values()[0] <= 0
                    || usize::from(*trim_leads) >= self.leads.len()
                {
                    return Err(SpecFault::Sort);
                }
            }
            SortSpec::Flat { leads, per_cut } => {
                if self.kind == YardKind::Hump
                    || *leads == 0
                    || usize::from(*leads) > self.leads.len()
                {
                    return Err(SpecFault::Sort);
                }
                if per_cut.digest
                    != CutTimeTable::digest(&per_cut.cars, &per_cut.cuts, &per_cut.cells)?
                {
                    return Err(SpecFault::CutTable);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
