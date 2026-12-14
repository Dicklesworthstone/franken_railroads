//! Turn released pool cars into real predeparture work. Only the physical
//! replay can establish pickup and carriage on the booked train.

use super::{
    CheckedTrip, DatedGraph, Direction, EntityKey, Job, JobTrain, NamedTerminal, Prepared,
    Scenario, Terminal, Tick,
};
use frr_kernel::movement::CarArrival;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn check_disjoint(rows: &Value, pool: &BTreeSet<u64>, context: &str) -> Result<(), String> {
    for row in rows.as_array().ok_or("expected physical car list")? {
        let id = row.as_u64().ok_or("expected physical car identity")?;
        if pool.contains(&id) {
            return Err(format!("pool car {id} already assigned to {context}"));
        }
    }
    Ok(())
}

impl Scenario {
    /// Compile the post-loading departure inputs before the force model and
    /// roster are built. A supplied but unreleased car stays empty and external;
    /// a released car without a checked booking stays loaded and external.
    pub(in crate::run_freight) fn load_from_pool(
        &mut self,
        pool: &BTreeSet<u64>,
        released: &BTreeMap<u64, Tick>,
        booked: &BTreeSet<u64>,
        train: &str,
        handling_ms: u64,
    ) -> Result<(), String> {
        let (direction, terminal) = match train {
            "east" => (Direction::East, NamedTerminal::Interchange),
            "west" => (Direction::West, NamedTerminal::Yard),
            _ => return Err("pool pickup train must be east or west".into()),
        };
        if handling_ms == 0 {
            return Err("pool terminal handling_ms must be positive".into());
        }
        let yard = self
            .yards
            .iter()
            .find(|y| y.terminal == Terminal::Named(terminal))
            .ok_or("pool pickup train has no mapped arrival yard")?
            .yard;
        let ready = self.freight[train]["ready_ms"]
            .as_i64()
            .ok_or("pool pickup train has no ready_ms")?;
        let mut pickups = BTreeMap::<Tick, Vec<u64>>::new();
        for &car in released.keys() {
            if !pool.contains(&car) {
                return Err(format!("released car {car} is outside the empty pool"));
            }
        }
        for &car in booked {
            let at = *released
                .get(&car)
                .ok_or_else(|| format!("booked pool car {car} has no loaded release"))?;
            if at.get() >= ready {
                return Err(format!(
                    "pool car {car} must be released before {train} is ready"
                ));
            }
            pickups.entry(at).or_default().push(car);
        }

        // Reserve the entire pool, including empty stock the optimizer left
        // behind. A second use cannot be made valid by changing the allocation.
        for name in ["east", "west"] {
            check_disjoint(&self.freight[name]["cars"], pool, name)?;
        }
        for job in &self.jobs {
            if pool.contains(&job.car) {
                return Err(format!("pool car {} already has a terminal job", job.car));
            }
        }
        for service in &self.onward {
            if let Some(car) = service.cars.iter().copied().find(|car| pool.contains(car)) {
                return Err(format!("pool car {car} already parked on an onward train"));
            }
        }
        if let Some(rows) = self.freight.get("switches") {
            for row in rows.as_array().ok_or("expected physical switch list")? {
                check_disjoint(&row["set_out"], pool, "manual setout")?;
                check_disjoint(&row["pick_up"], pool, "manual pickup")?;
                if let Some(id) = row["after"].as_u64().filter(|id| pool.contains(id)) {
                    return Err(format!("pool car {id} anchors a manual switch"));
                }
                if row["train"].as_str() == Some(train)
                    && row["at_ms"]
                        .as_i64()
                        .is_some_and(|at| pickups.contains_key(&Tick::new(at)))
                {
                    return Err(format!("manual switch conflicts with {train} pool pickup"));
                }
            }
        }
        let mut missing = pool.clone();
        let mut loaded = Vec::new();
        let cars = self.freight["cars"]
            .as_array()
            .ok_or("missing physical freight cars")?;
        for (index, row) in cars.iter().enumerate() {
            let car = row["id"]
                .as_u64()
                .ok_or("missing physical freight car identity")?;
            if !pool.contains(&car) {
                continue;
            }
            if !missing.remove(&car) {
                return Err(format!("pool car {car} duplicated in physical roster"));
            }
            if row["loaded"].as_bool() != Some(false) {
                return Err(format!("pool car {car} must start empty"));
            }
            let owner = &row["external_custodian"];
            if !owner.is_null() && owner.as_u64() != Some(1) {
                return Err(format!("pool car {car} must start in carrier 1 custody"));
            }
            if released.contains_key(&car) {
                loaded.push(index);
            }
        }
        if let Some(car) = missing.first() {
            return Err(format!("pool car {car} missing from physical roster"));
        }

        // Only mutate after all conflicts have been checked. The kernel accepts
        // one cut per train and tick. BTreeMap iteration gives each cut stable
        // ascending car order, regardless of the input roster's ordering.
        for index in loaded {
            self.freight["cars"][index]["loaded"] = Value::Bool(true);
        }
        if !pickups.is_empty() {
            let switches = self
                .freight
                .as_object_mut()
                .expect("validated freight object")
                .entry("switches")
                .or_insert_with(|| json!([]))
                .as_array_mut()
                .expect("validated switch list");
            for (at, cars) in pickups {
                switches.push(
                    json!({"train":train,"at_ms":at,"after":null,"set_out":[],"pick_up":cars}),
                );
                self.jobs.extend(cars.into_iter().map(|car| Job {
                    car,
                    train: JobTrain::Incoming(direction),
                    yard,
                    duration_ms: handling_ms,
                }));
            }
        }
        Ok(())
    }
}

impl Prepared {
    /// Private scenario admission only. Never publish a later departure from
    /// this complete replay as evidence in an earlier observation prefix.
    pub(in crate::run_freight) fn check_loaded_departure(
        &self,
        car: EntityKey,
        released: Tick,
        trip: &CheckedTrip,
        dated: &DatedGraph,
    ) -> Result<Option<CarArrival>, String> {
        let leg = trip.trip.legs.first().ok_or("pool car has no booked leg")?;
        let movement = trip
            .witnesses
            .first()
            .and_then(|w| dated.movements.get(w.movement))
            .ok_or("pool car has no dated first movement")?;
        if trip.trip.car != car
            || trip.trip.revision != 0
            || leg.run != movement.board.run()
            || leg.board_at_stop != movement.board.stop()
            || leg.block != movement.block
            || leg.yard != movement.from
            || released > leg.cutoff
        {
            return Err(format!(
                "pool car {} differs from original booking",
                car.serial()
            ));
        }
        let train = self
            .bindings
            .get(&(leg.run, leg.board_at_stop, movement.set_out.stop()))
            .ok_or("pool car's first leg has no physical train binding")?
            .train;
        let origin = self
            .yards
            .iter()
            .find(|y| y.yard == movement.from)
            .ok_or("pool car has no physical origin yard")?
            .anchor;
        let carrier = self
            .full
            .operating_plan()
            .and_then(|p| p.assignments.iter().find(|a| a.train == train))
            .and_then(|a| a.commercial_carrier);
        if carrier != Some(movement.carrier) {
            return Err("pool car's first physical carrier differs from booked carrier".into());
        }
        if self
            .full
            .roster()
            .car(car)
            .is_none_or(|c| c.load.get() == 0)
        {
            return Err(format!("pool car {} has no physical payload", car.serial()));
        }
        if !self.full.committed_switches().any(|s| {
            s.work.train == train
                && s.committed_by.t == released
                && s.at == origin
                && s.work.pick_up.contains(&car)
        }) {
            return Err(format!(
                "pool car {} has no committed pickup at release",
                car.serial()
            ));
        }
        let earliest = movement.board.departure().max(trip.trip.built_at);
        let departure = self
            .full
            .departures()
            .find(|d| {
                d.train == train
                    && d.car == car
                    && d.at == origin
                    && d.committed_by.t > released
                    && d.committed_by.t >= earliest
            })
            .ok_or_else(|| {
                format!(
                    "pool car {} has no matching physical departure",
                    car.serial()
                )
            })?;
        if trip.trip.legs.len() != 1 {
            // The transfer replay checks the next yard and subsequent legs.
            return Ok(None);
        }
        let terminal = self
            .yards
            .iter()
            .find(|y| y.yard == movement.to)
            .ok_or("direct pool service has no mapped destination yard")?
            .anchor;
        let arrival = self
            .full
            .arrivals()
            .find(|a| {
                a.train == train
                    && a.car == car
                    && a.at == terminal
                    && a.committed_by > departure.committed_by
            })
            .ok_or_else(|| {
                format!(
                    "pool car {} has no arrival at the booked destination",
                    car.serial()
                )
            })?;
        Ok(Some(arrival))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run_freight::{input, physical::key};
    use frr_core::Digest;
    use frr_kernel::entity::CarLocation;

    #[test]
    fn unbooked_pool_loads_remain_external_without_pickup_departure_or_terminal_work() {
        for capacity in [0, 1] {
            let mut value: Value = serde_json::from_str(include_str!(
                "../../../../fixtures/shortline/mill-supply-journey.json"
            ))
            .unwrap();
            value["capacities"][0]["cars"] = json!(capacity);
            let bytes = serde_json::to_vec(&value).unwrap();
            let scenario = input::Scenario::parse(&bytes).unwrap();
            let (_, dated) = scenario.timetable.expand().unwrap();
            let physical = scenario.physical.as_ref().unwrap();
            let period_ends = scenario
                .commercial
                .as_ref()
                .map(|program| program.fuel_period_ends())
                .unwrap_or_default();
            let prepared = physical
                .prepare(
                    scenario.timetable.epoch(),
                    &dated,
                    Digest::hash(&bytes),
                    &period_ends,
                )
                .unwrap();
            for id in [1, 2] {
                let car = key(3, id).unwrap();
                let expected_pickup = capacity == 1 && id == 1;
                assert_eq!(
                    prepared.full.roster().car(car).unwrap().load.get(),
                    90_000,
                    "released car {id} remains loaded even when it cannot be booked"
                );
                assert_eq!(
                    prepared
                        .full
                        .committed_switches()
                        .any(|s| s.work.pick_up.contains(&car)),
                    expected_pickup,
                    "only checked bookings may generate a committed pickup"
                );
                assert_eq!(
                    prepared.full.departures().any(|d| d.car == car),
                    expected_pickup,
                    "denied car {id} cannot silently ride the local"
                );
                assert_eq!(
                    prepared.full.arrivals().any(|a| a.car == car),
                    expected_pickup,
                    "an unbooked load has no physical arrival"
                );
                assert_eq!(
                    prepared.jobs.iter().any(|job| job.car == car),
                    expected_pickup,
                    "terminal handling belongs only to physically carried cars"
                );
                if expected_pickup {
                    assert_eq!(
                        prepared.full.roster().location(car),
                        Some(CarLocation::Train(key(2, 1).unwrap()))
                    );
                } else {
                    assert!(
                        matches!(prepared.full.roster().location(car),
                            Some(CarLocation::External(owner)) if owner.get() == 1),
                        "unbooked car {id} must remain in external origin custody"
                    );
                }
            }
        }
    }
}
