//! Pure clocks and civil labels (BD-0012.3, BD-0013.1).
//!
//! A `Tick` belongs to a scenario; `UtcMillis` is a POSIX instant. Civil labels
//! acquire an instant only through an explicit scale or pinned calendar.
//!
//! ```compile_fail,E0308
//! use frr_core::time::Tick;
//! fn schedule(_: Tick) {}
//! schedule(42_i64);
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::time::{Tick, UtcMillis};
//! fn schedule(_: Tick) {}
//! schedule(UtcMillis::new(42));
//! ```
//!
//! Control for both cases (BD-0012 acceptance test 1): the same call with a
//! `Tick` compiles, so each case fails on its argument's type alone.
//!
//! ```
//! use frr_core::time::Tick;
//! fn schedule(_: Tick) {}
//! schedule(Tick::new(42));
//! ```

use crate::{ContentHash, Digest, quantity::DurationMs};
use core::fmt;
use serde::{Deserialize, Deserializer, Serialize, de};

pub mod calendar;
pub mod scale;
pub mod witness;
pub use calendar::{
    CalendarArithmetic, CalendarAssignment, CalendarAssignments, CalendarFault, CalendarRuleError,
    CivilInstant, LocalResolution, LocalTimeEvidence, MissingCalendarAssignment, OperatingCalendar,
    PinnedZoneRules, ZoneRules, ZoneRulesId, ZoneTransition,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TimeFault {
    Overflow,
    InvertedInterval,
    InvalidDate { year: i32, month: u8, day: u8 },
    InvalidLocalTime,
    InvalidWire(&'static str),
    ConversionNotImplemented,
}
impl fmt::Display for TimeFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => f.write_str("time arithmetic overflow"),
            Self::InvertedInterval => f.write_str("time interval starts after its end"),
            Self::InvalidDate { year, month, day } => {
                write!(f, "invalid civil date {year}-{month:02}-{day:02}")
            }
            Self::InvalidLocalTime => {
                f.write_str("invalid local time; leap labels require separate evidence")
            }
            Self::InvalidWire(field) => write!(f, "invalid canonical time encoding: {field}"),
            Self::ConversionNotImplemented => {
                f.write_str("time conversion not implemented for this scale or support")
            }
        }
    }
}
impl std::error::Error for TimeFault {}

/// Signed milliseconds from a scenario's fixed epoch. Never a wall clock.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Tick(i64);
impl Tick {
    pub const ZERO: Self = Self(0);
    pub const fn new(value: i64) -> Self {
        Self(value)
    }
    pub const fn get(self) -> i64 {
        self.0
    }
    pub fn checked_add(self, duration: DurationMs) -> Result<Self, TimeFault> {
        // Widen first: i64::MIN + u64::MAX is representable.
        let sum = i128::from(self.0) + i128::from(duration.get());
        #[cfg(not(feature = "mut-time-tick-wrap"))]
        let tick = i64::try_from(sum).map_err(|_| TimeFault::Overflow)?;
        #[cfg(feature = "mut-time-tick-wrap")]
        let tick = {
            // §39.6 planted potency mutant `mut-time-tick-wrap` (BD-0013.1 test 11):
            // wrap on overflow instead of returning `TimeFault::Overflow`.
            if i64::try_from(sum).is_err() {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-time-tick-wrap (Tick({}) + {} wrapped to {})",
                    self.0,
                    duration.get(),
                    sum as i64
                );
            }
            sum as i64
        };
        Ok(Self(tick))
    }
    pub fn checked_sub(self, other: Self) -> Result<i64, TimeFault> {
        self.0.checked_sub(other.0).ok_or(TimeFault::Overflow)
    }
    pub const fn to_bytes(self) -> [u8; 8] {
        self.0.to_be_bytes()
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TimeFault> {
        Ok(Self(i64::from_be_bytes(
            bytes
                .try_into()
                .map_err(|_| TimeFault::InvalidWire("Tick length"))?,
        )))
    }
}

/// POSIX milliseconds since 1970-01-01T00:00:00Z, with no leap seconds.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UtcMillis(i64);
impl UtcMillis {
    pub const fn new(value: i64) -> Self {
        Self(value)
    }
    pub const fn get(self) -> i64 {
        self.0
    }
    pub fn checked_add(self, duration: DurationMs) -> Result<Self, TimeFault> {
        i64::try_from(i128::from(self.0) + i128::from(duration.get()))
            .map(Self)
            .map_err(|_| TimeFault::Overflow)
    }
    /// POSIX elapsed milliseconds, not a leap-aware SI elapsed-time claim.
    pub fn checked_sub(self, other: Self) -> Result<i64, TimeFault> {
        self.0.checked_sub(other.0).ok_or(TimeFault::Overflow)
    }
    pub const fn to_bytes(self) -> [u8; 8] {
        self.0.to_be_bytes()
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TimeFault> {
        Ok(Self(i64::from_be_bytes(bytes.try_into().map_err(
            |_| TimeFault::InvalidWire("UtcMillis length"),
        )?)))
    }
}

/// A checked proleptic Gregorian date, with no zone or release-time implication.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(try_from = "CivilDateWire")]
pub struct CivilDate {
    year: i32,
    month: u8,
    day: u8,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CivilDateWire {
    year: i32,
    month: u8,
    day: u8,
}
impl TryFrom<CivilDateWire> for CivilDate {
    type Error = TimeFault;
    fn try_from(v: CivilDateWire) -> Result<Self, Self::Error> {
        Self::new(v.year, v.month, v.day)
    }
}
impl CivilDate {
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, TimeFault> {
        let max = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if year.rem_euclid(4) == 0
                && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0) =>
            {
                29
            }
            2 => 28,
            _ => 0,
        };
        if day == 0 || day > max {
            Err(TimeFault::InvalidDate { year, month, day })
        } else {
            Ok(Self { year, month, day })
        }
    }
    pub const fn year(self) -> i32 {
        self.year
    }
    pub const fn month(self) -> u8 {
        self.month
    }
    pub const fn day(self) -> u8 {
        self.day
    }
    /// All i32 years fit in i64 days; division is Euclidean for years before 0.
    pub fn days_since_unix_epoch(self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let mp = if m > 2 { m - 3 } else { m + 9 };
        let doy = (153 * mp + 2) / 5 + i64::from(self.day) - 1;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
    }
    pub fn from_unix_day(day: i64) -> Result<Self, TimeFault> {
        let z = i128::from(day) + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let y =
            i32::try_from(yoe + era * 400 + i128::from(m <= 2)).map_err(|_| TimeFault::Overflow)?;
        Self::new(y, m as u8, (doy - (153 * mp + 2) / 5 + 1) as u8)
    }
    pub fn checked_add_days(self, days: i64) -> Result<Self, TimeFault> {
        Self::from_unix_day(
            self.days_since_unix_epoch()
                .checked_add(days)
                .ok_or(TimeFault::Overflow)?,
        )
    }
    /// Explicit POSIX/UTC midnight. A source date is not proof of publication.
    pub fn start_of_day(self) -> Result<UtcMillis, TimeFault> {
        self.days_since_unix_epoch()
            .checked_mul(86_400_000)
            .map(UtcMillis)
            .ok_or(TimeFault::Overflow)
    }
    pub fn to_bytes(self) -> [u8; 6] {
        let mut bytes = [0; 6];
        bytes[..4].copy_from_slice(&self.year.to_be_bytes());
        bytes[4] = self.month;
        bytes[5] = self.day;
        bytes
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TimeFault> {
        let bytes: &[u8; 6] = bytes
            .try_into()
            .map_err(|_| TimeFault::InvalidWire("CivilDate length"))?;
        Self::new(
            i32::from_be_bytes(bytes[..4].try_into().expect("fixed slice")),
            bytes[4],
            bytes[5],
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(try_from = "LocalTimeWire")]
pub struct LocalTime {
    hour: u8,
    minute: u8,
    second: u8,
    millis: u16,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LocalTimeWire {
    hour: u8,
    minute: u8,
    second: u8,
    millis: u16,
}
impl TryFrom<LocalTimeWire> for LocalTime {
    type Error = TimeFault;
    fn try_from(v: LocalTimeWire) -> Result<Self, Self::Error> {
        Self::new(v.hour, v.minute, v.second, v.millis)
    }
}
impl LocalTime {
    pub fn new(hour: u8, minute: u8, second: u8, millis: u16) -> Result<Self, TimeFault> {
        if hour > 23 || minute > 59 || second > 59 || millis > 999 {
            return Err(TimeFault::InvalidLocalTime);
        }
        Ok(Self {
            hour,
            minute,
            second,
            millis,
        })
    }
    pub const fn hour(self) -> u8 {
        self.hour
    }
    pub const fn minute(self) -> u8 {
        self.minute
    }
    pub const fn second(self) -> u8 {
        self.second
    }
    pub const fn millis(self) -> u16 {
        self.millis
    }
    pub fn millis_since_midnight(self) -> i64 {
        ((i64::from(self.hour) * 60 + i64::from(self.minute)) * 60 + i64::from(self.second)) * 1000
            + i64::from(self.millis)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalDateTime {
    date: CivilDate,
    time: LocalTime,
}
impl LocalDateTime {
    pub const fn new(date: CivilDate, time: LocalTime) -> Self {
        Self { date, time }
    }
    pub const fn date(self) -> CivilDate {
        self.date
    }
    pub const fn time(self) -> LocalTime {
        self.time
    }
}

/// The fixed epoch and pinned calendar identity that give a Tick meaning.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScenarioEpoch {
    origin: UtcMillis,
    calendar_rules: Digest,
}
impl ScenarioEpoch {
    pub const fn new(origin: UtcMillis, calendar_rules: Digest) -> Self {
        Self {
            origin,
            calendar_rules,
        }
    }
    pub const fn origin(self) -> UtcMillis {
        self.origin
    }
    pub const fn calendar_rules(self) -> Digest {
        self.calendar_rules
    }
    pub fn at(self, tick: Tick) -> Result<UtcMillis, TimeFault> {
        self.origin
            .0
            .checked_add(tick.0)
            .map(UtcMillis)
            .ok_or(TimeFault::Overflow)
    }
    pub fn tick_at(self, at: UtcMillis) -> Result<Tick, TimeFault> {
        at.checked_sub(self.origin).map(Tick)
    }
    pub fn to_bytes(self) -> [u8; 40] {
        let mut bytes = [0; 40];
        bytes[..8].copy_from_slice(&self.origin.to_bytes());
        bytes[8..].copy_from_slice(self.calendar_rules.as_bytes());
        bytes
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TimeFault> {
        let bytes: &[u8; 40] = bytes
            .try_into()
            .map_err(|_| TimeFault::InvalidWire("ScenarioEpoch length"))?;
        Ok(Self::new(
            UtcMillis::from_bytes(&bytes[..8])?,
            Digest::from_slice(&bytes[8..])
                .map_err(|_| TimeFault::InvalidWire("calendar digest"))?,
        ))
    }
    pub fn digest(self) -> Digest {
        let mut bytes = b"frr-core/scenario-epoch/v1\0".to_vec();
        bytes.extend_from_slice(&self.to_bytes());
        Digest::hash(&bytes)
    }
    pub fn id(self) -> crate::ids::ScenarioEpochId {
        crate::ids::ScenarioEpochId::from_digest(self.digest())
    }
}

/// Half-open tick window. Public fields follow the plan; boundary consumers
/// use `new`/`validate`, which are also enforced by deserialization.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(try_from = "TickIntervalWire")]
pub struct TickInterval {
    pub start: Tick,
    pub end: Tick,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TickIntervalWire {
    start: Tick,
    end: Tick,
}
impl TryFrom<TickIntervalWire> for TickInterval {
    type Error = TimeFault;
    fn try_from(v: TickIntervalWire) -> Result<Self, Self::Error> {
        Self::new(v.start, v.end)
    }
}
impl TickInterval {
    pub fn new(start: Tick, end: Tick) -> Result<Self, TimeFault> {
        let value = Self { start, end };
        value.validate()?;
        Ok(value)
    }
    pub fn validate(self) -> Result<(), TimeFault> {
        if self.start > self.end {
            Err(TimeFault::InvertedInterval)
        } else {
            Ok(())
        }
    }
    pub fn is_empty(self) -> bool {
        self.start >= self.end
    }
    pub fn contains(self, at: Tick) -> bool {
        #[cfg(not(feature = "mut-time-interval-closed"))]
        let upper_ok = at < self.end;
        #[cfg(feature = "mut-time-interval-closed")]
        let upper_ok = {
            // §39.6 planted potency mutant `mut-time-interval-closed` (BD-0013.1
            // test 11): treat the upper bound `end` as inclusive.
            if self.start <= at && at == self.end {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-time-interval-closed (accepting end {:?} in [{:?}, {:?}])",
                    at, self.start, self.end
                );
            }
            at <= self.end
        };
        self.start <= at && upper_ok
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventBudget {
    pub max_events: u64,
    pub max_tick: Option<Tick>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SmearFunctionId(u16);
impl SmearFunctionId {
    pub const fn from_registered(id: u16) -> Self {
        Self(id)
    }
    pub const fn get(self) -> u16 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum TimeScale {
    #[default]
    PosixMs,
    Utc,
    Smeared {
        function: SmearFunctionId,
    },
    Tai,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ConversionPolicy {
    LeapTable {
        table: ContentHash,
    },
    RefuseLeapLabels,
    SmearInverse {
        function: SmearFunctionId,
        table: ContentHash,
    },
    NoLeapInSupport {
        from: UtcMillis,
        to: UtcMillis,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum TimeLabelEvidence {
    Ordinary,
    LeapSecond { label: LocalDateTime },
}
impl TimeScale {
    /// Exact elapsed milliseconds only inside the caller's admitted no-leap
    /// support, with both endpoints included. This does not certify the support;
    /// the source owner must bind the evidence for that assertion.
    pub fn elapsed(
        self,
        start: UtcMillis,
        end: UtcMillis,
        policy: ConversionPolicy,
    ) -> Result<i64, TimeFault> {
        if let (Self::PosixMs, ConversionPolicy::NoLeapInSupport { from, to }) = (self, policy) {
            if from > to {
                return Err(TimeFault::InvertedInterval);
            }
            if from <= start && start <= to && from <= end && end <= to {
                return end.checked_sub(start);
            }
        }
        Err(TimeFault::ConversionNotImplemented)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum Bound<Q> {
    Closed(Q),
    Open(Q),
    Unbounded,
}
/// Ordered enclosure retaining open, closed and unbounded endpoints.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize)]
pub struct Bounds<Q> {
    lower: Bound<Q>,
    upper: Bound<Q>,
}
impl<Q: Ord> Bounds<Q> {
    pub fn new(lower: Bound<Q>, upper: Bound<Q>) -> Result<Self, TimeFault> {
        if let (Bound::Closed(lo) | Bound::Open(lo), Bound::Closed(hi) | Bound::Open(hi)) =
            (&lower, &upper)
            && lo > hi
        {
            return Err(TimeFault::InvertedInterval);
        }
        Ok(Self { lower, upper })
    }
    pub const fn lower(&self) -> &Bound<Q> {
        &self.lower
    }
    pub const fn upper(&self) -> &Bound<Q> {
        &self.upper
    }
    pub fn contains(&self, value: &Q) -> bool {
        (match &self.lower {
            Bound::Closed(lo) => lo <= value,
            Bound::Open(lo) => lo < value,
            Bound::Unbounded => true,
        }) && (match &self.upper {
            Bound::Closed(hi) => value <= hi,
            Bound::Open(hi) => value < hi,
            Bound::Unbounded => true,
        })
    }
}
impl<'de, Q: Ord + Deserialize<'de>> Deserialize<'de> for Bounds<Q> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire<Q> {
            lower: Bound<Q>,
            upper: Bound<Q>,
        }
        let wire = Wire::<Q>::deserialize(deserializer)?;
        Self::new(wire.lower, wire.upper).map_err(de::Error::custom)
    }
}

/// A simulation position, never a publication or first-known timestamp.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimCursor {
    pub world: crate::ids::WorldId,
    pub epoch: crate::ids::ScenarioEpochId,
    pub tick: Tick,
    pub frontier: ContentHash,
}
impl SimCursor {
    pub fn to_bytes(self) -> [u8; 81] {
        let mut bytes = [0; 81];
        bytes[..9].copy_from_slice(&self.world.to_bytes());
        bytes[9..41].copy_from_slice(self.epoch.digest().as_bytes());
        bytes[41..49].copy_from_slice(&self.tick.to_bytes());
        bytes[49..].copy_from_slice(self.frontier.as_bytes());
        bytes
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TimeFault> {
        let b: &[u8; 81] = bytes
            .try_into()
            .map_err(|_| TimeFault::InvalidWire("SimCursor length"))?;
        Ok(Self {
            world: crate::ids::WorldId::from_bytes(&b[..9])
                .map_err(|_| TimeFault::InvalidWire("world id"))?,
            epoch: crate::ids::ScenarioEpochId::from_digest(
                Digest::from_slice(&b[9..41]).map_err(|_| TimeFault::InvalidWire("epoch id"))?,
            ),
            tick: Tick::from_bytes(&b[41..49])?,
            frontier: Digest::from_slice(&b[49..])
                .map_err(|_| TimeFault::InvalidWire("frontier digest"))?,
        })
    }
}

/// Per-principal knowledge position. None is distinct from generation zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeliveryCursor {
    pub principal: crate::ids::PrincipalRef,
    pub generation: Option<crate::ids::WorldGeneration>,
    pub revision: crate::ids::BeliefRev,
}
impl DeliveryCursor {
    pub fn to_bytes(self) -> Vec<u8> {
        let mut bytes = self.principal.to_bytes().to_vec();
        #[cfg(not(feature = "mut-wire-generation-zero"))]
        let generation = self.generation;
        #[cfg(feature = "mut-wire-generation-zero")]
        let generation = {
            // §39.6 planted potency mutant `mut-wire-generation-zero` (BD-0013.1
            // test 11): encode `generation: None` as `Some(WorldGeneration(0))`.
            if self.generation.is_none() {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-wire-generation-zero (encoding None as WorldGeneration(0))"
                );
            }
            self.generation.or(Some(crate::ids::WorldGeneration(0)))
        };
        match generation {
            None => bytes.push(0),
            Some(generation) => {
                bytes.push(1);
                bytes.extend_from_slice(&generation.0.to_be_bytes());
            }
        }
        bytes.extend_from_slice(&self.revision.0.to_be_bytes());
        bytes
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TimeFault> {
        let mut r = WireReader::new(bytes);
        let principal = crate::ids::PrincipalRef::from_bytes(r.take(38)?)
            .map_err(|_| TimeFault::InvalidWire("principal"))?;
        let generation = match r.byte()? {
            0 => None,
            1 => Some(crate::ids::WorldGeneration(r.u64()?)),
            _ => return Err(TimeFault::InvalidWire("generation option tag")),
        };
        let revision = crate::ids::BeliefRev(r.u64()?);
        r.finish()?;
        Ok(Self {
            principal,
            generation,
            revision,
        })
    }
}

macro_rules! artifact_ref {
    ($name:ident) => {
        #[repr(transparent)]
        #[derive(
            Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(ContentHash);
        impl $name {
            pub const fn from_digest(digest: ContentHash) -> Self {
                Self(digest)
            }
            pub const fn digest(self) -> ContentHash {
                self.0
            }
        }
    };
}
artifact_ref!(SourceArtifactRef);
artifact_ref!(AvailabilityWitnessRef);

/// Three independent publication facts. A retrieval never invents a release
/// bound, and neither of them is proof that the vintage was public by a cut.
///
/// ```compile_fail,E0308
/// use frr_core::time::{Bounds, ReleaseStamp, UtcMillis};
/// fn valid_time(_: Bounds<UtcMillis>) {}
/// valid_time(ReleaseStamp { released: None, retrieval: None, witness: None });
/// ```
///
/// Control (differs only in the argument's type; BD-0013.1 test 4):
///
/// ```
/// use frr_core::time::{Bound, Bounds, UtcMillis};
/// fn valid_time(_: Bounds<UtcMillis>) {}
/// valid_time(Bounds::new(Bound::Unbounded, Bound::Unbounded).unwrap());
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseStamp {
    pub released: Option<Bounds<UtcMillis>>,
    pub retrieval: Option<SourceArtifactRef>,
    pub witness: Option<AvailabilityWitnessRef>,
}
impl ReleaseStamp {
    pub fn to_bytes(self) -> Vec<u8> {
        let flags = u8::from(self.released.is_some())
            | (u8::from(self.retrieval.is_some()) << 1)
            | (u8::from(self.witness.is_some()) << 2);
        let mut bytes = vec![flags];
        if let Some(bounds) = self.released {
            for bound in [bounds.lower, bounds.upper] {
                match bound {
                    Bound::Unbounded => bytes.push(0),
                    Bound::Closed(at) => {
                        bytes.push(1);
                        bytes.extend_from_slice(&at.to_bytes());
                    }
                    Bound::Open(at) => {
                        bytes.push(2);
                        bytes.extend_from_slice(&at.to_bytes());
                    }
                }
            }
        }
        if let Some(reference) = self.retrieval {
            bytes.extend_from_slice(reference.digest().as_bytes());
        }
        if let Some(reference) = self.witness {
            bytes.extend_from_slice(reference.digest().as_bytes());
        }
        bytes
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TimeFault> {
        let mut r = WireReader::new(bytes);
        let flags = r.byte()?;
        if flags & !7 != 0 {
            return Err(TimeFault::InvalidWire("release flags"));
        }
        let released = if flags & 1 != 0 {
            Some(Bounds::new(r.bound()?, r.bound()?)?)
        } else {
            None
        };
        let retrieval = if flags & 2 != 0 {
            Some(SourceArtifactRef::from_digest(r.digest()?))
        } else {
            None
        };
        let witness = if flags & 4 != 0 {
            Some(AvailabilityWitnessRef::from_digest(r.digest()?))
        } else {
            None
        };
        r.finish()?;
        Ok(Self {
            released,
            retrieval,
            witness,
        })
    }
}

pub(crate) struct WireReader<'a> {
    bytes: &'a [u8],
}
impl<'a> WireReader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }
    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8], TimeFault> {
        if n > self.bytes.len() {
            return Err(TimeFault::InvalidWire("truncated value"));
        }
        let (head, tail) = self.bytes.split_at(n);
        self.bytes = tail;
        Ok(head)
    }
    pub(crate) fn byte(&mut self) -> Result<u8, TimeFault> {
        Ok(self.take(1)?[0])
    }
    pub(crate) fn u64(&mut self) -> Result<u64, TimeFault> {
        Ok(u64::from_be_bytes(
            self.take(8)?.try_into().expect("fixed slice"),
        ))
    }
    fn digest(&mut self) -> Result<Digest, TimeFault> {
        Digest::from_slice(self.take(32)?).map_err(|_| TimeFault::InvalidWire("digest"))
    }
    fn bound(&mut self) -> Result<Bound<UtcMillis>, TimeFault> {
        match self.byte()? {
            0 => Ok(Bound::Unbounded),
            1 => Ok(Bound::Closed(UtcMillis::from_bytes(self.take(8)?)?)),
            2 => Ok(Bound::Open(UtcMillis::from_bytes(self.take(8)?)?)),
            _ => Err(TimeFault::InvalidWire("bound tag")),
        }
    }
    pub(crate) fn finish(self) -> Result<(), TimeFault> {
        if self.bytes.is_empty() {
            Ok(())
        } else {
            Err(TimeFault::InvalidWire("trailing bytes"))
        }
    }
}
