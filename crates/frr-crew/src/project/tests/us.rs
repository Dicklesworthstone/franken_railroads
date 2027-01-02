//! Project the six Rule Book cases through the actual forward machine.
//! Opening balances and events are synthetic, even with a pinned statute.
use super::fixtures::*;
use crate::hos::*;
use crate::project::{Balance, Cause, Context, DeclaredStart, evaluate, us_freight};
use frr_core::Digest;
use frr_regime::us::{
    HOS, UsBook, UsRule,
    spec::{Activity, Event, Fixture, HoursVerdict, Reading},
};
use std::collections::BTreeSet;

fn compile(book: &UsBook, clock: &Clock) -> HosRegime {
    us_freight(
        book,
        CalendarRule {
            zone: CalendarZone::Fixed(TzRef(clock.local.digest())),
        },
        CrewRoleSet(1),
    )
}

fn clause_id(rule: UsRule) -> ClauseId {
    ClauseId(rule.id().get())
}

#[test]
fn hosclause_rows_resolve_in_the_same_register() {
    let book = UsBook::load().unwrap();
    let regime = compile(&book, &clock());
    assert_eq!(regime.scope, RegimeScope::Law(Jurisdiction::Us));
    let mut cited = BTreeSet::new();
    for clause in &regime.clauses {
        let id = clause.rows[0];
        assert_eq!(clause.id, ClauseId(id.get()));
        let version = book.rows().law(id).unwrap();
        assert!(
            matches!(&clause.status, RuleStatus::Fact{anchor} if version.sources.contains(anchor))
        );
        for &row in &clause.rows {
            assert!(book.rows().law(row).is_some(), "{row:?}");
            cited.insert(row);
        }
        eprintln!("{:?} -> {:?}", clause.id, clause.rows);
    }
    assert_eq!(regime.clauses.len(), 9);
    assert_eq!(
        cited,
        HOS.into_iter()
            .chain([UsRule::Interpretation, UsRule::ExcessReport])
            .map(UsRule::id)
            .collect::<BTreeSet<_>>()
    );
}

fn ms(m: u32) -> i64 {
    i64::from(m) * M
}

fn journal(
    events: &[Event],
    employee: EmployeeRef,
    company: RailroadId,
) -> (Vec<ActivityRecord>, Option<Cause>) {
    use Activity::*;
    let mut rows = Vec::new();
    let mut incident = None;
    for pair in events.windows(2) {
        let event_start = &pair[0];
        let (from, to) = (ms(event_start.at), ms(pair[1].at));
        let mut record = match event_start.kind {
            Report | AssignmentRelease | LineOpen => {
                assert_eq!(from, to);
                continue;
            }
            FinalRelease => panic!("final release precedes an activity"),
            Operating | Continuation => work(from, to),
            OtherMandatoryService => row(
                from,
                to,
                ActivityKind::OtherMandatoryService {
                    cause: CauseRef(Digest::hash(b"synthetic training")),
                },
            ),
            InterimRelease => row(from, to, ActivityKind::InterimRelease),
            AwaitingTransport => wait(from, to),
            DeadheadToRelease => row(
                from,
                to,
                ActivityKind::Deadhead {
                    to: HOME,
                    purpose: TransportPurpose::TowardFinalRelease,
                },
            ),
            WreckWork => {
                assert_eq!(pair[1].kind, LineOpen);
                let mut emergency = cause(ExceptionKind::WreckOrReliefTrain);
                emergency.reference = CauseRef(Digest::hash(
                    event_start.source.as_ref().unwrap().as_bytes(),
                ));
                emergency.cleared = Some(ExoEventId::try_from(event(to)).unwrap());
                let mut row = work(from, to);
                row.cause = Some(emergency.reference);
                incident = Some(emergency);
                row
            }
        };
        record.employee = employee;
        record.carrier = company;
        rows.push(record);
    }
    assert_eq!(events.last().unwrap().kind, FinalRelease);
    rows.last_mut().unwrap().release = Some(ReleaseKind::Final);
    (rows, incident)
}

// Use the exact Rule Book inputs without a filesystem capability in Crew.
macro_rules! project_case {
    ($name:literal) => {
        project_case(
            $name,
            include_str!(concat!(
                "../../../../frr-regime/fixtures/hos_us/",
                $name,
                ".toml"
            )),
        )
    };
}

fn project_case(name: &str, file: &str) {
    let case: Fixture = toml::from_str(file).unwrap();
    let book = UsBook::load().unwrap();
    case.validate(&book).unwrap();
    assert_eq!(case.name(), name);
    let Fixture::Hours {
        employee,
        carrier: company,
        events,
        opening_minutes,
        expected,
        month,
        reading,
        ..
    } = case
    else {
        panic!("expected a duty case")
    };
    // Enough of January has elapsed to carry the 264-hour opening balance.
    assert_eq!(month, "2027-01");
    let clock = Clock::new(2027, 1, 20);
    let mut regime = compile(&book, &clock);
    let variant = ScenarioVariantRef(Digest::hash(file.as_bytes()));
    if reading == Reading::LiteralSensitivity {
        regime.scope = RegimeScope::Synthetic {
            shaped_on: Some(Jurisdiction::Us),
            variant,
        };
        let c1 = regime
            .clauses
            .iter_mut()
            .find(|c| c.id == clause_id(UsRule::C1))
            .unwrap();
        c1.status = RuleStatus::Hypothesis;
        let HosRule::LimboMonthlyCap { counts, .. } = &mut c1.rule else {
            panic!("C1 not a limbo counter")
        };
        *counts = LimboCount::LiteralOnDuty12h;
    }
    let person = key(8, employee);
    let company = carrier(company.try_into().unwrap());
    let (mut rows, incident) = journal(&events, person, company);
    let start = DeclaredStart {
        employee: person,
        carrier: company,
        through: t(0),
        bounds: regime
            .clauses
            .iter()
            .map(|c| {
                (
                    c.id,
                    if c.id == clause_id(UsRule::A1) {
                        t(ms(opening_minutes))
                    } else {
                        Tick::ZERO
                    },
                )
            })
            .collect(),
    };
    let history = DutyHistory::DeclaredSynthetic {
        state: start.reference(variant).unwrap(),
        scenario: variant,
    };
    let declared = incident.map(|fact| {
        let (id, mut exception) = declaration(fact);
        exception.crews = CrewSelector::Employees(vec![person]);
        (id, exception)
    });
    let context = Context {
        committed: incident.as_slice(),
        exceptions: declared.as_slice(),
        ..clock.facts()
    };
    let p = evaluate(&rows, &regime, &context, &history, Some(&start)).unwrap();
    assert!(p.opening.synthetic);
    assert_eq!(p.tours.len(), 1);
    let tour = &p.tours[0];
    eprintln!(
        "{name} {expected:?}, projected {tour:?}, monthly {:?}",
        p.monthly
    );
    match expected {
        HoursVerdict::CapReached { minutes } => {
            let a1 = one(&p, clause_id(UsRule::A1));
            assert_eq!(a1.charged_ms, 12 * i128::from(H));
            assert_eq!(a1.balance, Balance::Known(ms(minutes).into()));
            assert_eq!(a1.cap, t(ms(minutes)));
            assert_eq!(a1.first_excess, None);
        }
        HoursVerdict::Violation {
            clause,
            after_minutes,
        } => {
            assert_eq!(clause, "US-A2");
            assert_eq!(tour.on_duty_allowed, Some(false));
            assert_eq!(
                tour.uncovered_ms,
                i128::from(rows.last().unwrap().to.get() - ms(after_minutes))
            );
            assert_eq!(tour.uncovered_ms, i128::from(M));
        }
        HoursVerdict::Limbo { charged_minutes } => {
            assert_eq!(
                one(&p, clause_id(UsRule::C1)).charged_ms,
                i128::from(ms(charged_minutes))
            );
            assert_eq!(tour.additional_rest_ms, i128::from(150 * M));
        }
        HoursVerdict::AdditionalRest { minutes } => {
            assert_eq!(tour.additional_rest_ms, i128::from(ms(minutes)))
        }
        HoursVerdict::Emergency {
            with_source,
            without_source,
        } => {
            assert_eq!(tour.on_duty_allowed, Some(with_source));
            assert_eq!(tour.emergency_ms, i128::from(4 * H));
            assert_eq!(tour.uncovered_ms, 0);
            rows.last_mut().unwrap().cause = None;
            let unsourced =
                evaluate(&rows, &regime, &clock.facts(), &history, Some(&start)).unwrap();
            assert_eq!(unsourced.tours[0].on_duty_allowed, Some(without_source));
            assert_eq!(unsourced.tours[0].emergency_ms, 0);
            assert_eq!(unsourced.tours[0].uncovered_ms, i128::from(4 * H));
        }
    }
}

#[test]
fn hos_limbo_id52() {
    project_case!("hos-limbo-id52");
}
#[test]
fn hos_literal_sensitivity() {
    project_case!("hos-limbo-literal-defect");
}
#[test]
fn hos_continuation() {
    project_case!("hos-12h-continuation");
}
#[test]
fn hos_monthly_cap() {
    project_case!("hos-monthly-276");
}
#[test]
fn hos_extra_rest() {
    project_case!("hos-c4-additional-rest");
}
#[test]
fn hos_relief_needs_committed_cause() {
    project_case!("hos-emergency-sourced");
}
