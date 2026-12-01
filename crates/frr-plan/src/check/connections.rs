//! Dated pickup and connection checks (§16.6, §17.5).

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    key::{BlockId, EntityKey, EventKey},
    quantity::DurationMs,
    service::{ServiceRun, WeekTime},
    time::{
        CalendarArithmetic, CalendarFault, CivilDate, LocalDateTime, LocalResolution,
        LocalTime, LocalTimeEvidence, OperatingCalendar, PinnedZoneRules, ScenarioEpoch, Tick,
    },
};

const DAY_MS: u32 = 86_400_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmbiguityRule { EarlierInstant, LaterInstant, Refuse }

/// Scheduling fields of one stop in the weekly template. The first stop's
/// departure weekday is the template origin; dated runs may operate on other days.
#[derive(Debug, Clone)]
pub struct PickupStop {
    pub departure: WeekTime,
    pub pickups: Vec<BlockId>,
    pub cutoffs: Vec<(BlockId, WeekTime)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpansionFault {
    EpochCalendarMismatch,
    Calendar(CalendarFault),
    TimeOverflow,
    MissingStop,
    TooManyStops,
    DuplicatePickup { stop: u16, block: BlockId },
    MissingCutoff { stop: u16, block: BlockId },
    DuplicateCutoff { stop: u16, block: BlockId },
    UnexpectedCutoff { stop: u16, block: BlockId },
    AfterDeparture { stop: u16, block: BlockId },
    ServiceDayMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatedStop {
    run: ServiceRun,
    stop: u16,
    departure: Tick,
    cutoffs: BTreeMap<BlockId, Tick>,
}
impl DatedStop {
    pub fn run(&self) -> ServiceRun { self.run }
    pub fn stop(&self) -> u16 { self.stop }
    pub fn departure(&self) -> Tick { self.departure }
    pub fn cutoff(&self, block: BlockId) -> Option<Tick> { self.cutoffs.get(&block).copied() }
}

/// Resolve all stops for an already selected dated run. A decrease in successive
/// departure WeekTimes crosses a Monday boundary. Each pickup uses the same
/// template week as its departure; an invalid late cutoff never becomes a
/// silently accepted cutoff one week earlier.
pub fn expand_pickups(
    run: ServiceRun,
    stops: &[PickupStop],
    service_date_origin: CivilDate,
    epoch: ScenarioEpoch,
    rules: &PinnedZoneRules,
    calendar: &OperatingCalendar,
    ambiguity: AmbiguityRule,
) -> Result<Vec<DatedStop>, ExpansionFault> {
    if epoch.calendar_rules() != calendar.digest() {
        return Err(ExpansionFault::EpochCalendarMismatch);
    }
    let first = stops.first().ok_or(ExpansionFault::MissingStop)?.departure;
    let service_date = service_date_origin.checked_add_days(i64::from(run.date.get()))
        .map_err(|_| ExpansionFault::TimeOverflow)?;
    let after_midnight = i64::from(first.get() % DAY_MS) < calendar.local_day_boundary().millis_since_midnight();
    let mut week_start = service_date.checked_add_days(i64::from(after_midnight) - i64::from(first.get() / DAY_MS))
        .map_err(|_| ExpansionFault::TimeOverflow)?;
    let evidence = match ambiguity {
        AmbiguityRule::EarlierInstant => LocalTimeEvidence::Occurrence(LocalResolution::EarlierOccurrence),
        AmbiguityRule::LaterInstant => LocalTimeEvidence::Occurrence(LocalResolution::LaterOccurrence),
        AmbiguityRule::Refuse => LocalTimeEvidence::None,
    };
    let resolve = |week: CivilDate, label: WeekTime| {
        let ms = label.get() % DAY_MS;
        let time = LocalTime::new((ms / 3_600_000) as u8, (ms / 60_000 % 60) as u8,
            (ms / 1000 % 60) as u8, (ms % 1000) as u16).map_err(|_| ExpansionFault::TimeOverflow)?;
        let date = week.checked_add_days(i64::from(label.get() / DAY_MS)).map_err(|_| ExpansionFault::TimeOverflow)?;
        let instant = rules.resolve_local(LocalDateTime::new(date, time), calendar, evidence).map_err(ExpansionFault::Calendar)?;
        epoch.tick_at(instant).map_err(|_| ExpansionFault::TimeOverflow)
    };
    let mut dated = Vec::with_capacity(stops.len());
    let mut previous = first;
    for (index, pattern) in stops.iter().enumerate() {
        let stop = u16::try_from(index).map_err(|_| ExpansionFault::TooManyStops)?;
        if pattern.departure < previous {
            week_start = week_start.checked_add_days(7).map_err(|_| ExpansionFault::TimeOverflow)?;
        }
        previous = pattern.departure;
        let departure = resolve(week_start, pattern.departure)?;
        if index == 0 {
            let instant = epoch.at(departure).map_err(|_| ExpansionFault::TimeOverflow)?;
            if rules.operating_day(instant, calendar).map_err(ExpansionFault::Calendar)? != service_date {
                return Err(ExpansionFault::ServiceDayMismatch);
            }
        }
        let mut expected = BTreeSet::new();
        for &block in &pattern.pickups {
            if !expected.insert(block) { return Err(ExpansionFault::DuplicatePickup { stop, block }); }
        }
        let mut cutoffs = BTreeMap::new();
        for &(block, label) in &pattern.cutoffs {
            if !expected.contains(&block) { return Err(ExpansionFault::UnexpectedCutoff { stop, block }); }
            let cutoff = resolve(week_start, label)?;
            if cutoff > departure { return Err(ExpansionFault::AfterDeparture { stop, block }); }
            if cutoffs.insert(block, cutoff).is_some() { return Err(ExpansionFault::DuplicateCutoff { stop, block }); }
        }
        if let Some(&block) = expected.iter().find(|block| !cutoffs.contains_key(*block)) {
            return Err(ExpansionFault::MissingCutoff { stop, block });
        }
        dated.push(DatedStop { run, stop, departure, cutoffs });
    }
    Ok(dated)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Boarding {
    pub run: ServiceRun,
    pub stop: u16,
    pub block: BlockId,
}

#[derive(Debug, Clone, Copy)]
pub enum CarReadiness {
    ReadyAt(Tick),
    Transfer { arrival: Tick, standard: DurationMs },
}

/// Evidence supplied by the caller's committed readiness and closure records.
#[derive(Debug, Clone, Copy)]
pub struct SameTickOrder {
    pub car: EntityKey,
    pub boarding: Boarding,
    pub ready_event: EventKey,
    pub close_event: EventKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionFault {
    WrongOccurrence,
    BlockNotPickedUp,
    SubstitutedCutoff { expected: Tick },
    TimeOverflow,
    Missed { ready: Tick, cutoff: Tick },
    UnprovenOrder,
}

/// Check one proposed boarding against the dated producer, including any
/// later handoff or readiness constraint. At equality both events must be for
/// this boarding and car, at the cutoff tick and strictly ordered.
pub fn check_connection(
    stop: &DatedStop, boarding: Boarding, car: EntityKey, booked_cutoff: Tick,
    readiness: CarReadiness, additional_ready: Option<Tick>, order: Option<SameTickOrder>,
) -> Result<Tick, ConnectionFault> {
    if boarding.run != stop.run || boarding.stop != stop.stop { return Err(ConnectionFault::WrongOccurrence); }
    let cutoff = stop.cutoff(boarding.block).ok_or(ConnectionFault::BlockNotPickedUp)?;
    if booked_cutoff != cutoff { return Err(ConnectionFault::SubstitutedCutoff { expected: cutoff }); }
    let mut ready = match readiness {
        CarReadiness::ReadyAt(at) => at,
        CarReadiness::Transfer { arrival, standard } => arrival.checked_add(standard).map_err(|_| ConnectionFault::TimeOverflow)?,
    };
    if let Some(later) = additional_ready { ready = ready.max(later); }
    if ready > cutoff { return Err(ConnectionFault::Missed { ready, cutoff }); }
    if ready == cutoff && !order.is_some_and(|w| w.car == car && w.boarding == boarding
        && w.ready_event.t == cutoff && w.close_event.t == cutoff && w.ready_event < w.close_event) {
        return Err(ConnectionFault::UnprovenOrder);
    }
    Ok(ready)
}
