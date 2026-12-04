//! BD-0346 (`frr-877.10`): the money registry adapter battery for `fa-money-core` (r7, DR EX-03; DR
//! suite case 16; PO-DET-9). Each of the eleven §34.2 cases runs against the in-repo reference
//! (`frr-core`'s `Money`, `Rational`, `allocate_residual`) and through BDX-0001's adapter
//! (`frr_core::quantity::fa_money`), and the two results are compared under the equality rule:
//! equal values, or both refused with the same `MoneyFault`. Two exceptions are named:
//! - case 9: the in-repo side has no registry index and refuses `CurrencyMismatch`, while the
//!   adapter must refuse `RegistryAlias` (RC-532);
//! - adapter-only refusals (`ZeroRate`, `OutsideAdmission`) equal any in-repo refusal of the same
//!   input (cases 6 and 11).
//!
//! The case numbers are known answers from exact arithmetic, pinned here independently of either
//! side. Mutant `mut-dr-ex03-bare-unit` (the adapter forwards a bare unit) must fail case 9.
#![cfg(feature = "fa-money-core")]

use core::num::NonZeroU128;
use std::path::PathBuf;

use fa_money_core::{Amount, RoundingLaw, SignedRate, UnitId};
use frr_core::digest::{ContentHash, Digest};
use frr_core::ids::ClaimRef;
use frr_core::money::{Currency, FxRate, FxRateKind, Money, MoneyFault, MoneyRegistryBinding};
use frr_core::quantity::fa_money::{
    self, BoundAmount, ConversionQuote, FA_PINNED_REV, FaAdapterError, RatePurpose, bind,
    checked_add, convert_quote, map_sibling_outcome, new_binding, probe, refusal_code,
};
use frr_core::quantity::{ConversionLawId, QuantityFault, Rational, Rounding};
use frr_core::refusal::{NativeRefusalMapping, RefusalCode};
use frr_core::time::CivilDate;

/// One side's result, rendered canonically.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Side {
    Value(String),
    Refused(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CaseResult {
    case: u8,
    name: &'static str,
    in_repo: Side,
    adapter: Side,
}

const ADAPTER_ONLY: [&str; 2] = ["ZeroRate", "OutsideAdmission"];

impl CaseResult {
    /// The equality rule.
    fn equal(&self) -> bool {
        match (&self.in_repo, &self.adapter) {
            (Side::Value(a), Side::Value(b)) => a == b,
            (Side::Refused(a), Side::Refused(b)) => {
                a == b
                    || (self.case == 9 && a == "CurrencyMismatch" && b == "RegistryAlias")
                    || ADAPTER_ONLY.iter().any(|v| b.starts_with(v))
            }
            _ => false,
        }
    }

    /// Canonical JSON object (fixed key order; frr-core tests carry no JSON dependency).
    fn json(&self) -> String {
        let side = |s: &Side| match s {
            Side::Value(v) => format!("{{\"value\":{}}}", jstr(v)),
            Side::Refused(r) => format!("{{\"refused\":{}}}", jstr(r)),
        };
        format!(
            "{{\"case\":{},\"name\":{},\"in_repo\":{},\"adapter\":{},\"equal\":{}}}",
            self.case,
            jstr(self.name),
            side(&self.in_repo),
            side(&self.adapter),
            self.equal()
        )
    }
}

fn jstr(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn reg(tag: &[u8]) -> ContentHash {
    ContentHash::hash(tag)
}

fn binding(registry: &[u8], unit: u32, currency: Currency, scale: u8) -> MoneyRegistryBinding {
    new_binding(reg(registry), unit, currency, scale).expect("valid binding")
}

fn law() -> ConversionLawId {
    ConversionLawId::from_registered(1)
}

fn fault_name(e: &FaAdapterError) -> String {
    match e {
        FaAdapterError::Money(f) => format!("{f:?}"),
        other => format!("{other:?}"),
    }
}

fn quantity_fault(e: QuantityFault) -> MoneyFault {
    match e {
        QuantityFault::Inexact => MoneyFault::InexactRounding,
        _ => MoneyFault::Overflow,
    }
}

/// In-repo reference: `minor × num / den` exactly, rounded under `rounding`, with its residual.
fn repo_apply(
    minor: i128,
    num: i128,
    den: u128,
    rounding: Rounding,
) -> Result<(i128, Rational), MoneyFault> {
    let rate = Rational::new(num, den).map_err(quantity_fault)?;
    Rational::from_integer(minor)
        .checked_mul(rate)
        .and_then(|x| x.rounded(rounding))
        .map_err(quantity_fault)
}

/// Adapter: convert `amount` into `to` at minor-unit rate `num / den`.
fn fa_apply(
    amount: BoundAmount,
    to: &MoneyRegistryBinding,
    num: u128,
    den: u128,
    rounding: Rounding,
    purpose: RatePurpose,
) -> Result<(i128, Rational), FaAdapterError> {
    let quote = ConversionQuote {
        from: amount.currency(),
        to: to.currency(),
        numerator: num,
        denominator: NonZeroU128::new(den).expect("positive denominator"),
        conversion_law: law(),
    };
    convert_quote(amount, to, Some(&quote), rounding, purpose)
        .map(|(out, receipt)| (out.minor(), receipt.value()))
}

fn side<T: std::fmt::Debug, E>(r: Result<T, E>, name: impl Fn(&E) -> String) -> Side {
    match r {
        Ok(v) => Side::Value(format!("{v:?}")),
        Err(e) => Side::Refused(name(&e)),
    }
}

fn usd(scale: u8) -> MoneyRegistryBinding {
    binding(b"book-a", 1, Currency::Usd, scale)
}

fn usd_amount(minor: i128, scale: u8) -> BoundAmount {
    bind(Money::new(minor, Currency::Usd), &usd(scale)).expect("bind")
}

const LAWS: [Rounding; 4] = [
    Rounding::HalfEven,
    Rounding::TowardZero,
    Rounding::Floor,
    Rounding::Ceiling,
];

fn case1() -> CaseResult {
    let inputs = [5_i128, 7, -5, -7];
    let repo: Vec<i128> = LAWS
        .iter()
        .flat_map(|l| {
            inputs
                .iter()
                .map(move |x| repo_apply(*x, 1, 2, *l).unwrap().0)
        })
        .collect();
    let fa: Vec<i128> = LAWS
        .iter()
        .flat_map(|l| {
            inputs.iter().map(move |x| {
                fa_apply(usd_amount(*x, 2), &usd(2), 1, 2, *l, RatePurpose::Standard)
                    .unwrap()
                    .0
            })
        })
        .collect();
    CaseResult {
        case: 1,
        name: "half_ties_each_law",
        in_repo: Side::Value(format!("{repo:?}")),
        adapter: Side::Value(format!("{fa:?}")),
    }
}

fn case2() -> CaseResult {
    let repo = Money::new(i128::MIN, Currency::Usd).checked_neg();
    let fa = map_sibling_outcome(Amount::new(UnitId(1), i128::MIN).mul_signed_rate(
        SignedRate::new(-1, NonZeroU128::new(1).unwrap()),
        RoundingLaw::TowardZero,
    ));
    CaseResult {
        case: 2,
        name: "min_negation_overflow",
        in_repo: side(repo.map(Money::minor), |e| format!("{e:?}")),
        adapter: side(fa.map(|a| a.mantissa), fault_name),
    }
}

fn case3() -> CaseResult {
    CaseResult {
        case: 3,
        name: "multiplication_overflow",
        in_repo: side(
            repo_apply(i128::MAX, 2, 1, Rounding::HalfEven).map(|r| r.0),
            |e| format!("{e:?}"),
        ),
        adapter: side(
            fa_apply(
                usd_amount(i128::MAX, 2),
                &usd(2),
                2,
                1,
                Rounding::HalfEven,
                RatePurpose::Standard,
            )
            .map(|r| r.0),
            fault_name,
        ),
    }
}

fn case4() -> (CaseResult, u64) {
    probe::reset();
    let cad = binding(b"book-a", 2, Currency::Cad, 2);
    let fa = checked_add(
        usd_amount(100, 2),
        bind(Money::new(100, Currency::Cad), &cad).unwrap(),
    );
    let calls = probe::total_calls();
    let repo = Money::new(100, Currency::Usd).checked_add(Money::new(100, Currency::Cad));
    (
        CaseResult {
            case: 4,
            name: "mixed_currency_refused",
            in_repo: side(repo.map(Money::minor), |e| format!("{e:?}")),
            adapter: side(fa.map(BoundAmount::minor), fault_name),
        },
        calls,
    )
}

fn case5() -> CaseResult {
    let repo = [
        repo_apply(12_345, 100, 1, Rounding::ExactRequired),
        repo_apply(1_234_500, 1, 100, Rounding::ExactRequired),
        repo_apply(1_234_567, 1, 100, Rounding::HalfEven),
        repo_apply(1_234_567, 1, 100, Rounding::TowardZero),
    ];
    let fa = [
        fa_apply(
            usd_amount(12_345, 2),
            &usd(4),
            100,
            1,
            Rounding::ExactRequired,
            RatePurpose::Standard,
        ),
        fa_apply(
            usd_amount(1_234_500, 4),
            &usd(2),
            1,
            100,
            Rounding::ExactRequired,
            RatePurpose::Standard,
        ),
        fa_apply(
            usd_amount(1_234_567, 4),
            &usd(2),
            1,
            100,
            Rounding::HalfEven,
            RatePurpose::Standard,
        ),
        fa_apply(
            usd_amount(1_234_567, 4),
            &usd(2),
            1,
            100,
            Rounding::TowardZero,
            RatePurpose::Standard,
        ),
    ];
    let show = |v: Vec<(i128, Rational)>| {
        format!(
            "{:?}",
            v.iter()
                .map(|(x, r)| (*x, r.num, r.den.get()))
                .collect::<Vec<_>>()
        )
    };
    CaseResult {
        case: 5,
        name: "unequal_scales_residual",
        in_repo: Side::Value(show(repo.into_iter().map(Result::unwrap).collect())),
        adapter: Side::Value(show(fa.into_iter().map(Result::unwrap).collect())),
    }
}

fn case6() -> [CaseResult; 2] {
    let fx = FxRate::new(
        Currency::Usd,
        Currency::Usd,
        0,
        1,
        CivilDate::new(2026, 6, 15).unwrap(),
        FxRateKind::DailyReference,
        ClaimRef::from_digest(Digest::hash(b"zero-rate")),
        law(),
        Digest::hash(b"zero-sel"),
    );
    let ordinary = CaseResult {
        case: 6,
        name: "zero_rate_ordinary",
        in_repo: side(fx.map(|r| r.numerator()), |e| format!("{e:?}")),
        adapter: side(
            fa_apply(
                usd_amount(1_000, 2),
                &usd(2),
                0,
                1,
                Rounding::HalfEven,
                RatePurpose::Standard,
            )
            .map(|r| r.0),
            fault_name,
        ),
    };
    let admitted = CaseResult {
        case: 6,
        name: "zero_rate_admitted",
        in_repo: side(
            repo_apply(1_000, 0, 1, Rounding::HalfEven).map(|r| r.0),
            |e| format!("{e:?}"),
        ),
        adapter: side(
            fa_apply(
                usd_amount(1_000, 2),
                &usd(2),
                0,
                1,
                Rounding::HalfEven,
                RatePurpose::ZeroAdmitted {
                    policy: Digest::hash(b"write-off"),
                },
            )
            .map(|r| r.0),
            fault_name,
        ),
    };
    [ordinary, admitted]
}

#[cfg(feature = "fa-money-alloc")]
fn repo_allocate(total: i128, weights: &[i128]) -> Vec<i128> {
    let w: Vec<(usize, Rational)> = weights
        .iter()
        .enumerate()
        .map(|(i, x)| (i, Rational::from_integer(*x)))
        .collect();
    frr_core::quantity::allocate_residual(total, &w, law())
        .unwrap()
        .shares
        .iter()
        .map(|s| s.scaled_integer)
        .collect()
}

#[cfg(feature = "fa-money-alloc")]
fn fa_allocate(total: i128, weights: &[u128]) -> Vec<i128> {
    fa_money::allocate(usd_amount(total, 2), weights)
        .unwrap()
        .iter()
        .map(|a| a.minor())
        .collect()
}

#[cfg(feature = "fa-money-alloc")]
fn case7() -> CaseResult {
    CaseResult {
        case: 7,
        name: "one_cent_three_uses",
        in_repo: Side::Value(format!("{:?}", repo_allocate(1, &[1, 1, 1]))),
        adapter: Side::Value(format!("{:?}", fa_allocate(1, &[1, 1, 1]))),
    }
}

/// 100 over three equal uses, directly and by partition {0, 1} | {2}.
#[cfg(feature = "fa-money-alloc")]
fn case8() -> CaseResult {
    let repo_split = {
        let g = repo_allocate(100, &[2, 1]);
        let mut v = repo_allocate(g[0], &[1, 1]);
        v.push(g[1]);
        v
    };
    let fa_split = {
        let g = fa_allocate(100, &[2, 1]);
        let mut v = fa_allocate(g[0], &[1, 1]);
        v.push(g[1]);
        v
    };
    CaseResult {
        case: 8,
        name: "partition_replay_conservation",
        in_repo: Side::Value(format!(
            "{:?} {:?}",
            repo_allocate(100, &[1, 1, 1]),
            repo_split
        )),
        adapter: Side::Value(format!("{:?} {:?}", fa_allocate(100, &[1, 1, 1]), fa_split)),
    }
}

/// Case 9 with the adapter's addition supplied, so a bare-unit adapter can be run through it.
fn case9_with(
    add: impl Fn(BoundAmount, BoundAmount) -> Result<i128, FaAdapterError>,
) -> CaseResult {
    let a = binding(b"book-a", 1, Currency::Usd, 2);
    let b = binding(b"book-b", 1, Currency::Cad, 2);
    let fa = add(
        bind(Money::new(100, Currency::Usd), &a).unwrap(),
        bind(Money::new(100, Currency::Cad), &b).unwrap(),
    );
    let repo = Money::new(100, Currency::Usd).checked_add(Money::new(100, Currency::Cad));
    CaseResult {
        case: 9,
        name: "registry_alias_refused",
        in_repo: side(repo.map(Money::minor), |e| format!("{e:?}")),
        adapter: side(fa, fault_name),
    }
}

fn case9() -> CaseResult {
    case9_with(|a, b| checked_add(a, b).map(BoundAmount::minor))
}

fn case10() -> (CaseResult, [u64; 2]) {
    probe::reset();
    let inexact = fa_apply(
        usd_amount(1_234_567, 4),
        &usd(2),
        1,
        100,
        Rounding::ExactRequired,
        RatePurpose::Standard,
    );
    let after_refusal = probe::convert_calls();
    let exact = fa_apply(
        usd_amount(12_345, 2),
        &usd(4),
        100,
        1,
        Rounding::ExactRequired,
        RatePurpose::Standard,
    );
    let after_exact = probe::convert_calls();
    let repo = [
        repo_apply(1_234_567, 1, 100, Rounding::ExactRequired),
        repo_apply(12_345, 100, 1, Rounding::ExactRequired),
    ];
    (
        CaseResult {
            case: 10,
            name: "exact_required_before_fa",
            in_repo: Side::Value(format!(
                "{:?}",
                repo.iter()
                    .map(|r| r.as_ref().map(|x| x.0).map_err(|e| format!("{e:?}")))
                    .collect::<Vec<_>>()
            )),
            adapter: Side::Value(format!(
                "{:?}",
                [
                    inexact.map(|x| x.0).map_err(|e| fault_name(&e)),
                    exact.map(|x| x.0).map_err(|e| fault_name(&e))
                ]
            )),
        },
        [after_refusal, after_exact],
    )
}

fn case11() -> CaseResult {
    CaseResult {
        case: 11,
        name: "scale_from_binding_only",
        in_repo: side(
            MoneyRegistryBinding::from_registered(reg(b"book-a"), 1, Currency::Usd, 39)
                .map(|b| b.scale()),
            |e| format!("{e:?}"),
        ),
        adapter: side(
            new_binding(reg(b"book-a"), 1, Currency::Usd, 39).map(|b| b.scale()),
            fault_name,
        ),
    }
}

fn all_cases() -> Vec<CaseResult> {
    let mut v = vec![case1(), case2(), case3(), case4().0, case5()];
    v.extend(case6());
    #[cfg(feature = "fa-money-alloc")]
    v.extend([case7(), case8()]);
    v.extend([case9(), case10().0, case11()]);
    v
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The battery's resolved closure, read from the committed lockfile and manifests: the FA packages
/// it resolves, the pinned revision and the frr-core feature wiring.
fn closure() -> (Vec<String>, String, Digest) {
    let lock = std::fs::read_to_string(repo_root().join("Cargo.lock")).unwrap();
    let blocks: Vec<&str> = lock
        .split("[[package]]")
        .filter(|b| b.contains("franken_accounting"))
        .collect();
    let names: Vec<String> = blocks
        .iter()
        .filter_map(|b| {
            b.lines()
                .find_map(|l| l.strip_prefix("name = "))
                .map(|n| n.trim_matches('"').to_owned())
        })
        .collect();
    let source = blocks
        .iter()
        .find_map(|b| b.lines().find_map(|l| l.strip_prefix("source = ")))
        .unwrap_or("")
        .to_owned();
    let manifest = std::fs::read_to_string(repo_root().join("crates/frr-core/Cargo.toml")).unwrap();
    let wiring: Vec<&str> = manifest
        .lines()
        .filter(|l| l.starts_with("fa-money-"))
        .collect();
    let mut bytes = blocks.concat().into_bytes();
    bytes.extend(wiring.join("\n").into_bytes());
    (names, source, Digest::hash(&bytes))
}

fn features() -> Vec<&'static str> {
    let mut f = vec!["fa-money-core"];
    if cfg!(feature = "fa-money-alloc") {
        f.push("fa-money-alloc");
    }
    if cfg!(feature = "fa-money-probe") {
        f.push("fa-money-probe");
    }
    f
}

/// The battery receipt BD-0347 cites: cases with both results, the FA revision, resolved features
/// and the closure hash.
fn receipt() -> String {
    let (packages, source, hash) = closure();
    let list = |xs: Vec<String>| format!("[{}]", xs.join(","));
    format!(
        "{{\"schema\":\"frr.fa-money-battery/1\",\"bead\":\"BD-0346\",\"fa_revision\":{},\"fa_source\":{},\"fa_packages\":{},\"features\":{},\"closure_hash\":{},\"cases\":{}}}",
        jstr(FA_PINNED_REV),
        jstr(&source),
        list(packages.iter().map(|p| jstr(p)).collect()),
        list(features().iter().map(|f| jstr(f)).collect()),
        jstr(&hash.to_string()),
        list(all_cases().iter().map(CaseResult::json).collect()),
    )
}

fn check(r: &CaseResult) {
    eprintln!(
        "case {} {}: in-repo {:?} | adapter {:?} | equal {}",
        r.case,
        r.name,
        r.in_repo,
        r.adapter,
        r.equal()
    );
    assert!(r.equal(), "case {} {} disagrees", r.case, r.name);
}

/// Test 1.
#[test]
fn battery_half_ties_each_law() {
    let r = case1();
    check(&r);
    assert_eq!(
        r.adapter,
        Side::Value("[2, 4, -2, -4, 2, 3, -2, -3, 2, 3, -3, -4, 3, 4, -2, -3]".into())
    );
}

/// Test 2.
#[test]
fn battery_min_negation_overflow() {
    let r = case2();
    check(&r);
    assert_eq!(r.adapter, Side::Refused("Overflow".into()));
}

/// Test 3.
#[test]
fn battery_multiplication_overflow() {
    let r = case3();
    check(&r);
    assert_eq!(
        (r.in_repo, r.adapter),
        (
            Side::Refused("Overflow".into()),
            Side::Refused("Overflow".into())
        )
    );
}

/// Test 4.
#[test]
fn battery_mixed_currency_refused() {
    let (r, calls) = case4();
    check(&r);
    assert_eq!(r.adapter, Side::Refused("CurrencyMismatch".into()));
    assert_eq!(calls, 0, "refused before FA");
}

/// Test 5.
#[test]
fn battery_unequal_scales_residual() {
    let r = case5();
    check(&r);
    assert_eq!(
        r.adapter,
        Side::Value("[(1234500, 0, 1), (12345, 0, 1), (12346, -33, 100), (12345, 67, 100)]".into())
    );
}

/// Test 6.
#[test]
fn battery_zero_rate() {
    let [ordinary, admitted] = case6();
    check(&ordinary);
    check(&admitted);
    assert_eq!(ordinary.adapter, Side::Refused("ZeroRate".into()));
    assert_eq!(
        refusal_code(&FaAdapterError::ZeroRate),
        NativeRefusalMapping::Registered(RefusalCode::RC_160)
    );
    assert_eq!(admitted.adapter, Side::Value("0".into()));
}

/// Test 7.
#[cfg(feature = "fa-money-alloc")]
#[test]
fn battery_one_cent_three_uses() {
    let r = case7();
    check(&r);
    assert_eq!(r.adapter, Side::Value("[1, 0, 0]".into()));
}

/// Test 8.
#[cfg(feature = "fa-money-alloc")]
#[test]
fn battery_partition_replay_conservation() {
    let r = case8();
    check(&r);
    assert_eq!(r.adapter, Side::Value("[34, 33, 33] [34, 33, 33]".into()));
    assert_eq!(case8(), r, "replay is byte-equal");
}

/// Test 9.
#[test]
fn battery_registry_alias_refused() {
    let r = case9();
    check(&r);
    assert_eq!(
        (r.in_repo.clone(), r.adapter.clone()),
        (
            Side::Refused("CurrencyMismatch".into()),
            Side::Refused("RegistryAlias".into())
        )
    );
    assert_eq!(
        refusal_code(&FaAdapterError::Money(MoneyFault::RegistryAlias)),
        NativeRefusalMapping::Registered(RefusalCode::RC_532)
    );
}

/// Test 10: a bare-`UnitId` adapter produces a sum, and the battery marks case 9 failed.
#[test]
fn mutant_bare_unit_fails() {
    let bare = case9_with(|a, b| Ok(a.minor() + b.minor()));
    eprintln!("bare-unit adapter: {:?}", bare.adapter);
    assert_eq!(
        bare.adapter,
        Side::Value("200".into()),
        "the bare-unit adapter combines the mantissas"
    );
    assert!(!bare.equal(), "the battery marks case 9 failed");
}

/// Test 11.
#[test]
fn exact_required_before_fa() {
    let (r, [after_refusal, after_exact]) = case10();
    check(&r);
    assert_eq!(
        r.adapter,
        Side::Value("[Err(\"InexactRounding\"), Ok(1234500)]".into())
    );
    assert_eq!(
        (after_refusal, after_exact),
        (0, 1),
        "FA is never called for the inexact case"
    );
}

/// Test 12: no public function takes a scale (BDX-0001's compile_fail proofs) and scale 39 is RC-533.
#[test]
fn scale_from_binding_only() {
    let r = case11();
    check(&r);
    let err = new_binding(reg(b"book-a"), 1, Currency::Usd, 39).unwrap_err();
    assert_eq!(
        refusal_code(&err),
        NativeRefusalMapping::Registered(RefusalCode::RC_533)
    );
    let src = std::fs::read_to_string(repo_root().join("crates/frr-core/src/quantity/fa_money.rs"))
        .unwrap();
    assert!(
        src.matches("```compile_fail").count() >= 3,
        "BDX-0001's no-scale/no-bare-unit compile_fail proofs present"
    );
}

/// Test 13.
#[test]
fn closure_minimal() {
    let (packages, source, _) = closure();
    eprintln!("FA packages {packages:?} from {source}");
    assert_eq!(
        packages,
        ["fa-money-core"],
        "no other FA package in the resolved closure"
    );
    assert!(source.contains(FA_PINNED_REV), "pinned at {FA_PINNED_REV}");
    let manifest = std::fs::read_to_string(repo_root().join("crates/frr-core/Cargo.toml")).unwrap();
    assert!(
        manifest.contains("fa-money-alloc = [\"fa-money-core\", \"fa-money-core/alloc\"]"),
        "alloc only through fa-money-alloc"
    );
    assert!(manifest.contains("fa-money-core = [\"dep:fa-money-core\"]"));
    let rules = std::fs::read_to_string(repo_root().join("registries/closure_rules.toml")).unwrap();
    assert!(rules.contains("name = \"ban/fa-outside-money-core\""));
}

/// Pinned digest of the battery receipt (identical on both reference ISAs).
const RECEIPT_DIGEST: &str = "6bfdc5240bec0b28645277ece7c286e4110b1b3fc5001d19e7e5faa4f6ed41ed";

/// Test 14 (the full battery build: `fa-money-alloc` and `fa-money-probe`, as the mutation lane runs it).
#[cfg(all(feature = "fa-money-alloc", feature = "fa-money-probe"))]
#[test]
fn cross_isa() {
    let digest = Digest::hash(receipt().as_bytes()).to_string();
    eprintln!(
        "battery receipt digest {digest} on {}",
        std::env::consts::ARCH
    );
    assert!(all_cases().iter().all(CaseResult::equal));
    assert_eq!(
        digest, RECEIPT_DIGEST,
        "battery results are ISA-independent"
    );
}

/// Test 15.
#[test]
fn receipt_complete() {
    let r = receipt();
    let cases = all_cases();
    let distinct: std::collections::BTreeSet<u8> = cases.iter().map(|c| c.case).collect();
    assert_eq!(
        distinct.len(),
        if cfg!(feature = "fa-money-alloc") {
            11
        } else {
            9
        },
        "every case named"
    );
    assert!(
        cases.iter().all(CaseResult::equal),
        "both results recorded and equal for every case"
    );
    for c in &cases {
        assert!(
            r.contains(&c.json()),
            "case {} {} in the receipt",
            c.case,
            c.name
        );
    }
    let (_, _, hash) = closure();
    assert!(
        r.contains(FA_PINNED_REV) && r.contains(&hash.to_string()),
        "revision and closure hash recorded"
    );
    assert_eq!(
        Digest::hash(r.as_bytes()),
        Digest::hash(receipt().as_bytes()),
        "stable digest"
    );
    if let Ok(out) = std::env::var("FRR_BATTERY_RECEIPT_OUT") {
        std::fs::write(out, r + "\n").unwrap();
    }
}
