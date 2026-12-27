#![cfg(test)]
//! Small synthetic profiles with explicit reports and calendar support.
//! No external Rule Book facts are assumed by these tests.
use super::*;
use frr_core::{
    Digest,
    key::{EntityKindRegistry, Phase},
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        UtcMillis, ZoneRules, ZoneRulesId,
    },
};

pub(super) const H: i64 = 3_600_000;
pub(super) const M: i64 = 60_000;
pub(super) const A1: ClauseId = ClauseId(1);
pub(super) const A2: ClauseId = ClauseId(2);
pub(super) const A3: ClauseId = ClauseId(3);
pub(super) const C4: ClauseId = ClauseId(7);
pub(super) const D: ClauseId = ClauseId(8);
pub(super) const HOME: TerminalId = TerminalId(4);
pub(super) fn t(ms: i64) -> Tick {
    Tick::new(ms)
}
pub(super) fn digest() -> Digest {
    Digest::hash(b"authored crew duty proposal")
}
pub(super) fn key(kind: u8, serial: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(kind).unwrap(),
        serial,
    )
    .unwrap()
}
pub(super) fn person(n: u64) -> EmployeeRef {
    key(8, n)
}
pub(super) fn at() -> EventKey {
    EventKey {
        t: t(0),
        round: 0,
        phase: Phase::Movement,
        target: key(2, 5),
        origin: key(1, 3),
        oseq: 1,
    }
}
pub(super) fn work(person: EmployeeRef, from: i64, to: i64) -> ActivityRecord {
    ActivityRecord {
        employee: person,
        activity: ActivityKind::Operating { train: at().target },
        from: t(from),
        to: t(to),
        carrier: RailroadId::new_checked(3),
        tour: TourId(2),
        job: None,
        jurisdiction: Jurisdiction::Us,
        location: LocRef::Terminal(HOME),
        release: None,
        cause: None,
    }
}
pub(super) fn rest(p: EmployeeRef, from: i64, to: i64) -> ActivityRecord {
    ActivityRecord {
        activity: ActivityKind::Rest {
            at: HOME,
            accommodation: true,
        },
        ..work(p, from, to)
    }
}
pub(super) fn secure(p: EmployeeRef, from: i64, to: i64) -> ActivityRecord {
    ActivityRecord {
        activity: ActivityKind::Securement { train: at().target },
        ..work(p, from, to)
    }
}
pub(super) fn away(p: EmployeeRef, from: i64, to: i64) -> ActivityRecord {
    ActivityRecord {
        activity: ActivityKind::Deadhead {
            to: HOME,
            purpose: TransportPurpose::TowardFinalRelease,
        },
        ..work(p, from, to)
    }
}
pub(super) fn released(row: ActivityRecord) -> ActivityRecord {
    ActivityRecord {
        release: Some(ReleaseKind::Final),
        ..row
    }
}
pub(super) fn view(closed: &[ActivityRecord]) -> ActivityJournalView<'_> {
    ActivityJournalView {
        employee: closed[0].employee,
        closed,
        open: None,
        contacts: &[],
        through: at(),
    }
}
pub(super) fn worked(p: EmployeeRef, duty: i64) -> [ActivityRecord; 2] {
    [rest(p, -10 * H - duty, -duty), work(p, -duty, 0)]
}
pub(super) fn proposal(rows: &[ActivityRecord]) -> DutyProposal {
    DutyProposal {
        at: at(),
        suffix: rows.to_vec(),
    }
}
pub(super) fn rule(id: ClauseId, rule: HosRule) -> HosClause {
    HosClause {
        id,
        rule,
        rows: vec![LawVersionId::new_checked(100 + id.0)],
        status: RuleStatus::Hypothesis,
    }
}
pub(super) fn regime() -> HosRegime {
    HosRegime {
        id: RegimeId("synthetic crew guard".into()),
        version: 1,
        scope: RegimeScope::Synthetic {
            shaped_on: Some(Jurisdiction::Us),
            variant: ScenarioVariantRef(digest()),
        },
        clauses: vec![rule(A2, HosRule::MaxConsecutiveOnDuty { limit: t(12 * H) })],
        calendar: CalendarRule::default(),
    }
}
pub(super) fn with_rest() -> HosRegime {
    let mut r = regime();
    r.clauses
        .push(rule(A3, HosRule::MinOffDutyInPrior24h { min: t(10 * H) }));
    r
}
pub(super) fn plain(
    prefix: &[ActivityRecord],
    suffix: &[ActivityRecord],
    r: &HosRegime,
) -> EmployeeDeadlines {
    deadline(
        &[view(prefix)],
        &proposal(suffix),
        r,
        &[],
        &Variants::default(),
    )
    .per_employee
    .remove(0)
}
pub(super) fn seed(from: Tick, bounds: &[(ClauseId, Tick)]) -> DutyHistory {
    DutyHistory::evidenced(CrewPlanRef(digest()), from, bounds.to_vec()).unwrap()
}
pub(super) fn evidence(p: EmployeeRef, h: &DutyHistory) -> Evidence<'_> {
    Evidence {
        employee: p,
        history: h,
        declared: None,
        commitments: &[],
        facts: Context {
            home: Some(HOME),
            ..Context::default()
        },
    }
}

pub(super) struct Clock {
    pub local: OperatingCalendar,
    pub zone: PinnedZoneRules,
    pub zero: UtcMillis,
}
impl Clock {
    pub(super) fn new() -> Self {
        let id = ZoneRulesId::new("Scenario/Home").unwrap();
        let midnight = |year, month, day| {
            CivilDate::new(year, month, day)
                .unwrap()
                .start_of_day()
                .unwrap()
        };
        let zone = ZoneRules::new(
            id.clone(),
            midnight(2024, 1, 1),
            midnight(2030, 1, 1),
            0,
            vec![],
        )
        .unwrap();
        let zone = PinnedZoneRules::new(digest(), vec![zone]).unwrap();
        let local = OperatingCalendar::new(
            id,
            zone.revision(),
            LocalTime::new(0, 0, 0, 0).unwrap(),
            LocalResolution::EarlierOccurrence,
        );
        Self {
            local,
            zone,
            zero: midnight(2026, 1, 10),
        }
    }
    pub(super) fn calendar(&self) -> crate::project::Calendar<'_> {
        crate::project::Calendar {
            epoch: ScenarioEpoch::new(self.zero, self.local.digest()),
            local: &self.local,
            rules: &self.zone,
        }
    }
    pub(super) fn monthly(&self) -> HosRegime {
        let mut r = regime();
        r.calendar.zone = CalendarZone::Fixed(TzRef(self.local.digest()));
        r.clauses.push(rule(
            A1,
            HosRule::MonthlyCap {
                cap: t(276 * H),
                counts: CountSet {
                    on_duty: true,
                    limbo: true,
                    other_mandatory: true,
                    scope: CountScope::PerEmployeeCarrier,
                },
            },
        ));
        r
    }
}

pub(super) fn pair() -> (Vec<ActivityRecord>, Vec<ActivityRecord>, DutyProposal) {
    let (a, b) = (person(5), person(2));
    let work = proposal(&[released(work(b, 0, H)), released(work(a, 0, H))]);
    (worked(a, 4 * H).to_vec(), worked(b, 11 * H).to_vec(), work)
}
pub(super) fn result_pair() -> DutyDeadlines {
    let (a, b, proposal) = pair();
    deadline(
        &[view(&a), view(&b)],
        &proposal,
        &regime(),
        &[],
        &Variants::default(),
    )
}

pub(super) fn with_tail() -> Assessment {
    let p = person(4);
    let clock = Clock::new();
    let journal = worked(p, 11 * H);
    let planned = proposal(&[
        work(p, 0, 30 * M),
        secure(p, 30 * M, 50 * M),
        released(away(p, 50 * M, 170 * M)),
    ]);
    let h = seed(journal[0].from, &[(A1, t(0)), (A2, t(0))]);
    let mut input = evidence(p, &h);
    input.facts.calendar = Some(clock.calendar());
    assess(
        &[view(&journal)],
        &planned,
        &clock.monthly(),
        &[],
        &Variants::default(),
        &[input],
    )
    .unwrap()
}
