use super::*;

fn contract() -> RateCard {
    serde_json::from_str(
        r#"{
        "linehaul":{"basis":"per_car","cents":110000},
        "escalator":{"base":1000,"current":1032,"excludes_fuel":true},
        "fuel":{"applicability":"regulated","weekly_mills":[3249,3250,3249,3250],
                "strike_mills":3000,"step_mills":50,
                "basis":{"kind":"per_mile","miles":200,"cents_per_step":1}},
        "demurrage":{"serving_class":"class_iii","notice_ms":-1,"free_hours":48,
                     "first_days":4,"first_cents":5000,"later_cents":10000}
    }"#,
    )
    .unwrap()
}

#[test]
fn tariff_item_ceiling_minimum() {
    let mut card = contract();
    card.fuel = None;
    card.escalator = None;
    for (weight_kg, tons, cents) in [
        (70_400, 80, 120_000),
        (80_000, 80, 120_000),
        (80_001, 81, 121_500),
        (95_200, 96, 144_000),
    ] {
        card.linehaul = Some(RateBasis::PerTon {
            cents: 1500,
            weight_kg,
            minimum_tons: 80,
        });
        let bill = price_episode(&card, None);
        assert_eq!(bill.lines[0].basis, BilledBasis::Tons { tons });
        assert_eq!(bill.total_cents, Some(cents), "weight {weight_kg} kg");
    }
}

#[test]
fn contract_escalator() {
    let mut card = contract();
    let bill = price_episode(&card, None);
    assert_eq!(bill.lines[0].amount_cents, 113_520);
    assert_eq!(bill.total_cents, Some(114_520));
    let ratio = IndexEscalator {
        base: 2,
        current: 3,
        excludes_fuel: true,
    };
    card.escalator = Some(ratio);
    for (cents, expected) in [(1, 2), (3, 4)] {
        card.linehaul = Some(RateBasis::PerCar { cents });
        assert_eq!(linehaul(&card).unwrap().1, expected, "round {cents} × 1.5");
    }
    card.linehaul = Some(RateBasis::PerTon {
        cents: 1,
        weight_kg: 2_000,
        minimum_tons: 0,
    });
    assert_eq!(
        linehaul(&card).unwrap().1,
        3,
        "round the extended amount once"
    );
    card.escalator = Some(IndexEscalator { base: 0, ..ratio });
    assert_eq!(linehaul(&card), Err(GapReason::InvalidEscalator));
}

#[test]
fn fsc_truncation_mutant() {
    let mut fuel = contract().fuel.unwrap();
    let quote = |fuel: &Fuel| fuel.price(None, Err(GapReason::MissingLinehaul));
    let expected = (
        BilledBasis::Fuel {
            index_mills: 3250,
            steps: 5,
        },
        1_000,
    );
    assert_eq!(quote(&fuel), Ok(expected));
    let truncated = fuel.weekly_mills.iter().sum::<u32>() / fuel.weekly_mills.len() as u32;
    fuel.weekly_mills = vec![truncated];
    let mutant = quote(&fuel).unwrap();
    assert_eq!(
        mutant,
        (
            BilledBasis::Fuel {
                index_mills: 3249,
                steps: 4
            },
            800
        )
    );
    assert_ne!(mutant, expected);
    fuel.weekly_mills = vec![3000, 3001];
    assert_eq!(
        quote(&fuel),
        Ok((
            BilledBasis::Fuel {
                index_mills: 3000,
                steps: 0
            },
            0
        ))
    );
    fuel.weekly_mills = vec![2500];
    assert_eq!(quote(&fuel).unwrap().1, 0, "below strike");
    fuel.weekly_mills.clear();
    assert_eq!(quote(&fuel), Err(GapReason::MissingIndexWindow));
    fuel.weekly_mills.push(3500);
    fuel.step_mills = 0;
    assert_eq!(quote(&fuel), Err(GapReason::InvalidStep));
}

#[test]
fn fsc_regime_and_movement_basis() {
    let card = contract();
    let mut fuel = card.fuel.clone().unwrap();
    let haul = linehaul(&card);
    assert_eq!(fuel.price(card.escalator, haul).unwrap().1, 1_000);
    let mut escalator = card.escalator.unwrap();
    escalator.excludes_fuel = false;
    assert_eq!(
        fuel.price(Some(escalator), haul),
        Err(GapReason::Ep661DoubleDip)
    );
    fuel.basis = FuelBasis::PerUnit {
        units: 4,
        cents_per_step: 2,
        movement_evidence: None,
    };
    assert_eq!(fuel.price(None, haul), Err(GapReason::MissingMovementBasis));
    fuel.basis = FuelBasis::PerUnit {
        units: 4,
        cents_per_step: 2,
        movement_evidence: Some(8),
    };
    assert_eq!(fuel.price(None, haul).unwrap().1, 40);
    fuel.basis = FuelBasis::PctOfLinehaul {
        basis_points_per_step: 100,
    };
    assert_eq!(fuel.price(None, haul), Err(GapReason::Ep661Percentage));
    fuel.applicability = Applicability::Exempt;
    assert_eq!(fuel.price(None, haul).unwrap().1, 5_676);
    fuel.applicability = Applicability::Unresolved;
    assert_eq!(
        fuel.price(None, haul),
        Err(GapReason::UnresolvedApplicability)
    );
}

#[test]
fn demurrage_dst() {
    let tariff = contract().demurrage.unwrap();
    let price = |start, end| tariff.price(start, end).unwrap().1;
    // America/New_York: March 7 08:00 EST to March 10 08:30 EDT is 71.5 h.
    let spring = 1_772_888_400_000;
    assert_eq!(price(spring, 1_773_145_800_000), 5000);
    assert_eq!(
        price(spring, spring + 72 * 3_600_000 + 1_800_000),
        10_000,
        "civil-label mutant"
    );
    // October 31 08:00 EDT to November 2 08:00 EST is 49 h.
    let fall = 1_793_448_000_000;
    assert_eq!(price(fall, 1_793_624_400_000), 5000);
    for start in [spring, fall] {
        for (hours, cents) in [(48, 0), (72, 5000)] {
            let end = start + hours * 3_600_000;
            assert_eq!(price(start, end), cents, "exactly {hours} h");
            assert_eq!(price(start, end + 1), cents + 5000, "{hours} h + 1 ms");
        }
    }
}

#[test]
fn demurrage_200_400() {
    let card = contract();
    assert_eq!(
        price_episode(&card, None).lines.len(),
        2,
        "quote excludes detention"
    );
    for (beyond_free, days, cents) in [(74, 4, 20_000), (121, 6, 40_000)] {
        let elapsed_ms = (48 + beyond_free) * 3_600_000;
        let bill = price_episode(&card, Some((0, elapsed_ms)));
        assert_eq!(
            bill.lines[2].basis,
            BilledBasis::Detention {
                elapsed_ms: elapsed_ms as u64,
                days
            }
        );
        assert_eq!(bill.lines[2].amount_cents, cents);
        assert_eq!(bill.total_cents, Some(114_520 + cents));
    }
}

#[test]
fn serving_class_wire_names() {
    for (class, token) in [
        (CarrierClass::ClassI, "class_i"),
        (CarrierClass::ClassII, "class_ii"),
        (CarrierClass::ClassIII, "class_iii"),
        (CarrierClass::NonUs, "non_us"),
    ] {
        let encoded = serde_json::to_value(class).unwrap();
        assert_eq!(encoded, token, "serving class {class:?} changed wire name");
        assert_eq!(
            serde_json::from_value::<CarrierClass>(encoded).unwrap(),
            class
        );
    }
}

#[test]
fn demurrage_missing_premises_preserve_other_lines() {
    let mut card = contract();
    let tariff = card.demurrage.unwrap();
    for (rule, reason) in [
        (
            Demurrage {
                notice_ms: None,
                ..tariff
            },
            GapReason::MissingPriorNotice,
        ),
        (
            Demurrage {
                notice_ms: Some(0),
                ..tariff
            },
            GapReason::MissingPriorNotice,
        ),
        (
            Demurrage {
                serving_class: None,
                ..tariff
            },
            GapReason::MissingServingClass,
        ),
        (
            Demurrage {
                serving_class: Some(CarrierClass::ClassI),
                ..tariff
            },
            GapReason::ClassIInvoiceRequired,
        ),
        (
            Demurrage {
                serving_class: Some(CarrierClass::NonUs),
                ..tariff
            },
            GapReason::UnresolvedApplicability,
        ),
    ] {
        card.demurrage = Some(rule);
        let bill = price_episode(&card, Some((0, 300_000_000)));
        assert_eq!(bill.lines, price_episode(&card, None).lines);
        assert_eq!(
            bill.gaps,
            [PricingGap {
                code: ChargeCode::Demurrage,
                reason
            }]
        );
        assert_eq!(bill.total_cents, None);
    }
    assert_eq!(tariff.price(10, 9), Err(GapReason::ReleaseBeforePlacement));
}

#[test]
fn no_zero_pricing() {
    let mut card = contract();
    card.linehaul = None;
    let bill = price_episode(&card, None);
    assert_eq!(
        bill.gaps,
        [PricingGap {
            code: ChargeCode::Linehaul,
            reason: GapReason::MissingLinehaul
        }]
    );
    assert_eq!(bill.lines.len(), 1);
    assert_eq!(bill.lines[0].code, ChargeCode::Fuel);
    assert_eq!(
        bill.lines[0].amount_cents, 1_000,
        "independent fuel line remains"
    );
    assert_eq!(bill.total_cents, None);
}

#[test]
fn accessorial_engines_and_stable_keys() {
    let mut card = contract();
    for kind in [
        Service::Switching,
        Service::Storage,
        Service::Lift,
        Service::EmptyMove,
        Service::Diversion,
        Service::Weighing,
    ] {
        card.accessorials.push(Accessorial {
            kind,
            units: Some(3),
            cents_per_unit: 45,
        });
    }
    let price = |card: &RateCard| price_episode(card, Some((0, 200_000_000)));
    let bill = price(&card);
    assert_eq!(bill.lines.len(), 9);
    assert_eq!(bill.total_cents, Some(114_520 + 6 * 135 + 5_000));
    for line in &bill.lines {
        assert_eq!(serde_json::to_value(line.code).unwrap(), line.code.as_str());
    }
    card.accessorials.reverse();
    assert_eq!(price(&card), bill);
    card.accessorials.push(card.accessorials[0]);
    card.accessorials[1].units = None;
    let partial = price(&card);
    assert_eq!(partial.lines.len(), 7);
    assert_eq!(partial.gaps[0].reason, GapReason::MissingHandlingUnits);
    assert_eq!(partial.gaps[1].reason, GapReason::DuplicateService);
    assert_eq!(partial.total_cents, None);
}

#[test]
fn overflow_and_unrecognized_terms_are_never_ignored() {
    let mut card = contract();
    card.linehaul = Some(RateBasis::PerCar { cents: u64::MAX });
    assert_eq!(
        price_episode(&card, None).gaps[0].reason,
        GapReason::Overflow
    );
    card.escalator = None;
    let bill = price_episode(&card, None);
    assert_eq!(
        bill.gaps,
        [PricingGap {
            code: ChargeCode::Fuel,
            reason: GapReason::Overflow
        }]
    );
    assert_eq!(bill.total_cents, None);
    let mut json = serde_json::to_value(card).unwrap();
    json["linehaul"]["minimum"] = 500.into();
    assert!(serde_json::from_value::<RateCard>(json).is_err());
}
