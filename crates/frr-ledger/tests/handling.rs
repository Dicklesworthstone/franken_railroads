use frr_core::{
    key::{EntityKey, EntityKindRegistry, EventKey, Phase, RailroadId, YardId},
    time::Tick,
};
use frr_ledger::{
    Management, Recognition, Settlement,
    crew::PayRounding,
    handling::{
        ActualHandling, TerminalHandlingContract, TerminalHandlingGapReason,
        TerminalHandlingPricingError, price_terminal_handling,
    },
};

const HOUR: i64 = 3_600_000;

fn key(kind: u8, serial: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(kind).unwrap(),
        serial,
    )
    .unwrap()
}

fn event(target: EntityKey, phase: Phase, at: i64, sequence: u64) -> EventKey {
    EventKey {
        t: Tick::new(at),
        round: 0,
        phase,
        target,
        origin: target,
        oseq: sequence,
    }
}

fn work(car: u64, train: u64, yard: u32, start: i64, duration: i64, queue: i64) -> ActualHandling {
    let train_key = key(2, train);
    let yard_key = key(1, u64::from(yard));
    let sequence = (train * 100 + car) * 2;
    ActualHandling {
        car: key(3, car),
        train: train_key,
        yard: YardId::new(yard),
        server: 0,
        arrival: event(train_key, Phase::Release, start - queue, 99),
        started: event(yard_key, Phase::Yard, start, sequence),
        completed: Some(event(yard_key, Phase::Yard, start + duration, sequence + 1)),
        work_ms: u64::try_from(duration).unwrap(),
    }
}

fn contract(yard: u32, payer: u32, hourly: u64, rounding: PayRounding) -> TerminalHandlingContract {
    TerminalHandlingContract {
        yard: YardId::new(yard),
        payer: RailroadId::new_checked(payer),
        payee: format!("terminal-supplier-{yard}"),
        id: format!("synthetic-terminal-contract-{yard}"),
        version: 1,
        per_job_cents: 100,
        cents_per_hour: hourly,
        rounding,
    }
}

#[test]
fn completed_service_prices_actual_work_and_preserves_supplier_and_source() {
    let actual = work(1, 10, 2, HOUR, HOUR / 2, HOUR);
    let terms = contract(2, 7, 1800, PayRounding::HalfEven);
    let result = price_terminal_handling(
        &[actual],
        &[terms],
        RailroadId::new_checked(7),
        Tick::new(2 * HOUR),
    )
    .unwrap();
    assert_eq!(result.charges.len(), 2);
    assert_eq!(result.charges[0].kind, "job");
    assert_eq!(result.charges[0].quantity_ms, 0);
    assert_eq!(result.charges[0].cents, 100);
    assert_eq!(result.charges[1].kind, "work");
    assert_eq!(result.charges[1].quantity_ms, 1_800_000);
    assert_eq!(result.charges[1].cents, 900);
    for charge in &result.charges {
        assert_eq!(charge.source, actual);
        assert_eq!(charge.handling, actual.id());
        assert_eq!(charge.payer, RailroadId::new_checked(7));
        assert_eq!(charge.payee, "terminal-supplier-2");
        assert_eq!(charge.contract_id, "synthetic-terminal-contract-2");
        assert_eq!(charge.contract_version, 1);
        assert_eq!(charge.earned_by, actual.completed.unwrap());
        assert_eq!(charge.earned_at, Tick::new(HOUR + HOUR / 2));
    }
    assert!(result.gaps.is_empty());
    assert!(result.pending.is_empty());
    assert!(result.uncontracted.is_empty());
    assert!(result.excluded.is_empty());
    eprintln!(
        "completed contracted handling: fixed 100 + actual half-hour 900; queue hour excluded"
    );
}

#[test]
fn starts_and_completions_respect_horizon_without_forecast_amounts() {
    let actual = work(1, 10, 2, 100, HOUR, 10);
    let terms = [contract(2, 7, 1800, PayRounding::Floor)];
    let carrier = RailroadId::new_checked(7);
    let before = price_terminal_handling(&[actual], &terms, carrier, Tick::new(99)).unwrap();
    assert_eq!(before, Default::default());
    let started = price_terminal_handling(&[actual], &terms, carrier, Tick::new(100)).unwrap();
    assert!(started.charges.is_empty());
    assert!(started.gaps.is_empty());
    assert_eq!(started.pending, vec![actual.id()]);
    let pending = ActualHandling {
        completed: None,
        work_ms: 0,
        ..actual
    };
    assert_eq!(
        started,
        price_terminal_handling(&[pending], &terms, carrier, Tick::new(HOUR * 20)).unwrap()
    );
    let before_completion =
        price_terminal_handling(&[actual], &terms, carrier, Tick::new(HOUR + 99)).unwrap();
    assert_eq!(started, before_completion);
    let completed =
        price_terminal_handling(&[actual], &terms, carrier, Tick::new(HOUR + 100)).unwrap();
    assert_eq!(completed.charges.len(), 2);
    assert!(completed.pending.is_empty());
    eprintln!(
        "inclusive actual start/completion cutoffs; unfinished work never quotes predicted cost"
    );
}

#[test]
fn statistics_without_contracts_and_other_payers_never_become_our_expense() {
    let actual = [
        work(1, 10, 1, 0, HOUR, 0),
        work(2, 20, 2, 0, HOUR, 0),
        work(3, 30, 3, 0, HOUR, 0),
    ];
    let terms = [
        contract(2, 7, 1800, PayRounding::Floor),
        contract(3, 9, 1800, PayRounding::Floor),
    ];
    for at in [0, HOUR] {
        let result =
            price_terminal_handling(&actual, &terms, RailroadId::new_checked(7), Tick::new(at))
                .unwrap();
        assert_eq!(result.uncontracted, vec![actual[0].id()]);
        assert_eq!(result.excluded, vec![actual[2].id()]);
        assert!(result.gaps.is_empty());
        if at == 0 {
            assert_eq!(result.pending, vec![actual[1].id()]);
            assert!(result.charges.is_empty());
        } else {
            assert!(result.pending.is_empty());
            assert_eq!(result.charges.len(), 2);
            assert!(
                result
                    .charges
                    .iter()
                    .all(|charge| charge.handling == actual[1].id())
            );
        }
    }
    eprintln!(
        "missing agreement remains statistic-only; only the explicitly named payer incurs cost"
    );
}

#[test]
fn duplicates_and_permutations_preserve_charges_and_physical_leg_identity() {
    let first = work(1, 10, 2, 0, HOUR / 2, 0);
    let second = work(2, 20, 2, HOUR / 2, HOUR / 2, 0);
    let terms = contract(2, 7, 1800, PayRounding::HalfEven);
    let carrier = RailroadId::new_checked(7);
    let expected = price_terminal_handling(
        &[first, second],
        std::slice::from_ref(&terms),
        carrier,
        Tick::new(HOUR),
    )
    .unwrap();
    let repeated = price_terminal_handling(
        &[second, first, second, first],
        &[terms.clone(), terms.clone()],
        carrier,
        Tick::new(HOUR * 2),
    )
    .unwrap();
    assert_eq!(expected, repeated);
    assert_eq!(expected.charges.len(), 4);
    assert_ne!(expected.charges[0].leg, expected.charges[2].leg);
    let new_version = TerminalHandlingContract {
        version: 2,
        per_job_cents: 200,
        ..terms
    };
    let repriced =
        price_terminal_handling(&[first, second], &[new_version], carrier, Tick::new(HOUR))
            .unwrap();
    assert_eq!(
        expected
            .charges
            .iter()
            .map(|row| &row.leg)
            .collect::<Vec<_>>(),
        repriced
            .charges
            .iter()
            .map(|row| &row.leg)
            .collect::<Vec<_>>(),
    );
    assert_ne!(expected.charges[0].cents, repriced.charges[0].cents);
    eprintln!(
        "replay/order duplicates fold once; contract revisions cannot mint a second physical cost leg"
    );
}

#[test]
fn complete_arrival_identity_distinguishes_later_visits_and_shared_train_arrivals() {
    let first = work(1, 10, 2, 0, 10, 0);
    let mut same_arrival = work(2, 10, 2, 10, 10, 10);
    same_arrival.arrival = first.arrival;
    let mut later_visit = work(1, 10, 2, 30, 10, 0);
    later_visit.arrival.oseq += 1;
    later_visit.started.oseq += 1000;
    later_visit.completed.as_mut().unwrap().oseq += 1000;
    let terms = [contract(2, 7, 0, PayRounding::Floor)];
    let result = price_terminal_handling(
        &[later_visit, same_arrival, first],
        &terms,
        RailroadId::new_checked(7),
        Tick::new(40),
    )
    .unwrap();
    assert_eq!(result.charges.len(), 3);
    let unique: std::collections::BTreeSet<_> = result.charges.iter().map(|row| &row.leg).collect();
    assert_eq!(unique.len(), 3);
    eprintln!("different cars on one arrival and later visits retain distinct economic legs");
}

#[test]
fn conflicting_contracts_observations_and_reused_events_reject_the_call() {
    let actual = work(1, 10, 2, 0, HOUR, 0);
    let terms = contract(2, 7, 1800, PayRounding::Floor);
    let carrier = RailroadId::new_checked(7);
    let changed_terms = TerminalHandlingContract {
        cents_per_hour: 1900,
        ..terms.clone()
    };
    assert!(matches!(
        price_terminal_handling(
            &[actual],
            &[terms.clone(), changed_terms],
            carrier,
            Tick::new(HOUR)
        ),
        Err(TerminalHandlingPricingError::ConflictingContractIdentity { .. })
    ));
    let another_contract = TerminalHandlingContract {
        id: "another-agreement".into(),
        ..terms.clone()
    };
    assert!(matches!(
        price_terminal_handling(
            &[actual],
            &[terms.clone(), another_contract],
            carrier,
            Tick::new(HOUR)
        ),
        Err(TerminalHandlingPricingError::ConflictingContract(_))
    ));
    let changed_work = ActualHandling {
        server: 1,
        ..actual
    };
    assert!(matches!(
        price_terminal_handling(
            &[actual, changed_work],
            std::slice::from_ref(&terms),
            carrier,
            Tick::new(HOUR)
        ),
        Err(TerminalHandlingPricingError::ConflictingHandling(_))
    ));
    let reused_event = ActualHandling {
        car: key(3, 2),
        server: 1,
        ..actual
    };
    assert!(matches!(
        price_terminal_handling(&[actual, reused_event], &[terms], carrier, Tick::new(HOUR)),
        Err(TerminalHandlingPricingError::ReusedHandlingEvent { .. })
    ));
    eprintln!(
        "pinned contract terms, exact physical facts and terminal event identities cannot conflict"
    );
}

#[test]
fn malformed_evidence_and_overlapping_server_work_are_not_billable() {
    let actual = work(1, 10, 2, 100, HOUR, 10);
    let terms = [contract(2, 7, 1800, PayRounding::Floor)];
    let carrier = RailroadId::new_checked(7);
    let mut bad_duration = actual;
    bad_duration.work_ms += 1;
    let mut wrong_yard = actual;
    wrong_yard.yard = YardId::new(3);
    let mut early_start = actual;
    early_start.started.t = Tick::new(89);
    let mut wrong_arrival = actual;
    wrong_arrival.arrival.phase = Phase::Movement;
    let forecast_quantity = ActualHandling {
        completed: None,
        ..actual
    };
    for bad in [
        bad_duration,
        wrong_yard,
        early_start,
        wrong_arrival,
        forecast_quantity,
    ] {
        assert!(matches!(
            price_terminal_handling(&[bad], &terms, carrier, Tick::new(HOUR * 2)),
            Err(TerminalHandlingPricingError::InvalidHandling { .. })
        ));
    }
    let overlap = work(2, 20, 2, HOUR / 2, HOUR, 0);
    assert!(matches!(
        price_terminal_handling(&[actual, overlap], &terms, carrier, Tick::new(HOUR * 2)),
        Err(TerminalHandlingPricingError::OverlappingHandling { .. })
    ));
    let parallel = ActualHandling {
        server: 1,
        ..overlap
    };
    assert_eq!(
        price_terminal_handling(&[actual, parallel], &terms, carrier, Tick::new(HOUR * 2))
            .unwrap()
            .charges
            .len(),
        4
    );
    eprintln!(
        "chronology, actual elapsed work, event scope and server exclusivity checked; parallel servers remain valid"
    );
}

#[test]
fn round_at_each_job() {
    // At 3600 cents/hour the three jobs cost 0.499, 0.5 and 0.501 cents.
    // Rounding their sum instead would charge two cents under half-even.
    let actual = [
        work(1, 10, 2, 1000, 499, 100),
        work(2, 10, 2, 2000, 500, 200),
        work(3, 10, 2, 3000, 501, 300),
    ];
    for (mode, expected) in [
        (PayRounding::Floor, [0, 0, 0]),
        (PayRounding::Ceiling, [1, 1, 1]),
        (PayRounding::HalfEven, [0, 0, 1]),
    ] {
        let terms = contract(2, 7, 3600, mode);
        let priced = price_terminal_handling(
            &actual,
            &[terms.clone(), terms],
            RailroadId::new_checked(7),
            Tick::new(3501),
        )
        .unwrap();
        assert!(priced.gaps.is_empty() && priced.pending.is_empty());
        for (job, cents) in actual.iter().zip(expected) {
            let charges = priced
                .charges
                .iter()
                .filter(|line| line.source == *job)
                .collect::<Vec<_>>();
            assert_eq!(charges.len(), if cents == 0 { 1 } else { 2 });
            assert_eq!((charges[0].kind.as_str(), charges[0].cents), ("job", 100));
            if cents != 0 {
                assert_eq!(
                    (
                        charges[1].kind.as_str(),
                        charges[1].quantity_ms,
                        charges[1].cents
                    ),
                    ("work", job.work_ms, cents)
                );
            }
            eprintln!(
                "{mode:?} job={:?} actual_ms={} hourly_cents={cents}",
                job.id(),
                job.work_ms
            );
        }
    }
}

#[test]
fn rounding_free_components_and_overflow_are_explicit_and_scoped() {
    let half_hour = work(1, 10, 2, 0, HOUR / 2, 0);
    let carrier = RailroadId::new_checked(7);
    for (rounding, hourly, expected) in [
        (PayRounding::Floor, 1, 0),
        (PayRounding::Ceiling, 1, 1),
        (PayRounding::HalfEven, 1, 0),
        (PayRounding::HalfEven, 3, 2),
        (PayRounding::HalfEven, 5, 2),
    ] {
        let terms = TerminalHandlingContract {
            per_job_cents: 0,
            ..contract(2, 7, hourly, rounding)
        };
        let result =
            price_terminal_handling(&[half_hour], &[terms], carrier, Tick::new(HOUR)).unwrap();
        assert_eq!(
            result.charges.iter().map(|row| row.cents).sum::<i64>(),
            expected
        );
        assert!(result.gaps.is_empty());
    }
    let full_hour = work(1, 10, 2, 0, HOUR, 0);
    let hourly_overflow = contract(2, 7, u64::MAX, PayRounding::Ceiling);
    let result =
        price_terminal_handling(&[full_hour], &[hourly_overflow], carrier, Tick::new(HOUR))
            .unwrap();
    assert_eq!(result.charges.len(), 1);
    assert_eq!(result.charges[0].kind, "job");
    assert_eq!(result.gaps.len(), 1);
    assert_eq!(result.gaps[0].kind, "work");
    assert_eq!(result.gaps[0].reason, TerminalHandlingGapReason::Overflow);
    let job_overflow = TerminalHandlingContract {
        per_job_cents: u64::MAX,
        ..contract(2, 7, 1800, PayRounding::Floor)
    };
    let result =
        price_terminal_handling(&[full_hour], &[job_overflow], carrier, Tick::new(HOUR)).unwrap();
    assert_eq!(result.charges.len(), 1);
    assert_eq!(result.charges[0].kind, "work");
    assert_eq!(result.gaps[0].kind, "job");
    let free = TerminalHandlingContract {
        per_job_cents: 0,
        ..contract(2, 7, 0, PayRounding::Floor)
    };
    assert_eq!(
        price_terminal_handling(&[full_hour], &[free], carrier, Tick::new(HOUR)).unwrap(),
        Default::default()
    );
    eprintln!(
        "all three rounding laws, half-even parity, explicit free rates and isolated component overflow checked"
    );
}

#[test]
fn earned_handling_is_a_payable_until_an_actual_cash_transfer_and_allocation() {
    let actual = work(1, 10, 2, 0, HOUR, 0);
    let terms = TerminalHandlingContract {
        cents_per_hour: 0,
        per_job_cents: 1000,
        ..contract(2, 7, 0, PayRounding::Floor)
    };
    let priced = price_terminal_handling(
        &[actual],
        &[terms],
        RailroadId::new_checked(7),
        Tick::new(HOUR),
    )
    .unwrap();
    let charge = &priced.charges[0];
    let items = [Recognition {
        leg: charge.leg.clone(),
        party: charge.payee.clone(),
        family: "terminal_handling".into(),
        at_ms: charge.earned_at.get(),
        cents: -charge.cents,
    }];
    let management = Management {
        opening_cash_cents: 5000,
        close_ms: vec![HOUR],
        settlements: vec![],
    };
    let earned = frr_ledger::project(&management, &items, HOUR).unwrap();
    assert_eq!(earned.periods[0].closing_cash_cents, 5000);
    assert_eq!(earned.periods[0].open_items[0].closing_cents, -1000);
    let mut settled = management;
    settled.settlements = vec![
        Settlement::CashMoved {
            transfer: "terminal-payment".into(),
            party: charge.payee.clone(),
            at_ms: HOUR + 1,
            cents: -1000,
        },
        Settlement::CashApplied {
            id: "pay-terminal-job".into(),
            transfer: "terminal-payment".into(),
            leg: charge.leg.clone(),
            at_ms: HOUR + 2,
            cents: 1000,
        },
    ];
    let later = frr_ledger::project(&settled, &items, HOUR + 2).unwrap();
    assert_eq!(later.periods[0], earned.periods[0]);
    assert_eq!(later.periods[1].closing_cash_cents, 4000);
    assert_eq!(later.periods[1].payments_cents, 1000);
    assert_eq!(later.periods[1].open_items[0].closing_cents, 0);
    eprintln!(
        "actual completion recognizes expense/payable; only the later transfer moves cash and close stays immutable"
    );
}
