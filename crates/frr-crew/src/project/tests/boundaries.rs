#![cfg(test)]
//! Additional checks for state that crosses record, tour or carrier boundaries.
use super::super::Discretion;
use super::*;

fn six_starts(last: TerminalId) -> Vec<ActivityRecord> {
    let mut rows = Vec::new();
    for i in 0..6 {
        let from = i * 20 * H;
        if i > 0 {
            rows.push(off(from - 10 * H, from, HOME));
        }
        let mut row = released(work(from, from + 10 * H));
        row.tour = TourId(u64::try_from(i).unwrap());
        if i == 5 {
            row.location = LocRef::Terminal(last);
        }
        rows.push(row);
    }
    rows
}

#[test]
fn sixth_away_seventh_and_home_obligations() {
    for (sixth, gap, at, allowed, count) in [
        (HOME, 10 * H, HOME, false, 7),
        (HOME, 48 * H - 1, HOME, false, 7),
        (HOME, 48 * H, HOME, true, 1),
        (HOME, 48 * H, AWAY, false, 7),
        (AWAY, 10 * H, AWAY, true, 7),
    ] {
        let mut rows = six_starts(sixth);
        let report = 110 * H + gap;
        rows.push(off(110 * H, report, at));
        rows.push(released(work(report, report + H)));
        let p = reduce(&rows);
        let seventh = &p.tours[6];
        eprintln!(
            "A4 sixth {sixth:?}, off at {at:?}, gap {gap}ms, next {:?}",
            seventh.report
        );
        assert_eq!(p.tours[5].home_due_ms, minutes(48 * 60));
        assert_eq!(seventh.report.days_satisfied, Some(allowed));
        assert_eq!(seventh.report.consecutive, count);
        if sixth == AWAY {
            assert_eq!(seventh.home_due_ms, minutes(72 * 60));
            for (at, rest, allowed) in [
                (HOME, 72 * H - 1, false),
                (AWAY, 72 * H, false),
                (HOME, 72 * H, true),
            ] {
                let mut eighth = rows.clone();
                let next = report + H + rest;
                eighth.push(off(report + H, next, at));
                eighth.push(work(next, next + M));
                assert_eq!(
                    reduce(&eighth).tours[7].report.days_satisfied,
                    Some(allowed)
                );
            }
        }
    }
}

#[test]
fn synthetic_anchored_and_sliding_caps() {
    let mut r = us();
    r.scope = RegimeScope::Synthetic {
        shaped_on: Some(Jurisdiction::Ca),
        variant: scenario(),
    };
    let across = CountSet {
        scope: CountScope::PerEmployeeAllCarriers,
        ..counts()
    };
    r.clauses = vec![
        clause(
            A1,
            HosRule::RollingCap {
                cap: t(60 * H),
                counts: across,
                window: WindowBasis::AnchoredDays {
                    prior_days: 6,
                    include_current_duty: true,
                    anchor: DayAnchor::CumulativeDutyStart,
                    survives_reset: true,
                },
            },
        ),
        clause(
            A2,
            HosRule::RollingCap {
                cap: t(12 * H),
                counts: across,
                window: WindowBasis::ElapsedTicks(t(24 * H)),
            },
        ),
    ];
    let mut next = work(20 * H, 30 * H);
    next.carrier = carrier(7);
    let records = [released(work(0, 10 * H)), off(10 * H, 20 * H, HOME), next];
    let seed = DutyHistory::evidenced(
        CrewPlanRef(scenario().0),
        t(0),
        vec![(A1, t(58 * H)), (A2, t(0))],
    )
    .unwrap();
    let facts = Context::default();
    let p = evaluate(&records, &r, &facts, &seed, None).unwrap();
    eprintln!(
        "synthetic cumulative and elapsed balances, all carriers: {:?}",
        p.rolling
    );
    assert_eq!(p.rolling.len(), 4);
    assert_eq!(p.rolling[0].balance, Balance::Known(minutes(68 * 60)));
    assert_eq!(p.rolling[0].balance.within(p.rolling[0].cap), Some(false));
    assert_eq!(p.rolling[1].balance, Balance::Known(minutes(78 * 60)));
    assert_eq!(p.rolling[3].balance, Balance::Known(minutes(14 * 60)));
    assert_eq!(p.rolling[3].from_ms, minutes(6 * 60));
    let unknown = DutyHistory::missing(vec![A1, A2], None).unwrap();
    let p = evaluate(&records, &r, &facts, &unknown, None).unwrap();
    assert_eq!(p.rolling[0].balance.within(p.rolling[0].cap), None);
}

#[test]
fn release_survives_split_but_not_a_location_change() {
    let a = row(5 * H, 7 * H, ActivityKind::InterimRelease);
    let mut b = row(7 * H, 9 * H, ActivityKind::InterimRelease);
    b.jurisdiction = Jurisdiction::Ca;
    let mut rows = [
        work(0, 5 * H),
        a,
        b,
        work(9 * H, 930 * M),
        released(wait(930 * M, 1110 * M)),
    ];
    let p = reduce(&rows);
    eprintln!(
        "one four-hour release split into two facts: {:?}",
        p.tours[0]
    );
    assert_eq!(p.tours[0].interim_releases, [t(5 * H)]);
    assert_eq!(p.tours[0].interim_ms, minutes(240));
    assert_eq!(one(&p, A1).charged_ms, minutes(870));
    assert_eq!(one(&p, C1).charged_ms, minutes(150));
    rows[2].location = LocRef::Terminal(AWAY);
    assert_eq!(reduce(&rows).tours[0].interim_ms, 0);
}

#[test]
fn extension_cannot_reset_at_release() {
    let clock = clock();
    let emergency = cause(ExceptionKind::WreckOrReliefTrain);
    let mut first = released(work(0, 14 * H));
    first.cause = Some(emergency.reference);
    let mut next = work(14 * H, 29 * H);
    next.cause = Some(emergency.reference);
    next.tour = TourId(2);
    let p = run(
        &[first, next],
        &us(),
        &Context {
            committed: &[emergency],
            exceptions: &[declaration(emergency)],
            ..clock.facts()
        },
    );
    eprintln!(
        "US-D exposure across two releases, separately from fresh start: {:?}",
        p.tours
    );
    assert_eq!(p.tours[0].on_duty_allowed, Some(true));
    assert_eq!(p.tours[1].peak_extension_ms, minutes(300));
    assert_eq!(p.tours[1].on_duty_allowed, Some(false));
}

#[test]
fn one_cited_event_overlapping_windows_partial_credit() {
    let mut rows = example(3 * H);
    let accident = cause(ExceptionKind::Accident);
    rows[1].cause = Some(accident.reference);
    let (id, mut a) = declaration(accident);
    a.window = (t(12 * H), t(13 * H));
    let mut b = a.clone();
    b.crews = CrewSelector::CrewOf { train: train_key() };
    b.window = (t(750 * M), t(14 * H));
    let rules = [(id, a), (HosExceptionId(7), b)];
    let clock = clock();
    let context = Context {
        committed: &[accident],
        exceptions: &rules,
        ..clock.facts()
    };
    let p = run(&rows, &us(), &context);
    eprintln!(
        "US-C2 union of two windows for one accident: {:?}",
        one(&p, C1)
    );
    assert_eq!(one(&p, C1).excused_ms, minutes(120));
    assert_eq!(one(&p, C1).charged_ms, minutes(30));
    assert_eq!(p.tours[0].additional_rest_ms, minutes(150));
    let no_event = Context {
        through: Some(event(-2 * H)),
        ..context
    };
    assert_eq!(one(&run(&rows, &us(), &no_event), C1).excused_ms, 0);
    let duplicate = Context {
        committed: &[accident, accident],
        ..context
    };
    assert_eq!(
        try_project(&rows, &us(), &duplicate),
        Err(ProjectionError::AmbiguousEvidence)
    );
}

#[test]
fn enforcement_discretion_cannot_clear_a_counter() {
    let r = us();
    let records = [work(0, 3 * H)];
    let seed =
        DutyHistory::evidenced(CrewPlanRef(scenario().0), t(0), vec![(A1, t(275 * H))]).unwrap();
    let evidence = EvidenceRef {
        id: frr_core::service::EvidenceId::new(9),
        version: 1,
    };
    let claims = [
        Discretion::SectionVc1(evidence),
        Discretion::SectionVc2(evidence),
        Discretion::SectionVc4(evidence),
    ];
    let clock = clock();
    let facts = Context {
        discretion: &claims,
        ..clock.facts()
    };
    let p = evaluate(&records, &r, &facts, &seed, None).unwrap();
    assert_eq!(p.discretion, claims);
    let cell = one(&p, A1);
    assert_eq!(cell.balance.within(cell.cap), Some(false));
    assert_eq!(cell.first_excess, Some(t(H)));
    eprintln!("all three discretion flags retained, first excess at boundary H: {cell:?}");
}

#[test]
fn malformed_inputs_and_missing_pins_are_not_totals() {
    let mut r = us();
    let clock = clock();
    let facts = clock.facts();
    let first = work(0, H);
    let other = ActivityRecord {
        employee: key(8, 4),
        ..work(H, 2 * H)
    };
    for (rows, expected) in [
        (vec![], ProjectionError::Empty),
        (vec![work(0, 0)], ProjectionError::Interval(0)),
        (vec![first, other], ProjectionError::Employee),
        (
            vec![first, work(H - 1, 2 * H)],
            ProjectionError::Interval(1),
        ),
        (
            vec![first, work(H + 1, 2 * H)],
            ProjectionError::Interval(1),
        ),
    ] {
        eprintln!("reject malformed journal with {expected:?}");
        assert_eq!(try_project(&rows, &r, &facts), Err(expected));
    }
    let mismatched = ActivityRecord {
        tour: TourId(77),
        ..work(H, 2 * H)
    };
    assert_eq!(
        evaluate(&[first, mismatched], &r, &facts, &history(&r, t(0)), None),
        Err(ProjectionError::Release(1))
    );
    let seed = history(&r, t(0));
    assert_eq!(
        evaluate(&[first], &r, &Context::default(), &seed, None),
        Err(ProjectionError::Calendar)
    );
    for zone in [
        CalendarRule::default().zone,
        CalendarZone::Fixed(TzRef(scenario().0)),
    ] {
        r.calendar.zone = zone;
        assert_eq!(
            evaluate(&[first], &r, &facts, &seed, None),
            Err(ProjectionError::Calendar)
        );
    }
    r.clauses.push(r.clauses[0].clone());
    assert_eq!(
        try_project(&[first], &r, &facts),
        Err(ProjectionError::InvalidClause(A1))
    );
}

#[test]
fn a_later_fragment_does_not_supply_an_unknown_extension_balance() {
    let mut r = us();
    // Use a short synthetic rolling period so the opening history ages
    // out in the middle of an otherwise uninterrupted covered stretch.
    let extension = r.clauses.iter_mut().find(|c| c.id == EMERGENCY).unwrap();
    extension.rule = HosRule::EmergencyExtension {
        extra: t(4 * H),
        per: t(13 * H),
        applies_to: CrewRoleSet(1),
    };
    let seed = DutyHistory::evidenced(CrewPlanRef(scenario().0), t(0), vec![(A2, t(0))]).unwrap();
    let event = cause(ExceptionKind::WreckOrReliefTrain);
    let mut a = work(12 * H, 13 * H);
    let mut b = work(13 * H, 14 * H);
    a.cause = Some(event.reference);
    b.cause = Some(event.reference);
    let clock = clock();
    let facts = Context {
        committed: &[event],
        exceptions: &[declaration(event)],
        ..clock.facts()
    };
    let p = evaluate(&[work(0, 12 * H), a, b], &r, &facts, &seed, None).unwrap();
    eprintln!(
        "US-D missing carried exposure stays unknown for the tour: {:?}",
        p.tours[0]
    );
    assert_eq!(p.tours[0].emergency_ms, minutes(120));
    assert_eq!(p.tours[0].on_duty_allowed, None);
}
