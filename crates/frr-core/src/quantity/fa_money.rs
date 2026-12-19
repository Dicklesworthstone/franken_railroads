//! Optional `fa-money-core` arithmetic adapter (`BDX-0001`, DR EX-03, §32.3, §34.2, PO-DET-9).
//!
//! Compiled ONLY behind the non-default `fa-money-core` feature (and `fa-money-alloc` for
//! largest-remainder allocation). No production closure selects this feature before
//! `GATE-SUITE-1` (`BD-0347`) files a Pass.
//!
//! # Binding and scale invariants (compile-time boundary proofs — BDX-0001 tests 2 & 3)
//!
//! ## Test 2 (`bare_unit_does_not_compile`)
//!
//! Neither `checked_add` nor `convert` accepts a bare `u32` unit number or `fa_money_core::UnitId`:
//!
//! ```compile_fail
//! use frr_core::quantity::fa_money;
//! let _ = fa_money::checked_add(1u32, 1u32);
//! ```
//!
//! ```compile_fail
//! use fa_money_core::UnitId;
//! use frr_core::quantity::fa_money;
//! let _ = fa_money::checked_add(UnitId(1), UnitId(1));
//! ```
//!
//! ```compile_fail
//! use fa_money_core::UnitId;
//! use frr_core::quantity::{Rounding, fa_money};
//! fn misuse(a: fa_money::BoundAmount) {
//!     let _ = fa_money::convert(a, UnitId(2), None, Rounding::HalfEven, fa_money::RatePurpose::Standard);
//! }
//! ```
//!
//! ```compile_fail
//! use frr_core::quantity::{Rounding, fa_money};
//! fn misuse(a: fa_money::BoundAmount) {
//!     let _ = fa_money::convert(a, 2u32, None, Rounding::HalfEven, fa_money::RatePurpose::Standard);
//! }
//! ```
//!
//! ## Test 3 (`no_scale_argument`)
//!
//! No public adapter operation accepts a caller-supplied decimal scale argument; scales come
//! exclusively from [`MoneyRegistryBinding`]:
//!
//! ```compile_fail
//! use frr_core::money::MoneyRegistryBinding;
//! use frr_core::quantity::{Rounding, fa_money};
//! fn misuse(a: fa_money::BoundAmount, to: &MoneyRegistryBinding) {
//!     let _ = fa_money::convert(a, to, None, Rounding::HalfEven, fa_money::RatePurpose::Standard, 4u8);
//! }
//! ```
//!
//! ## Compiling control (differs only in operand types and arity)
//!
//! ```
//! use frr_core::ContentHash;
//! use frr_core::money::{Currency, Money};
//! use frr_core::quantity::{Rounding, fa_money};
//!
//! let reg = ContentHash::hash(b"reg-control");
//! let b_usd = fa_money::new_binding(reg, 1, Currency::Usd, 2).unwrap();
//! let a = fa_money::bind(Money::new(100, Currency::Usd), &b_usd).unwrap();
//! let b = fa_money::bind(Money::new(250, Currency::Usd), &b_usd).unwrap();
//! assert_eq!(fa_money::checked_add(a, b).unwrap().minor(), 350);
//! assert!(fa_money::convert(a, &b_usd, None, Rounding::HalfEven, fa_money::RatePurpose::Standard).is_err());
//! ```

use core::fmt;
use core::num::NonZeroU128;

use fa_money_core::{Amount, AmountError, RoundingLaw, SignedRate, UnitId};

use crate::digest::{ContentHash, Digest};
use crate::money::{Currency, FxRate, Money, MoneyFault, MoneyRegistryBinding};
use crate::quantity::{ConversionLawId, Rational, RationalReceipt, Rounding, Wide};
#[cfg(not(feature = "mut-adp-wildcard-code"))]
use crate::refusal::CV6_PENDING_NOTE;
use crate::refusal::{IntoNativeRefusal, NativeRefusalMapping, RefusalCode};

/// Maximum decimal scale admitted by `FA_ADMISSION_ENVELOPE` (`fa-money-core` 0..=38).
pub const MAX_ADMITTED_SCALE: u8 = 38;

/// Pinned `franken_accounting` commit for `fa-money-core` (`FD-FA-RAIL-17`, `BDX-0001`).
pub const FA_PINNED_REV: &str = "f32c64a610fc1a3ab19f950d4f98057927ee29f9";

/// Admitted capability, size, and arithmetic-class envelope published for `BD-0347`
/// (`GATE-SUITE-1`, ruling CX-x1-02).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FaAdmissionEnvelope {
    pub crate_name: &'static str,
    pub pinned_rev: &'static str,
    pub default_features: bool,
    pub capabilities: &'static [&'static str],
    pub alloc_capabilities: &'static [&'static str],
    pub min_scale: u8,
    pub max_scale: u8,
    pub mantissa_type: &'static str,
    pub rate_numerator_type: &'static str,
    pub rate_denominator_type: &'static str,
    pub arithmetic_class: &'static str,
}

/// Published admission envelope verified by `BD-0347`'s `ConsumerAdmission` record.
pub const FA_ADMISSION_ENVELOPE: FaAdmissionEnvelope = FaAdmissionEnvelope {
    crate_name: "fa-money-core",
    pinned_rev: FA_PINNED_REV,
    default_features: false,
    capabilities: &["Amount::convert_signed_rate"],
    alloc_capabilities: &["largest_remainder"],
    min_scale: 0,
    max_scale: MAX_ADMITTED_SCALE,
    mantissa_type: "i128",
    rate_numerator_type: "i128",
    rate_denominator_type: "NonZeroU128",
    arithmetic_class: "ExactInteger",
};

impl FaAdmissionEnvelope {
    const TAG: &'static [u8] = b"frr.core.fa_admission_envelope.v1\0";

    /// BD-0347. A consuming record may narrow the compiled adapter, never
    /// authorize an additional method or move allocation into the base build.
    pub fn require_capability(&self, operation: &'static str) -> Result<(), FaAdapterError> {
        let compiled = &FA_ADMISSION_ENVELOPE;
        let base =
            compiled.capabilities.contains(&operation) && self.capabilities.contains(&operation);
        let allocation = cfg!(feature = "fa-money-alloc")
            && compiled.alloc_capabilities.contains(&operation)
            && self.alloc_capabilities.contains(&operation);
        if base || allocation {
            Ok(())
        } else {
            Err(FaAdapterError::OutsideAdmission(
                AdmissionBreach::CapabilityOutsideEnvelope(operation),
            ))
        }
    }

    /// Platform-independent canonical wire bytes of this admission envelope.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        put_str(&mut out, self.crate_name);
        put_str(&mut out, self.pinned_rev);
        out.push(u8::from(self.default_features));
        put_str_slice(&mut out, self.capabilities);
        put_str_slice(&mut out, self.alloc_capabilities);
        out.push(self.min_scale);
        out.push(self.max_scale);
        put_str(&mut out, self.mantissa_type);
        put_str(&mut out, self.rate_numerator_type);
        put_str(&mut out, self.rate_denominator_type);
        put_str(&mut out, self.arithmetic_class);
        out
    }

    /// Stable BLAKE3 digest of `FA_ADMISSION_ENVELOPE` (checked cross-ISA by test 17).
    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u64).to_be_bytes());
    out.extend_from_slice(s.as_bytes());
}

fn put_str_slice(out: &mut Vec<u8>, items: &[&str]) {
    out.extend_from_slice(&(items.len() as u64).to_be_bytes());
    for item in items {
        put_str(out, item);
    }
}

// ------------------------------------------------------------ Call-counting probe

#[cfg(any(test, feature = "fa-money-probe"))]
pub mod probe {
    use core::cell::Cell;

    thread_local! {
        static CONVERT_CALLS: Cell<u64> = const { Cell::new(0) };
        static ALLOCATE_CALLS: Cell<u64> = const { Cell::new(0) };
    }

    pub(super) fn record_convert() {
        CONVERT_CALLS.with(|c| c.set(c.get() + 1));
    }

    #[cfg(feature = "fa-money-alloc")]
    pub(super) fn record_allocate() {
        ALLOCATE_CALLS.with(|c| c.set(c.get() + 1));
    }

    /// Reset all FA entry-point probe counters for the current thread to zero.
    pub fn reset() {
        CONVERT_CALLS.with(|c| c.set(0));
        ALLOCATE_CALLS.with(|c| c.set(0));
    }

    /// Number of calls that reached `fa_money_core::Amount::convert_signed_rate` on this thread.
    pub fn convert_calls() -> u64 {
        CONVERT_CALLS.with(Cell::get)
    }

    /// Number of calls that reached `fa_money_core::largest_remainder` on this thread.
    pub fn allocate_calls() -> u64 {
        ALLOCATE_CALLS.with(Cell::get)
    }

    /// Total calls that crossed into `fa-money-core` on this thread.
    pub fn total_calls() -> u64 {
        convert_calls() + allocate_calls()
    }
}

#[inline]
fn record_convert_probe() {
    #[cfg(any(test, feature = "fa-money-probe"))]
    probe::record_convert();
}

#[cfg(feature = "fa-money-alloc")]
#[inline]
fn record_allocate_probe() {
    #[cfg(any(test, feature = "fa-money-probe"))]
    probe::record_allocate();
}

// ------------------------------------------------------------ Types & errors

/// A monetary mantissa coupled to its [`MoneyRegistryBinding`].
///
/// The only monetary value accepted by the `fa-money-core` adapter (`PO-DET-9`).
/// Fields are private so callers can never mutate unit, registry, currency, or scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundAmount {
    binding: MoneyRegistryBinding,
    minor: i128,
}

impl BoundAmount {
    pub const fn binding(self) -> MoneyRegistryBinding {
        self.binding
    }

    pub const fn minor(self) -> i128 {
        self.minor
    }

    pub const fn currency(self) -> Currency {
        self.binding.currency()
    }

    pub const fn scale(self) -> u8 {
        self.binding.scale()
    }

    pub const fn to_money(self) -> Money {
        Money::new(self.minor, self.binding.currency())
    }
}

/// Purpose classification governing whether a zero conversion rate is admitted (`RC-160`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatePurpose {
    /// Ordinary pricing/settlement purpose: zero rates are refused with `RC-160`.
    Standard,
    /// Explicitly registered purpose whose policy admits a zero conversion rate.
    ZeroAdmitted { policy: Digest },
}

impl RatePurpose {
    pub const fn admits_zero(self) -> bool {
        matches!(self, Self::ZeroAdmitted { .. })
    }
}

/// Rational minor-unit quote consumed by [`convert_quote`].
///
/// Ordinary callers pass `Option<&FxRate>` to [`convert`], which builds a nonzero
/// [`ConversionQuote`] automatically. Zero quotes exist only to test and govern
/// purpose-specific zero-rate rules (`RC-160`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConversionQuote {
    pub from: Currency,
    pub to: Currency,
    pub numerator: u128,
    pub denominator: NonZeroU128,
    pub conversion_law: ConversionLawId,
}

impl ConversionQuote {
    pub const fn from_fx_rate(rate: &FxRate) -> Self {
        Self {
            from: rate.from(),
            to: rate.to(),
            numerator: rate.numerator(),
            denominator: rate.denominator(),
            conversion_law: rate.conversion_law(),
        }
    }

    /// Construct an explicit `0/1` conversion quote governed by [`RatePurpose`].
    pub const fn zero(from: Currency, to: Currency, conversion_law: ConversionLawId) -> Self {
        Self {
            from,
            to,
            numerator: 0,
            denominator: NonZeroU128::MIN,
            conversion_law,
        }
    }
}

impl From<&FxRate> for ConversionQuote {
    fn from(rate: &FxRate) -> Self {
        Self::from_fx_rate(rate)
    }
}

/// Sibling-library admission envelope violation (`RC-533`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdmissionBreach {
    ScaleExceedsMaximum { scale: u8, max: u8 },
    CapabilityOutsideEnvelope(&'static str),
}

impl fmt::Display for AdmissionBreach {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ScaleExceedsMaximum { scale, max } => {
                write!(f, "decimal scale {scale} exceeds admitted maximum {max}")
            }
            Self::CapabilityOutsideEnvelope(cap) => {
                write!(f, "capability `{cap}` is outside FA_ADMISSION_ENVELOPE")
            }
        }
    }
}

/// Typed failure surfaced by the `fa-money-core` adapter (`BDX-0001`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaAdapterError {
    Money(MoneyFault),
    ZeroRate,
    ZeroWeights,
    OutsideAdmission(AdmissionBreach),
    Integrity(&'static str),
}

impl fmt::Display for FaAdapterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Money(fault) => fmt::Display::fmt(fault, f),
            Self::ZeroRate => f.write_str("zero conversion rate refused for non-admitting purpose"),
            Self::ZeroWeights => f.write_str("largest-remainder allocation weights are all zero"),
            Self::OutsideAdmission(breach) => write!(f, "outside FA admission envelope: {breach}"),
            Self::Integrity(detail) => write!(f, "fa-money-core integrity fault: {detail}"),
        }
    }
}

impl std::error::Error for FaAdapterError {}

/// Exhaustive adapter-to-refusal-code map (`BDX-0001`, `BD-0014`, `CX-x3-78`).
///
/// Written with NO wildcard arm so adding any variant to [`FaAdapterError`] or
/// [`MoneyFault`] fails to compile until explicitly mapped.
pub fn refusal_code(err: &FaAdapterError) -> NativeRefusalMapping {
    #[cfg(feature = "mut-adp-wildcard-code")]
    {
        match err {
            FaAdapterError::Money(MoneyFault::RegistryAlias) => {
                NativeRefusalMapping::Registered(RefusalCode::RC_532)
            }
            other => {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-adp-wildcard-code (wildcard mapped {other:?} to RC-543)"
                );
                NativeRefusalMapping::Registered(RefusalCode::RC_543)
            }
        }
    }
    #[cfg(not(feature = "mut-adp-wildcard-code"))]
    {
        match err {
            FaAdapterError::Money(MoneyFault::RegistryAlias) => {
                NativeRefusalMapping::Registered(RefusalCode::RC_532)
            }
            FaAdapterError::OutsideAdmission(_) => {
                NativeRefusalMapping::Registered(RefusalCode::RC_533)
            }
            FaAdapterError::ZeroRate => NativeRefusalMapping::Registered(RefusalCode::RC_160),
            FaAdapterError::ZeroWeights => NativeRefusalMapping::Registered(RefusalCode::RC_161),
            FaAdapterError::Money(MoneyFault::MissingRate) => {
                NativeRefusalMapping::Registered(RefusalCode::RC_261)
            }
            FaAdapterError::Integrity(_) => NativeRefusalMapping::Registered(RefusalCode::RC_543),
            FaAdapterError::Money(MoneyFault::Overflow) => {
                NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "MoneyFault::Overflow",
                    note: CV6_PENDING_NOTE,
                }
            }
            FaAdapterError::Money(MoneyFault::CurrencyMismatch) => {
                NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "MoneyFault::CurrencyMismatch",
                    note: CV6_PENDING_NOTE,
                }
            }
            FaAdapterError::Money(MoneyFault::RateDirectionMismatch) => {
                NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "MoneyFault::RateDirectionMismatch",
                    note: CV6_PENDING_NOTE,
                }
            }
            FaAdapterError::Money(MoneyFault::InexactRounding) => {
                NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "MoneyFault::InexactRounding",
                    note: CV6_PENDING_NOTE,
                }
            }
        }
    }
}

impl IntoNativeRefusal for FaAdapterError {
    fn map_refusal(&self) -> NativeRefusalMapping {
        refusal_code(self)
    }
}

// ------------------------------------------------------------ Injective rounding table (§34.2)

/// Declared injective mapping from `frr` [`Rounding`] (other than [`Rounding::ExactRequired`])
/// to `fa-money-core` [`RoundingLaw`] and its registry ID (`BDX-0001` §34.2).
pub const ROUNDING_MAP: [(Rounding, RoundingLaw, u8); 4] = [
    (Rounding::HalfEven, RoundingLaw::HalfEven, 3),
    (Rounding::TowardZero, RoundingLaw::TowardZero, 8),
    (Rounding::Floor, RoundingLaw::Floor, 7),
    (Rounding::Ceiling, RoundingLaw::Ceiling, 6),
];

/// Return the active rounding-map rows (mutated under `mut-adp-floor-as-towardzero`).
pub fn rounding_table() -> [(Rounding, RoundingLaw, u8); 4] {
    #[cfg(feature = "mut-adp-floor-as-towardzero")]
    {
        eprintln!(
            "MUTANT_ACTIVATED: mut-adp-floor-as-towardzero (table maps Rounding::Floor to TowardZero id 8)"
        );
        [
            (Rounding::HalfEven, RoundingLaw::HalfEven, 3),
            (Rounding::TowardZero, RoundingLaw::TowardZero, 8),
            (Rounding::Floor, RoundingLaw::TowardZero, 8),
            (Rounding::Ceiling, RoundingLaw::Ceiling, 6),
        ]
    }
    #[cfg(not(feature = "mut-adp-floor-as-towardzero"))]
    {
        ROUNDING_MAP
    }
}

/// Look up the `fa-money-core` [`RoundingLaw`] and registry ID for a `frr` [`Rounding`].
/// Returns `None` for [`Rounding::ExactRequired`], which MUST be pre-checked before FA.
pub fn map_rounding(rounding: Rounding) -> Option<(RoundingLaw, u8)> {
    match rounding {
        Rounding::ExactRequired => None,
        other => rounding_table()
            .into_iter()
            .find(|(frr_law, _, _)| *frr_law == other)
            .map(|(_, fa_law, id)| (fa_law, id)),
    }
}

// ------------------------------------------------------------ Operations

/// Construct a [`MoneyRegistryBinding`] validated against `FA_ADMISSION_ENVELOPE`
/// (`scale <= 38`; `scale > 38` refuses with `OutsideAdmission` -> `RC-533`).
pub fn new_binding(
    registry: ContentHash,
    unit: u32,
    currency: Currency,
    scale: u8,
) -> Result<MoneyRegistryBinding, FaAdapterError> {
    #[cfg(feature = "mut-adp-caller-scale")]
    {
        if scale > MAX_ADMITTED_SCALE {
            eprintln!(
                "MUTANT_ACTIVATED: mut-adp-caller-scale (bypassed admission scale guard for scale={scale})"
            );
            return Err(FaAdapterError::Money(MoneyFault::Overflow));
        }
    }
    #[cfg(not(feature = "mut-adp-caller-scale"))]
    {
        if scale > MAX_ADMITTED_SCALE {
            return Err(FaAdapterError::OutsideAdmission(
                AdmissionBreach::ScaleExceedsMaximum {
                    scale,
                    max: MAX_ADMITTED_SCALE,
                },
            ));
        }
    }
    MoneyRegistryBinding::from_registered(registry, unit, currency, scale)
        .map_err(FaAdapterError::Money)
}

/// Bind a [`Money`] value to a [`MoneyRegistryBinding`], refusing any currency mismatch.
pub fn bind(money: Money, binding: &MoneyRegistryBinding) -> Result<BoundAmount, FaAdapterError> {
    if money.currency() != binding.currency() {
        return Err(FaAdapterError::Money(MoneyFault::CurrencyMismatch));
    }
    Ok(BoundAmount {
        binding: *binding,
        minor: money.minor(),
    })
}

/// Verify two bindings match in all four fields (`registry`, `unit`, `currency`, `scale`).
/// Same registry with different currency returns `CurrencyMismatch`; any other difference
/// returns `RegistryAlias` (`RC-532`).
fn require_equal_bindings(
    a: MoneyRegistryBinding,
    b: MoneyRegistryBinding,
) -> Result<(), FaAdapterError> {
    #[cfg(feature = "mut-adp-skip-registry")]
    {
        if a.registry() != b.registry() {
            eprintln!(
                "MUTANT_ACTIVATED: mut-adp-skip-registry (skipped registry equality check in checked_add)"
            );
        }
    }
    #[cfg(not(feature = "mut-adp-skip-registry"))]
    {
        if a.registry() != b.registry() {
            return Err(FaAdapterError::Money(MoneyFault::RegistryAlias));
        }
    }
    if a.currency() != b.currency() {
        return Err(FaAdapterError::Money(MoneyFault::CurrencyMismatch));
    }
    if a.unit() != b.unit() || a.scale() != b.scale() {
        return Err(FaAdapterError::Money(MoneyFault::RegistryAlias));
    }
    Ok(())
}

/// Verify two bindings belong to the same unit registry before a conversion.
fn require_same_registry(
    a: MoneyRegistryBinding,
    b: MoneyRegistryBinding,
) -> Result<(), FaAdapterError> {
    #[cfg(feature = "mut-adp-skip-registry")]
    {
        if a.registry() != b.registry() {
            eprintln!(
                "MUTANT_ACTIVATED: mut-adp-skip-registry (skipped registry equality check in convert)"
            );
        }
        let _ = (a, b);
        Ok(())
    }
    #[cfg(not(feature = "mut-adp-skip-registry"))]
    {
        if a.registry() != b.registry() {
            return Err(FaAdapterError::Money(MoneyFault::RegistryAlias));
        }
        Ok(())
    }
}

/// Checked addition of two bound amounts on the `frr` side (FA has no addition).
pub fn checked_add(a: BoundAmount, b: BoundAmount) -> Result<BoundAmount, FaAdapterError> {
    let bindings = require_equal_bindings(a.binding, b.binding);
    #[cfg(feature = "mut-dr-ex03-bare-unit")]
    {
        // BD-0346 potency mutant (DR EX-03): forwards a bare unit, so only the mantissas combine.
        eprintln!(
            "MUTANT_ACTIVATED: mut-dr-ex03-bare-unit (bindings not compared; bare unit forwarded)"
        );
        let _ = bindings;
    }
    #[cfg(not(feature = "mut-dr-ex03-bare-unit"))]
    bindings?;
    let minor = a
        .minor
        .checked_add(b.minor)
        .ok_or(FaAdapterError::Money(MoneyFault::Overflow))?;
    Ok(BoundAmount {
        binding: a.binding,
        minor,
    })
}

/// Map a `fa-money-core` [`AmountError`] into [`FaAdapterError`].
///
/// `Overflow` maps to `MoneyFault::Overflow`; `InvalidScale`, `ZeroWeights`, and
/// `InvariantViolation` are unreachable past the adapter's guards and surface as
/// `Integrity(..)` (`RC-543`), never as a value.
pub fn map_fa_amount_error(err: AmountError) -> FaAdapterError {
    match err {
        AmountError::Overflow => FaAdapterError::Money(MoneyFault::Overflow),
        AmountError::InvalidScale(_) => {
            FaAdapterError::Integrity("fa-money-core returned InvalidScale past admission guard")
        }
        AmountError::ZeroWeights => {
            FaAdapterError::Integrity("fa-money-core returned ZeroWeights past zero-weights guard")
        }
        AmountError::InvariantViolation(why) => FaAdapterError::Integrity(why),
    }
}

/// Convert a [`BoundAmount`] into target binding `to` using an optional dated [`FxRate`].
///
/// Scales come exclusively from `a.binding()` and `to`; no scale or bare unit crosses the API.
pub fn convert(
    a: BoundAmount,
    to: &MoneyRegistryBinding,
    rate: Option<&FxRate>,
    rounding: Rounding,
    purpose: RatePurpose,
) -> Result<(BoundAmount, RationalReceipt), FaAdapterError> {
    let quote = rate.map(ConversionQuote::from_fx_rate);
    convert_quote(a, to, quote.as_ref(), rounding, purpose)
}

/// Convert a [`BoundAmount`] into target binding `to` using an optional [`ConversionQuote`].
pub fn convert_quote(
    a: BoundAmount,
    to: &MoneyRegistryBinding,
    quote: Option<&ConversionQuote>,
    rounding: Rounding,
    purpose: RatePurpose,
) -> Result<(BoundAmount, RationalReceipt), FaAdapterError> {
    let quote = quote.ok_or(FaAdapterError::Money(MoneyFault::MissingRate))?;

    if quote.from != a.binding.currency() || quote.to != to.currency() {
        return Err(FaAdapterError::Money(MoneyFault::RateDirectionMismatch));
    }

    if quote.numerator == 0 {
        #[cfg(feature = "mut-adp-zero-rate-passthrough")]
        {
            if !purpose.admits_zero() {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-adp-zero-rate-passthrough (bypassed zero-rate refusal for {purpose:?})"
                );
            }
        }
        #[cfg(not(feature = "mut-adp-zero-rate-passthrough"))]
        {
            if !purpose.admits_zero() {
                return Err(FaAdapterError::ZeroRate);
            }
        }
    }

    require_same_registry(a.binding, *to)?;

    let from_scale = a.binding.scale();
    let to_scale = to.scale();
    if from_scale > MAX_ADMITTED_SCALE {
        return Err(FaAdapterError::OutsideAdmission(
            AdmissionBreach::ScaleExceedsMaximum {
                scale: from_scale,
                max: MAX_ADMITTED_SCALE,
            },
        ));
    }
    if to_scale > MAX_ADMITTED_SCALE {
        return Err(FaAdapterError::OutsideAdmission(
            AdmissionBreach::ScaleExceedsMaximum {
                scale: to_scale,
                max: MAX_ADMITTED_SCALE,
            },
        ));
    }

    // Exact target-minor rational `a.minor * quote.numerator / quote.denominator`
    // computed on the `frr` side via `Wide` before any FA call.
    let den = quote.denominator.get();
    let neg = a.minor < 0 && quote.numerator > 0;
    let exact_prod = Wide::product(a.minor.unsigned_abs(), quote.numerator);
    let (exact_q_wide, exact_rem) = exact_prod.div_rem(den);

    // Pre-check `ExactRequired` BEFORE calling FA so FA never produces a rounded value.
    let exact_required_quotient = if rounding == Rounding::ExactRequired {
        #[cfg(not(feature = "mut-adp-exact-after-fa"))]
        {
            if exact_rem != 0 {
                return Err(FaAdapterError::Money(MoneyFault::InexactRounding));
            }
            let q_u128 = exact_q_wide
                .to_u128()
                .ok_or(FaAdapterError::Money(MoneyFault::Overflow))?;
            Some(signed_magnitude(q_u128, neg)?)
        }
        #[cfg(feature = "mut-adp-exact-after-fa")]
        {
            None
        }
    } else {
        None
    };

    let fa_law = match rounding {
        Rounding::ExactRequired => RoundingLaw::TowardZero,
        other => {
            map_rounding(other)
                .ok_or(FaAdapterError::Integrity(
                    "non-ExactRequired rounding law missing from ROUNDING_MAP",
                ))?
                .0
        }
    };

    let fa_rate = normalize_rate_for_fa(quote.numerator, den, from_scale, to_scale)?;

    let (fa_from_scale, fa_to_scale) = {
        #[cfg(feature = "mut-adp-caller-scale")]
        {
            let def_from = a.binding.currency().minor_unit_scale();
            let def_to = to.currency().minor_unit_scale();
            if def_from != from_scale || def_to != to_scale {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-adp-caller-scale (substituted currency default scales {def_from}->{def_to} for binding scales {from_scale}->{to_scale})"
                );
            }
            (def_from, def_to)
        }
        #[cfg(not(feature = "mut-adp-caller-scale"))]
        {
            (from_scale, to_scale)
        }
    };

    let fa_in = Amount::new(UnitId(a.binding.unit()), a.minor);
    FA_ADMISSION_ENVELOPE.require_capability("Amount::convert_signed_rate")?;
    record_convert_probe();
    let fa_out = fa_in
        .convert_signed_rate(
            UnitId(to.unit()),
            fa_from_scale,
            fa_to_scale,
            fa_rate,
            fa_law,
        )
        .map_err(map_fa_amount_error)?;

    #[cfg(feature = "mut-adp-exact-after-fa")]
    if rounding == Rounding::ExactRequired && exact_rem != 0 {
        eprintln!(
            "MUTANT_ACTIVATED: mut-adp-exact-after-fa (checked ExactRequired remainder AFTER calling fa-money-core)"
        );
        return Err(FaAdapterError::Money(MoneyFault::InexactRounding));
    }

    if let Some(expected_exact) = exact_required_quotient
        && fa_out.mantissa != expected_exact
    {
        return Err(FaAdapterError::Integrity("fa exact mismatch"));
    }

    let residual = compute_residual(exact_q_wide, exact_rem, den, neg, fa_out.mantissa)?;
    let receipt = RationalReceipt::new(residual, quote.conversion_law);

    Ok((
        BoundAmount {
            binding: *to,
            minor: fa_out.mantissa,
        },
        receipt,
    ))
}

/// Normalize a minor-unit quote `num / den` into FA's whole-unit rate
/// `(num * 10^from_scale) / (den * 10^to_scale)`, cancelling common powers of 10 and GCD
/// first so equal scales never overflow even at scale 38.
fn normalize_rate_for_fa(
    num: u128,
    den: u128,
    from_scale: u8,
    to_scale: u8,
) -> Result<SignedRate, FaAdapterError> {
    if num == 0 {
        return Ok(SignedRate::new(0, NonZeroU128::MIN));
    }
    let g0 = gcd(num, den);
    let mut n = num / g0;
    let mut d = den / g0;

    let diff = from_scale.abs_diff(to_scale);
    if diff > 0 {
        let pow10 = 10_u128
            .checked_pow(u32::from(diff))
            .ok_or(FaAdapterError::Money(MoneyFault::Overflow))?;
        if from_scale > to_scale {
            let g = gcd(pow10, d);
            n = n
                .checked_mul(pow10 / g)
                .ok_or(FaAdapterError::Money(MoneyFault::Overflow))?;
            d /= g;
        } else {
            let g = gcd(pow10, n);
            n /= g;
            d = d
                .checked_mul(pow10 / g)
                .ok_or(FaAdapterError::Money(MoneyFault::Overflow))?;
        }
    }

    let signed_n = i128::try_from(n).map_err(|_| FaAdapterError::Money(MoneyFault::Overflow))?;
    let nz_d = NonZeroU128::new(d).ok_or(FaAdapterError::Integrity(
        "zero denominator during rate normalization",
    ))?;
    Ok(SignedRate::new(signed_n, nz_d))
}

/// Compute exact residual `exact_target_minor - rounded_out` without overflowing intermediate sums.
fn compute_residual(
    exact_q_wide: Wide,
    exact_rem: u128,
    den: u128,
    neg: bool,
    rounded_out: i128,
) -> Result<Rational, FaAdapterError> {
    let q_u128 = exact_q_wide
        .to_u128()
        .ok_or(FaAdapterError::Money(MoneyFault::Overflow))?;
    let trunc = signed_magnitude(q_u128, neg)?;
    if exact_rem == 0 {
        if rounded_out != trunc {
            return Err(FaAdapterError::Integrity("fa exact mismatch"));
        }
        return Ok(Rational::ZERO);
    }

    let (res_mag, res_neg) = if rounded_out == trunc {
        (exact_rem, neg)
    } else {
        let away = signed_magnitude(
            q_u128
                .checked_add(1)
                .ok_or(FaAdapterError::Money(MoneyFault::Overflow))?,
            neg,
        )?;
        if rounded_out == away {
            (den - exact_rem, !neg)
        } else {
            return Err(FaAdapterError::Integrity(
                "fa rounded result outside bracketing integers",
            ));
        }
    };

    let factor = gcd(res_mag, den);
    let r_num = signed_magnitude(res_mag / factor, res_neg)?;
    Rational::new(r_num, den / factor).map_err(|_| FaAdapterError::Money(MoneyFault::Overflow))
}

fn signed_magnitude(magnitude: u128, negative: bool) -> Result<i128, FaAdapterError> {
    if negative && magnitude == (1_u128 << 127) {
        return Ok(i128::MIN);
    }
    let value =
        i128::try_from(magnitude).map_err(|_| FaAdapterError::Money(MoneyFault::Overflow))?;
    Ok(if negative { -value } else { value })
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Conservation-preserving largest-remainder allocation via `fa-money-core/alloc` (`BDX-0001`).
///
/// Refuses empty or all-zero weight slices BEFORE calling FA (`ZeroWeights` -> `RC-161`, probe 0).
#[cfg(feature = "fa-money-alloc")]
pub fn allocate(total: BoundAmount, weights: &[u128]) -> Result<Vec<BoundAmount>, FaAdapterError> {
    if weights.is_empty() || weights.iter().all(|&w| w == 0) {
        return Err(FaAdapterError::ZeroWeights);
    }
    let fa_total = Amount::new(UnitId(total.binding.unit()), total.minor);
    FA_ADMISSION_ENVELOPE.require_capability("largest_remainder")?;
    record_allocate_probe();
    let shares =
        fa_money_core::largest_remainder(fa_total, weights).map_err(map_fa_amount_error)?;
    Ok(shares
        .into_iter()
        .map(|s| BoundAmount {
            binding: total.binding,
            minor: s.mantissa,
        })
        .collect())
}

/// Test-only seam allowing `BDX-0001` test 11 (`integrity_surfaces`) to verify that an
/// `AmountError::InvariantViolation` returned from a sibling-library double surfaces as
/// `FaAdapterError::Integrity(..)` -> `RC-543`, never as a value.
pub fn map_sibling_outcome<T>(result: Result<T, AmountError>) -> Result<T, FaAdapterError> {
    result.map_err(map_fa_amount_error)
}
