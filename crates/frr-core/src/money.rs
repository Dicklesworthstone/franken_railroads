//! Exact currency amounts and dated, receipted FX (BD-0012.3).
//!
//! Money is an integer number of minor units. FX quotes are target minor units
//! per source minor unit; its ReportScale therefore has decimal_places = 0.
//! Translation rounds once and preserves the exact target-minor-unit residual.
//! Paymaster owns policy admission. These pure helpers verify supplied selection
//! witnesses; they never infer publication or banking calendars from a date.
//!
//! ```compile_fail,E0369
//! use frr_core::{money::{Currency, Money}, quantity::Kg};
//! let _ = Money::new(100, Currency::Usd) + Kg::new(100);
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::{money::{Currency, Money}, quantity::Kg};
//! let _ = Money::new(100, Currency::Usd).checked_add(Kg::new(100));
//! ```
//!
//! `Money + Kg` fails because `Money` does not implement `Add`; its checked
//! form is the second case, whose compiling control below differs only in the
//! operand's type (stable rustdoc does not check a `compile_fail` error code;
//! BD-0012.3 test 1).
//!
//! ```
//! use frr_core::money::{Currency, Money};
//! let _ = Money::new(100, Currency::Usd).checked_add(Money::new(100, Currency::Usd));
//! ```

use crate::{
    digest::{ContentHash, Digest},
    ids::{ClaimRef, EvidenceCutId},
    quantity::{ConversionLawId, Rational, RationalReceipt, ReportScale, Rounding, Wide},
    time::{CivilDate, UtcMillis},
};
use core::{fmt, num::NonZeroU128};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Currency {
    Usd,
    Cad,
    Mxn,
}

impl Currency {
    pub const fn minor_unit_scale(self) -> u8 {
        2
    }

    pub const fn code(self) -> u8 {
        match self {
            Self::Usd => 0,
            Self::Cad => 1,
            Self::Mxn => 2,
        }
    }

    /// Inverse of [`Currency::code`]; `None` for an unregistered code.
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Usd),
            1 => Some(Self::Cad),
            2 => Some(Self::Mxn),
            _ => None,
        }
    }
}

/// Dated serving-carrier class shared by the Rule Book and Tariff (§22.8).
/// Absence of a classification is distinct from a known non-US carrier.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarrierClass {
    ClassI,
    #[serde(rename = "class_ii")]
    ClassII,
    #[serde(rename = "class_iii")]
    ClassIII,
    NonUs,
}

/// The legal regime a party, rule or border input falls under (§26.3). Its one definition (§35.1).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Jurisdiction {
    Us,
    Ca,
    Mx,
}

impl Jurisdiction {
    pub const fn code(self) -> u8 {
        match self {
            Self::Us => 0,
            Self::Ca => 1,
            Self::Mx => 2,
        }
    }

    /// Inverse of [`Jurisdiction::code`]; `None` for an unregistered code.
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Us),
            1 => Some(Self::Ca),
            2 => Some(Self::Mx),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Money {
    #[serde(with = "signed_decimal")]
    minor: i128,
    currency: Currency,
}

impl Money {
    pub const fn new(minor: i128, currency: Currency) -> Self {
        Self { minor, currency }
    }
    pub const fn minor(self) -> i128 {
        self.minor
    }
    pub const fn currency(self) -> Currency {
        self.currency
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, MoneyFault> {
        #[cfg(not(feature = "mut-mixed-currency-add"))]
        let currency_mismatch = self.currency != rhs.currency;
        #[cfg(feature = "mut-mixed-currency-add")]
        let currency_mismatch = {
            // §39.6 planted potency mutant `mut-mixed-currency-add` (BD-0012.3
            // test 10): drop the currency check in `checked_add`.
            if self.currency != rhs.currency {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-mixed-currency-add ({:?} + {:?})",
                    self.currency, rhs.currency
                );
            }
            false
        };
        if currency_mismatch {
            return Err(MoneyFault::CurrencyMismatch);
        }
        self.minor
            .checked_add(rhs.minor)
            .map(|minor| Self::new(minor, self.currency))
            .ok_or(MoneyFault::Overflow)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, MoneyFault> {
        if self.currency != rhs.currency {
            return Err(MoneyFault::CurrencyMismatch);
        }
        self.minor
            .checked_sub(rhs.minor)
            .map(|minor| Self::new(minor, self.currency))
            .ok_or(MoneyFault::Overflow)
    }

    pub fn checked_neg(self) -> Result<Self, MoneyFault> {
        self.minor
            .checked_neg()
            .map(|minor| Self::new(minor, self.currency))
            .ok_or(MoneyFault::Overflow)
    }

    pub fn checked_mul_integer(self, factor: i128) -> Result<Self, MoneyFault> {
        self.minor
            .checked_mul(factor)
            .map(|minor| Self::new(minor, self.currency))
            .ok_or(MoneyFault::Overflow)
    }

    pub fn to_bytes(self) -> [u8; 17] {
        let mut bytes = [0; 17];
        bytes[0] = self.currency.code();
        bytes[1..].copy_from_slice(&self.minor.to_be_bytes());
        bytes
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoneyFault {
    Overflow,
    CurrencyMismatch,
    RateDirectionMismatch,
    MissingRate,
    RegistryAlias,
    InexactRounding,
}

impl fmt::Display for MoneyFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Overflow => "money arithmetic or its exact residual overflows",
            Self::CurrencyMismatch => "money operands have different currencies",
            Self::RateDirectionMismatch => "the rate does not translate the input currency",
            Self::MissingRate => "no unique eligible rate with the required selection and law",
            Self::RegistryAlias => "money registry, unit, currency or scale bindings differ",
            Self::InexactRounding => {
                "the monetary rounding policy cannot represent the result in integer minor units"
            }
        })
    }
}
impl std::error::Error for MoneyFault {}

/// Opaque table index; the admitted selection binds the meaning of this kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RateKindId(u32);
impl RateKindId {
    pub const fn from_registered(value: u32) -> Self {
        Self(value)
    }
    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum FxRateKind {
    DailyReference,
    PeriodAverage,
    PeriodEnd,
    OtherRegistered(RateKindId),
}

impl FxRateKind {
    fn append_bytes(self, bytes: &mut Vec<u8>) {
        match self {
            Self::DailyReference => bytes.push(0),
            Self::PeriodAverage => bytes.push(1),
            Self::PeriodEnd => bytes.push(2),
            Self::OtherRegistered(kind) => {
                bytes.push(3);
                bytes.extend_from_slice(&kind.get().to_be_bytes());
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "FxRateWire")]
pub struct FxRate {
    from: Currency,
    to: Currency,
    #[serde(with = "unsigned_decimal")]
    numerator: u128,
    #[serde(with = "nonzero_decimal")]
    denominator: NonZeroU128,
    observation_date: CivilDate,
    rate_kind: FxRateKind,
    evidence: ClaimRef,
    conversion_law: ConversionLawId,
    selection: Digest,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FxRateWire {
    from: Currency,
    to: Currency,
    #[serde(with = "unsigned_decimal")]
    numerator: u128,
    #[serde(with = "unsigned_decimal")]
    denominator: u128,
    observation_date: CivilDate,
    rate_kind: FxRateKind,
    evidence: ClaimRef,
    conversion_law: ConversionLawId,
    selection: Digest,
}

impl TryFrom<FxRateWire> for FxRate {
    type Error = MoneyFault;
    fn try_from(v: FxRateWire) -> Result<Self, Self::Error> {
        Self::new(
            v.from,
            v.to,
            v.numerator,
            v.denominator,
            v.observation_date,
            v.rate_kind,
            v.evidence,
            v.conversion_law,
            v.selection,
        )
    }
}

impl FxRate {
    /// Construct a quote whose supplied selection address is checked by the
    /// caller before arithmetic. Use FxRateRecord for a retained, checked
    /// selection witness. Zero quotes require purpose-specific semantics and
    /// are not admitted by this reference implementation.
    #[expect(
        clippy::too_many_arguments,
        reason = "a quote is built from nine independently checked inputs; a builder would hide which are required"
    )]
    pub fn new(
        from: Currency,
        to: Currency,
        numerator: u128,
        denominator: u128,
        observation_date: CivilDate,
        rate_kind: FxRateKind,
        evidence: ClaimRef,
        conversion_law: ConversionLawId,
        selection: Digest,
    ) -> Result<Self, MoneyFault> {
        if numerator == 0 || denominator == 0 {
            return Err(MoneyFault::MissingRate);
        }
        let factor = gcd(numerator, denominator);
        Ok(Self {
            from,
            to,
            numerator: numerator / factor,
            denominator: NonZeroU128::new(denominator / factor).expect("positive denominator"),
            observation_date,
            rate_kind,
            evidence,
            conversion_law,
            selection,
        })
    }

    pub const fn from(self) -> Currency {
        self.from
    }
    pub const fn to(self) -> Currency {
        self.to
    }
    pub const fn numerator(self) -> u128 {
        self.numerator
    }
    pub const fn denominator(self) -> NonZeroU128 {
        self.denominator
    }
    pub const fn observation_date(self) -> CivilDate {
        self.observation_date
    }
    pub const fn rate_kind(self) -> FxRateKind {
        self.rate_kind
    }
    pub const fn evidence(self) -> ClaimRef {
        self.evidence
    }
    pub const fn conversion_law(self) -> ConversionLawId {
        self.conversion_law
    }
    pub const fn selection(self) -> Digest {
        self.selection
    }

    /// Fixed-width, domain-separated canonical form. Every selection-sensitive
    /// field participates; equivalent reduced rational quotes have one address.
    pub fn canonical_bytes(self) -> Vec<u8> {
        let mut bytes = b"frr:fx-rate:v1\0".to_vec();
        bytes.extend_from_slice(&[self.from.code(), self.to.code()]);
        bytes.extend_from_slice(&self.numerator.to_be_bytes());
        bytes.extend_from_slice(&self.denominator.get().to_be_bytes());
        append_date(&mut bytes, self.observation_date);
        self.rate_kind.append_bytes(&mut bytes);
        bytes.extend_from_slice(&self.evidence.digest().to_bytes());
        bytes.extend_from_slice(&self.conversion_law.get().to_be_bytes());
        bytes.extend_from_slice(&self.selection.to_bytes());
        bytes
    }

    pub fn digest(self) -> Digest {
        Digest::hash(&self.canonical_bytes())
    }
}

pub trait MonetaryArithmetic {
    fn checked_add(&self, lhs: Money, rhs: Money) -> Result<Money, MoneyFault>;
    fn translate(
        &self,
        amount: Money,
        rate: &FxRate,
        policy: ReportScale,
    ) -> Result<(Money, FxReceipt), MoneyFault>;
}

/// Pure in-repo reference arithmetic; no source lookup, clock or registry I/O.
#[derive(Clone, Copy, Debug, Default)]
pub struct ExactMonetaryArithmetic;

impl MonetaryArithmetic for ExactMonetaryArithmetic {
    fn checked_add(&self, lhs: Money, rhs: Money) -> Result<Money, MoneyFault> {
        lhs.checked_add(rhs)
    }

    fn translate(
        &self,
        amount: Money,
        rate: &FxRate,
        policy: ReportScale,
    ) -> Result<(Money, FxReceipt), MoneyFault> {
        if amount.currency != rate.from {
            return Err(MoneyFault::RateDirectionMismatch);
        }
        if policy.law() != rate.conversion_law {
            return Err(MoneyFault::MissingRate);
        }
        // The reported unit is the target minor unit, not the major currency.
        if policy.decimal_places() != 0 {
            return Err(MoneyFault::InexactRounding);
        }
        // Both operands fit their declared wire types, but their exact product
        // can need 256 bits even when the final money and residual both fit.
        // Divide before narrowing; pre-cancellation alone does not handle
        // coprime near-unit quotes at the u128 boundary.
        let numerator = Wide::product(amount.minor.unsigned_abs(), rate.numerator);
        let (minor, residual) = round_fraction(
            numerator,
            rate.denominator.get(),
            amount.minor < 0,
            policy.rounding(),
        )?;
        let output = Money::new(minor, rate.to);
        Ok((
            output,
            FxReceipt {
                rate: rate.digest(),
                input: amount,
                output,
                residual: RationalReceipt::new(residual, policy.law()),
                policy,
            },
        ))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxReceipt {
    rate: Digest,
    input: Money,
    output: Money,
    #[serde(with = "residual_wire")]
    residual: RationalReceipt,
    policy: ReportScale,
}

impl FxReceipt {
    pub const fn rate(self) -> Digest {
        self.rate
    }
    pub const fn input(self) -> Money {
        self.input
    }
    pub const fn output(self) -> Money {
        self.output
    }
    pub const fn residual(self) -> RationalReceipt {
        self.residual
    }
    pub const fn policy(self) -> ReportScale {
        self.policy
    }

    /// Loaded receipt fields are evidence to check, not self-authenticating
    /// authority. Recompute every field against the addressed rate.
    pub fn verify(self, rate: &FxRate) -> Result<(), FxVerificationFault> {
        if self.rate != rate.digest() {
            return Err(FxVerificationFault::WrongRate);
        }
        let (_, expected) = ExactMonetaryArithmetic
            .translate(self.input, rate, self.policy)
            .map_err(FxVerificationFault::Arithmetic)?;
        if self != expected {
            return Err(FxVerificationFault::InconsistentReceipt);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FxVerificationFault {
    WrongRate,
    InconsistentReceipt,
    Arithmetic(MoneyFault),
}

impl fmt::Display for FxVerificationFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongRate => f.write_str("FX receipt names a different rate"),
            Self::InconsistentReceipt => {
                f.write_str("FX receipt does not replay from its input and policy")
            }
            Self::Arithmetic(error) => fmt::Display::fmt(error, f),
        }
    }
}
impl std::error::Error for FxVerificationFault {}

/// Unit indices are registry-local. The registered scale travels with the
/// binding, and adapters take it from here instead of another caller argument.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "MoneyRegistryBindingWire")]
pub struct MoneyRegistryBinding {
    registry: ContentHash,
    unit: u32,
    currency: Currency,
    scale: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MoneyRegistryBindingWire {
    registry: ContentHash,
    unit: u32,
    currency: Currency,
    scale: u8,
}
impl TryFrom<MoneyRegistryBindingWire> for MoneyRegistryBinding {
    type Error = MoneyFault;
    fn try_from(v: MoneyRegistryBindingWire) -> Result<Self, Self::Error> {
        Self::from_registered(v.registry, v.unit, v.currency, v.scale)
    }
}
impl MoneyRegistryBinding {
    pub fn from_registered(
        registry: ContentHash,
        unit: u32,
        currency: Currency,
        scale: u8,
    ) -> Result<Self, MoneyFault> {
        if scale > 38 {
            return Err(MoneyFault::Overflow);
        }
        Ok(Self {
            registry,
            unit,
            currency,
            scale,
        })
    }
    pub const fn registry(self) -> ContentHash {
        self.registry
    }
    pub const fn unit(self) -> u32 {
        self.unit
    }
    pub const fn currency(self) -> Currency {
        self.currency
    }
    pub const fn scale(self) -> u8 {
        self.scale
    }

    pub fn require_same(self, other: Self) -> Result<(), MoneyFault> {
        if self == other {
            Ok(())
        } else {
            Err(MoneyFault::RegistryAlias)
        }
    }
}

/// A pure statement of an already admitted selection. The owner supplies the
/// policy address, source identities, half-open applicability window, and
/// independent publication/availability evidence. It is not a source fetch or
/// an implementation of a legal payment convention.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxSelectionWitness {
    pub purpose: Digest,
    /// The resolved, principal-specific eligible evidence cut. Equal wall-clock
    /// cutoffs do not imply equal delivered or authorized source versions.
    pub principal_cut: EvidenceCutId,
    pub source_series: String,
    pub source_field: String,
    pub source_release: Digest,
    pub admission: Digest,
    pub observation_date: CivilDate,
    pub applies_from: CivilDate,
    pub applies_until: CivilDate,
    pub published_at: UtcMillis,
    pub available_at: UtcMillis,
    pub information_cut: UtcMillis,
    pub source_scale: u8,
    pub target_scale: u8,
}

impl FxSelectionWitness {
    pub fn validate(&self) -> Result<(), MoneyFault> {
        let clean_name = |name: &str| {
            !name.is_empty() && name.trim() == name && !name.chars().any(char::is_control)
        };
        let observed_after_cut = self
            .observation_date
            .start_of_day()
            .map_err(|_| MoneyFault::MissingRate)?
            > self.information_cut;
        let late_for_cut = self.published_at > self.information_cut
            || self.available_at > self.information_cut
            || observed_after_cut;
        #[cfg(not(feature = "mut-stale-rate"))]
        let reject_late = late_for_cut;
        #[cfg(feature = "mut-stale-rate")]
        let reject_late = {
            // §39.6 planted potency mutant `mut-stale-rate` (BD-0012.3 test 10):
            // accept a rate whose publication, delivery or observation date is after the cut.
            if late_for_cut {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-stale-rate (accepting late witness obs={:?} pub={} avail={} cut={})",
                    self.observation_date,
                    self.published_at.get(),
                    self.available_at.get(),
                    self.information_cut.get()
                );
            }
            false
        };
        if !clean_name(&self.source_series)
            || !clean_name(&self.source_field)
            || self.applies_from >= self.applies_until
            || reject_late
            || self.source_scale > 38
            || self.target_scale > 38
        {
            return Err(MoneyFault::MissingRate);
        }
        Ok(())
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut bytes = b"frr:fx-selection:v2\0".to_vec();
        bytes.extend_from_slice(&self.purpose.to_bytes());
        bytes.extend_from_slice(&self.principal_cut.digest().to_bytes());
        append_text(&mut bytes, &self.source_series);
        append_text(&mut bytes, &self.source_field);
        bytes.extend_from_slice(&self.source_release.to_bytes());
        bytes.extend_from_slice(&self.admission.to_bytes());
        append_date(&mut bytes, self.observation_date);
        append_date(&mut bytes, self.applies_from);
        append_date(&mut bytes, self.applies_until);
        bytes.extend_from_slice(&self.published_at.get().to_be_bytes());
        bytes.extend_from_slice(&self.available_at.get().to_be_bytes());
        bytes.extend_from_slice(&self.information_cut.get().to_be_bytes());
        bytes.extend_from_slice(&[self.source_scale, self.target_scale]);
        bytes
    }

    pub fn digest(&self) -> Digest {
        Digest::hash(&self.canonical_bytes())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "FxRateRecordWire")]
pub struct FxRateRecord {
    rate: FxRate,
    witness: FxSelectionWitness,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FxRateRecordWire {
    rate: FxRate,
    witness: FxSelectionWitness,
}
impl TryFrom<FxRateRecordWire> for FxRateRecord {
    type Error = MoneyFault;
    fn try_from(v: FxRateRecordWire) -> Result<Self, Self::Error> {
        Self::new(v.rate, v.witness)
    }
}
impl FxRateRecord {
    pub fn new(rate: FxRate, witness: FxSelectionWitness) -> Result<Self, MoneyFault> {
        witness.validate()?;
        if rate.selection != witness.digest()
            || rate.observation_date != witness.observation_date
            || witness.source_scale != rate.from.minor_unit_scale()
            || witness.target_scale != rate.to.minor_unit_scale()
        {
            return Err(MoneyFault::MissingRate);
        }
        Ok(Self { rate, witness })
    }
    pub const fn rate(&self) -> &FxRate {
        &self.rate
    }
    pub fn witness(&self) -> &FxSelectionWitness {
        &self.witness
    }
}

/// The caller's registered policy chooses these exact identities. In particular,
/// a requested source field is never replaced by another field from its table.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FxSelectionRequest {
    pub from: Currency,
    pub to: Currency,
    pub observation_date: CivilDate,
    pub applies_on: CivilDate,
    pub rate_kind: FxRateKind,
    pub purpose: Digest,
    pub principal_cut: EvidenceCutId,
    pub source_series: String,
    pub source_field: String,
    pub information_cut: UtcMillis,
}

pub fn select_rate<'a>(
    candidates: &'a [FxRateRecord],
    request: &FxSelectionRequest,
) -> Result<&'a FxRate, MoneyFault> {
    let mut selected: Option<&FxRate> = None;
    for candidate in candidates {
        let rate = &candidate.rate;
        let witness = &candidate.witness;
        if rate.from != request.from
            || rate.to != request.to
            || rate.observation_date != request.observation_date
            || rate.rate_kind != request.rate_kind
            || witness.purpose != request.purpose
            || witness.principal_cut != request.principal_cut
            || witness.source_series != request.source_series
            || witness.source_field != request.source_field
            || witness.information_cut != request.information_cut
            || request.applies_on < witness.applies_from
            || request.applies_on >= witness.applies_until
        {
            continue;
        }
        if selected.is_some_and(|previous| previous != rate) {
            // No first-row or iteration-order fallback for conflicting releases.
            return Err(MoneyFault::MissingRate);
        }
        selected = Some(rate);
    }
    #[cfg(feature = "mut-stale-rate")]
    let selected = selected.or_else(|| {
        // §39.6 planted potency mutant `mut-stale-rate` (BD-0012.3 test 10):
        // carry forward a prior banking day's matching candidate when the requested day is absent.
        let prior = candidates
            .iter()
            .filter(|c| {
                let r = &c.rate;
                let w = &c.witness;
                r.from == request.from
                    && r.to == request.to
                    && r.observation_date < request.observation_date
                    && r.rate_kind == request.rate_kind
                    && w.purpose == request.purpose
                    && w.principal_cut == request.principal_cut
                    && w.source_series == request.source_series
                    && w.source_field == request.source_field
                    && w.information_cut == request.information_cut
                    && request.applies_on >= w.applies_from
                    && request.applies_on < w.applies_until
            })
            .max_by_key(|c| c.rate.observation_date)
            .map(|c| &c.rate);
        if let Some(r) = prior {
            eprintln!(
                "MUTANT_ACTIVATED: mut-stale-rate (select_rate carried forward obs={:?} for req={:?})",
                r.observation_date, request.observation_date
            );
        }
        prior
    });
    selected.ok_or(MoneyFault::MissingRate)
}

/// Exact-day lookup for a sealed world's admitted FxPathCard. No missing day is
/// replaced by a previous day's quote. Admission of the world card remains with
/// its owner, and the returned rate still binds that card's selection witness.
pub fn daily_rate(
    rates: &[FxRate],
    day: CivilDate,
    from: Currency,
    to: Currency,
) -> Result<&FxRate, MoneyFault> {
    let mut selected: Option<&FxRate> = None;
    for rate in rates {
        if rate.observation_date != day
            || rate.from != from
            || rate.to != to
            || rate.rate_kind != FxRateKind::DailyReference
        {
            continue;
        }
        if selected.is_some_and(|previous| previous != rate) {
            return Err(MoneyFault::MissingRate);
        }
        selected = Some(rate);
    }
    #[cfg(feature = "mut-stale-rate")]
    let selected = selected.or_else(|| {
        // §39.6 planted potency mutant `mut-stale-rate` (BD-0012.3 test 10):
        // silently borrow the prior day's quote in a sealed world when `day` is missing.
        let prior = rates
            .iter()
            .filter(|r| {
                r.observation_date < day
                    && r.from == from
                    && r.to == to
                    && r.rate_kind == FxRateKind::DailyReference
            })
            .max_by_key(|r| r.observation_date);
        if let Some(r) = prior {
            eprintln!(
                "MUTANT_ACTIVATED: mut-stale-rate (daily_rate carried forward obs={:?} for day={:?})",
                r.observation_date, day
            );
        }
        prior
    });
    selected.ok_or(MoneyFault::MissingRate)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum FxLegDirection {
    Forward,
    Inverse,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrossRateLeg {
    pub record: FxRateRecord,
    pub direction: FxLegDirection,
}

/// Exact composition with the original, ordered legs retained. Composition
/// multiplies rationals; only translate rounds the final target amount.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CrossRate {
    rate: FxRate,
    legs: Vec<CrossRateLeg>,
    information_cut: UtcMillis,
}

impl CrossRate {
    pub fn compose(
        legs: Vec<CrossRateLeg>,
        information_cut: UtcMillis,
        evidence: ClaimRef,
        conversion_law: ConversionLawId,
    ) -> Result<Self, MoneyFault> {
        let first = legs.first().ok_or(MoneyFault::MissingRate)?;
        let observation_date = first.record.rate.observation_date;
        let rate_kind = first.record.rate.rate_kind;
        let purpose = first.record.witness.purpose;
        let principal_cut = first.record.witness.principal_cut;
        let (from, _, _, _) = leg_quote(first);
        let mut current = from;
        let (mut numerator, mut denominator) = (1_u128, 1_u128);
        let mut applies_from = first.record.witness.applies_from;
        let mut applies_until = first.record.witness.applies_until;
        let mut selection = b"frr:fx-cross-selection:v2\0".to_vec();
        selection.extend_from_slice(&information_cut.get().to_be_bytes());
        selection.extend_from_slice(&(legs.len() as u64).to_be_bytes());
        for leg in &legs {
            let rate = &leg.record.rate;
            let witness = &leg.record.witness;
            witness.validate()?;
            if witness.information_cut != information_cut
                || rate.observation_date != observation_date
                || rate.rate_kind != rate_kind
                || witness.purpose != purpose
                || witness.principal_cut != principal_cut
            {
                return Err(MoneyFault::MissingRate);
            }
            applies_from = applies_from.max(witness.applies_from);
            applies_until = applies_until.min(witness.applies_until);
            let (leg_from, leg_to, leg_num, leg_den) = leg_quote(leg);
            if leg_from != current {
                return Err(MoneyFault::RateDirectionMismatch);
            }
            (numerator, denominator) = multiply_ratio(numerator, denominator, leg_num, leg_den)?;
            current = leg_to;
            selection.extend_from_slice(&rate.digest().to_bytes());
            // Includes each leg's admission, publication, availability and cut.
            selection.extend_from_slice(&witness.digest().to_bytes());
            selection.push(match leg.direction {
                FxLegDirection::Forward => 0,
                FxLegDirection::Inverse => 1,
            });
        }
        if applies_from >= applies_until {
            return Err(MoneyFault::MissingRate);
        }
        let rate = FxRate::new(
            from,
            current,
            numerator,
            denominator,
            observation_date,
            rate_kind,
            evidence,
            conversion_law,
            Digest::hash(&selection),
        )?;
        Ok(Self {
            rate,
            legs,
            information_cut,
        })
    }

    pub const fn rate(&self) -> &FxRate {
        &self.rate
    }
    pub fn legs(&self) -> &[CrossRateLeg] {
        &self.legs
    }
    pub const fn information_cut(&self) -> UtcMillis {
        self.information_cut
    }

    pub fn translate(
        &self,
        amount: Money,
        policy: ReportScale,
    ) -> Result<(Money, FxReceipt), MoneyFault> {
        ExactMonetaryArithmetic.translate(amount, &self.rate, policy)
    }
}

fn leg_quote(leg: &CrossRateLeg) -> (Currency, Currency, u128, u128) {
    let r = &leg.record.rate;
    match leg.direction {
        FxLegDirection::Forward => (r.from, r.to, r.numerator, r.denominator.get()),
        FxLegDirection::Inverse => (r.to, r.from, r.denominator.get(), r.numerator),
    }
}

fn multiply_ratio(an: u128, ad: u128, bn: u128, bd: u128) -> Result<(u128, u128), MoneyFault> {
    let left = gcd(an, bd);
    let right = gcd(bn, ad);
    let num = (an / left)
        .checked_mul(bn / right)
        .ok_or(MoneyFault::Overflow)?;
    let den = (ad / right)
        .checked_mul(bd / left)
        .ok_or(MoneyFault::Overflow)?;
    Ok((num, den))
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn signed_magnitude(magnitude: u128, negative: bool) -> Result<i128, MoneyFault> {
    if negative && magnitude == (1_u128 << 127) {
        return Ok(i128::MIN);
    }
    let value = i128::try_from(magnitude).map_err(|_| MoneyFault::Overflow)?;
    Ok(if negative { -value } else { value })
}

fn round_fraction(
    numerator: Wide,
    denominator: u128,
    negative: bool,
    rounding: Rounding,
) -> Result<(i128, Rational), MoneyFault> {
    let (quotient, remainder) = numerator.div_rem(denominator);
    let quotient = quotient.to_u128().ok_or(MoneyFault::Overflow)?;
    let increment = match rounding {
        Rounding::ExactRequired if remainder != 0 => return Err(MoneyFault::InexactRounding),
        Rounding::ExactRequired | Rounding::TowardZero => false,
        Rounding::Floor => negative && remainder != 0,
        Rounding::Ceiling => !negative && remainder != 0,
        Rounding::HalfEven => match remainder.cmp(&(denominator - remainder)) {
            core::cmp::Ordering::Greater => true,
            core::cmp::Ordering::Equal => quotient % 2 != 0,
            core::cmp::Ordering::Less => false,
        },
    };
    let rounded = signed_magnitude(
        quotient
            .checked_add(u128::from(increment))
            .ok_or(MoneyFault::Overflow)?,
        negative,
    )?;
    let residual_magnitude = if increment {
        denominator - remainder
    } else {
        remainder
    };
    let residual_negative = negative ^ increment;
    let factor = gcd(residual_magnitude, denominator);
    let residual = Rational::new(
        signed_magnitude(residual_magnitude / factor, residual_negative)?,
        denominator / factor,
    )
    .map_err(|_| MoneyFault::Overflow)?;
    Ok((rounded, residual))
}

fn append_date(bytes: &mut Vec<u8>, date: CivilDate) {
    bytes.extend_from_slice(&date.year().to_be_bytes());
    bytes.extend_from_slice(&[date.month(), date.day()]);
}
fn append_text(bytes: &mut Vec<u8>, text: &str) {
    bytes.extend_from_slice(&(text.len() as u64).to_be_bytes());
    bytes.extend_from_slice(text.as_bytes());
}

fn canonical_unsigned(text: &str) -> bool {
    text == "0"
        || (!text.is_empty()
            && !text.starts_with('0')
            && text.bytes().all(|byte| byte.is_ascii_digit()))
}

mod signed_decimal {
    use serde::{Deserialize, Deserializer, Serializer, de};
    pub fn serialize<S: Serializer>(value: &i128, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            serializer.collect_str(value)
        } else {
            serializer.serialize_i128(*value)
        }
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i128, D::Error> {
        if !deserializer.is_human_readable() {
            return i128::deserialize(deserializer);
        }
        let text = String::deserialize(deserializer)?;
        let canonical = if let Some(magnitude) = text.strip_prefix('-') {
            magnitude != "0" && super::canonical_unsigned(magnitude)
        } else {
            super::canonical_unsigned(&text)
        };
        if !canonical {
            return Err(de::Error::custom(
                "money requires a canonical decimal string",
            ));
        }
        text.parse().map_err(de::Error::custom)
    }
}
mod unsigned_decimal {
    use serde::{Deserialize, Deserializer, Serializer, de};
    pub fn serialize<S: Serializer>(value: &u128, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            serializer.collect_str(value)
        } else {
            serializer.serialize_u128(*value)
        }
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u128, D::Error> {
        if !deserializer.is_human_readable() {
            return u128::deserialize(deserializer);
        }
        let text = String::deserialize(deserializer)?;
        if !super::canonical_unsigned(&text) {
            return Err(de::Error::custom(
                "FX quote requires a canonical unsigned decimal string",
            ));
        }
        text.parse().map_err(de::Error::custom)
    }
}
mod nonzero_decimal {
    use core::num::NonZeroU128;
    use serde::Serializer;
    pub fn serialize<S: Serializer>(value: &NonZeroU128, serializer: S) -> Result<S::Ok, S::Error> {
        super::unsigned_decimal::serialize(&value.get(), serializer)
    }
}

// Residual integers need the same exact text boundary as monetary amounts.
// Keep the shared RationalReceipt type, adapting only this receipt's wire form.
mod residual_wire {
    use super::{ConversionLawId, Rational, RationalReceipt};
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

    #[derive(Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Wire {
        #[serde(with = "super::signed_decimal")]
        numerator: i128,
        #[serde(with = "super::unsigned_decimal")]
        denominator: u128,
        law: ConversionLawId,
    }

    pub fn serialize<S: Serializer>(
        value: &RationalReceipt,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let rational = value.value();
        Wire {
            numerator: rational.num,
            denominator: rational.den.get(),
            law: value.law(),
        }
        .serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<RationalReceipt, D::Error> {
        let wire = Wire::deserialize(deserializer)?;
        let rational =
            Rational::new(wire.numerator, wire.denominator).map_err(de::Error::custom)?;
        Ok(RationalReceipt::new(rational, wire.law))
    }
}
