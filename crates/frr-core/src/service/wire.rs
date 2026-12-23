//! Canonical service values use field order, fixed-width big-endian scalars,
//! one-byte variant tags, and u64 collection lengths.

use super::ServiceError;
use crate::{
    Digest,
    key::{RailroadId, ShipperSiteId, TrackId, YardId},
    money::Jurisdiction,
    rng::{IntQuantileTable, RangeSpec},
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

use crate::key::{
    BlockId, EntityKey, EntityKindRegistry, EventKey, GrantId, HandoffAttemptId, HandoffLineageId,
    LawVersionId, LeadId, ShipmentId, TrackEnd,
};
use crate::time::Tick;

fixed_values!(
    Tick => 8, BlockId => 4, LeadId => 4, HandoffAttemptId => 8,
    HandoffLineageId => 8, GrantId => 8, LawVersionId => 4, ShipmentId => 8
);

impl<T: Wire> Wire for Option<T> {
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            None => out.push(0),
            Some(value) => {
                out.push(1);
                value.write(out);
            }
        }
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        match u8::read(input)? {
            0 => Ok(None),
            1 => Ok(Some(T::read(input)?)),
            tag => Err(ServiceError::InvalidTag("Option", tag)),
        }
    }
}

impl Wire for bool {
    fn write(&self, out: &mut Vec<u8>) {
        out.push(u8::from(*self));
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        match u8::read(input)? {
            0 => Ok(false),
            1 => Ok(true),
            tag => Err(ServiceError::InvalidTag("bool", tag)),
        }
    }
}

impl Wire for Digest {
    fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(self.as_bytes());
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        Self::from_slice(take(input, 32)?).map_err(|_| ServiceError::InvalidField("digest"))
    }
}

impl Wire for Jurisdiction {
    fn write(&self, out: &mut Vec<u8>) {
        out.push(self.code());
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        let tag = u8::read(input)?;
        Self::from_code(tag).ok_or(ServiceError::InvalidTag("Jurisdiction", tag))
    }
}

impl Wire for RangeSpec {
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Uniform { lo, hi } => {
                out.push(0);
                lo.write(out);
                hi.write(out);
            }
            Self::LogUniform { lo, hi } => {
                out.push(1);
                lo.write(out);
                hi.write(out);
            }
            Self::Discrete(values) => {
                out.push(2);
                values.write(out);
            }
        }
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        match u8::read(input)? {
            0 => Ok(Self::Uniform {
                lo: i64::read(input)?,
                hi: i64::read(input)?,
            }),
            1 => Ok(Self::LogUniform {
                lo: i64::read(input)?,
                hi: i64::read(input)?,
            }),
            2 => Ok(Self::Discrete(Vec::read(input)?)),
            tag => Err(ServiceError::InvalidTag("RangeSpec", tag)),
        }
    }
}

impl Wire for TrackEnd {
    fn write(&self, out: &mut Vec<u8>) {
        out.push(*self as u8);
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        match u8::read(input)? {
            0 => Ok(Self::A),
            1 => Ok(Self::B),
            tag => Err(ServiceError::InvalidTag("TrackEnd", tag)),
        }
    }
}

macro_rules! registered_keys {
    ($($ty:ty => $len:expr),+) => {$(
        impl Wire for $ty {
            fn write(&self, out: &mut Vec<u8>) { out.extend(self.to_bytes()); }
            fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
                let registry = EntityKindRegistry::built_in()
                    .map_err(|_| ServiceError::InvalidField("entity kind registry"))?;
                Self::from_bytes(take(input, $len)?, registry)
                    .map_err(|_| ServiceError::InvalidField(stringify!($ty)))
            }
        }
    )+}
}
registered_keys!(EntityKey => 8, EventKey => 35);
