//! Reduce only the duties and obligations touched by this proposal. A
//! finding whose whole effect is before the cut cannot veto a new start.
use super::{DeadlineError, inputs::Member};
use crate::{
    hos::*,
    project::{Balance, Projection, Report, TourSummary, time},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default)]
pub(super) struct Check {
    pub margins: BTreeMap<ClauseId, i128>,
    pub failed: BTreeMap<ClauseId, Option<Tick>>,
    pub unsupported: BTreeSet<ClauseId>,
    pub synthetic: bool,
    pub report_refused: bool,
}

impl Check {
    pub fn legal(&self) -> bool {
        self.failed.is_empty() && self.unsupported.is_empty()
    }

    fn slack(&mut self, id: ClauseId, value: i128) {
        let tightest = self.margins.entry(id).or_insert(value);
        *tightest = (*tightest).min(value);
        if value < 0 {
            self.failed.entry(id).or_insert(None);
        }
    }

    fn cap(&mut self, id: ClauseId, balance: Balance, cap: Tick) {
        match balance {
            Balance::Known(n) => self.slack(id, time(cap) - n),
            Balance::Unsupported => {
                self.unsupported.insert(id);
            }
        }
    }

    fn rest(&mut self, id: ClauseId, report: &Report, actual: i128, required: i128, at: Tick) {
        let gap = actual - required;
        self.slack(id, gap);
        if gap < 0 && report.at == at {
            self.report_refused = true;
            self.failed
                .insert(id, i64::try_from(time(at) - gap).ok().map(Tick::new));
        }
    }

    fn starting(
        &mut self,
        rule: &HosClause,
        member: &Member<'_>,
        tour: &TourSummary,
        p: &Projection,
        base: i128,
    ) {
        let id = rule.id;
        let report = &tour.report;
        let at = member.at.t;
        let prefix = &p.log.intervals[..tour.rows.start];
        match rule.rule {
            HosRule::MinOffDutyInPrior24h { min } => match report.prior_rest_ms {
                Balance::Known(rest) if rest >= time(min) => self.slack(id, rest - time(min)),
                Balance::Known(_) => self.rest(id, report, trailing(prefix, false), time(min), at),
                Balance::Unsupported => {
                    self.unsupported.insert(id);
                }
            },
            HosRule::ExcessRest { .. } => {
                if report.previous_release.is_none() && p.opening.get(id) == Balance::Unsupported {
                    self.unsupported.insert(id);
                } else if report.required_ms > base && report.fresh_start == Some(false) {
                    // The extra rest is owed *in addition* to the ordinary
                    // break. Both portions have to precede this report.
                    let actual = trailing(prefix, false);
                    if actual < report.required_ms {
                        self.rest(id, report, actual, report.required_ms, at);
                    }
                }
            }
            HosRule::ConsecutiveDays { at_home, .. } => match report.days_satisfied {
                None => {
                    self.unsupported.insert(id);
                }
                Some(true) => {}
                Some(false) => {
                    self.rest(
                        id,
                        report,
                        trailing(prefix, at_home),
                        report.home_required_ms,
                        at,
                    );
                    if at_home
                        && !prefix.last().is_some_and(|row| {
                            matches!(row.class, DutyClass::OffDuty { home: true, .. })
                        })
                    {
                        self.failed.insert(id, None);
                    }
                }
            },
            _ => {}
        }
    }

    fn duty(&mut self, id: ClauseId, limit: Tick, p: &Projection, tour: &TourSummary) {
        let carried = if tour.rows.start == 0 {
            p.opening.get(id)
        } else {
            Balance::Known(0)
        };
        let Balance::Known(prior) = carried else {
            self.unsupported.insert(id);
            return;
        };
        // Only a covered interval can offset time past the ordinary limit.
        // The rolling emergency allowance is checked independently.
        self.slack(id, time(limit) - prior - tour.duty_ms + tour.emergency_ms);
    }
}

fn trailing(intervals: &[DutyInterval], home: bool) -> i128 {
    intervals
        .iter()
        .rev()
        .take_while(|r| {
            matches!(r.class,
        DutyClass::OffDuty { home: here, .. } if !home || here)
        })
        .map(|r| time(r.to) - time(r.from))
        .sum()
}

pub(super) fn missing(member: &Member<'_>, r: &HosRegime) -> BTreeSet<ClauseId> {
    let mut unsupported = BTreeSet::new();
    if let Some(DutyHistory::Missing { clauses, .. }) = member.history {
        unsupported.extend(
            clauses
                .iter()
                .copied()
                .filter(|id| r.clauses.iter().any(|c| c.id == *id)),
        );
    }
    for clause in &r.clauses {
        use HosRule::*;
        match clause.rule {
            MonthlyCap { .. }
            | LimboMonthlyCap { .. }
            | RollingCap {
                window:
                    WindowBasis::AnchoredDays {
                        anchor: DayAnchor::LocalMidnight { .. },
                        ..
                    },
                ..
            } if member.facts.calendar.is_none()
                || matches!(r.calendar.zone, CalendarZone::Unresolved(_)) =>
            {
                unsupported.insert(clause.id);
            }
            MonthlyCap { .. }
            | LimboMonthlyCap { .. }
            | MaxConsecutiveOnDuty { .. }
            | MinOffDutyInPrior24h { .. }
            | ConsecutiveDays { .. }
            | RollingCap { .. }
            | InterimRest { .. }
            | ExcessRest { .. }
            | EmergencyExtension { .. } => {}
            // A law row that has no guard evaluator must not silently
            // disappear from the answer.
            _ => {
                unsupported.insert(clause.id);
            }
        }
    }
    unsupported
}

pub(super) fn inspect(
    member: &Member<'_>,
    regime: &HosRegime,
    rows: &[ActivityRecord],
    before: Option<&Projection>,
) -> Result<Check, DeadlineError> {
    let p = member.project(regime, rows)?;
    let mut state = Check {
        synthetic: p.opening.synthetic,
        ..Check::default()
    };
    for (key, cell) in &p.monthly {
        let prior = before.and_then(|prev| prev.monthly.get(key));
        // Do not carry a violation in a closed month (or on a different
        // railroad) into a month with no additional charge to that account.
        if prior.is_some_and(|old| {
            old.charged_ms == cell.charged_ms && old.excused_ms == cell.excused_ms
        }) {
            continue;
        }
        if cell.charged_ms > prior.map_or(0, |old| old.charged_ms) {
            state.cap(key.clause, cell.balance, cell.cap);
        } else if let Balance::Known(n) = cell.balance {
            state.slack(key.clause, (time(cell.cap) - n).max(0));
        }
    }
    for roll in &p.rolling {
        if roll.at > member.at.t {
            state.cap(roll.clause, roll.balance, roll.cap);
        }
    }
    let base = regime
        .clauses
        .iter()
        .find_map(|c| match c.rule {
            HosRule::MinOffDutyInPrior24h { min } => Some(time(min)),
            _ => None,
        })
        .unwrap_or(0);
    for tour in &p.tours {
        if tour.rows.end <= member.cut {
            continue;
        }
        for clause in &regime.clauses {
            if tour.rows.start >= member.cut {
                state.starting(clause, member, tour, &p, base);
            }
            match clause.rule {
                HosRule::MaxConsecutiveOnDuty { limit } => state.duty(clause.id, limit, &p, tour),
                HosRule::EmergencyExtension { extra, .. } if tour.emergency_ms > 0 => {
                    if tour.on_duty_allowed.is_none() {
                        state.unsupported.insert(clause.id);
                    }
                    state.slack(clause.id, time(extra) - tour.peak_extension_ms);
                }
                _ => {}
            }
        }
    }
    Ok(state)
}
