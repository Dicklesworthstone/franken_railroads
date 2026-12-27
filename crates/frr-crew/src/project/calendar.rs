//! Civil month charging on the supplied scenario clock. An offset change
//! can itself cross a month boundary. Re-read the local label at each such
//! change instead of adding days of 24 hours to a local midnight.
use super::{DAY, ProjectionError};
use crate::hos::{CalendarZone, HosRegime, Tick, TzRef};
use frr_core::time::{CivilDate, OperatingCalendar, PinnedZoneRules, ScenarioEpoch};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Month {
    pub year: i32,
    pub month: u8,
}

#[derive(Clone, Copy)]
pub struct Calendar<'a> {
    pub epoch: ScenarioEpoch,
    pub local: &'a OperatingCalendar,
    pub rules: &'a PinnedZoneRules,
}

pub(super) struct Piece {
    pub from: i128,
    pub to: i128,
    pub month: Month,
    pub date: CivilDate,
}

impl Calendar<'_> {
    pub(super) fn check(self, regime: &HosRegime) -> Result<(), ProjectionError> {
        let pin = self.local.digest();
        if self.epoch.calendar_rules() != pin
            || !match regime.calendar.zone {
                CalendarZone::Fixed(id) => id == TzRef(pin),
                CalendarZone::DutyStart => true,
                CalendarZone::Unresolved(_) => false,
            }
        {
            return Err(ProjectionError::Calendar);
        }
        self.rules
            .rules_for(self.local)
            .map_err(|_| ProjectionError::Calendar)?;
        Ok(())
    }

    /// Give the guard the same civil cut points used by the counters.
    /// A shifted release can cross one before the proposed limit.
    pub(crate) fn cuts(self, from: Tick, to: Tick) -> Result<Vec<i128>, ProjectionError> {
        Ok(self
            .pieces(from, to)?
            .into_iter()
            .skip(1)
            .map(|p| p.from)
            .collect())
    }

    /// Split before the dated US-C1 change as well as at civil month
    /// boundaries. The offset in force *before* the next transition is
    /// sufficient, even when the next midnight is ambiguous or absent.
    pub(super) fn pieces(self, from: Tick, to: Tick) -> Result<Vec<Piece>, ProjectionError> {
        let err = ProjectionError::Calendar;
        let zone = self.rules.rules_for(self.local).map_err(|_| err)?;
        let mut start = i128::from(from.get());
        let end = i128::from(to.get());
        let mut pieces = Vec::new();
        while start < end {
            let tick = Tick::new(i64::try_from(start).map_err(|_| err)?);
            let at = self.epoch.at(tick).map_err(|_| err)?;
            let label = self.rules.local_at(at, self.local).map_err(|_| err)?;
            let date = label.date();
            let month = Month {
                year: date.year(),
                month: date.month(),
            };
            let next = match (date.year(), date.month(), date.day()) {
                (2009, 10, 1..=15) => CivilDate::new(2009, 10, 16),
                (y, 12, _) => CivilDate::new(y.checked_add(1).ok_or(err)?, 1, 1),
                (y, m, _) => CivilDate::new(y, m + 1, 1),
            }
            .map_err(|_| err)?;
            let delta = i128::from(next.days_since_unix_epoch() - date.days_since_unix_epoch())
                * DAY
                - i128::from(label.time().millis_since_midnight());
            let transitions = zone.transitions();
            let first = transitions.partition_point(|t| t.at <= at);
            let stop = transitions.get(first).map_or(zone.to(), |t| t.at);
            let remaining = i128::from(stop.get()) - i128::from(at.get());
            let until = end.min(start + delta.min(remaining));
            if until <= start {
                return Err(err);
            }
            pieces.push(Piece {
                from: start,
                to: until,
                month,
                date,
            });
            start = until;
        }
        Ok(pieces)
    }
}
