//! Ordered setouts and pickups on a live freight consist.

use super::{CarLocation, EntityError, EntityRoster, Totals, TrainKind};
use frr_core::{
    key::{EntityKey, RailroadId},
    quantity::{Kg, Mm},
};
use std::collections::BTreeSet;

/// Work performed under a single external custodian. Car lists run from the
/// front of the train towards the rear. A cut is identified by the actual cars,
/// so stale work cannot set out a different cut of the same size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchWork {
    pub train: EntityKey,
    /// First car of the cut follows this car. None means the head of the consist.
    pub after: Option<EntityKey>,
    pub set_out: Vec<EntityKey>,
    pub pick_up: Vec<EntityKey>,
    pub custodian: RailroadId,
}

impl EntityRoster {
    /// Replace an ordered cut in one operation. Either list may be empty, so a
    /// stop may perform a pickup, a setout, or both. The train identity survives
    /// even a complete exchange, and retires when its last car is set out.
    /// Track access, reservations, and movement authority are checked by the
    /// caller before committing the physical change.
    pub fn switch(&mut self, work: &SwitchWork) -> Result<(), EntityError> {
        if work.set_out.is_empty() && work.pick_up.is_empty() {
            return Err(EntityError::EmptySwitchWork);
        }
        let train = self.train(work.train)?;
        match train.kind {
            TrainKind::LocomotiveOnly => return Err(EntityError::LocomotiveOnly(work.train)),
            TrainKind::Forming(expected) if work.custodian != expected => {
                return Err(EntityError::FormationCustodian {
                    train: work.train,
                    expected,
                    actual: work.custodian,
                });
            }
            TrainKind::Freight | TrainKind::Forming(_) => {}
        }
        let offset = match work.after {
            None => 0,
            Some(key) => {
                train
                    .consist
                    .cars
                    .iter()
                    .position(|&car| car == key)
                    .ok_or(EntityError::CutMismatch(work.train))?
                    + 1
            }
        };
        let end = offset
            .checked_add(work.set_out.len())
            .ok_or(EntityError::Overflow)?;
        if train.consist.cars.get(offset..end) != Some(work.set_out.as_slice()) {
            return Err(EntityError::CutMismatch(work.train));
        }

        // Subtract first: replacing a heavy cut on a near-limit train can be
        // representable even when temporarily adding both cuts would overflow.
        let mut totals = train.totals;
        for key in &work.set_out {
            let car = &self.cars[key];
            totals.mass = Kg::new(totals.mass.get() - car.gross_mass()?.get());
            totals.length = Mm::new(totals.length.get() - car.length.get());
        }
        let mut seen = BTreeSet::new();
        for &key in &work.pick_up {
            let car = self.cars.get(&key).ok_or(EntityError::UnknownCar(key))?;
            self.require_external(key, work.custodian)?;
            if !seen.insert(key) {
                return Err(EntityError::DuplicateLocation(key));
            }
            totals = totals.combine(Totals {
                mass: car.gross_mass()?,
                length: car.length,
            })?;
        }

        let train = self.trains.get_mut(&work.train).expect("preflighted train");
        train
            .consist
            .cars
            .splice(offset..end, work.pick_up.iter().copied());
        train.totals = totals;
        train.kind = TrainKind::Freight;
        if train.consist.cars.is_empty() {
            self.trains.remove(&work.train);
        }
        for &key in &work.set_out {
            self.locations
                .insert(key, CarLocation::External(work.custodian));
        }
        for &key in &work.pick_up {
            self.locations.insert(key, CarLocation::Train(work.train));
        }
        Ok(())
    }
}

use super::{Reader, write_u64};
use crate::scheduler::{EventView, Payload, Transaction};
use crate::{KernelFault, Phase};
use frr_core::key::EntityKindRegistry;

/// Top-level Yard event, §15.5. The subtype tag pins the cut encoding so a
/// different yard event cannot be decoded as a switch on resume.
const EVENT_HEADER: &[u8] = b"\x04frr-switch\x01";

impl Payload for SwitchWork {
    fn kind(&self) -> u8 {
        EVENT_HEADER[0]
    }

    fn encode(&self) -> Vec<u8> {
        let mut bytes = EVENT_HEADER.to_vec();
        bytes.extend_from_slice(&self.train.to_bytes());
        bytes.extend_from_slice(&self.custodian.to_bytes());
        match self.after {
            None => bytes.push(0),
            Some(anchor) => {
                bytes.push(1);
                bytes.extend_from_slice(&anchor.to_bytes());
            }
        }
        for cut in [&self.set_out, &self.pick_up] {
            write_u64(&mut bytes, cut.len() as u64);
            for car in cut {
                bytes.extend_from_slice(&car.to_bytes());
            }
        }
        bytes
    }

    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        Self::read_work(bytes).map_err(|_| KernelFault::InvalidSnapshot("invalid switch work"))
    }
}

impl SwitchWork {
    fn read_work(bytes: &[u8]) -> Result<Self, EntityError> {
        let registry = EntityKindRegistry::built_in().map_err(|_| EntityError::InvalidWire)?;
        let mut input = Reader {
            remaining: bytes
                .strip_prefix(EVENT_HEADER)
                .ok_or(EntityError::InvalidWire)?,
            registry,
        };
        let train = input.key()?;
        let custodian =
            RailroadId::from_bytes(input.take(4)?).map_err(|_| EntityError::InvalidWire)?;
        let after = match input.take(1)?[0] {
            0 => None,
            1 => Some(input.key()?),
            _ => return Err(EntityError::InvalidWire),
        };
        let mut read_cut = || {
            (0..input.count(8)?)
                .map(|_| input.key())
                .collect::<Result<Vec<_>, EntityError>>()
        };
        let set_out = read_cut()?;
        let pick_up = read_cut()?;
        if !input.remaining.is_empty() {
            return Err(EntityError::InvalidWire);
        }
        Ok(Self {
            train,
            custodian,
            after,
            set_out,
            pick_up,
        })
    }

    /// Prepare an admitted cut on the roster stored in the named scheduler
    /// record. The caller's invariant validator still runs before publication.
    /// The record may contain the roster for a small scenario or work district.
    pub fn prepare(
        roster_key: EntityKey,
        event: &EventView<'_, Self>,
        txn: &mut Transaction<Self>,
    ) -> Result<(), KernelFault> {
        let work = event.payload();
        let at = event.key();
        if at.phase != Phase::Yard || at.target != work.train {
            return Err(KernelFault::InvalidInput(
                "switch work requires its train in the Yard phase",
            ));
        }
        let encoded = event
            .record(roster_key)
            .ok_or(KernelFault::InvalidInput("missing entity roster"))?;
        let mut roster = EntityRoster::restore(encoded)
            .map_err(|_| KernelFault::InvariantBreach { po: 3, at })?;
        roster.switch(work).map_err(|error| match error {
            EntityError::Overflow => KernelFault::Overflow { at },
            _ => KernelFault::InvalidInput("switch work does not match the committed roster"),
        })?;
        txn.write(roster_key, roster.encode());
        Ok(())
    }
}
