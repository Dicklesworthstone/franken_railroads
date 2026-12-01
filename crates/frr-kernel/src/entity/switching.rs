//! Ordered setouts and pickups on a live freight consist.

use super::{CarLocation, EntityError, EntityRoster, Totals};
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
        let offset = match work.after {
            None => 0,
            Some(key) => train.consist.cars.iter().position(|&car| car == key)
                .ok_or(EntityError::CutMismatch(work.train))? + 1,
        };
        let end = offset.checked_add(work.set_out.len()).ok_or(EntityError::Overflow)?;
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
            totals = totals.combine(Totals { mass: car.gross_mass()?, length: car.length })?;
        }

        let train = self.trains.get_mut(&work.train).expect("preflighted train");
        train.consist.cars.splice(offset..end, work.pick_up.iter().copied());
        train.totals = totals;
        if train.consist.cars.is_empty() {
            self.trains.remove(&work.train);
        }
        for &key in &work.set_out {
            self.locations.insert(key, CarLocation::External(work.custodian));
        }
        for &key in &work.pick_up {
            self.locations.insert(key, CarLocation::Train(work.train));
        }
        Ok(())
    }
}
