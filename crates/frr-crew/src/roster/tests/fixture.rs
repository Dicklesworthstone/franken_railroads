#![cfg(test)]
//! Authored dates and limits, on a pinned civil calendar. No partner data.
use super::*;
use frr_core::{
    Digest,
    key::{EntityKindRegistry, Phase},
    rng::{QUANTILE_KNOTS, QuantizerId},
    service::{AssignmentId, EvidenceId},
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        UtcMillis, ZoneRules, ZoneRulesId,
    },
};

pub(super) const H: i64 = 3_600_000;
pub(super) const DAY: i64 = 24 * H;
pub(super) const US_A2: ClauseId = ClauseId(2);
pub(super) const CA_LIMIT: ClauseId = ClauseId(32);

pub(super) fn t(ms: i64) -> Tick {
    Tick::new(ms)
}
fn root() -> Digest {
    Digest::hash(b"20.6 dated synthetic board")
}
fn key(kind: u8, n: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(kind).unwrap(),
        n,
    )
    .unwrap()
}
pub(super) fn person(n: u64) -> EmployeeRef {
    key(8, n)
}
pub(super) fn seg(n: u32) -> SegId {
    SegId::new_checked(n)
}
pub(super) fn law(n: u32) -> LawVersionId {
    LawVersionId::new_checked(n)
}
pub(super) fn evidence() -> EvidenceRef {
    EvidenceRef {
        id: EvidenceId::new(41),
        version: 3,
    }
}
pub(super) fn at(ms: i64) -> EventKey {
    EventKey {
        t: t(ms),
        round: 0,
        phase: Phase::Crew,
        target: key(2, 7),
        origin: key(1, 3),
        oseq: 1,
    }
}
pub(super) fn interval(start: i64, end: i64) -> TickInterval {
    TickInterval::new(t(start), t(end)).unwrap()
}
fn midnight(year: i32, month: u8, day: u8) -> UtcMillis {
    CivilDate::new(year, month, day)
        .unwrap()
        .start_of_day()
        .unwrap()
}
fn clock(year: i32, month: u8, day: u8) -> CallCalendar {
    let id = ZoneRulesId::new("Scenario/Board").unwrap();
    let zone = ZoneRules::new(
        id.clone(),
        midnight(2024, 1, 1),
        midnight(2034, 1, 1),
        0,
        vec![],
    )
    .unwrap();
    let rules = PinnedZoneRules::new(root(), vec![zone]).unwrap();
    let local = OperatingCalendar::new(
        id,
        rules.revision(),
        LocalTime::new(0, 0, 0, 0).unwrap(),
        LocalResolution::EarlierOccurrence,
    );
    CallCalendar {
        epoch: ScenarioEpoch::new(midnight(year, month, day), local.digest()),
        local,
        rules,
    }
}
pub(super) fn lead(ms: i64) -> IntQuantileTable {
    let knots = vec![ms; QUANTILE_KNOTS].into_boxed_slice();
    let law = QuantizerId::LINEAR_4097_FLOOR;
    let digest = IntQuantileTable::content_digest(&knots, law).unwrap();
    IntQuantileTable::new(knots, law, digest).unwrap()
}
pub(super) fn clause(id: ClauseId, rule: HosRule) -> HosClause {
    HosClause {
        id,
        rule,
        rows: vec![law(100 + id.0)],
        status: RuleStatus::Hypothesis,
    }
}
fn regime(j: Jurisdiction, id: ClauseId, hours: i64) -> HosRegime {
    HosRegime {
        id: RegimeId(format!("synthetic-{j:?}")),
        version: 1,
        scope: RegimeScope::Synthetic {
            shaped_on: Some(j),
            variant: ScenarioVariantRef(root()),
        },
        clauses: vec![clause(
            id,
            HosRule::MaxConsecutiveOnDuty {
                limit: t(hours * H),
            },
        )],
        calendar: CalendarRule::default(),
    }
}
pub(super) fn work(employee: EmployeeRef, start: i64, end: i64) -> ActivityRecord {
    ActivityRecord {
        employee,
        activity: ActivityKind::Operating {
            train: at(0).target,
        },
        from: t(start),
        to: t(end),
        carrier: RailroadId::new_checked(3),
        tour: TourId(2),
        job: None,
        jurisdiction: Jurisdiction::Ca,
        location: LocRef::OnLine(seg(1)),
        release: Some(ReleaseKind::Final),
        cause: None,
    }
}
fn rest(employee: EmployeeRef, start: i64, end: i64) -> ActivityRecord {
    ActivityRecord {
        activity: ActivityKind::Rest {
            at: TerminalId(4),
            accommodation: true,
        },
        location: LocRef::Terminal(TerminalId(4)),
        release: None,
        ..work(employee, start, end)
    }
}
fn rule(craft: CraftSet, j: Jurisdiction, kind: CertKind, id: u32) -> CertificationRule {
    CertificationRule {
        craft,
        jurisdiction: j,
        kind,
        instrument: law(id),
        former: (j == Jurisdiction::Ca).then(|| law(id + 1)),
    }
}
pub(super) struct Case {
    pub view: DeliveredTimekeeping,
    pub call: CrewCallAction,
    pub q: QualificationView,
    pub regimes: Vec<HosRegime>,
}

impl Case {
    pub fn job(&mut self) -> &mut DeliveredCall {
        &mut self.view.calls[0]
    }
    pub fn check(&self) -> Result<DutyDeadlines, RosterRefusal> {
        eligible(
            &self.view,
            &self.call,
            &self.q,
            &self.regimes,
            &[],
            &Variants::default(),
        )
    }
    pub fn crossing(&mut self) {
        let us = Jurisdiction::Us;
        self.regimes.insert(0, regime(us, US_A2, 12));
        let job = self.job();
        job.jurisdictions.insert(0, us);
        let mut route = vec![];
        for row in &job.proposed {
            if row.from == t(0) {
                route.push(ActivityRecord {
                    jurisdiction: us,
                    to: t(4 * H),
                    release: None,
                    ..*row
                });
                route.push(ActivityRecord {
                    from: t(4 * H),
                    location: LocRef::OnLine(seg(2)),
                    ..*row
                });
            } else {
                route.push(*row);
            }
        }
        job.proposed = route;
        for (employee, role, kind, id) in [
            (
                person(1),
                CraftSet::ENGINEER,
                CertKind::Engineer49Cfr240,
                240,
            ),
            (
                person(2),
                CraftSet::CONDUCTOR,
                CertKind::Conductor49Cfr242,
                242,
            ),
        ] {
            self.job().certificates.push(rule(role, us, kind, id));
            self.q.certs.push((
                employee,
                Certification {
                    kind,
                    jurisdiction: us,
                    instrument: law(id),
                    issued: t(-30 * DAY),
                    valid: (t(-30 * DAY), t(30 * DAY)),
                    carried_forward: false,
                    evidence: evidence(),
                },
            ));
        }
    }
}
pub(super) fn dated(year: i32, month: u8, day: u8) -> Case {
    let calendar = clock(year, month, day);
    let date = |y, m, d| calendar.epoch.tick_at(midnight(y, m, d)).unwrap();
    let issued = date(2026, 6, 15);
    let mut q = QualificationView {
        certs: vec![],
        last: vec![],
        territory: vec![],
        as_of: t(-H),
    };
    let mut reported = vec![];
    let mut proposed = vec![];
    let mut rules = vec![];
    let ca = Jurisdiction::Ca;
    for (p, craft, kind) in [
        (
            person(1),
            CraftSet::ENGINEER,
            CertKind::CaLocomotiveEngineer,
        ),
        (person(2), CraftSet::CONDUCTOR, CertKind::CaConductor),
    ] {
        rules.push(rule(craft, ca, kind, 141));
        q.certs.push((
            p,
            Certification {
                kind,
                jurisdiction: ca,
                instrument: law(142),
                issued,
                valid: (issued, date(2030, 1, 1)),
                carried_forward: true,
                evidence: evidence(),
            },
        ));
        q.last.push(LastPerformed {
            employee: p,
            kind,
            at: t(date(year - 1, month, day).get() + DAY),
            evidence: evidence(),
        });
        for i in [1, 2] {
            q.territory.push((p, seg(i), t(24 * H)));
        }
        reported.push(rest(p, -10 * H, -H));
        proposed.extend([rest(p, -H, 0), work(p, 0, 8 * H)]);
    }
    let call = CrewCallAction {
        job: AssignmentRef {
            id: AssignmentId::new(5),
            version: 1,
        },
        employees: smallvec::smallvec![person(1), person(2)],
        on_duty_at: t(0),
        relief_of: None,
    };
    let job = DeliveredCall {
        job: call.job,
        relief_of: None,
        report: at(0),
        delivered_at: t(-H),
        rule: CallRule {
            lead: lead(H),
            rest_option: Some(t(10 * H)),
            deadhead: DeadheadRule::OnTrain,
            quiet: QuietRef(root()),
        },
        lead_draw: 74,
        size: CrewSizeRule {
            min: 2,
            exceptions: vec![],
        },
        required: CraftSet(3),
        roles: vec![
            (person(1), CraftSet::ENGINEER),
            (person(2), CraftSet::CONDUCTOR),
        ],
        jurisdictions: vec![ca],
        segments: vec![seg(1), seg(2)],
        certificates: rules,
        recognition: vec![],
        calendar,
        mark_off: vec![],
        reserved: vec![],
        protected: vec![],
        permissions: vec![],
        proposed,
        history: vec![],
    };
    Case {
        view: DeliveredTimekeeping {
            recipient: PrincipalId::new(3),
            as_of: t(-H),
            reported,
            contacts: vec![],
            calls: vec![job],
        },
        call,
        q,
        regimes: vec![regime(ca, CA_LIMIT, 12)],
    }
}
/// The other scenarios use newly issued credentials so that carry-forward
/// failures can be distinguished from lead, rest or projection failures.
pub(super) fn case() -> Case {
    let mut f = dated(2028, 8, 1);
    for (_, c) in &mut f.q.certs {
        c.instrument = law(141);
        c.issued = t(-14 * DAY);
        c.valid.0 = c.issued;
        c.carried_forward = false;
    }
    f
}
