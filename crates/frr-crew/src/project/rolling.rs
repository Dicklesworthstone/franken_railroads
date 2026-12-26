//! Synthetic cumulative limits reuse the foreground guard's prefix
//! integral. All accounts consume the same contiguous employee log.
use super::{
    Balance, Context, DAY, Opening, ProjectionError, Timeline, TourSummary,
    limits::{Account, account, included, seed},
    time,
};
use crate::hos::*;
use frr_core::time::{CalendarArithmetic, LocalDateTime, LocalTime, LocalTimeEvidence};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rolling {
    pub clause: ClauseId,
    pub account: Account,
    pub at: Tick,
    pub from_ms: i128,
    pub through_ms: i128,
    pub balance: Balance,
    pub cap: Tick,
}

fn window(
    basis: WindowBasis,
    facts: &Context<'_>,
    regime: &HosRegime,
    start: Tick,
    end: Tick,
) -> Result<(i128, i128), ProjectionError> {
    let (prior_days, include_current_duty, anchor) = match basis {
        WindowBasis::ElapsedTicks(duration) => return Ok((time(end) - time(duration), time(end))),
        WindowBasis::AnchoredDays {
            prior_days,
            include_current_duty,
            anchor,
            ..
        } => (prior_days, include_current_duty, anchor),
    };
    let boundary = match anchor {
        DayAnchor::CumulativeDutyStart => time(start) - i128::from(prior_days) * DAY,
        DayAnchor::LocalMidnight { tz } => {
            let err = ProjectionError::Calendar;
            let clock = facts.calendar.ok_or(err)?;
            clock.check(regime)?;
            if tz != TzRef(clock.local.digest()) {
                return Err(err);
            }
            let at = clock.epoch.at(start).map_err(|_| err)?;
            let date = clock
                .rules
                .local_at(at, clock.local)
                .map_err(|_| err)?
                .date()
                .checked_add_days(-i64::from(prior_days))
                .map_err(|_| err)?;
            let midnight = LocalDateTime::new(date, LocalTime::new(0, 0, 0, 0).map_err(|_| err)?);
            let instant = clock
                .rules
                .resolve_local(
                    midnight,
                    clock.local,
                    LocalTimeEvidence::Occurrence(clock.local.boundary_resolution()),
                )
                .map_err(|_| err)?;
            time(clock.epoch.tick_at(instant).map_err(|_| err)?)
        }
    };
    Ok((
        boundary,
        time(if include_current_duty { end } else { start }),
    ))
}

pub(super) fn counters(
    journal: &[ActivityRecord],
    log: &DutyLog,
    regime: &HosRegime,
    facts: &Context<'_>,
    opening: &Opening,
    tours: &[TourSummary],
) -> Result<Vec<Rolling>, ProjectionError> {
    let mut charges = Vec::new();
    for clause in &regime.clauses {
        let HosRule::RollingCap {
            cap,
            window: basis,
            counts,
        } = clause.rule
        else {
            continue;
        };
        let mut accounts = BTreeMap::new();
        for tour in tours {
            let account = account(counts.scope, tour.carrier);
            let total = accounts
                .entry(account)
                .or_insert_with(|| Timeline(Vec::new()));
            for i in tour.rows.clone() {
                let row = &journal[i];
                let (from, through) = window(basis, facts, regime, tour.report.at, row.to)?;
                if included(counts, log.intervals[i].class) && facts.territory.admits(row) {
                    total.push(time(row.from), time(row.to));
                }
                let prior = seed(opening, clause.id, account);
                let opening_balance =
                    if from >= time(opening.through) && prior != Balance::Unsupported {
                        Balance::Known(0)
                    } else {
                        prior
                    };
                let balance =
                    opening_balance.charge(total.integral(through) - total.integral(from));
                charges.push(Rolling {
                    clause: clause.id,
                    account,
                    at: row.to,
                    from_ms: from,
                    through_ms: through,
                    balance,
                    cap,
                });
            }
        }
    }
    Ok(charges)
}
