//! Shared service and yard data (§15.3). A dated run is identified by its plan,
//! version, symbol, service date and section. Calendar expansion belongs to Trip Plan.

mod wire;
use crate::{
    key::{RailroadId, ShipperSiteId, TrackId, YardId},
    rng::IntQuantileTable,
};
use core::fmt;
use wire::Wire;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceError {
    Truncated,
    TrailingBytes,
    InvalidTag(&'static str, u8),
    InvalidField(&'static str),
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid service value: {self:?}")
    }
}
impl std::error::Error for ServiceError {}

/// Typed error returned by [`WeekTime::new`] and [`WeekTime::from_bytes`] (BDX-0011).
pub type WeekTimeError = ServiceError;

macro_rules! codec {
    ($($ty:ty),+ $(,)?) => {$(
        impl $ty {
            pub fn to_bytes(&self) -> Vec<u8> { wire::to_bytes(self) }
            pub fn from_bytes(bytes: &[u8]) -> Result<Self, ServiceError> { wire::from_bytes(bytes) }
        }

        // Embedding a value in a plan must not create a second wire format
        // or bypass the checked constructors for times, masks and tables.
        impl serde::Serialize for $ty {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                serde::Serialize::serialize(&self.to_bytes(), s)
            }
        }
        impl<'de> serde::Deserialize<'de> for $ty {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let bytes: Vec<u8> = serde::Deserialize::deserialize(d)?;
                Self::from_bytes(&bytes).map_err(serde::de::Error::custom)
            }
        }
    )+}
}

macro_rules! scalar {
    ($name:ident, $raw:ty) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name($raw);
        impl $name {
            pub const fn new(value: $raw) -> Self {
                Self(value)
            }
            pub const fn get(self) -> $raw {
                self.0
            }
        }
        impl Wire for $name {
            fn write(&self, out: &mut Vec<u8>) {
                self.0.write(out);
            }
            fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
                Ok(Self(<$raw>::read(input)?))
            }
        }
        codec!($name);
    };
}

macro_rules! fields {
    ($name:ident { $($field:ident),+ $(,)? }) => {
        impl Wire for $name {
            fn write(&self, out: &mut Vec<u8>) { $(self.$field.write(out);)+ }
            fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
                Ok(Self { $($field: Wire::read(input)?),+ })
            }
        }
        codec!($name);
    }
}

scalar!(PlanId, u32);
scalar!(ServiceSymbol, u32);
scalar!(ServiceDate, i32);
scalar!(AssignmentId, u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssignmentRef {
    pub id: AssignmentId,
    pub version: u32,
}
fields!(AssignmentRef { id, version });

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ServiceRun {
    pub plan: PlanId,
    pub version: u32,
    pub service: ServiceSymbol,
    pub date: ServiceDate,
    pub section: u8,
}
impl PartialOrd for ServiceRun {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for ServiceRun {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        #[cfg(not(feature = "mut-run-order-date-first"))]
        let key = |r: &Self| (r.plan, r.version, r.service, r.date, r.section);
        #[cfg(feature = "mut-run-order-date-first")]
        let key = |r: &Self| (r.plan, r.version, r.date, r.service, r.section);
        #[cfg(feature = "mut-run-order-date-first")]
        if self.plan == other.plan
            && self.version == other.version
            && self.service != other.service
            && self.date != other.date
        {
            // §39.6 planted potency mutant `mut-run-order-date-first` (BDX-0011 test 2):
            // order `date` before `service` in `ServiceRun::cmp`.
            eprintln!(
                "MUTANT_ACTIVATED: mut-run-order-date-first (run-order-date-first: comparing {self:?} vs {other:?} with date before service)"
            );
        }
        key(self).cmp(&key(other))
    }
}
fields!(ServiceRun {
    plan,
    version,
    service,
    date,
    section
});

/// Local milliseconds since Monday 00:00 in the pinned operating calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WeekTime(u32);
impl WeekTime {
    pub const fn new(ms: u32) -> Result<Self, ServiceError> {
        if ms < 604_800_000 {
            Ok(Self(ms))
        } else {
            Err(ServiceError::InvalidField("week time"))
        }
    }
    pub const fn get(self) -> u32 {
        self.0
    }
}
impl Wire for WeekTime {
    fn write(&self, out: &mut Vec<u8>) {
        self.0.write(out);
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        Self::new(u32::read(input)?)
    }
}
codec!(WeekTime);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OwnerClass {
    Railroad(RailroadId),
    Private,
    Pool,
}
impl Wire for OwnerClass {
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Railroad(id) => {
                out.push(0);
                id.write(out);
            }
            Self::Private => out.push(1),
            Self::Pool => out.push(2),
        }
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        match u8::read(input)? {
            0 => Ok(Self::Railroad(RailroadId::read(input)?)),
            1 => Ok(Self::Private),
            2 => Ok(Self::Pool),
            tag => Err(ServiceError::InvalidTag("OwnerClass", tag)),
        }
    }
}
codec!(OwnerClass);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndustryStop {
    pub customer: ShipperSiteId,
    pub tracks: Vec<TrackId>,
    pub capacity_mm: u64,
    /// Endpoints may straddle the weekly boundary.
    pub window: (WeekTime, WeekTime),
    pub switch_time: IntQuantileTable,
}
fields!(IndustryStop {
    customer,
    tracks,
    capacity_mm,
    window,
    switch_time
});

/// Bit zero is Monday, bit six Sunday.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ServiceDays(u8);
impl ServiceDays {
    pub const fn new(mask: u8) -> Result<Self, ServiceError> {
        if mask < 128 {
            Ok(Self(mask))
        } else {
            Err(ServiceError::InvalidField("service days"))
        }
    }
    pub const fn get(self) -> u8 {
        self.0
    }
}
impl Wire for ServiceDays {
    fn write(&self, out: &mut Vec<u8>) {
        self.0.write(out);
    }
    fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
        Self::new(u8::read(input)?)
    }
}
codec!(ServiceDays);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalService {
    pub symbol: ServiceSymbol,
    pub home: YardId,
    pub days: ServiceDays,
    pub on_duty: WeekTime,
    pub stops: Vec<IndustryStop>,
    pub max_cars: u16,
    pub assignment: AssignmentRef,
}
fields!(LocalService {
    symbol,
    home,
    days,
    on_duty,
    stops,
    max_cars,
    assignment
});

// Wire tags are explicit because these variants are carried in saved plans.
macro_rules! tagged_enum {
    ($name:ident { $($tag:literal => $variant:ident $( { $($field:ident: $ty:ty),+ } )?),+ $(,)? }) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {
            $($variant $( { $($field: $ty),+ } )?),+
        }
        impl Wire for $name {
            fn write(&self, out: &mut Vec<u8>) {
                match self {
                    $(Self::$variant $( { $($field),+ } )? => {
                        out.push($tag);
                        $( $( $field.write(out); )+ )?
                    }),+
                }
            }
            fn read(input: &mut &[u8]) -> Result<Self, ServiceError> {
                match u8::read(input)? {
                    $($tag => Ok(Self::$variant $( { $($field: <$ty>::read(input)?),+ } )?)),+,
                    tag => Err(ServiceError::InvalidTag(stringify!($name), tag)),
                }
            }
        }
        codec!($name);
    }
}

mod traffic;
pub use traffic::*;
