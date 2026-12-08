//! Materialize dated connections from explicit examples or a weekly pattern.

use super::{Calendar, Connection, DAY, Timetable, train::Train};
use frr_core::{
    key::{InterchangeId, RailroadId},
    quantity::DurationMs,
    service::{ServiceDate, ServiceDays, ServiceRun},
    time::{Tick, TickInterval},
};
use frr_plan::{
    check::{
        connections::{CalendarChange, DatedChange},
        itinerary::{CarryingLeg, Handoff, Transfer},
    },
    schema::PlanVersionRef,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Weekly {
    start_ms: i64,
    end_ms: i64,
    service_days: BTreeMap<String, u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    exceptions: Vec<Exception>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Exception {
    service: String,
    service_day: i32,
    change: Change,
}
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Change {
    Annul,
    Extra,
}

pub(crate) struct RunWindow {
    pub carrier: RailroadId,
    pub origin: u32,
    pub destination: u32,
    pub departure: Tick,
    pub finish: Tick,
}

pub(crate) struct DatedGraph {
    pub windows: BTreeMap<ServiceRun, RunWindow>,
    pub movements: Vec<CarryingLeg>,
    pub labels: Vec<String>,
    pub trains: BTreeMap<ServiceRun, String>,
    pub transfers: Vec<Transfer>,
}

struct ServiceDates {
    from: u32,
    to: u32,
    example: ServiceDate,
    indices: BTreeMap<ServiceDate, usize>,
}

pub(super) fn graph(
    table: &Timetable,
    calendar: &Calendar,
    plan: PlanVersionRef,
) -> Result<DatedGraph, String> {
    let legacy: Vec<_> = table.services.iter().map(Train::from).collect();
    let trains: Vec<_> = legacy.iter().chain(&table.trains).collect();
    let mut names = BTreeSet::new();
    for train in &trains {
        if train.name.trim().is_empty() || !names.insert(train.name.as_str()) {
            return Err(format!("empty or repeated service name {:?}", train.name));
        }
    }
    let schedule = table
        .weekly
        .as_ref()
        .map(|weekly| {
            if let Some(name) = weekly
                .service_days
                .keys()
                .find(|n| !names.contains(n.as_str()))
            {
                return Err(format!(
                    "weekly service_days names unknown service {name:?}"
                ));
            }
            if let Some(change) = weekly
                .exceptions
                .iter()
                .find(|e| !names.contains(e.service.as_str()))
            {
                return Err(format!(
                    "calendar exception names unknown service {:?}",
                    change.service
                ));
            }
            TickInterval::new(Tick::new(weekly.start_ms), Tick::new(weekly.end_ms))
                .map(|horizon| (weekly, horizon))
                .map_err(|_| "weekly horizon end precedes its start".to_owned())
        })
        .transpose()?;
    let mut graph = DatedGraph {
        windows: BTreeMap::new(),
        movements: Vec::new(),
        labels: Vec::new(),
        trains: BTreeMap::new(),
        transfers: Vec::new(),
    };
    let mut services = BTreeMap::new();
    for train in trains {
        let weekly = schedule
            .map(|(weekly, horizon)| {
                let mask = weekly
                    .service_days
                    .get(&train.name)
                    .ok_or_else(|| format!("missing weekly service_days for {:?}", train.name))?;
                let days = ServiceDays::new(*mask)
                    .map_err(|e| format!("invalid service_days for {}: {e}", train.name))?;
                let changes = weekly
                    .exceptions
                    .iter()
                    .filter(|e| e.service == train.name)
                    .map(|e| DatedChange {
                        run: ServiceRun {
                            plan: plan.plan,
                            version: plan.version,
                            service: frr_core::service::ServiceSymbol::new(train.symbol),
                            section: train.section,
                            date: ServiceDate::new(e.service_day),
                        },
                        change: match e.change {
                            Change::Annul => CalendarChange::Annul,
                            Change::Extra => CalendarChange::Extra,
                        },
                    })
                    .collect();
                Ok::<_, String>((days, horizon, changes))
            })
            .transpose()?;
        let (example, instances) = train
            .occurrences(plan, calendar, weekly)
            .map_err(|e| format!("service {}: {e}", train.name))?;
        for stops in &instances {
            let last = stops.len() - 1;
            graph.windows.insert(
                stops[0].run(),
                RunWindow {
                    carrier: RailroadId::new_checked(train.carrier),
                    origin: train.stops[0].yard,
                    destination: train.stops[last].yard,
                    departure: stops[0].departure(),
                    finish: stops[last].departure(),
                },
            );
            if graph
                .trains
                .insert(stops[0].run(), train.name.clone())
                .is_some()
            {
                return Err(format!(
                    "duplicate dated service occurrence at {}",
                    train.name
                ));
            }
        }
        for block in &train.blocks {
            let mut indices = BTreeMap::new();
            for stops in &instances {
                indices.insert(stops[0].run().date, graph.movements.len());
                graph
                    .movements
                    .push(train.carrying_leg(plan, stops, block)?);
                graph.labels.push(block.name.clone());
            }
            let info = ServiceDates {
                example,
                indices,
                from: train.stops[usize::from(block.board_at_stop)].yard,
                to: train.stops[usize::from(block.set_out_at_stop)].yard,
            };
            if block.name.trim().is_empty() || services.insert(block.name.as_str(), info).is_some()
            {
                return Err(format!(
                    "empty or repeated carrying movement name {:?}",
                    block.name
                ));
            }
        }
    }
    for connection in &table.connections {
        let resolve = |name: &str| {
            services
                .get(name)
                .ok_or_else(|| format!("unknown service {name:?}"))
        };
        let inbound = resolve(&connection.inbound)?;
        let outbound = resolve(&connection.outbound)?;
        if inbound.to != outbound.from {
            return Err(format!(
                "connection {} to {} crosses yards",
                connection.inbound, connection.outbound
            ));
        }
        for (&date, &i) in &inbound.indices {
            let days = i64::from(date.get()) - i64::from(inbound.example.get());
            let Some(j) = i32::try_from(i64::from(outbound.example.get()) + days)
                .ok()
                .and_then(|day| outbound.indices.get(&ServiceDate::new(day)))
            else {
                continue;
            };
            let shift_ms = days
                .checked_mul(DAY)
                .ok_or("connection date shift overflows the clock")?;
            graph
                .transfers
                .push(connection.at(i, *j, graph.movements[i].arrival, shift_ms)?);
        }
    }
    Ok(graph)
}

impl Connection {
    fn at(
        &self,
        inbound: usize,
        outbound: usize,
        arrival: Tick,
        date_shift_ms: i64,
    ) -> Result<Transfer, String> {
        let standard = DurationMs::new(self.standard_ms);
        arrival
            .checked_add(standard)
            .map_err(|_| "transfer readiness overflows the clock")?;
        let handoff = self
            .handoff
            .as_ref()
            .map(|h| {
                let eligible = h
                    .eligible_ms
                    .checked_add(date_shift_ms)
                    .ok_or("handoff eligibility overflows the clock")?;
                Ok::<_, &str>(Handoff {
                    interchange: InterchangeId::new_checked(h.interchange),
                    from: frr_core::key::RailroadId::new_checked(h.from_carrier),
                    to: frr_core::key::RailroadId::new_checked(h.to_carrier),
                    eligible_at: Tick::new(eligible),
                })
            })
            .transpose()?;
        Ok(Transfer {
            inbound,
            outbound,
            standard,
            handoff,
        })
    }
}
