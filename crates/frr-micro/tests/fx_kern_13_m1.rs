//! BD-0336, §39.5 DR case 6. This M1 reducer is intentionally independent
//! of the M2 energy checker. Work done on the train is positive. The
//! spring is the sole recoverable store in this two-body fixture.

use frr_micro::ltd::{DraftGear, EnergyReport, TwoMass};
use serde::Deserialize;

const EPS_ABS_J: f64 = 1.0;
const EPS_REL: f64 = 1.0e-6;

#[derive(Deserialize)]
struct Case {
    fixture_id: String,
    dr_case: u8,
    inputs: Inputs,
}
#[derive(Deserialize)]
struct Inputs {
    fixture_alias: String,
    draft_gear_stiffness_n_per_m: u64,
    compression_mm: u32,
    end_state: String,
}
#[derive(Deserialize)]
struct Expected {
    named_mutants: Vec<String>,
    values: Values,
}
#[derive(Deserialize)]
struct Values {
    stored_energy_joules: u32,
}

fn fixture() -> (TwoMass, u32, f64) {
    let data: Case = toml::from_str(include_str!(
        "../../../fixtures/permanent/dr-suite-case-06/data.toml"
    ))
    .unwrap();
    let expected: Expected = toml::from_str(include_str!(
        "../../../fixtures/permanent/dr-suite-case-06/expected.toml"
    ))
    .unwrap();
    assert_eq!(data.fixture_id, "dr-suite-case-06");
    assert_eq!(data.dr_case, 6);
    assert_eq!(data.inputs.fixture_alias, "FX-KERN-13");
    assert_eq!(data.inputs.end_state, "stopped_with_compressed_draft_gear");
    assert_eq!(
        expected.named_mutants,
        ["no-storage-term", "storage-as-dissipation"]
    );
    let k = data.inputs.draft_gear_stiffness_n_per_m;
    let mm = data.inputs.compression_mm;
    let joules = expected.values.stored_energy_joules;
    // Check the independent exact-rational fixture before interpreting
    // any result from the numerical model.
    assert_eq!((k, mm, joules), (1_000_000, 10, 50));
    assert_eq!(k * u64::from(mm).pow(2), 2_000_000 * u64::from(joules));
    // Unequal masses make a head/tail interchange observable.
    let train = TwoMass::new(25_000, 100_000, DraftGear::linear(k), 0).unwrap();
    (train, mm * 1000, f64::from(joules))
}

#[derive(Clone, Copy)]
enum Accounting {
    Named,
    Omit,
    AsHeat,
}

#[derive(Debug)]
struct BalanceReport {
    gross_j: f64,
    residual_j: f64,
    tolerance_j: f64,
    stored_j: f64,
    dissipation_j: f64,
    loss_j: f64,
    recovered_j: f64,
}

fn reduce(t: EnergyReport, returned: f64, accounting: Accounting) -> BalanceReport {
    // G comes from the actual work terms even when the *bookkeeping*
    // omits one of them. A defective reducer cannot change its own test.
    let gross_j = [
        t.w_external_j,
        t.d_ke_j,
        t.d_pe_j,
        t.d_u_recoverable_j,
        t.w_resistance_j,
        t.w_braking_j,
        t.w_internal_dissipation_j,
    ]
    .into_iter()
    .map(f64::abs)
    .sum::<f64>();
    assert!(gross_j.is_finite() && returned.is_finite() && returned >= 0.);
    let (stored_j, dissipation_j) = match accounting {
        Accounting::Named => (t.d_u_recoverable_j, t.w_internal_dissipation_j),
        Accounting::Omit => (0., t.w_internal_dissipation_j),
        Accounting::AsHeat => (0., t.w_internal_dissipation_j + t.d_u_recoverable_j),
    };
    let loss_j = t.w_resistance_j + t.w_braking_j + dissipation_j;
    let rhs = t.d_ke_j + t.d_pe_j + stored_j + loss_j;
    BalanceReport {
        gross_j,
        residual_j: (t.w_external_j - rhs).abs(),
        tolerance_j: EPS_ABS_J + EPS_REL * gross_j,
        stored_j,
        dissipation_j,
        loss_j,
        recovered_j: returned,
    }
}

fn balance_report(terms: EnergyReport, returned: f64) -> BalanceReport {
    let mode = if terms.d_u_recoverable_j != 0. && cfg!(feature = "no-storage-term") {
        eprintln!("MUTANT_ACTIVATED: no-storage-term");
        Accounting::Omit
    } else if terms.d_u_recoverable_j != 0. && cfg!(feature = "storage-as-dissipation") {
        eprintln!("MUTANT_ACTIVATED: storage-as-dissipation");
        Accounting::AsHeat
    } else {
        Accounting::Named
    };
    reduce(terms, returned, mode)
}

fn close(value: f64, expected: f64) {
    let tolerance = 1e-9 * expected.abs();
    assert!(
        (value - expected).abs() <= tolerance,
        "observed {value:e}, expected {expected:e}"
    );
}

#[test]
fn stopped_compressed_gear_50j_closes() {
    let (model, peak_um, expected) = fixture();
    let terms = model.quasi_static_compression(peak_um);
    let r = balance_report(terms, 0.);
    eprintln!("FX-KERN-13 stopped {terms:?} {r:?}");
    close(terms.w_external_j, expected);
    close(terms.d_u_recoverable_j, expected);
    for zero in [
        terms.d_ke_j,
        terms.d_pe_j,
        terms.w_braking_j,
        terms.w_resistance_j,
        terms.w_internal_dissipation_j,
        r.recovered_j,
    ] {
        close(zero, 0.);
    }
    close(r.gross_j, 100.);
    close(r.gross_j, terms.gross_j());
    close(r.tolerance_j, 1.0001);
    // Check in this order. A missing store fails conservation. Rebooking
    // it as heat conserves work and must fail the separate loss check.
    assert!(
        r.residual_j <= r.tolerance_j,
        "FX-KERN-13 residual_j={} exceeds tolerance_j={}",
        r.residual_j,
        r.tolerance_j
    );
    assert_eq!(
        r.dissipation_j, 0.,
        "FX-KERN-13 dissipation_j={} expected=0 residual_j={}",
        r.dissipation_j, r.residual_j
    );
    close(r.stored_j, expected);
    close(r.loss_j, 0.);
}

#[test]
fn closed_loop_no_hysteresis_zero_dissipation() {
    let (model, peak_um, expected) = fixture();
    let load = model.quasi_static_compression(peak_um);
    let cycle = model.load_unload_cycle(peak_um);
    // Observe the unloading branch separately. Its returned work is
    // invisible in the net storage of a complete loop.
    let gear = model.gear();
    let returned = 0.5
        * (gear.unloading_force_n(i64::from(peak_um)) + gear.unloading_force_n(0))
        * f64::from(peak_um)
        * 1e-6;
    let r = balance_report(cycle, returned);
    eprintln!("FX-KERN-13 green {cycle:?} {r:?}");
    close(load.w_external_j - cycle.w_external_j, returned);
    close(r.recovered_j, expected);
    for zero in [r.stored_j, r.dissipation_j, r.loss_j, cycle.w_external_j] {
        close(zero, 0.);
    }
    assert!(r.residual_j <= r.tolerance_j);
}

#[test]
fn mutant_no_storage_term_fails_by_50j() {
    let (model, peak_um, j) = fixture();
    let r = reduce(
        model.quasi_static_compression(peak_um),
        0.,
        Accounting::Omit,
    );
    eprintln!("FX-KERN-13 independent missing-term discriminator {r:?}");
    close(r.residual_j, j);
    close(r.tolerance_j, 1.0001);
    assert!(r.residual_j > r.tolerance_j);
    close(r.dissipation_j, 0.);
}

#[test]
fn mutant_storage_as_dissipation_fails_report() {
    let (model, peak_um, j) = fixture();
    let terms = model.quasi_static_compression(peak_um);
    let r = reduce(terms, 0., Accounting::AsHeat);
    eprintln!("FX-KERN-13 independent heat discriminator {r:?}");
    assert!(r.residual_j <= r.tolerance_j);
    close(terms.w_internal_dissipation_j, 0.);
    close(r.dissipation_j, j);
    close(r.loss_j, j);
    close(r.stored_j, 0.);
}

#[test]
fn two_mass_closed_form_1e9() {
    use std::f64::consts::{FRAC_1_SQRT_2, PI};
    let (model, peak_um, j) = fixture();
    for travel in [0, 1000, 2000, 5000, peak_um] {
        let fraction = f64::from(travel) / f64::from(peak_um);
        let energy = model.quasi_static_compression(travel);
        close(energy.w_external_j, j * fraction * fraction);
        close(energy.d_u_recoverable_j, j * fraction * fraction);
        close(
            model.gear().loading_force_n(i64::from(travel)),
            10_000. * fraction,
        );
    }

    // Reduced mass 20 t gives ω² = 50 s⁻². Use exact special-angle
    // values and the independently known 4:1 displacement ratio.
    let wave = model.free_oscillation(peak_um).unwrap();
    let omega = 50_f64.sqrt();
    close(wave.omega_rad_s(), omega);
    close(wave.period_s(), 2. * PI / omega);
    let q = FRAC_1_SQRT_2;
    let phases = [
        (1., 0.),
        (q, q),
        (0., 1.),
        (-q, q),
        (-1., 0.),
        (-q, -q),
        (0., -1.),
        (q, -q),
        (1., 0.),
    ];
    for (i, (cos, sin)) in phases.into_iter().enumerate() {
        let t = i as f64 * PI / (4. * omega);
        let s = wave.state(t);
        let e = wave.energy(t);
        for (observed, expected, scale) in [
            (s.head_m, 0.008 * (1. - cos), 0.008),
            (s.tail_m, -0.002 * (1. - cos), 0.002),
            (s.head_m_s, 0.008 * omega * sin, 0.008 * omega),
            (s.tail_m_s, -0.002 * omega * sin, 0.002 * omega),
            (wave.compression_m(t), 0.01 * cos, 0.01),
            (e.d_ke_j, j * sin * sin, j),
            (e.d_u_recoverable_j, -j * sin * sin, j),
        ] {
            if expected == 0. {
                // Relative error is undefined at a zero crossing.
                assert!(
                    observed.abs() <= 64. * f64::EPSILON * scale,
                    "phase {i}: {observed}"
                );
            } else {
                close(observed, expected);
            }
        }
        for zero in [
            e.w_external_j,
            e.w_braking_j,
            e.w_resistance_j,
            e.d_pe_j,
            e.w_internal_dissipation_j,
        ] {
            close(zero, 0.);
        }
    }
    eprintln!("FX-KERN-13 5 static displacements, 9 phases, omega={omega}, relative=1e-9");
}
