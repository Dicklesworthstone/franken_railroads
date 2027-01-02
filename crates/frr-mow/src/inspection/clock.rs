use super::*;
use frr_core::time::{
    CalendarArithmetic, LocalDateTime, LocalTime, LocalTimeEvidence, OperatingCalendar,
    PinnedZoneRules, ScenarioEpoch,
};

/// 30,000,000 US short tons × 907.18474 kg, exact to the kilogram.
pub const THIRTY_MGT_KG: i128 = 27_215_542_200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Branch {
    Earlier,
    Longer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deadline {
    pub branch: Branch,
    /// The calendar-side limit, not necessarily the due instant.
    pub calendar: Tick,
    pub ceiling: Option<Tick>,
    pub mass_kg: i128,
}

impl Deadline {
    /// Next alarm in the absence of further passages. On the longer
    /// branch the ordinary calendar cut alone cannot trigger a violation.
    pub fn no_traffic(self, gross_kg: i128) -> Tick {
        match (self.branch, self.ceiling) {
            (Branch::Longer, Some(hard)) if gross_kg < self.mass_kg => hard,
            (_, Some(hard)) => self.calendar.min(hard),
            _ => self.calendar,
        }
    }

    pub fn reached(self, at: Tick, gross_kg: i128) -> bool {
        at >= self.no_traffic(gross_kg)
            || (self.branch == Branch::Earlier && gross_kg >= self.mass_kg)
    }
}

/// Resolve each civil endpoint against the pinned time-zone revision.
/// The same local time is retained for anniversary limits. Clamp a missing
/// month-end day to that month's last day.
#[derive(Debug, Clone, Copy)]
pub struct InspectionClock<'a> {
    pub epoch: ScenarioEpoch,
    pub calendar: &'a OperatingCalendar,
    pub rules: &'a PinnedZoneRules,
}

impl InspectionClock<'_> {
    fn local(self, tick: Tick) -> Result<LocalDateTime> {
        if self.epoch.calendar_rules() != self.calendar.digest() {
            return Err(MowRefusal::InvalidEvidence);
        }
        let utc = self.epoch.at(tick).map_err(|_| MowRefusal::Arithmetic)?;
        self.rules
            .local_at(utc, self.calendar)
            .map_err(|_| MowRefusal::InvalidEvidence)
    }

    pub(crate) fn date(self, tick: Tick) -> Result<CivilDate> {
        self.local(tick).map(|local| local.date())
    }

    fn resolve(self, day: CivilDate, time: LocalTime) -> Result<Tick> {
        let utc = self
            .rules
            .resolve_local(
                LocalDateTime::new(day, time),
                self.calendar,
                LocalTimeEvidence::Occurrence(self.calendar.boundary_resolution()),
            )
            .map_err(|_| MowRefusal::InvalidEvidence)?;
        self.epoch.tick_at(utc).map_err(|_| MowRefusal::Arithmetic)
    }

    pub fn deadline(self, prior: Tick, branch: Branch) -> Result<Deadline> {
        let at = self.local(prior)?;
        let day = at.date();
        let err = MowRefusal::Arithmetic;
        let (calendar, ceiling) = match branch {
            Branch::Earlier => (
                self.resolve(day.checked_add_days(370).map_err(|_| err)?, at.time())?,
                None,
            ),
            Branch::Longer => {
                let next_year_end =
                    CivilDate::new(day.year().checked_add(2).ok_or(err)?, 1, 1).map_err(|_| err)?;
                let annual =
                    self.resolve(next_year_end, LocalTime::new(0, 0, 0, 0).map_err(|_| err)?)?;
                let eighteen = self.resolve(plus_months(day, 18)?, at.time())?;
                let absolute = self.resolve(plus_months(day, 60)?, at.time())?;
                (annual.min(eighteen), Some(absolute))
            }
        };
        Ok(Deadline {
            branch,
            calendar,
            ceiling,
            mass_kg: THIRTY_MGT_KG,
        })
    }
}

fn plus_months(date: CivilDate, months: u32) -> Result<CivilDate> {
    let offset = u32::from(date.month()) - 1 + months;
    let years = i32::try_from(offset / 12).map_err(|_| MowRefusal::Arithmetic)?;
    let year = date
        .year()
        .checked_add(years)
        .ok_or(MowRefusal::Arithmetic)?;
    let month = (offset % 12 + 1) as u8;
    (1..=date.day())
        .rev()
        .find_map(|d| CivilDate::new(year, month, d).ok())
        .ok_or(MowRefusal::Arithmetic)
}
