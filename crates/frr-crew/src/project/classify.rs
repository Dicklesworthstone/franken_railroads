//! Convert each closed fact once. Neither the tour id nor a caller's
//! exception declaration is evidence for an off-duty credit.
use super::{Calendar, Discretion, ProjectionError, time};
use crate::hos::*;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Territory {
    /// Includes foreign service, in particular Canadian service under the
    /// conservative US interpretation.
    #[default]
    All,
    Only(Jurisdiction),
}

impl Territory {
    pub(super) fn admits(self, row: &ActivityRecord) -> bool {
        self == Self::All || self == Self::Only(row.jurisdiction)
    }
}

/// Resolved facts from the committed exogenous prefix, independent of
/// the declaration requesting relief. A clearance is bound to this cause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cause {
    pub source: ExoEventId,
    pub reference: CauseRef,
    pub kind: ExceptionKind,
    pub prevented_advance: bool,
    pub unforeseeable: bool,
    pub cleared: Option<ExoEventId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facilities {
    pub location: LocRef,
    pub from: Tick,
    pub to: Tick,
    pub food: bool,
    pub lodging: bool,
}

#[derive(Default, Clone, Copy)]
pub struct Context<'a> {
    pub home: Option<TerminalId>,
    pub designated: &'a [TerminalId],
    pub facilities: &'a [Facilities],
    pub through: Option<EventKey>,
    pub committed: &'a [Cause],
    pub exceptions: &'a [(HosExceptionId, HosException)],
    pub roles: Option<CrewRoleSet>,
    pub calendar: Option<Calendar<'a>>,
    pub territory: Territory,
    /// Separate opening balances for other carriers in the same journal.
    pub carrier_history: &'a [(RailroadId, DutyHistory)],
    pub discretion: &'a [Discretion],
}

pub(super) fn train(row: &ActivityRecord) -> Option<EntityKey> {
    match row.activity {
        ActivityKind::Operating { train }
        | ActivityKind::Securement { train }
        | ActivityKind::AwaitingRelief { train } => Some(train),
        _ => None,
    }
}

pub(super) struct Cover {
    pub from: i128,
    pub to: i128,
    pub id: HosExceptionId,
    pub cause: Cause,
}

impl Context<'_> {
    pub(super) fn covers(&self, row: &ActivityRecord, assigned: Option<EntityKey>) -> Vec<Cover> {
        let (Some(reference), Some(cut)) = (row.cause, self.through) else {
            return Vec::new();
        };
        let mut spans = Vec::new();
        for (id, rule) in self.exceptions {
            let Some(event) = self.committed.iter().find(|e| {
                e.source == rule.source
                    && e.reference == reference
                    && e.kind == rule.kind
                    && e.source.key() <= cut
            }) else {
                continue;
            };
            let selected = match &rule.crews {
                CrewSelector::Employees(v) => v.contains(&row.employee),
                CrewSelector::CrewOf { train } => Some(*train) == assigned,
            };
            if !selected || rule.ended_by.is_some_and(|key| Some(key) != event.cleared) {
                continue;
            }
            let from = rule.window.0.max(event.source.key().t);
            let mut to = rule.window.1;
            if let Some(end) = event.cleared {
                if end.key() > cut || end.key() <= event.source.key() {
                    continue;
                }
                to = to.min(end.key().t);
            }
            if from < to {
                spans.push(Cover {
                    from: time(from),
                    to: time(to),
                    id: *id,
                    cause: *event,
                });
            }
        }
        spans.sort_by_key(|s| (s.from, s.to, s.id));
        spans
    }

    /// Supply only the cited, selected events in this journal, with the
    /// same cut and early termination as the counters. Declarations alone
    /// never become deadline witnesses.
    pub(crate) fn witnesses(&self, rows: &[ActivityRecord]) -> BTreeSet<EventKey> {
        let mut assigned = None;
        let mut keys = BTreeSet::new();
        for row in rows {
            if let Some(t) = train(row) {
                assigned = Some(t);
            }
            for span in self.covers(row, assigned) {
                if span.from < time(row.to) && span.to > time(row.from) {
                    keys.insert(span.cause.source.key());
                    if let Some(end) = span.cause.cleared {
                        keys.insert(end.key());
                    }
                }
            }
            if row.release == Some(ReleaseKind::Final) {
                assigned = None;
            }
        }
        keys
    }

    fn validate(&self) -> Result<(), ProjectionError> {
        let mut ids = BTreeSet::new();
        let mut keys = BTreeSet::new();
        if self.exceptions.iter().any(|(id, _)| !ids.insert(*id))
            || self.committed.iter().any(|e| !keys.insert(e.source))
        {
            return Err(ProjectionError::AmbiguousEvidence);
        }
        Ok(())
    }
}

/// The inputs here are closed intervals from one validated journal. For
/// external inputs or additional terminal and cause evidence use try_project.
/// Without supplied evidence no exceptional or designated rest is assumed.
///
/// # Panics
/// On a malformed or empty journal, or a regime outside this projection.
pub fn project(journal: &[ActivityRecord], regime: &HosRegime) -> DutyLog {
    try_project(journal, regime, &Context::default())
        .expect("project requires a validated nonempty employee journal and regime")
}

fn check_regime(regime: &HosRegime) -> Result<(), ProjectionError> {
    if matches!(
        regime.scope,
        RegimeScope::Law(Jurisdiction::Ca | Jurisdiction::Mx)
    ) {
        return Err(ProjectionError::UnsupportedRegime);
    }
    let mut seen = BTreeSet::new();
    let mut unique = BTreeSet::new();
    for clause in &regime.clauses {
        use HosRule::*;
        let (tag, valid) = match &clause.rule {
            MaxConsecutiveOnDuty { limit } => (1, *limit > Tick::ZERO),
            MinOffDutyInPrior24h { min } => (2, *min > Tick::ZERO && time(*min) <= super::DAY),
            ConsecutiveDays {
                days,
                rest,
                seventh_day,
                ..
            } => (
                3,
                *days > 0 && *rest > Tick::ZERO && seventh_day.is_none_or(|d| d.rest > Tick::ZERO),
            ),
            ExcessRest { threshold } => (4, *threshold > Tick::ZERO),
            InterimRest { designated_min, .. } => (5, *designated_min > Tick::ZERO),
            LimboMonthlyCap { cap, .. } => (6, *cap > Tick::ZERO),
            EmergencyExtension { extra, per, .. } => (7, *extra > Tick::ZERO && *extra <= *per),
            RollingCap { cap, window, .. } => (
                0,
                *cap > Tick::ZERO
                    && match window {
                        WindowBasis::ElapsedTicks(w) => *w > Tick::ZERO,
                        WindowBasis::AnchoredDays {
                            prior_days,
                            include_current_duty,
                            ..
                        } => *prior_days > 0 || *include_current_duty,
                    },
            ),
            MonthlyCap { cap, .. } => (0, *cap > Tick::ZERO),
            _ => (0, true),
        };
        if !valid || !seen.insert(clause.id) {
            return Err(ProjectionError::InvalidClause(clause.id));
        }
        if tag != 0 && !unique.insert(tag) {
            return Err(ProjectionError::AmbiguousRule);
        }
    }
    Ok(())
}

fn interim(
    row: &ActivityRecord,
    end: Tick,
    regime: &HosRegime,
    facts: &Context<'_>,
    assigned: Option<EntityKey>,
) -> DutyClass {
    let counted = DutyClass::OnDuty(OnDutyKind::InterimRestCounted);
    let Some((minimum, away_counts, exceptions)) =
        regime.clauses.iter().find_map(|c| match &c.rule {
            HosRule::InterimRest {
                designated_min,
                away_counts_on_duty,
                qualifying,
            } => Some((*designated_min, *away_counts_on_duty, qualifying)),
            _ => None,
        })
    else {
        return counted;
    };
    if time(end) - time(row.from) < time(minimum) {
        return counted;
    }
    if !away_counts
        || matches!(row.location, LocRef::Terminal(at) if facts.designated.contains(&at))
    {
        return DutyClass::InterimRest { qualifying: None };
    }
    if !facts.facilities.iter().any(|f| {
        f.location == row.location && f.from <= row.from && f.to >= end && f.food && f.lodging
    }) {
        return counted;
    }
    let qualifying = facts.covers(row, assigned).into_iter().find(|s| {
        use ExceptionKind::*;
        s.from <= time(row.from)
            && time(end) <= s.to
            && s.cause.prevented_advance
            && exceptions.contains(&s.cause.kind)
            && match s.cause.kind {
                TrackObstruction | Casualty | ActOfGod => true,
                Derailment | MajorEquipmentFailure => s.cause.unforeseeable,
                _ => false,
            }
    });
    qualifying.map_or(counted, |s| DutyClass::InterimRest {
        qualifying: Some(s.id),
    })
}

fn class(row: &ActivityRecord, home: Option<TerminalId>) -> DutyClass {
    use ActivityKind::*;
    use DutyClass::{Limbo, OffDuty, OnDuty};
    match row.activity {
        Securement { .. } => {
            #[cfg(all(test, feature = "mut-crew-securement-as-limbo"))]
            {
                eprintln!("MUTANT_ACTIVATED: mut-crew-securement-as-limbo");
                Limbo(LimboKind::AwaitingDeadhead)
            }
            #[cfg(not(all(test, feature = "mut-crew-securement-as-limbo")))]
            OnDuty(OnDutyKind::Train)
        }
        Operating { .. }
        | YardOrLocalWork { .. }
        | AwaitingRelief { .. }
        | AdministrativeHandover => OnDuty(OnDutyKind::Train),
        Deadhead {
            purpose: TransportPurpose::ToAssignment,
            ..
        } => OnDuty(OnDutyKind::DeadheadTo),
        Deadhead {
            purpose: TransportPurpose::TowardFinalRelease,
            ..
        } => Limbo(LimboKind::DeadheadFrom),
        AwaitingTransport { .. } | AwaitingAccommodation => Limbo(LimboKind::AwaitingDeadhead),
        OtherMandatoryService { .. }
        | Deadhead {
            purpose: TransportPurpose::Other,
            ..
        } => OnDuty(OnDutyKind::OtherService),
        Rest { at, .. } => OffDuty {
            at,
            home: home == Some(at),
        },
        InterimRelease => OnDuty(OnDutyKind::InterimRestCounted),
    }
}

pub fn try_project(
    journal: &[ActivityRecord],
    regime: &HosRegime,
    facts: &Context<'_>,
) -> Result<DutyLog, ProjectionError> {
    let first = journal.first().ok_or(ProjectionError::Empty)?;
    check_regime(regime)?;
    facts.validate()?;
    if frr_core::key::EntityKindRegistry::built_in()
        .ok()
        .and_then(|book| book.record(first.employee.kind().code()))
        .is_none_or(|e| e.name != "Employee")
    {
        return Err(ProjectionError::Employee);
    }
    let mut expected = first.from;
    for (i, row) in journal.iter().enumerate() {
        if row.employee != first.employee {
            return Err(ProjectionError::Employee);
        }
        if row.from != expected || row.to <= row.from {
            return Err(ProjectionError::Interval(i));
        }
        expected = row.to;
    }
    let mut intervals = Vec::with_capacity(journal.len());
    let mut assigned = None;
    let mut at = 0;
    while let Some(row) = journal.get(at) {
        let mut end = at + 1;
        if let Some(key) = train(row) {
            assigned = Some(key);
        }
        let interim_rest = row.activity == ActivityKind::InterimRelease
            || (matches!(row.activity, ActivityKind::Rest { .. })
                && at > 0
                && journal[at - 1].release == Some(ReleaseKind::Interim));
        let class = if interim_rest {
            // Fragmentation by a view cut or border passage does not
            // shorten an uninterrupted rest at the same place.
            while let Some(next) = journal.get(end) {
                if next.tour != row.tour
                    || next.carrier != row.carrier
                    || next.location != row.location
                    || next.cause != row.cause
                    || next.activity != row.activity
                    || journal[end - 1].release == Some(ReleaseKind::Final)
                {
                    break;
                }
                end += 1;
            }
            interim(row, journal[end - 1].to, regime, facts, assigned)
        } else {
            class(row, facts.home)
        };
        for record in &journal[at..end] {
            intervals.push(DutyInterval {
                employee: record.employee,
                class,
                from: record.from,
                to: record.to,
                train: train(record),
                cause: record.cause,
            });
            if record.release == Some(ReleaseKind::Final)
                || matches!(class, DutyClass::OffDuty { .. })
            {
                assigned = None;
            }
        }
        at = end;
    }
    DutyLog::new(first.employee, intervals).map_err(|_| ProjectionError::Employee)
}
