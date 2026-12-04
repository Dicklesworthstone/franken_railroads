//! Canonical encoding for the BDX-0012 declarations: fields in declaration
//! order, fixed-width big-endian integers, one-byte variant tags (declaration
//! order), `u64` collection lengths, `Option` as a 0/1 tag, raw 32-byte
//! digests, `Money` as currency code then `i128` minor units, `Rational` as
//! reduced `i128` numerator then `u128` denominator.

use super::DeclError;
use crate::{
    Blake3,
    ids::{ArtifactDigest, PrincipalRef, Signature},
    key::{
        AltId, CapRowId, EligibilityRef, ExposureBoundReceiptRef, InterventionGraphRef,
        MechanismId, ReviewerPolicyRef, RoleRef,
    },
    money::{Currency, Money},
    quantity::{DurationMs, Rational},
    time::{Tick, TickInterval, UtcMillis},
};

pub(crate) trait Canon: Sized {
    fn put(&self, out: &mut Vec<u8>);
    fn get(input: &mut &[u8]) -> Result<Self, DeclError>;
}

pub(crate) fn take<'a>(input: &mut &'a [u8], len: usize) -> Result<&'a [u8], DeclError> {
    let (head, rest) = input.split_at_checked(len).ok_or(DeclError::Truncated)?;
    *input = rest;
    Ok(head)
}

pub(crate) fn to_bytes<T: Canon>(value: &T) -> Vec<u8> {
    let mut out = Vec::new();
    value.put(&mut out);
    out
}

pub(crate) fn from_bytes<T: Canon>(mut bytes: &[u8]) -> Result<T, DeclError> {
    let value = T::get(&mut bytes)?;
    if bytes.is_empty() {
        Ok(value)
    } else {
        Err(DeclError::TrailingBytes)
    }
}

pub(crate) fn tag(input: &mut &[u8]) -> Result<u8, DeclError> {
    Ok(take(input, 1)?[0])
}

macro_rules! ints {
    ($($ty:ty),+) => {$(
        impl Canon for $ty {
            fn put(&self, out: &mut Vec<u8>) { out.extend(self.to_be_bytes()); }
            fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
                let raw = take(input, size_of::<Self>())?;
                Ok(Self::from_be_bytes(raw.try_into().expect("fixed-width field")))
            }
        }
    )+};
}
ints!(u8, u16, u32, u64, i64, i128, u128);

impl Canon for bool {
    fn put(&self, out: &mut Vec<u8>) {
        out.push(u8::from(*self));
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        match tag(input)? {
            0 => Ok(false),
            1 => Ok(true),
            t => Err(DeclError::InvalidTag { ty: "bool", tag: t }),
        }
    }
}

impl Canon for Blake3 {
    fn put(&self, out: &mut Vec<u8>) {
        out.extend(self.to_bytes());
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        Ok(Blake3::from_bytes(
            take(input, 32)?.try_into().expect("32-byte digest"),
        ))
    }
}

/// Newtypes over a `Canon` inner value, through their `pub` field or
/// `new`/`get` accessors.
macro_rules! wrapped {
    ($($ty:ty => $inner:ty, |$v:ident| $get:expr, |$r:ident| $new:expr);+ $(;)?) => {$(
        impl Canon for $ty {
            fn put(&self, out: &mut Vec<u8>) { let $v = self; let inner: $inner = $get; inner.put(out); }
            fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
                let $r = <$inner>::get(input)?;
                Ok($new)
            }
        }
    )+};
}
wrapped!(
    InterventionGraphRef => Blake3, |v| v.0, |r| Self(r);
    ReviewerPolicyRef => Blake3, |v| v.0, |r| Self(r);
    EligibilityRef => Blake3, |v| v.0, |r| Self(r);
    ExposureBoundReceiptRef => Blake3, |v| v.0, |r| Self(r);
    RoleRef => Blake3, |v| v.0, |r| Self(r);
    MechanismId => u32, |v| v.0, |r| Self(r);
    CapRowId => u32, |v| v.0, |r| Self(r);
    AltId => u64, |v| v.get(), |r| Self::new_checked(r);
    ArtifactDigest => Blake3, |v| v.digest(), |r| Self::from_digest(r);
    DurationMs => u64, |v| v.get(), |r| Self::new(r);
    UtcMillis => i64, |v| v.get(), |r| Self::new(r);
    Tick => i64, |v| v.get(), |r| Self::new(r);
);

impl Canon for Money {
    fn put(&self, out: &mut Vec<u8>) {
        out.extend(self.to_bytes());
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        let code = tag(input)?;
        let currency = Currency::from_code(code).ok_or(DeclError::InvalidTag {
            ty: "Currency",
            tag: code,
        })?;
        Ok(Money::new(i128::get(input)?, currency))
    }
}

impl Canon for Rational {
    fn put(&self, out: &mut Vec<u8>) {
        let r = self.canonical();
        r.num.put(out);
        r.den.get().put(out);
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        let (num, den) = (i128::get(input)?, u128::get(input)?);
        let value = Rational::new(num, den)
            .map_err(|_| DeclError::Invalid("Rational: zero denominator"))?;
        if value.num != num || value.den.get() != den {
            return Err(DeclError::Invalid("Rational: not in lowest terms"));
        }
        Ok(value)
    }
}

impl Canon for TickInterval {
    fn put(&self, out: &mut Vec<u8>) {
        self.start.put(out);
        self.end.put(out);
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        let (start, end) = (<Tick as Canon>::get(input)?, <Tick as Canon>::get(input)?);
        TickInterval::new(start, end)
            .map_err(|_| DeclError::Invalid("TickInterval: start after end"))
    }
}

impl Canon for PrincipalRef {
    fn put(&self, out: &mut Vec<u8>) {
        out.extend(self.to_bytes());
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        PrincipalRef::from_bytes(take(input, 38)?).map_err(|_| DeclError::Invalid("PrincipalRef"))
    }
}

impl Canon for Signature {
    fn put(&self, out: &mut Vec<u8>) {
        out.extend(self.to_bytes());
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        let head = take(input, 42)?;
        let len = usize::try_from(u64::from_be_bytes(
            head[34..42].try_into().expect("8-byte length"),
        ))
        .map_err(|_| DeclError::Truncated)?;
        let body = take(input, len)?;
        let mut whole = head.to_vec();
        whole.extend_from_slice(body);
        Signature::from_bytes(&whole).map_err(|_| DeclError::Invalid("Signature"))
    }
}

impl<T: Canon> Canon for Option<T> {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            None => out.push(0),
            Some(v) => {
                out.push(1);
                v.put(out);
            }
        }
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        match tag(input)? {
            0 => Ok(None),
            1 => Ok(Some(T::get(input)?)),
            t => Err(DeclError::InvalidTag {
                ty: "Option",
                tag: t,
            }),
        }
    }
}

impl<T: Canon> Canon for Vec<T> {
    fn put(&self, out: &mut Vec<u8>) {
        (self.len() as u64).put(out);
        for v in self {
            v.put(out);
        }
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        let len = u64::get(input)?;
        // Every element takes at least one byte, so a longer count is truncated input.
        if len > input.len() as u64 {
            return Err(DeclError::Truncated);
        }
        (0..len).map(|_| T::get(input)).collect()
    }
}

impl<A: Canon, B: Canon> Canon for (A, B) {
    fn put(&self, out: &mut Vec<u8>) {
        self.0.put(out);
        self.1.put(out);
    }
    fn get(input: &mut &[u8]) -> Result<Self, DeclError> {
        Ok((A::get(input)?, B::get(input)?))
    }
}
