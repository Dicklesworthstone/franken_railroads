//! BD-0082.2 tests 3, 8 and 9. These tests also produce the two physical
//! artifacts consumed by e2e/gen_shortline_worlds.sh.
#[path = "physical_cards/controls.rs"]
mod controls;

use frr_core::{
    quantity::Rational,
    refusal::{RcFamily, RetryClass, row},
};
use frr_gen::{
    generated::{PROFILE_ID, ShortlineCards},
    performance::{Makeup, RailCondition, ShortlinePerformance},
    world::WorldError,
};
use serde_json::json;

#[test]
fn tedb_min_of_three() {
    let model = ShortlinePerformance::load().unwrap();
    let engine = Makeup {
        loaded_cars: 0,
        empty_cars: 0,
        locomotives: 1,
        powered_locomotives: 1,
    };
    let mut binding = [0; 3];
    for (rail, mu) in [
        (RailCondition::Dry, 300),
        (RailCondition::Wet, 200),
        (RailCondition::LowAdhesion, 120),
    ] {
        for notch in 1u8..=8 {
            for speed in (500..=29_000).step_by(500) {
                let observed = model
                    .balance(engine, notch, rail, 0, speed)
                    .unwrap()
                    .tractive_effort_mn;
                // Independently derive the per-engine mN limits, with power
                // in W and input speed in mm/s.
                let limits = [
                    Rational::new(mu * 180_000 * 980_665, 100_000).unwrap(),
                    Rational::from_integer(400_000_000),
                    Rational::new(i128::from(notch) * 250_000 * 1_000_000, u128::from(speed))
                        .unwrap(),
                ];
                let (which, expected) = limits
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, bound)| **bound)
                    .unwrap();
                assert_eq!(observed, *expected, "{rail:?}, notch {notch}, {speed} mm/s");
                binding[which] += 1;
            }
        }
    }
    assert_eq!(binding.iter().sum::<u32>(), 3 * 8 * 58);
    assert!(
        binding.into_iter().all(|n| n > 0),
        "an unexercised limit: {binding:?}"
    );
    eprintln!(
        "1392 tractive-effort cases. Binding limits [adhesion, continuous, power] = {binding:?}."
    );
}

#[test]
fn balancing_speed_11_08() {
    let cards = ShortlineCards::load().unwrap();
    let pins = cards.digests();
    let (model, profile) = cards.into_parts();
    let grade = profile
        .max_uphill_grade_ppm(0, profile.length_mm())
        .unwrap();
    let answer = controls::solve(&model, grade);
    let report = json!({
        "reality":"no-claim", "basis":"TARGET", "synthetic":true,
        "davis":pins.davis, "tedb":pins.tedb, "profile":pins.profile.to_content_hash(),
        "v":answer.v, "fixed_mm_s":answer.fixed, "one_loco_mm_s":answer.one,
        "one_loco_fails":answer.one < answer.duty, "two_locos_pass":answer.fixed >= answer.duty,
        "grade_ppm":grade, "gross_kg":answer.gross, "duty_mm_s":answer.duty
    });
    eprintln!("PHYSICAL_D0 {report}");
    controls::publish("balance.json", &report);
}

#[test]
fn card_digest_mismatch_refused() {
    let originals = [
        include_str!("../cards/davis-sl1-v1.toml"),
        include_str!("../cards/tedb-sl1-v1.toml"),
        include_str!("../cards/profile-sl1-v1.toml"),
    ];
    let mut accepted = 0;
    let mut refusals = Vec::new();
    let mut code = None;
    for (i, (name, before, after)) in [
        ("davis:sl1-synthetic/v1", "1100000", "1100001"),
        ("tedb:sl1-synthetic/v1", "2000000", "2000001"),
        (PROFILE_ID, "28000", "28001"),
    ]
    .into_iter()
    .enumerate()
    {
        let altered = originals[i].replacen(before, after, 1);
        assert_eq!(altered.len(), originals[i].len());
        assert_eq!(
            altered
                .bytes()
                .zip(originals[i].bytes())
                .filter(|(a, b)| a != b)
                .count(),
            1
        );
        let mut supplied = originals;
        supplied[i] = &altered;
        match ShortlineCards::from_card_bytes(supplied[0], supplied[1], supplied[2]) {
            Ok(_) => accepted += 1,
            Err(error) => {
                assert_eq!(error, WorldError::CardBindingMismatch { card: name });
                let registered = error.refusal_code().and_then(row).unwrap();
                assert_eq!(registered.code.raw(), 540);
                assert_eq!(registered.family, RcFamily::Integrity);
                assert_eq!(registered.exit.unwrap().0, 8);
                assert_eq!(registered.retry, RetryClass::Never);
                code = Some(registered);
                refusals.push(name);
            }
        }
    }
    // The artifact log reserves refusal_code for Cab envelopes.
    let report = json!({
        "reality":"no-claim", "synthetic":true, "checked": originals.len(),
        "refused":refusals.len() == originals.len(), "rejected":refusals,
        "card_refusal_code":code.map(|r|r.code.raw()), "refusal_exit":code.and_then(|r|r.exit).map(|e|e.0),
        "loaded_cards":accepted * originals.len()
    });
    eprintln!("PHYSICAL_TAMPER {report}");
    controls::publish("tamper.json", &report);
    assert_eq!(accepted, 0, "a substituted physical card loaded");
    assert_eq!(refusals.len(), originals.len());
}
