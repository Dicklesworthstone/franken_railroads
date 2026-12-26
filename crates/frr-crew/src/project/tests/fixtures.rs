#![cfg(test)]
//! Authored scenarios only. The local calendar, role, limits, cause and
//! facilities are test inputs and carry no operative Rule Book claim.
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
pub(super) const HOME: TerminalId = TerminalId(8);
pub(super) const AWAY: TerminalId = TerminalId(9);
pub(super) const A1: ClauseId = ClauseId(1);
pub(super) const A2: ClauseId = ClauseId(2);
pub(super) const A3: ClauseId = ClauseId(3);
pub(super) const A4: ClauseId = ClauseId(4);
pub(super) const C1: ClauseId = ClauseId(6);
pub(super) const C4: ClauseId = ClauseId(7);
pub(super) const EMERGENCY: ClauseId = ClauseId(8);

pub(super) fn t(ms: i64) -> Tick {
    Tick::new(ms)
}
pub(super) fn key(kind: u8, serial: u64) -> EntityKey {
    let code = EntityKindRegistry::built_in().unwrap().kind(kind).unwrap();
    EntityKey::new_checked(code, serial).unwrap()
}
pub(super) fn carrier(id: u32) -> RailroadId {
    RailroadId::new_checked(id)
}
pub(super) fn train_key() -> EntityKey {
    key(2, 17)
}
pub(super) fn scenario() -> ScenarioVariantRef {
    ScenarioVariantRef(Digest::hash(b"synthetic HOS"))
}

pub(super) fn event(ms: i64) -> EventKey {
    EventKey {
        t: t(ms),
        round: 0,
        phase: Phase::Exogenous,
        target: key(8, 3),
        origin: key(1, 1),
        oseq: 1,
    }
}
pub(super) fn cause(kind: ExceptionKind) -> Cause {
    Cause {
        source: ExoEventId::try_from(event(-H)).unwrap(),
        reference: CauseRef(Digest::hash(b"synthetic track event")),
        kind,
        prevented_advance: true,
        unforeseeable: true,
        cleared: None,
    }
}
pub(super) fn declaration(fact: Cause) -> (HosExceptionId, HosException) {
    (
        HosExceptionId(5),
        HosException {
            kind: fact.kind,
            source: fact.source,
            crews: CrewSelector::Employees(vec![key(8, 3)]),
            window: (t(0), t(48 * H)),
            ended_by: fact.cleared,
        },
    )
}

pub(super) fn row(from: i64, to: i64, activity: ActivityKind) -> ActivityRecord {
    ActivityRecord {
        employee: key(8, 3),
        activity,
        from: t(from),
        to: t(to),
        carrier: carrier(3),
        tour: TourId(1),
        job: None,
        jurisdiction: Jurisdiction::Us,
        location: LocRef::Terminal(HOME),
        release: None,
        cause: None,
    }
}
pub(super) fn work(from: i64, to: i64) -> ActivityRecord {
    row(from, to, ActivityKind::Operating { train: train_key() })
}
pub(super) fn released(mut r: ActivityRecord) -> ActivityRecord {
    r.release = Some(ReleaseKind::Final);
    r
}
pub(super) fn wait(from: i64, to: i64) -> ActivityRecord {
    row(
        from,
        to,
        ActivityKind::AwaitingTransport {
            purpose: TransportPurpose::TowardFinalRelease,
        },
    )
}
pub(super) fn off(from: i64, to: i64, at: TerminalId) -> ActivityRecord {
    let mut r = row(
        from,
        to,
        ActivityKind::Rest {
            at,
            accommodation: true,
        },
    );
    r.location = LocRef::Terminal(at);
    r
}
pub(super) fn example(limbo: i64) -> [ActivityRecord; 2] {
    [work(0, 690 * M), released(wait(690 * M, 690 * M + limbo))]
}

fn midnight(year: i32, month: u8, day: u8) -> UtcMillis {
    let midnight = CivilDate::new(year, month, day)
        .unwrap()
        .start_of_day()
        .unwrap();
    // A fixed UTC−05 offset. UTC midnight is the wrong split.
    UtcMillis::new(midnight.get() + 5 * H)
}

pub(super) struct Clock {
    pub epoch: ScenarioEpoch,
    pub local: OperatingCalendar,
    pub rules: PinnedZoneRules,
}

impl Clock {
    pub(super) fn new(year: i32, month: u8, day: u8) -> Self {
        let id = ZoneRulesId::new("Fixture/Home").unwrap();
        let rule = ZoneRules::new(
            id.clone(),
            midnight(2000, 1, 1),
            midnight(2040, 1, 1),
            -18_000,
            vec![],
        )
        .unwrap();
        let rules =
            PinnedZoneRules::new(Digest::hash(b"synthetic fixed home"), vec![rule]).unwrap();
        let local = OperatingCalendar::new(
            id,
            rules.revision(),
            LocalTime::new(0, 0, 0, 0).unwrap(),
            LocalResolution::EarlierOccurrence,
        );
        Self {
            epoch: ScenarioEpoch::new(midnight(year, month, day), local.digest()),
            local,
            rules,
        }
    }
    pub(super) fn facts(&self) -> Context<'_> {
        Context {
            home: Some(HOME),
            designated: &[HOME],
            through: Some(event(500 * H)),
            roles: Some(CrewRoleSet(1)),
            calendar: Some(Calendar {
                epoch: self.epoch,
                local: &self.local,
                rules: &self.rules,
            }),
            ..Context::default()
        }
    }
}
pub(super) fn clock() -> Clock {
    Clock::new(2026, 1, 1)
}

pub(super) fn counts() -> CountSet {
    CountSet {
        on_duty: true,
        limbo: true,
        other_mandatory: true,
        scope: CountScope::PerEmployeeCarrier,
    }
}
pub(super) fn clause(id: ClauseId, rule: HosRule) -> HosClause {
    HosClause {
        id,
        rule,
        rows: Vec::new(),
        status: RuleStatus::Hypothesis,
    }
}
pub(super) fn us() -> HosRegime {
    use ExceptionKind::*;
    use HosRule::*;
    HosRegime {
        id: RegimeId("fixture-us".into()),
        version: 1,
        scope: RegimeScope::Synthetic {
            shaped_on: Some(Jurisdiction::Us),
            variant: scenario(),
        },
        calendar: CalendarRule {
            zone: CalendarZone::Fixed(TzRef(clock().local.digest())),
        },
        clauses: vec![
            clause(
                A1,
                MonthlyCap {
                    cap: t(276 * H),
                    counts: counts(),
                },
            ),
            clause(A2, MaxConsecutiveOnDuty { limit: t(12 * H) }),
            clause(A3, MinOffDutyInPrior24h { min: t(10 * H) }),
            clause(
                A4,
                ConsecutiveDays {
                    days: 6,
                    rest: t(48 * H),
                    at_home: true,
                    seventh_day: Some(SeventhDayRule {
                        sixth_ended_away: true,
                        rest: t(72 * H),
                        at_home: true,
                    }),
                },
            ),
            clause(
                ClauseId(5),
                InterimRest {
                    designated_min: t(4 * H),
                    away_counts_on_duty: true,
                    qualifying: vec![
                        Casualty,
                        TrackObstruction,
                        ActOfGod,
                        Derailment,
                        MajorEquipmentFailure,
                    ],
                },
            ),
            clause(
                C1,
                LimboMonthlyCap {
                    cap: t(30 * H),
                    counts: LimboCount::default(),
                    exceptions: vec![
                        Casualty,
                        Accident,
                        ActOfGod,
                        Derailment,
                        MajorEquipmentFailure,
                        UnknownUnforeseeable,
                    ],
                },
            ),
            clause(
                C4,
                ExcessRest {
                    threshold: t(12 * H),
                },
            ),
            clause(
                EMERGENCY,
                EmergencyExtension {
                    extra: t(4 * H),
                    per: t(24 * H),
                    applies_to: CrewRoleSet(1),
                },
            ),
        ],
    }
}

pub(super) fn history(r: &HosRegime, at: Tick) -> DutyHistory {
    let bounds = r.clauses.iter().map(|c| (c.id, Tick::ZERO)).collect();
    DutyHistory::evidenced(
        CrewPlanRef(Digest::hash(b"full synthetic prefix")),
        at,
        bounds,
    )
    .unwrap()
}
pub(super) fn run(rows: &[ActivityRecord], r: &HosRegime, facts: &Context<'_>) -> Projection {
    evaluate(rows, r, facts, &history(r, rows[0].from), None).unwrap()
}
pub(super) fn reduce(rows: &[ActivityRecord]) -> Projection {
    run(rows, &us(), &clock().facts())
}
pub(super) fn one(p: &Projection, id: ClauseId) -> &Monthly {
    let mut cells = p.monthly.iter().filter(|(key, _)| key.clause == id);
    let item = cells.next().unwrap().1;
    assert!(cells.next().is_none(), "expected one {id:?} bucket");
    item
}
