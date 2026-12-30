//! TA-7 integration checks against the public D2 calculator.
#[path = "tpc/fixtures.rs"]
pub mod fixtures;

use fixtures::*;
use frr_micro::tpc::{Track, Vehicle};

/// A 10 t locomotive with 1 kN tractive effort. Return the worst
/// relative errors across *all* sampled speeds and positions.
fn trajectory(linear_mn: u32, reference: impl Fn(f64) -> (f64, f64)) -> (f64, f64, f64) {
    let track = Track::new(
        &profile(None),
        &[section(0, END, 0)],
        frr_micro::tpc::TimingPoints {
            target_mm: END,
            ..TIMING
        },
        &[],
        &[],
    )
    .unwrap();
    let engine = Fleet::new(vec![Vehicle::Powered], &[10_000]);
    let cards = analytic_cards(linear_mn);
    let mut count = 0;
    let mut max_v = 0.0_f64;
    let mut max_x = 0.0_f64;
    let run = model(&cards, &track)
        .run_observed(engine.train(), |o| {
            let (v, x) = reference(o.elapsed_s);
            let dx = o.head_m - TIMING.entry_mm as f64 / 1000.0;
            assert!(
                v > 0.0 && x > 0.0 && dx.is_finite() && o.speed_m_s.is_finite(),
                "{o:?}"
            );
            max_v = max_v.max(((o.speed_m_s - v) / v).abs());
            max_x = max_x.max(((dx - x) / x).abs());
            count += 1;
        })
        .unwrap();
    let t = run.raw.run_ms_f64 / 1000.0;
    let (v, x) = reference(t);
    eprintln!(
        "drag={linear_mn} mN s/m, n={count}, t={t} s, worst relative v={max_v:e}, x={max_x:e}"
    );
    assert!(count >= 600 && max_v <= 1e-9 && max_x <= 1e-9);
    close(run.exit_speed_m_s, v, 1e-9);
    close(x, (END - TIMING.entry_mm) as f64 / 1000.0, 1e-9);
    (t, run.exit_speed_m_s, x)
}

#[test]
fn ta7_constant_force_1e9() {
    let (t, v, x) = trajectory(0, |t| (0.1 * t, 0.05 * t * t));
    close(t, 600.0, 1e-9);
    close(v, 60.0, 1e-9);
    close(x, 18_000.0, 1e-9);
}

#[test]
fn ta7_exponential_approach_1e9() {
    // F/c = 10 m/s, m/c = 100 s. Integrate the closed form for x
    // separately so the test also catches a bad position update.
    trajectory(100_000, |t| {
        let change = (-t / 100.0).exp_m1();
        (-10.0 * change, 10.0 * (t + 100.0 * change))
    });
}

#[test]
fn ta7_wrong_grade_sign_caught() {
    let cards = cards();
    let fleet = Fleet::loaded(20, 120_000);
    let [up, flat, down] = [10_000, 0, -10_000].map(|ppm| {
        let track = timing_test(ppm);
        model(&cards, &track)
            .run(fleet.train())
            .unwrap()
            .raw
            .run_ms_f64
    });
    eprintln!("grade +1%, level, -1% on the same 3 km: {up}, {flat}, {down} ms");
    assert!(up > flat && flat > down, "wrong sign on gravity");
}

#[test]
fn balancing_case_11_08() {
    let cards = cards();
    let fleet = Fleet::loaded(20, 120_000);
    assert_eq!(fleet.consist.mass_kg(), 2_760_000);
    let track = timing_test(12_000);
    let m = model(&cards, &track);
    // Bracket the root without depending on a guessed run length.
    let residual = |v| {
        let f = m.forces(fleet.train(), TIMING.entry_mm, v).unwrap();
        f.effort_n - f.resistance_n()
    };
    let (mut low, mut high) = (0, 20_000);
    assert!(residual(low) > 0.0 && residual(high) < 0.0);
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if residual(mid) >= 0.0 {
            low = mid;
        } else {
            high = mid;
        }
    }
    eprintln!("notch 8 on +1.2% with two powered: [{low}, {high}] mm/s");
    assert!(low >= 11_070 && high <= 11_090);
}
