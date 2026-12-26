//! Expand weekly freight services for an elapsed-time planning window.

use super::{
    AmbiguityRule, DAY_MS, DatedStop, ExpansionFault, PickupStop, expand_pickups, service_weeks,
};
use crate::schema::PlanVersionRef;
use frr_core::{
    Digest,
    service::{ServiceDate, ServiceDays, ServiceRun, ServiceSymbol},
    time::{CivilDate, OperatingCalendar, PinnedZoneRules, ScenarioEpoch, TickInterval},
};
use std::collections::BTreeMap;

pub use crate::schema::Contingency;
use crate::schema::{StopWork, TrainService};

/// Scheduling fields of one service section. Day bits select operating dates
/// (Monday = bit zero), even when the first departure follows civil midnight.
#[derive(Debug, Clone)]
pub struct WeeklyService {
    pub symbol: ServiceSymbol,
    pub section: u8,
    pub days: ServiceDays,
    pub stops: Vec<PickupStop>,
    pub local_time_rule: AmbiguityRule,
    /// Scheduled services use None. A conditional service must supply the
    /// release and any fallback for every occurrence returned to the caller.
    pub contingencies: Option<BTreeMap<ServiceDate, Contingency>>,
}

impl WeeklyService {
    /// Carry the authored pickup work and cutoffs through the existing
    /// calendar expansion. Each supplied section retains its own contingencies.
    pub fn from_schema(
        service: &TrainService,
        section: u8,
        local_time_rule: AmbiguityRule,
        contingencies: Option<BTreeMap<ServiceDate, Contingency>>,
    ) -> Result<Self, ExpansionFault> {
        let days =
            ServiceDays::new(service.days).map_err(|_| ExpansionFault::InvalidServiceDays)?;
        let stops = service
            .stops
            .iter()
            .map(|stop| PickupStop {
                departure: stop.depart,
                pickups: stop
                    .work
                    .iter()
                    .filter_map(|w| match *w {
                        StopWork::PickUp(block) => Some(block),
                        _ => None,
                    })
                    .collect(),
                cutoffs: stop.boarding_cutoffs.clone(),
            })
            .collect();
        Ok(Self {
            symbol: service.symbol,
            section,
            days,
            stops,
            local_time_rule,
            contingencies,
        })
    }
}

/// An announced exception to the base weekday roster for one physical train.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarChange {
    Annul,
    Extra,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DatedChange {
    pub run: ServiceRun,
    pub change: CalendarChange,
}

pub struct RunCalendar<'a> {
    pub service_date_origin: CivilDate,
    pub epoch: ScenarioEpoch,
    pub rules: &'a PinnedZoneRules,
    pub calendar: &'a OperatingCalendar,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOccurrence {
    pub run: ServiceRun,
    pub issued_by: PlanVersionRef,
    pub calendar: Digest,
    pub local_time_rule: AmbiguityRule,
    pub stops: Vec<DatedStop>,
    pub contingent: Option<Contingency>,
}

impl From<&RunOccurrence> for crate::schema::RunOccurrence {
    fn from(dated: &RunOccurrence) -> Self {
        Self {
            run: dated.run,
            calendar: dated.calendar,
            local_time_rule: dated.local_time_rule,
            boarding_cutoffs: dated
                .stops
                .iter()
                .flat_map(|stop| {
                    stop.cutoffs()
                        .map(move |(block, time)| (stop.stop(), block, time))
                })
                .collect(),
            contingent: dated.contingent,
        }
    }
}

/// Return complete occurrences whose interval from the earliest cutoff or
/// departure through the final departure intersects the half-open horizon.
/// A run already in transit at the start, or accepting cars before the end,
/// retains its original service date and every dated stop. Results are sorted
/// by first departure, then stable run identity, independent of input order.
pub fn expand_runs(
    services: &[WeeklyService],
    plan: PlanVersionRef,
    horizon: TickInterval,
    pin: &RunCalendar<'_>,
) -> Result<Vec<RunOccurrence>, ExpansionFault> {
    expand_changed_runs(services, &[], plan, horizon, pin)
}

/// Expand the effective published timetable, including dated extras and
/// annulments. Extras use their own operating date and the same stop pattern,
/// cutoff evidence and contingency requirements as ordinary occurrences.
pub fn expand_changed_runs(
    services: &[WeeklyService],
    changes: &[DatedChange],
    plan: PlanVersionRef,
    horizon: TickInterval,
    pin: &RunCalendar<'_>,
) -> Result<Vec<RunOccurrence>, ExpansionFault> {
    let origin = pin.service_date_origin.days_since_unix_epoch();
    let mut by_service = vec![BTreeMap::new(); services.len()];
    for change in changes {
        let run = change.run;
        let date = i128::from(origin) + i128::from(run.date.get());
        let mut matching = services
            .iter()
            .enumerate()
            .filter(|(_, s)| s.symbol == run.service && s.section == run.section);
        let (index, service) = matching
            .next()
            .ok_or(ExpansionFault::UnknownChangedRun(run))?;
        if run.plan != plan.plan || run.version != plan.version {
            return Err(ExpansionFault::UnknownChangedRun(run));
        }
        if matching.next().is_some() {
            return Err(ExpansionFault::DuplicateRun(run));
        }
        if by_service[index].insert(date, change.change).is_some() {
            return Err(ExpansionFault::DuplicateChange(run));
        }
        if regularly_scheduled(service, date) == (change.change == CalendarChange::Extra) {
            return Err(ExpansionFault::UnchangedServiceDay(run));
        }
    }
    horizon
        .validate()
        .map_err(|_| ExpansionFault::InvalidHorizon)?;
    let calendar = pin.calendar.digest();
    if pin.epoch.calendar_rules() != calendar {
        return Err(ExpansionFault::EpochCalendarMismatch);
    }
    let zone = pin
        .rules
        .rules_for(pin.calendar)
        .map_err(ExpansionFault::Calendar)?;
    if horizon.is_empty() {
        return Ok(Vec::new());
    }
    let from = pin
        .epoch
        .at(horizon.start)
        .map_err(|_| ExpansionFault::TimeOverflow)?;
    let last_tick = frr_core::time::Tick::new(horizon.end.get() - 1);
    let through = pin
        .epoch
        .at(last_tick)
        .map_err(|_| ExpansionFault::TimeOverflow)?;
    // Never interpret missing calendar coverage as an empty service day.
    zone.offset_at(from).map_err(ExpansionFault::Calendar)?;
    zone.offset_at(through).map_err(ExpansionFault::Calendar)?;

    let initial = zone
        .offset_at(zone.from())
        .map_err(ExpansionFault::Calendar)?;
    let (min_offset, max_offset) = zone
        .transitions()
        .iter()
        .fold((initial, initial), |(min, max), t| {
            (min.min(t.seconds_east), max.max(t.seconds_east))
        });
    let day = i128::from(DAY_MS);
    let mut occurrences = BTreeMap::new();
    for (service, changes) in services.iter().zip(&by_service) {
        if service.days.get() == 0 && changes.is_empty() {
            continue;
        }
        // Bound prospective dates in civil coordinates before expanding.
        // This also catches multi-week carry-ins and cutoffs preceding the
        // service date. Only the pinned rules perform the actual conversion.
        let mut earliest = i128::MAX;
        let mut latest = i128::MIN;
        for (week, stop) in service_weeks(&service.stops, pin.calendar)? {
            let base = i128::from(week) * day;
            latest = latest.max(base + i128::from(stop.departure.get()));
            let first = stop
                .cutoffs
                .iter()
                .map(|(_, cutoff)| *cutoff)
                .min()
                .unwrap_or(stop.departure)
                .min(stop.departure);
            earliest = earliest.min(base + i128::from(first.get()));
        }
        // d*day + latest - min_offset >= from, and
        // d*day + earliest - max_offset <= through.
        let lower = i128::from(from.get()) + i128::from(min_offset) * 1000 - latest;
        let first_day = -(-lower).div_euclid(day);
        let last_day =
            (i128::from(through.get()) + i128::from(max_offset) * 1000 - earliest).div_euclid(day);
        if last_day < first_day {
            continue;
        }
        let regular = (service.days.get() != 0)
            .then_some(first_day..=last_day)
            .into_iter()
            .flatten()
            .filter(|&d| regularly_scheduled(service, d) && !changes.contains_key(&d));
        let extras = changes
            .range(first_day..=last_day)
            .filter_map(|(&date, &change)| (change == CalendarChange::Extra).then_some(date));
        for date in regular.chain(extras) {
            let offset = i32::try_from(date - i128::from(origin))
                .map_err(|_| ExpansionFault::TimeOverflow)?;
            let run = ServiceRun {
                plan: plan.plan,
                version: plan.version,
                service: service.symbol,
                date: ServiceDate::new(offset),
                section: service.section,
            };
            let stops = expand_pickups(
                run,
                &service.stops,
                pin.service_date_origin,
                pin.epoch,
                pin.rules,
                pin.calendar,
                service.local_time_rule,
            )?;
            let starts = stops
                .iter()
                .flat_map(|s| std::iter::once(s.departure).chain(s.cutoffs.values().copied()))
                .min()
                .expect("validated nonempty timetable");
            if starts >= horizon.end
                || stops
                    .last()
                    .expect("validated nonempty timetable")
                    .departure
                    < horizon.start
            {
                continue;
            }
            let contingent = service
                .contingencies
                .as_ref()
                .map(|by_day| {
                    by_day
                        .get(&run.date)
                        .copied()
                        .ok_or(ExpansionFault::MissingContingency(run))
                })
                .transpose()?;
            let occurrence = RunOccurrence {
                run,
                issued_by: plan,
                calendar,
                local_time_rule: service.local_time_rule,
                stops,
                contingent,
            };
            if occurrences.insert(run, occurrence).is_some() {
                return Err(ExpansionFault::DuplicateRun(run));
            }
        }
    }
    let mut result: Vec<_> = occurrences.into_values().collect();
    result.sort_unstable_by_key(|o| (o.stops[0].departure(), o.run));
    Ok(result)
}

fn regularly_scheduled(service: &WeeklyService, civil_day: i128) -> bool {
    // Unix day zero was Thursday. Bit zero denotes Monday.
    let weekday = (civil_day + 3).rem_euclid(7) as u32;
    service.days.get() & (1 << weekday) != 0
}
