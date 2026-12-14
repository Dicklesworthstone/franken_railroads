use frr_core::{
    key::{EntityKey, EntityKindRegistry, EventKey, Phase},
    time::Tick,
};
use frr_ledger::{
    Management, Recognition, Settlement,
    crew::{
        ActivityRate, ActualActivity, ActualDuty, CrewGapReason, CrewPayRate, CrewPricingError,
        PayRounding, price_crew,
    },
};

const HOUR: i64 = 3_600_000;

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
}

fn event(train: EntityKey, at: i64, sequence: u64) -> EventKey {
    EventKey {
        t: Tick::new(at),
        round: 0,
        phase: Phase::Crew,
        target: train,
        origin: train,
        oseq: sequence,
    }
}

fn duty(employee: u64, assignment: u32, start: i64, rows: &[(&str, i64)]) -> ActualDuty {
    let train = key(2, u64::from(assignment));
    let mut through = start;
    let mut activities = Vec::new();
    for (index, &(name, duration)) in rows.iter().enumerate() {
        activities.push(ActualActivity {
            activity: name.into(),
            from: Tick::new(through),
            to: Tick::new(through + duration),
            opened_by: event(train, through, index as u64),
            closed_by: event(train, through + duration, index as u64 + 1),
        });
        through += duration;
    }
    ActualDuty {
        employee: key(8, employee),
        train,
        assignment,
        assignment_version: 1,
        reported_by: event(train, start, 0),
        released_by: Some(event(train, through, rows.len() as u64)),
        activities,
    }
}

fn rate(employee: u64, hourly: u64, rounding: PayRounding) -> CrewPayRate {
    CrewPayRate {
        id: format!("synthetic-pay-{employee}"),
        version: 1,
        employee: key(8, employee),
        start_cents: 100,
        rounding,
        activities: vec![
            ActivityRate {
                activity: "operating".into(),
                cents_per_hour: hourly,
            },
            ActivityRate {
                activity: "awaiting_transport".into(),
                cents_per_hour: 2400,
            },
        ],
    }
}

#[test]
fn crew_prices_start_and_authored_actual_activity_rates() {
    let actual = duty(
        1,
        10,
        0,
        &[("operating", HOUR / 2), ("awaiting_transport", HOUR / 2)],
    );
    let result = price_crew(
        &[actual],
        &[rate(1, 1800, PayRounding::HalfEven)],
        Tick::new(HOUR),
    )
    .unwrap();
    assert_eq!(result.charges.len(), 3);
    assert_eq!(result.charges.iter().map(|c| c.cents).sum::<i64>(), 2200);
    assert!(result.gaps.is_empty());
    assert!(result.pending.is_empty());
    for charge in &result.charges {
        assert_eq!(charge.earned_at, Tick::new(HOUR));
        assert_eq!(charge.earned_by.t, Tick::new(HOUR));
        assert_eq!(charge.rate_id, "synthetic-pay-1");
        assert_eq!(charge.rate_version, 1);
    }
    eprintln!("start 100 + actual operating 900 + authored transport wait 1200 = 2200 cents");
}

#[test]
fn unfinished_and_future_duties_never_create_payables() {
    let actual = duty(1, 10, 100, &[("operating", HOUR)]);
    let rates = [rate(1, 1800, PayRounding::Floor)];
    let before_report = price_crew(std::slice::from_ref(&actual), &rates, Tick::new(99)).unwrap();
    assert!(before_report.charges.is_empty());
    assert!(before_report.pending.is_empty());
    let before_release =
        price_crew(std::slice::from_ref(&actual), &rates, Tick::new(HOUR + 99)).unwrap();
    assert!(before_release.charges.is_empty());
    assert_eq!(before_release.pending, vec![actual.id()]);
    let mut unfinished = actual.clone();
    unfinished.released_by = None;
    let pending = price_crew(&[unfinished], &rates, Tick::new(HOUR * 10)).unwrap();
    assert!(pending.charges.is_empty());
    assert!(pending.gaps.is_empty());
    assert_eq!(pending.pending, vec![actual.id()]);
    assert_eq!(
        price_crew(&[actual], &rates, Tick::new(HOUR + 100))
            .unwrap()
            .charges
            .len(),
        2
    );
    eprintln!("only actual release at the inclusive horizon recognizes immutable payables");
}

#[test]
fn missing_rates_are_scoped_gaps_not_zero_pay() {
    let actual = duty(
        1,
        10,
        0,
        &[("operating", HOUR), ("awaiting_transport", HOUR)],
    );
    let missing = price_crew(std::slice::from_ref(&actual), &[], Tick::new(2 * HOUR)).unwrap();
    assert!(missing.charges.is_empty());
    assert_eq!(missing.gaps.len(), 1);
    assert_eq!(missing.gaps[0].reason, CrewGapReason::MissingRate);
    let mut instrument = rate(1, 1800, PayRounding::Floor);
    instrument
        .activities
        .retain(|r| r.activity != "awaiting_transport");
    let partial = price_crew(
        std::slice::from_ref(&actual),
        &[instrument.clone()],
        Tick::new(2 * HOUR),
    )
    .unwrap();
    assert_eq!(partial.charges.iter().map(|c| c.cents).sum::<i64>(), 1900);
    assert_eq!(partial.gaps.len(), 1);
    assert_eq!(partial.gaps[0].reason, CrewGapReason::MissingActivityRate);
    assert_eq!(partial.gaps[0].kind, "activity:awaiting_transport");
    instrument.activities.push(ActivityRate {
        activity: "awaiting_transport".into(),
        cents_per_hour: 0,
    });
    let explicit_unpaid = price_crew(&[actual], &[instrument], Tick::new(2 * HOUR)).unwrap();
    assert!(explicit_unpaid.gaps.is_empty());
    assert_eq!(explicit_unpaid.charges, partial.charges);
    eprintln!(
        "missing payroll rows remain gaps; explicit unpaid time differs from a missing basis"
    );
}

#[test]
fn hourly_partitioning_does_not_change_rounding_and_ties_are_even() {
    for (rounding, expected) in [
        (PayRounding::Floor, [0, 1]),
        (PayRounding::Ceiling, [1, 2]),
        (PayRounding::HalfEven, [0, 2]),
    ] {
        for (half_hours, expected) in [1, 3].into_iter().zip(expected) {
            let duration = half_hours * HOUR / 2;
            let whole = duty(1, 10, 0, &[("operating", duration)]);
            let split = duty(
                1,
                10,
                0,
                &[("operating", duration / 2), ("operating", duration / 2)],
            );
            let mut instrument = rate(1, 1, rounding);
            instrument.start_cents = 0;
            let a = price_crew(&[whole], &[instrument.clone()], Tick::new(2 * HOUR)).unwrap();
            let b = price_crew(&[split], &[instrument], Tick::new(2 * HOUR)).unwrap();
            assert_eq!(a.charges.iter().map(|c| c.cents).sum::<i64>(), expected);
            assert_eq!(b.charges.iter().map(|c| c.cents).sum::<i64>(), expected);
            assert_eq!(
                a.charges.first().map(|c| &c.leg),
                b.charges.first().map(|c| &c.leg)
            );
        }
    }
    eprintln!("0.5/1.5-cent ties and split intervals obey the declared single rounding law");
}

#[test]
fn repeated_employee_duties_and_exact_retries_price_once_each() {
    let a = duty(1, 10, 0, &[("operating", HOUR)]);
    let b = duty(1, 11, 2 * HOUR, &[("operating", HOUR)]);
    let c = duty(2, 10, 0, &[("operating", HOUR)]);
    let rates = [
        rate(1, 1800, PayRounding::HalfEven),
        rate(2, 1800, PayRounding::HalfEven),
    ];
    let original = price_crew(
        &[a.clone(), b.clone(), c.clone()],
        &rates,
        Tick::new(4 * HOUR),
    )
    .unwrap();
    let mut reordered = a.clone();
    reordered.activities.reverse();
    let retry = price_crew(
        &[c, b.clone(), reordered, b, a],
        &[rates[1].clone(), rates[0].clone(), rates[0].clone()],
        Tick::new(4 * HOUR),
    )
    .unwrap();
    assert_eq!(retry, original);
    assert_eq!(original.charges.len(), 6);
    assert_eq!(original.charges.iter().map(|c| c.cents).sum::<i64>(), 5700);
    let ids: std::collections::BTreeSet<_> = original.charges.iter().map(|c| &c.leg).collect();
    assert_eq!(ids.len(), 6);
    eprintln!(
        "separate employees and repeated assignments cost independently; retries and input order do not"
    );
}

#[test]
fn changed_duty_or_rate_under_the_same_identity_is_rejected() {
    let a = duty(1, 10, 0, &[("operating", HOUR)]);
    let mut changed = a.clone();
    changed.train = key(2, 20);
    changed.reported_by.target = changed.train;
    changed.released_by.as_mut().unwrap().target = changed.train;
    for row in &mut changed.activities {
        row.opened_by.target = changed.train;
        row.closed_by.target = changed.train;
    }
    assert!(matches!(
        price_crew(&[a, changed], &[], Tick::new(HOUR)),
        Err(CrewPricingError::ConflictingDuty(_))
    ));
    let r = rate(1, 1000, PayRounding::Floor);
    let mut changed = r.clone();
    changed.id = "another-rate".into();
    assert!(matches!(
        price_crew(&[], &[r, changed], Tick::new(0)),
        Err(CrewPricingError::ConflictingRate(_))
    ));
    eprintln!(
        "one duty identity cannot bind two trains and one employee cannot silently select between rates"
    );
}

#[test]
fn shared_rate_identity_pins_terms_across_employees() {
    let a = rate(1, 1000, PayRounding::Floor);
    let mut b = a.clone();
    b.employee = key(8, 2);
    assert!(price_crew(&[], &[a.clone(), b.clone()], Tick::new(0)).is_ok());
    b.start_cents += 1;
    assert!(matches!(
        price_crew(&[], &[a, b], Tick::new(0)),
        Err(CrewPricingError::ConflictingRateIdentity { .. })
    ));
    eprintln!(
        "the same versioned tariff identity must describe identical pay terms for every employee"
    );
}

#[test]
fn overlapping_or_unreleased_employee_duties_are_rejected() {
    let a = duty(1, 10, 0, &[("operating", HOUR)]);
    let b = duty(1, 11, HOUR / 2, &[("operating", HOUR)]);
    assert!(matches!(
        price_crew(&[a.clone(), b], &[], Tick::new(3 * HOUR)),
        Err(CrewPricingError::OverlappingDuties { .. })
    ));
    let adjacent = duty(1, 11, HOUR, &[("operating", HOUR)]);
    assert!(price_crew(&[a.clone(), adjacent], &[], Tick::new(2 * HOUR)).is_ok());
    let mut open = a;
    open.released_by = None;
    assert!(matches!(
        price_crew(
            &[open, duty(1, 11, 2 * HOUR, &[("operating", HOUR)])],
            &[],
            Tick::new(3 * HOUR),
        ),
        Err(CrewPricingError::OverlappingDuties { .. })
    ));
    eprintln!(
        "an employee cannot earn on overlapping assignments or begin another before actual release"
    );
}

#[test]
fn malformed_out_of_scope_or_negative_activity_is_rejected() {
    let valid = duty(1, 10, 0, &[("operating", HOUR)]);
    let mut wrong_kind = valid.clone();
    wrong_kind.employee = key(3, 1);
    let mut negative = valid.clone();
    negative.activities[0].to = Tick::new(-1);
    let mut false_event = valid.clone();
    false_event.activities[0].closed_by.t = Tick::new(HOUR - 1);
    let mut gap = valid.clone();
    gap.activities[0].from = Tick::new(1);
    gap.activities[0].opened_by.t = Tick::new(1);
    let mut release_gap = valid.clone();
    release_gap.released_by = Some(event(valid.train, HOUR + 1, 2));
    let mut overlap = valid.clone();
    overlap.activities.push(valid.activities[0].clone());
    let mut wrong_phase = valid.clone();
    wrong_phase.reported_by.phase = Phase::Decision;
    let mut wrong_target = valid.clone();
    wrong_target.activities[0].closed_by.target = key(2, 99);
    let mut wrong_release = valid.clone();
    wrong_release.released_by.as_mut().unwrap().phase = Phase::Decision;
    for invalid in [
        wrong_kind,
        negative,
        false_event,
        gap,
        release_gap,
        overlap,
        wrong_phase,
        wrong_target,
        wrong_release,
    ] {
        assert!(
            matches!(
                price_crew(&[invalid], &[], Tick::new(2 * HOUR)),
                Err(CrewPricingError::InvalidDuty { .. })
            ),
            "malformed factual journal must not become a payable"
        );
    }
    eprintln!(
        "entity kinds, positive intervals, contiguous report-to-release coverage and causal event times are checked"
    );
}

#[test]
fn zero_rates_emit_no_open_item_and_overflow_keeps_known_components() {
    let actual = duty(1, 10, 0, &[("operating", HOUR)]);
    let mut free = rate(1, 0, PayRounding::Floor);
    free.start_cents = 0;
    let no_charge = price_crew(std::slice::from_ref(&actual), &[free], Tick::new(HOUR)).unwrap();
    assert!(no_charge.charges.is_empty());
    assert!(no_charge.gaps.is_empty());
    let huge = rate(1, u64::MAX, PayRounding::Ceiling);
    let partial = price_crew(&[actual], &[huge], Tick::new(HOUR)).unwrap();
    assert_eq!(partial.charges.len(), 1);
    assert_eq!(partial.charges[0].kind, "start");
    assert_eq!(partial.charges[0].cents, 100);
    assert_eq!(partial.gaps.len(), 1);
    assert_eq!(partial.gaps[0].reason, CrewGapReason::Overflow);
    eprintln!(
        "explicit free work has no open item; an unrepresentable hourly amount never wraps or erases the valid start amount"
    );
}

#[test]
fn accrued_payable_and_actual_cash_remain_separate_in_management() {
    let actual = duty(1, 10, 0, &[("operating", HOUR)]);
    let mut instrument = rate(1, 100, PayRounding::Floor);
    instrument.start_cents = 0;
    let priced = price_crew(&[actual], &[instrument], Tick::new(HOUR)).unwrap();
    let charge = &priced.charges[0];
    let recognized = [Recognition {
        leg: charge.leg.clone(),
        party: "crew:1".into(),
        family: "crew_pay".into(),
        at_ms: charge.earned_at.get(),
        cents: -charge.cents,
    }];
    let management = Management {
        opening_cash_cents: 10_000,
        close_ms: vec![HOUR, HOUR + 2],
        settlements: vec![
            Settlement::CashMoved {
                transfer: "payroll".into(),
                party: "crew:1".into(),
                at_ms: HOUR + 1,
                cents: -100,
            },
            Settlement::CashApplied {
                id: "payroll-application".into(),
                transfer: "payroll".into(),
                leg: charge.leg.clone(),
                at_ms: HOUR + 1,
                cents: 100,
            },
        ],
    };
    let before = frr_ledger::project(&management, &recognized, HOUR).unwrap();
    assert_eq!(before.periods[0].closing_cash_cents, 10_000);
    assert_eq!(before.periods[0].open_items[0].closing_cents, -100);
    let after = frr_ledger::project(&management, &recognized, HOUR + 2).unwrap();
    assert_eq!(after.periods[0], before.periods[0]);
    assert_eq!(after.periods[1].closing_cash_cents, 9900);
    assert_eq!(after.periods[1].open_items[0].closing_cents, 0);
    eprintln!(
        "actual duty release recognizes 100-cent payable; only the later transfer changes cash and prior close is immutable"
    );
}
