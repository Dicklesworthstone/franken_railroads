//! Two opposing exogenous train movements on one single-track inference corridor.
//! Endpoints have off-corridor staging space. A siding's declared usable length
//! excludes its fouling limits. This model has one constant speed per consist.
use crate::{GeneratedTopology, LinkKind};
use frr_core::{quantity::Mm, time::Tick};
use frr_net_schema::{AnchorId, Graph, LinkId, Measure, SpanRef, TrackSlot};
use std::collections::{BTreeMap, BTreeSet};

mod dwells;
pub use dwells::RouteDwell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Train {
    pub length: Mm,
    pub ready: Tick,
    pub speed_mm_per_s: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Passage {
    pub span: SpanRef,
    pub from: AnchorId,
    pub to: AnchorId,
    /// Head enters, head reaches the far limit, and rear clears it.
    /// Dwells at the far limit can delay clearance.
    pub enter: Tick,
    pub exit: Tick,
    pub clear: Tick,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timetable {
    pub east: Vec<Passage>,
    pub west: Vec<Passage>,
    pub siding: LinkId,
    pub east_uses_siding: bool,
}

/// Two terminal-to-terminal runs whose full occupations do not overlap.
/// Both use the mainline; no passing place is named or implied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequentialTimetable {
    pub east: Vec<Passage>,
    pub west: Vec<Passage>,
}

/// Either a genuine passing meet or two disjoint mainline services.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceTimetable {
    Meet(Timetable),
    Sequential(SequentialTimetable),
}

impl ServiceTimetable {
    pub fn east(&self) -> &[Passage] {
        match self {
            Self::Meet(t) => &t.east,
            Self::Sequential(t) => &t.east,
        }
    }

    pub fn west(&self) -> &[Passage] {
        match self {
            Self::Meet(t) => &t.west,
            Self::Sequential(t) => &t.west,
        }
    }

    pub fn meet(&self) -> Option<&Timetable> {
        match self {
            Self::Meet(t) => Some(t),
            Self::Sequential(_) => None,
        }
    }
}

impl From<Timetable> for ServiceTimetable {
    fn from(timetable: Timetable) -> Self {
        Self::Meet(timetable)
    }
}

/// Result over a finite, ordered roster of already drawn operating setups.
/// A successful table uses setup index `failures.len()`. An empty selection
/// means the roster was exhausted or its last failure was non-retryable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeetAttempts {
    pub rule: frr_core::ContentHash,
    pub failures: Vec<MeetError>,
    pub selected: Option<Timetable>,
}

impl MeetAttempts {
    /// Return true only when another operating setup should be tried.
    pub(super) fn record(&mut self, result: Result<Timetable, MeetError>) -> bool {
        match result {
            Ok(table) => {
                self.selected = Some(table);
                false
            }
            Err(error) => {
                let retry = matches!(error, MeetError::NoFeasibleMeet { .. });
                self.failures.push(error);
                retry
            }
        }
    }
}

pub(super) const MEET_RULE: &[u8] = b"frr.gen.meet.v1:ordered-setup-roster;retry-no-feasible-meet-only;shorter-to-siding;east-on-length-tie;single-speed-ceil-ms-per-link;rear-release-through-far-turnout;min-final-clear-then-link-id";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeetError {
    InvalidTrain,
    InvalidRoute,
    InvalidSpan(LinkId),
    InvalidSiding(LinkId),
    InvalidDwell {
        at: AnchorId,
        reason: &'static str,
    },
    NoFeasibleMeet {
        sidings_examined: usize,
        shorter: Mm,
    },
    Overflow,
}

impl std::fmt::Display for MeetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "corridor meet: {self:?}")
    }
}
impl std::error::Error for MeetError {}

#[derive(Clone, Copy)]
struct Leg {
    from: AnchorId,
    to: AnchorId,
    span: SpanRef,
}

impl Leg {
    fn reversed(self) -> Self {
        Self {
            from: self.to,
            to: self.from,
            ..self
        }
    }
}

struct Siding {
    entry: usize,
    exit: usize,
    leg: Leg,
    usable: Mm,
}

pub struct Corridor {
    main: Vec<Leg>,
    sidings: Vec<Siding>,
}

impl Corridor {
    /// Ordered main links start at origin and must form one simple path. Each
    /// named link has a single complete linear span beginning at zero. Each
    /// siding is a separate bypass link with two distinct anchors on that path.
    pub fn new(
        graph: &Graph,
        origin: AnchorId,
        main: &[LinkId],
        sidings: &[(LinkId, Mm)],
    ) -> Result<Self, MeetError> {
        if main.is_empty() {
            return Err(MeetError::InvalidRoute);
        }
        let mut spans = BTreeMap::new();
        for &span in graph.spans() {
            spans
                .entry(span.link().link)
                .and_modify(|entry| *entry = None)
                .or_insert(Some(span));
        }
        let read_leg = |id: LinkId| -> Result<Leg, MeetError> {
            let i = graph
                .edges()
                .binary_search_by_key(&id, |edge| edge.0)
                .map_err(|_| MeetError::InvalidSpan(id))?;
            let (_, from, to) = graph.edges()[i];
            let span = spans
                .get(&id)
                .copied()
                .flatten()
                .ok_or(MeetError::InvalidSpan(id))?;
            if !matches!(span.start(), Measure::Linear { s } if s == Mm::ZERO) || from == to {
                return Err(MeetError::InvalidSpan(id));
            }
            Ok(Leg { from, to, span })
        };

        let mut at = origin;
        let mut path = Vec::with_capacity(main.len());
        let mut positions = BTreeMap::from([(origin, 0)]);
        let mut used = BTreeSet::new();
        for &id in main {
            let mut leg = read_leg(id)?;
            if leg.to == at {
                leg = leg.reversed();
            }
            if leg.from != at
                || !used.insert(id)
                || positions.insert(leg.to, path.len() + 1).is_some()
            {
                return Err(MeetError::InvalidRoute);
            }
            at = leg.to;
            path.push(leg);
        }
        let mut bypasses = Vec::with_capacity(sidings.len());
        for &(id, usable) in sidings {
            let mut leg = read_leg(id)?;
            if !used.insert(id)
                || !matches!(leg.span.track(), TrackSlot::Siding(_))
                || usable > leg.span.length()
            {
                return Err(MeetError::InvalidSiding(id));
            }
            let mut left = *positions
                .get(&leg.from)
                .ok_or(MeetError::InvalidSiding(id))?;
            let mut right = *positions.get(&leg.to).ok_or(MeetError::InvalidSiding(id))?;
            if left > right {
                std::mem::swap(&mut left, &mut right);
                leg = leg.reversed();
            }
            bypasses.push(Siding {
                entry: left,
                exit: right,
                leg,
                usable,
            });
        }
        Ok(Self {
            main: path,
            sidings: bypasses,
        })
    }

    /// Use only the two terminal leads, spine and passing tracks. Customer
    /// work, dynamic occupancy, crew, brake and rights checks are separate.
    pub fn from_generated(world: &GeneratedTopology) -> Result<Self, MeetError> {
        let mut next = BTreeMap::new();
        let mut sidings = Vec::new();
        for link in &world.links {
            match link.kind {
                LinkKind::YardLead | LinkKind::Main | LinkKind::InterchangeLead => {
                    if next.insert(link.from, (link.id, link.to)).is_some() {
                        return Err(MeetError::InvalidRoute);
                    }
                }
                LinkKind::PassingSiding => sidings.push((link.id, link.length)),
                LinkKind::CustomerSpur => {}
            }
        }
        let mut route = Vec::with_capacity(next.len());
        let mut at = world.yard;
        while at != world.interchange {
            let (id, to) = next.remove(&at).ok_or(MeetError::InvalidRoute)?;
            route.push(id);
            at = to;
        }
        if !next.is_empty() {
            return Err(MeetError::InvalidRoute);
        }
        Self::new(&world.graph, world.yard, &route, &sidings)
    }

    /// Run one train along the ordered path supplied to `new`, with the same
    /// per-link time rounding and rear-clear geometry as opposing services.
    /// The endpoint has off-path staging space for the full train.
    pub fn schedule_one(&self, train: Train) -> Result<Vec<Passage>, MeetError> {
        if train.length == Mm::ZERO || train.speed_mm_per_s == 0 {
            return Err(MeetError::InvalidTrain);
        }
        Motion::new(train, &self.main)?.passages(&self.main)
    }

    /// Evaluate an explicitly bounded roster in order. Retrying advances to a
    /// new setup supplied by the caller's draw policy. Malformed inputs and
    /// arithmetic faults stop the search and retain all earlier failures.
    pub fn schedule_attempts(&self, roster: &[(Train, Train)]) -> MeetAttempts {
        let mut report = MeetAttempts {
            rule: frr_core::ContentHash::hash(MEET_RULE),
            failures: Vec::new(),
            selected: None,
        };
        for &(east, west) in roster {
            if !report.record(self.schedule(east, west)) {
                break;
            }
        }
        report
    }

    /// Run independently when either train clears the whole corridor before
    /// the other enters it. Otherwise retain the existing passing-meet policy.
    /// Departure readiness is never delayed to manufacture this separation.
    pub fn schedule_services(
        &self,
        east: Train,
        west: Train,
    ) -> Result<ServiceTimetable, MeetError> {
        for train in [east, west] {
            if train.length == Mm::ZERO || train.speed_mm_per_s == 0 {
                return Err(MeetError::InvalidTrain);
            }
        }
        let east_path = Motion::new(east, &self.main)?.passages(&self.main)?;
        let mut west_route = self.main.clone();
        reverse(&mut west_route);
        let west_path = Motion::new(west, &west_route)?.passages(&west_route)?;
        if east_path.last().unwrap().clear <= west_path[0].enter
            || west_path.last().unwrap().clear <= east_path[0].enter
        {
            return Ok(ServiceTimetable::Sequential(SequentialTimetable {
                east: east_path,
                west: west_path,
            }));
        }
        self.schedule(east, west).map(ServiceTimetable::Meet)
    }

    /// Pick the earliest final rear clearance among feasible passing places,
    /// breaking ties by stable link identity. The shorter consist takes the
    /// siding; equally long consists put the eastbound train in the siding.
    pub fn schedule(&self, east: Train, west: Train) -> Result<Timetable, MeetError> {
        for train in [east, west] {
            if train.length == Mm::ZERO || train.speed_mm_per_s == 0 {
                return Err(MeetError::InvalidTrain);
            }
        }
        let east_holds = east.length <= west.length;
        let (short, long) = if east_holds {
            (east, west)
        } else {
            (west, east)
        };
        let mut best = None;
        let mut overflow = false;
        for siding in self.sidings.iter().filter(|s| s.usable >= short.length) {
            let result = match self.at_siding(siding, short, long, east_holds) {
                Ok(result) => result,
                Err(MeetError::Overflow) => {
                    overflow = true;
                    continue;
                }
                Err(error) => return Err(error),
            };
            let score = (
                result
                    .east
                    .last()
                    .unwrap()
                    .clear
                    .max(result.west.last().unwrap().clear),
                result.siding,
            );
            if best.as_ref().is_none_or(|(previous, _)| score < *previous) {
                best = Some((score, result));
            }
        }
        best.map(|(_, winner)| winner).ok_or(if overflow {
            MeetError::Overflow
        } else {
            MeetError::NoFeasibleMeet {
                sidings_examined: self.sidings.len(),
                shorter: short.length,
            }
        })
    }

    fn at_siding(
        &self,
        siding: &Siding,
        short: Train,
        long: Train,
        east_holds: bool,
    ) -> Result<Timetable, MeetError> {
        let n = self.main.len();
        let mut relief = self.main[..siding.entry].to_vec();
        relief.push(siding.leg);
        relief.extend_from_slice(&self.main[siding.exit..]);
        let mut through = self.main.clone();
        let (park, approach, far) = if east_holds {
            reverse(&mut through);
            (siding.entry + 1, n - siding.exit, n - siding.entry)
        } else {
            reverse(&mut relief);
            (n - siding.exit + 1, siding.entry, siding.exit)
        };
        let mut held = Motion::new(short, &relief)?;
        let mut passing = Motion::new(long, &through)?;
        // Hold the through train at its entry until the shorter train fits
        // completely inside the siding. Then hold that shorter train until
        // the through train's rear is beyond the opposing turnout.
        passing.wait_until(approach, held.arrivals[park])?;
        let release = passing.rear_at(far)?;
        held.wait_until(park, release)?;
        let parked = held.passages(&relief)?;
        let passing = passing.passages(&through)?;
        let (east, west) = if east_holds {
            (parked, passing)
        } else {
            (passing, parked)
        };
        Ok(Timetable {
            east,
            west,
            siding: siding.leg.span.link().link,
            east_uses_siding: east_holds,
        })
    }
}

fn reverse(legs: &mut [Leg]) {
    legs.reverse();
    for leg in legs {
        *leg = leg.reversed();
    }
}

/// Cumulative distance and free-running head-arrival times. A single optional
/// hold is applied in distance space: even a tail several links behind remains
/// in its block when the front stops. The final link clears into terminal storage.
struct Motion {
    train: Train,
    distance: Vec<u128>,
    arrivals: Vec<i128>,
    hold: usize,
    delay: i128,
}

fn duration(mm: u128, speed: u64) -> Result<i128, MeetError> {
    let scaled = mm.checked_mul(1000).ok_or(MeetError::Overflow)?;
    scaled
        .div_ceil(u128::from(speed))
        .try_into()
        .map_err(|_| MeetError::Overflow)
}

impl Motion {
    fn new(train: Train, legs: &[Leg]) -> Result<Self, MeetError> {
        let mut distance = vec![0u128];
        let mut arrivals = vec![i128::from(train.ready.get())];
        for leg in legs {
            let mm = u128::from(leg.span.length().get());
            let next = distance
                .last()
                .unwrap()
                .checked_add(mm)
                .ok_or(MeetError::Overflow)?;
            let arrival = arrivals
                .last()
                .unwrap()
                .checked_add(duration(mm, train.speed_mm_per_s)?)
                .ok_or(MeetError::Overflow)?;
            distance.push(next);
            arrivals.push(arrival);
        }
        Ok(Self {
            train,
            distance,
            arrivals,
            hold: 0,
            delay: 0,
        })
    }
    fn wait_until(&mut self, index: usize, release: i128) -> Result<(), MeetError> {
        self.hold = index;
        self.delay = release
            .max(self.arrivals[index])
            .checked_sub(self.arrivals[index])
            .ok_or(MeetError::Overflow)?;
        Ok(())
    }
    fn rear_at(&self, boundary: usize) -> Result<i128, MeetError> {
        let point = self.distance[boundary]
            .checked_add(u128::from(self.train.length.get()))
            .ok_or(MeetError::Overflow)?;
        let index = self.distance.partition_point(|&pos| pos <= point) - 1;
        let free = self.arrivals[index]
            .checked_add(duration(
                point - self.distance[index],
                self.train.speed_mm_per_s,
            )?)
            .ok_or(MeetError::Overflow)?;
        free.checked_add(if point > self.distance[self.hold] {
            self.delay
        } else {
            0
        })
        .ok_or(MeetError::Overflow)
    }
    fn passages(&self, legs: &[Leg]) -> Result<Vec<Passage>, MeetError> {
        let tick = |n: i128| {
            i64::try_from(n)
                .map(Tick::new)
                .map_err(|_| MeetError::Overflow)
        };
        let mut result = Vec::with_capacity(legs.len());
        for (i, leg) in legs.iter().enumerate() {
            let delay = if i >= self.hold { self.delay } else { 0 };
            let enter = self.arrivals[i]
                .checked_add(delay)
                .ok_or(MeetError::Overflow)?;
            let exit = self.arrivals[i + 1]
                .checked_add(delay)
                .ok_or(MeetError::Overflow)?;
            result.push(Passage {
                from: leg.from,
                to: leg.to,
                span: leg.span,
                enter: tick(enter)?,
                exit: tick(exit)?,
                clear: tick(self.rear_at(i + 1)?)?,
            });
        }
        Ok(result)
    }
}
