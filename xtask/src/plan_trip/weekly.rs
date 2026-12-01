//! Materialize dated connections from explicit examples or a weekly pattern.

use super::{Calendar, Connection, DAY, Service, Timetable};
use frr_core::{
    key::InterchangeId,
    quantity::DurationMs,
    service::{ServiceDate, ServiceDays, ServiceSymbol},
    time::{Tick, TickInterval},
};
use frr_plan::{
    check::{
        connections::{AmbiguityRule, RunCalendar, WeeklyService, expand_runs},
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
}

pub(crate) struct DatedGraph {
    pub movements: Vec<CarryingLeg>,
    pub source: Vec<usize>,
    pub transfers: Vec<Transfer>,
}

struct ServiceDates {
    example: ServiceDate,
    indices: BTreeMap<ServiceDate, usize>,
}

pub(super) fn graph(
    table: &Timetable,
    calendar: &Calendar,
    plan: PlanVersionRef,
) -> Result<DatedGraph, String> {
    let mut names = BTreeMap::new();
    for (i, service) in table.services.iter().enumerate() {
        if service.name.trim().is_empty() || names.insert(service.name.as_str(), i).is_some() {
            return Err(format!("empty or repeated service name {:?}", service.name));
        }
    }
    let schedule = table
        .weekly
        .as_ref()
        .map(|weekly| {
            if let Some(name) = weekly
                .service_days
                .keys()
                .find(|n| !names.contains_key(n.as_str()))
            {
                return Err(format!(
                    "weekly service_days names unknown service {name:?}"
                ));
            }
            TickInterval::new(Tick::new(weekly.start_ms), Tick::new(weekly.end_ms))
                .map(|horizon| (weekly, horizon))
                .map_err(|_| "weekly horizon end precedes its start".to_owned())
        })
        .transpose()?;
    let mut graph = DatedGraph {
        movements: Vec::new(),
        source: Vec::new(),
        transfers: Vec::new(),
    };
    let mut runs = BTreeSet::new();
    let mut services = Vec::new();
    for (index, row) in table.services.iter().enumerate() {
        let anchor = calendar
            .movement(row, plan)
            .map_err(|e| format!("service {}: {e}", row.name))?;
        let example = anchor.board.run().date;
        let instances = match schedule {
            Some((weekly, horizon)) => {
                let mask = weekly
                    .service_days
                    .get(&row.name)
                    .ok_or_else(|| format!("missing weekly service_days for {:?}", row.name))?;
                let days = ServiceDays::new(*mask)
                    .map_err(|e| format!("invalid service_days for {}: {e}", row.name))?;
                occurrences(row, days, horizon, calendar, &anchor)?
            }
            None => vec![anchor],
        };
        let mut indices = BTreeMap::new();
        for movement in instances {
            let run = movement.board.run();
            if !runs.insert(run) {
                return Err(format!(
                    "duplicate dated service occurrence at {}",
                    row.name
                ));
            }
            indices.insert(run.date, graph.movements.len());
            graph.movements.push(movement);
            graph.source.push(index);
        }
        services.push(ServiceDates { example, indices });
    }
    for connection in &table.connections {
        let resolve = |name: &str| {
            names
                .get(name)
                .copied()
                .ok_or_else(|| format!("unknown service {name:?}"))
        };
        let from = resolve(&connection.inbound)?;
        let to = resolve(&connection.outbound)?;
        if table.services[from].to != table.services[to].from {
            return Err(format!(
                "connection {} to {} crosses yards",
                connection.inbound, connection.outbound
            ));
        }
        let inbound = &services[from];
        let outbound = &services[to];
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

fn occurrences(
    service: &Service,
    days: ServiceDays,
    horizon: TickInterval,
    calendar: &Calendar,
    example: &CarryingLeg,
) -> Result<Vec<CarryingLeg>, String> {
    let template = WeeklyService {
        symbol: ServiceSymbol::new(service.symbol),
        section: service.section,
        days,
        stops: service.pattern().into(),
        local_time_rule: AmbiguityRule::Refuse,
        contingencies: None,
    };
    let pin = RunCalendar {
        service_date_origin: calendar.origin,
        epoch: calendar.epoch,
        rules: &calendar.rules,
        calendar: &calendar.calendar,
    };
    let runs = expand_runs(&[template], example.plan, horizon, &pin)
        .map_err(|e| format!("weekly service {}: {e:?}", service.name))?;
    Ok(runs
        .into_iter()
        .map(|occurrence| {
            let [board, set_out]: [_; 2] = occurrence
                .stops
                .try_into()
                .expect("expanded two-stop pattern");
            CarryingLeg {
                arrival: set_out.departure(),
                board,
                set_out,
                from: example.from,
                to: example.to,
                block: example.block,
                plan: example.plan,
                carrier: example.carrier,
            }
        })
        .collect())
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
