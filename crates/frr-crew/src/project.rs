//! Forward projection of one employee's factual journal. The independent
//! verifier consumes the same schema and cannot use this classifier.
//!
//! Group activity by actual releases, split charges on the pinned civil
//! calendar, and keep each threshold in integer milliseconds. The finite
//! synthetic timetable used by existing freight plans follows below.
mod calendar;
mod classify;
mod history;
mod limits;
mod rest;
mod rolling;
mod us;

pub use us::us_freight;

pub use calendar::{Calendar, Month};
pub use classify::{Cause, Context, Facilities, Territory, project, try_project};
pub use history::{Balance, DeclaredStart, Opening};
pub(crate) use limits::evaluate_prefix;
pub use limits::{Account, Discretion, MonthKey, Monthly, Projection, evaluate};
pub use rest::{Report, TourSummary};
pub use rolling::Rolling;

#[cfg(test)]
mod tests;

const HOUR: i128 = 3_600_000;
const DAY: i128 = 24 * HOUR;

/// A malformed journal never yields a partially usable set of counters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectionError {
    Empty,
    Employee,
    Interval(usize),
    Release(usize),
    InvalidClause(crate::hos::ClauseId),
    AmbiguousRule,
    History,
    Calendar,
    UnsupportedRegime,
    AmbiguousEvidence,
}

use crate::hos::synthetic::*;
use frr_core::{key::EntityKindRegistry, time::Tick};

pub(crate) fn time(tick: Tick) -> i128 {
    i128::from(tick.get())
}

pub(crate) fn duration(record: &ActivityRecord) -> i128 {
    time(record.to) - time(record.from)
}

pub(crate) fn charged(activity: ActivityKind) -> bool {
    match activity {
        ActivityKind::Operating
        | ActivityKind::YardOrLocalWork
        | ActivityKind::Securement
        | ActivityKind::AdministrativeHandover
        | ActivityKind::OtherMandatoryService
        | ActivityKind::DeadheadToAssignment
        | ActivityKind::CarrierContact => true,
        ActivityKind::AwaitingRelief
        | ActivityKind::AwaitingTransport
        | ActivityKind::DeadheadTowardRelease
        | ActivityKind::AwaitingAccommodation
        | ActivityKind::InterimRelease
        | ActivityKind::Rest => false,
    }
}

pub(crate) fn end_of(from: Tick, records: &[ActivityRecord]) -> Option<Tick> {
    records.iter().try_fold(from, |next, record| {
        (record.from == next && record.to > next).then_some(record.to)
    })
}

/// Missing history may describe an interval for which no records exist.
pub(crate) fn undocumented(history: &DutyHistory) -> bool {
    history.basis == HistoryBasis::Missing
        && history.records.is_empty()
        && history.from <= history.through
}

pub(crate) fn check_regime(regime: &HosRegime) -> Result<(), DutyFault> {
    if regime.minimum_rest_ms == 0
        || regime.max_tour_duty_ms == 0
        || regime
            .rolling
            .is_some_and(|cap| cap.max_duty_ms == 0 || cap.max_duty_ms > cap.window_ms)
    {
        return Err(DutyFault::InvalidRegime);
    }
    Ok(())
}

pub(crate) struct Tour {
    pub duty: i128,
    known: bool,
    active: bool,
    rested: bool,
    rest_start: Tick,
    rest_start_known: bool,
}

pub(crate) fn history_tour(
    employee: EmployeeRef,
    history: &DutyHistory,
    regime: &HosRegime,
) -> Result<Tour, DutyFault> {
    check_regime(regime)?;
    let registered_employee = EntityKindRegistry::built_in()
        .ok()
        .and_then(|registry| registry.record(employee.kind().code()))
        .is_some_and(|row| row.name == "Employee");
    if employee != history.employee || !registered_employee {
        return Err(DutyFault::WrongEmployee);
    }
    if !undocumented(history) && end_of(history.from, &history.records) != Some(history.through) {
        return Err(DutyFault::InvalidHistory);
    }
    let rested = match history.basis {
        HistoryBasis::Missing => {
            return Err(DutyFault::HistoryMissing {
                clause: Clause::MinimumRest,
            });
        }
        HistoryBasis::Observed => false,
        HistoryBasis::DeclaredRested { scenario } => {
            if scenario != regime.scenario {
                return Err(DutyFault::WrongScenario);
            }
            true
        }
    };
    let mut tour = Tour {
        duty: 0,
        known: rested,
        active: false,
        rested,
        rest_start: history.from,
        rest_start_known: rested,
    };
    for record in &history.records {
        if record.activity == ActivityKind::Rest {
            tour.active = false;
            if time(record.to) - time(tour.rest_start) >= i128::from(regime.minimum_rest_ms) {
                tour.rested = true;
                tour.known = true;
                tour.duty = 0;
            }
        } else {
            tour.rest_start = record.to;
            tour.rest_start_known = true;
            tour.rested = false;
            if charged(record.activity) {
                tour.active = true;
                tour.duty += duration(record);
            }
        }
    }
    Ok(tour)
}

impl Tour {
    pub(crate) fn check_start(
        &self,
        start: StartKind,
        regime: &HosRegime,
    ) -> Result<(), DutyFault> {
        match start {
            StartKind::Report if !self.rested && !self.rest_start_known => {
                Err(DutyFault::HistoryMissing {
                    clause: Clause::MinimumRest,
                })
            }
            StartKind::Report if !self.rested => {
                let earliest = time(self.rest_start) + i128::from(regime.minimum_rest_ms);
                Err(DutyFault::RestRequired {
                    earliest_report: i64::try_from(earliest).ok().map(Tick::new),
                })
            }
            StartKind::Continue if !self.known => Err(DutyFault::HistoryMissing {
                clause: Clause::TourDuty,
            }),
            StartKind::Continue if !self.active => Err(DutyFault::NoActiveTour),
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Copy)]
struct Span {
    from: i128,
    to: i128,
    prior: i128,
}

/// Prefix integral of counted duty in nonoverlapping, ordered intervals.
pub(crate) struct Timeline(Vec<Span>);

impl Timeline {
    pub(crate) fn new(
        history: &DutyHistory,
        suffix: &[ActivityRecord],
        split: usize,
        extra: i128,
    ) -> Self {
        let mut timeline = Self(Vec::new());
        for record in &history.records {
            if charged(record.activity) {
                timeline.push(time(record.from), time(record.to));
            }
        }
        for (i, record) in suffix.iter().enumerate() {
            if i == split && extra > 0 {
                timeline.push(time(record.from), time(record.from) + extra);
            }
            if charged(record.activity) {
                let shift = if i >= split { extra } else { 0 };
                timeline.push(time(record.from) + shift, time(record.to) + shift);
            }
        }
        if split == suffix.len() && extra > 0 {
            let last = time(suffix[suffix.len() - 1].to);
            timeline.push(last, last + extra);
        }
        timeline
    }

    fn push(&mut self, from: i128, to: i128) {
        if let Some(last) = self.0.last_mut()
            && last.to == from
        {
            last.to = to;
            return;
        }
        let prior = self
            .0
            .last()
            .map_or(0, |last| last.prior + last.to - last.from);
        self.0.push(Span { from, to, prior });
    }

    fn integral(&self, at: i128) -> i128 {
        let index = self.0.partition_point(|span| span.from < at);
        if index == 0 {
            return 0;
        }
        let span = self.0[index - 1];
        span.prior + at.min(span.to) - span.from
    }

    /// The caller has found an over-budget peak in [from, over]. Instantaneous
    /// exposure can fall again, but maximum exposure in a growing prefix cannot.
    pub(crate) fn first_rolling_over(
        &self,
        from: i128,
        over: i128,
        cap: RollingCap,
    ) -> (i128, i128) {
        let limit = i128::from(cap.max_duty_ms);
        let window = i128::from(cap.window_ms);
        let at_cut = self.integral(from) - self.integral(from - window);
        if at_cut > limit {
            return (from, at_cut);
        }
        let mut low = from + 1;
        let mut high = over;
        while low < high {
            let mid = low + (high - low) / 2;
            if self.rolling_peak(from, mid, cap.window_ms).0 > limit {
                high = mid;
            } else {
                low = mid + 1;
            }
        }
        (low, self.integral(low) - self.integral(low - window))
    }

    /// Window exposure changes slope at a span boundary or that boundary plus
    /// the window. Its maxima occur at a counted span end or a shifted start.
    pub(crate) fn rolling_peak(&self, from: i128, through: i128, window: u64) -> (i128, i128) {
        let window = i128::from(window);
        let exposure = |at| self.integral(at) - self.integral(at - window);
        let mut peak = (exposure(from), from);
        for at in self
            .0
            .iter()
            .flat_map(|span| [span.to, span.from + window])
            .chain([through])
        {
            if at > from && at <= through {
                let value = exposure(at);
                if value > peak.0 || (value == peak.0 && at < peak.1) {
                    peak = (value, at);
                }
            }
        }
        peak
    }
}
