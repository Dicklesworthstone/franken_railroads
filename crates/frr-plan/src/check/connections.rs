//! Dated pickup and connection checks (§16.6, §17.5).

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    key::{BlockId, EntityKey, EventKey},
    quantity::DurationMs,
    service::{ServiceRun, WeekTime},
    time::{
        CalendarArithmetic, CalendarFault, CivilDate, LocalDateTime, LocalResolution, LocalTime,
        LocalTimeEvidence, OperatingCalendar, PinnedZoneRules, ScenarioEpoch, Tick,
    },
};

mod schedule;
pub use schedule::{
    CalendarChange, Contingency, DatedChange, RunCalendar, RunOccurrence, WeeklyService,
    expand_changed_runs, expand_runs,
};

const DAY_MS: u32 = 86_400_000;

pub use crate::schema::AmbiguityRule;
use crate::schema::DayIndex;

/// A weekly template uses WeekTime. Already dated service uses Tick for
/// both the departure and its cutoffs, preserving the selected occurrence.
#[derive(Debug, Clone)]
pub struct PickupStop<T = WeekTime> {
    pub departure: T,
    pub pickups: Vec<BlockId>,
    pub cutoffs: Vec<(BlockId, T)>,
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
    DepartureReversed { stop: u16 },
    InvalidHorizon,
    InvalidServiceDays,
    DuplicateRun(ServiceRun),
    MissingContingency(ServiceRun),
    UnknownChangedRun(ServiceRun),
    DuplicateChange(ServiceRun),
    UnchangedServiceDay(ServiceRun),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatedStop {
    run: ServiceRun,
    run_day: DayIndex,
    stop: u16,
    departure: Tick,
    cutoffs: BTreeMap<BlockId, Tick>,
}
impl DatedStop {
    pub fn run(&self) -> ServiceRun {
        self.run
    }
    /// Weekday of the service date, independent of a post-midnight departure.
    pub fn run_day(&self) -> DayIndex {
        self.run_day
    }
    pub fn stop(&self) -> u16 {
        self.stop
    }
    pub fn departure(&self) -> Tick {
        self.departure
    }
    pub fn cutoff(&self, block: BlockId) -> Option<Tick> {
        self.cutoffs.get(&block).copied()
    }

    /// All dated pickup cutoffs in block order, for complete input bindings.
    pub fn cutoffs(&self) -> impl ExactSizeIterator<Item = (BlockId, Tick)> + '_ {
        self.cutoffs.iter().map(|(&block, &tick)| (block, tick))
    }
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
    let weeks = service_weeks(stops, calendar)?;
    let service_date = service_date_origin
        .checked_add_days(i64::from(run.date.get()))
        .map_err(|_| ExpansionFault::TimeOverflow)?;
    let evidence = match ambiguity {
        AmbiguityRule::EarlierInstant => {
            LocalTimeEvidence::Occurrence(LocalResolution::EarlierOccurrence)
        }
        AmbiguityRule::LaterInstant => {
            LocalTimeEvidence::Occurrence(LocalResolution::LaterOccurrence)
        }
        AmbiguityRule::Refuse => LocalTimeEvidence::None,
    };
    let resolve = |week: CivilDate, label: WeekTime| {
        let ms = label.get() % DAY_MS;
        let time = LocalTime::new(
            (ms / 3_600_000) as u8,
            (ms / 60_000 % 60) as u8,
            (ms / 1000 % 60) as u8,
            (ms % 1000) as u16,
        )
        .map_err(|_| ExpansionFault::TimeOverflow)?;
        let date = week
            .checked_add_days(i64::from(label.get() / DAY_MS))
            .map_err(|_| ExpansionFault::TimeOverflow)?;
        let instant = rules
            .resolve_local(LocalDateTime::new(date, time), calendar, evidence)
            .map_err(ExpansionFault::Calendar)?;
        epoch
            .tick_at(instant)
            .map_err(|_| ExpansionFault::TimeOverflow)
    };
    let mut dated = Vec::with_capacity(stops.len());
    for (index, (week_offset, pattern)) in weeks.enumerate() {
        let stop = index as u16; // service_weeks checked the stop count.
        let week_start = service_date
            .checked_add_days(week_offset)
            .map_err(|_| ExpansionFault::TimeOverflow)?;
        let departure = resolve(week_start, pattern.departure)?;
        if index == 0 {
            let instant = epoch
                .at(departure)
                .map_err(|_| ExpansionFault::TimeOverflow)?;
            if rules
                .operating_day(instant, calendar)
                .map_err(ExpansionFault::Calendar)?
                != service_date
            {
                return Err(ExpansionFault::ServiceDayMismatch);
            }
        }
        dated.push(bind_stop(
            run,
            service_date,
            stop,
            pattern,
            departure,
            |label| resolve(week_start, label),
        )?);
    }
    Ok(dated)
}

/// Bind a schedule that already has dated instants. A local clock can
/// repeat inside a single run. Its second occurrence must keep its actual
/// tick, including when the preceding stop used the first occurrence.
pub fn bind_dated_pickups(
    run: ServiceRun,
    stops: &[PickupStop<Tick>],
    service_date_origin: CivilDate,
    epoch: ScenarioEpoch,
    rules: &PinnedZoneRules,
    calendar: &OperatingCalendar,
) -> Result<Vec<DatedStop>, ExpansionFault> {
    if epoch.calendar_rules() != calendar.digest() {
        return Err(ExpansionFault::EpochCalendarMismatch);
    }
    let first = stops.first().ok_or(ExpansionFault::MissingStop)?;
    if stops.len() > usize::from(u16::MAX) + 1 {
        return Err(ExpansionFault::TooManyStops);
    }
    let service_date = service_date_origin
        .checked_add_days(i64::from(run.date.get()))
        .map_err(|_| ExpansionFault::TimeOverflow)?;
    let at = |tick| epoch.at(tick).map_err(|_| ExpansionFault::TimeOverflow);
    if rules
        .operating_day(at(first.departure)?, calendar)
        .map_err(ExpansionFault::Calendar)?
        != service_date
    {
        return Err(ExpansionFault::ServiceDayMismatch);
    }
    let covered = |tick| {
        rules
            .local_at(at(tick)?, calendar)
            .map_err(ExpansionFault::Calendar)?;
        Ok(tick)
    };
    let mut rows = Vec::with_capacity(stops.len());
    let mut previous = first.departure;
    for (i, pattern) in stops.iter().enumerate() {
        let stop = i as u16;
        let departure = covered(pattern.departure)?;
        if departure < previous {
            return Err(ExpansionFault::DepartureReversed { stop });
        }
        rows.push(bind_stop(
            run,
            service_date,
            stop,
            pattern,
            departure,
            covered,
        )?);
        previous = departure;
    }
    Ok(rows)
}

// Both weekly and committed schedules must supply exactly one valid cutoff
// for each pickup. Only the source of the timestamp differs.
fn bind_stop<T: Copy>(
    run: ServiceRun,
    service_date: CivilDate,
    stop: u16,
    pattern: &PickupStop<T>,
    departure: Tick,
    resolve: impl Fn(T) -> Result<Tick, ExpansionFault>,
) -> Result<DatedStop, ExpansionFault> {
    let mut expected = BTreeSet::new();
    for &block in &pattern.pickups {
        if !expected.insert(block) {
            return Err(ExpansionFault::DuplicatePickup { stop, block });
        }
    }
    let mut cutoffs = BTreeMap::new();
    for &(block, label) in &pattern.cutoffs {
        if !expected.contains(&block) {
            return Err(ExpansionFault::UnexpectedCutoff { stop, block });
        }
        let cutoff = resolve(label)?;
        if cutoff > departure {
            return Err(ExpansionFault::AfterDeparture { stop, block });
        }
        if cutoffs.insert(block, cutoff).is_some() {
            return Err(ExpansionFault::DuplicateCutoff { stop, block });
        }
    }
    if let Some(&block) = expected.iter().find(|block| !cutoffs.contains_key(*block)) {
        return Err(ExpansionFault::MissingCutoff { stop, block });
    }
    Ok(DatedStop {
        run,
        run_day: DayIndex::from_service_date(service_date),
        stop,
        departure,
        cutoffs,
    })
}

/// Offset of each template week's Monday from the selected operating date.
fn service_weeks<'a>(
    stops: &'a [PickupStop],
    calendar: &OperatingCalendar,
) -> Result<impl Iterator<Item = (i64, &'a PickupStop)>, ExpansionFault> {
    let first = stops.first().ok_or(ExpansionFault::MissingStop)?.departure;
    if stops.len() > usize::from(u16::MAX) + 1 {
        return Err(ExpansionFault::TooManyStops);
    }
    let next_civil_day =
        i64::from(first.get() % DAY_MS) < calendar.local_day_boundary().millis_since_midnight();
    let mut offset = i64::from(next_civil_day) - i64::from(first.get() / DAY_MS);
    let mut previous = first;
    Ok(stops.iter().map(move |pattern| {
        if pattern.departure < previous {
            offset += 7;
        }
        previous = pattern.departure;
        (offset, pattern)
    }))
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
    stop: &DatedStop,
    boarding: Boarding,
    car: EntityKey,
    booked_cutoff: Tick,
    readiness: CarReadiness,
    additional_ready: Option<Tick>,
    order: Option<SameTickOrder>,
) -> Result<Tick, ConnectionFault> {
    if boarding.run != stop.run || boarding.stop != stop.stop {
        return Err(ConnectionFault::WrongOccurrence);
    }
    let cutoff = stop
        .cutoff(boarding.block)
        .ok_or(ConnectionFault::BlockNotPickedUp)?;
    if booked_cutoff != cutoff {
        return Err(ConnectionFault::SubstitutedCutoff { expected: cutoff });
    }
    let mut ready = match readiness {
        CarReadiness::ReadyAt(at) => at,
        CarReadiness::Transfer { arrival, standard } => arrival
            .checked_add(standard)
            .map_err(|_| ConnectionFault::TimeOverflow)?,
    };
    if let Some(later) = additional_ready {
        ready = ready.max(later);
    }
    if ready > cutoff {
        return Err(ConnectionFault::Missed { ready, cutoff });
    }
    if ready == cutoff
        && !order.is_some_and(|w| {
            w.car == car
                && w.boarding == boarding
                && w.ready_event.t == cutoff
                && w.close_event.t == cutoff
                && w.ready_event < w.close_event
        })
    {
        return Err(ConnectionFault::UnprovenOrder);
    }
    Ok(ready)
}
