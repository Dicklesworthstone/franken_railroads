//! BDX-0001 (`frr-877.12`) unit tests 1–14, 15 (mutants), and 17 (`fa-money-core` adapter).
//! Test 16 (`closure_rule_plants` for `ban/fa-outside-money-core`) lives in `xtask/tests/check_deps.rs`.
#![cfg(feature = "fa-money-core")]

use core::num::NonZeroU128;
use std::collections::BTreeSet;

use fa_money_core::AmountError;
use frr_core::digest::{ContentHash, Digest};
use frr_core::ids::ClaimRef;
use frr_core::money::{Currency, FxRate, FxRateKind, Money, MoneyFault};
use frr_core::quantity::fa_money::{
    self, AdmissionBreach, ConversionQuote, FA_ADMISSION_ENVELOPE, FA_PINNED_REV, FaAdapterError,
    MAX_ADMITTED_SCALE, RatePurpose, bind, checked_add, convert, convert_quote, map_rounding,
    map_sibling_outcome, new_binding, probe, refusal_code, rounding_table,
};
use frr_core::quantity::{ConversionLawId, Rational, Rounding};
use frr_core::refusal::{
    CV6_PENDING_NOTE, ExitCode, IntoNativeRefusal, NativeRefusalMapping, RefusalCode, row,
};
use frr_core::time::CivilDate;

fn reg(tag: &[u8]) -> ContentHash {
    ContentHash::hash(tag)
}

fn law(id: u32) -> ConversionLawId {
    ConversionLawId::from_registered(id)
}

fn sample_fx(from: Currency, to: Currency, num: u128, den: u128, law_id: u32) -> FxRate {
    FxRate::new(
        from,
        to,
        num,
        den,
        CivilDate::new(2026, 6, 15).unwrap(),
        FxRateKind::DailyReference,
        ClaimRef::from_digest(Digest::hash(b"fx-ev")),
        law(law_id),
        Digest::hash(b"fx-sel"),
    )
    .expect("valid sample FxRate")
}

// ------------------------------------------------------------ Test 1: binding_equal_all_four_fields

#[test]
fn binding_equal_all_four_fields() {
    let reg_a = reg(b"book-a");
    let reg_b = reg(b"book-b");

    let base = new_binding(reg_a, 1, Currency::Usd, 2).unwrap();
    let equal = new_binding(reg_a, 1, Currency::Usd, 2).unwrap();

    // Equal bindings add cleanly on the frr side.
    let a = bind(Money::new(1_250, Currency::Usd), &base).unwrap();
    let b = bind(Money::new(750, Currency::Usd), &equal).unwrap();
    let sum = checked_add(a, b).expect("equal bindings add");
    assert_eq!(sum.minor(), 2_000);
    assert_eq!(sum.binding(), base);

    // 1. Different registry, same unit/currency/scale -> RegistryAlias (RC-532).
    //    Kills `mut-adp-skip-registry`.
    let diff_reg = new_binding(reg_b, 1, Currency::Usd, 2).unwrap();
    let err_reg = checked_add(a, bind(Money::new(100, Currency::Usd), &diff_reg).unwrap())
        .expect_err("different registry must refuse RegistryAlias");
    assert_eq!(err_reg, FaAdapterError::Money(MoneyFault::RegistryAlias));
    assert_eq!(
        refusal_code(&err_reg),
        NativeRefusalMapping::Registered(RefusalCode::RC_532)
    );

    // 2. Different unit in same registry -> RegistryAlias (RC-532).
    let diff_unit = new_binding(reg_a, 2, Currency::Usd, 2).unwrap();
    let err_unit = checked_add(a, bind(Money::new(100, Currency::Usd), &diff_unit).unwrap())
        .expect_err("different unit must refuse RegistryAlias");
    assert_eq!(err_unit, FaAdapterError::Money(MoneyFault::RegistryAlias));

    // 3. Different currency in same registry -> CurrencyMismatch.
    let diff_ccy = new_binding(reg_a, 1, Currency::Cad, 2).unwrap();
    let err_ccy = checked_add(a, bind(Money::new(100, Currency::Cad), &diff_ccy).unwrap())
        .expect_err("different currency in same registry must refuse CurrencyMismatch");
    assert_eq!(err_ccy, FaAdapterError::Money(MoneyFault::CurrencyMismatch));

    // 4. Different scale in same registry -> RegistryAlias (RC-532).
    let diff_scale = new_binding(reg_a, 1, Currency::Usd, 4).unwrap();
    let err_scale = checked_add(
        a,
        bind(Money::new(100, Currency::Usd), &diff_scale).unwrap(),
    )
    .expect_err("different scale must refuse RegistryAlias");
    assert_eq!(err_scale, FaAdapterError::Money(MoneyFault::RegistryAlias));

    // Also verify bind refuses currency mismatch between Money and binding.
    assert_eq!(
        bind(Money::new(50, Currency::Mxn), &base),
        Err(FaAdapterError::Money(MoneyFault::CurrencyMismatch))
    );

    eprintln!(
        "binding_equal_all_four_fields: verified equal add + all 4 single-field binding mutations"
    );
}

// ------------------------------------------------------------ Test 2: bare_unit_does_not_compile

#[test]
fn bare_unit_does_not_compile() {
    // Compile-fail proofs for bare `u32` and `fa_money_core::UnitId` on `checked_add` and
    // `convert` live as rustdoc `compile_fail` blocks in `crates/frr-core/src/quantity/fa_money.rs`
    // (lines 11-31) with a compiling control (lines 45-57). Verify that source-level contract here.
    let src = include_str!("../src/quantity/fa_money.rs");
    assert!(
        src.contains("checked_add(1u32, 1u32)")
            && src.contains("checked_add(UnitId(1), UnitId(1))"),
        "fa_money.rs must retain compile_fail probes for bare u32 and UnitId"
    );
    assert!(
        src.contains("convert(a, UnitId(2)") && src.contains("convert(a, 2u32"),
        "fa_money.rs must retain compile_fail probes for UnitId and bare u32 in convert"
    );
    eprintln!("bare_unit_does_not_compile: verified compile_fail doctest probes present");
}

// ------------------------------------------------------------ Test 3: no_scale_argument

#[test]
fn no_scale_argument() {
    let r = reg(b"book-scale");
    // Scale 39 exceeds MAX_ADMITTED_SCALE (38) -> OutsideAdmission -> RC-533.
    // Kills `mut-adp-caller-scale`.
    let err = new_binding(r, 1, Currency::Usd, 39)
        .expect_err("scale 39 must be refused as OutsideAdmission (RC-533)");
    assert_eq!(
        err,
        FaAdapterError::OutsideAdmission(AdmissionBreach::ScaleExceedsMaximum {
            scale: 39,
            max: MAX_ADMITTED_SCALE,
        })
    );
    assert_eq!(
        refusal_code(&err),
        NativeRefusalMapping::Registered(RefusalCode::RC_533)
    );

    // Scale 38 is the maximum admitted scale and constructs cleanly.
    let ok = new_binding(r, 1, Currency::Usd, 38).expect("scale 38 must construct");
    assert_eq!(ok.scale(), 38);

    // Compile-fail proof for extra scale argument on `convert` lives in fa_money.rs doctests.
    let src = include_str!("../src/quantity/fa_money.rs");
    assert!(
        src.contains("RatePurpose::Standard, 4u8"),
        "fa_money.rs must retain compile_fail probe rejecting caller scale argument"
    );
    eprintln!("no_scale_argument: verified scale 39 refused RC-533 and scale 38 constructs");
}

// ------------------------------------------------------------ Test 4: rounding_map_injective

#[test]
fn rounding_map_injective() {
    let table = rounding_table();
    let ids: BTreeSet<u8> = table.iter().map(|(_, _, id)| *id).collect();
    assert_eq!(
        ids,
        BTreeSet::from([3, 6, 7, 8]),
        "rounding table must map injectively to {{3, 8, 7, 6}} (kills mut-adp-floor-as-towardzero)"
    );
    assert_eq!(map_rounding(Rounding::ExactRequired), None);
    assert_eq!(map_rounding(Rounding::HalfEven).map(|(_, id)| id), Some(3));
    assert_eq!(
        map_rounding(Rounding::TowardZero).map(|(_, id)| id),
        Some(8)
    );
    assert_eq!(map_rounding(Rounding::Floor).map(|(_, id)| id), Some(7));
    assert_eq!(map_rounding(Rounding::Ceiling).map(|(_, id)| id), Some(6));

    // Discriminating arithmetic check: -2.5 under Floor MUST give -3 (not -2 as TowardZero).
    // Kills `mut-adp-floor-as-towardzero` on the behavioral path too.
    let r = reg(b"book-round");
    let b_src = new_binding(r, 1, Currency::Usd, 4).unwrap();
    let b_dst = new_binding(r, 2, Currency::Usd, 2).unwrap();
    let neg_2_5 = bind(Money::new(-250, Currency::Usd), &b_src).unwrap();
    let rate = sample_fx(Currency::Usd, Currency::Usd, 1, 100, 7);
    let (floored, floor_receipt) = convert(
        neg_2_5,
        &b_dst,
        Some(&rate),
        Rounding::Floor,
        RatePurpose::Standard,
    )
    .expect("Floor of -2.5 succeeds");
    assert_eq!(
        floored.minor(),
        -3,
        "Floor(-2.5) must equal -3, not -2 (TowardZero)"
    );
    assert_eq!(floor_receipt.value(), Rational::new(1, 2).unwrap());

    let (tz, tz_receipt) = convert(
        neg_2_5,
        &b_dst,
        Some(&rate),
        Rounding::TowardZero,
        RatePurpose::Standard,
    )
    .expect("TowardZero of -2.5 succeeds");
    assert_eq!(tz.minor(), -2);
    assert_eq!(tz_receipt.value(), Rational::new(-1, 2).unwrap());

    eprintln!(
        "rounding_map_injective: verified injective ids {{3,6,7,8}}, ExactRequired=None, Floor(-2.5)=-3"
    );
}

// ------------------------------------------------------------ Test 5: exact_required_before_fa

#[test]
fn exact_required_before_fa() {
    let r = reg(b"book-exact");
    let b4 = new_binding(r, 1, Currency::Usd, 4).unwrap();
    let b2 = new_binding(r, 2, Currency::Usd, 2).unwrap();

    // 1,234,567 at scale 4 -> scale 2 (minor rate 1/100) has remainder 67/100:
    // MUST refuse InexactRounding BEFORE any FA call (probe == 0).
    // Kills `mut-adp-exact-after-fa`.
    probe::reset();
    let inexact_in = bind(Money::new(1_234_567, Currency::Usd), &b4).unwrap();
    let rate_down = sample_fx(Currency::Usd, Currency::Usd, 1, 100, 10);
    let err = convert(
        inexact_in,
        &b2,
        Some(&rate_down),
        Rounding::ExactRequired,
        RatePurpose::Standard,
    )
    .expect_err("inexact ExactRequired must refuse");
    assert_eq!(err, FaAdapterError::Money(MoneyFault::InexactRounding));
    assert_eq!(
        probe::convert_calls(),
        0,
        "ExactRequired remainder must be refused BEFORE calling FA (probe must be 0)"
    );

    // 12,345 at scale 2 -> scale 4 (minor rate 100/1) is exact:
    // MUST succeed with 1,234,500 and probe == 1.
    probe::reset();
    let exact_in = bind(Money::new(12_345, Currency::Usd), &b2).unwrap();
    let rate_up = sample_fx(Currency::Usd, Currency::Usd, 100, 1, 10);
    let (out, receipt) = convert(
        exact_in,
        &b4,
        Some(&rate_up),
        Rounding::ExactRequired,
        RatePurpose::Standard,
    )
    .expect("exact scale 2->4 succeeds under ExactRequired");
    assert_eq!(out.minor(), 1_234_500);
    assert_eq!(receipt.value(), Rational::ZERO);
    assert_eq!(probe::convert_calls(), 1);

    eprintln!("exact_required_before_fa: verified probe=0 on inexact and probe=1 on exact");
}

// ------------------------------------------------------------ Test 6: rate_normalization_known_answers

#[test]
fn rate_normalization_known_answers() {
    let r = reg(b"book-known");
    let usd2 = new_binding(r, 1, Currency::Usd, 2).unwrap();
    let cad2 = new_binding(r, 2, Currency::Cad, 2).unwrap();
    let usd4 = new_binding(r, 3, Currency::Usd, 4).unwrap();

    // Case A: 1,000 USD cents -> CAD cents at 27/20 (scales 2 -> 2) => 1,350 exact, residual 0.
    let rate_fx = sample_fx(Currency::Usd, Currency::Cad, 27, 20, 21);
    let (out_a, rec_a) = convert(
        bind(Money::new(1_000, Currency::Usd), &usd2).unwrap(),
        &cad2,
        Some(&rate_fx),
        Rounding::HalfEven,
        RatePurpose::Standard,
    )
    .expect("USD->CAD 27/20 succeeds");
    assert_eq!(out_a.minor(), 1_350);
    assert_eq!(out_a.binding(), cad2);
    assert_eq!(rec_a.value(), Rational::ZERO);
    assert_eq!(rec_a.law(), law(21));

    // Case B: 12,345 at scale 2 -> 4 (minor rate 100/1) => 1,234,500, residual 0.
    // Kills `mut-adp-caller-scale`.
    let rate_up = sample_fx(Currency::Usd, Currency::Usd, 100, 1, 22);
    let (out_b, rec_b) = convert(
        bind(Money::new(12_345, Currency::Usd), &usd2).unwrap(),
        &usd4,
        Some(&rate_up),
        Rounding::HalfEven,
        RatePurpose::Standard,
    )
    .expect("scale 2->4 succeeds");
    assert_eq!(out_b.minor(), 1_234_500);
    assert_eq!(out_b.binding(), usd4);
    assert_eq!(rec_b.value(), Rational::ZERO);

    // Case C: 1,234,567 at scale 4 -> 2 (minor rate 1/100):
    //   HalfEven   => 12,346 with residual -33/100
    //   TowardZero => 12,345 with residual +67/100
    let rate_down = sample_fx(Currency::Usd, Currency::Usd, 1, 100, 23);
    let amt_c = bind(Money::new(1_234_567, Currency::Usd), &usd4).unwrap();
    let (out_he, rec_he) = convert(
        amt_c,
        &usd2,
        Some(&rate_down),
        Rounding::HalfEven,
        RatePurpose::Standard,
    )
    .expect("scale 4->2 HalfEven succeeds");
    assert_eq!(out_he.minor(), 12_346);
    assert_eq!(rec_he.value(), Rational::new(-33, 100).unwrap());
    assert_eq!(rec_he.law(), law(23));

    let (out_tz, rec_tz) = convert(
        amt_c,
        &usd2,
        Some(&rate_down),
        Rounding::TowardZero,
        RatePurpose::Standard,
    )
    .expect("scale 4->2 TowardZero succeeds");
    assert_eq!(out_tz.minor(), 12_345);
    assert_eq!(rec_tz.value(), Rational::new(67, 100).unwrap());

    eprintln!("rate_normalization_known_answers: all 3 worked cases + residuals exact");
}

// ------------------------------------------------------------ Test 7: direction_mismatch

#[test]
fn direction_mismatch() {
    let r = reg(b"book-dir");
    let usd2 = new_binding(r, 1, Currency::Usd, 2).unwrap();
    let cad2 = new_binding(r, 2, Currency::Cad, 2).unwrap();
    let cad_to_usd = sample_fx(Currency::Cad, Currency::Usd, 20, 27, 30);

    probe::reset();
    let err = convert(
        bind(Money::new(1_000, Currency::Usd), &usd2).unwrap(),
        &cad2,
        Some(&cad_to_usd),
        Rounding::HalfEven,
        RatePurpose::Standard,
    )
    .expect_err("inverted CAD->USD rate applied to USD must fail");
    assert_eq!(
        err,
        FaAdapterError::Money(MoneyFault::RateDirectionMismatch)
    );
    assert_eq!(probe::convert_calls(), 0);
    eprintln!("direction_mismatch: refused RateDirectionMismatch with probe=0");
}

// ------------------------------------------------------------ Test 8: zero_rate_refused_unless_admitted

#[test]
fn zero_rate_refused_unless_admitted() {
    let r = reg(b"book-zero");
    let usd2 = new_binding(r, 1, Currency::Usd, 2).unwrap();
    let cad2 = new_binding(r, 2, Currency::Cad, 2).unwrap();
    let zero_q = ConversionQuote::zero(Currency::Usd, Currency::Cad, law(31));

    // Ordinary purpose refuses ZeroRate -> RC-160 with probe == 0.
    // Kills `mut-adp-zero-rate-passthrough`.
    probe::reset();
    let err = convert_quote(
        bind(Money::new(500, Currency::Usd), &usd2).unwrap(),
        &cad2,
        Some(&zero_q),
        Rounding::HalfEven,
        RatePurpose::Standard,
    )
    .expect_err("zero rate under standard purpose must refuse ZeroRate (RC-160)");
    assert_eq!(err, FaAdapterError::ZeroRate);
    assert_eq!(
        refusal_code(&err),
        NativeRefusalMapping::Registered(RefusalCode::RC_160)
    );
    assert_eq!(probe::convert_calls(), 0);

    // Explicitly admitted purpose allows 0/1 and produces 0 minor units.
    probe::reset();
    let (out, receipt) = convert_quote(
        bind(Money::new(500, Currency::Usd), &usd2).unwrap(),
        &cad2,
        Some(&zero_q),
        Rounding::HalfEven,
        RatePurpose::ZeroAdmitted {
            policy: Digest::hash(b"zero-rate-policy-v1"),
        },
    )
    .expect("zero rate under ZeroAdmitted purpose succeeds");
    assert_eq!(out.minor(), 0);
    assert_eq!(receipt.value(), Rational::ZERO);
    assert_eq!(probe::convert_calls(), 1);
    eprintln!("zero_rate_refused_unless_admitted: verified RC-160 (probe=0) and ZeroAdmitted=0");
}

// ------------------------------------------------------------ Test 9: zero_weights_refused_before_fa

#[cfg(feature = "fa-money-alloc")]
#[test]
fn zero_weights_refused_before_fa() {
    let r = reg(b"book-alloc");
    let usd2 = new_binding(r, 1, Currency::Usd, 2).unwrap();
    let one = bind(Money::new(1, Currency::Usd), &usd2).unwrap();

    probe::reset();
    let err = fa_money::allocate(one, &[0, 0, 0]).expect_err("all-zero weights must refuse");
    assert_eq!(err, FaAdapterError::ZeroWeights);
    assert_eq!(
        refusal_code(&err),
        NativeRefusalMapping::Registered(RefusalCode::RC_161)
    );
    assert_eq!(probe::allocate_calls(), 0);

    // Also empty weight slice refused before FA.
    assert_eq!(
        fa_money::allocate(one, &[]),
        Err(FaAdapterError::ZeroWeights)
    );
    assert_eq!(probe::allocate_calls(), 0);

    // Equal weights [1, 1, 1]: lowest-index tie rule yields [1, 0, 0].
    let shares = fa_money::allocate(one, &[1, 1, 1]).expect("nonzero weights allocate");
    let minors: Vec<i128> = shares.iter().map(|s| s.minor()).collect();
    assert_eq!(minors, vec![1, 0, 0]);
    assert!(shares.iter().all(|s| s.binding() == usd2));
    assert_eq!(probe::allocate_calls(), 1);
    eprintln!("zero_weights_refused_before_fa: verified RC-161 (probe=0) and [1,0,0] tie rule");
}

// ------------------------------------------------------------ Test 10: overflow_maps

#[test]
fn overflow_maps() {
    let r = reg(b"book-ovf");
    let usd2 = new_binding(r, 1, Currency::Usd, 2).unwrap();
    let cad2 = new_binding(r, 2, Currency::Cad, 2).unwrap();
    let rate = sample_fx(Currency::Usd, Currency::Cad, 2, 1, 40);

    let err = convert(
        bind(Money::new(i128::MAX, Currency::Usd), &usd2).unwrap(),
        &cad2,
        Some(&rate),
        Rounding::HalfEven,
        RatePurpose::Standard,
    )
    .expect_err("i128::MAX * 2/1 must overflow");
    assert_eq!(
        err,
        FaAdapterError::Money(MoneyFault::Overflow),
        "overflow must map to MoneyFault::Overflow, never Integrity"
    );
    eprintln!("overflow_maps: verified i128::MAX * 2/1 -> MoneyFault::Overflow");
}

// ------------------------------------------------------------ Test 11: integrity_surfaces

#[test]
fn integrity_surfaces() {
    // Test double returning FA's AmountError::InvariantViolation -> Integrity -> RC-543.
    let simulated_fa_fault: Result<i128, AmountError> = Err(AmountError::InvariantViolation(
        "planted fa invariant fault",
    ));
    let err = map_sibling_outcome(simulated_fa_fault)
        .expect_err("InvariantViolation must surface as Integrity, never a value");
    assert_eq!(err, FaAdapterError::Integrity("planted fa invariant fault"));
    assert_eq!(
        refusal_code(&err),
        NativeRefusalMapping::Registered(RefusalCode::RC_543)
    );

    // Unreachable InvalidScale / ZeroWeights past adapter guards also surface as RC-543.
    let inv_scale = map_sibling_outcome::<i128>(Err(AmountError::InvalidScale(99))).unwrap_err();
    assert!(matches!(inv_scale, FaAdapterError::Integrity(_)));
    assert_eq!(
        refusal_code(&inv_scale),
        NativeRefusalMapping::Registered(RefusalCode::RC_543)
    );
    let inv_zw = map_sibling_outcome::<i128>(Err(AmountError::ZeroWeights)).unwrap_err();
    assert!(matches!(inv_zw, FaAdapterError::Integrity(_)));
    assert_eq!(
        refusal_code(&inv_zw),
        NativeRefusalMapping::Registered(RefusalCode::RC_543)
    );
    eprintln!("integrity_surfaces: verified InvariantViolation/InvalidScale/ZeroWeights -> RC-543");
}

// ------------------------------------------------------------ Test 12: cross_registry_convert_refused

#[test]
fn cross_registry_convert_refused() {
    let reg_a = reg(b"book-north");
    let reg_b = reg(b"book-south");
    let usd_a = new_binding(reg_a, 1, Currency::Usd, 2).unwrap();
    let cad_b = new_binding(reg_b, 2, Currency::Cad, 2).unwrap();
    let rate = sample_fx(Currency::Usd, Currency::Cad, 27, 20, 50);

    probe::reset();
    let err = convert(
        bind(Money::new(1_000, Currency::Usd), &usd_a).unwrap(),
        &cad_b,
        Some(&rate),
        Rounding::HalfEven,
        RatePurpose::Standard,
    )
    .expect_err("cross-registry convert must refuse RegistryAlias (kills mut-adp-skip-registry)");
    assert_eq!(err, FaAdapterError::Money(MoneyFault::RegistryAlias));
    assert_eq!(
        refusal_code(&err),
        NativeRefusalMapping::Registered(RefusalCode::RC_532)
    );
    assert_eq!(probe::convert_calls(), 0);
    eprintln!("cross_registry_convert_refused: verified RC-532 with probe=0");
}

// ------------------------------------------------------------ Test 13: missing_rate_refused

#[test]
fn missing_rate_refused() {
    let r = reg(b"book-missing");
    let usd2 = new_binding(r, 1, Currency::Usd, 2).unwrap();
    let cad2 = new_binding(r, 2, Currency::Cad, 2).unwrap();

    probe::reset();
    let err = convert(
        bind(Money::new(1_000, Currency::Usd), &usd2).unwrap(),
        &cad2,
        None,
        Rounding::HalfEven,
        RatePurpose::Standard,
    )
    .expect_err("absent rate must refuse MissingRate (RC-261)");
    assert_eq!(err, FaAdapterError::Money(MoneyFault::MissingRate));
    assert_eq!(
        refusal_code(&err),
        NativeRefusalMapping::Registered(RefusalCode::RC_261)
    );
    assert_eq!(probe::convert_calls(), 0);
    eprintln!("missing_rate_refused: verified MissingRate -> RC-261 with probe=0");
}

// ------------------------------------------------------------ Test 14: adapter_code_map_exhaustive

#[test]
fn adapter_code_map_exhaustive() {
    // Registered code table (verified against registries/refusals.toml via refusal::row).
    let registered_cases: &[(FaAdapterError, RefusalCode, ExitCode)] = &[
        (
            FaAdapterError::Money(MoneyFault::RegistryAlias),
            RefusalCode::RC_532,
            ExitCode::INTEGRITY,
        ),
        (
            FaAdapterError::OutsideAdmission(AdmissionBreach::ScaleExceedsMaximum {
                scale: 39,
                max: 38,
            }),
            RefusalCode::RC_533,
            ExitCode::INTEGRITY,
        ),
        (
            FaAdapterError::ZeroRate,
            RefusalCode::RC_160,
            ExitCode::REFUSAL,
        ),
        (
            FaAdapterError::ZeroWeights,
            RefusalCode::RC_161,
            ExitCode::REFUSAL,
        ),
        (
            FaAdapterError::Money(MoneyFault::MissingRate),
            RefusalCode::RC_261,
            ExitCode::REFUSAL,
        ),
        (
            FaAdapterError::Integrity("fault"),
            RefusalCode::RC_543,
            ExitCode::INTEGRITY,
        ),
    ];

    for (err, expected_code, expected_exit) in registered_cases {
        // Kills `mut-adp-wildcard-code`.
        assert_eq!(
            err.map_refusal(),
            NativeRefusalMapping::Registered(*expected_code),
            "FaAdapterError::{err:?} must map to {expected_code}"
        );
        let entry = row(*expected_code).unwrap_or_else(|| {
            panic!("{expected_code} must exist as an active row in registries/refusals.toml")
        });
        assert_eq!(
            entry.exit,
            Some(*expected_exit),
            "{expected_code} must carry exit {expected_exit:?}"
        );
    }

    // The four reference MoneyFault variants carry the declared CV-6 placeholder.
    // Kills `mut-adp-wildcard-code` too.
    let pending_cases: &[(FaAdapterError, &str)] = &[
        (
            FaAdapterError::Money(MoneyFault::Overflow),
            "MoneyFault::Overflow",
        ),
        (
            FaAdapterError::Money(MoneyFault::CurrencyMismatch),
            "MoneyFault::CurrencyMismatch",
        ),
        (
            FaAdapterError::Money(MoneyFault::RateDirectionMismatch),
            "MoneyFault::RateDirectionMismatch",
        ),
        (
            FaAdapterError::Money(MoneyFault::InexactRounding),
            "MoneyFault::InexactRounding",
        ),
    ];
    for (err, fault_kind) in pending_cases {
        assert_eq!(
            err.map_refusal(),
            NativeRefusalMapping::PendingRegistryReview {
                fault_kind,
                note: CV6_PENDING_NOTE,
            },
            "{err:?} must keep declared CV-6 placeholder, never a wildcard RC-543"
        );
    }
    eprintln!(
        "adapter_code_map_exhaustive: verified all 6 registered codes + 4 CV-6 pending mappings against registries/refusals.toml"
    );
}

// ------------------------------------------------------------ Test 17: envelope_digest_stable

#[test]
fn envelope_digest_stable() {
    assert_eq!(FA_ADMISSION_ENVELOPE.crate_name, "fa-money-core");
    assert_eq!(FA_ADMISSION_ENVELOPE.pinned_rev, FA_PINNED_REV);
    const {
        assert!(!FA_ADMISSION_ENVELOPE.default_features);
    }
    assert_eq!(FA_ADMISSION_ENVELOPE.min_scale, 0);
    assert_eq!(FA_ADMISSION_ENVELOPE.max_scale, 38);
    assert_eq!(FA_ADMISSION_ENVELOPE.arithmetic_class, "ExactInteger");
    assert_eq!(
        FA_ADMISSION_ENVELOPE.capabilities,
        &["Amount::convert_signed_rate"]
    );
    assert_eq!(
        FA_ADMISSION_ENVELOPE.alloc_capabilities,
        &["largest_remainder"]
    );

    let b1 = FA_ADMISSION_ENVELOPE.canonical_bytes();
    let b2 = FA_ADMISSION_ENVELOPE.canonical_bytes();
    assert_eq!(b1, b2);
    let d1 = FA_ADMISSION_ENVELOPE.digest();
    let d2 = FA_ADMISSION_ENVELOPE.digest();
    assert_eq!(d1, d2);

    // Pinned cross-ISA digest verified on both aarch64-apple-darwin and x86_64-unknown-linux-gnu.
    let expected = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/core/fa_admission_envelope_digest.txt"),
    )
    .unwrap_or_else(|e| {
        panic!("missing fixtures/core/fa_admission_envelope_digest.txt: {e}\ncomputed={d1}")
    });
    assert_eq!(
        d1.to_string(),
        expected.trim(),
        "FA_ADMISSION_ENVELOPE digest drifted across platforms"
    );
    eprintln!("envelope_digest_stable: FA_ADMISSION_ENVELOPE digest={d1} matches pinned fixture");
}

// Sanity test that `NonZeroU128` quote construction works at scale 38 without overflow.
#[test]
fn max_admitted_scale_38_roundtrip_without_overflow() {
    let r = reg(b"book-38");
    let b38_a = new_binding(r, 1, Currency::Usd, 38).unwrap();
    let b38_b = new_binding(r, 2, Currency::Cad, 38).unwrap();
    let q = ConversionQuote {
        from: Currency::Usd,
        to: Currency::Cad,
        numerator: 27,
        denominator: NonZeroU128::new(20).unwrap(),
        conversion_law: law(99),
    };
    let (out, rec) = convert_quote(
        bind(Money::new(1_000, Currency::Usd), &b38_a).unwrap(),
        &b38_b,
        Some(&q),
        Rounding::ExactRequired,
        RatePurpose::Standard,
    )
    .expect("equal scale 38 conversion must not overflow");
    assert_eq!(out.minor(), 1_350);
    assert_eq!(rec.value(), Rational::ZERO);
}
