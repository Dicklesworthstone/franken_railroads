//! PO-MICRO-4 mechanisms against the actual two-body model and T2a cards.
use frr_core::{
    key::{EntityKey, EntityKindRegistry},
    time::Tick,
};
use frr_micro::{
    energy::*,
    ltd::{DraftGear, TwoMass},
    tpc::{FuelBasis, FuelRates},
};

fn stopped() -> EnergyTerms {
    TwoMass::new(60_000, 40_000, DraftGear::linear(1_000_000), 0)
        .unwrap()
        .quasi_static_compression(10_000)
        .into()
}

fn check(terms: &EnergyTerms) -> BalanceReport {
    let report = balance(terms, EPS_ABS_J, EPS_REL);
    eprintln!("work on train positive, J: {report:?}");
    report
}

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-9 * expected.abs().max(1.0),
        "observed {actual}, expected {expected}"
    );
}

#[test]
fn stopped_gear_50j_closes() {
    let report = check(&stopped());
    near(report.terms.w_external_j, 50.);
    near(report.terms.d_u_recoverable_j, 50.);
    near(report.gross_scale_j, 100.);
    near(report.tolerance_j, 1.0001);
    near(report.irreversible_loss_j, 0.);
    near(report.residual_j, 0.);
    assert!(report.closes);
}

#[test]
fn mutant_no_storage_term_fails() {
    let mut terms = stopped();
    near(check(&terms).residual_j, 0.);
    terms.d_u_recoverable_j = 0.;
    let incomplete = check(&terms);
    near(incomplete.residual_j, 50.);
    assert!(!incomplete.closes);
}

#[test]
fn mutant_storage_as_dissipation_fails() {
    let mut terms = stopped();
    near(check(&terms).irreversible_loss_j, 0.);
    terms.w_internal_dissipation_j = terms.d_u_recoverable_j;
    terms.d_u_recoverable_j = 0.;
    let mislabeled = check(&terms);
    assert!(mislabeled.closes);
    near(mislabeled.irreversible_loss_j, 50.);
    near(mislabeled.recovered_j, 0.);
}

#[test]
fn near_zero_gross_absolute_floor() {
    let mut terms = EnergyTerms {
        d_ke_j: 5.,
        d_pe_j: -5.,
        w_external_j: 0.5,
        ..EnergyTerms::default()
    };
    let small = check(&terms);
    assert!(small.closes && !balance(&terms, 0., EPS_REL).closes);
    near(small.gross_scale_j, 10.5);
    near(small.residual_j, 0.5);
    terms.w_external_j = 1.;
    assert!(balance(&terms, 1., 0.).closes);
    terms.w_external_j = 1.001;
    assert!(!check(&terms).closes);
}

#[test]
fn hysteresis_loop_area_is_dissipation() {
    let gear = DraftGear::new(2_000_000, 500_000, 5_000).unwrap();
    let run = TwoMass::new(60_000, 40_000, gear, 0)
        .unwrap()
        .load_unload_cycle(15_000);
    // From 5 to 15 mm the force difference rises linearly to 15 kN.
    let area = 0.5 * 15_000. * 0.01;
    let report = check(&run.into());
    assert!(report.closes);
    near(report.irreversible_loss_j, area);
    near(report.terms.d_u_recoverable_j, 0.);
    near(report.terms.w_external_j, area);
}

#[test]
fn spring_release_moves_into_motion() {
    let osc = TwoMass::new(60_000, 40_000, DraftGear::linear(1_000_000), 0)
        .unwrap()
        .free_oscillation(10_000)
        .unwrap();
    let report = check(&osc.energy(osc.period_s() / 4.).into());
    near(report.terms.d_ke_j, 50.);
    near(report.recovered_j, 50.);
    near(report.irreversible_loss_j, 0.);
    assert!(report.closes);
}

#[test]
fn wheel_energy_constant_force() {
    // Negative absolute tick and a sub-second split leave duration invariant.
    let work = wheel_energy(&[
        (Tick::new(-2000), 100_000., 10.),
        (Tick::new(25), 100_000., 10.),
        (Tick::new(98_000), 100_000., 10.),
    ]);
    eprintln!("100 kN × 10 m/s × 100 s = {work} J");
    near(work, 100_000_000.);
    // F = -3t, v = 2t on [0,2], so signed work is -16 J.
    near(
        wheel_energy(&[(Tick::ZERO, 0., 0.), (Tick::new(2000), -6., 4.)]),
        -16.,
    );
}

fn entity(code: u8, serial: u64) -> EntityKey {
    let kind = EntityKindRegistry::built_in().unwrap().kind(code).unwrap();
    EntityKey::new_checked(kind, serial).unwrap()
}

#[test]
fn fuel_notch_time_integer_ml() {
    let rates = FuelRates([5_000, 0, 0, 0, 40_000, 0, 0, 0, 80_000]);
    let card = FuelRateCard::from(rates);
    let lead = card
        .burn(entity(7, 1), &[(8, Tick::new(2500)), (0, Tick::new(2000))])
        .unwrap();
    let rear = card.burn(entity(7, 2), &[(4, Tick::new(5000))]).unwrap();
    eprintln!("lead {lead:?}, rear {rear:?}");
    assert_eq!(lead.locomotive, entity(7, 1));
    assert_eq!(rear.locomotive, entity(7, 2));
    assert_eq!((lead.ml, rear.ml), (210, 200));
    assert_eq!(
        lead.basis,
        FuelBasis::Estimated {
            card: rates.digest()
        }
    );
    assert_eq!(lead.basis, rear.basis);
    let mut changed = card.clone();
    changed.ul_per_s_by_notch.reverse();
    assert_eq!(
        changed.burn(rear.locomotive, &[(4, Tick::new(5000))]),
        Ok(rear)
    );
    changed.ul_per_s_by_notch[0].1 += 1;
    assert_eq!(
        changed.burn(rear.locomotive, &[(4, Tick::new(5000))]),
        Err(EnergyError::CardMismatch)
    );
    assert_eq!(fuel_ml(&card, &[(0, Tick::new(100))]), 0);
    assert_eq!(fuel_ml(&card, &[(0, Tick::new(100)); 3]), 2);
    assert_eq!(fuel_ml(&card, &[(0, Tick::new(500))]), 2);
}

#[test]
fn sign_convention_declared() {
    let mut terms = EnergyTerms {
        w_external_j: -20.,
        d_ke_j: -100.,
        w_resistance_j: 30.,
        w_braking_j: 50.,
        ..EnergyTerms::default()
    };
    let stop = check(&terms);
    assert!(stop.closes);
    near(stop.irreversible_loss_j, 80.);
    near(stop.recovered_j, 0.);
    terms.w_braking_j *= -1.;
    assert!(!check(&terms).closes);
    // Even a matching external sign error cannot legalize a negative loss.
    terms.w_external_j = -120.;
    assert!(!check(&terms).closes);
}

#[test]
fn additional_stores_preserve_small_residuals_and_gross_transfers() {
    let mut terms = EnergyTerms {
        other_storage: vec![
            (StorageId("reservoir".into()), 1e18),
            (StorageId("spring-bank".into()), -3.),
            (StorageId("battery".into()), -1e18),
        ],
        ..EnergyTerms::default()
    };
    let transfer = balance(&terms, 1., 0.);
    eprintln!("cancelling transfers plus 3 J net: {transfer:?}");
    near(transfer.residual_j, 3.);
    near(transfer.gross_scale_j, 2e18);
    assert!(!transfer.closes);
    terms.w_external_j = -3.;
    assert!(check(&terms).closes);
    terms.other_storage.push((StorageId("battery".into()), 0.));
    assert!(!check(&terms).closes);
    terms.other_storage[3].0 = StorageId(" ".into());
    assert!(!check(&terms).closes);
}

#[test]
fn nonfinite_or_negative_limits_cannot_qualify_a_balance() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.] {
        let terms = EnergyTerms::default();
        assert!(!balance(&terms, x, EPS_REL).closes);
        assert!(!balance(&terms, EPS_ABS_J, x).closes);
    }
    let huge = EnergyTerms {
        w_external_j: f64::MAX,
        d_ke_j: f64::MAX,
        ..EnergyTerms::default()
    };
    assert!(!check(&huge).closes);
}

#[test]
fn time_and_card_faults_never_become_zero_use() {
    use EnergyError::*;
    let mut card = FuelRateCard::from(FuelRates([u32::MAX; 9]));
    let estimate = |n, ms| try_fuel_ml(&card, &[(n, Tick::new(ms))]);
    assert_eq!(estimate(9, 1), Err(InvalidNotch(9)));
    assert_eq!(estimate(8, -1), Err(NegativeDwell));
    assert_eq!(estimate(8, i64::MAX), Err(FuelOverflow));
    assert_eq!(
        card.burn(entity(3, 7), &[]),
        Err(NotLocomotive(entity(3, 7)))
    );
    card.ul_per_s_by_notch.push((8, 100));
    assert_eq!(try_fuel_ml(&card, &[]), Err(DuplicateRate(8)));
    card.ul_per_s_by_notch.truncate(8);
    assert_eq!(
        try_fuel_ml(&card, &[(8, Tick::new(1))]),
        Err(MissingRate(8))
    );
    let profile = |a, b| try_wheel_energy(&[(Tick::new(a), 1., 1.), (Tick::new(b), 1., 1.)]);
    assert_eq!(profile(0, 0), Err(NonIncreasingTime));
    assert_eq!(profile(1, 0), Err(NonIncreasingTime));
    assert_eq!(profile(i64::MIN, i64::MAX), Err(TimeOverflow));
    assert_eq!(
        try_wheel_energy(&[(Tick::ZERO, 1., f64::NAN)]),
        Err(NonFinite)
    );
    eprintln!("rejected car, invalid rates, overflow, nonfinite data and invalid clocks");
}
