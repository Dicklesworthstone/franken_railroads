//! BD-0033, §11.5. A comparison measures agreement between public copies.
//! It does not confer admission, identify a successor, or qualify a forecast.
//!
//! Freeze from a primary and registered mirror pins. Only then can a reader
//! open the mirror. The primary defines the denominator, including rows
//! absent from the mirror. Mirrors with no primary series are reported
//! separately for independent admission, never spliced into history.
mod amount;
#[cfg(feature = "fixture-adapter")]
pub mod fixtures;
pub mod identity;
mod rows;
mod snapshot;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU16;

use frr_core::{Digest, quantity::Rational, time::CivilDate};
use serde::Serialize;

use crate::{
    CommittedSnapshots, SnapshotId, agtransport,
    ep724::{CellKey, Days, ReportKind, ValueState},
    portal::{self, TypedDates},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Frame,
    Backfill,
    Source,
    Interpretation,
    Ambiguous,
    Quantity,
    Encoding,
}

/// A source with an EP 724 comparison role. No Calibrate or PUWS source
/// can be constructed here. Portal item numbers refer to the railroad layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Mirror(&'static str);

impl Mirror {
    pub fn new(src: &str) -> Result<Self, Fault> {
        if src == portal::SOURCE {
            return Ok(Self(portal::SOURCE));
        }
        agtransport::mirrors()
            .find(|d| d.src == src)
            .map(|d| Self(d.src))
            .ok_or(Fault::Source)
    }
    pub fn source(self) -> &'static str {
        self.0
    }
    fn covers(self, item: u8) -> bool {
        if self.0 == portal::SOURCE {
            return true;
        }
        agtransport::dataset(self.0).is_some_and(|d| d.role == agtransport::Role::Mirror { item })
    }
}

/// The filing is a matching bucket only. Keep the actual period of
/// each observation and compare its coverage independently.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Series {
    pub reporter: String,
    pub item: u8,
    pub label: String,
    pub component: String,
    pub occurrence: u16,
    pub segment: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Slot {
    pub series: Series,
    pub filing: CivilDate,
}

/// The source key is never overwritten by its crosswalk representation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Reading {
    pub key: CellKey,
    pub value: ValueState,
    pub gap: Option<Days>,
    pub typed_dates: Option<TypedDates>,
    pub unit: String,
    pub definition_known: bool,
    pub explained: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Clock {
    pub filing: CivilDate,
    pub explained: bool,
}

/// A rule applies only to the named mirror and item. An absent rule
/// requires exact agreement. Never estimate a tolerance from differences.
#[derive(Clone, Debug)]
pub struct Plan {
    pub primary: SnapshotId,
    pub carrier_filing: Option<Clock>,
    pub mirrors: BTreeMap<Mirror, SnapshotId>,
    pub minimum: NonZeroU16,
    pub bounds: BTreeMap<Mirror, BTreeMap<u8, Rational>>,
    /// The portal states an analytics week, not a submission date.
    /// Explicitly witness the filing associated with each such week.
    pub portal_calendar: BTreeMap<Days, Clock>,
}

impl Plan {
    pub fn new(primary: SnapshotId, mirrors: BTreeMap<Mirror, SnapshotId>) -> Self {
        Self {
            primary,
            mirrors,
            minimum: NonZeroU16::new(4).unwrap(),
            carrier_filing: None,
            bounds: BTreeMap::new(),
            portal_calendar: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Stamp {
    pub snapshot: SnapshotId,
    pub parser: Digest,
    pub table: Digest,
}

type Readings = BTreeMap<Slot, Reading>;

struct Edition {
    stamp: Stamp,
    readings: Readings,
}

pub struct Frame {
    id: Digest,
    cut: Digest,
    plan: Plan,
    primary: Edition,
}

fn hash(domain: &str, value: impl Serialize) -> Result<Digest, Fault> {
    serde_json::to_vec(&(domain, value))
        .map(|b| Digest::hash(&b))
        .map_err(|_| Fault::Encoding)
}

impl Frame {
    /// Resolve the primary and mirror registrations before examining
    /// mirror values. All selections are immutable after this call.
    pub fn freeze(store: &CommittedSnapshots, plan: Plan) -> Result<Self, Fault> {
        let primary = snapshot::primary(store, &plan)?;
        let versions = snapshot::registrations(store, &plan)?;
        Self::bind(plan, primary, versions)
    }

    fn bind(
        plan: Plan,
        primary: Edition,
        versions: BTreeMap<Mirror, Digest>,
    ) -> Result<Self, Fault> {
        if plan.mirrors.is_empty()
            || plan.primary != primary.stamp.snapshot
            || !plan.mirrors.keys().eq(versions.keys())
            || plan.bounds.iter().any(|(m, b)| {
                !plan.mirrors.contains_key(m)
                    || b.iter().any(|(&i, &v)| {
                        !(1..=11).contains(&i) || !m.covers(i) || v < Rational::ZERO
                    })
            })
            || plan.portal_calendar.keys().any(|d| d.start >= d.end)
        {
            return Err(Fault::Frame);
        }
        let cut = hash("frr.ep724.cut/v1", (primary.stamp, &plan.mirrors, versions))?;
        // Map keys that are records are encoded as sorted pairs, not
        // strings. The actual coverage is part of the expected cell key.
        let calendar: Vec<_> = plan.portal_calendar.iter().collect();
        let expected: Vec<_> = primary
            .readings
            .iter()
            .map(|(k, v)| (k, &v.key, v.gap, &v.unit, v.definition_known, v.explained))
            .collect();
        let id = hash(
            "frr.ep724.frame/v1",
            (
                cut,
                // A new caption crosswalk or scale interpretation must
                // not silently change the meaning of an old frame ID.
                Digest::hash(include_bytes!("xwalk/rows.rs")),
                Digest::hash(include_bytes!("xwalk/snapshot.rs")),
                Digest::hash(include_bytes!("xwalk/amount.rs")),
                plan.minimum,
                &plan.bounds,
                plan.carrier_filing,
                calendar,
                expected,
            ),
        )?;
        Ok(Self {
            id,
            cut,
            plan,
            primary,
        })
    }

    pub fn id(&self) -> Digest {
        self.id
    }
    pub fn cut(&self) -> Digest {
        self.cut
    }
    pub fn primary(&self) -> Stamp {
        self.primary.stamp
    }
    pub fn mirrors(&self) -> &BTreeMap<Mirror, SnapshotId> {
        &self.plan.mirrors
    }
    pub fn minimum(&self) -> u16 {
        self.plan.minimum.get()
    }
}

/// A different observed snapshot can be inspected as revision drift.
/// It does not move the frozen cut and can never earn a substitution.
pub fn compare(
    frame: Option<&Frame>,
    store: &CommittedSnapshots,
    mirror: Mirror,
    observed: SnapshotId,
) -> Result<Receipt, Fault> {
    let frame = frame.ok_or(Fault::Frame)?;
    if !frame.plan.mirrors.contains_key(&mirror) {
        return Err(Fault::Frame);
    }
    let input = snapshot::mirror(store, mirror, observed, &frame.plan.portal_calendar)?;
    frame.evaluate(mirror, input)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Status {
    Equal,
    Divergent,
    Missing,
    Noncomparable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Reason {
    Absent,
    Withheld,
    Revision,
    Definition,
    Unit,
    Period,
    Coverage,
    UnexplainedTime,
    OutsideBound,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Deadline {
    /// A compatible reporting basis says nothing about the release clock.
    NeedsReleaseClock,
    Unresolved,
}

#[derive(Debug, Serialize)]
pub struct Cell {
    pub id: Digest,
    pub slot: Slot,
    pub primary: Reading,
    pub mirror: Option<Reading>,
    pub status: Status,
    pub reason: Option<Reason>,
    pub deadline: Deadline,
    pub bound: Rational,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Class {
    Pass,
    Divergent,
    InsufficientOverlap,
    NoLegacySeries,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub expected: u64,
    pub comparable: u64,
    pub equal: u64,
    pub divergent: u64,
    pub missing: u64,
    pub noncomparable: u64,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Summary {
    pub class: Class,
    pub counts: Counts,
    pub comparable_weeks: usize,
    pub eligible_primary: u64,
    pub withheld: u64,
    pub discontinuities: u64,
}

#[derive(Default)]
struct Tally {
    counts: Counts,
    weeks: BTreeSet<i64>,
    eligible: u64,
    withheld: u64,
    discontinuities: u64,
}

fn withheld(r: &Reading) -> bool {
    matches!(r.value, ValueState::Blank | ValueState::Missing { .. })
}

impl Tally {
    fn add(&mut self, cell: &Cell) {
        let c = &mut self.counts;
        c.expected += 1;
        self.eligible += u64::from(
            !withheld(&cell.primary) && cell.primary.explained && cell.primary.definition_known,
        );
        self.withheld +=
            u64::from(withheld(&cell.primary) || cell.mirror.as_ref().is_some_and(withheld));
        match cell.status {
            Status::Missing => c.missing += 1,
            Status::Noncomparable => {
                c.noncomparable += 1;
                self.discontinuities += 1;
            }
            Status::Equal | Status::Divergent => {
                c.comparable += 1;
                if cell.status == Status::Equal {
                    c.equal += 1
                } else {
                    c.divergent += 1
                }
                // Only the sample-size screen groups weeks. Two reporters
                // starting one day apart share six days of observation.
                // Never double-count them or a later restatement. Pairwise
                // equality still requires exactly the same period and basis.
                if cell.primary.key.kind == ReportKind::Weekly {
                    self.weeks.insert(rows::reporting_week(&cell.primary.key));
                }
            }
        }
    }

    fn summary(self, minimum: u16) -> Summary {
        let c = self.counts;
        let class = if c.expected == 0 {
            Class::NoLegacySeries
        } else if self.weeks.len() < usize::from(minimum) {
            Class::InsufficientOverlap
        } else if u128::from(c.equal) * 100 >= u128::from(c.comparable) * 95 {
            Class::Pass
        } else {
            Class::Divergent
        };
        Summary {
            class,
            counts: c,
            comparable_weeks: self.weeks.len(),
            eligible_primary: self.eligible,
            withheld: self.withheld,
            discontinuities: self.discontinuities,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub frame: Digest,
    pub cut: Digest,
    pub source: Mirror,
    pub primary: Stamp,
    pub observed: Stamp,
    pub minimum: u16,
    /// The consolidated workbook also contains §1250.3 gateway metrics.
    /// Their item numbers overlap §1250.2 but have unrelated definitions.
    pub chicago_gateway_cells: usize,
    pub overall: Summary,
    pub metrics: BTreeMap<u8, Summary>,
    pub series: Vec<(Series, Summary)>,
    pub rows: Vec<Cell>,
    /// Cell versions outside the primary. A new segment or a new reporter
    /// can seek independent admission. This list grants no continuity.
    pub independent: Vec<(Slot, Reading)>,
}

/// No deserialize constructor. Reopening serialized evidence compares
/// canonical bytes with a fresh run before resolving a cell.
#[derive(Debug)]
pub struct Receipt {
    report: Report,
    digest: Digest,
}

impl Receipt {
    pub fn report(&self) -> &Report {
        &self.report
    }
    pub fn digest(&self) -> Digest {
        self.digest
    }

    pub fn canonical_bytes(&self) -> Result<Vec<u8>, Fault> {
        serde_json::to_vec(&("frr.ep724.parity/v1", &self.report)).map_err(|_| Fault::Encoding)
    }

    /// Every observation in the interpretation, once. An unmatched
    /// successor may have been borrowed to explain one or more definition
    /// changes. Its original row remains in the independent inventory.
    pub fn observations(&self) -> impl Iterator<Item = &Reading> {
        self.report
            .rows
            .iter()
            .filter_map(|cell| {
                let observed = cell.mirror.as_ref()?;
                (observed.key.segment == cell.slot.series.segment).then_some(observed)
            })
            .chain(self.report.independent.iter().map(|(_, row)| row))
    }

    pub fn substitute(&self, approved_cut: Digest, cell: Digest) -> Result<&Reading, Fault> {
        self.report
            .rows
            .iter()
            .find(|r| r.id == cell && approved_cut == self.report.cut && r.status == Status::Equal)
            .and_then(|r| r.mirror.as_ref())
            .ok_or(Fault::Backfill)
    }
}

impl Frame {
    pub fn reopen(
        &self,
        store: &CommittedSnapshots,
        source: Mirror,
        bytes: &[u8],
    ) -> Result<Receipt, Fault> {
        let &snapshot = self.plan.mirrors.get(&source).ok_or(Fault::Frame)?;
        let receipt = compare(Some(self), store, source, snapshot)?;
        if Digest::hash(bytes) != receipt.digest() || bytes != receipt.canonical_bytes()? {
            return Err(Fault::Backfill);
        }
        Ok(receipt)
    }

    fn evaluate(&self, source: Mirror, edition: Edition) -> Result<Receipt, Fault> {
        let pinned = self.plan.mirrors.get(&source).ok_or(Fault::Frame)?;
        let correct_cut = *pinned == edition.stamp.snapshot;
        let mut overall = Tally::default();
        let mut metrics = BTreeMap::<u8, Tally>::new();
        let mut series = BTreeMap::<Series, Tally>::new();
        let mut rows = Vec::new();
        let mut observations = edition.readings;
        // Match an altered definition only to explain a discontinuity.
        // Keep that successor in the independent set, too.
        let mut segments = BTreeMap::new();
        for slot in observations.keys() {
            if self.primary.readings.contains_key(slot) {
                // Reserve exact matches before looking for changes in
                // definition, even when that primary sorts later.
                continue;
            }
            let mut group = slot.clone();
            group.series.segment = 0;
            segments
                .entry(group)
                .and_modify(|s| *s = None)
                .or_insert(Some(slot.clone()));
        }
        let mut chicago_gateway_cells = 0;
        for (slot, primary) in &self.primary.readings {
            // These mirrors and the Railroad portal layout cover §1250.2.
            // A gateway car count must never become a missing speed or
            // dwell observation. Keep its count and the full primary stamp.
            if primary.key.reporter == crate::ep724::CHICAGO {
                chicago_gateway_cells += 1;
                continue;
            }
            let item = slot.series.item;
            if !source.covers(item) {
                continue;
            }
            let bound = self
                .plan
                .bounds
                .get(&source)
                .and_then(|b| b.get(&item))
                .copied()
                .unwrap_or(Rational::ZERO);
            let mirror = observations.remove(slot).or_else(|| {
                let mut group = slot.clone();
                group.series.segment = 0;
                let other = segments.get(&group)?.as_ref()?;
                observations.get(other).cloned()
            });
            let (status, reason) = outcome(primary, mirror.as_ref(), correct_cut, bound)?;
            let deadline = if !primary.explained
                || mirror.as_ref().is_some_and(|r| {
                    !r.explained || r.typed_dates.is_some() || r.key.period != primary.key.period
                }) {
                Deadline::Unresolved
            } else {
                Deadline::NeedsReleaseClock
            };
            let cell = Cell {
                id: hash("frr.ep724.cell/v1", (self.id, source, slot))?,
                slot: slot.clone(),
                primary: primary.clone(),
                mirror,
                status,
                reason,
                deadline,
                bound,
            };
            overall.add(&cell);
            metrics.entry(item).or_default().add(&cell);
            series.entry(slot.series.clone()).or_default().add(&cell);
            rows.push(cell);
        }
        let minimum = self.minimum();
        for slot in observations.keys() {
            series.entry(slot.series.clone()).or_default();
            metrics.entry(slot.series.item).or_default();
        }
        let report = Report {
            frame: self.id,
            cut: self.cut,
            minimum,
            source,
            primary: self.primary.stamp,
            observed: edition.stamp,
            chicago_gateway_cells,
            overall: overall.summary(minimum),
            metrics: metrics
                .into_iter()
                .map(|(k, v)| (k, v.summary(minimum)))
                .collect(),
            series: series
                .into_iter()
                .map(|(k, v)| (k, v.summary(minimum)))
                .collect(),
            rows,
            independent: observations.into_iter().collect(),
        };
        let digest = hash("frr.ep724.parity/v1", &report)?;
        Ok(Receipt { report, digest })
    }
}

fn outcome(
    a: &Reading,
    b: Option<&Reading>,
    pinned: bool,
    bound: Rational,
) -> Result<(Status, Option<Reason>), Fault> {
    let Some(b) = b else {
        return Ok((Status::Missing, Some(Reason::Absent)));
    };
    let mismatch = if !pinned {
        Some(Reason::Revision)
    } else if !a.explained || !b.explained {
        Some(Reason::UnexplainedTime)
    } else if a.key.kind != b.key.kind
        || a.key.period != b.key.period
        || a.typed_dates != b.typed_dates
    {
        Some(Reason::Period)
    } else if a.gap != b.gap {
        Some(Reason::Coverage)
    } else if a.unit != b.unit {
        Some(Reason::Unit)
    } else if !a.definition_known || !b.definition_known || a.key.segment != b.key.segment {
        Some(Reason::Definition)
    } else {
        None
    };
    if mismatch.is_some() {
        return Ok((Status::Noncomparable, mismatch));
    }
    if withheld(a) || withheld(b) {
        return Ok((Status::Missing, Some(Reason::Withheld)));
    }
    if amount::within(&a.value, &b.value, bound)? {
        Ok((Status::Equal, None))
    } else {
        Ok((Status::Divergent, Some(Reason::OutsideBound)))
    }
}
