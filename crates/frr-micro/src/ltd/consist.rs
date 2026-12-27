//! The ordered consist: integer positions and masses of each vehicle, head to
//! tail, for one consist revision (§15.13, §17.4).

use std::fmt;

use frr_core::key::{ConsistRevision, EntityKey};

/// One axle's place on its vehicle and the mass it carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AxleLoad {
    /// Distance behind the vehicle's leading striker face, mm.
    pub offset_mm: u32,
    /// Mass on the axle, kg.
    pub mass_kg: u32,
}

/// The fields of §16.6's `VehicleBasis` that the consist model reads: length
/// over strikers and the axle positions and loads. `frr-plan` owns the full
/// record and sits above this leaf (§35.2), so the caller passes these fields
/// for the vehicles of the revision, in consist order from the head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VehicleMass {
    pub entity: EntityKey,
    /// Length over strikers, mm.
    pub length_mm: u32,
    pub axles: Vec<AxleLoad>,
}

/// One vehicle placed in the consist. Distances run backward from the head
/// of the train, the leading striker face of the first vehicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacedVehicle {
    pub entity: EntityKey,
    /// Leading striker face behind the head of the train, mm.
    pub front_mm: u64,
    pub length_mm: u32,
    /// Sum of the axle loads, kg.
    pub mass_kg: u64,
    /// Mass centre behind the head of the train, mm, rounded toward the head.
    pub centre_mm: u64,
}

/// The ordered head-to-tail mass and position model of a consist revision.
///
/// The revision is carried, not recomputed: its digest has §17.4's canonical
/// form, which is owned upstream, and the caller binds the vehicles to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Consist {
    revision: ConsistRevision,
    vehicles: Vec<PlacedVehicle>,
    length_mm: u64,
    mass_kg: u64,
}

/// Why a consist could not be built. `position` counts from the head, from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsistError {
    Empty,
    ZeroLength { position: usize },
    NoAxles { position: usize },
    AxleOutside { position: usize, axle: usize },
    ZeroMass { position: usize },
}

impl fmt::Display for ConsistError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "consist has no vehicles"),
            Self::ZeroLength { position } => {
                write!(f, "vehicle {position} has zero length over strikers")
            }
            Self::NoAxles { position } => write!(f, "vehicle {position} has no axles"),
            Self::AxleOutside { position, axle } => {
                write!(
                    f,
                    "axle {axle} of vehicle {position} lies outside its strikers"
                )
            }
            Self::ZeroMass { position } => write!(f, "vehicle {position} carries no mass"),
        }
    }
}

impl std::error::Error for ConsistError {}

impl Consist {
    /// Place `vehicles`, given head to tail, end to end from the head.
    pub fn new(revision: ConsistRevision, vehicles: &[VehicleMass]) -> Result<Self, ConsistError> {
        if vehicles.is_empty() {
            return Err(ConsistError::Empty);
        }
        let mut placed = Vec::with_capacity(vehicles.len());
        let mut front_mm = 0u64;
        let mut total_kg = 0u64;
        for (position, vehicle) in vehicles.iter().enumerate() {
            if vehicle.length_mm == 0 {
                return Err(ConsistError::ZeroLength { position });
            }
            if vehicle.axles.is_empty() {
                return Err(ConsistError::NoAxles { position });
            }
            let mut mass_kg = 0u64;
            let mut moment = 0u128;
            for (axle, load) in vehicle.axles.iter().enumerate() {
                if load.offset_mm > vehicle.length_mm {
                    return Err(ConsistError::AxleOutside { position, axle });
                }
                mass_kg += u64::from(load.mass_kg);
                moment += u128::from(load.offset_mm) * u128::from(load.mass_kg);
            }
            if mass_kg == 0 {
                return Err(ConsistError::ZeroMass { position });
            }
            // The quotient is at most the vehicle length, so it fits in u64.
            let centre_in_vehicle = (moment / u128::from(mass_kg)) as u64;
            placed.push(PlacedVehicle {
                entity: vehicle.entity,
                front_mm,
                length_mm: vehicle.length_mm,
                mass_kg,
                centre_mm: front_mm + centre_in_vehicle,
            });
            front_mm += u64::from(vehicle.length_mm);
            total_kg += mass_kg;
        }
        Ok(Self {
            revision,
            vehicles: placed,
            length_mm: front_mm,
            mass_kg: total_kg,
        })
    }

    pub const fn revision(&self) -> ConsistRevision {
        self.revision
    }

    /// The vehicles, head to tail.
    pub fn vehicles(&self) -> &[PlacedVehicle] {
        &self.vehicles
    }

    /// Length over strikers of the whole consist, mm.
    pub const fn length_mm(&self) -> u64 {
        self.length_mm
    }

    pub const fn mass_kg(&self) -> u64 {
        self.mass_kg
    }
}
