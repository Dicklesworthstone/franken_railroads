//! Authored, single-pool supply available at the planning cut.
use super::commercial::Message;
use frr_core::{
    key::{EntityKey, EntityKindRegistry, RailroadId, ShipperSiteId, YardId},
    money::Currency,
    time::Tick,
};
use frr_plan_solve::empty::{
    EmptyDistributionPolicy, EmptyInput, EmptyMove, EmptyYard, orders::SiteYard,
    roster::InitialEmptyCar,
};
use serde::Deserialize;
use std::{collections::BTreeMap, num::NonZeroU64};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Scenario {
    pub carrier: RailroadId,
    #[serde(flatten)]
    pub pool: Pool,
    pub messages: Vec<Message>,
}

/// Same homogeneous stock, grid and yard bindings for planning and execution.
#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Pool {
    pub planning_at_ms: Tick,
    pub pool_id: u64,
    pub car_type: u32,
    pub horizon_buckets: u32,
    pub bucket_ms: NonZeroU64,
    yards: Vec<Yard>,
    cars: Vec<Car>,
    sites: Vec<Site>,
    moves: Vec<Move>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Yard {
    id: u32,
    storage_capacity_cars: u32,
    holding_cents_per_car_bucket: u32,
}
#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Car {
    car: u64,
    yard: u32,
}
#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Site {
    site: u64,
    yard: u32,
}
#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Move {
    id: u64,
    from: u32,
    to: u32,
    depart_bucket: u32,
    arrive_bucket: u32,
    capacity_cars: u32,
    move_cents_per_car: u64,
}

impl Pool {
    pub fn policy(&self) -> EmptyDistributionPolicy {
        EmptyDistributionPolicy {
            horizon_buckets: self.horizon_buckets,
            bucket_ms: Some(self.bucket_ms),
        }
    }

    pub fn supply(&self) -> Result<(EmptyInput, Vec<InitialEmptyCar>, Vec<SiteYard>), String> {
        let mut yards = BTreeMap::new();
        for y in &self.yards {
            let id = YardId::new(y.id);
            if yards
                .insert(
                    id,
                    EmptyYard {
                        yard: id,
                        initial_cars: 0,
                        storage_capacity: y.storage_capacity_cars,
                        holding_cost: y.holding_cents_per_car_bucket,
                    },
                )
                .is_some()
            {
                return Err(format!("duplicate yard {}", y.id));
            }
        }
        let kind = EntityKindRegistry::built_in()
            .and_then(|r| r.kind(3))
            .map_err(|e| e.to_string())?;
        let mut cars = BTreeMap::new();
        for c in &self.cars {
            let car = EntityKey::new_checked(kind, c.car).map_err(|e| e.to_string())?;
            let yard = YardId::new(c.yard);
            if cars.insert(car, InitialEmptyCar { car, yard }).is_some() {
                return Err(format!("duplicate car {}", c.car));
            }
            let row = yards
                .get_mut(&yard)
                .ok_or_else(|| format!("car {} starts at unknown yard {}", c.car, c.yard))?;
            row.initial_cars = row
                .initial_cars
                .checked_add(1)
                .ok_or("initial car count overflow")?;
        }
        let sites = self
            .sites
            .iter()
            .map(|s| {
                let yard = YardId::new(s.yard);
                if !yards.contains_key(&yard) {
                    return Err(format!("site {} names unknown yard {}", s.site, s.yard));
                }
                Ok(SiteYard {
                    site: ShipperSiteId::new_checked(s.site),
                    yard,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let moves = self
            .moves
            .iter()
            .map(|m| EmptyMove {
                id: m.id,
                from: YardId::new(m.from),
                to: YardId::new(m.to),
                depart: m.depart_bucket,
                arrive: m.arrive_bucket,
                capacity: m.capacity_cars,
                cost: m.move_cents_per_car,
            })
            .collect();
        Ok((
            EmptyInput {
                pool: self.pool_id,
                currency: Currency::Usd,
                yards: yards.into_values().collect(),
                moves,
                orders: Vec::new(),
            },
            cars.into_values().collect(),
            sites,
        ))
    }
}
