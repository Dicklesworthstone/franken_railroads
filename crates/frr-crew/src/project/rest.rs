//! Report decisions and release-dependent rest. The prior-24-hour window
//! is fixed at each report. The next one begins only after final release.
use super::{Balance, Context, DAY, Opening, ProjectionError, time};
use crate::hos::*;
use std::collections::VecDeque;
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub at: Tick,
    pub previous_release: Option<Tick>,
    /// Current uninterrupted break, including a proven carried portion.
    /// This can differ from the longest break in the prior day.
    pub continuous_off_ms: i128,
    pub continuous_home_ms: i128,
    pub home_only: bool,
    pub prior_rest_ms: Balance,
    pub required_ms: i128,
    pub fresh_start: Option<bool>,
    pub consecutive: u32,
    pub home_required_ms: i128,
    pub home_rest_ms: i128,
    pub days_satisfied: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TourSummary {
    pub tour: TourId,
    pub carrier: RailroadId,
    pub rows: Range<usize>,
    pub report: Report,
    pub assignment_release: Option<Tick>,
    pub interim_releases: Vec<Tick>,
    pub final_release: Option<Tick>,
    pub duty_ms: i128,
    pub limbo_ms: i128,
    pub interim_ms: i128,
    pub additional_rest_ms: i128,
    pub next_required_ms: i128,
    pub home_due_ms: i128,
    /// Time past the duty limit citing a qualifying emergency. This is
    /// exposure before the rolling cap, never a grant of excess hours.
    pub emergency_ms: i128,
    pub peak_extension_ms: i128,
    pub uncovered_ms: i128,
    pub on_duty_allowed: Option<bool>,
}

#[derive(Default)]
struct Rest {
    spans: VecDeque<(i128, i128)>,
    home: i128,
    off: i128,
    longest_home: i128,
}

impl Rest {
    fn add(&mut self, start: i128, end: i128, home: bool) {
        if let Some(last) = self.spans.back_mut()
            && last.1 == start
        {
            last.1 = end;
        } else {
            self.spans.push_back((start, end));
        }
        self.off += end - start;
        self.home = if home { self.home + end - start } else { 0 };
        self.longest_home = self.longest_home.max(self.home);
    }

    fn prior(&mut self, at: i128) -> i128 {
        while self.spans.front().is_some_and(|s| s.1 <= at - DAY) {
            self.spans.pop_front();
        }
        self.spans
            .iter()
            .map(|&(a, b)| b - a.max(at - DAY))
            .max()
            .unwrap_or(0)
    }

    fn reset(&mut self) {
        self.home = 0;
        self.longest_home = 0;
        self.off = 0;
    }
}

#[derive(Default)]
struct Series {
    starts: u32,
    away: bool,
    owed: i128,
    home: bool,
}

impl Series {
    fn advance(&mut self, rule: &HosRule, rest: &Rest, gap: Option<i128>) -> bool {
        let HosRule::ConsecutiveDays {
            days,
            rest: ordinary,
            at_home,
            seventh_day,
        } = rule
        else {
            return true;
        };
        let qualifying = if self.home {
            rest.longest_home
        } else {
            rest.off
        };
        let outstanding = self.owed > 0 && qualifying < self.owed;
        let limit = u32::from(*days);
        let seventh =
            self.starts == limit && seventh_day.is_some_and(|s| !s.sixth_ended_away || self.away);
        self.starts = if outstanding || gap.is_some_and(|d| d < DAY) {
            self.starts.saturating_add(1)
        } else {
            1
        };
        (self.owed, self.home) = match seventh_day {
            Some(s) if self.starts > limit => (time(s.rest), s.at_home),
            _ if self.starts >= limit => (time(*ordinary), *at_home),
            _ => (0, false),
        };
        !outstanding || seventh
    }
}

pub(super) fn tours(
    records: &[ActivityRecord],
    log: &DutyLog,
    regime: &HosRegime,
    facts: &Context<'_>,
    opening: &Opening,
) -> Result<Vec<TourSummary>, ProjectionError> {
    let mut rest = Rest::default();
    let mut series = Series::default();
    let mut daily = None;
    let mut minimum = None;
    let mut threshold = None;
    for c in &regime.clauses {
        match c.rule {
            HosRule::ConsecutiveDays { .. } => {
                daily = Some(c);
                if let Balance::Known(ms) = opening.get(c.id) {
                    // An evidenced carried rest obligation grants no seventh-day exception.
                    series.owed = ms;
                    series.home = true;
                }
            }
            HosRule::MinOffDutyInPrior24h { min } => {
                minimum = Some((c.id, time(min)));
                if let Balance::Known(ms) = opening.get(c.id) {
                    let start = time(opening.through);
                    rest.add(start - ms.min(DAY), start, false);
                }
            }
            HosRule::ExcessRest { threshold: t } => threshold = Some((c.id, time(t))),
            _ => {}
        }
    }
    let mut result = Vec::new();
    let mut previous = None;
    let mut debt = threshold
        .and_then(|(id, _)| match opening.get(id) {
            Balance::Known(ms) => Some(ms),
            Balance::Unsupported => None,
        })
        .unwrap_or(0);
    let mut index = 0;
    while let Some(interval) = log.intervals.get(index) {
        if let DutyClass::OffDuty { home, .. } = interval.class {
            rest.add(time(interval.from), time(interval.to), home);
            index += 1;
            continue;
        }
        let start = index;
        let first = &records[start];
        let at = time(first.from);
        let ms = rest.prior(at);
        let base = minimum.map_or(0, |(_, min)| min);
        let supported = minimum.is_none_or(|(id, _)| opening.get(id) != Balance::Unsupported);
        let debt_supported = !result.is_empty()
            || threshold.is_none_or(|(id, _)| opening.get(id) != Balance::Unsupported);
        let prior_rest_ms = if supported || at - time(opening.through) >= DAY || ms >= base {
            Balance::Known(ms)
        } else {
            Balance::Unsupported
        };
        let required_ms = base + debt;
        let fresh_start = match prior_rest_ms {
            Balance::Known(value) if debt_supported => {
                Some(value >= base && (debt == 0 || rest.off >= required_ms))
            }
            _ => None,
        };
        let home_required_ms = series.owed;
        let home_only = series.home;
        let days_satisfied = daily.and_then(|clause| {
            let valid = series.advance(&clause.rule, &rest, previous.map(|t| at - time(t)));
            (opening.get(clause.id) != Balance::Unsupported).then_some(valid)
        });
        let report = Report {
            at: first.from,
            previous_release: previous,
            continuous_off_ms: rest.off,
            continuous_home_ms: rest.home,
            home_only,
            prior_rest_ms,
            required_ms,
            fresh_start,
            consecutive: series.starts,
            home_required_ms,
            home_rest_ms: rest.longest_home,
            days_satisfied,
        };
        rest.reset();
        let mut duty_ms = 0;
        let mut limbo_ms = 0;
        let mut interim_ms = 0;
        let mut interim_releases = Vec::new();
        let mut assignment_release = None;
        let mut final_release = None;
        while let Some(row) = records.get(index) {
            if row.tour != first.tour || row.carrier != first.carrier {
                return Err(ProjectionError::Release(index));
            }
            let elapsed = time(row.to) - time(row.from);
            match log.intervals[index].class {
                DutyClass::OnDuty(_) => {
                    if facts.territory.admits(row) {
                        duty_ms += elapsed;
                    }
                }
                DutyClass::Limbo(_) => {
                    assignment_release.get_or_insert(row.from);
                    if facts.territory.admits(row) {
                        limbo_ms += elapsed;
                    }
                }
                DutyClass::InterimRest { .. } => interim_ms += elapsed,
                DutyClass::OffDuty { .. } | DutyClass::AdditionalRest { .. } => {
                    return Err(ProjectionError::Release(index));
                }
            }
            if row.activity == ActivityKind::InterimRelease
                && (index == start || records[index - 1].activity != ActivityKind::InterimRelease)
                && interim_releases.last() != Some(&row.from)
            {
                interim_releases.push(row.from);
            }
            index += 1;
            if row.release == Some(ReleaseKind::Interim) {
                interim_releases.push(row.to);
            }
            if row.release == Some(ReleaseKind::Final) {
                final_release = Some(row.to);
                series.away = matches!((facts.home, row.location),
                    (Some(home), LocRef::Terminal(at)) if home != at);
                break;
            }
        }
        previous = final_release;
        debt = threshold.map_or(0, |(_, limit)| (duty_ms + limbo_ms - limit).max(0));
        result.push(TourSummary {
            tour: first.tour,
            carrier: first.carrier,
            rows: start..index,
            report,
            assignment_release,
            interim_releases,
            final_release,
            duty_ms,
            limbo_ms,
            interim_ms,
            additional_rest_ms: debt,
            next_required_ms: base + debt,
            home_due_ms: series.owed,
            emergency_ms: 0,
            peak_extension_ms: 0,
            uncovered_ms: 0,
            on_duty_allowed: None,
        });
    }
    Ok(result)
}
