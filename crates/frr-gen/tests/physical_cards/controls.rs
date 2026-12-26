//! Independent Shortline-1 force-balance control. The high-resolution
//! polynomial is test-only. The live path remains rational at 1 mm/s.
use std::{fs::File, io::Write, path::PathBuf};

use frr_core::quantity::Rational;
use frr_gen::performance::{Makeup, RailCondition, ShortlinePerformance};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Control {
    id: String,
    loaded_cars: u32,
    locomotives: u32,
    notch: u8,
    rail: String,
    grade_ppm: i32,
    duty_mm_s: u32,
    gross_kg: u64,
    grade_force_mn: i64,
    power_w: i64,
    davis_mn: [i64; 3],
    root_nm_s: [i64; 2],
    single_loco_root_nm_s: [i64; 2],
}

pub(super) struct Answer {
    pub v: f64,
    pub fixed: u32,
    pub one: u32,
    pub gross: u64,
    pub duty: u32,
}

impl Control {
    fn check(&self, model: &ShortlinePerformance, single: bool) -> (f64, u32) {
        let removed = i64::from(single);
        let powered = self.locomotives - u32::from(single);
        let train = Makeup {
            loaded_cars: self.loaded_cars,
            empty_cars: 0,
            locomotives: powered,
            powered_locomotives: powered,
        };
        let gross = self.gross_kg - 180_000 * u64::from(single);
        let grade = self.grade_force_mn - removed * 21_182_364;
        let power = self.power_w - removed * 2_000_000;
        let [a, b, c] = self.davis_mn;
        let (a, b, c) = (
            grade + a - removed * 1_800_000,
            b - removed * 35_000,
            c - removed * 6_000,
        );
        let [lo, hi] = if single {
            self.single_loco_root_nm_s
        } else {
            self.root_nm_s
        };
        assert_eq!(hi, lo + 1);

        // Evaluate v*(A+grade+B*v+C*v²)-1000*P at both rational endpoints.
        // Horner form keeps the intermediate products within i128.
        let residual = |speed: i64| {
            const NM: i128 = 1_000_000_000;
            let v = i128::from(speed);
            ((i128::from(c) * v + i128::from(b) * NM) * v + i128::from(a) * NM * NM) * v
                - i128::from(power) * 1000 * NM.pow(3)
        };
        assert!(
            residual(lo) < 0 && residual(hi) > 0,
            "reference bracket invalid for {powered} engines"
        );
        let mut lower = 1.0;
        let mut upper = 29.0;
        for _ in 0..60 {
            let v = (lower + upper) / 2.0;
            let drag = (a as f64 + b as f64 * v + c as f64 * v * v) / 1000.0;
            if power as f64 / v > drag {
                lower = v;
            } else {
                upper = v;
            }
        }
        let v = (lower + upper) / 2.0;
        assert!((lo as f64..=hi as f64).contains(&(v * 1e9)));
        assert!((v - lo as f64 / 1e9).abs() / v < 1e-9);
        let effort = power as f64 / v;
        assert!(effort < f64::from(powered) * 400_000.0);
        assert!(effort < 0.30 * f64::from(powered) * 180_000.0 * 9.80665);

        let rail = RailCondition::Dry;
        let fixed = model
            .sustaining_speed_mm_s(train, self.notch, rail, self.grade_ppm)
            .unwrap()
            .unwrap();
        assert_eq!(i64::from(fixed), lo / 1_000_000);
        let at = |speed| {
            model
                .balance(train, self.notch, rail, self.grade_ppm, speed)
                .unwrap()
        };
        assert!(at(fixed).net_force_mn >= Rational::ZERO);
        assert!(at(fixed + 1).net_force_mn < Rational::ZERO);
        let duty = at(self.duty_mm_s);
        assert_eq!(duty.gross_mass.get(), gross);
        assert_eq!(
            duty.grade_force_mn,
            Rational::from_integer(i128::from(grade))
        );
        assert_eq!(
            duty.tractive_effort_mn,
            Rational::new(i128::from(power) * 1_000_000, u128::from(self.duty_mm_s)).unwrap()
        );
        assert_eq!(duty.net_force_mn > Rational::ZERO, !single);
        eprintln!(
            "{powered} locomotive(s), {gross} kg, root {v:.12} m/s, {fixed} mm/s, force at duty {:?}",
            duty.net_force_mn
        );
        (v, fixed)
    }
}

pub(super) fn solve(model: &ShortlinePerformance, grade: i32) -> Answer {
    let input: Control = toml::from_str(include_str!(
        "../../../../fixtures/shortline/balancing-speed.toml"
    ))
    .unwrap();
    assert_eq!(input.id, "gen:shortline/v1");
    assert_eq!(input.rail, "dry");
    assert_eq!(
        (
            input.loaded_cars,
            input.locomotives,
            input.notch,
            input.gross_kg
        ),
        (20, 2, 8, 2_760_000)
    );
    assert_eq!((input.grade_ppm, input.duty_mm_s), (12_000, 11_000));
    assert_eq!(input.grade_ppm, grade);
    let (v, fixed) = input.check(model, false);
    let (_, one) = input.check(model, true);
    assert!((11.07..=11.09).contains(&v));
    assert!(one < input.duty_mm_s && input.duty_mm_s <= fixed);
    Answer {
        v,
        fixed,
        one,
        duty: input.duty_mm_s,
        gross: input.gross_kg,
    }
}

/// E2E invokes one exact test per artifact. Ordinary test runs have no I/O.
pub(super) fn publish(name: &str, value: &Value) {
    if let Some(out) = std::env::var_os("FRR_SHORTLINE_PHYSICS_OUT") {
        let mut file = File::create_new(PathBuf::from(out).join(name)).unwrap();
        writeln!(file, "{value}").unwrap();
    }
}
