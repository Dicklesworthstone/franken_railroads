//! Certified employee duty deadlines for a fully specified synthetic assignment.
use crate::{hos::*, project::{self, Timeline, time}};
use frr_core::time::Tick;

/// Check the finite authored limits even when a roster has no candidate crew.
pub fn validate_regime(regime: &HosRegime) -> Result<(), DutyFault> {
    project::check_regime(regime)
}

/// Extend a committed factual prefix. Gaps require actual records and validation
/// precedes mutation, so an invalid extension leaves the history unchanged.
pub fn advance_history(history: &mut DutyHistory, records: &[ActivityRecord]) -> Result<(), DutyFault> {
    if project::undocumented(history) && history.from != history.through {
        if records.is_empty() { return Ok(()); }
        return Err(DutyFault::HistoryMissing { clause: Clause::MinimumRest });
    }
    if project::end_of(history.from, &history.records) != Some(history.through) {
        return Err(DutyFault::InvalidHistory);
    }
    let through = project::end_of(history.through, records).ok_or(DutyFault::InvalidHistory)?;
    history.records.extend_from_slice(records);
    history.through = through;
    Ok(())
}

/// Test whether uninterrupted rest is proved at the history cut. A subsequent
/// assignment still needs a full projection, including any rolling-duty clause.
pub fn check_report_rest(employee: EmployeeRef, history: &DutyHistory, regime: &HosRegime) -> Result<(), DutyFault> {
    project::history_tour(employee, history, regime)?.check_start(StartKind::Report, regime)
}

/// Check this employee's own history and the whole prospective assignment,
/// retaining every binding clause on each last legal tick. The operating
/// deadline varies the last operating interval while preserving the duration
/// and ordering of the actual tail. The release deadline instead adds mandatory
/// work at release. Both deadlines are inclusive and bounded by the Tick clock.
pub fn deadline(employee: EmployeeRef, history: &DutyHistory, proposal: &DutyProposal, regime: &HosRegime) -> Result<EmployeeDeadlines, DutyFault> {
    let tour = project::history_tour(employee, history, regime)?;
    tour.check_start(proposal.start, regime)?;
    let suffix = &proposal.suffix;
    let release = project::end_of(history.through, suffix).ok_or(DutyFault::InvalidProposal)?;
    if suffix.is_empty() || suffix.iter().any(|r| r.activity == ActivityKind::Rest) {
        return Err(DutyFault::InvalidProposal);
    }
    let operating = suffix.iter().rposition(|r| r.activity == ActivityKind::Operating);
    if let Some(i) = operating && !suffix[i + 1..].iter().any(|r| r.activity == ActivityKind::Securement) {
        return Err(DutyFault::MissingSecurement);
    }
    if let Some(cap) = regime.rolling && history.basis == HistoryBasis::Observed
        && time(history.through) - time(history.from) < i128::from(cap.window_ms) {
        return Err(DutyFault::HistoryMissing { clause: Clause::RollingDuty });
    }

    let mut duty = tour.duty;
    for record in suffix {
        if project::charged(record.activity) { duty += project::duration(record); }
        if duty > i128::from(regime.max_tour_duty_ms) {
            return Err(DutyFault::LimitExceeded { clause: Clause::TourDuty, at: record.to,
                used_ms: duty as u64, limit_ms: regime.max_tour_duty_ms });
        }
    }
    let horizon = Horizon { history, suffix, release: time(release), rolling: regime.rolling,
        tour_slack: i128::from(regime.max_tour_duty_ms) - duty };
    let mut rolling_peak_ms = None;
    if let Some(cap) = regime.rolling {
        let (used, at) = horizon.rolling_peak(suffix.len(), 0, cap);
        if used > i128::from(cap.max_duty_ms) {
            return Err(DutyFault::LimitExceeded { clause: Clause::RollingDuty, at: Tick::new(at as i64),
                used_ms: used as u64, limit_ms: cap.max_duty_ms });
        }
        rolling_peak_ms = Some(used as u64);
    }
    let (final_release, release_clauses) = horizon.last_legal(suffix.len(), release);
    let (operating, operating_clauses) = match operating {
        Some(i) => {
            let (tick, clauses) = horizon.last_legal(i + 1, suffix[i].to);
            (Some(tick), clauses)
        }
        None => (None, Vec::new()),
    };
    Ok(EmployeeDeadlines { employee, regime_id: regime.id, regime_version: regime.version,
        operating, final_release, operating_clauses, release_clauses,
        tour_duty_ms: duty as u64, rolling_peak_ms })
}

struct Horizon<'a> {
    history: &'a DutyHistory,
    suffix: &'a [ActivityRecord],
    release: i128,
    rolling: Option<RollingCap>,
    tour_slack: i128,
}

impl Horizon<'_> {
    fn rolling_peak(&self, split: usize, extra: i128, cap: RollingCap) -> (i128, i128) {
        Timeline::new(self.history, self.suffix, split, extra)
            .rolling_peak(time(self.history.through), self.release + extra, cap.window_ms)
    }

    fn last_legal(&self, split: usize, anchor: Tick) -> (Tick, Vec<Clause>) {
        let clock_slack = i128::from(i64::MAX) - self.release;
        let mut upper = clock_slack.min(self.tour_slack);
        let mut clauses = Vec::new();
        if let Some(cap) = self.rolling && cap.max_duty_ms < cap.window_ms {
            let allowed = |extra| self.rolling_peak(split, extra, cap).0 <= i128::from(cap.max_duty_ms);
            // Removing inserted duty contracts every crossing window by the
            // removed counted duration. Its exposure cannot exceed the maximum
            // in the longer timeline, so feasibility is monotone in 'extra'.
            if !allowed(upper) {
                let mut lower = 0;
                while upper - lower > 1 {
                    let mid = lower + (upper - lower) / 2;
                    if allowed(mid) { lower = mid; } else { upper = mid; }
                }
                upper = lower;
            }
            if !allowed(upper + 1) { clauses.push(Clause::RollingDuty); }
        }
        if upper == self.tour_slack { clauses.push(Clause::TourDuty); }
        if upper == clock_slack { clauses.push(Clause::ClockRange); }
        clauses.sort_unstable();
        // The anchor precedes or equals release; clock_slack bounds the shifted tail.
        (Tick::new((time(anchor) + upper) as i64), clauses)
    }
}
