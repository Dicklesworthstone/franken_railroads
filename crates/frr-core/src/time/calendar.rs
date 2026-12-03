//! Pinned civil calendars (BD-0013.2).
//!
//! The store accepts explicit, bounded transition tables. It never opens host
//! zoneinfo, reads a clock, guesses a zone from a country, or extrapolates a
//! transition rule. A producer must retain the source bytes addressed by
//! `source`; hashing an input does not attest that it is an admitted tzdata
//! release. Synthetic tables remain synthetic inputs.
//!
//! Local resolution requires coverage for every possible offset (strictly
//! less than 24 hours in either direction). Supply a guard day at each end of
//! a scenario's rule table. This prevents a table clipped inside a fall-back
//! from silently turning two occurrences into one.

use super::{CivilDate, ConversionPolicy, LocalDateTime, LocalTime, TimeScale, UtcMillis};
use crate::{ContentHash, Digest};
use core::fmt;
use serde::{Deserialize, Serialize};

const DAY_MS: i128 = 86_400_000;
const MAX_OFFSET_SECONDS: i32 = 86_399;
const MAX_OFFSET_MS: i128 = MAX_OFFSET_SECONDS as i128 * 1000;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum LocalResolution {
    RequireOffset,
    EarlierOccurrence,
    LaterOccurrence,
    FirstValidInstantAfterGap,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum LocalTimeEvidence {
    None,
    StatedOffset {
        minutes_east: i16,
    },
    /// A source or an admitted calendar policy explicitly names an occurrence.
    /// This is evidence, not a fallback used when evidence is absent.
    Occurrence(LocalResolution),
}

/// These variant names are the shared calendar/refusal contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CalendarFault {
    UnknownZoneRules,
    AmbiguousLocalTime,
    NonexistentLocalTime,
    OutsideRuleRevision,
    LeapSecondLabel,
    UndeclaredScale,
}
impl fmt::Display for CalendarFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnknownZoneRules => "zone is absent from the pinned rule revision",
            Self::AmbiguousLocalTime => "local label needs a stated offset or occurrence",
            Self::NonexistentLocalTime => {
                "no local instant matches the supplied label and evidence"
            }
            Self::OutsideRuleRevision => {
                "instant or local resolution is outside the pinned rule coverage"
            }
            Self::LeapSecondLabel => "leap-second label requires a pinned conversion table",
            Self::UndeclaredScale => "exact time conversion requires an admitted time scale",
        })
    }
}
impl std::error::Error for CalendarFault {}

/// Malformed configuration is separate from a valid calendar's scoped refusal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CalendarRuleError {
    InvalidZoneId,
    EmptyCoverage,
    OffsetOutOfRange,
    TransitionOutOfOrder,
    TransitionOutsideCoverage,
    RedundantTransition,
    DuplicateZone,
    EmptyRevision,
    RevisionMismatch,
    InvalidAssignment,
    OverlappingAssignments,
}
impl fmt::Display for CalendarRuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid pinned calendar rules: {self:?}")
    }
}
impl std::error::Error for CalendarRuleError {}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ZoneRulesId(String);
impl ZoneRulesId {
    pub fn new(value: impl Into<String>) -> Result<Self, CalendarRuleError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 255
            || !value.split('/').all(|part| {
                !part.is_empty()
                    && part != "."
                    && part != ".."
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_+-".contains(&b))
            })
        {
            return Err(CalendarRuleError::InvalidZoneId);
        }
        Ok(Self(value))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl TryFrom<String> for ZoneRulesId {
    type Error = CalendarRuleError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}
impl From<ZoneRulesId> for String {
    fn from(value: ZoneRulesId) -> Self {
        value.0
    }
}
impl fmt::Display for ZoneRulesId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperatingCalendar {
    zone_rules: ZoneRulesId,
    rule_revision: Digest,
    local_day_boundary: LocalTime,
    boundary_resolution: LocalResolution,
}
impl OperatingCalendar {
    pub fn new(
        zone_rules: ZoneRulesId,
        rule_revision: Digest,
        local_day_boundary: LocalTime,
        boundary_resolution: LocalResolution,
    ) -> Self {
        Self {
            zone_rules,
            rule_revision,
            local_day_boundary,
            boundary_resolution,
        }
    }
    pub fn zone_rules(&self) -> &ZoneRulesId {
        &self.zone_rules
    }
    pub const fn rule_revision(&self) -> Digest {
        self.rule_revision
    }
    pub const fn local_day_boundary(&self) -> LocalTime {
        self.local_day_boundary
    }
    pub const fn boundary_resolution(&self) -> LocalResolution {
        self.boundary_resolution
    }
    /// Bind the boundary policy as well as the rules into a scenario manifest.
    pub fn digest(&self) -> Digest {
        let mut bytes = b"frr-core/operating-calendar/v1\0".to_vec();
        self.encode(&mut bytes);
        Digest::hash(&bytes)
    }
    fn encode(&self, bytes: &mut Vec<u8>) {
        encode_text(bytes, self.zone_rules.as_str());
        bytes.extend_from_slice(self.rule_revision.as_bytes());
        bytes.extend_from_slice(
            &self
                .local_day_boundary
                .millis_since_midnight()
                .to_be_bytes(),
        );
        bytes.push(match self.boundary_resolution {
            LocalResolution::RequireOffset => 0,
            LocalResolution::EarlierOccurrence => 1,
            LocalResolution::LaterOccurrence => 2,
            LocalResolution::FirstValidInstantAfterGap => 3,
        });
    }
}

pub trait CalendarArithmetic {
    fn operating_day(
        &self,
        at: UtcMillis,
        calendar: &OperatingCalendar,
    ) -> Result<CivilDate, CalendarFault>;
    fn resolve_local(
        &self,
        local: LocalDateTime,
        calendar: &OperatingCalendar,
        evidence: LocalTimeEvidence,
    ) -> Result<UtcMillis, CalendarFault>;
}

/// Stated civil provenance. Deliberately has no ordering by local fields.
///
/// ```compile_fail,E0369
/// use frr_core::time::CivilInstant;
/// fn before(a: CivilInstant, b: CivilInstant) -> bool { a < b }
/// ```
///
/// Control differing only in the compared type (resolved `UtcMillis` is
/// ordered, so the `compile_fail` above fails solely because `CivilInstant`
/// has no local-field ordering; stable rustdoc does not check error codes):
///
/// ```
/// use frr_core::time::{CivilInstant, UtcMillis};
/// fn before(a: UtcMillis, b: UtcMillis) -> bool { a < b }
/// let _ = core::any::type_name::<CivilInstant>();
/// assert!(before(UtcMillis::new(1), UtcMillis::new(2)));
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CivilInstant {
    local: LocalDateTime,
    zone: ZoneRulesId,
    zone_rules: ContentHash,
    evidence: LocalTimeEvidence,
}
impl CivilInstant {
    pub fn new(
        local: LocalDateTime,
        zone: ZoneRulesId,
        zone_rules: ContentHash,
        evidence: LocalTimeEvidence,
    ) -> Self {
        Self {
            local,
            zone,
            zone_rules,
            evidence,
        }
    }
    pub const fn local(&self) -> LocalDateTime {
        self.local
    }
    pub fn zone(&self) -> &ZoneRulesId {
        &self.zone
    }
    pub const fn zone_rules(&self) -> ContentHash {
        self.zone_rules
    }
    pub const fn evidence(&self) -> LocalTimeEvidence {
        self.evidence
    }
    pub fn resolve(
        &self,
        arithmetic: &impl CalendarArithmetic,
        calendar: &OperatingCalendar,
    ) -> Result<UtcMillis, CalendarFault> {
        if self.zone != calendar.zone_rules {
            return Err(CalendarFault::UnknownZoneRules);
        }
        if self.zone_rules != calendar.rule_revision {
            return Err(CalendarFault::OutsideRuleRevision);
        }
        arithmetic.resolve_local(self.local, calendar, self.evidence)
    }
}

/// The new offset applies at `at`, including the transition millisecond.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneTransition {
    pub at: UtcMillis,
    pub seconds_east: i32,
}

/// A complete transition sequence for the explicit half-open UTC support.
/// Offsets retain second precision; a source's minute offset cannot erase a
/// historical second-level offset.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "ZoneRulesWire")]
pub struct ZoneRules {
    zone: ZoneRulesId,
    from: UtcMillis,
    to: UtcMillis,
    initial_seconds_east: i32,
    transitions: Vec<ZoneTransition>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ZoneRulesWire {
    zone: ZoneRulesId,
    from: UtcMillis,
    to: UtcMillis,
    initial_seconds_east: i32,
    transitions: Vec<ZoneTransition>,
}
impl TryFrom<ZoneRulesWire> for ZoneRules {
    type Error = CalendarRuleError;
    fn try_from(v: ZoneRulesWire) -> Result<Self, Self::Error> {
        Self::new(v.zone, v.from, v.to, v.initial_seconds_east, v.transitions)
    }
}
impl ZoneRules {
    pub fn new(
        zone: ZoneRulesId,
        from: UtcMillis,
        to: UtcMillis,
        initial_seconds_east: i32,
        transitions: Vec<ZoneTransition>,
    ) -> Result<Self, CalendarRuleError> {
        if from >= to {
            return Err(CalendarRuleError::EmptyCoverage);
        }
        check_offset(initial_seconds_east)?;
        let mut previous_at = from;
        let mut previous_offset = initial_seconds_east;
        for transition in &transitions {
            check_offset(transition.seconds_east)?;
            if transition.at <= from || transition.at >= to {
                return Err(CalendarRuleError::TransitionOutsideCoverage);
            }
            if transition.at <= previous_at {
                return Err(CalendarRuleError::TransitionOutOfOrder);
            }
            if transition.seconds_east == previous_offset {
                return Err(CalendarRuleError::RedundantTransition);
            }
            previous_at = transition.at;
            previous_offset = transition.seconds_east;
        }
        Ok(Self {
            zone,
            from,
            to,
            initial_seconds_east,
            transitions,
        })
    }
    pub fn zone(&self) -> &ZoneRulesId {
        &self.zone
    }
    pub const fn from(&self) -> UtcMillis {
        self.from
    }
    pub const fn to(&self) -> UtcMillis {
        self.to
    }
    pub fn transitions(&self) -> &[ZoneTransition] {
        &self.transitions
    }
    pub fn offset_at(&self, at: UtcMillis) -> Result<i32, CalendarFault> {
        if at < self.from || at >= self.to {
            return Err(CalendarFault::OutsideRuleRevision);
        }
        let index = self
            .transitions
            .partition_point(|transition| transition.at <= at);
        Ok(if index == 0 {
            self.initial_seconds_east
        } else {
            self.transitions[index - 1].seconds_east
        })
    }
    fn encode(&self, bytes: &mut Vec<u8>) {
        encode_text(bytes, self.zone.as_str());
        bytes.extend_from_slice(&self.from.to_bytes());
        bytes.extend_from_slice(&self.to.to_bytes());
        bytes.extend_from_slice(&self.initial_seconds_east.to_be_bytes());
        bytes.extend_from_slice(&(self.transitions.len() as u64).to_be_bytes());
        for transition in &self.transitions {
            bytes.extend_from_slice(&transition.at.to_bytes());
            bytes.extend_from_slice(&transition.seconds_east.to_be_bytes());
        }
    }
    fn resolve(
        &self,
        local: LocalDateTime,
        evidence: LocalTimeEvidence,
    ) -> Result<UtcMillis, CalendarFault> {
        let local_ms = nominal_millis(local);
        if local_ms - MAX_OFFSET_MS < i128::from(self.from.get())
            || local_ms + MAX_OFFSET_MS >= i128::from(self.to.get())
        {
            return Err(CalendarFault::OutsideRuleRevision);
        }
        let mut matches = Vec::new();
        let mut start = self.from;
        let mut offset = self.initial_seconds_east;
        let mut gap = None;
        for transition in &self.transitions {
            candidate(local_ms, start, transition.at, offset, &mut matches);
            let before = i128::from(transition.at.get()) + i128::from(offset) * 1000;
            let after =
                i128::from(transition.at.get()) + i128::from(transition.seconds_east) * 1000;
            if before <= local_ms && local_ms < after {
                gap.get_or_insert(transition.at);
            }
            start = transition.at;
            offset = transition.seconds_east;
        }
        candidate(local_ms, start, self.to, offset, &mut matches);
        if let LocalTimeEvidence::StatedOffset { minutes_east } = evidence {
            matches.retain(|(_, offset)| *offset == i32::from(minutes_east) * 60);
            return matches
                .first()
                .map(|&(at, _)| at)
                .ok_or(CalendarFault::NonexistentLocalTime);
        }
        match matches.as_slice() {
            [] => match (gap, evidence) {
                (
                    Some(at),
                    LocalTimeEvidence::Occurrence(LocalResolution::FirstValidInstantAfterGap),
                ) => Ok(at),
                _ => Err(CalendarFault::NonexistentLocalTime),
            },
            [(at, _)] => Ok(*at),
            many => match evidence {
                LocalTimeEvidence::Occurrence(LocalResolution::EarlierOccurrence) => Ok(many[0].0),
                LocalTimeEvidence::Occurrence(LocalResolution::LaterOccurrence) => {
                    Ok(many[many.len() - 1].0)
                }
                _ => Err(CalendarFault::AmbiguousLocalTime),
            },
        }
    }
}

/// Immutable, content-addressed rule revision. Input order is not identity.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "PinnedZoneRulesWire")]
pub struct PinnedZoneRules {
    source: ContentHash,
    zones: Vec<ZoneRules>,
    revision: Digest,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PinnedZoneRulesWire {
    source: ContentHash,
    zones: Vec<ZoneRules>,
    revision: Digest,
}
impl TryFrom<PinnedZoneRulesWire> for PinnedZoneRules {
    type Error = CalendarRuleError;
    fn try_from(v: PinnedZoneRulesWire) -> Result<Self, Self::Error> {
        let rules = Self::new(v.source, v.zones)?;
        if rules.revision != v.revision {
            return Err(CalendarRuleError::RevisionMismatch);
        }
        Ok(rules)
    }
}
impl PinnedZoneRules {
    pub fn new(source: ContentHash, mut zones: Vec<ZoneRules>) -> Result<Self, CalendarRuleError> {
        if zones.is_empty() {
            return Err(CalendarRuleError::EmptyRevision);
        }
        zones.sort_by(|a, b| a.zone.cmp(&b.zone));
        if zones.windows(2).any(|pair| pair[0].zone == pair[1].zone) {
            return Err(CalendarRuleError::DuplicateZone);
        }
        let mut bytes = b"frr-core/pinned-zone-rules/v1\0".to_vec();
        bytes.extend_from_slice(source.as_bytes());
        bytes.extend_from_slice(&(zones.len() as u64).to_be_bytes());
        for zone in &zones {
            zone.encode(&mut bytes);
        }
        Ok(Self {
            source,
            zones,
            revision: Digest::hash(&bytes),
        })
    }
    pub const fn revision(&self) -> Digest {
        self.revision
    }
    pub const fn source(&self) -> ContentHash {
        self.source
    }
    pub fn zones(&self) -> &[ZoneRules] {
        &self.zones
    }
    pub fn rules_for(&self, calendar: &OperatingCalendar) -> Result<&ZoneRules, CalendarFault> {
        if calendar.rule_revision != self.revision {
            return Err(CalendarFault::OutsideRuleRevision);
        }
        self.zones
            .binary_search_by(|zone| zone.zone.cmp(&calendar.zone_rules))
            .map(|index| &self.zones[index])
            .map_err(|_| CalendarFault::UnknownZoneRules)
    }
    /// This conversion is unambiguous, even at a fall-back transition.
    pub fn local_at(
        &self,
        at: UtcMillis,
        calendar: &OperatingCalendar,
    ) -> Result<LocalDateTime, CalendarFault> {
        let offset = self.rules_for(calendar)?.offset_at(at)?;
        local_from_nominal(i128::from(at.get()) + i128::from(offset) * 1000)
    }
    /// Resolved successive day boundaries. Equal boundaries (a skipped civil
    /// day) and backwards boundaries cannot describe an operating interval.
    pub fn operating_interval(
        &self,
        day: CivilDate,
        calendar: &OperatingCalendar,
    ) -> Result<(UtcMillis, UtcMillis), CalendarFault> {
        let next = day
            .checked_add_days(1)
            .map_err(|_| CalendarFault::OutsideRuleRevision)?;
        let evidence = LocalTimeEvidence::Occurrence(calendar.boundary_resolution);
        let from = self.resolve_local(
            LocalDateTime::new(day, calendar.local_day_boundary),
            calendar,
            evidence,
        )?;
        let to = self.resolve_local(
            LocalDateTime::new(next, calendar.local_day_boundary),
            calendar,
            evidence,
        )?;
        if from >= to {
            return Err(CalendarFault::NonexistentLocalTime);
        }
        Ok((from, to))
    }
    /// Elapsed milliseconds between two civil instants resolved under `calendar`
    /// on an admitted `scale` and `policy` (§32.4).
    ///
    /// Both endpoints resolve to `UtcMillis` before subtraction so DST transitions
    /// (such as a spring-forward 71.5 h demurrage window whose civil labels span
    /// 72.5 h) never distort elapsed time.
    pub fn elapsed_between(
        &self,
        start: &CivilInstant,
        end: &CivilInstant,
        calendar: &OperatingCalendar,
        scale: TimeScale,
        policy: ConversionPolicy,
    ) -> Result<i64, CalendarFault> {
        let from = start.resolve(self, calendar)?;
        let to = end.resolve(self, calendar)?;
        let resolved = scale
            .elapsed(from, to, policy)
            .map_err(|_| CalendarFault::UndeclaredScale)?;
        #[cfg(feature = "mut-calendar-elapsed-local-time")]
        let resolved = {
            // §39.6 planted potency mutant `mut-calendar-elapsed-local-time`
            // (BD-0013.2 test 5): subtract civil wall-clock labels instead of
            // the resolved UTC instants.
            let raw = nominal_millis(end.local()) - nominal_millis(start.local());
            eprintln!(
                "MUTANT_ACTIVATED: mut-calendar-elapsed-local-time (civil label diff {raw} ms instead of resolved {resolved} ms)"
            );
            i64::try_from(raw).map_err(|_| CalendarFault::OutsideRuleRevision)?
        };
        Ok(resolved)
    }
}
impl CalendarArithmetic for PinnedZoneRules {
    fn resolve_local(
        &self,
        local: LocalDateTime,
        calendar: &OperatingCalendar,
        evidence: LocalTimeEvidence,
    ) -> Result<UtcMillis, CalendarFault> {
        self.rules_for(calendar)?.resolve(local, evidence)
    }
    fn operating_day(
        &self,
        at: UtcMillis,
        calendar: &OperatingCalendar,
    ) -> Result<CivilDate, CalendarFault> {
        self.rules_for(calendar)?.offset_at(at)?;
        let at_ms = i128::from(at.get());
        let boundary_ms = i128::from(calendar.local_day_boundary.millis_since_midnight());
        // Every resolved boundary B(d), including an explicit gap resolution,
        // lies within MAX_OFFSET_MS of its nominal civil label L(d). Therefore
        // [B(d), B(d+1)) can contain at only if
        // at - DAY_MS - MAX_OFFSET_MS < L(d) <= at + MAX_OFFSET_MS.
        // This bounds the search to at most three days, even when a backwards
        // transition crosses midnight or the date line. Using local.date()
        // would lose an operating boundary that had already occurred.
        let first = (at_ms - DAY_MS - MAX_OFFSET_MS - boundary_ms).div_euclid(DAY_MS) + 1;
        let last = (at_ms + MAX_OFFSET_MS - boundary_ms).div_euclid(DAY_MS);
        let evidence = LocalTimeEvidence::Occurrence(calendar.boundary_resolution);
        let resolve_boundary = |day: i128| {
            let date = CivilDate::from_unix_day(
                i64::try_from(day).map_err(|_| CalendarFault::OutsideRuleRevision)?,
            )
            .map_err(|_| CalendarFault::OutsideRuleRevision)?;
            self.resolve_local(
                LocalDateTime::new(date, calendar.local_day_boundary),
                calendar,
                evidence,
            )
        };
        let mut found = None;
        for day in first..=last {
            let from = resolve_boundary(day);
            let to = resolve_boundary(day + 1);
            // A known endpoint may exclude an otherwise unresolved adjacent
            // interval. Never ignore an unresolved bound that could affect at.
            if from.is_ok_and(|from| at < from) || to.is_ok_and(|to| at >= to) {
                continue;
            }
            let from = from?;
            let to = to?;
            if from <= at && at < to {
                if found.is_some() {
                    return Err(CalendarFault::AmbiguousLocalTime);
                }
                found = Some(
                    CivilDate::from_unix_day(
                        i64::try_from(day).map_err(|_| CalendarFault::OutsideRuleRevision)?,
                    )
                    .map_err(|_| CalendarFault::OutsideRuleRevision)?,
                );
            }
        }
        found.ok_or(CalendarFault::OutsideRuleRevision)
    }
}

/// Effective-dated assignment evidence is part of the scenario identity.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "CalendarAssignmentWire")]
pub struct CalendarAssignment {
    location: String,
    purpose: String,
    from: UtcMillis,
    to: UtcMillis,
    calendar: OperatingCalendar,
    evidence: ContentHash,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CalendarAssignmentWire {
    location: String,
    purpose: String,
    from: UtcMillis,
    to: UtcMillis,
    calendar: OperatingCalendar,
    evidence: ContentHash,
}
impl TryFrom<CalendarAssignmentWire> for CalendarAssignment {
    type Error = CalendarRuleError;
    fn try_from(v: CalendarAssignmentWire) -> Result<Self, Self::Error> {
        Self::new(v.location, v.purpose, v.from, v.to, v.calendar, v.evidence)
    }
}
impl CalendarAssignment {
    pub fn new(
        location: impl Into<String>,
        purpose: impl Into<String>,
        from: UtcMillis,
        to: UtcMillis,
        calendar: OperatingCalendar,
        evidence: ContentHash,
    ) -> Result<Self, CalendarRuleError> {
        let location = location.into();
        let purpose = purpose.into();
        if from >= to || !valid_assignment_key(&location) || !valid_assignment_key(&purpose) {
            return Err(CalendarRuleError::InvalidAssignment);
        }
        Ok(Self {
            location,
            purpose,
            from,
            to,
            calendar,
            evidence,
        })
    }
    pub fn location(&self) -> &str {
        &self.location
    }
    pub fn purpose(&self) -> &str {
        &self.purpose
    }
    pub const fn from(&self) -> UtcMillis {
        self.from
    }
    pub const fn to(&self) -> UtcMillis {
        self.to
    }
    pub fn calendar(&self) -> &OperatingCalendar {
        &self.calendar
    }
    pub const fn evidence(&self) -> ContentHash {
        self.evidence
    }
    fn encode(&self, bytes: &mut Vec<u8>) {
        encode_text(bytes, &self.location);
        encode_text(bytes, &self.purpose);
        bytes.extend_from_slice(&self.from.to_bytes());
        bytes.extend_from_slice(&self.to.to_bytes());
        self.calendar.encode(bytes);
        bytes.extend_from_slice(self.evidence.as_bytes());
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MissingCalendarAssignment;
impl fmt::Display for MissingCalendarAssignment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("no calendar is assigned to this exact location, purpose and effective instant")
    }
}
impl std::error::Error for MissingCalendarAssignment {}

/// Exact location/purpose lookup. Country and neighbouring-location fallback
/// are deliberately absent; choosing a mapping requires assignment evidence.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Vec<CalendarAssignment>", into = "Vec<CalendarAssignment>")]
pub struct CalendarAssignments(Vec<CalendarAssignment>);
impl CalendarAssignments {
    pub fn new(mut assignments: Vec<CalendarAssignment>) -> Result<Self, CalendarRuleError> {
        assignments.sort_by(|a, b| {
            (&a.location, &a.purpose, a.from).cmp(&(&b.location, &b.purpose, b.from))
        });
        if assignments.windows(2).any(|pair| {
            pair[0].location == pair[1].location
                && pair[0].purpose == pair[1].purpose
                && pair[0].to > pair[1].from
        }) {
            return Err(CalendarRuleError::OverlappingAssignments);
        }
        Ok(Self(assignments))
    }
    fn exact_assignment_at(
        &self,
        location: &str,
        purpose: &str,
        at: UtcMillis,
    ) -> Option<&CalendarAssignment> {
        let key = (location, purpose, at);
        let index = self
            .0
            .partition_point(|row| (row.location.as_str(), row.purpose.as_str(), row.from) <= key);
        let row = index.checked_sub(1).and_then(|index| self.0.get(index))?;
        (row.location == location && row.purpose == purpose && row.from <= at && at < row.to)
            .then_some(row)
    }
    pub fn assignment_at(
        &self,
        location: &str,
        purpose: &str,
        at: UtcMillis,
    ) -> Result<&CalendarAssignment, MissingCalendarAssignment> {
        let found = self.exact_assignment_at(location, purpose, at);
        #[cfg(feature = "mut-calendar-country-level-assignment")]
        let found = found.or_else(|| {
            // §39.6 planted potency mutant `mut-calendar-country-level-assignment`
            // (BD-0013.2 test 3): fall back from a locality key (`CC/Locality`)
            // to a country-level row (`CC`).
            let (country, _) = location.split_once('/')?;
            let row = self.exact_assignment_at(country, purpose, at)?;
            eprintln!(
                "MUTANT_ACTIVATED: mut-calendar-country-level-assignment (fell back from {location:?} to country {country:?})"
            );
            Some(row)
        });
        found.ok_or(MissingCalendarAssignment)
    }
    pub fn digest(&self) -> Digest {
        let mut bytes = b"frr-core/calendar-assignments/v1\0".to_vec();
        bytes.extend_from_slice(&(self.0.len() as u64).to_be_bytes());
        for row in &self.0 {
            row.encode(&mut bytes);
        }
        Digest::hash(&bytes)
    }
}
impl TryFrom<Vec<CalendarAssignment>> for CalendarAssignments {
    type Error = CalendarRuleError;
    fn try_from(rows: Vec<CalendarAssignment>) -> Result<Self, Self::Error> {
        Self::new(rows)
    }
}
impl From<CalendarAssignments> for Vec<CalendarAssignment> {
    fn from(rows: CalendarAssignments) -> Self {
        rows.0
    }
}

fn check_offset(offset: i32) -> Result<(), CalendarRuleError> {
    if !(-MAX_OFFSET_SECONDS..=MAX_OFFSET_SECONDS).contains(&offset) {
        Err(CalendarRuleError::OffsetOutOfRange)
    } else {
        Ok(())
    }
}
fn nominal_millis(local: LocalDateTime) -> i128 {
    i128::from(local.date().days_since_unix_epoch()) * DAY_MS
        + i128::from(local.time().millis_since_midnight())
}
fn local_from_nominal(millis: i128) -> Result<LocalDateTime, CalendarFault> {
    let day =
        i64::try_from(millis.div_euclid(DAY_MS)).map_err(|_| CalendarFault::OutsideRuleRevision)?;
    let date = CivilDate::from_unix_day(day).map_err(|_| CalendarFault::OutsideRuleRevision)?;
    let ms = millis.rem_euclid(DAY_MS) as u32;
    let time = LocalTime::new(
        (ms / 3_600_000) as u8,
        (ms / 60_000 % 60) as u8,
        (ms / 1000 % 60) as u8,
        (ms % 1000) as u16,
    )
    .map_err(|_| CalendarFault::OutsideRuleRevision)?;
    Ok(LocalDateTime::new(date, time))
}
fn candidate(
    local_ms: i128,
    from: UtcMillis,
    to: UtcMillis,
    offset: i32,
    matches: &mut Vec<(UtcMillis, i32)>,
) {
    let at = local_ms - i128::from(offset) * 1000;
    if i128::from(from.get()) <= at && at < i128::from(to.get()) {
        // The enclosing i64 support checked the narrowed value.
        matches.push((UtcMillis::new(at as i64), offset));
    }
}
fn encode_text(bytes: &mut Vec<u8>, value: &str) {
    bytes.extend_from_slice(&(value.len() as u64).to_be_bytes());
    bytes.extend_from_slice(value.as_bytes());
}
fn valid_assignment_key(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 512
        && value.trim() == value
        && !value.chars().any(char::is_control)
}
