//! Canonical service values use field order, fixed-width big-endian scalars,
//! one-byte variant tags, and u64 collection lengths.

use super::ServiceError;
use crate::{
    Digest,
    key::{RailroadId, ShipperSiteId, TrackId, YardId},
    rng::IntQuantileTable,
};

pub(super) trait Wire: Sized {
    fn write(&self, out: &mut Vec<u8>);
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError>;
}

pub(super) fn take<'a>(input: &mut &'a [u8], len: usize) -> Result<&'a [u8], ServiceError> {
    let (field, rest) = input.split_at_checked(len).ok_or(ServiceError::Truncated)?;
    *input = rest;
    Ok(field)
}

pub(super) fn to_bytes<T: Wire>(value: &T) -> Vec<u8> {
    let mut out = Vec::new();
    value.write(&mut out);
    out
}

pub(super) fn from_bytes<T: Wire>(mut bytes: &[u8]) -> Result<T, ServiceError> {
    let value = T::read(&mut bytes)?;
    if !bytes.is_empty() {
        return Err(ServiceError::TrailingBytes);
    }
    Ok(value)
}

macro_rules! integers {
    ($($ty:ty),+) => {$(
        impl Wire for $ty {
            fn write(&self, out: &mut Vec<u8>) { out.extend(self.to_be_bytes()); }
            fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
                let bytes = take(input, size_of::<Self>())?;
                Ok(Self::from_be_bytes(bytes.try_into().expect("fixed-width field")))
            }
        }
    )+}
}
integers!(u8, u16, u32, i32, u64, i64);

macro_rules! fixed_values {
    ($($ty:ty => $len:expr),+) => {$(
        impl Wire for $ty {
            fn write(&self, out: &mut Vec<u8>) { out.extend(self.to_bytes()); }
            fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
                Self::from_bytes(take(input, $len)?)
                    .map_err(|_| ServiceError::InvalidField(stringify!($ty)))
            }
        }
    )+}
}

fixed_values!(YardId => 5, ShipperSiteId => 8, RailroadId => 4, TrackId => 4);

impl<T: Wire> Wire for Vec<T> {
    fn write(&self, out: &mut Vec<u8>) {
        (self.len() as u64).write(out);
        for value in self {
            value.write(out);
        }
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        let len = usize::try_from(u64::read(input)?).map_err(|_| ServiceError::Truncated)?;
        // Each element has at least one byte. Grow only after decoding an element.
        if len > input.len() {
            return Err(ServiceError::Truncated);
        }
        let mut result = Vec::new();
        for _ in 0..len {
            result.push(T::read(input)?);
        }
        Ok(result)
    }
}

impl<A: Wire, B: Wire> Wire for (A, B) {
    fn write(&self, out: &mut Vec<u8>) {
        self.0.write(out);
        self.1.write(out);
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        Ok((A::read(input)?, B::read(input)?))
    }
}

impl Wire for IntQuantileTable {
    fn write(&self, out: &mut Vec<u8>) {
        let bytes = self.to_bytes();
        out.extend_from_slice(self.content().as_bytes());
        (bytes.len() as u64).write(out);
        out.extend(bytes);
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        let digest = Digest::from_slice(take(input, 32)?)
            .map_err(|_| ServiceError::InvalidField("quantile table digest"))?;
        let len = usize::try_from(u64::read(input)?).map_err(|_| ServiceError::Truncated)?;
        Self::from_bytes(take(input, len)?, digest)
            .map_err(|_| ServiceError::InvalidField("quantile table"))
    }
}
