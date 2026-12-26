//! Execute a checked empty-car allocation against observed movement times and
//! finite shipper spots. A plan alone cannot establish a remote car's arrival.

use super::orders::{BoundOrders, OrderAllocation, OrderFault};
use frr_core::{
    key::{EntityKey, ShipperSiteId},
    quantity::DurationMs,
    time::Tick,
};
use frr_plan::schema::{CarOrder, OrderId};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadingSite {
    pub site: ShipperSiteId,
    pub spots: u16,
    pub spot_ms: u64,
    pub load_ms: u64,
}

/// A single dated observation covers the movement's entire named manifest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoveReport {
    pub movement: u64,
    pub departed: Tick,
    pub arrived: Tick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadingJob {
    pub order: CarOrder,
    pub car: EntityKey,
    pub planned: Tick,
    /// The later of planned supply and observed arrival at the serving yard.
    pub available: Tick,
    /// Zero-based within the site, occupied from start through loading.
    pub spot: u16,
    pub start: Tick,
    pub placed: Tick,
    pub ready: Tick,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadingFault {
    Order(OrderFault),
    InvalidSite(ShipperSiteId),
    DuplicateSite(ShipperSiteId),
    MissingSite(ShipperSiteId),
    MissingJourney(EntityKey),
    MissingReport(u64),
    DuplicateReport(u64),
    UnexpectedReport(u64),
    InvalidDuration(u64),
    EarlyDeparture {
        movement: u64,
        planned: Tick,
        departed: Tick,
    },
    MissedConnection {
        car: EntityKey,
        movement: u64,
        arrived: Tick,
        departed: Tick,
    },
    Overflow(EntityKey),
    OutsideWindow {
        order: OrderId,
        car: EntityKey,
        ready: Tick,
        end: Tick,
    },
}

impl std::fmt::Display for LoadingFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "empty-car loading: {self:?}")
    }
}
impl std::error::Error for LoadingFault {}

struct SiteQueue {
    site: LoadingSite,
    // Materialize only spots actually used, oldest idle first.
    releases: BinaryHeap<Reverse<(Tick, u16)>>,
}

impl SiteQueue {
    fn serve(
        &mut self,
        order: CarOrder,
        car: EntityKey,
        planned: Tick,
        available: Tick,
    ) -> Result<LoadingJob, LoadingFault> {
        let (start, spot) = if self.releases.len() < usize::from(self.site.spots) {
            (available, self.releases.len() as u16)
        } else {
            let Reverse((free, spot)) = self.releases.pop().expect("positive site capacity");
            (available.max(free), spot)
        };
        let placed = start
            .checked_add(DurationMs::new(self.site.spot_ms))
            .map_err(|_| LoadingFault::Overflow(car))?;
        let ready = placed
            .checked_add(DurationMs::new(self.site.load_ms))
            .map_err(|_| LoadingFault::Overflow(car))?;
        if !order.window().contains(ready) {
            return Err(LoadingFault::OutsideWindow {
                order: order.id,
                car,
                ready,
                end: order.window().end,
            });
        }
        self.releases.push(Reverse((ready, spot)));
        Ok(LoadingJob {
            order,
            car,
            planned,
            available,
            spot,
            start,
            placed,
            ready,
        })
    }
}

/// Each filled car needs its full observed path. Reports on unused movements
/// or movements used exclusively for storage are outside the loading run.
/// Site queues process cars in (availability, full order ID, car) order. A
/// spot is reusable at 'ready', which must fall inside the original window.
/// Errors return no partial jobs. Unfilled orders occupy no spots.
pub fn execute(
    bound: &BoundOrders,
    allocation: &OrderAllocation,
    sites: &[LoadingSite],
    moves: &[MoveReport],
) -> Result<Vec<LoadingJob>, LoadingFault> {
    let supplies = bound.resolve(allocation).map_err(LoadingFault::Order)?;
    let mut queues = BTreeMap::new();
    for &site in sites {
        if site.spots == 0 || site.spot_ms == 0 || site.load_ms == 0 {
            return Err(LoadingFault::InvalidSite(site.site));
        }
        let queue = SiteQueue {
            site,
            releases: BinaryHeap::new(),
        };
        if queues.insert(site.site, queue).is_some() {
            return Err(LoadingFault::DuplicateSite(site.site));
        }
    }
    let mut reports = BTreeMap::new();
    for report in moves {
        if report.departed >= report.arrived {
            return Err(LoadingFault::InvalidDuration(report.movement));
        }
        if reports.insert(report.movement, (report, false)).is_some() {
            return Err(LoadingFault::DuplicateReport(report.movement));
        }
    }

    let cut = bound.tick_at(0).map_err(LoadingFault::Order)?;
    let journeys = &allocation.named().journeys;
    let mut waiting = Vec::new();
    for supply in supplies {
        for supplied in supply.cars {
            let car = supplied.car;
            let index = journeys
                .binary_search_by_key(&car, |j| j.car)
                .map_err(|_| LoadingFault::MissingJourney(car))?;
            let mut arrived = cut;
            for leg in &journeys[index].legs {
                // A report is shared, but the connection into it must work
                // for every assigned car, including later joins to the train.
                let movement = leg.movement;
                let (report, used) = reports
                    .get_mut(&movement)
                    .ok_or(LoadingFault::MissingReport(movement))?;
                *used = true;
                let planned = bound
                    .tick_at(leg.depart_bucket)
                    .map_err(LoadingFault::Order)?;
                let departed = report.departed;
                if departed < planned {
                    return Err(LoadingFault::EarlyDeparture {
                        movement,
                        planned,
                        departed,
                    });
                }
                if departed < arrived {
                    return Err(LoadingFault::MissedConnection {
                        car,
                        movement,
                        arrived,
                        departed,
                    });
                }
                arrived = report.arrived;
            }
            waiting.push((supplied.at.max(arrived), supply.order, car, supplied.at));
        }
    }
    if let Some((&id, _)) = reports.iter().find(|(_, (_, used))| !used) {
        return Err(LoadingFault::UnexpectedReport(id));
    }
    waiting.sort_unstable_by_key(|(available, order, car, _)| (*available, order.id.0, *car));
    waiting
        .into_iter()
        .map(|(available, order, car, planned)| {
            queues
                .get_mut(&order.site)
                .ok_or(LoadingFault::MissingSite(order.site))?
                .serve(order, car, planned, available)
        })
        .collect()
}
