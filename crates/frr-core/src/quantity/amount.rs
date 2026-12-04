//! `AmountResult<T>`, `PairingWitness` and the paired-difference rules
//! (BD-0344; plan §32.2, PO-DET-8, DR suite case 13).
//!
//! An amount that only bounds support carries that fact in its type. Every
//! difference or sum follows the §32.2 rules:
//!
//! - `a − b` is a `Point` only when both operands are `Point`s under one
//!   [`PairingWitness`]; its bounds then come from the paired draws
//!   ([`AmountResult::paired_difference`]), never from marginal bounds;
//! - two deterministic enclosures give `Bounded { a.lo − b.hi, a.hi − b.lo }`,
//!   and a `Point` without bounds counts as `[value, value]` only under a
//!   shared witness;
//! - any `Bounded` operand yields at best `Bounded`; **no midpoint is ever
//!   taken**;
//! - any `Unresolved` operand yields `Unresolved`, keeping only proved bounds;
//! - unpaired points with no enclosure yield `Unresolved { Unpaired }`;
//! - every operation is checked, and overflow yields `Unresolved { Overflow }`.
//!
//! `bounds`, `lo` and `hi` are deterministic enclosures (Gauge's
//! `GuaranteeKind::DeterministicEnclosure`, which stays in `frr-claim`) unless
//! the producing receipt states another guarantee kind. A statistical interval
//! travels beside the result as a Gauge `ConfidenceRegion`, never in `bounds`.

use super::{CarHours, QuantityFault, Rational};
use crate::digest::ContentHash;
use crate::money::{Money, MoneyFault};
use crate::refusal::RefusalCode;
use core::cmp::Ordering;
use core::fmt;

/// A computed amount and the strength of its support [§32.2, verbatim].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmountResult<T> {
    /// An identified value; `bounds` encloses it when present.
    Point { value: T, bounds: Option<(T, T)> },
    /// Only the enclosure is supported; there is no point.
    Bounded { lo: T, hi: T },
    /// Not resolved; partial bounds only if proved.
    Unresolved {
        bounds: Option<(T, T)>,
        reason: UnresolvedReason,
    },
}

/// Why an [`AmountResult`] is `Unresolved` [§32.2, verbatim].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnresolvedReason {
    /// A difference was requested of operands with no common pairing witness.
    Unpaired,
    /// The request lies outside the admitted support or sensitivity domain.
    OutsideSupport,
    /// A checked operation overflowed (`MoneyFault::Overflow`, §32.3).
    Overflow,
    /// A required input was refused or unavailable (§32.6).
    MissingEvidence(RefusalCode),
}

/// The common pairing of two arms: one scenario set, keyed draws and support
/// [§32.2, verbatim].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PairingWitness {
    pub scenario_set: ContentHash,
    pub draws: ContentHash,
    pub support: ContentHash,
}

/// A refused [`AmountResult`] construction or operation. Overflow is not a
/// fault: it is the result `Unresolved { reason: Overflow }`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AmountFault {
    /// `lo > hi`.
    Inverted,
    /// A `Point` value outside its own `bounds`.
    OutsideEnclosure,
    /// The operands cannot be combined (`Money` in two currencies).
    Incommensurable,
    /// A paired difference needs at least one paired draw.
    NoPairedDraws,
}

impl fmt::Display for AmountFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Inverted => "enclosure has lo > hi",
            Self::OutsideEnclosure => "point value lies outside its bounds",
            Self::Incommensurable => "operands are not commensurable",
            Self::NoPairedDraws => "paired difference needs at least one paired draw",
        })
    }
}

impl std::error::Error for AmountFault {}

/// An established sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sign {
    Positive,
    Negative,
    Zero,
}

/// The answer to a sign query: established, or not supported by the evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SignQuery {
    Established(Sign),
    Unresolved,
}

/// An operation fault inside the amount algebra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmountOpFault {
    Overflow,
    Incommensurable,
}

/// A checked quantity of §32.2, or `Money`, usable as the `T` of
/// [`AmountResult<T>`].
pub trait AmountValue: Copy + fmt::Debug {
    fn amount_add(self, rhs: Self) -> Result<Self, AmountOpFault>;
    fn amount_sub(self, rhs: Self) -> Result<Self, AmountOpFault>;
    fn amount_cmp(self, rhs: Self) -> Result<Ordering, AmountOpFault>;
    fn amount_sign(self) -> Sign;
    /// Only the planted DR case 13 mutant takes a midpoint.
    #[cfg(feature = "mut-dr-13-midpoint")]
    fn amount_midpoint(lo: Self, hi: Self) -> Self;
}

fn sign_of(v: i128) -> Sign {
    match v.cmp(&0) {
        Ordering::Greater => Sign::Positive,
        Ordering::Less => Sign::Negative,
        Ordering::Equal => Sign::Zero,
    }
}

fn money_op(r: Result<Money, MoneyFault>) -> Result<Money, AmountOpFault> {
    r.map_err(|e| match e {
        MoneyFault::CurrencyMismatch => AmountOpFault::Incommensurable,
        _ => AmountOpFault::Overflow,
    })
}

impl AmountValue for Money {
    fn amount_add(self, rhs: Self) -> Result<Self, AmountOpFault> {
        money_op(self.checked_add(rhs))
    }
    fn amount_sub(self, rhs: Self) -> Result<Self, AmountOpFault> {
        money_op(self.checked_sub(rhs))
    }
    fn amount_cmp(self, rhs: Self) -> Result<Ordering, AmountOpFault> {
        if self.currency() == rhs.currency() {
            Ok(self.minor().cmp(&rhs.minor()))
        } else {
            Err(AmountOpFault::Incommensurable)
        }
    }
    fn amount_sign(self) -> Sign {
        sign_of(self.minor())
    }
    #[cfg(feature = "mut-dr-13-midpoint")]
    fn amount_midpoint(lo: Self, hi: Self) -> Self {
        Money::new(lo.minor() / 2 + hi.minor() / 2, lo.currency())
    }
}

fn rational_op(r: Result<Rational, QuantityFault>) -> Result<Rational, AmountOpFault> {
    r.map_err(|_| AmountOpFault::Overflow)
}

impl AmountValue for Rational {
    fn amount_add(self, rhs: Self) -> Result<Self, AmountOpFault> {
        rational_op(self.checked_add(rhs))
    }
    fn amount_sub(self, rhs: Self) -> Result<Self, AmountOpFault> {
        rational_op(self.checked_sub(rhs))
    }
    fn amount_cmp(self, rhs: Self) -> Result<Ordering, AmountOpFault> {
        self.checked_cmp(rhs).map_err(|_| AmountOpFault::Overflow)
    }
    fn amount_sign(self) -> Sign {
        sign_of(self.num)
    }
    #[cfg(feature = "mut-dr-13-midpoint")]
    fn amount_midpoint(lo: Self, hi: Self) -> Self {
        let half = Rational::new(1, 2).expect("1/2");
        lo.checked_add(hi)
            .and_then(|s| s.checked_mul(half))
            .unwrap_or(lo)
    }
}

impl AmountValue for CarHours {
    fn amount_add(self, rhs: Self) -> Result<Self, AmountOpFault> {
        self.get()
            .checked_add(rhs.get())
            .map(CarHours::new)
            .ok_or(AmountOpFault::Overflow)
    }
    fn amount_sub(self, rhs: Self) -> Result<Self, AmountOpFault> {
        self.get()
            .checked_sub(rhs.get())
            .map(CarHours::new)
            .ok_or(AmountOpFault::Overflow)
    }
    fn amount_cmp(self, rhs: Self) -> Result<Ordering, AmountOpFault> {
        Ok(self.get().cmp(&rhs.get()))
    }
    fn amount_sign(self) -> Sign {
        sign_of(self.get())
    }
    #[cfg(feature = "mut-dr-13-midpoint")]
    fn amount_midpoint(lo: Self, hi: Self) -> Self {
        CarHours::new(lo.get() / 2 + hi.get() / 2)
    }
}

fn check_enclosure<T: AmountValue>(lo: T, hi: T) -> Result<(), AmountFault> {
    match lo.amount_cmp(hi) {
        Ok(Ordering::Greater) => Err(AmountFault::Inverted),
        Ok(_) => Ok(()),
        Err(_) => Err(AmountFault::Incommensurable),
    }
}

/// How one binary operation combines bounds.
#[derive(Clone, Copy)]
enum Op {
    Sub,
    Add,
}

impl<T: AmountValue> AmountResult<T> {
    /// A checked `Point`: `lo ≤ value ≤ hi` when bounds are present.
    pub fn point(value: T, bounds: Option<(T, T)>) -> Result<Self, AmountFault> {
        let r = Self::Point { value, bounds };
        r.validate()?;
        Ok(r)
    }

    /// A checked `Bounded`: `lo ≤ hi`.
    pub fn bounded(lo: T, hi: T) -> Result<Self, AmountFault> {
        let r = Self::Bounded { lo, hi };
        r.validate()?;
        Ok(r)
    }

    /// A checked `Unresolved`: partial bounds, when present, satisfy `lo ≤ hi`.
    pub fn unresolved(
        bounds: Option<(T, T)>,
        reason: UnresolvedReason,
    ) -> Result<Self, AmountFault> {
        let r = Self::Unresolved { bounds, reason };
        r.validate()?;
        Ok(r)
    }

    /// Re-checks the constructor invariants (the variants' fields are public).
    pub fn validate(&self) -> Result<(), AmountFault> {
        match *self {
            Self::Point { value, bounds } => {
                if let Some((lo, hi)) = bounds {
                    check_enclosure(lo, hi)?;
                    check_enclosure(lo, value).map_err(|e| match e {
                        AmountFault::Inverted => AmountFault::OutsideEnclosure,
                        e => e,
                    })?;
                    check_enclosure(value, hi).map_err(|e| match e {
                        AmountFault::Inverted => AmountFault::OutsideEnclosure,
                        e => e,
                    })?;
                }
                Ok(())
            }
            Self::Bounded { lo, hi } => check_enclosure(lo, hi),
            Self::Unresolved { bounds, .. } => {
                bounds.map_or(Ok(()), |(lo, hi)| check_enclosure(lo, hi))
            }
        }
    }

    /// The sign the evidence supports. A `Point` has its value's sign; an
    /// enclosure has a sign only when it does not touch or cross zero
    /// (`[0, 0]` is `Zero`); an `Unresolved` amount answers `Unresolved`.
    pub fn sign(&self) -> SignQuery {
        match *self {
            Self::Point { value, .. } => SignQuery::Established(value.amount_sign()),
            Self::Bounded { lo, hi } => match (lo.amount_sign(), hi.amount_sign()) {
                (Sign::Positive, _) => SignQuery::Established(Sign::Positive),
                (_, Sign::Negative) => SignQuery::Established(Sign::Negative),
                (Sign::Zero, Sign::Zero) => SignQuery::Established(Sign::Zero),
                _ => SignQuery::Unresolved,
            },
            Self::Unresolved { .. } => SignQuery::Unresolved,
        }
    }

    /// `a − b` under the §32.2 rules. `witness` is the caller's statement that
    /// both operands share one pairing; without it no point result exists.
    pub fn sub(a: &Self, b: &Self, witness: Option<&PairingWitness>) -> Result<Self, AmountFault> {
        Self::combine(a, b, witness, Op::Sub)
    }

    /// `a + b` under the same rules (`lo_a + lo_b`, `hi_a + hi_b`).
    pub fn add(a: &Self, b: &Self, witness: Option<&PairingWitness>) -> Result<Self, AmountFault> {
        Self::combine(a, b, witness, Op::Add)
    }

    /// The paired difference of two `Point` arms under one witness: the value
    /// is `a.value − b.value` and the bounds are the deterministic enclosure
    /// `[min, max]` of the per-draw differences `a_i − b_i` over the witness's
    /// keyed draws, never the marginal bounds. Non-`Point` arms fall back to
    /// [`AmountResult::sub`].
    pub fn paired_difference(
        a: &Self,
        b: &Self,
        _witness: &PairingWitness,
        draws: &[(T, T)],
    ) -> Result<Self, AmountFault> {
        a.validate()?;
        b.validate()?;
        let (Self::Point { value: va, .. }, Self::Point { value: vb, .. }) = (*a, *b) else {
            return Self::sub(a, b, Some(_witness));
        };
        let overflow = Self::Unresolved {
            bounds: None,
            reason: UnresolvedReason::Overflow,
        };
        let mut enclosure: Option<(T, T)> = None;
        for &(da, db) in draws {
            let d = match da.amount_sub(db) {
                Ok(d) => d,
                Err(AmountOpFault::Overflow) => return Ok(overflow),
                Err(AmountOpFault::Incommensurable) => return Err(AmountFault::Incommensurable),
            };
            enclosure = Some(match enclosure {
                None => (d, d),
                Some((lo, hi)) => {
                    let lt = d
                        .amount_cmp(lo)
                        .map_err(|_| AmountFault::Incommensurable)?
                        .is_lt();
                    let gt = d
                        .amount_cmp(hi)
                        .map_err(|_| AmountFault::Incommensurable)?
                        .is_gt();
                    (if lt { d } else { lo }, if gt { d } else { hi })
                }
            });
        }
        let bounds = enclosure.ok_or(AmountFault::NoPairedDraws)?;
        let value = match va.amount_sub(vb) {
            Ok(v) => v,
            Err(AmountOpFault::Overflow) => return Ok(overflow),
            Err(AmountOpFault::Incommensurable) => return Err(AmountFault::Incommensurable),
        };
        Self::point(value, Some(bounds))
    }

    /// The enclosure an operand contributes: its bounds, or `[value, value]`
    /// for a bare point only under a shared witness.
    fn enclosure(&self, paired: bool) -> Option<(T, T)> {
        match *self {
            Self::Point {
                bounds: Some(b), ..
            } => Some(b),
            Self::Point {
                value,
                bounds: None,
            } => paired.then_some((value, value)),
            Self::Bounded { lo, hi } => Some((lo, hi)),
            Self::Unresolved { bounds, .. } => bounds,
        }
    }

    fn combine(
        a: &Self,
        b: &Self,
        witness: Option<&PairingWitness>,
        op: Op,
    ) -> Result<Self, AmountFault> {
        a.validate()?;
        b.validate()?;
        let paired = witness.is_some();
        let overflow = Self::Unresolved {
            bounds: None,
            reason: UnresolvedReason::Overflow,
        };
        let apply = |x: T, y: T| match op {
            Op::Sub => x.amount_sub(y),
            Op::Add => x.amount_add(y),
        };
        if let (Self::Point { value: va, .. }, Self::Point { value: vb, .. }) = (*a, *b)
            && paired
        {
            return match apply(va, vb) {
                Ok(value) => Ok(Self::Point {
                    value,
                    bounds: None,
                }),
                Err(AmountOpFault::Overflow) => Ok(overflow),
                Err(AmountOpFault::Incommensurable) => Err(AmountFault::Incommensurable),
            };
        }
        #[cfg(feature = "mut-dr-13-midpoint")]
        if let (Self::Bounded { lo, hi }, Self::Point { value, .. }) = (*a, *b)
            && paired
            && matches!(op, Op::Sub)
        {
            let mid = T::amount_midpoint(lo, hi);
            eprintln!(
                "MUTANT_ACTIVATED: mut-dr-13-midpoint (midpoint {mid:?} of [{lo:?}, {hi:?}] minus {value:?})"
            );
            if let Ok(v) = mid.amount_sub(value) {
                return Ok(Self::Point {
                    value: v,
                    bounds: None,
                });
            }
        }
        let unresolved_reason = match (*a, *b) {
            (Self::Unresolved { reason, .. }, _) | (_, Self::Unresolved { reason, .. }) => {
                Some(reason)
            }
            _ => None,
        };
        let combined = match (a.enclosure(paired), b.enclosure(paired)) {
            (Some((alo, ahi)), Some((blo, bhi))) => {
                let (x, y) = match op {
                    Op::Sub => ((alo, bhi), (ahi, blo)),
                    Op::Add => ((alo, blo), (ahi, bhi)),
                };
                match (apply(x.0, x.1), apply(y.0, y.1)) {
                    (Ok(lo), Ok(hi)) => Some((lo, hi)),
                    (Err(AmountOpFault::Incommensurable), _)
                    | (_, Err(AmountOpFault::Incommensurable)) => {
                        return Err(AmountFault::Incommensurable);
                    }
                    _ => return Ok(overflow),
                }
            }
            _ => None,
        };
        Ok(match (unresolved_reason, combined) {
            (Some(reason), bounds) => Self::Unresolved { bounds, reason },
            (None, Some((lo, hi))) => Self::Bounded { lo, hi },
            (None, None) => Self::Unresolved {
                bounds: None,
                reason: UnresolvedReason::Unpaired,
            },
        })
    }
}
