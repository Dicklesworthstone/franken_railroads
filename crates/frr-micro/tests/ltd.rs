//! BD-0085.2 unit tests: the consist grade (§15.13) and the analytic
//! two-mass draft-gear model (PO-MICRO-4, FX-KERN-13).

use frr_core::{
    ContentHash,
    key::{ConsistRevision, EntityKey, EntityKind, EntityKindRegistry, Sha256, SnapshotId},
    quantity::Mm,
};
use frr_micro::ltd::{
    AxleLoad, Consist, DraftGear, GradeError, GradeRun, GradeSupport, ModelError, TwoMass,
    VehicleMass, grade_error_ppm, line_grade_at, line_grades, train_grade,
};
use frr_net_schema::{
    AnchorId, CorrelatedError, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef,
    Measure, MethodCardId, ProfileSupport, RailProfile, SpanRef, Step, StructureInterval,
    StructureIntervalRef, StructureKind, TimeBound, TrackSlot, ValidWindow, VerticalDatum,
};

const CARS: u64 = 100;
const CAR_MM: u32 = 15_000;
const LINE_MM: u64 = 10_000_000;
/// Where the line steps from level to 1%.
const KNEE_MM: u64 = 5_000_000;
/// The 1.5 km train with its first half past the knee.
const HEAD_MM: u64 = KNEE_MM + 750_000;
const SMOOTHING_M: u32 = 20;
const EXACT: CorrelatedError = CorrelatedError {
    sd_mm: 0,
    correlation_length_m: 0,
};

/// Bit-exact float equality.
fn exactly(got: f64, want: f64, what: &str) {
    assert!(
        got.to_bits() == want.to_bits(),
        "{what}: got {got:e} J, want {want:e} J"
    );
}

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(EntityKind::new_checked(kind, registry).unwrap(), serial).unwrap()
}

fn revision() -> ConsistRevision {
    ConsistRevision {
        train: key(2, 1),
        rev: 1,
        digest: ContentHash::hash(b"bd-0085.2 consist"),
    }
}

/// 100 cars of 100 t, 15 m over strikers, four axles placed symmetrically.
fn consist() -> Consist {
    let axles: Vec<_> = [2_000, 3_800, 11_200, 13_000]
        .into_iter()
        .map(|offset_mm| AxleLoad {
            offset_mm,
            mass_kg: 25_000,
        })
        .collect();
    let vehicles: Vec<_> = (1..=CARS)
        .map(|serial| VehicleMass {
            entity: key(3, serial),
            length_mm: CAR_MM,
            axles: axles.clone(),
        })
        .collect();
    Consist::new(revision(), &vehicles).unwrap()
}

fn at(mm: u64) -> Measure {
    Measure::Linear { s: Mm::new(mm) }
}

fn span() -> SpanRef {
    let release = SnapshotId(Sha256([7; 32]));
    let birth = LinkBirthKey::generated(
        release,
        AnchorId::new(1),
        AnchorId::new(2),
        0,
        Mm::ZERO,
        Mm::new(LINE_MM),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(ContentHash::hash(b"bd-0085.2 geometry")),
    };
    SpanRef::linear(link, Mm::ZERO, Mm::new(LINE_MM), TrackSlot::Corridor).unwrap()
}

fn method() -> MethodCardId {
    MethodCardId::from_digest(ContentHash::hash(b"bd-0085.2 method"))
}

fn reconstructed() -> GradeSupport {
    GradeSupport::Reconstructed {
        method: method(),
        smoothing_m: SMOOTHING_M,
    }
}

fn profile(support: Vec<Step<ProfileSupport>>, error: CorrelatedError) -> RailProfile {
    RailProfile {
        span: span(),
        valid: ValidWindow::from_raw_bounds(TimeBound::Open, TimeBound::Open),
        datum: VerticalDatum::Other("bd-0085.2/v1".into()),
        support,
        method: method(),
        smoothing_m: SMOOTHING_M,
        error,
        elevations: ContentHash::hash(b"bd-0085.2 elevations"),
        grade: ContentHash::hash(b"bd-0085.2 grade"),
        inputs: vec![],
    }
}

fn step(s0: u64, s1: u64, support: ProfileSupport) -> Step<ProfileSupport> {
    Step::new(at(s0), at(s1), support).unwrap()
}

fn at_grade() -> ProfileSupport {
    ProfileSupport::AtGrade {
        alignment_tol_mm: 0,
    }
}

fn level_then_one_percent() -> [GradeRun; 2] {
    [
        GradeRun {
            from_mm: 0,
            to_mm: KNEE_MM,
            grade_ppm: 0,
        },
        GradeRun {
            from_mm: KNEE_MM,
            to_mm: LINE_MM,
            grade_ppm: 10_000,
        },
    ]
}

/// Input: 100 equal cars straddling a 0 → 1% transition at mid-train.
/// Expect about 0.5% mass-weighted while the head reads 1%.
/// Failure: a point mass at the head stands in for the consist.
#[test]
fn train_grade_mass_weighted() {
    let p = profile(vec![step(0, LINE_MM, at_grade())], EXACT);
    let line = line_grades(&p, &level_then_one_percent()).unwrap();
    let c = consist();
    assert_eq!((c.length_mm(), c.mass_kg()), (1_500_000, 10_000_000));
    assert_eq!(c.vehicles()[1].centre_mm, 22_500);

    let head = line_grade_at(&line, HEAD_MM).unwrap();
    assert_eq!(head.grade_ppm, 10_000, "the head reads 1%");
    let train = train_grade(&c, HEAD_MM, &line).unwrap();
    let one_car = 10_000 / CARS as i32;
    assert!(
        (train.mass_weighted_ppm - 5_000).abs() <= one_car,
        "mass-weighted {} ppm",
        train.mass_weighted_ppm
    );
    // Cars 0..=49 stand past the knee, cars 50..=99 before it.
    assert_eq!(train.mass_weighted_ppm, 5_000);
    assert_eq!(train.support, reconstructed());
    assert_eq!((train.consist, train.head_mm), (revision(), HEAD_MM));

    let past = train_grade(&c, KNEE_MM + 1_500_000, &line).unwrap();
    assert_eq!(
        past.mass_weighted_ppm, 10_000,
        "the whole train past the knee"
    );
    assert_eq!(
        train_grade(&c, 1_000_000, &line),
        Err(GradeError::OffProfile { position: 66 }),
        "the 67th car would hang off the profile start"
    );
}

/// Input: the same train with one car partly on an unsupported interval that
/// misses its mass centre. Expect `UnsupportedInterval`.
/// Failure: an unmeasured grade is averaged away.
#[test]
fn train_grade_unsupported_if_any_car() {
    let c = consist();
    let car = c.vehicles()[70];
    let rear = HEAD_MM - car.front_mm - u64::from(car.length_mm);
    let centre = HEAD_MM - car.centre_mm;
    let (a, b) = (rear + 1_000, rear + 6_000);
    assert!(b <= centre, "the interval misses the car's mass centre");
    let unsupported = ProfileSupport::Unsupported {
        reason: "terrain only".into(),
    };
    let p = profile(
        vec![
            step(0, a, at_grade()),
            step(a, b, unsupported),
            step(b, LINE_MM, at_grade()),
        ],
        EXACT,
    );
    let line = line_grades(&p, &level_then_one_percent()).unwrap();
    let train = train_grade(&c, HEAD_MM, &line).unwrap();
    assert_eq!(
        train.support,
        GradeSupport::UnsupportedInterval { structure: None }
    );
    assert_eq!(
        train.mass_weighted_ppm, 5_000,
        "the grade is still reported"
    );

    let clear = train_grade(&c, b + c.length_mm(), &line).unwrap();
    assert_eq!(
        clear.support,
        reconstructed(),
        "no car touches the interval"
    );
}

/// Input: the four D3 `ProfileSupport` cases. Expect Reconstructed,
/// Reconstructed, UnsupportedInterval, UnsupportedInterval.
/// Failure: a tunnel is read as measured grade.
#[test]
fn support_mapping_d3() {
    let span = span();
    let structure = |s0: u64, s1: u64, kind: StructureKind, constraint: Option<ContentHash>| {
        ProfileSupport::Structure(Box::new(StructureInterval {
            key: StructureIntervalRef::new(span, at(s0), at(s1)).unwrap(),
            kind,
            asset: None,
            evidence: vec![],
            constraint,
        }))
    };
    let bridge = structure(
        1_000,
        2_000,
        StructureKind::Bridge,
        Some(ContentHash::hash(b"deck survey")),
    );
    let tunnel = structure(2_000, 3_000, StructureKind::Tunnel, None);
    let tunnel_key = StructureIntervalRef::new(span, at(2_000), at(3_000)).unwrap();
    let unsupported = ProfileSupport::Unsupported {
        reason: "no rail evidence".into(),
    };
    let tunnel_grade = GradeSupport::UnsupportedInterval {
        structure: Some(tunnel_key),
    };
    let none = GradeSupport::UnsupportedInterval { structure: None };
    let cases = [
        (at_grade(), reconstructed()),
        (bridge.clone(), reconstructed()),
        (tunnel.clone(), tunnel_grade),
        (unsupported.clone(), none),
    ];
    for (support, want) in &cases {
        assert_eq!(
            GradeSupport::from_profile(support, method(), SMOOTHING_M),
            *want,
            "{support:?}"
        );
    }

    // One run across all four splits where the support changes.
    let p = profile(
        vec![
            step(0, 1_000, at_grade()),
            step(1_000, 2_000, bridge),
            step(2_000, 3_000, tunnel),
            step(3_000, 4_000, unsupported),
        ],
        EXACT,
    );
    let run = GradeRun {
        from_mm: 0,
        to_mm: 4_000,
        grade_ppm: 2_000,
    };
    let line = line_grades(&p, &[run]).unwrap();
    let got: Vec<_> = line
        .iter()
        .map(|g| (g.from_mm, g.to_mm, g.support))
        .collect();
    let want: [(u64, u64, GradeSupport); 4] = [
        (0, 1_000, reconstructed()),
        (1_000, 2_000, reconstructed()),
        (2_000, 3_000, tunnel_grade),
        (3_000, 4_000, none),
    ];
    assert_eq!(got, want);
    let digest = p.profile_digest();
    assert!(
        line.iter()
            .all(|g| g.profile == digest && g.grade_ppm == 2_000)
    );
}

/// Input: a profile whose correlation length (5 km) is longer than the
/// 1.5 km train. Expect the train-grade error to equal the single-interval
/// error, not error/√n. Failure: correlated profile error is understated.
#[test]
fn correlated_error_not_independent() {
    let error = CorrelatedError {
        sd_mm: 50,
        correlation_length_m: 5_000,
    };
    let p = profile(vec![step(0, LINE_MM, at_grade())], error);
    let runs: Vec<_> = (0..LINE_MM / 100_000)
        .map(|i| GradeRun {
            from_mm: i * 100_000,
            to_mm: (i + 1) * 100_000,
            grade_ppm: if i % 2 == 0 { 3_000 } else { -1_000 },
        })
        .collect();
    let line = line_grades(&p, &runs).unwrap();
    let single = line[0].error_ppm;
    // ⌈√2 · 50 mm · 10⁶ / 5,000,000 mm⌉ = ⌈14.14⌉
    assert_eq!(single, 15);
    assert!(line.iter().all(|g| g.error_ppm == single));

    let train = train_grade(&consist(), HEAD_MM, &line).unwrap();
    assert_eq!(
        train.error_ppm, single,
        "correlated error is not divided by √n"
    );
    let independent = single.div_ceil(10);
    assert_ne!(train.error_ppm, independent);

    // A correlation length shorter than the run leaves the run as the scale.
    let short = CorrelatedError {
        sd_mm: 50,
        correlation_length_m: 10,
    };
    assert_eq!(grade_error_ppm(short, 100_000), 708);
    assert_eq!(grade_error_ppm(EXACT, 100_000), 0);
}

/// Input: 1 MN/m compressed quasi-statically by 1 cm, finishing at rest.
/// Expect 50 J in ΔU_recoverable, 0 J dissipation, ΔKE = ΔPE = 0.
/// Failure: stored energy is missed or misfiled.
#[test]
fn two_mass_50j_stored() {
    let model = TwoMass::new(50_000, 50_000, DraftGear::linear(1_000_000), 0).unwrap();
    let run = model.quasi_static_compression(10_000);
    exactly(run.d_u_recoverable_j, 50.0, "ΔU_recoverable");
    exactly(run.w_internal_dissipation_j, 0.0, "W_internal_dissipation");
    exactly(run.d_ke_j, 0.0, "ΔKE");
    exactly(run.d_pe_j, 0.0, "ΔPE");
    exactly(run.w_external_j, 50.0, "W_external");
    exactly(run.residual_j(), 0.0, "residual");
    // FX-KERN-13's mutant: the balance without ΔU_recoverable misses by 50 J.
    let without_store =
        (run.w_external_j - (run.right_hand_side_j() - run.d_u_recoverable_j)).abs();
    exactly(without_store, 50.0, "residual without ΔU_recoverable");

    // On a 1% grade the lift is ΔPE and the store is unchanged.
    let uphill = TwoMass::new(50_000, 50_000, DraftGear::linear(1_000_000), 10_000)
        .unwrap()
        .quasi_static_compression(10_000);
    exactly(uphill.d_u_recoverable_j, 50.0, "ΔU_recoverable uphill");
    let lift = 50_000.0 * 9.806_65 * (0.01 / 1.0001f64.sqrt()) * 0.01;
    assert!(
        (uphill.d_pe_j - lift).abs() <= 1e-9 * lift,
        "{}",
        uphill.d_pe_j
    );
    assert!(uphill.balances(0.0, 1e-12), "{uphill:?}");

    // Deadband travel stores nothing: 15 mm with 5 mm free is 10 mm of gear.
    let slack = DraftGear::new(1_000_000, 1_000_000, 5_000).unwrap();
    let slack = TwoMass::new(50_000, 50_000, slack, 0)
        .unwrap()
        .quasi_static_compression(15_000);
    exactly(
        slack.d_u_recoverable_j,
        50.0,
        "ΔU_recoverable past the deadband",
    );
}

/// Input: a load-unload cycle with distinct branches. Expect the store to
/// return to zero and the loop area to equal the dissipation.
/// Failure: hysteresis loss is unaccounted.
#[test]
fn two_mass_load_unload_cycle() {
    let gear = DraftGear::new(2_000_000, 500_000, 5_000).unwrap();
    let model = TwoMass::new(50_000, 50_000, gear, 0).unwrap();
    let peak = 25_000u32;
    let cycle = model.load_unload_cycle(peak);
    exactly(cycle.d_u_recoverable_j, 0.0, "store after the cycle");

    // The loop area from the force path: trapezoids at 1 µm on each branch.
    let path = |branch: fn(&DraftGear, i64) -> f64| -> f64 {
        (0..i64::from(peak))
            .map(|c| 0.5 * (branch(&gear, c) + branch(&gear, c + 1)) * 1e-6)
            .sum()
    };
    let loop_area = path(DraftGear::loading_force_n) - path(DraftGear::unloading_force_n);
    // (2.0 − 0.5) MN/m × (0.02 m)² / 2 = 300 J
    assert!((loop_area - 300.0).abs() <= 1e-9 * 300.0, "{loop_area}");
    assert!((cycle.w_internal_dissipation_j - loop_area).abs() <= 1e-9 * loop_area);
    assert!((cycle.w_external_j - loop_area).abs() <= 1e-9 * loop_area);
    assert!(cycle.balances(0.0, 1e-12), "{cycle:?}");

    // Held at the peak, the recoverable store and the loss are reported apart.
    let held = model.quasi_static_compression(peak);
    exactly(held.d_u_recoverable_j, 100.0, "ΔU_recoverable at the peak");
    exactly(held.w_internal_dissipation_j, 300.0, "loss at the peak");
    exactly(held.w_external_j, 400.0, "W_external at the peak");

    // Green control: one branch has no loop.
    let elastic = TwoMass::new(50_000, 50_000, DraftGear::linear(2_000_000), 0)
        .unwrap()
        .load_unload_cycle(peak);
    exactly(elastic.w_internal_dissipation_j, 0.0, "elastic loss");
    exactly(elastic.w_external_j, 0.0, "elastic net work");
    assert_eq!(
        DraftGear::new(500_000, 2_000_000, 0),
        Err(ModelError::UnloadingStifferThanLoading)
    );
}

/// Input: free oscillation from a 1 cm offset. Expect the trajectory within
/// 10⁻⁹ of the closed form, relative to the offset (positions) and to the
/// peak relative speed (velocities). The reference is an RK4 integration of
/// each body's own equation of motion. Failure: the reference model is not
/// exact enough to judge T2b.
#[test]
fn two_mass_closed_form_1e9() {
    let (m1, m2, k) = (60_000.0, 40_000.0, 1_000_000.0);
    let model = TwoMass::new(60_000, 40_000, DraftGear::linear(1_000_000), 0).unwrap();
    let osc = model.free_oscillation(10_000).unwrap();
    let c0 = osc.offset_m();
    let omega2 = k * (m1 + m2) / (m1 * m2);
    assert!((osc.omega_rad_s().powi(2) - omega2).abs() <= 1e-12 * omega2);

    // State: head and tail displacement, head and tail velocity.
    let motion = |s: [f64; 4]| -> [f64; 4] {
        let force = k * (c0 + s[1] - s[0]);
        [s[2], s[3], force / m1, -force / m2]
    };
    let steps = 20_000u32;
    let dt = osc.period_s() / f64::from(steps);
    let mut s = [0.0; 4];
    let (mut worst_x, mut worst_v) = (0.0f64, 0.0f64);
    for n in 1..=steps {
        s = rk4(&motion, s, dt);
        let cf = osc.state(f64::from(n) * dt);
        worst_x = worst_x
            .max((s[0] - cf.head_m).abs())
            .max((s[1] - cf.tail_m).abs());
        worst_v = worst_v
            .max((s[2] - cf.head_m_s).abs())
            .max((s[3] - cf.tail_m_s).abs());
    }
    let x_rel = worst_x / c0;
    let v_rel = worst_v / (c0 * osc.omega_rad_s());
    eprintln!("closed form vs RK4 over one period: x {x_rel:e}, v {v_rel:e}");
    assert!(x_rel <= 1e-9 && v_rel <= 1e-9);

    // Kinetic, potential and stored energy trade with no residual.
    for grade_ppm in [0, 10_000] {
        let osc = TwoMass::new(60_000, 40_000, DraftGear::linear(1_000_000), grade_ppm)
            .unwrap()
            .free_oscillation(10_000)
            .unwrap();
        for t in [0.1, 0.37, 1.9] {
            let e = osc.energy(t);
            exactly(e.w_external_j, 0.0, "W_external in free oscillation");
            assert!(e.balances(0.0, 1e-9), "grade {grade_ppm} t {t}: {e:?}");
        }
    }
    let hysteretic = DraftGear::new(2, 1, 0).unwrap();
    assert_eq!(
        TwoMass::new(1, 1, hysteretic, 0)
            .unwrap()
            .free_oscillation(1),
        Err(ModelError::NotElastic)
    );
}

fn rk4(f: &impl Fn([f64; 4]) -> [f64; 4], s: [f64; 4], dt: f64) -> [f64; 4] {
    let add =
        |a: [f64; 4], b: [f64; 4], h: f64| -> [f64; 4] { std::array::from_fn(|i| a[i] + h * b[i]) };
    let k1 = f(s);
    let k2 = f(add(s, k1, dt / 2.0));
    let k3 = f(add(s, k2, dt / 2.0));
    let k4 = f(add(s, k3, dt));
    std::array::from_fn(|i| s[i] + dt / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]))
}
