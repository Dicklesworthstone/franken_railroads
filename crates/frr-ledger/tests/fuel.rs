use frr_core::{
    key::{EntityKey, EntityKindRegistry, EventKey, Phase},
    time::Tick,
};
use frr_ledger::{
    Management, Settlement,
    fuel::{
        CostCentreRule, FuelAttribution, FuelContext, FuelError, FuelFact, FuelGapKind,
        FuelLocation, FuelPeriod, FuelSite, OpeningLot, SupplyPrice, fuel_fold,
    },
    project,
};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
}

fn event(at: i64, sequence: u64) -> EventKey {
    EventKey {
        t: Tick::new(at),
        round: 0,
        phase: Phase::Observe,
        target: key(1, 1),
        origin: key(1, 1),
        oseq: sequence,
    }
}

fn context() -> FuelContext {
    FuelContext {
        opening_at: Tick::new(0),
        locations: vec![
            FuelLocation::Pad(1),
            FuelLocation::Pad(2),
            FuelLocation::Locomotive(key(7, 101)),
            FuelLocation::Locomotive(key(7, 102)),
        ],
        period_ends: vec![Tick::new(100), Tick::new(200)],
        cost_centres: Vec::new(),
    }
}

fn price(id: &str, cents: Option<u64>) -> SupplyPrice {
    SupplyPrice {
        receipt: id.into(),
        supplier: "fuel-supplier".into(),
        total_cents: cents,
    }
}

fn acquire(id: &str, ml: u64, at: i64) -> FuelFact {
    FuelFact::Acquired {
        id: id.into(),
        pad: 1,
        millilitres: ml,
        committed_by: event(at, 1),
    }
}

fn refuel(id: &str, loco: u64, ml: u64, at: i64) -> FuelFact {
    FuelFact::Refuelled {
        id: id.into(),
        pad: 1,
        locomotive: key(7, loco),
        millilitres: ml,
        committed_by: event(at, 2),
    }
}

fn burn(loco: u64, ml: u64, from: i64, to: i64) -> FuelFact {
    FuelFact::Consumed {
        locomotive: key(7, loco),
        train: Some(key(2, 1)),
        site: FuelSite::OnLine(1),
        from: Tick::new(from),
        to: Tick::new(to),
        millilitres: ml,
        committed_by: event(to, loco),
    }
}

fn opening(loco: u64, ml: u64, cents: Option<u64>) -> OpeningLot {
    OpeningLot {
        id: format!("opening:locomotive:{loco}"),
        location: FuelLocation::Locomotive(key(7, loco)),
        millilitres: ml,
        total_cents: cents,
        acquired_by: event(0, loco),
    }
}

fn full_facts() -> Vec<FuelFact> {
    vec![
        acquire("1", 100_000, 10),
        refuel("2", 101, 100_000, 20),
        burn(101, 40_000, 30, 100),
        burn(101, 10_000, 100, 150),
    ]
}

#[test]
fn purchase_transfer_consumption_and_actual_payment_have_distinct_effects() {
    let fold = fuel_fold(
        &[],
        &[price("1", Some(20_000))],
        &full_facts(),
        &context(),
        Tick::new(200),
    )
    .unwrap();
    assert!(fold.complete);
    assert_eq!(fold.totals.acquired.millilitres, 100_000);
    assert_eq!(fold.totals.consumed.millilitres, 50_000);
    assert_eq!(fold.totals.consumed.total_cents, Some(10_000));
    assert_eq!(fold.totals.closing.millilitres, 50_000);
    assert_eq!(fold.totals.closing.total_cents, Some(10_000));
    assert_eq!(
        fold.issues
            .iter()
            .map(|row| row.value.total_cents)
            .collect::<Vec<_>>(),
        vec![Some(8_000), Some(2_000)]
    );
    assert_eq!(fold.groups.len(), 2);
    assert_eq!(
        fold.groups[0].period,
        FuelPeriod {
            after: None,
            through: Some(Tick::new(100))
        }
    );
    assert_eq!(fold.groups[0].value.total_cents, Some(8_000));
    assert_eq!(fold.groups[1].value.total_cents, Some(2_000));
    assert_eq!(fold.payables.len(), 1);
    assert_eq!(fold.payables[0].leg, "fuel:supply:1");
    assert_eq!(fold.payables[0].cents, -20_000);
    let mut management = Management {
        opening_cash_cents: 50_000,
        close_ms: vec![100],
        settlements: Vec::new(),
    };
    let unpaid = project(&management, &fold.payables, 200).unwrap();
    assert_eq!(unpaid.periods[0].closing_cash_cents, 50_000);
    assert_eq!(unpaid.periods[1].closing_cash_cents, 50_000);
    assert_eq!(unpaid.periods[1].open_items[0].closing_cents, -20_000);
    management.settlements = vec![
        Settlement::CashMoved {
            transfer: "wire1".into(),
            party: "fuel-supplier".into(),
            at_ms: 160,
            cents: -20_000,
        },
        Settlement::CashApplied {
            id: "allocation1".into(),
            transfer: "wire1".into(),
            leg: "fuel:supply:1".into(),
            at_ms: 160,
            cents: 20_000,
        },
    ];
    let paid = project(&management, &fold.payables, 200).unwrap();
    assert_eq!(paid.periods[0], unpaid.periods[0]);
    assert_eq!(paid.periods[1].closing_cash_cents, 30_000);
    assert_eq!(paid.periods[1].open_items[0].closing_cents, 0);
    assert_eq!(paid.periods[1].payments_cents, 20_000);
    eprintln!(
        "100 L purchase -> 50 L / 10000 cents expense, 50 L stock; only actual wire moved cash"
    );
}

#[test]
fn retries_and_input_permutations_preserve_stock_payables_and_line_set_digests() {
    let facts = full_facts();
    let prices = vec![price("1", Some(20_000))];
    let expected = fuel_fold(&[], &prices, &facts, &context(), Tick::new(200)).unwrap();
    let mut retried = facts.clone();
    retried.extend(facts.iter().rev().cloned());
    retried.rotate_left(3);
    let actual = fuel_fold(
        &[],
        &[prices[0].clone(), prices[0].clone()],
        &retried,
        &context(),
        Tick::new(200),
    )
    .unwrap();
    assert_eq!(actual, expected);
    let mut changed = facts.clone();
    changed.push(acquire("1", 99_000, 10));
    assert!(matches!(
        fuel_fold(&[], &prices, &changed, &context(), Tick::new(200)),
        Err(FuelError::ConflictingIdentity(_))
    ));
    eprintln!(
        "permutation and exact retries preserve every output including canonical group digests"
    );
}

#[test]
fn one_cent_three_units_survives_transfer_partition_and_book_cut() {
    let facts = vec![
        acquire("1", 3, 10),
        refuel("r1", 101, 1, 20),
        burn(101, 1, 30, 40),
        refuel("r2", 102, 2, 50),
        burn(102, 1, 60, 100),
        burn(102, 1, 100, 110),
    ];
    let fold = fuel_fold(
        &[],
        &[price("1", Some(1))],
        &facts,
        &context(),
        Tick::new(200),
    )
    .unwrap();
    assert!(fold.complete);
    assert_eq!(
        fold.issues
            .iter()
            .map(|row| row.value.total_cents)
            .collect::<Vec<_>>(),
        vec![Some(0), Some(0), Some(1)]
    );
    assert_eq!(fold.transfers[1].fragments[0].from_ml, 1);
    assert_eq!(fold.issues[2].fragments[0].from_ml, 2);
    assert_eq!(fold.issues[2].fragments[0].to_ml, 3);
    assert_eq!(fold.groups[0].value.total_cents, Some(0));
    assert_eq!(fold.groups[1].value.total_cents, Some(1));
    assert_eq!(fold.totals.closing.total_cents, Some(0));
    let unpartitioned = fuel_fold(
        &[],
        &[price("1", Some(1))],
        &[
            acquire("1", 3, 10),
            refuel("all", 101, 3, 20),
            burn(101, 3, 30, 100),
        ],
        &context(),
        Tick::new(200),
    )
    .unwrap();
    assert_eq!(fold.totals, unpartitioned.totals);
    assert_eq!(fold.payables, unpartitioned.payables);
    eprintln!(
        "cumulative floor offsets preserve the last cent across two locomotive tanks and book periods"
    );
}

#[test]
fn fifo_uses_original_acquisition_order_and_retains_pad_provenance() {
    let mut old = opening(101, 10, Some(100));
    old.id = "old-pad".into();
    old.location = FuelLocation::Pad(1);
    old.acquired_by = event(-20, 1);
    let mut newer = opening(101, 10, Some(300));
    newer.acquired_by = event(-10, 1);
    let fold = fuel_fold(
        &[newer, old],
        &[],
        &[refuel("later-transfer", 101, 10, 10), burn(101, 5, 20, 30)],
        &context(),
        Tick::new(40),
    )
    .unwrap();
    assert_eq!(fold.issues[0].value.total_cents, Some(50));
    assert_eq!(fold.issues[0].fragments[0].originating_pad, Some(1));
    assert_eq!(fold.totals.closing.total_cents, Some(350));
    assert!(fold.payables.is_empty());
    eprintln!(
        "older pad lot remains FIFO-first after a later refuel into a tank with newer opening stock"
    );
}

#[test]
fn missing_basis_and_free_fuel_are_distinct_and_known_subtotals_survive() {
    let facts = vec![
        acquire("unknown", 10, 10),
        acquire("known", 10, 20),
        refuel("both", 101, 20, 30),
        burn(101, 15, 40, 50),
    ];
    let fold = fuel_fold(
        &[],
        &[price("known", Some(100))],
        &facts,
        &context(),
        Tick::new(60),
    )
    .unwrap();
    assert!(!fold.complete);
    assert_eq!(fold.totals.consumed.millilitres, 15);
    assert_eq!(fold.totals.consumed.known_cents, Some(50));
    assert_eq!(fold.totals.consumed.total_cents, None);
    assert_eq!(fold.totals.closing.total_cents, Some(50));
    assert!(
        fold.gaps
            .iter()
            .any(|gap| gap.kind == FuelGapKind::MissingPrice)
    );
    assert!(
        fold.gaps
            .iter()
            .any(|gap| gap.kind == FuelGapKind::MissingBasis)
    );
    assert_eq!(fold.payables.len(), 1);
    let free = fuel_fold(
        &[],
        &[price("unknown", Some(0)), price("known", Some(100))],
        &facts,
        &context(),
        Tick::new(60),
    )
    .unwrap();
    assert!(free.complete);
    assert_eq!(free.totals.consumed.total_cents, Some(50));
    assert_eq!(free.payables.len(), 1);
    eprintln!(
        "unpriced physical stock remains visible; explicit zero price is the only free-fuel case"
    );
}

#[test]
fn non_train_work_requires_authored_cost_centre_without_losing_known_expense() {
    let mut fact = burn(101, 4, 10, 20);
    if let FuelFact::Consumed { train, .. } = &mut fact {
        *train = None;
    }
    let lots = vec![opening(101, 10, Some(100))];
    let unmapped = fuel_fold(&lots, &[], &[fact.clone()], &context(), Tick::new(30)).unwrap();
    assert_eq!(unmapped.totals.consumed.total_cents, Some(40));
    assert!(unmapped.groups.is_empty());
    assert!(
        unmapped
            .gaps
            .iter()
            .any(|gap| gap.kind == FuelGapKind::Attribution)
    );
    let mut mapped = context();
    mapped.cost_centres.push(CostCentreRule {
        site: FuelSite::OnLine(1),
        cost_centre: "light-engine".into(),
    });
    let mapped = fuel_fold(&lots, &[], &[fact], &mapped, Tick::new(30)).unwrap();
    assert!(mapped.complete);
    assert_eq!(
        mapped.groups[0].attribution,
        FuelAttribution::CostCentre("light-engine".into())
    );
    assert_eq!(mapped.groups[0].value.total_cents, Some(40));
    eprintln!(
        "light-engine/site attribution needs an explicit cost-centre rule, never a guessed train"
    );
}

#[test]
fn unsplit_period_straddle_is_a_gap_and_exact_meter_boundary_resolves_it() {
    let lots = vec![opening(101, 10, Some(100))];
    let unsplit = fuel_fold(
        &lots,
        &[],
        &[burn(101, 6, 90, 110)],
        &context(),
        Tick::new(120),
    )
    .unwrap();
    assert_eq!(unsplit.issues[0].period, None);
    assert!(unsplit.groups.is_empty());
    assert_eq!(unsplit.totals.consumed.total_cents, Some(60));
    assert!(
        unsplit
            .gaps
            .iter()
            .any(|gap| gap.kind == FuelGapKind::MonthSplit)
    );
    let split = fuel_fold(
        &lots,
        &[],
        &[burn(101, 3, 90, 100), burn(101, 3, 100, 110)],
        &context(),
        Tick::new(120),
    )
    .unwrap();
    assert!(split.complete);
    assert_eq!(split.groups.len(), 2);
    assert_eq!(split.groups[0].value.total_cents, Some(30));
    assert_eq!(split.groups[1].value.total_cents, Some(30));
    assert_eq!(split.totals, unsplit.totals);
    eprintln!(
        "straddling actual episode keeps its cost but has no guessed month; committed meter split resolves it"
    );
}

#[test]
fn prefixes_hide_future_facts_even_malformed_ones_and_accept_future_price_cards() {
    let mut facts = full_facts();
    facts.push(FuelFact::Acquired {
        id: "".into(),
        pad: 0,
        millilitres: 0,
        committed_by: event(500, 1),
    });
    let prices = vec![price("1", Some(20_000)), price("future", Some(99))];
    let early = fuel_fold(&[], &prices, &facts, &context(), Tick::new(9)).unwrap();
    assert!(early.complete);
    assert!(early.acquisitions.is_empty());
    assert!(early.payables.is_empty());
    assert_eq!(early.stocks.len(), 4);
    let acquired = fuel_fold(&[], &prices, &facts, &context(), Tick::new(10)).unwrap();
    assert_eq!(acquired.payables.len(), 1);
    assert!(acquired.transfers.is_empty());
    assert!(acquired.issues.is_empty());
    let through_first = fuel_fold(&[], &prices, &facts, &context(), Tick::new(100)).unwrap();
    assert_eq!(through_first.issues.len(), 1);
    assert_eq!(through_first.totals.consumed.total_cents, Some(8_000));
    let complete = fuel_fold(&[], &prices, &facts, &context(), Tick::new(200)).unwrap();
    assert_eq!(through_first.issues, complete.issues[..1]);
    assert!(fuel_fold(&[], &prices, &facts, &context(), Tick::new(500)).is_err());
    eprintln!(
        "commitment horizon hides future physical, financial and malformed rows until their event"
    );
}

#[test]
fn overdraw_postdated_stock_and_overlapping_intervals_are_rejected() {
    let lots = vec![opening(101, 10, Some(100))];
    assert!(matches!(
        fuel_fold(
            &lots,
            &[],
            &[burn(101, 11, 10, 20)],
            &context(),
            Tick::new(30)
        ),
        Err(FuelError::Overdraw { .. })
    ));
    assert!(matches!(
        fuel_fold(
            &[],
            &[price("1", Some(100))],
            &[
                acquire("1", 10, 10),
                refuel("r", 101, 10, 30),
                burn(101, 5, 20, 50)
            ],
            &context(),
            Tick::new(60)
        ),
        Err(FuelError::PostdatedStock { .. })
    ));
    assert!(matches!(
        fuel_fold(
            &lots,
            &[],
            &[burn(101, 3, 10, 30), burn(101, 3, 20, 40)],
            &context(),
            Tick::new(50)
        ),
        Err(FuelError::OverlappingConsumption { .. })
    ));
    assert!(matches!(
        fuel_fold(
            &[],
            &[],
            &[refuel("r", 101, 1, 10)],
            &context(),
            Tick::new(20)
        ),
        Err(FuelError::Overdraw { .. })
    ));
    eprintln!(
        "no inventory overdraft, backdated use of a later refuel, or overlapping loco meters"
    );
}

#[test]
fn malformed_locations_intervals_and_conflicting_identifiers_are_rejected() {
    let lots = vec![opening(101, 10, Some(100))];
    let mut unknown = burn(999, 1, 10, 20);
    assert!(matches!(
        fuel_fold(&lots, &[], &[unknown.clone()], &context(), Tick::new(30)),
        Err(FuelError::UnknownLocation(_))
    ));
    if let FuelFact::Consumed { locomotive, .. } = &mut unknown {
        *locomotive = key(2, 1);
    }
    assert!(matches!(
        fuel_fold(&lots, &[], &[unknown], &context(), Tick::new(30)),
        Err(FuelError::InvalidInput { .. })
    ));
    let mut uncommitted = burn(101, 1, 10, 20);
    if let FuelFact::Consumed { to, .. } = &mut uncommitted {
        *to = Tick::new(19);
    }
    assert!(fuel_fold(&lots, &[], &[uncommitted], &context(), Tick::new(30)).is_err());
    assert!(
        fuel_fold(
            &lots,
            &[],
            &[burn(101, 1, 10, 10)],
            &context(),
            Tick::new(30)
        )
        .is_err()
    );
    assert!(
        fuel_fold(
            &[],
            &[],
            &[acquire("zero", 0, 10)],
            &context(),
            Tick::new(30)
        )
        .is_err()
    );
    let mut conflict = lots[0].clone();
    conflict.total_cents = Some(101);
    assert!(matches!(
        fuel_fold(
            &[lots[0].clone(), conflict],
            &[],
            &[],
            &context(),
            Tick::new(30)
        ),
        Err(FuelError::ConflictingIdentity(_))
    ));
    assert!(matches!(
        fuel_fold(
            &[],
            &[price("a", Some(1)), price("a", Some(2))],
            &[],
            &context(),
            Tick::new(30)
        ),
        Err(FuelError::ConflictingIdentity(_))
    ));
    assert!(matches!(
        fuel_fold(
            &[],
            &[price("a", Some(1)), price("b", Some(1))],
            &[acquire("a", 1, 10), acquire("b", 1, 10)],
            &context(),
            Tick::new(30)
        ),
        Err(FuelError::ConflictingEvent(_))
    ));
    let mut negative = serde_json::to_value(acquire("negative", 1, 10)).unwrap();
    negative["millilitres"] = serde_json::json!(-1);
    assert!(serde_json::from_value::<FuelFact>(negative).is_err());
    eprintln!(
        "invalid identities, locations, events and negative serialized quantities cannot become priced facts"
    );
}

#[test]
fn monetary_overflow_keeps_physical_quantities_without_a_fabricated_payable() {
    let facts = vec![
        acquire("huge", 1, 10),
        refuel("r", 101, 1, 20),
        burn(101, 1, 30, 40),
    ];
    let fold = fuel_fold(
        &[],
        &[price("huge", Some(u64::MAX))],
        &facts,
        &context(),
        Tick::new(50),
    )
    .unwrap();
    assert_eq!(fold.totals.acquired.millilitres, 1);
    assert_eq!(fold.totals.consumed.millilitres, 1);
    assert_eq!(fold.totals.consumed.known_cents, None);
    assert_eq!(fold.totals.consumed.total_cents, None);
    assert_eq!(fold.groups[0].value.known_cents, None);
    assert_eq!(fold.totals.closing.total_cents, Some(0));
    assert!(fold.payables.is_empty());
    assert!(
        fold.gaps
            .iter()
            .any(|gap| gap.kind == FuelGapKind::Overflow)
    );
    let sum = fuel_fold(
        &[
            opening(101, 1, Some(i64::MAX as u64)),
            opening(102, 1, Some(i64::MAX as u64)),
        ],
        &[],
        &[],
        &context(),
        Tick::new(0),
    )
    .unwrap();
    assert_eq!(sum.totals.closing.millilitres, 2);
    assert_eq!(sum.totals.closing.known_cents, None);
    assert!(
        sum.gaps
            .iter()
            .any(|gap| gap.source == "total:closing" && gap.kind == FuelGapKind::Overflow)
    );
    assert!(matches!(
        fuel_fold(
            &[opening(101, u64::MAX, Some(0)), opening(102, 1, Some(0))],
            &[],
            &[],
            &context(),
            Tick::new(0)
        ),
        Err(FuelError::QuantityOverflow)
    ));
    eprintln!(
        "monetary overflow exposes null value with exact stock; quantity overflow is a typed refusal"
    );
}

#[test]
fn one_meter_event_can_commit_multiple_locomotives_without_identity_collision() {
    let lots = vec![opening(101, 10, Some(100)), opening(102, 10, Some(200))];
    let first = burn(101, 2, 10, 20);
    let mut second = burn(102, 3, 10, 20);
    if let FuelFact::Consumed { committed_by, .. } = &mut second {
        *committed_by = first.committed_by();
    }
    let expected = fuel_fold(
        &lots,
        &[],
        &[first.clone(), second.clone()],
        &context(),
        Tick::new(30),
    )
    .unwrap();
    let permuted = fuel_fold(
        &[lots[1].clone(), lots[0].clone(), lots[1].clone()],
        &[],
        &[second.clone(), first.clone(), second],
        &context(),
        Tick::new(30),
    )
    .unwrap();
    assert_eq!(expected, permuted);
    assert_eq!(expected.issues.len(), 2);
    assert_ne!(expected.issues[0].id, expected.issues[1].id);
    assert_eq!(expected.totals.consumed.total_cents, Some(80));
    assert_eq!(expected.groups.len(), 1);
    assert_eq!(expected.groups[0].value.millilitres, 5);
    eprintln!(
        "consumption identity includes locomotive as well as committing event; one meter batch costs both"
    );
}

#[test]
fn zero_quantized_burn_is_a_real_zero_and_does_not_create_stock_or_cash() {
    let fold = fuel_fold(&[], &[], &[burn(101, 0, 10, 20)], &context(), Tick::new(30)).unwrap();
    assert!(fold.complete);
    assert_eq!(fold.issues.len(), 1);
    assert_eq!(fold.issues[0].value.total_cents, Some(0));
    assert!(fold.issues[0].fragments.is_empty());
    assert!(fold.payables.is_empty());
    assert_eq!(fold.totals.consumed.millilitres, 0);
    assert_eq!(fold.totals.closing.millilitres, 0);
    eprintln!(
        "a short committed interval may meter zero; it neither invents consumption nor needs a price"
    );
}
