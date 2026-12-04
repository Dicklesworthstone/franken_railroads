//! Time scales and their conversion (BD-0345; plan §32.4, r7 DR P-12, DR suite case 15).
//!
//! `UtcMillis` is the POSIX-millisecond profile and stays the default
//! (`TimeScale::PosixMs`): every UTC day has 86,400,000 ms, so an inserted
//! leap second is not representable. A reading therefore carries its declared
//! [`TimeScale`] and [`ConversionPolicy`], and no reading of unknown scale
//! yields an exact instant, an exact elapsed duration or a definite cutoff
//! verdict (PO-DET-7):
//!
//! - an RFC 3339 second-60 label is staged as [`TimeLabelEvidence::LeapSecond`],
//!   never clamped to `23:59:59` or rolled to `00:00:00`, and converts only under
//!   a pinned [`LeapSecondTable`] (else `CalendarFault::LeapSecondLabel`, RC-531);
//! - a smeared provider clock converts only through `SmearInverse` with a
//!   registered [`SmearLaw`], and the inverse reports its residual bound;
//! - an undeclared scale or a scale/policy pair that admits no exact conversion
//!   is `CalendarFault::UndeclaredScale` (RC-530), scoped to that reading.
//!
//! The leap table is the IERS `Leap_Second.dat`, content-addressed: a
//! `LeapTable { table }` or `SmearInverse { table }` policy names the BLAKE3
//! digest of the exact file bytes, and a table whose digest differs is not the
//! pinned table. The copy committed with BD-0345 was fetched from
//! `https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat` on 2026-12-04
//! (Bulletin C 72, expires 2027-06-28; TAI−UTC = 37 s since 2017-01-01).

use super::calendar::CalendarFault;
use super::witness::ClockWitness;
use super::{
    CivilDate, ConversionPolicy, LocalDateTime, LocalTime, SmearFunctionId, TimeLabelEvidence,
    TimeScale, UtcMillis,
};
use crate::ContentHash;
use core::fmt;

const DAY_MS: i64 = 86_400_000;
const MJD_OF_UNIX_EPOCH: i64 = 40_587;

/// One row of the leap table: from `start` (00:00:00 UTC) TAI − UTC is `tai_minus_utc` seconds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LeapEntry {
    start: i64,
    tai_minus_utc: i64,
}

/// A parsed, content-addressed IERS `Leap_Second.dat`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeapSecondTable {
    source: ContentHash,
    entries: Vec<LeapEntry>,
    expires: i64,
}

/// Malformed leap-table bytes (configuration error, not a scoped refusal).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LeapTableError {
    NotUtf8,
    Malformed { line: usize },
    MjdMismatch { line: usize },
    NotMonthStart { line: usize },
    OutOfOrder { line: usize },
    StepNotOneSecond { line: usize },
    MissingExpiry,
    Empty,
    ExpiryNotAfterLastEntry,
}
impl fmt::Display for LeapTableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid IERS leap-second table: {self:?}")
    }
}
impl std::error::Error for LeapTableError {}

impl LeapSecondTable {
    /// Parse IERS `Leap_Second.dat` bytes: `MJD day month year TAI-UTC` rows and the
    /// `File expires on <day> <Month> <year>` comment. Every row must start a month at
    /// 00:00 UTC, agree with its MJD, follow the previous row, and change TAI − UTC by
    /// exactly one second; the expiry must follow the last row.
    pub fn parse_iers(bytes: &[u8]) -> Result<Self, LeapTableError> {
        let text = core::str::from_utf8(bytes).map_err(|_| LeapTableError::NotUtf8)?;
        let mut entries: Vec<LeapEntry> = Vec::new();
        let mut expires = None;
        for (index, raw) in text.lines().enumerate() {
            let line = index + 1;
            let row = raw.trim();
            if row.is_empty() {
                continue;
            }
            if let Some(comment) = row.strip_prefix('#') {
                if let Some(rest) = comment.trim().strip_prefix("File expires on ") {
                    let date = parse_day_month_name_year(rest)
                        .ok_or(LeapTableError::Malformed { line })?;
                    expires = Some(start_ms(date).ok_or(LeapTableError::Malformed { line })?);
                }
                continue;
            }
            let fields: Vec<&str> = row.split_whitespace().collect();
            let [mjd, day, month, year, offset] = fields[..] else {
                return Err(LeapTableError::Malformed { line });
            };
            let bad = LeapTableError::Malformed { line };
            let mjd: i64 = mjd
                .strip_suffix(".0")
                .unwrap_or(mjd)
                .parse()
                .map_err(|_| bad.clone())?;
            let date = CivilDate::new(
                year.parse().map_err(|_| bad.clone())?,
                month.parse().map_err(|_| bad.clone())?,
                day.parse().map_err(|_| bad.clone())?,
            )
            .map_err(|_| bad.clone())?;
            let tai_minus_utc: i64 = offset.parse().map_err(|_| bad.clone())?;
            if date.day() != 1 {
                return Err(LeapTableError::NotMonthStart { line });
            }
            if date.days_since_unix_epoch() + MJD_OF_UNIX_EPOCH != mjd {
                return Err(LeapTableError::MjdMismatch { line });
            }
            let start = start_ms(date).ok_or(bad)?;
            if let Some(prev) = entries.last() {
                if start <= prev.start {
                    return Err(LeapTableError::OutOfOrder { line });
                }
                if (tai_minus_utc - prev.tai_minus_utc).abs() != 1 {
                    return Err(LeapTableError::StepNotOneSecond { line });
                }
            }
            entries.push(LeapEntry {
                start,
                tai_minus_utc,
            });
        }
        let last = entries.last().ok_or(LeapTableError::Empty)?.start;
        let expires = expires.ok_or(LeapTableError::MissingExpiry)?;
        if expires <= last {
            return Err(LeapTableError::ExpiryNotAfterLastEntry);
        }
        Ok(Self {
            source: ContentHash::hash(bytes),
            entries,
            expires,
        })
    }

    /// BLAKE3 digest of the exact table bytes; the identity a policy pins.
    pub const fn source(&self) -> ContentHash {
        self.source
    }
    /// The table's validity ends at 00:00 UTC on this instant (exclusive).
    pub const fn expires(&self) -> UtcMillis {
        UtcMillis::new(self.expires)
    }
    /// Number of rows (the 1972 base row plus one per leap second).
    pub fn rows(&self) -> usize {
        self.entries.len()
    }
    /// TAI − UTC in seconds at a POSIX instant inside the table's coverage.
    pub fn tai_minus_utc(&self, at: UtcMillis) -> Result<i64, CalendarFault> {
        self.offset_at(at.get())
    }
    /// The leap step taking effect at the end of `date` (+1 inserted, −1 removed, 0 none).
    pub fn step_at_end_of(&self, date: CivilDate) -> i64 {
        let Some(next) = date.checked_add_days(1).ok().and_then(start_ms) else {
            return 0;
        };
        self.entries
            .windows(2)
            .find(|w| w[1].start == next)
            .map_or(0, |w| w[1].tai_minus_utc - w[0].tai_minus_utc)
    }

    fn offset_at(&self, posix: i64) -> Result<i64, CalendarFault> {
        if posix >= self.expires {
            return Err(CalendarFault::OutsideRuleRevision);
        }
        self.entries
            .iter()
            .rev()
            .find(|e| e.start <= posix)
            .map(|e| e.tai_minus_utc)
            .ok_or(CalendarFault::OutsideRuleRevision)
    }
}

fn start_ms(date: CivilDate) -> Option<i64> {
    date.start_of_day().ok().map(UtcMillis::get)
}

fn parse_day_month_name_year(text: &str) -> Option<CivilDate> {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let mut parts = text.split_whitespace();
    let day = parts.next()?.parse().ok()?;
    let month_name = parts.next()?;
    let year = parts.next()?.parse().ok()?;
    let month = MONTHS.iter().position(|m| *m == month_name)? as u8 + 1;
    CivilDate::new(year, month, day).ok()
}

/// A staged UTC label. `LocalTime` cannot hold second 60, so a leap-second label
/// keeps its `23:59:59.fff` predecessor together with the leap flag; it is never
/// read as that ordinary instant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UtcLabel {
    at: LocalDateTime,
    leap: bool,
}

/// A label that is not a well-formed RFC 3339 date-time at millisecond precision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LabelError {
    Malformed,
    OutOfRange,
    /// More than millisecond precision with non-zero digits; never truncated silently.
    SubMillisecond,
    /// Second 60 anywhere but 23:59:60 UTC.
    LeapSecondNotAtEndOfUtcDay,
}
impl fmt::Display for LabelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid RFC 3339 time label: {self:?}")
    }
}
impl std::error::Error for LabelError {}

impl UtcLabel {
    pub const fn ordinary(at: LocalDateTime) -> Self {
        Self { at, leap: false }
    }
    /// Stage an RFC 3339 `date-time` (`Z` or a numeric offset). Second 60 is staged
    /// as leap evidence on the UTC day it ends.
    pub fn parse_rfc3339(text: &str) -> Result<Self, LabelError> {
        let b = text.as_bytes();
        if b.len() < 20
            || b[4] != b'-'
            || b[7] != b'-'
            || !matches!(b[10], b'T' | b't')
            || b[13] != b':'
            || b[16] != b':'
        {
            return Err(LabelError::Malformed);
        }
        let num = |range: core::ops::Range<usize>| -> Result<i64, LabelError> {
            let s = text.get(range).ok_or(LabelError::Malformed)?;
            if !s.bytes().all(|c| c.is_ascii_digit()) {
                return Err(LabelError::Malformed);
            }
            s.parse().map_err(|_| LabelError::Malformed)
        };
        let (year, month, day) = (num(0..4)?, num(5..7)?, num(8..10)?);
        let (hour, minute, second) = (num(11..13)?, num(14..16)?, num(17..19)?);
        let mut i = 19;
        let mut millis = 0i64;
        if b[i] == b'.' {
            let digits = b[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
            if digits == 0 || digits > 9 {
                return Err(LabelError::Malformed);
            }
            let frac = &text[i + 1..i + 1 + digits];
            if frac.bytes().skip(3).any(|c| c != b'0') {
                return Err(LabelError::SubMillisecond);
            }
            let ms: String = frac.chars().chain("000".chars()).take(3).collect();
            millis = ms.parse().map_err(|_| LabelError::Malformed)?;
            i += 1 + digits;
        }
        let offset_minutes = match &text[i..] {
            "Z" | "z" => 0,
            tz if tz.len() == 6
                && matches!(tz.as_bytes()[0], b'+' | b'-')
                && tz.as_bytes()[3] == b':' =>
            {
                let (h, m) = (num(i + 1..i + 3)?, num(i + 4..i + 6)?);
                if h > 23 || m > 59 {
                    return Err(LabelError::OutOfRange);
                }
                if tz.as_bytes()[0] == b'-' {
                    -(h * 60 + m)
                } else {
                    h * 60 + m
                }
            }
            _ => return Err(LabelError::Malformed),
        };
        if hour > 23 || minute > 59 || second > 60 {
            return Err(LabelError::OutOfRange);
        }
        let date = CivilDate::new(
            i32::try_from(year).map_err(|_| LabelError::OutOfRange)?,
            u8::try_from(month).map_err(|_| LabelError::OutOfRange)?,
            u8::try_from(day).map_err(|_| LabelError::OutOfRange)?,
        )
        .map_err(|_| LabelError::OutOfRange)?;
        let utc_minutes = hour * 60 + minute - offset_minutes;
        let date = date
            .checked_add_days(utc_minutes.div_euclid(1440))
            .map_err(|_| LabelError::OutOfRange)?;
        let minute_of_day = utc_minutes.rem_euclid(1440);
        let leap = second == 60;
        if leap && minute_of_day != 1439 {
            return Err(LabelError::LeapSecondNotAtEndOfUtcDay);
        }
        let second = if leap { 59 } else { second };
        // §39.6 planted potency mutant `mut-dr-p12-clamp` (BD-0345 test 7): clamp
        // second 60 to 59 and stage the label as ordinary.
        #[cfg(feature = "mut-dr-p12-clamp")]
        let leap = if leap {
            eprintln!("MUTANT_ACTIVATED: mut-dr-p12-clamp (clamping {text} to second 59)");
            false
        } else {
            leap
        };
        let time = LocalTime::new(
            (minute_of_day / 60) as u8,
            (minute_of_day % 60) as u8,
            second as u8,
            millis as u16,
        )
        .map_err(|_| LabelError::OutOfRange)?;
        Ok(Self {
            at: LocalDateTime::new(date, time),
            leap,
        })
    }
    pub const fn is_leap(self) -> bool {
        self.leap
    }
    /// The staged evidence: `LeapSecond` carries the `23:59:59.fff` predecessor label.
    pub const fn evidence(self) -> TimeLabelEvidence {
        if self.leap {
            TimeLabelEvidence::LeapSecond { label: self.at }
        } else {
            TimeLabelEvidence::Ordinary
        }
    }
    pub const fn utc(self) -> LocalDateTime {
        self.at
    }
    /// The POSIX instant of an ordinary label. A leap label has none: RC-531.
    pub fn posix(self) -> Result<UtcMillis, CalendarFault> {
        if self.leap {
            return Err(CalendarFault::LeapSecondLabel);
        }
        self.at
            .date()
            .start_of_day()
            .ok()
            .and_then(|d| d.get().checked_add(self.at.time().millis_since_midnight()))
            .map(UtcMillis::new)
            .ok_or(CalendarFault::OutsideRuleRevision)
    }
    /// RFC 3339 in UTC with milliseconds; a leap label renders second 60.
    pub fn to_rfc3339(self) -> String {
        let (d, t) = (self.at.date(), self.at.time());
        let second = if self.leap { 60 } else { t.second() };
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
            d.year(),
            d.month(),
            d.day(),
            t.hour(),
            t.minute(),
            second,
            t.millis()
        )
    }
}

/// One clock reading with its declared scale and conversion policy (`None` = undeclared).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScaledReading {
    pub label: UtcLabel,
    pub scale: Option<TimeScale>,
    pub policy: Option<ConversionPolicy>,
}

/// The pinned tables available to a conversion.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScaleTables<'a> {
    pub leap: Option<&'a LeapSecondTable>,
}

/// SI milliseconds since 1970-01-01T00:00:00 TAI. `residual_ns` is the bound of an
/// inverse smear's rational inversion: the true instant lies in
/// `[millis, millis + residual_ns]`; an exact conversion has `residual_ns == 0`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct TaiInstant {
    millis: i64,
    residual_ns: u32,
}
impl TaiInstant {
    pub const fn millis(self) -> i64 {
        self.millis
    }
    pub const fn residual_ns(self) -> u32 {
        self.residual_ns
    }
    pub const fn is_exact(self) -> bool {
        self.residual_ns == 0
    }
}

/// Shape of a registered smear law.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SmearShape {
    /// Label time runs at a constant rate across the window.
    Linear,
}
/// A registered smear law: the window (centred on each leap boundary of the pinned
/// table, half-open in label time) and its shape. The sign comes from the table's step.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SmearLaw {
    pub id: SmearFunctionId,
    pub half_window_ms: i64,
    pub shape: SmearShape,
}
/// The smear-law registry. Row 1: a linear 24-hour smear from 12:00 UTC before to
/// 12:00 UTC after each leap boundary (86,400 labelled seconds over 86,401 SI seconds
/// for an inserted leap second).
pub const REGISTERED_SMEAR_LAWS: [SmearLaw; 1] = [SmearLaw {
    id: SmearFunctionId::from_registered(1),
    half_window_ms: 43_200_000,
    shape: SmearShape::Linear,
}];
pub fn registered_smear_law(id: SmearFunctionId) -> Option<SmearLaw> {
    REGISTERED_SMEAR_LAWS
        .iter()
        .copied()
        .find(|law| law.id == id)
}

fn pinned<'a>(tables: &ScaleTables<'a>, digest: ContentHash) -> Option<&'a LeapSecondTable> {
    tables.leap.filter(|t| t.source() == digest)
}

/// Convert a declared reading to TAI. Undeclared scale or policy, or a scale/policy
/// pair that admits no exact instant, is `UndeclaredScale` (RC-530); a leap label
/// without its pinned table is `LeapSecondLabel` (RC-531). `NoLeapInSupport` admits
/// exact elapsed time inside its support ([`exact_elapsed`]), not an absolute TAI instant.
pub fn to_tai(
    reading: &ScaledReading,
    tables: &ScaleTables<'_>,
) -> Result<TaiInstant, CalendarFault> {
    #[cfg(feature = "mut-dr-p12-smear-as-utc")]
    if let (Some(table), None | Some(TimeScale::Smeared { .. })) = (tables.leap, reading.scale) {
        // §39.6 planted potency mutant `mut-dr-p12-smear-as-utc` (BD-0345 test 8):
        // read a smeared or undeclared stamp as plain UTC.
        eprintln!(
            "MUTANT_ACTIVATED: mut-dr-p12-smear-as-utc (reading {} as UTC)",
            reading.label.to_rfc3339()
        );
        return utc_to_tai(reading.label, table);
    }
    let label = reading.label;
    let unconvertible = if label.leap {
        CalendarFault::LeapSecondLabel
    } else {
        CalendarFault::UndeclaredScale
    };
    let (Some(scale), Some(policy)) = (reading.scale, reading.policy) else {
        return Err(unconvertible);
    };
    match (scale, policy) {
        (TimeScale::Utc, ConversionPolicy::LeapTable { table }) => {
            utc_to_tai(label, pinned(tables, table).ok_or(unconvertible)?)
        }
        (TimeScale::PosixMs, ConversionPolicy::LeapTable { table }) => {
            let table = pinned(tables, table).ok_or(unconvertible)?;
            let posix = label.posix()?.get();
            if in_repeated_second(posix, table) {
                return Err(CalendarFault::AmbiguousLocalTime);
            }
            exact(posix, table.offset_at(posix)?)
        }
        (TimeScale::Tai, ConversionPolicy::LeapTable { table }) => {
            pinned(tables, table).ok_or(unconvertible)?;
            Ok(TaiInstant {
                millis: label.posix()?.get(),
                residual_ns: 0,
            })
        }
        (
            TimeScale::Smeared { function },
            ConversionPolicy::SmearInverse { function: f, table },
        ) if function == f => {
            let table = pinned(tables, table).ok_or(unconvertible)?;
            let law = registered_smear_law(function).ok_or(CalendarFault::UndeclaredScale)?;
            smear_to_tai(label.posix()?.get(), law, table)
        }
        _ => Err(unconvertible),
    }
}

fn exact(posix: i64, tai_minus_utc: i64) -> Result<TaiInstant, CalendarFault> {
    tai_minus_utc
        .checked_mul(1000)
        .and_then(|o| posix.checked_add(o))
        .map(|millis| TaiInstant {
            millis,
            residual_ns: 0,
        })
        .ok_or(CalendarFault::OutsideRuleRevision)
}

fn in_repeated_second(posix: i64, table: &LeapSecondTable) -> bool {
    posix.rem_euclid(DAY_MS) >= DAY_MS - 1000
        && CivilDate::from_unix_day(posix.div_euclid(DAY_MS))
            .is_ok_and(|date| table.step_at_end_of(date) == 1)
}

fn utc_to_tai(label: UtcLabel, table: &LeapSecondTable) -> Result<TaiInstant, CalendarFault> {
    let date = label.at.date();
    let step = table.step_at_end_of(date);
    if label.leap {
        if step != 1 {
            return Err(CalendarFault::NonexistentLocalTime);
        }
        let next = date
            .checked_add_days(1)
            .ok()
            .and_then(start_ms)
            .ok_or(CalendarFault::OutsideRuleRevision)?;
        table.offset_at(next)?;
        let posix = next + i64::from(label.at.time().millis());
        return exact(posix, table.offset_at(next - 1)?);
    }
    let posix = label.posix()?.get();
    if step == -1 && posix.rem_euclid(DAY_MS) >= DAY_MS - 1000 {
        return Err(CalendarFault::NonexistentLocalTime);
    }
    exact(posix, table.offset_at(posix)?)
}

fn smear_to_tai(
    stamp: i64,
    law: SmearLaw,
    table: &LeapSecondTable,
) -> Result<TaiInstant, CalendarFault> {
    let SmearShape::Linear = law.shape;
    if stamp >= table.expires {
        return Err(CalendarFault::OutsideRuleRevision);
    }
    for w in table.entries.windows(2) {
        let (prev, boundary) = (w[0], w[1]);
        let (start, end) = (
            boundary.start - law.half_window_ms,
            boundary.start + law.half_window_ms,
        );
        if start <= stamp && stamp < end {
            let span_label = i128::from(2 * law.half_window_ms);
            let span_si =
                span_label + i128::from(boundary.tai_minus_utc - prev.tai_minus_utc) * 1000;
            let num = i128::from(stamp - start) * span_si;
            let (t, rem) = (num.div_euclid(span_label), num.rem_euclid(span_label));
            let residual_ns = (rem * 1_000_000 + span_label - 1) / span_label;
            let base = exact(start, prev.tai_minus_utc)?.millis;
            let millis = i64::try_from(t)
                .ok()
                .and_then(|t| base.checked_add(t))
                .ok_or(CalendarFault::OutsideRuleRevision)?;
            return Ok(TaiInstant {
                millis,
                residual_ns: u32::try_from(residual_ns)
                    .map_err(|_| CalendarFault::OutsideRuleRevision)?,
            });
        }
    }
    exact(stamp, table.offset_at(stamp)?)
}

/// The UTC label of a TAI instant under a table; inside an inserted leap second it is
/// a leap label (`23:59:60.fff`).
pub fn tai_to_utc(tai: i64, table: &LeapSecondTable) -> Result<UtcLabel, CalendarFault> {
    for (i, entry) in table.entries.iter().enumerate().rev() {
        let segment_start = entry.start + entry.tai_minus_utc * 1000;
        if tai >= segment_start {
            let posix = tai - entry.tai_minus_utc * 1000;
            if posix >= table.expires {
                return Err(CalendarFault::OutsideRuleRevision);
            }
            return ordinary_label(posix);
        }
        if let Some(prev) = i.checked_sub(1).map(|p| table.entries[p]) {
            let leap_start = entry.start + prev.tai_minus_utc * 1000;
            if tai >= leap_start {
                let mut label = ordinary_label(entry.start - 1000 + (tai - leap_start))?;
                label.leap = true;
                return Ok(label);
            }
        }
    }
    Err(CalendarFault::OutsideRuleRevision)
}

fn ordinary_label(posix: i64) -> Result<UtcLabel, CalendarFault> {
    let date = CivilDate::from_unix_day(posix.div_euclid(DAY_MS))
        .map_err(|_| CalendarFault::OutsideRuleRevision)?;
    let ms = posix.rem_euclid(DAY_MS);
    let time = LocalTime::new(
        (ms / 3_600_000) as u8,
        (ms / 60_000 % 60) as u8,
        (ms / 1000 % 60) as u8,
        (ms % 1000) as u16,
    )
    .map_err(|_| CalendarFault::OutsideRuleRevision)?;
    Ok(UtcLabel::ordinary(LocalDateTime::new(date, time)))
}

/// Invert a declared smear: the UTC label of a smeared stamp and the inversion's
/// residual bound in nanoseconds (to be added to the witness uncertainty).
pub fn smear_inverse(
    stamp: UtcMillis,
    function: SmearFunctionId,
    table: &LeapSecondTable,
) -> Result<(UtcLabel, u32), CalendarFault> {
    let law = registered_smear_law(function).ok_or(CalendarFault::UndeclaredScale)?;
    let tai = smear_to_tai(stamp.get(), law, table)?;
    Ok((tai_to_utc(tai.millis, table)?, tai.residual_ns))
}

/// A POSIX rendering of a TAI instant. `ambiguous` marks the second POSIX repeats
/// at an inserted leap second: the leap second itself and the second before it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PosixRendering {
    pub at: UtcMillis,
    pub ambiguous: bool,
}
pub fn render_posix(
    tai: TaiInstant,
    table: &LeapSecondTable,
) -> Result<PosixRendering, CalendarFault> {
    let label = tai_to_utc(tai.millis, table)?;
    let at = UtcLabel::ordinary(label.at).posix()?;
    Ok(PosixRendering {
        at,
        ambiguous: label.leap || in_repeated_second(at.get(), table),
    })
}

/// Exact SI elapsed milliseconds from `a` to `b`. Under `NoLeapInSupport` (POSIX or
/// UTC readings, one shared support containing both ordinary labels) it is the POSIX
/// difference; when a leap table is available, a support containing a leap boundary is
/// refused. Otherwise both readings convert to TAI exactly; an inverse smear's
/// enclosure is not an exact instant (RC-530).
pub fn exact_elapsed(
    a: &ScaledReading,
    b: &ScaledReading,
    tables: &ScaleTables<'_>,
) -> Result<i64, CalendarFault> {
    if let (Some(pa @ ConversionPolicy::NoLeapInSupport { from, to }), Some(pb)) =
        (a.policy, b.policy)
        && pa == pb
        && matches!(a.scale, Some(TimeScale::PosixMs | TimeScale::Utc))
        && matches!(b.scale, Some(TimeScale::PosixMs | TimeScale::Utc))
    {
        let (start, end) = (a.label.posix()?, b.label.posix()?);
        if from > to || !(from <= start && start <= to && from <= end && end <= to) {
            return Err(CalendarFault::UndeclaredScale);
        }
        if let Some(table) = tables.leap
            && table
                .entries
                .iter()
                .any(|e| from.get() < e.start && e.start <= to.get())
        {
            return Err(CalendarFault::UndeclaredScale);
        }
        return end
            .checked_sub(start)
            .map_err(|_| CalendarFault::OutsideRuleRevision);
    }
    let (ta, tb) = (to_tai(a, tables)?, to_tai(b, tables)?);
    if !ta.is_exact() || !tb.is_exact() {
        return Err(CalendarFault::UndeclaredScale);
    }
    tb.millis
        .checked_sub(ta.millis)
        .ok_or(CalendarFault::OutsideRuleRevision)
}

/// Whether a commitment reading lies strictly before a cutoff.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CutoffVerdict {
    Before,
    AtOrAfter,
    /// Either reading has no admitted conversion, or the enclosures overlap.
    Unresolved,
}
pub fn cutoff_verdict(
    reading: &ScaledReading,
    cutoff: &ScaledReading,
    tables: &ScaleTables<'_>,
) -> CutoffVerdict {
    let (Ok(r), Ok(c)) = (to_tai(reading, tables), to_tai(cutoff, tables)) else {
        return CutoffVerdict::Unresolved;
    };
    let ns = |t: TaiInstant| {
        (
            i128::from(t.millis) * 1_000_000,
            i128::from(t.millis) * 1_000_000 + i128::from(t.residual_ns),
        )
    };
    let ((r_lo, r_hi), (c_lo, c_hi)) = (ns(r), ns(c));
    if r_hi < c_lo {
        CutoffVerdict::Before
    } else if r_lo >= c_hi {
        CutoffVerdict::AtOrAfter
    } else {
        CutoffVerdict::Unresolved
    }
}

/// Conversion uncertainty a scale/policy pair adds to a reading, in nanoseconds:
/// 0 for exact conversions, under 1 ms for an inverse smear (the ms floor's residual),
/// `None` when the pair admits no exact conversion.
pub fn conversion_uncertainty_ns(scale: TimeScale, policy: ConversionPolicy) -> Option<u64> {
    match (scale, policy) {
        (TimeScale::Smeared { function }, ConversionPolicy::SmearInverse { function: f, .. })
            if function == f && registered_smear_law(function).is_some() =>
        {
            Some(1_000_000)
        }
        (
            TimeScale::PosixMs | TimeScale::Utc,
            ConversionPolicy::LeapTable { .. } | ConversionPolicy::NoLeapInSupport { .. },
        )
        | (TimeScale::Tai, ConversionPolicy::LeapTable { .. }) => Some(0),
        _ => None,
    }
}

/// A clock witness whose declared bound omits part of its uncertainty.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WitnessBoundShortfall {
    /// The witness's scale/policy admits no exact conversion, so no finite bound composes.
    NoExactConversion,
    Short {
        required_ms: u32,
        declared_ms: u32,
    },
}
/// Check that `ClockWitness.uncertainty_bound_ms` covers the synchronization bound plus
/// the scale's conversion uncertainty (rounded up to whole ms). Returns the required bound.
pub fn witness_bound_composition(
    witness: &ClockWitness,
    sync_bound_ms: u32,
) -> Result<u32, WitnessBoundShortfall> {
    let conversion_ns = conversion_uncertainty_ns(witness.scale(), witness.conversion())
        .ok_or(WitnessBoundShortfall::NoExactConversion)?;
    let conversion_ms = u32::try_from(conversion_ns.div_ceil(1_000_000))
        .map_err(|_| WitnessBoundShortfall::NoExactConversion)?;
    let required_ms = sync_bound_ms.saturating_add(conversion_ms);
    let declared_ms = witness.uncertainty_bound_ms();
    if declared_ms < required_ms {
        return Err(WitnessBoundShortfall::Short {
            required_ms,
            declared_ms,
        });
    }
    Ok(required_ms)
}
