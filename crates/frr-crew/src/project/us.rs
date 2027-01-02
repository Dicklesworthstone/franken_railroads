//! Compile the Rule Book's pinned US freight reading into the forward
//! projector. The caller supplies the operating calendar and the roles
//! eligible for sourced relief. This does not decide a particular shift.
use crate::hos::*;
use frr_regime::us::{self, UsBook, UsRule};

pub fn us_freight(book: &UsBook, calendar: CalendarRule, relief_roles: CrewRoleSet) -> HosRegime {
    use ExceptionKind::*;
    use HosRule::*;
    use UsRule::*;

    let hours = |h: i64| Tick::new(h * 3_600_000);
    let clause = |row: UsRule, rule| {
        let version = book.rows().law(row.id()).expect("loaded US clause");
        let mut rows = row.rows();
        // C2 is the exclusion list of the C1 counter. C3 and §228.19
        // identify the duty to report its excess, not another counter.
        if row == C1 {
            for id in C2.rows().into_iter().chain(C3.rows()) {
                if !rows.contains(&id) {
                    rows.push(id);
                }
            }
        }
        HosClause {
            id: ClauseId(row.id().get()),
            rule,
            rows,
            status: RuleStatus::Fact {
                anchor: version.sources[0].clone(),
            },
        }
    };
    let counts = match us::default_limbo() {
        us::LimboBasis::FraTourElapsed => LimboCount::FraTourElapsed12h,
        us::LimboBasis::LiteralOnDuty => LimboCount::LiteralOnDuty12h,
    };
    HosRegime {
        id: RegimeId("us-freight-21103".into()),
        version: 1,
        scope: RegimeScope::Law(Jurisdiction::Us),
        calendar,
        clauses: vec![
            clause(
                A1,
                MonthlyCap {
                    cap: hours(276),
                    counts: CountSet {
                        on_duty: true,
                        limbo: true,
                        other_mandatory: true,
                        scope: CountScope::PerEmployeeCarrier,
                    },
                },
            ),
            clause(A2, MaxConsecutiveOnDuty { limit: hours(12) }),
            clause(A3, MinOffDutyInPrior24h { min: hours(10) }),
            clause(
                A4,
                ConsecutiveDays {
                    days: 6,
                    rest: hours(48),
                    at_home: true,
                    seventh_day: Some(SeventhDayRule {
                        sixth_ended_away: true,
                        rest: hours(72),
                        at_home: true,
                    }),
                },
            ),
            clause(
                B,
                InterimRest {
                    designated_min: hours(4),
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
                    cap: hours(30),
                    counts,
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
                    threshold: hours(12),
                },
            ),
            clause(
                D,
                EmergencyExtension {
                    extra: hours(4),
                    per: hours(24),
                    applies_to: relief_roles,
                },
            ),
            clause(
                E,
                QuietPeriod {
                    covers: QuietSet {
                        statutory: true,
                        interim: true,
                        additional: true,
                    },
                },
            ),
        ],
    }
}
