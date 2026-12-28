//! BD-0085.1. Exercise the producer, including the negative support and
//! power controls, independently of table quantization.
#[path = "tpc/fixtures.rs"]
mod fixtures;

use fixtures::*;
use frr_core::{Blake3, key::SegId};
use frr_micro::{ltd::GradeSupport, table::*, tpc::*};

fn analytic(drag_mn: u32) -> (Track, Cards, Fleet) {
    let timing = TimingPoints {
        target_mm: END,
        ..TIMING
    };
    let track = Track::new(&profile(None), &[section(0, END, 0)], timing, &[], &[]).unwrap();
    (
        track,
        analytic_cards(drag_mn),
        Fleet::new(vec![Vehicle::Powered], &[10000]),
    )
}

#[test]
fn ta7_constant_force_1e9() {
    let (track, cards, engine) = analytic(0);
    let mut last = None;
    let run = model(&cards, &track)
        .run_observed(engine.train(), |o| last = Some(o))
        .unwrap();
    let t = 600.;
    close(run.raw.run_ms_f64, 1000. * t, 1e-9);
    close(run.exit_speed_m_s, 1000. * t / 10000., 1e-9);
    close(
        last.unwrap().head_m - 2000.,
        1000. * t * t / (2. * 10000.),
        1e-9,
    );
}

#[test]
fn ta7_exponential_approach_1e9() {
    let (track, cards, engine) = analytic(100000);
    let mut worst = 0_f64;
    let run = model(&cards, &track)
        .run_observed(engine.train(), |o| {
            let t = o.elapsed_s;
            let v = 10.0 * (1.0 - (-t / 100.0).exp());
            worst = worst.max((o.speed_m_s - v).abs() / v);
            assert!(
                (o.speed_m_s - v).abs() <= v * 1e-9,
                "t={t}: {o:?}, expected {v}"
            );
        })
        .unwrap();
    let t = run.raw.run_ms_f64 / 1000.;
    close(10. * (t - 100. * (1. - (-t / 100.).exp())), 18000., 1e-9);
    let (checked, report) = model(&cards, &track)
        .run_with_balance(engine.train())
        .unwrap();
    assert_eq!(checked, run);
    // Independent integral of 100 v(t)^2 with v(t) = 10 (1 − exp(-t/100)).
    let work = 10000. * (t + 200. * (-t / 100.).exp_m1() - 50. * (-t / 50.).exp_m1());
    close(report.terms.w_resistance_j, work, 1e-9);
    assert!(report.closes, "{report:?}");
    eprintln!("F=1000 N c=100 N·s/m, maximum relative velocity error {worst:e}");
}

#[test]
fn ta7_grade_sign_mutant_caught() {
    let c = cards();
    let f = Fleet::loaded(20, 120000);
    let [up, flat, down] = [10000, 0, -10000].map(|g| {
        model(&c, &timing_test(g))
            .run(f.train())
            .unwrap()
            .raw
            .run_ms_f64
    });
    eprintln!("same 3 km traversal in ms, up={up} level={flat} down={down}");
    assert!(up > flat && flat > down);

    let descent = timing_test(-10000);
    let mut m = model(&c, &descent);
    let mut holding = 0;
    let run = m
        .run_observed(f.train(), |o| {
            assert!(o.speed_m_s <= o.limit_m_s, "crossed the cap: {o:?}");
            if o.dynamic_n > 0.0 && o.pneumatic_n > 0.0 {
                assert_eq!(o.speed_m_s.to_bits(), (105_f64 / 3.6).to_bits());
                holding += 1;
            }
        })
        .unwrap();
    assert!(holding > 1 && run.dynamic_j > 0.0 && run.pneumatic_j > 0.0);
    let (checked, budget) = m.run_with_balance(f.train()).unwrap();
    assert_eq!(checked, run);
    assert!(budget.closes && budget.terms.d_pe_j < 0., "{budget:?}");
    assert_eq!(
        budget.terms.w_external_j,
        run.raw.wheel_j_f64 - run.dynamic_j
    );
    assert_eq!(budget.terms.w_braking_j, run.pneumatic_j);
    assert_eq!(budget.recovered_j, 0.);
    assert_eq!(run.exit_speed_m_s.to_bits(), (105_f64 / 3.6).to_bits());
    m.control.curve.as_mut().unwrap().pneumatic_mm_s2 = 0;
    assert_eq!(m.run(f.train()), Err(Error::BrakeCapacity));
    assert_eq!(
        m.run_and_rate(f.train(), family(&[f.train()]).id, M1),
        Err(Error::BrakeCapacity)
    );
    eprintln!("{holding} downhill steps held exactly 105 km/h, dynamic-only braking refused");
}

#[test]
fn one_traversal_matches_separate_travel_and_service_rows() {
    let c = cards();
    let track = timing_test(0);
    let m = model(&c, &track);
    let f = Fleet::loaded(20, 120000);
    let cases = [f.train()];
    let family = family(&cases);
    let expected = m.run(f.train()).unwrap();
    for speed in [M1.sustain_mm_s, 30_000] {
        let minimum = ServiceMinimum {
            sustain_mm_s: speed,
            ..M1
        };
        let (run, rating) = m.run_and_rate(f.train(), family.id, minimum).unwrap();
        assert_eq!(run, expected);
        assert_eq!(rating, m.rate(family, minimum).unwrap());
        eprintln!(
            "service {speed} mm/s, same travel report and rating {:?}",
            rating.row
        );
    }
}

#[test]
fn balancing_case_11_08() {
    let c = cards();
    // A force equilibrium is independent of the run length. Allow 10 km
    // to approach it from rest on the same constant synthetic grade.
    let timing = TimingPoints {
        target_mm: 12_000_000,
        ..TIMING
    };
    let track = Track::new(&profile(None), &[section(0, END, 12000)], timing, &[], &[]).unwrap();
    let m = model(&c, &track);
    let f = Fleet::loaded(20, 120000);
    assert_eq!(f.consist.mass_kg(), 2760000);
    let [d, t] = c.card_digests();
    assert_eq!(
        d.to_string(),
        "2649df19aa826891fbb32a59627be0a0f5afcd921e9d8511cec3e5774b6d9d43"
    );
    assert_eq!(
        t.to_string(),
        "d0edf3ed79df8625d9a44eb2f4f83e15bfd8d1532e8b4255c583f84b80122780"
    );
    let balance = |v| {
        let forces = m.forces(f.train(), TIMING.entry_mm, v).unwrap();
        forces.effort_n - forces.resistance_n()
    };
    assert!(balance(11080) > 0. && balance(11081) < 0.);
    let observed = m.run(f.train()).unwrap().exit_speed_m_s;
    eprintln!("§14.4 two powered at notch 8, balancing speed {observed} m/s");
    assert!((observed - 11.08).abs() <= 0.01);
}

#[test]
fn tonnage_two_locos_pass_363_6_kn() {
    let c = cards();
    let track = timing_test(12000);
    let m = model(&c, &track);
    let f = Fleet::loaded(20, 120000);
    let forces = m.forces(f.train(), TIMING.entry_mm, 11000).unwrap();
    close(forces.effort_n, 4e6 / 11., 1e-12);
    close(forces.resistance_n(), 360890.248, 1e-12);
    assert!(forces.effort_n >= forces.resistance_n());
    let row = rated(&m, &f);
    assert_eq!(row.max_admitted_gross_kg, Some(2760000));
    assert!(row.admits(2760000));
    assert!(
        !row.admits(2759999),
        "an unchecked lighter mass was admitted"
    );
}

#[test]
fn tonnage_one_isolated_fail_181_8_kn() {
    let c = cards();
    let track = timing_test(12000);
    let m = model(&c, &track);
    let mut f = Fleet::loaded(20, 120000);
    f.kinds[1] = Vehicle::Isolated;
    let forces = m.forces(f.train(), TIMING.entry_mm, 11000).unwrap();
    close(forces.effort_n, 2e6 / 11., 1e-12);
    close(forces.resistance_n(), 360890.248, 1e-12);
    assert!(forces.effort_n < forces.resistance_n());
    let row = rated(&m, &f);
    assert_eq!(row.supported_gross_kg, [2760000]);
    assert_eq!(row.max_admitted_gross_kg, None);
}

#[test]
fn travel_row_not_rating() {
    let c = cards();
    let track = timing_test(12000);
    let m = model(&c, &track);
    let mut f = Fleet::loaded(20, 120000);
    f.kinds[1] = Vehicle::Isolated;
    let travel = m.run(f.train()).unwrap();
    let row = rated(&m, &f);
    assert_eq!(travel.raw.key, row.traversal);
    assert!(travel.raw.run_ms_f64 > 0. && travel.exit_speed_m_s < 11.);
    eprintln!(
        "isolated engine still finishes the route at {} m/s, admission must be false",
        travel.exit_speed_m_s
    );
    assert!(!row.admits(f.consist.mass_kg()));
}

#[test]
fn unsupported_interval_no_row() {
    let c = cards();
    let f = Fleet::loaded(20, 120000);
    // One millimetre wide. No integration grid can be relied on to hit it.
    let gap = (2_123_457, 2_123_458);
    let p = profile(Some(gap));
    let sections = [section(0, END, 0)];
    let track = Track::new(&p, &sections, TIMING, &[], &[]).unwrap();
    let m = model(&c, &track);
    let expect = Error::SupportGap(SupportGap {
        key: m.key,
        interval: gap,
    });
    assert_eq!(m.run(f.train()), Err(expect));
    assert_eq!(m.rate(family(&[f.train()]), M1), Err(expect));
    let e = GradeEnvelope {
        from_mm: gap.0,
        to_mm: gap.1,
        grade_ppm: 12000,
        label: Blake3::hash(b"scenario envelope"),
    };
    let declared = Track::new(&p, &sections, TIMING, &[], &[e]).unwrap();
    let m = model(&c, &declared);
    assert_eq!(m.run(f.train()).unwrap().envelopes, [e]);
    assert_eq!(m.rate(family(&[f.train()]), M1).unwrap().envelopes, [e]);
    let forces = m.forces(f.train(), gap.0 + 7500, 11000).unwrap();
    assert!(matches!(
        forces.grade.support,
        GradeSupport::UnsupportedInterval { .. }
    ));
    assert!(forces.grade.mass_weighted_ppm > 0);
    eprintln!(
        "gap {gap:?} blocked both outputs, assumed grade explicitly labelled {}",
        e.label
    );
}

#[test]
fn mass_weighted_grade_used() {
    let c = cards();
    let f = Fleet::new(vec![Vehicle::Loaded; 100], &[100000; 100]);
    let track = Track::new(
        &profile(None),
        &[section(0, 3_000_000, 0), section(3_000_000, END, 10000)],
        TIMING,
        &[],
        &[],
    )
    .unwrap();
    let forces = model(&c, &track)
        .forces(f.train(), 3_750_000, 11000)
        .unwrap();
    assert_eq!(forces.grade.mass_weighted_ppm, 5000);
    close(forces.grade_n, 490332.5, 1e-12);
}

#[test]
fn curvature_only_where_supported() {
    let mut sections = [section(0, 3_000_000, 0), section(3_000_000, END, 0)];
    sections[0].radius_m = Some(450);
    sections[1].radius_m = None;
    let track = Track::new(&profile(None), &sections, TIMING, &[], &[]).unwrap();
    let c = cards();
    let m = model(&c, &track);
    let f = Fleet::loaded(20, 120000);
    let on = m.forces(f.train(), 2_000_000, 11000).unwrap();
    close(on.curve_n, 2760000. * 9.80665 * 0.7 / 450., 1e-12);
    assert!(!on.unsupported_curvature);
    let off = m.forces(f.train(), 4_000_000, 11000).unwrap();
    assert!(off.unsupported_curvature && off.curve_n.abs() < f64::EPSILON);
    assert!(m.run(f.train()).unwrap().unsupported_curvature);
}

#[test]
fn adhesion_limited_start_flagged() {
    let track = timing_test(12000);
    let c = cards();
    let f = Fleet::loaded(20, 120000);
    let mut m = model(&c, &track);
    let dry = m.run(f.train()).unwrap();
    assert!(!dry.adhesion_limited_start);
    close(
        m.forces(f.train(), TIMING.entry_mm, 0).unwrap().effort_n,
        800000.,
        1e-12,
    );
    m.friction = Some(FrictionState {
        seg: m.key.seg,
        class: AdhesionClass::LOW,
    });
    let low = m.run(f.train()).unwrap();
    close(
        m.forces(f.train(), TIMING.entry_mm, 0).unwrap().effort_n,
        0.12 * 360000. * 9.80665,
        1e-12,
    );
    assert!(low.adhesion_limited_start && low.raw.run_ms_f64 > dry.raw.run_ms_f64);
    assert_eq!(low.raw.key.adhesion, AdhesionClass::LOW);
    assert_eq!(rated(&m, &f).traversal, low.raw.key);
    m.friction = None;
    m.key.adhesion = AdhesionClass::LOW;
    assert_eq!(m.run(f.train()).unwrap(), low);
    m.friction = Some(FrictionState {
        seg: SegId::new_checked(2),
        class: AdhesionClass::DRY,
    });
    assert_eq!(m.run(f.train()), Err(Error::Friction));
}

#[test]
fn ptc_target_braking_declared_curve() {
    let track = timing_test(0);
    let c = cards();
    let f = Fleet::loaded(20, 120000);
    let mut m = model(&c, &track);
    m.key.exit = ExitState::Approach;
    let mut braking = 0;
    let run = m
        .run_observed(f.train(), |o| {
            if o.pneumatic_n + o.dynamic_n > 0. {
                braking += 1;
                let remaining = 5000. - o.head_m;
                assert!(
                    (o.speed_m_s.powi(2) - 0.8 * remaining).abs() < 1e-8,
                    "off target {o:?}"
                );
            }
        })
        .unwrap();
    eprintln!(
        "class 7 on 0.4 m/s² target, {braking} brake steps, DB={} J, air={} J",
        run.dynamic_j, run.pneumatic_j
    );
    assert!(braking > 5 && run.exit_speed_m_s.abs() < 1e-12);
    assert!(run.dynamic_j > 0. && run.pneumatic_j > 0.);
    let (checked, report) = m.run_with_balance(f.train()).unwrap();
    assert_eq!(run, checked);
    assert!(report.closes && report.terms.d_ke_j == 0., "{report:?}");
    assert!(run.raw.bounds.iter().any(|b| b.use_ == BoundUse::Stopping));
    m.key.class = TrainClassId(8);
    let missing = m.run(f.train()).unwrap();
    assert!(missing.exit_speed_m_s > 0.);
    assert!(
        missing
            .raw
            .bounds
            .iter()
            .all(|b| !matches!(b.use_, BoundUse::Stopping | BoundUse::Securement))
    );
    m.key.exit = ExitState::Stop;
    assert_eq!(m.run(f.train()), Err(Error::MissingCurve));
    m.key.class = TrainClassId(7);
    m.control.curve.as_mut().unwrap().pneumatic_mm_s2 = 0;
    assert_eq!(m.run(f.train()), Err(Error::BrakeCapacity));
}

#[test]
fn energy_and_fuel_reported() {
    use frr_core::time::Tick;
    use frr_micro::energy::{FuelRateCard, fuel_ml, wheel_energy};
    let (track, cards, engine) = analytic(0);
    let m = model(&cards, &track);
    let run = m.run(engine.train()).unwrap();
    close(run.raw.wheel_j_f64, 1000. * 18000., 1e-9);
    close(run.raw.fuel_ml_f64, 80. * 600., 1e-9);
    let (checked, report) = m.run_with_balance(engine.train()).unwrap();
    assert_eq!(run, checked);
    let profile = [(Tick::ZERO, 1000., 0.), (Tick::new(600000), 1000., 60.)];
    close(report.terms.d_ke_j, wheel_energy(&profile), 1e-9);
    assert!(report.closes, "{report:?}");
    let fuel = fuel_ml(&FuelRateCard::from(RATES), &[(8, Tick::new(600000))]);
    close(run.raw.fuel_ml_f64, fuel as f64, 1e-9);
    assert_eq!(
        run.fuel,
        FuelBasis::Estimated {
            card: RATES.digest()
        }
    );
    let mut half = m;
    half.control.notch = 4;
    let other = half.run(engine.train()).unwrap();
    close(other.raw.fuel_ml_f64, 40. * 600., 1e-9);
}

#[test]
fn upper_mass_rounds_down() {
    let track = timing_test(12000);
    let c = cards();
    let m = model(&c, &track);
    let low = Fleet::loaded(21, 114000);
    let high = Fleet::loaded(21, 115000);
    let a = low.consist.mass_kg();
    let b = high.consist.mass_kg();
    // Independent solution F = Davis + M g i, 21 loads + 2 engines.
    let ceiling = (4e6 / 11. - 21. * 1513.6 - 2. * 2911.) / (9.80665 * 0.012);
    assert!((a as f64) < ceiling && ceiling < (b as f64));
    let cases = [high.train(), low.train()];
    let rating = m.rate(family(&cases), M1).unwrap().row;
    eprintln!(
        "support {:?}, intersection at {ceiling} kg",
        rating.supported_gross_kg
    );
    assert_eq!(rating.supported_gross_kg, [a, b]);
    assert_eq!(rating.max_admitted_gross_kg, Some(a));
    assert!(rating.admits(a) && !rating.admits(a - 1) && !rating.admits(b));
    assert_eq!(
        m.rate(family(&[low.train(), high.train()]), M1)
            .unwrap()
            .row,
        rating
    );
    assert_eq!(
        m.rate(family(&[low.train(), low.train()]), M1),
        Err(Error::LoadingFamily)
    );
}

#[test]
fn basis_covers_inputs() {
    use std::collections::BTreeSet;
    let track = timing_test(12000);
    let c = cards();
    let f = Fleet::loaded(20, 120000);
    let m = model(&c, &track);
    let base = rated(&m, &f);
    let mut p = profile(None);
    p.grade = Blake3::hash(b"a different grade card");
    let t = Track::new(&p, &[section(0, END, 12000)], TIMING, &[], &[]).unwrap();
    let mut isolated = Fleet::loaded(20, 120000);
    isolated.kinds[0] = Vehicle::Isolated;
    let mut policy = m;
    policy.control.notch = 7;
    let cases = [f.train()];
    let mut changed = family(&cases);
    changed.id = Blake3::hash(b"other family");
    let minimum = ServiceMinimum {
        sustain_mm_s: 11001,
        ..M1
    };
    let ids = BTreeSet::from([
        base.basis,
        rated(&model(&c, &t), &f).basis,
        rated(&m, &Fleet::loaded(19, 120000)).basis,
        rated(&m, &isolated).basis,
        m.rate(changed, M1).unwrap().row.basis,
        rated(&policy, &f).basis,
        m.rate(family(&cases), minimum).unwrap().row.basis,
    ]);
    assert_eq!(ids.len(), 7);
    assert_eq!(base, rated(&m, &f));
    eprintln!(
        "six independent input changes produced six distinct alternatives to {}",
        base.basis
    );
}

#[test]
fn raw_bounds_typed_by_milestones() {
    use MovementMilestone::*;
    let track = timing_test(0);
    let c = cards();
    let f = Fleet::loaded(20, 120000);
    let mut m = model(&c, &track);
    m.key.exit = ExitState::Stop;
    let mut tail = None;
    let run = m
        .run_observed(f.train(), |o| {
            if (o.head_m - 3330.).abs() < 1e-10 {
                tail = Some(o.elapsed_s);
            }
        })
        .unwrap();
    let t = tail.unwrap() * 1000.;
    let from = HeadEntry {
        unit: UnitRole::This,
    };
    let expected = [
        (
            BoundUse::Headway,
            from,
            HeadEntry {
                unit: UnitRole::Next,
            },
            t + 5000.,
        ),
        (
            BoundUse::Occupancy,
            from,
            TailClear {
                unit: UnitRole::This,
            },
            t,
        ),
        (BoundUse::Stopping, Grant, StopComplete, run.raw.run_ms_f64),
        (
            BoundUse::Securement,
            StopComplete,
            SecurementComplete,
            60000.,
        ),
    ];
    assert_eq!(run.raw.bounds.len(), expected.len());
    for (b, (use_, from, to, v)) in run.raw.bounds.iter().zip(expected) {
        assert_eq!((b.use_, b.from, b.to), (use_, from, to));
        close(b.value_ms_f64, v, 1e-12);
    }
}

#[test]
fn overlapping_caps_apply_to_the_rear_and_do_not_alias_a_gap() {
    let cap = |from_mm, to_mm, limit_mm_s| Restriction {
        from_mm,
        to_mm,
        limit_mm_s,
    };
    let a = cap(3_500_000, 3_900_000, 12000);
    let b = cap(3_750_000, 4_100_000, 8000);
    let split = cap(3_500_000, 3_750_000, 12000);
    let build = |caps: &[Restriction]| {
        Track::new(&profile(None), &[section(0, END, 0)], TIMING, caps, &[]).unwrap()
    };
    let track = build(&[b, a, a]);
    assert_eq!(track.restrictions(), [split, b]);
    assert_eq!(track.restriction_id(), build(&[split, b]).restriction_id());
    let gap = cap(3_500_000, 3_749_999, 12000);
    assert_ne!(track.restriction_id(), build(&[gap, b]).restriction_id());
    let c = cards();
    let mut m = model(&c, &track);
    let f = Fleet::loaded(20, 120000);
    let mut held = false;
    let mut released = false;
    let r = m
        .run_observed(f.train(), |o| {
            if (3750.0..=4430.0).contains(&o.head_m) {
                assert!(o.speed_m_s <= 8. + 1e-10, "rear still in 8 m/s cap: {o:?}");
                held |= o.head_m > 4100. && (o.speed_m_s - 8.).abs() < 1e-10;
            }
            released |= o.head_m > 4430. && o.speed_m_s > 8.1;
        })
        .unwrap();
    assert!(held && released);
    assert_eq!(rated(&m, &f).max_admitted_gross_kg, None);
    m.key.restriction = RestrictionProfileId::NONE;
    assert_eq!(m.run(f.train()), Err(Error::Restriction));
    eprintln!(
        "overlap resolved, 330 m rear clearance observed on {}",
        r.raw.key.restriction.0
    );
}

#[test]
fn wrong_entry_speed_unobserved_tail_and_invalid_power_mask() {
    let timing = TimingPoints {
        protected_exit_mm: 4_950_000,
        ..TIMING
    };
    let track = Track::new(&profile(None), &[section(0, END, 0)], timing, &[], &[]).unwrap();
    let c = cards();
    let mut m = model(&c, &track);
    let mut f = Fleet::loaded(20, 120000);
    m.key.entry = EntryState::AtSpeed;
    m.control.entry_mm_s = 30000;
    assert_eq!(m.run(f.train()), Err(Error::EntrySpeed));
    m.control.entry_mm_s = 11000;
    let r = m.run(f.train()).unwrap();
    assert!(
        r.raw.bounds.is_empty(),
        "cannot extrapolate tail clearance: {r:?}"
    );
    f.kinds[2] = Vehicle::Powered;
    assert_eq!(m.run(f.train()), Err(Error::Makeup));
    eprintln!("overspeed and mismatched locomotive rejected, no unobserved clearance promised");
}

#[test]
fn late_ruling_grade_and_initial_rear_cannot_escape_support() {
    let c = cards();
    let mut f = Fleet::loaded(20, 120000);
    f.kinds[1] = Vehicle::Isolated;
    let sections = [section(0, 3_500_000, 0), section(3_500_000, END, 12000)];
    let gap = (1_900_000, 1_950_000);
    let gapped = Track::new(&profile(Some(gap)), &sections, TIMING, &[], &[]).unwrap();
    let m = model(&c, &gapped);
    assert_eq!(
        m.run(f.train()),
        Err(Error::SupportGap(SupportGap {
            key: m.key,
            interval: gap
        }))
    );
    let track = Track::new(&profile(None), &sections, TIMING, &[], &[]).unwrap();
    let m = model(&c, &track);
    let entry = m.forces(f.train(), TIMING.entry_mm, 11000).unwrap();
    assert!(entry.effort_n > entry.resistance_n());
    assert_eq!(rated(&m, &f).max_admitted_gross_kg, None);
    eprintln!("initial rear covers {gap:?}, later grade defeats a start-only service check");
}
