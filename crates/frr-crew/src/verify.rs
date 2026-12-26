//! Independent audit of the facts observed for one synthetic assignment.
//! Reconstructs its tour backwards and integrates rolling-window boundary
//! events. Only the shared factual schema and authored rule data enter here.
use crate::hos::synthetic::*;
use frr_core::{key::EntityKindRegistry, time::Tick};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActualDuty {
    pub start: StartKind,
    pub closed: Vec<ActivityRecord>,
    /// Current activity from the end of the closed journal through the audit cut.
    pub open: Option<ActivityKind>,
    pub through: Tick,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DutyViolation {
    pub clause: Clause,
    /// Earliest cut demonstrably over the limit in this assignment. With missing
    /// history, the actual first violation can precede this witness.
    pub at: Tick,
    /// Counted milliseconds witnessed at this cut; a lower bound with missing history.
    pub used_ms: u64,
    pub limit_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyReport {
    pub employee: EmployeeRef,
    pub regime_id: u32,
    pub regime_version: u32,
    pub through: Tick,
    pub start: Result<(), DutyFault>,
    pub violations: Vec<DutyViolation>,
    /// Clauses with an incomplete basis. An observed lower bound can still prove
    /// an overrun. A missing clause can never certify a clean assignment.
    pub incomplete_history: Vec<Clause>,
}

impl VerifyReport {
    pub fn has_violation(&self) -> bool {
        !self.violations.is_empty()
            || matches!(
                self.start,
                Err(DutyFault::RestRequired { .. } | DutyFault::NoActiveTour)
            )
    }
}

fn is_duty(activity: ActivityKind) -> bool {
    use ActivityKind::*;
    match activity {
        Operating
        | YardOrLocalWork
        | Securement
        | AdministrativeHandover
        | OtherMandatoryService
        | DeadheadToAssignment
        | CarrierContact => true,
        AwaitingRelief
        | AwaitingTransport
        | DeadheadTowardRelease
        | AwaitingAccommodation
        | InterimRelease
        | Rest => false,
    }
}

fn width(from: Tick, to: Tick) -> i128 {
    i128::from(to.get()) - i128::from(from.get())
}

fn continuous(records: &[ActivityRecord], start: Tick) -> Option<Tick> {
    let mut end = start;
    for record in records {
        if record.from != end || record.to <= record.from {
            return None;
        }
        end = record.to;
    }
    Some(end)
}

struct PriorTour {
    duty: i128,
    known: bool,
    active: bool,
    report: Result<(), DutyFault>,
}

fn reconstruct(history: &DutyHistory, minimum: u64, declared: bool) -> PriorTour {
    // Find the most recent unbroken qualifying rest by walking BACK from report.
    // Charge all service since that break, even if earlier records were illegal.
    let duty_start = history
        .records
        .iter()
        .rev()
        .find(|r| r.activity != ActivityKind::Rest)
        .map(|r| r.to);
    let beginning = duty_start.unwrap_or(history.from);
    let required = i128::from(minimum);
    let report =
        if width(beginning, history.through) >= required || (duty_start.is_none() && declared) {
            Ok(())
        } else if duty_start.is_none() {
            Err(DutyFault::HistoryMissing {
                clause: Clause::MinimumRest,
            })
        } else {
            let earliest = i128::from(beginning.get()) + required;
            Err(DutyFault::RestRequired {
                earliest_report: i64::try_from(earliest).ok().map(Tick::new),
            })
        };
    let mut rest = 0;
    let mut duty = 0;
    let mut established = declared;
    for record in history.records.iter().rev() {
        let length = width(record.from, record.to);
        if record.activity == ActivityKind::Rest {
            rest += length;
            if rest >= required {
                established = true;
                break;
            }
        } else {
            rest = 0;
            if is_duty(record.activity) {
                duty += length;
            }
        }
    }
    let active = history
        .records
        .iter()
        .rev()
        .find(|r| r.activity == ActivityKind::Rest || is_duty(r.activity))
        .is_some_and(|r| is_duty(r.activity));
    PriorTour {
        duty,
        known: established,
        active,
        report,
    }
}

fn verify_tour(
    base: i128,
    cut: Tick,
    records: &[ActivityRecord],
    maximum: u64,
) -> Option<DutyViolation> {
    let limit = i128::from(maximum);
    if base > limit {
        return Some(DutyViolation {
            clause: Clause::TourDuty,
            at: cut,
            used_ms: base as u64,
            limit_ms: maximum,
        });
    }
    let mut used = base;
    for record in records {
        if !is_duty(record.activity) {
            continue;
        }
        let next = used + width(record.from, record.to);
        if next > limit {
            let first = i128::from(record.from.get()) + limit - used + 1;
            return Some(DutyViolation {
                clause: Clause::TourDuty,
                at: Tick::new(first as i64),
                used_ms: maximum + 1,
                limit_ms: maximum,
            });
        }
        used = next;
    }
    None
}

fn verify_rolling(
    history: &[ActivityRecord],
    cut: Tick,
    actual: &[ActivityRecord],
    through: Tick,
    cap: RollingCap,
) -> Option<DutyViolation> {
    let start = i128::from(cut.get());
    let end = i128::from(through.get());
    let window = i128::from(cap.window_ms);
    let mut changes = BTreeMap::<i128, i64>::new();
    let mut used = 0i128;
    for record in history.iter().chain(actual).filter(|r| is_duty(r.activity)) {
        let a = i128::from(record.from.get());
        let b = i128::from(record.to.get());
        used += (b.min(start) - a.max(start - window)).max(0);
        // The leading edge begins and stops charging this span; one window
        // later the trailing edge begins and stops subtracting it.
        for (at, delta) in [(a, 1), (b, -1), (a + window, -1), (b + window, 1)] {
            *changes.entry(at).or_default() += delta;
        }
    }
    let limit = i128::from(cap.max_duty_ms);
    let violation = |at, value| DutyViolation {
        clause: Clause::RollingDuty,
        at: Tick::new(at),
        used_ms: value,
        limit_ms: cap.max_duty_ms,
    };
    if used > limit {
        return Some(violation(cut.get(), used as u64));
    }
    changes.entry(end).or_default();
    let mut slope = 0;
    let mut previous = start;
    for (at, delta) in changes {
        if at <= start {
            slope += delta;
            continue;
        }
        if at > end {
            break;
        }
        let next = used + i128::from(slope) * (at - previous);
        if next > limit {
            // With a nonoverlapping person-specific journal, slope can only be +1 here.
            let first = previous + limit - used + 1;
            return Some(violation(first as i64, cap.max_duty_ms + 1));
        }
        used = next;
        previous = at;
        slope += delta;
    }
    None
}

/// Find the first future cut at which continuing the current open activity
/// would prove a violation of a clause not already reported for this assignment.
/// The observed prefix is validated before any early return. Start findings
/// concern that prefix and do not schedule another alarm.
///
/// This is only a wake-up time, not an observed activity or a compliance
/// certificate. The caller must recheck the actual journal at that cut and
/// discard the wake-up if the open activity changed or the employee released.
/// Missing history still permits a future violation proved by the recorded
/// lower bound; `None` never resolves that missing history.
pub fn next_due(
    employee: EmployeeRef,
    history: &DutyHistory,
    actual: &ActualDuty,
    regime: &HosRegime,
) -> Result<Option<Tick>, DutyFault> {
    let observed = verify(employee, history, actual, regime)?;
    if actual.through == Tick::new(i64::MAX)
        || actual.open.is_none_or(|activity| !is_duty(activity))
    {
        return Ok(None);
    }

    // The independent verifier integrates interval boundaries, not individual
    // ticks. Extending a private copy to the clock end therefore finds every
    // representable crossing without changing or committing the actual facts.
    let mut continued = actual.clone();
    continued.through = Tick::new(i64::MAX);
    let forecast = verify(employee, history, &continued, regime)?;
    Ok(forecast
        .violations
        .into_iter()
        .filter(|finding| {
            finding.at > actual.through
                && !observed
                    .violations
                    .iter()
                    .any(|prior| prior.clause == finding.clause)
        })
        .map(|finding| finding.at)
        .min())
}

/// Audit a single report or continuation through a closed or open evaluation
/// cut. Known start/refusal and clause violations appear in the report.
/// Missing clauses preserve positive findings supported by observed activity.
/// Invalid chronology or mismatched identity returns an error.
pub fn verify(
    employee: EmployeeRef,
    history: &DutyHistory,
    actual: &ActualDuty,
    regime: &HosRegime,
) -> Result<VerifyReport, DutyFault> {
    let valid_id = EntityKindRegistry::built_in()
        .ok()
        .and_then(|r| r.record(employee.kind().code()))
        .is_some_and(|r| r.name == "Employee");
    if employee != history.employee || !valid_id {
        return Err(DutyFault::WrongEmployee);
    }
    if regime.minimum_rest_ms == 0
        || regime.max_tour_duty_ms == 0
        || regime
            .rolling
            .is_some_and(|c| c.max_duty_ms == 0 || c.max_duty_ms > c.window_ms)
    {
        return Err(DutyFault::InvalidRegime);
    }
    let missing = history.basis == HistoryBasis::Missing;
    let undocumented = missing && history.records.is_empty() && history.from <= history.through;
    if !undocumented && continuous(&history.records, history.from) != Some(history.through) {
        return Err(DutyFault::InvalidHistory);
    }
    let declared = match history.basis {
        HistoryBasis::Missing | HistoryBasis::Observed => false,
        HistoryBasis::DeclaredRested { scenario } if scenario == regime.scenario => true,
        HistoryBasis::DeclaredRested { .. } => return Err(DutyFault::WrongScenario),
    };
    let end = continuous(&actual.closed, history.through).ok_or(DutyFault::InvalidProposal)?;
    if end > actual.through || (actual.open.is_none() && end != actual.through) {
        return Err(DutyFault::InvalidProposal);
    }
    let mut records = actual.closed.clone();
    if end < actual.through
        && let Some(activity) = actual.open
    {
        records.push(ActivityRecord {
            from: end,
            to: actual.through,
            activity,
        });
    }
    // One assignment ends at final release. Start later service with a new
    // audit cut so the next report has its own preceding rest determination.
    if records.iter().any(|r| r.activity == ActivityKind::Rest) {
        return Err(DutyFault::InvalidProposal);
    }
    let prior = if missing {
        PriorTour {
            duty: 0,
            known: false,
            active: false,
            report: Err(DutyFault::HistoryMissing {
                clause: Clause::MinimumRest,
            }),
        }
    } else {
        reconstruct(history, regime.minimum_rest_ms, declared)
    };
    let start = match actual.start {
        StartKind::Report => prior.report,
        StartKind::Continue if !prior.known => Err(DutyFault::HistoryMissing {
            clause: Clause::TourDuty,
        }),
        StartKind::Continue if !prior.active => Err(DutyFault::NoActiveTour),
        StartKind::Continue => Ok(()),
    };
    let mut incomplete_history = Vec::new();
    if let Err(DutyFault::HistoryMissing { clause }) = start {
        incomplete_history.push(clause);
    }
    if !prior.known {
        incomplete_history.push(Clause::TourDuty);
    }
    let mut violations = Vec::new();
    // When the incoming tour is unknown, duty is a witnessed lower bound. A
    // violation on that lower bound is proof even though a clean margin is unavailable.
    if let Some(v) = verify_tour(
        prior.duty,
        history.through,
        &records,
        regime.max_tour_duty_ms,
    ) {
        violations.push(v);
    }
    if let Some(cap) = regime.rolling {
        if missing
            || (!declared && width(history.from, history.through) < i128::from(cap.window_ms))
        {
            incomplete_history.push(Clause::RollingDuty);
        }
        let prefix = if missing {
            &[][..]
        } else {
            history.records.as_slice()
        };
        if let Some(v) = verify_rolling(prefix, history.through, &records, actual.through, cap) {
            violations.push(v);
        }
    }
    incomplete_history.sort_unstable();
    incomplete_history.dedup();
    Ok(VerifyReport {
        employee,
        regime_id: regime.id,
        regime_version: regime.version,
        through: actual.through,
        start,
        violations,
        incomplete_history,
    })
}
