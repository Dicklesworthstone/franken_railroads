//! Counters for the forward guard, with identities kept on every monthly
//! charge. The statutory result and a discretionary finding are separate.
use super::{
    Balance, Cause, Context, DeclaredStart, HOUR, Month, Opening, ProjectionError, Timeline,
    TourSummary,
    calendar::Piece,
    classify::{Cover, train},
    rest, rolling, time, try_project,
};
use crate::hos::*;

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Account {
    Carrier(RailroadId),
    AllCarriers,
}

pub(super) fn account(scope: CountScope, carrier: RailroadId) -> Account {
    match scope {
        CountScope::PerEmployeeAllCarriers => Account::AllCarriers,
        CountScope::PerEmployeeCarrier => Account::Carrier(carrier),
    }
}

fn monthly_account(scope: CountScope, carrier: RailroadId) -> Account {
    #[cfg(all(test, feature = "mut-crew-per-employee-counter"))]
    if scope == CountScope::PerEmployeeCarrier {
        eprintln!("MUTANT_ACTIVATED: mut-crew-per-employee-counter");
        return Account::AllCarriers;
    }
    account(scope, carrier)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct MonthKey {
    pub employee: EmployeeRef,
    pub account: Account,
    pub month: Month,
    pub clause: ClauseId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Monthly {
    pub charged_ms: i128,
    pub excused_ms: i128,
    pub balance: Balance,
    pub cap: Tick,
    pub first_excess: Option<Tick>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Discretion {
    SectionVc1(EvidenceRef),
    SectionVc2(EvidenceRef),
    SectionVc4(EvidenceRef),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Projection {
    pub log: DutyLog,
    pub opening: Opening,
    pub territory: super::Territory,
    pub limbo: Option<LimboCount>,
    pub tours: Vec<TourSummary>,
    pub monthly: BTreeMap<MonthKey, Monthly>,
    pub rolling: Vec<super::Rolling>,
    pub discretion: Vec<Discretion>,
}

pub(super) fn included(counts: CountSet, class: DutyClass) -> bool {
    match class {
        DutyClass::OnDuty(OnDutyKind::OtherService) => counts.other_mandatory,
        DutyClass::OnDuty(_) => counts.on_duty,
        DutyClass::Limbo(_) => counts.limbo,
        _ => false,
    }
}

pub(super) fn seed(opening: &Opening, clause: ClauseId, account: Account) -> Balance {
    match account {
        Account::Carrier(c) if c != opening.carrier => opening
            .others
            .get(&c)
            .and_then(|b| b.get(&clause))
            .copied()
            .unwrap_or(Balance::Unsupported),
        _ => opening.get(clause),
    }
}

/// Intersect a sorted cover with a half-open span. Overlapping exceptions
/// cannot excuse the same millisecond twice.
fn covered(
    spans: &[Cover],
    start: i128,
    end: i128,
    accept: impl Fn(Cause) -> bool,
) -> Vec<(i128, i128)> {
    let mut start = start;
    let mut pieces = Vec::new();
    for span in spans {
        if !accept(span.cause) {
            continue;
        }
        let a = start.max(span.from);
        let b = end.min(span.to);
        if a < b {
            pieces.push((a, b));
            start = b;
        }
    }
    pieces
}

fn c2(event: Cause) -> bool {
    use ExceptionKind::*;
    match event.kind {
        Casualty | Accident | ActOfGod | Derailment => true,
        MajorEquipmentFailure => event.prevented_advance,
        UnknownUnforeseeable => event.unforeseeable,
        _ => false,
    }
}

fn historical_cap(scope: RegimeScope, date: frr_core::time::CivilDate, cap: Tick) -> Tick {
    let us = matches!(
        scope,
        RegimeScope::Law(Jurisdiction::Us)
            | RegimeScope::Synthetic {
                shaped_on: Some(Jurisdiction::Us),
                ..
            }
    );
    if us && (date.year(), date.month(), date.day()) < (2009, 10, 16) && time(cap) == 30 * HOUR {
        Tick::new(40 * 3_600_000)
    } else {
        cap
    }
}

impl Monthly {
    fn record(&mut self, from: i128, to: i128) -> Result<(), ProjectionError> {
        let delta = to - from;
        if let Balance::Known(used) = self.balance
            && self.first_excess.is_none()
            && used + delta > time(self.cap)
        {
            let tick = from + (time(self.cap) - used).max(0);
            self.first_excess = Some(Tick::new(
                i64::try_from(tick).map_err(|_| ProjectionError::Calendar)?,
            ));
        }
        self.charged_ms += delta;
        self.balance = self.balance.charge(delta);
        Ok(())
    }
}

struct Charges<'a> {
    record: &'a ActivityRecord,
    class: DutyClass,
    elapsed: i128,
    duty: i128,
    spans: &'a [Cover],
    admitted: bool,
}

impl Charges<'_> {
    fn post_limit(&self, counts: LimboCount) -> i128 {
        match counts {
            LimboCount::FraTourElapsed12h => {
                time(self.record.from) + (12 * HOUR - self.elapsed).max(0)
            }
            LimboCount::LiteralOnDuty12h if self.duty < 12 * HOUR => time(self.record.to),
            LimboCount::LiteralOnDuty12h => time(self.record.from),
        }
    }

    fn month(
        &self,
        piece: &Piece,
        regime: &HosRegime,
        opening: &Opening,
        first: Month,
        monthly: &mut BTreeMap<MonthKey, Monthly>,
    ) -> Result<(), ProjectionError> {
        for c in &regime.clauses {
            let (account, cap, charge, start, excuses) = match &c.rule {
                HosRule::MonthlyCap { cap, counts } => (
                    monthly_account(counts.scope, self.record.carrier),
                    *cap,
                    included(*counts, self.class),
                    piece.from,
                    None,
                ),
                HosRule::LimboMonthlyCap {
                    cap,
                    counts,
                    exceptions,
                } => (
                    Account::Carrier(self.record.carrier),
                    historical_cap(regime.scope, piece.date, *cap),
                    matches!(self.class, DutyClass::Limbo(_)),
                    piece.from.max(self.post_limit(*counts)),
                    Some(exceptions),
                ),
                _ => continue,
            };
            let key = MonthKey {
                employee: self.record.employee,
                account,
                month: piece.month,
                clause: c.id,
            };
            let entry = monthly.entry(key).or_insert_with(|| {
                let initial = seed(opening, c.id, account);
                let balance = if piece.month == first || initial == Balance::Unsupported {
                    initial
                } else {
                    // This contiguous employee journal covers the rollover.
                    Balance::Known(0)
                };
                Monthly {
                    charged_ms: 0,
                    excused_ms: 0,
                    balance,
                    cap,
                    first_excess: None,
                }
            });
            entry.cap = cap;
            if entry.first_excess.is_none() && entry.balance.within(cap) == Some(false) {
                entry.first_excess = Some(Tick::new(
                    i64::try_from(piece.from).map_err(|_| ProjectionError::Calendar)?,
                ));
            }
            if !self.admitted || !charge || start >= piece.to {
                continue;
            }
            let mut cursor = start;
            if let Some(exceptions) = excuses {
                for (a, b) in covered(self.spans, start, piece.to, |cause| {
                    c2(cause) && exceptions.contains(&cause.kind)
                }) {
                    if a > cursor {
                        entry.record(cursor, a)?;
                    }
                    entry.excused_ms += b - a;
                    cursor = b;
                }
            }
            if cursor < piece.to {
                entry.record(cursor, piece.to)?;
            }
        }
        Ok(())
    }
}

struct Extension {
    limit: (ClauseId, i128),
    relief: Option<(ClauseId, i128, i128)>,
    credited: Timeline,
    incomplete_tour: Option<usize>,
}

impl Extension {
    fn new(r: &HosRegime, roles: Option<CrewRoleSet>) -> Option<Self> {
        let mut limit = None;
        let mut relief = None;
        for c in &r.clauses {
            match c.rule {
                HosRule::MaxConsecutiveOnDuty { limit: t } => limit = Some((c.id, time(t))),
                HosRule::EmergencyExtension {
                    extra,
                    per,
                    applies_to,
                } if roles.is_some_and(|held| held.0 & applies_to.0 != 0) => {
                    relief = Some((c.id, time(extra), time(per)));
                }
                _ => {}
            }
        }
        Some(Self {
            limit: limit?,
            relief,
            credited: Timeline(Vec::new()),
            incomplete_tour: None,
        })
    }

    fn record(&mut self, charge: &Charges<'_>, tour: &mut TourSummary, opening: &Opening) {
        let prior = if tour.rows.start == 0 {
            opening.get(self.limit.0)
        } else {
            Balance::Known(0)
        };
        let Balance::Known(carried) = prior else {
            tour.on_duty_allowed = None;
            return;
        };
        let left = (self.limit.1 - carried - charge.duty).max(0);
        let from = time(charge.record.from) + left;
        let to = time(charge.record.to);
        if from >= to {
            tour.on_duty_allowed = Some(true);
            return;
        }
        let Some((id, cap, per)) = self.relief else {
            tour.uncovered_ms += to - from;
            tour.on_duty_allowed = Some(false);
            return;
        };
        let mut uncovered = to - from;
        for (a, b) in covered(charge.spans, from, to, |cause| {
            cause.kind == ExceptionKind::WreckOrReliefTrain
        }) {
            uncovered -= b - a;
            tour.emergency_ms += b - a;
            self.credited.push(a, b);
            // Exposure can only rise within the covered spans. A prior
            // bound is retained until the entire prefix leaves the window.
            let window = self.credited.integral(b) - self.credited.integral(b - per);
            tour.peak_extension_ms = tour.peak_extension_ms.max(window);
            let expiry = time(opening.through) + per;
            if a < expiry {
                match opening.get(id) {
                    Balance::Known(n) => {
                        let before = b.min(expiry);
                        let past =
                            self.credited.integral(before) - self.credited.integral(before - per);
                        tour.peak_extension_ms = tour.peak_extension_ms.max(n + past);
                    }
                    Balance::Unsupported => self.incomplete_tour = Some(tour.rows.start),
                }
            }
        }
        tour.uncovered_ms += uncovered;
        tour.on_duty_allowed = if tour.uncovered_ms > 0 || tour.peak_extension_ms > cap {
            Some(false)
        } else if self.incomplete_tour == Some(tour.rows.start) {
            // A later fragment cannot prove an earlier unknown allowance.
            None
        } else {
            Some(true)
        };
    }
}

/// Fold a validated employee journal under one supplied rule version.
/// A hypothesis can be evaluated but this does not certify that a version
/// is operative. Caller-side Rule Book resolution stays separate.
pub fn evaluate(
    journal: &[ActivityRecord],
    regime: &HosRegime,
    facts: &Context<'_>,
    history: &DutyHistory,
    declared: Option<&DeclaredStart>,
) -> Result<Projection, ProjectionError> {
    evaluate_prefix(journal, regime, facts, Some(history), declared)
}

/// A journal-only call has no carried balances. Independent observations
/// can still prove, for example, the full duration of a tour following a
/// recorded off-duty interval. No history record is fabricated for it.
pub(crate) fn evaluate_prefix(
    journal: &[ActivityRecord],
    regime: &HosRegime,
    facts: &Context<'_>,
    history: Option<&DutyHistory>,
    declared: Option<&DeclaredStart>,
) -> Result<Projection, ProjectionError> {
    let log = try_project(journal, regime, facts)?;
    let first = journal.first().ok_or(ProjectionError::Empty)?;
    let mut opening = match history {
        Some(history) => Opening::resolve(
            first.employee,
            first.carrier,
            first.from,
            regime,
            history,
            declared,
        )?,
        None => Opening::unseeded(first.carrier, first.from, regime),
    };
    for (carrier, history) in facts.carrier_history {
        opening.add_carrier(Opening::resolve(
            first.employee,
            *carrier,
            first.from,
            regime,
            history,
            None,
        )?)?;
    }
    let mut tours = rest::tours(journal, &log, regime, facts, &opening)?;
    let mut monthly = BTreeMap::new();
    let mut first_month = None;
    let mut guard = Extension::new(regime, facts.roles);
    let limbo = regime.clauses.iter().find_map(|c| match c.rule {
        HosRule::LimboMonthlyCap { counts, .. } => Some(counts),
        _ => None,
    });
    let monthly_rule = limbo.is_some()
        || regime
            .clauses
            .iter()
            .any(|c| matches!(c.rule, HosRule::MonthlyCap { .. }));
    let calendar = if monthly_rule {
        let cal = facts.calendar.ok_or(ProjectionError::Calendar)?;
        cal.check(regime)?;
        Some(cal)
    } else {
        None
    };
    let mut assigned = None;
    let mut elapsed = 0;
    let mut duty = 0;
    let mut iter = tours.iter_mut().peekable();
    for (i, record) in journal.iter().enumerate() {
        let class = log.intervals[i].class;
        if let Some(t) = train(record) {
            assigned = Some(t);
        }
        let spans = facts.covers(record, assigned);
        let admitted = facts.territory.admits(record);
        let charge = Charges {
            record,
            class,
            elapsed,
            duty,
            spans: &spans,
            admitted,
        };
        if let Some(cal) = calendar {
            for piece in cal.pieces(record.from, record.to)? {
                let month = *first_month.get_or_insert(piece.month);
                charge.month(&piece, regime, &opening, month, &mut monthly)?;
            }
        }
        if let Some(tour) = iter.peek_mut()
            && tour.rows.contains(&i)
        {
            if admitted {
                let dt = time(record.to) - time(record.from);
                match class {
                    DutyClass::OnDuty(_) => {
                        if let Some(guard) = guard.as_mut() {
                            guard.record(&charge, tour, &opening);
                        }
                        duty += dt;
                        elapsed += dt;
                    }
                    DutyClass::Limbo(_) => elapsed += dt,
                    _ => {}
                }
            }
            if i + 1 == tour.rows.end {
                elapsed = 0;
                duty = 0;
                assigned = None;
                iter.next();
            }
        }
    }
    let rolling = rolling::counters(journal, &log, regime, facts, &opening, &tours)?;
    Ok(Projection {
        log,
        opening,
        territory: facts.territory,
        limbo,
        tours,
        monthly,
        rolling,
        discretion: facts.discretion.to_vec(),
    })
}
