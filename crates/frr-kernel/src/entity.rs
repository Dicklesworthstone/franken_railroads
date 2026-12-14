//! Conserved car membership for the kernel's physical roster.
//!
//! Cars retain their identities through train assembly, split, coupling and
//! release. A car belongs to exactly one train or one declared external
//! custodian. Train length and gross mass are derived from the cars.
//! Explicit locomotive-only train identities contain no cars; their movement
//! adapter supplies and checks the locomotive complement independently.
//!
//! Mutations validate before changing state and return their explicit change
//! record. Kernel adapters stage that record in the committing transaction.
//! Track occupancy, legal custody-transfer triggers, locomotives and the full
//! car-cycle state remain with their owning adapters.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, RailroadId},
    quantity::{Kg, Mm},
};

mod switching;
pub use switching::SwitchWork;

const CAR_KIND: u8 = 3;
const TRAIN_KIND: u8 = 2;
const WIRE_TAG: &[u8] = b"frr-kernel/entity-roster/v1\0";
const LOCOMOTIVE_WIRE_TAG: &[u8] = b"frr-kernel/entity-roster/v2\0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Car {
    pub key: EntityKey,
    pub tare: Kg,
    pub load: Kg,
    pub length: Mm,
}

impl Car {
    pub fn gross_mass(&self) -> Result<Kg, EntityError> {
        self.tare
            .checked_add(self.load)
            .map_err(|_| EntityError::Overflow)
    }

    fn validate(&self) -> Result<(), EntityError> {
        require_kind(self.key, CAR_KIND)?;
        if self.tare == Kg::ZERO || self.length == Mm::ZERO {
            return Err(EntityError::InvalidCar(self.key));
        }
        self.gross_mass()?;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Consist {
    pub train: EntityKey,
    /// Ordered from the front of the train to its rear.
    pub cars: Vec<EntityKey>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarLocation {
    Train(EntityKey),
    External(RailroadId),
}

/// The changed roster facts, returned only after a successful transition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RosterChange {
    Arrived {
        car: Car,
        custodian: RailroadId,
    },
    Removed {
        car: Car,
        custodian: RailroadId,
    },
    Assembled {
        consist: Consist,
        custodian: RailroadId,
    },
    LocomotiveOnlyAssembled {
        train: EntityKey,
    },
    Released {
        consist: Consist,
        custodian: RailroadId,
    },
    Split {
        front: EntityKey,
        rear: EntityKey,
        at: usize,
    },
    Coupled {
        front: EntityKey,
        rear: EntityKey,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntityError {
    WrongKind {
        key: EntityKey,
        expected: u8,
    },
    InvalidCar(EntityKey),
    DuplicateCar(EntityKey),
    UnknownCar(EntityKey),
    DuplicateTrain(EntityKey),
    UnknownTrain(EntityKey),
    EmptyConsist(EntityKey),
    /// A locomotive-only identity cannot participate in freight-car work.
    LocomotiveOnly(EntityKey),
    DuplicateLocation(EntityKey),
    MissingLocation(EntityKey),
    LocationMismatch(EntityKey),
    InvalidSplit,
    EmptySwitchWork,
    CutMismatch(EntityKey),
    LoadMismatch {
        car: EntityKey,
        expected: Kg,
        actual: Kg,
    },
    Overflow,
    InvalidWire,
}

impl std::fmt::Display for EntityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "entity roster: {self:?}")
    }
}
impl std::error::Error for EntityError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Totals {
    mass: Kg,
    length: Mm,
}

impl Totals {
    fn combine(self, other: Self) -> Result<Self, EntityError> {
        Ok(Self {
            mass: self
                .mass
                .checked_add(other.mass)
                .map_err(|_| EntityError::Overflow)?,
            length: self
                .length
                .checked_add(other.length)
                .map_err(|_| EntityError::Overflow)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Train {
    consist: Consist,
    totals: Totals,
    locomotive_only: bool,
}

/// Read-only accessors keep the roster's membership and totals consistent.
/// Operations inspect their affected consists without cloning the whole world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityRoster {
    cars: BTreeMap<EntityKey, Car>,
    trains: BTreeMap<EntityKey, Train>,
    locations: BTreeMap<EntityKey, CarLocation>,
}

impl EntityRoster {
    /// Inspect the only payload change admitted by the unloading adapter. A
    /// train must have set the car out first; no identity, tare, dimensions or
    /// custody changes with the payload. The expected load makes stale work a
    /// refusal instead of silently unloading different freight.
    pub(crate) fn checked_unload(
        &self,
        car: EntityKey,
        custodian: RailroadId,
        expected: Kg,
    ) -> Result<Car, EntityError> {
        let mut record = *self.cars.get(&car).ok_or(EntityError::UnknownCar(car))?;
        self.require_external(car, custodian)?;
        if expected == Kg::ZERO || record.load != expected {
            return Err(EntityError::LoadMismatch {
                car,
                expected,
                actual: record.load,
            });
        }
        record.load = Kg::ZERO;
        Ok(record)
    }

    /// Called only after an unloading completion's transaction commits.
    pub(crate) fn unload(
        &mut self,
        car: EntityKey,
        custodian: RailroadId,
        expected: Kg,
    ) -> Result<(), EntityError> {
        let record = self.checked_unload(car, custodian, expected)?;
        self.cars.insert(car, record);
        Ok(())
    }

    /// Only a kernel adapter that has authenticated the qualifying handoff may
    /// change this field. Car identity, lading and physical membership survive.
    pub(crate) fn transfer_custody(
        &mut self,
        car: EntityKey,
        from: RailroadId,
        to: RailroadId,
    ) -> Result<(), EntityError> {
        if from == to || self.location(car) != Some(CarLocation::External(from)) {
            return Err(EntityError::LocationMismatch(car));
        }
        self.locations.insert(car, CarLocation::External(to));
        Ok(())
    }

    pub fn new(
        cars: impl IntoIterator<Item = Car>,
        consists: impl IntoIterator<Item = Consist>,
        external: impl IntoIterator<Item = (EntityKey, RailroadId)>,
    ) -> Result<Self, EntityError> {
        let mut roster = Self {
            cars: BTreeMap::new(),
            trains: BTreeMap::new(),
            locations: BTreeMap::new(),
        };
        for car in cars {
            car.validate()?;
            if roster.cars.insert(car.key, car).is_some() {
                return Err(EntityError::DuplicateCar(car.key));
            }
        }
        for consist in consists {
            require_kind(consist.train, TRAIN_KIND)?;
            if roster.trains.contains_key(&consist.train) {
                return Err(EntityError::DuplicateTrain(consist.train));
            }
            let totals = roster.sum_consist(&consist)?;
            for &car in &consist.cars {
                if roster
                    .locations
                    .insert(car, CarLocation::Train(consist.train))
                    .is_some()
                {
                    return Err(EntityError::DuplicateLocation(car));
                }
            }
            roster.trains.insert(
                consist.train,
                Train {
                    consist,
                    totals,
                    locomotive_only: false,
                },
            );
        }
        for (car, custodian) in external {
            if !roster.cars.contains_key(&car) {
                return Err(EntityError::UnknownCar(car));
            }
            if roster
                .locations
                .insert(car, CarLocation::External(custodian))
                .is_some()
            {
                return Err(EntityError::DuplicateLocation(car));
            }
        }
        for &car in roster.cars.keys() {
            if !roster.locations.contains_key(&car) {
                return Err(EntityError::MissingLocation(car));
            }
        }
        Ok(roster)
    }

    pub fn cars(&self) -> impl ExactSizeIterator<Item = &Car> {
        self.cars.values()
    }

    pub fn car(&self, car: EntityKey) -> Option<&Car> {
        self.cars.get(&car)
    }

    pub fn consists(&self) -> impl ExactSizeIterator<Item = &Consist> {
        self.trains.values().map(|train| &train.consist)
    }

    pub fn consist(&self, train: EntityKey) -> Option<&Consist> {
        self.trains.get(&train).map(|train| &train.consist)
    }

    /// An explicit car-free train identity. Its zero totals describe freight
    /// cars only; they never admit a zero-mass or zero-length physical movement.
    pub fn is_locomotive_only(&self, train: EntityKey) -> bool {
        self.trains
            .get(&train)
            .is_some_and(|train| train.locomotive_only)
    }

    pub fn location(&self, car: EntityKey) -> Option<CarLocation> {
        self.locations.get(&car).copied()
    }

    pub fn train_mass(&self, train: EntityKey) -> Result<Kg, EntityError> {
        Ok(self.train(train)?.totals.mass)
    }

    pub fn train_length(&self, train: EntityKey) -> Result<Mm, EntityError> {
        Ok(self.train(train)?.totals.length)
    }

    pub fn add_car(
        &mut self,
        car: Car,
        custodian: RailroadId,
    ) -> Result<RosterChange, EntityError> {
        car.validate()?;
        if self.cars.contains_key(&car.key) {
            return Err(EntityError::DuplicateCar(car.key));
        }
        self.locations
            .insert(car.key, CarLocation::External(custodian));
        self.cars.insert(car.key, car);
        Ok(RosterChange::Arrived { car, custodian })
    }

    /// Removal requires an explicitly named external custodian. A car on a
    /// train must first be released from its physical consist.
    pub fn remove_car(
        &mut self,
        car: EntityKey,
        custodian: RailroadId,
    ) -> Result<RosterChange, EntityError> {
        let record = *self.cars.get(&car).ok_or(EntityError::UnknownCar(car))?;
        self.require_external(car, custodian)?;
        self.cars.remove(&car);
        self.locations.remove(&car);
        Ok(RosterChange::Removed {
            car: record,
            custodian,
        })
    }

    pub fn assemble(
        &mut self,
        consist: Consist,
        custodian: RailroadId,
    ) -> Result<RosterChange, EntityError> {
        require_kind(consist.train, TRAIN_KIND)?;
        if self.trains.contains_key(&consist.train) {
            return Err(EntityError::DuplicateTrain(consist.train));
        }
        let totals = self.sum_consist(&consist)?;
        for &car in &consist.cars {
            self.require_external(car, custodian)?;
        }
        for &car in &consist.cars {
            self.locations
                .insert(car, CarLocation::Train(consist.train));
        }
        self.trains.insert(
            consist.train,
            Train {
                consist: consist.clone(),
                totals,
                locomotive_only: false,
            },
        );
        Ok(RosterChange::Assembled { consist, custodian })
    }

    /// Register a locomotive-only service without inventing a freight car.
    /// Ordinary assembly still requires a nonempty car consist. This identity
    /// remains car-free; named locomotive custody belongs to the power adapter.
    pub fn assemble_locomotive_only(
        &mut self,
        train: EntityKey,
    ) -> Result<RosterChange, EntityError> {
        require_kind(train, TRAIN_KIND)?;
        if self.trains.contains_key(&train) {
            return Err(EntityError::DuplicateTrain(train));
        }
        self.trains.insert(
            train,
            Train {
                consist: Consist {
                    train,
                    cars: Vec::new(),
                },
                totals: Totals {
                    mass: Kg::ZERO,
                    length: Mm::ZERO,
                },
                locomotive_only: true,
            },
        );
        Ok(RosterChange::LocomotiveOnlyAssembled { train })
    }

    pub fn release(
        &mut self,
        train: EntityKey,
        custodian: RailroadId,
    ) -> Result<RosterChange, EntityError> {
        let removed = self
            .trains
            .remove(&train)
            .ok_or(EntityError::UnknownTrain(train))?;
        for &car in &removed.consist.cars {
            self.locations.insert(car, CarLocation::External(custodian));
        }
        Ok(RosterChange::Released {
            consist: removed.consist,
            custodian,
        })
    }

    /// Keep the prefix on the existing train and move the suffix to a fresh
    /// train identity. Both resulting consists must contain at least one car.
    pub fn split(
        &mut self,
        train: EntityKey,
        at: usize,
        rear: EntityKey,
    ) -> Result<RosterChange, EntityError> {
        require_kind(rear, TRAIN_KIND)?;
        if self.trains.contains_key(&rear) {
            return Err(EntityError::DuplicateTrain(rear));
        }
        let existing = self.train(train)?;
        if existing.locomotive_only {
            return Err(EntityError::LocomotiveOnly(train));
        }
        if at == 0 || at >= existing.consist.cars.len() {
            return Err(EntityError::InvalidSplit);
        }
        let front = Consist {
            train,
            cars: existing.consist.cars[..at].to_vec(),
        };
        let back = Consist {
            train: rear,
            cars: existing.consist.cars[at..].to_vec(),
        };
        let front_totals = self.sum_consist(&front)?;
        let rear_totals = self.sum_consist(&back)?;
        for &car in &back.cars {
            self.locations.insert(car, CarLocation::Train(rear));
        }
        self.trains.insert(
            train,
            Train {
                consist: front,
                totals: front_totals,
                locomotive_only: false,
            },
        );
        self.trains.insert(
            rear,
            Train {
                consist: back,
                totals: rear_totals,
                locomotive_only: false,
            },
        );
        Ok(RosterChange::Split {
            front: train,
            rear,
            at,
        })
    }

    /// Append the rear train's ordered cars and retire its consist identity.
    pub fn couple(
        &mut self,
        front: EntityKey,
        rear: EntityKey,
    ) -> Result<RosterChange, EntityError> {
        if front == rear {
            return Err(EntityError::DuplicateTrain(front));
        }
        for train in [front, rear] {
            if self.train(train)?.locomotive_only {
                return Err(EntityError::LocomotiveOnly(train));
            }
        }
        let totals = self
            .train(front)?
            .totals
            .combine(self.train(rear)?.totals)?;
        let rear_train = self.trains.remove(&rear).expect("validated rear train");
        for &car in &rear_train.consist.cars {
            self.locations.insert(car, CarLocation::Train(front));
        }
        let front_train = self.trains.get_mut(&front).expect("validated front train");
        front_train.consist.cars.extend(rear_train.consist.cars);
        front_train.totals = totals;
        Ok(RosterChange::Coupled { front, rear })
    }

    /// Recompute every consist and compare its membership and cached totals.
    pub fn verify(&self) -> Result<(), EntityError> {
        let mut seen = BTreeSet::new();
        for (&key, train) in &self.trains {
            require_kind(key, TRAIN_KIND)?;
            let totals = if train.locomotive_only {
                if !train.consist.cars.is_empty() {
                    return Err(EntityError::LocomotiveOnly(key));
                }
                Totals {
                    mass: Kg::ZERO,
                    length: Mm::ZERO,
                }
            } else {
                self.sum_consist(&train.consist)?
            };
            if train.consist.train != key || totals != train.totals {
                return Err(EntityError::InvalidWire);
            }
            for &car in &train.consist.cars {
                if !seen.insert(car) {
                    return Err(EntityError::DuplicateLocation(car));
                }
                if self.location(car) != Some(CarLocation::Train(key)) {
                    return Err(EntityError::LocationMismatch(car));
                }
            }
        }
        for (&key, car) in &self.cars {
            car.validate()?;
            if car.key != key {
                return Err(EntityError::InvalidCar(key));
            }
            match self.location(key) {
                Some(CarLocation::External(_)) if !seen.contains(&key) => {}
                Some(CarLocation::Train(_)) if seen.contains(&key) => {}
                _ => return Err(EntityError::LocationMismatch(key)),
            }
        }
        if self.locations.len() != self.cars.len() {
            return Err(EntityError::InvalidWire);
        }
        Ok(())
    }

    fn train(&self, train: EntityKey) -> Result<&Train, EntityError> {
        self.trains
            .get(&train)
            .ok_or(EntityError::UnknownTrain(train))
    }

    fn require_external(&self, car: EntityKey, custodian: RailroadId) -> Result<(), EntityError> {
        if self.location(car) == Some(CarLocation::External(custodian)) {
            Ok(())
        } else {
            Err(EntityError::LocationMismatch(car))
        }
    }

    fn sum_consist(&self, consist: &Consist) -> Result<Totals, EntityError> {
        if consist.cars.is_empty() {
            return Err(EntityError::EmptyConsist(consist.train));
        }
        let mut seen = BTreeSet::new();
        let mut totals = Totals {
            mass: Kg::ZERO,
            length: Mm::ZERO,
        };
        for &key in &consist.cars {
            if !seen.insert(key) {
                return Err(EntityError::DuplicateLocation(key));
            }
            let car = self.cars.get(&key).ok_or(EntityError::UnknownCar(key))?;
            totals = totals.combine(Totals {
                mass: car.gross_mass()?,
                length: car.length,
            })?;
        }
        Ok(totals)
    }

    pub fn encode(&self) -> Vec<u8> {
        let has_locomotive_only = self.trains.values().any(|train| train.locomotive_only);
        let mut bytes = if has_locomotive_only {
            LOCOMOTIVE_WIRE_TAG.to_vec()
        } else {
            WIRE_TAG.to_vec()
        };
        write_u64(&mut bytes, self.cars.len() as u64);
        for car in self.cars.values() {
            bytes.extend_from_slice(&car.key.to_bytes());
            write_u64(&mut bytes, car.tare.get());
            write_u64(&mut bytes, car.load.get());
            write_u64(&mut bytes, car.length.get());
            match self.locations[&car.key] {
                CarLocation::Train(train) => {
                    bytes.push(0);
                    bytes.extend_from_slice(&train.to_bytes());
                }
                CarLocation::External(custodian) => {
                    bytes.push(1);
                    bytes.extend_from_slice(&custodian.to_bytes());
                }
            }
        }
        write_u64(&mut bytes, self.trains.len() as u64);
        for train in self.trains.values() {
            bytes.extend_from_slice(&train.consist.train.to_bytes());
            if has_locomotive_only {
                bytes.push(u8::from(train.locomotive_only));
            }
            write_u64(&mut bytes, train.consist.cars.len() as u64);
            for car in &train.consist.cars {
                bytes.extend_from_slice(&car.to_bytes());
            }
        }
        bytes
    }

    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.encode())
    }

    /// Decode canonical ordering and then rebuild all cached totals. A saved
    /// car's declared train must agree with the train's ordered membership.
    pub fn restore(bytes: &[u8]) -> Result<Self, EntityError> {
        let registry = EntityKindRegistry::built_in().map_err(|_| EntityError::InvalidWire)?;
        let mut input = Reader {
            remaining: bytes,
            registry,
        };
        let tag = input.take(WIRE_TAG.len())?;
        let has_locomotive_only = if tag == WIRE_TAG {
            false
        } else if tag == LOCOMOTIVE_WIRE_TAG {
            true
        } else {
            return Err(EntityError::InvalidWire);
        };
        let count = input.count(37)?;
        let mut cars = Vec::new();
        let mut locations = Vec::new();
        let mut external = Vec::new();
        for _ in 0..count {
            let key = input.key()?;
            cars.push(Car {
                key,
                tare: Kg::new(input.u64()?),
                load: Kg::new(input.u64()?),
                length: Mm::new(input.u64()?),
            });
            let location = match input.take(1)?[0] {
                0 => CarLocation::Train(input.key()?),
                1 => {
                    let custodian = RailroadId::from_bytes(input.take(4)?)
                        .map_err(|_| EntityError::InvalidWire)?;
                    external.push((key, custodian));
                    CarLocation::External(custodian)
                }
                _ => return Err(EntityError::InvalidWire),
            };
            locations.push((key, location));
        }
        let count = input.count(if has_locomotive_only { 17 } else { 16 })?;
        let mut consists = Vec::new();
        let mut locomotive_only = Vec::new();
        for _ in 0..count {
            let train = input.key()?;
            let light = if has_locomotive_only {
                match input.take(1)?[0] {
                    0 => false,
                    1 => true,
                    _ => return Err(EntityError::InvalidWire),
                }
            } else {
                false
            };
            let count = input.count(8)?;
            let mut cars = Vec::new();
            for _ in 0..count {
                cars.push(input.key()?);
            }
            if light {
                if !cars.is_empty() {
                    return Err(EntityError::LocomotiveOnly(train));
                }
                locomotive_only.push(train);
            } else {
                consists.push(Consist { train, cars });
            }
        }
        if !input.remaining.is_empty() {
            return Err(EntityError::InvalidWire);
        }
        let mut roster = Self::new(cars, consists, external)?;
        for train in locomotive_only {
            roster.assemble_locomotive_only(train)?;
        }
        for (car, location) in locations {
            if roster.location(car) != Some(location) {
                return Err(EntityError::LocationMismatch(car));
            }
        }
        if roster.encode() != bytes {
            return Err(EntityError::InvalidWire);
        }
        Ok(roster)
    }
}

fn require_kind(key: EntityKey, expected: u8) -> Result<(), EntityError> {
    if key.kind().code() != expected {
        return Err(EntityError::WrongKind { key, expected });
    }
    Ok(())
}

fn write_u64(bytes: &mut Vec<u8>, value: u64) {
    bytes.extend_from_slice(&value.to_be_bytes());
}

struct Reader<'a> {
    remaining: &'a [u8],
    registry: &'a EntityKindRegistry,
}

impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], EntityError> {
        let (field, rest) = self
            .remaining
            .split_at_checked(len)
            .ok_or(EntityError::InvalidWire)?;
        self.remaining = rest;
        Ok(field)
    }

    fn u64(&mut self) -> Result<u64, EntityError> {
        Ok(u64::from_be_bytes(
            self.take(8)?.try_into().expect("fixed-width field"),
        ))
    }

    fn count(&mut self, minimum_width: usize) -> Result<usize, EntityError> {
        let count = usize::try_from(self.u64()?).map_err(|_| EntityError::InvalidWire)?;
        if count > self.remaining.len() / minimum_width {
            return Err(EntityError::InvalidWire);
        }
        Ok(count)
    }

    fn key(&mut self) -> Result<EntityKey, EntityError> {
        let bytes = self.take(8)?;
        EntityKey::from_bytes(bytes, self.registry).map_err(|_| EntityError::InvalidWire)
    }
}

#[cfg(test)]
mod unloading_tests {
    use super::*;

    fn key(kind: u8, serial: u64) -> EntityKey {
        let registry = EntityKindRegistry::built_in().unwrap();
        EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
    }

    #[test]
    fn unloading_refuses_stale_mass_wrong_custody_and_on_train_work_atomically() {
        let car = Car {
            key: key(3, 1),
            tare: Kg::new(100),
            load: Kg::new(200),
            length: Mm::new(1_000),
        };
        let owner = RailroadId::new_checked(7);
        let mut roster = EntityRoster::new([car], [], [(car.key, owner)]).unwrap();
        let before = roster.encode();
        for (custodian, expected) in [
            (RailroadId::new_checked(8), car.load),
            (owner, Kg::new(199)),
            (owner, Kg::ZERO),
        ] {
            assert!(roster.unload(car.key, custodian, expected).is_err());
            assert_eq!(
                roster.encode(),
                before,
                "a refused transition must preserve all car facts"
            );
        }
        let mut moving = EntityRoster::new(
            [car],
            [Consist {
                train: key(2, 1),
                cars: vec![car.key],
            }],
            [],
        )
        .unwrap();
        let moving_before = moving.encode();
        assert!(moving.unload(car.key, owner, car.load).is_err());
        assert_eq!(moving.encode(), moving_before);
        roster.unload(car.key, owner, car.load).unwrap();
        assert_eq!(
            roster.car(car.key),
            Some(&Car {
                load: Kg::ZERO,
                ..car
            })
        );
        assert_eq!(roster.location(car.key), Some(CarLocation::External(owner)));
        let unloaded = roster.encode();
        assert!(roster.unload(car.key, owner, car.load).is_err());
        assert_eq!(
            roster.encode(),
            unloaded,
            "a duplicate finish cannot remove payload twice"
        );
        eprintln!(
            "checked immutable identity/tare/length/custody, exact payload removal and atomic refusal of stale/duplicate/on-train work"
        );
    }
}
