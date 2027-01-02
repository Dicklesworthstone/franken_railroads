#![cfg(test)]
//! BD-0092.2. Each case exercises the same projection used by the forward
//! guard. Authored clause shapes do not constitute Rule Book evidence.
use super::{
    Account, Balance, Calendar, Cause, Context, DeclaredStart, Facilities, Month, Monthly,
    Projection, ProjectionError, Territory, evaluate, project, try_project,
};
use crate::hos::*;

mod boundaries;
mod fixtures;
mod imports;
mod us;

use fixtures::*;

fn minutes(n: i64) -> i128 {
    i128::from(n * M)
}

#[test]
fn fra_example_14_5_2_5_2_5() {
    let rows = [
        work(0, 690 * M),
        wait(690 * M, 750 * M),
        released(row(
            750 * M,
            870 * M,
            ActivityKind::Deadhead {
                to: HOME,
                purpose: TransportPurpose::TowardFinalRelease,
            },
        )),
    ];
    let p = reduce(&rows);
    eprintln!(
        "US-A1 14.5h, C1 and C4 2.5h, report and releases: {:?}",
        p.tours
    );
    assert_eq!(one(&p, A1).balance, Balance::Known(minutes(870)));
    assert_eq!(one(&p, C1).charged_ms, minutes(150));
    let tour = &p.tours[0];
    assert_eq!(tour.additional_rest_ms, minutes(150));
    assert_eq!(tour.report.at, t(0));
    assert_eq!(tour.assignment_release, Some(t(690 * M)));
    assert_eq!(tour.final_release, Some(t(870 * M)));
}

#[test]
fn literal_variant_sensitivity() {
    let rows = example(3 * H);
    let mut r = us();
    for clause in &mut r.clauses {
        if let HosRule::LimboMonthlyCap { counts, .. } = &mut clause.rule {
            *counts = LimboCount::LiteralOnDuty12h;
        }
    }
    let sensitivity = run(&rows, &r, &clock().facts());
    let baseline = reduce(&rows);
    eprintln!(
        "literal sensitivity versus default elapsed cap: {:?} {:?}",
        sensitivity.limbo, baseline.limbo
    );
    assert_eq!(sensitivity.limbo, Some(LimboCount::LiteralOnDuty12h));
    assert_eq!(one(&sensitivity, C1).charged_ms, 0);
    assert_eq!(baseline.limbo, Some(LimboCount::FraTourElapsed12h));
    assert_eq!(one(&baseline, C1).charged_ms, minutes(150));
    assert_eq!(sensitivity.tours[0].additional_rest_ms, minutes(150));
}

#[test]
fn gb_crew_3_known_answer() {
    let [duty, limbo] = example(2 * H);
    for short in [0, 1] {
        let report = 25 * H - short;
        let p = reduce(&[
            duty,
            limbo,
            off(810 * M, report, HOME),
            work(report, report + 1),
        ]);
        eprintln!(
            "GB-CREW-3 next report {report}, short by {short}ms: {:?}",
            p.tours[1].report
        );
        assert_eq!(p.tours[0].limbo_ms, minutes(120));
        assert_eq!(one(&p, A1).charged_ms, minutes(810) + 1);
        assert_eq!(one(&p, C1).charged_ms, minutes(90));
        assert_eq!(p.tours[0].additional_rest_ms, minutes(90));
        assert_eq!(p.tours[0].next_required_ms, minutes(690));
        assert_eq!(p.tours[1].report.fresh_start, Some(short == 0));
    }
}

#[test]
fn securement_is_duty() {
    let secure = row(
        12 * H,
        12 * H + M,
        ActivityKind::Securement { train: train_key() },
    );
    let p = reduce(&[work(0, 12 * H), secure]);
    eprintln!(
        "after 12h the guard still counts the securement minute: {:?}",
        p.tours[0]
    );
    assert_eq!(
        p.log.intervals[1].class,
        DutyClass::OnDuty(OnDutyKind::Train)
    );
    assert_eq!(p.tours[0].uncovered_ms, minutes(1));
    assert_eq!(p.tours[0].on_duty_allowed, Some(false));
    assert_eq!(one(&p, C1).charged_ms, 0);
}

#[test]
fn deadhead_purpose_decides() {
    let direction = |purpose| ActivityKind::Deadhead { to: HOME, purpose };
    let log = project(
        &[
            row(0, M, direction(TransportPurpose::ToAssignment)),
            row(M, 2 * M, direction(TransportPurpose::TowardFinalRelease)),
        ],
        &us(),
    );
    eprintln!("identical terminal with different transport purposes: {log:?}");
    assert_eq!(
        log.intervals[0].class,
        DutyClass::OnDuty(OnDutyKind::DeadheadTo)
    );
    assert_eq!(
        log.intervals[1].class,
        DutyClass::Limbo(LimboKind::DeadheadFrom)
    );
}

#[test]
fn month_split() {
    let calendar = Clock::new(2026, 1, 31);
    // Report 11:00, reach 12 h at 23:00, release at 02:00 local.
    let p = run(
        &[work(11 * H, 23 * H), released(wait(23 * H, 26 * H))],
        &us(),
        &calendar.facts(),
    );
    eprintln!(
        "pinned UTC-05 midnight divides both charges: {:?}",
        p.monthly
    );
    let amount = |month, clause| {
        let key = Month { year: 2026, month };
        p.monthly
            .iter()
            .find(|(k, _)| k.month == key && k.clause == clause)
            .unwrap()
            .1
            .balance
    };
    assert_eq!(amount(1, A1), Balance::Known(minutes(780)));
    assert_eq!(amount(1, C1), Balance::Known(minutes(60)));
    assert_eq!(amount(2, A1), Balance::Known(minutes(120)));
    assert_eq!(amount(2, C1), Balance::Known(minutes(120)));
}

#[test]
fn per_carrier_276() {
    let mut rows = Vec::new();
    // Thirty 10-hour starts are separated by ten actual off-duty hours.
    // Only A4 carries the consecutive series from the first railroad.
    for i in 0..30 {
        let a = i * 20 * H;
        let mut r = released(work(a, a + 10 * H));
        r.tour = TourId(u64::try_from(i).unwrap());
        if i >= 20 {
            r.carrier = carrier(6);
        }
        rows.push(r);
        let mut rest = off(a + 10 * H, a + 20 * H, HOME);
        rest.carrier = r.carrier;
        rows.push(rest);
    }
    let regime = us();
    let sources = [(carrier(6), history(&regime, t(0)))];
    let clock = clock();
    let facts = Context {
        carrier_history: &sources,
        ..clock.facts()
    };
    let p = run(&rows, &regime, &facts);
    let cells: Vec<_> = p
        .monthly
        .iter()
        .filter(|(k, _)| k.clause == A1)
        .map(|(k, v)| (k.account, v.balance, v.balance.within(v.cap)))
        .collect();
    eprintln!("per-carrier monthly accounts {cells:?}");
    assert_eq!(
        cells,
        [
            (
                Account::Carrier(carrier(3)),
                Balance::Known(minutes(200 * 60)),
                Some(true)
            ),
            (
                Account::Carrier(carrier(6)),
                Balance::Known(minutes(100 * 60)),
                Some(true)
            ),
        ]
    );
    assert_eq!(p.tours[20].report.consecutive, 21);
    assert_eq!(p.tours[20].report.days_satisfied, Some(false));
}

#[test]
fn us_a4_day_boundary() {
    for (gap, expected) in [(24 * H - M, 2), (24 * H - 1, 2), (24 * H, 1)] {
        let at = H + gap;
        let p = reduce(&[released(work(0, H)), off(H, at, HOME), work(at, at + M)]);
        eprintln!("A4 elapsed gap {gap}ms, expected series length {expected}");
        assert_eq!(p.tours[1].report.previous_release, Some(t(H)));
        assert_eq!(p.tours[1].report.consecutive, expected);
    }
}

#[test]
fn interim_release_4h() {
    for (duration, at, qualifies) in [
        (4 * H, HOME, true),
        (4 * H - M, HOME, false),
        (5 * H, AWAY, false),
    ] {
        let mut release = row(6 * H, 6 * H + duration, ActivityKind::InterimRelease);
        release.location = LocRef::Terminal(at);
        let resume = 6 * H + duration;
        let p = reduce(&[
            work(0, 6 * H),
            release,
            work(resume, resume + 6 * H),
            wait(resume + 6 * H, resume + 7 * H),
        ]);
        let class = p.log.intervals[1].class;
        eprintln!("interim at {at:?} for {duration}ms: {class:?}");
        assert_eq!(p.tours.len(), 1);
        assert_eq!(p.tours[0].interim_releases, [t(6 * H)]);
        assert_eq!(
            class,
            if qualifies {
                DutyClass::InterimRest { qualifying: None }
            } else {
                DutyClass::OnDuty(OnDutyKind::InterimRestCounted)
            }
        );
        assert_eq!(
            p.tours[0].duty_ms,
            minutes(720) + if qualifies { 0 } else { i128::from(duration) }
        );
        assert_eq!(
            p.tours[0].additional_rest_ms,
            minutes(60) + if qualifies { 0 } else { i128::from(duration) }
        );
    }
}

#[test]
fn interim_rest_excused_causes() {
    let clock = clock();
    let cause = cause(ExceptionKind::TrackObstruction);
    let declared = [declaration(cause)];
    let committed = [cause];
    let at = LocRef::OnLine(SegId::new_checked(31));
    for (duration, cited, food, lodging, qualifies) in [
        (4 * H, true, true, true, true),
        (4 * H - M, true, true, true, false),
        (5 * H, false, true, true, false),
        (5 * H, true, false, true, false),
        (5 * H, true, true, false, false),
    ] {
        let mut record = row(0, duration, ActivityKind::InterimRelease);
        record.location = at;
        record.cause = Some(if cited {
            cause.reference
        } else {
            CauseRef(frr_core::Digest::hash(b"foreseeable crew shortage"))
        });
        let facilities = [Facilities {
            location: at,
            from: t(0),
            to: t(duration),
            food,
            lodging,
        }];
        let facts = Context {
            committed: &committed,
            exceptions: &declared,
            facilities: &facilities,
            ..clock.facts()
        };
        let log = try_project(&[record], &us(), &facts).unwrap();
        eprintln!("interim duration={duration} obstruction={cited} food={food} lodging={lodging}");
        assert_eq!(
            log.intervals[0].class,
            if qualifies {
                DutyClass::InterimRest {
                    qualifying: Some(declared[0].0),
                }
            } else {
                DutyClass::OnDuty(OnDutyKind::InterimRestCounted)
            }
        );
    }
}

#[test]
fn us_a3_fresh_start() {
    for (duration, pass) in [(10 * H, true), (10 * H - M, false)] {
        let p = reduce(&[off(-duration, 0, HOME), work(0, 11 * H)]);
        eprintln!(
            "A3 prior window terminates at report, not at the current cut: {:?}",
            p.tours[0].report
        );
        assert_eq!(
            p.tours[0].report.prior_rest_ms,
            Balance::Known(i128::from(duration))
        );
        assert_eq!(p.tours[0].report.fresh_start, Some(pass));
    }
}

#[test]
fn us_c2_excused_c4_due() {
    let clock = clock();
    let event = cause(ExceptionKind::Derailment);
    let mut rows = example(3 * H);
    rows[1].cause = Some(event.reference);
    let p = run(
        &rows,
        &us(),
        &Context {
            committed: &[event],
            exceptions: &[declaration(event)],
            ..clock.facts()
        },
    );
    eprintln!("derailment only excuses the cap: {:?}", one(&p, C1));
    assert_eq!(one(&p, C1).charged_ms, 0);
    assert_eq!(one(&p, C1).excused_ms, minutes(150));
    assert_eq!(one(&p, A1).charged_ms, minutes(870));
    assert_eq!(p.tours[0].additional_rest_ms, minutes(150));
}

#[test]
fn us_c1_historical_cap() {
    for (day, hours) in [(15, 40), (16, 30)] {
        let p = run(&example(3 * H), &us(), &Clock::new(2009, 10, day).facts());
        eprintln!("October {day}, 2009 home calendar: limit {hours}h");
        assert_eq!(one(&p, C1).cap, t(hours * H));
    }
}

#[test]
fn us_d_window() {
    let clock = clock();
    for (end, cited, credited, uncovered) in [
        (14, true, 2, 3),
        (16, true, 4, 1),
        (17, false, 0, 5),
        (17, true, 5, 0),
    ] {
        let mut emergency = cause(ExceptionKind::WreckOrReliefTrain);
        emergency.cleared = Some(ExoEventId::try_from(event(end * H)).unwrap());
        let mut extra = work(12 * H, 17 * H);
        extra.cause = cited.then_some(emergency.reference);
        let p = run(
            &[work(0, 12 * H), extra],
            &us(),
            &Context {
                committed: &[emergency],
                exceptions: &[declaration(emergency)],
                ..clock.facts()
            },
        );
        let tour = &p.tours[0];
        eprintln!("cited={cited}, track cleared after {end}h, emergency exposure {tour:?}");
        assert_eq!(tour.emergency_ms, minutes(credited * 60));
        assert_eq!(tour.uncovered_ms, minutes(uncovered * 60));
        assert_eq!(tour.on_duty_allowed, Some(false));
        if credited == 5 {
            assert_eq!(tour.peak_extension_ms, minutes(300));
        }
    }
    let emergency = cause(ExceptionKind::WreckOrReliefTrain);
    let mut extra = work(12 * H, 16 * H);
    extra.cause = Some(emergency.reference);
    let p = run(
        &[work(0, 12 * H), extra],
        &us(),
        &Context {
            committed: &[emergency],
            exceptions: &[declaration(emergency)],
            ..clock.facts()
        },
    );
    assert_eq!(p.tours[0].on_duty_allowed, Some(true));
}

#[test]
fn exception_needs_exogenous_source() {
    let mut actor = event(0);
    actor.phase = frr_core::key::Phase::Crew;
    assert!(ExoEventId::try_from(actor).is_err());
    let event = cause(ExceptionKind::WreckOrReliefTrain);
    let (_, exception) = declaration(event);
    let mut wire = serde_json::to_value(&exception).unwrap();
    wire["source"] = serde_json::to_value(actor).unwrap();
    assert!(serde_json::from_value::<HosException>(wire).is_err());
    let mut extra = work(12 * H, 13 * H);
    extra.cause = Some(event.reference);
    let clock = clock();
    let p = run(
        &[work(0, 12 * H), extra],
        &us(),
        &Context {
            exceptions: &[declaration(event)],
            ..clock.facts()
        },
    );
    eprintln!("actor event rejected on wire, exogenous id absent from prefix confers no credit");
    assert_eq!(p.tours[0].emergency_ms, 0);
    assert_eq!(p.tours[0].uncovered_ms, minutes(60));
}

#[test]
fn crossing_crew_split() {
    let mut rows = [work(0, 5 * H), work(5 * H, 9 * H), wait(9 * H, 10 * H)];
    rows[1].jurisdiction = Jurisdiction::Ca;
    rows[2].jurisdiction = Jurisdiction::Ca;
    let mut ca = us();
    ca.scope = RegimeScope::Synthetic {
        shaped_on: Some(Jurisdiction::Ca),
        variant: scenario(),
    };
    ca.clauses = vec![clause(
        A1,
        HosRule::MonthlyCap {
            cap: t(100 * H),
            counts: CountSet {
                limbo: false,
                ..counts()
            },
        },
    )];
    let clock = clock();
    let domestic = Context {
        territory: Territory::Only(Jurisdiction::Us),
        ..clock.facts()
    };
    let conservative = reduce(&rows);
    let sensitivity = run(&rows, &us(), &domestic);
    let other = run(&rows, &ca, &clock.facts());
    assert_eq!(conservative.log, other.log);
    assert_eq!(conservative.log, sensitivity.log);
    assert_eq!(conservative.log.intervals.len(), 3);
    assert_eq!(one(&conservative, A1).charged_ms, minutes(600));
    assert_eq!(one(&sensitivity, A1).charged_ms, minutes(300));
    assert_eq!(one(&other, A1).charged_ms, minutes(540));
    eprintln!(
        "one border split, whole log retained; conservative 10h, domestic 5h, synthetic CA duty 9h"
    );
}

#[test]
fn contiguity_property() {
    const SEED: u64 = 0x51f0_0000_0092_0002;
    let mut state = SEED;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        state >> 32
    };
    let r = us();
    let mut count = 0;
    for i in 0..10_000 {
        let mut from = -50 * H;
        let mut rows = Vec::new();
        for _ in 0..(1 + next() % 17) {
            let to = from + 1 + i64::try_from(next() % 21_600_000).unwrap();
            let record = match next() % 6 {
                0 => work(from, to),
                1 => wait(from, to),
                2 => row(from, to, ActivityKind::InterimRelease),
                3 => off(from, to, HOME),
                4 => row(from, to, ActivityKind::AdministrativeHandover),
                _ => row(
                    from,
                    to,
                    ActivityKind::Deadhead {
                        to: AWAY,
                        purpose: TransportPurpose::ToAssignment,
                    },
                ),
            };
            rows.push(record);
            from = to;
        }
        let out = project(&rows, &r);
        assert_eq!(out.intervals.len(), rows.len());
        for (row, interval) in rows.iter().zip(&out.intervals) {
            assert_eq!(
                (interval.employee, interval.from, interval.to),
                (row.employee, row.from, row.to),
                "journal {i} seed {SEED}"
            );
        }
        assert!(out.intervals.windows(2).all(|w| w[0].to == w[1].from));
        count += rows.len();
    }
    eprintln!("checked 10000 contiguous one-person journals, {count} intervals, seed {SEED:#x}");
}

#[test]
fn history_seeding() {
    let r = us();
    let rows = [work(0, 10 * H)];
    let clock = clock();
    let facts = clock.facts();
    let bounds = vec![(A1, t(270 * H))];
    let evidenced =
        DutyHistory::evidenced(CrewPlanRef(scenario().0), t(0), bounds.clone()).unwrap();
    let p = evaluate(&rows, &r, &facts, &evidenced, None).unwrap();
    let total = one(&p, A1);
    assert_eq!(total.balance, Balance::Known(minutes(280 * 60)));
    assert_eq!(total.balance.within(total.cap), Some(false));
    let declared = DeclaredStart {
        employee: rows[0].employee,
        carrier: rows[0].carrier,
        through: t(0),
        bounds,
    };
    let synthetic = DutyHistory::DeclaredSynthetic {
        state: declared.reference(scenario()).unwrap(),
        scenario: scenario(),
    };
    let d = evaluate(&rows, &r, &facts, &synthetic, Some(&declared)).unwrap();
    assert!(d.opening.synthetic);
    assert_eq!(one(&d, A1), total);
    let mut forged = declared.clone();
    forged.bounds.clear();
    assert_eq!(
        evaluate(&rows, &r, &facts, &synthetic, Some(&forged)),
        Err(ProjectionError::History)
    );
    let missing = DutyHistory::missing(vec![A1], None).unwrap();
    let p = evaluate(&rows, &r, &facts, &missing, None).unwrap();
    assert_eq!(p.opening.get(A1), Balance::Unsupported);
    assert_eq!(one(&p, A1).balance, Balance::Unsupported);
    assert_eq!(one(&p, A1).balance.within(t(276 * H)), None);
    eprintln!("evidenced 270+10 h fails, synthetic state bound, missing balance unsupported");
}

#[test]
fn project_importers_scan() {
    imports::check();
}
