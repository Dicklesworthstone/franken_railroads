//! Earliest departure of a fixed physical path among already reserved routes.
//!
//! A route waits at its declared off-network origin, then preserves every
//! head-travel, dwell and rear-clearance interval supplied by its motion model.
//! Complete link tracks and internal turnout boundaries are exclusive. This
//! finite scheduling policy does not reroute, change speed, create passing
//! meets, or establish rights, crew eligibility or terminal capacity.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{ContentHash, quantity::Mm, time::Tick};
use frr_net_schema::{AnchorId, GeometryVersionId, LinkId, Measure, SpanRef, TrackSlot};

use super::corridor::Passage;

const RULE: &[u8] = b"frr.gen.route-admission/v1\0fixed-simple-complete-link-path;origin-hold;uniform-shift;track-enter-to-rear-clear;turnout-next-enter-to-prior-clear;half-open-release-before-entry;earliest-integer-departure\0";

type Track = (LinkId, TrackSlot);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteResource {
    Track { link: LinkId, track: TrackSlot },
    Turnout(AnchorId),
}

/// One complete track and its protected turnout boundaries. Protection shares
/// the train calendar's geometry and half-open occupation intervals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProtectedTrack {
    pub span: SpanRef,
    pub from: AnchorId,
    pub to: AnchorId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdmissionError {
    EmptyRoute,
    InvalidProtection,
    InvalidPassage {
        passage: usize,
    },
    UnsupportedSpan {
        passage: usize,
    },
    RepeatedAnchor {
        passage: usize,
        anchor: AnchorId,
    },
    GeometryMismatch(LinkId),
    TrackMismatch {
        link: LinkId,
        track: TrackSlot,
    },
    Conflict {
        resource: RouteResource,
        proposed: (Tick, Tick),
        reserved: (Tick, Tick),
    },
    Overflow,
}

impl std::fmt::Display for AdmissionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "physical route admission: {self:?}")
    }
}
impl std::error::Error for AdmissionError {}

/// A departure admitted against one exact calendar prefix. The digest binds
/// that prefix, the original path, the requested lower bound and the result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteAdmission {
    pub passages: Vec<Passage>,
    pub departure: Tick,
    /// Uniform delay relative to the supplied path's first head entry.
    pub delay_ms: u64,
    pub input: ContentHash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Window {
    start: Tick,
    end: Tick,
}

impl Window {
    fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TrackGeometry {
    span: SpanRef,
    endpoints: (AnchorId, AnchorId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TrackCalendar {
    geometry: TrackGeometry,
    windows: Vec<Window>,
}

struct RouteUse {
    tracks: Vec<(Track, TrackGeometry, Window)>,
    turnouts: Vec<(AnchorId, Window)>,
}

/// Reservations for one fixed network revision. Insertion order of compatible
/// fixed routes does not affect the calendar digest. Callers choose and record
/// the priority order in which new routes are admitted; an earlier admission
/// is a fixed commitment for every later one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RouteCalendar {
    tracks: BTreeMap<Track, TrackCalendar>,
    turnouts: BTreeMap<AnchorId, Vec<Window>>,
    versions: BTreeMap<LinkId, GeometryVersionId>,
}

impl RouteCalendar {
    /// Reserve every named track and both endpoint turnouts for fixed work.
    /// All geometry and conflicts are checked before any resource changes.
    /// This is a scheduling commitment; the kernel must independently grant
    /// the work against actual live protection before execution.
    pub fn protect(
        &mut self,
        tracks: &[ProtectedTrack],
        start: Tick,
        end: Tick,
    ) -> Result<(), AdmissionError> {
        if tracks.is_empty() || start >= end {
            return Err(AdmissionError::InvalidProtection);
        }
        let mut keys = BTreeSet::new();
        let mut versions = BTreeMap::new();
        let mut anchors = BTreeSet::new();
        let mut uses = RouteUse {
            tracks: Vec::new(),
            turnouts: Vec::new(),
        };
        let window = Window { start, end };
        for &track in tracks {
            if track.from == track.to
                || !matches!(track.span.start(), Measure::Linear { s } if s == Mm::ZERO)
                || !matches!(track.span.end(), Measure::Linear { s } if s > Mm::ZERO)
                || !keys.insert((track.span.link().link, track.span.track()))
            {
                return Err(AdmissionError::InvalidProtection);
            }
            let link = track.span.link();
            if versions
                .insert(link.link, link.geometry_version)
                .is_some_and(|known| known != link.geometry_version)
            {
                return Err(AdmissionError::GeometryMismatch(link.link));
            }
            uses.tracks.push((
                (link.link, track.span.track()),
                TrackGeometry {
                    span: track.span,
                    endpoints: (track.from.min(track.to), track.from.max(track.to)),
                },
                window,
            ));
            anchors.extend([track.from, track.to]);
        }
        uses.turnouts = anchors.into_iter().map(|anchor| (anchor, window)).collect();
        self.reserve_uses(uses)
    }

    /// Reserve a fixed, already motion-checked path without retiming it.
    /// A conflict, changed network geometry or malformed path leaves the
    /// complete calendar unchanged, including previously unseen resources.
    pub fn reserve(&mut self, passages: &[Passage]) -> Result<(), AdmissionError> {
        let uses = route_use(passages)?;
        self.reserve_uses(uses)
    }

    fn reserve_uses(&mut self, uses: RouteUse) -> Result<(), AdmissionError> {
        self.check_geometry(&uses)?;
        for &(key, _, proposed) in &uses.tracks {
            if let Some(track) = self.tracks.get(&key) {
                check_conflict(
                    RouteResource::Track {
                        link: key.0,
                        track: key.1,
                    },
                    proposed,
                    &track.windows,
                )?;
            }
        }
        for &(anchor, proposed) in &uses.turnouts {
            if let Some(windows) = self.turnouts.get(&anchor) {
                check_conflict(RouteResource::Turnout(anchor), proposed, windows)?;
            }
        }
        self.insert(uses);
        Ok(())
    }

    /// Find the earliest departure at or after both the original first entry
    /// and `not_before`, and atomically reserve the uniformly shifted path.
    ///
    /// For a proposed occupation [a, b) and reserved [s, e), integer delays
    /// in [s - b + 1, e - a) would overlap. Sorting these forbidden intervals
    /// gives the first available delay without a retry limit or tick-by-tick
    /// search. With k intersecting-resource interval pairs, admission costs
    /// O(k log k) plus the path and reservation encoding costs.
    ///
    /// Paths must be simple, use complete zero-based linear link spans and
    /// retain a positive rear-clearance interval through each internal anchor.
    /// The original motion model remains responsible for travel and clearance
    /// durations. Every timestamp is checked before any reservation changes.
    pub fn admit(
        &mut self,
        passages: &[Passage],
        not_before: Tick,
    ) -> Result<RouteAdmission, AdmissionError> {
        let admission = self.preview(passages, not_before)?;
        // Recheck the chosen intervals through the fixed-reservation boundary.
        // A caller coordinating another resource may preview without spending
        // any track capacity, then reserve only its final joint proposal.
        self.reserve(&admission.passages)?;
        Ok(admission)
    }

    /// Find the same earliest complete path as [`Self::admit`] without reserving
    /// it. This lets a dispatcher reconcile power or another finite resource
    /// with track availability before either calendar is changed. The result
    /// is a proposal against this exact calendar prefix, not movement authority.
    pub fn preview(
        &self,
        passages: &[Passage],
        not_before: Tick,
    ) -> Result<RouteAdmission, AdmissionError> {
        let uses = route_use(passages)?;
        self.check_geometry(&uses)?;
        let mut forbidden = Vec::new();
        for &(key, _, proposed) in &uses.tracks {
            if let Some(track) = self.tracks.get(&key) {
                forbid(proposed, &track.windows, &mut forbidden);
            }
        }
        for &(anchor, proposed) in &uses.turnouts {
            if let Some(windows) = self.turnouts.get(&anchor) {
                forbid(proposed, windows, &mut forbidden);
            }
        }
        forbidden.sort_unstable();
        let mut delay = (i128::from(not_before.get()) - i128::from(passages[0].enter.get())).max(0);
        for (start, end) in forbidden {
            if start > delay {
                break;
            }
            delay = delay.max(end);
        }
        let delayed: Vec<_> = passages
            .iter()
            .map(|p| {
                Ok(Passage {
                    enter: shift(p.enter, delay)?,
                    exit: shift(p.exit, delay)?,
                    clear: shift(p.clear, delay)?,
                    ..*p
                })
            })
            .collect::<Result<_, AdmissionError>>()?;
        let delay_ms = u64::try_from(delay).map_err(|_| AdmissionError::Overflow)?;
        let mut bytes = RULE.to_vec();
        bytes.extend_from_slice(self.digest().as_bytes());
        write_path(&mut bytes, passages);
        bytes.extend_from_slice(&not_before.to_bytes());
        bytes.extend_from_slice(&delay_ms.to_be_bytes());
        write_path(&mut bytes, &delayed);
        Ok(RouteAdmission {
            departure: delayed[0].enter,
            passages: delayed,
            delay_ms,
            input: ContentHash::hash(&bytes),
        })
    }

    /// Canonical physical reservations, independent of fixed-route input order.
    pub fn digest(&self) -> ContentHash {
        let mut bytes = RULE.to_vec();
        bytes.extend_from_slice(&(self.tracks.len() as u64).to_be_bytes());
        for track in self.tracks.values() {
            write_geometry(&mut bytes, track.geometry);
            write_windows(&mut bytes, &track.windows);
        }
        bytes.extend_from_slice(&(self.turnouts.len() as u64).to_be_bytes());
        for (anchor, windows) in &self.turnouts {
            bytes.extend_from_slice(&anchor.to_bytes());
            write_windows(&mut bytes, windows);
        }
        ContentHash::hash(&bytes)
    }

    fn check_geometry(&self, uses: &RouteUse) -> Result<(), AdmissionError> {
        for &(key, geometry, _) in &uses.tracks {
            if self
                .versions
                .get(&key.0)
                .is_some_and(|known| *known != geometry.span.link().geometry_version)
            {
                return Err(AdmissionError::GeometryMismatch(key.0));
            }
            if self
                .tracks
                .get(&key)
                .is_some_and(|track| track.geometry != geometry)
            {
                return Err(AdmissionError::TrackMismatch {
                    link: key.0,
                    track: key.1,
                });
            }
        }
        Ok(())
    }

    fn insert(&mut self, uses: RouteUse) {
        for (key, geometry, window) in uses.tracks {
            self.versions
                .insert(key.0, geometry.span.link().geometry_version);
            let track = self.tracks.entry(key).or_insert_with(|| TrackCalendar {
                geometry,
                windows: Vec::new(),
            });
            insert_window(&mut track.windows, window);
        }
        for (anchor, window) in uses.turnouts {
            insert_window(self.turnouts.entry(anchor).or_default(), window);
        }
    }
}

fn route_use(passages: &[Passage]) -> Result<RouteUse, AdmissionError> {
    let Some(first) = passages.first() else {
        return Err(AdmissionError::EmptyRoute);
    };
    let mut anchors = BTreeSet::from([first.from]);
    let mut tracks = BTreeSet::new();
    let mut uses = RouteUse {
        tracks: Vec::new(),
        turnouts: Vec::new(),
    };
    let mut versions = BTreeMap::new();
    for (index, p) in passages.iter().enumerate() {
        if p.from == p.to || !(p.enter < p.exit && p.exit < p.clear) {
            return Err(AdmissionError::InvalidPassage { passage: index });
        }
        if !matches!(p.span.start(), Measure::Linear { s } if s == Mm::ZERO)
            || !matches!(p.span.end(), Measure::Linear { .. })
        {
            return Err(AdmissionError::UnsupportedSpan { passage: index });
        }
        if !anchors.insert(p.to) {
            return Err(AdmissionError::RepeatedAnchor {
                passage: index,
                anchor: p.to,
            });
        }
        let key = (p.span.link().link, p.span.track());
        if !tracks.insert(key) {
            return Err(AdmissionError::TrackMismatch {
                link: key.0,
                track: key.1,
            });
        }
        if versions
            .insert(key.0, p.span.link().geometry_version)
            .is_some_and(|known| known != p.span.link().geometry_version)
        {
            return Err(AdmissionError::GeometryMismatch(key.0));
        }
        uses.tracks.push((
            key,
            TrackGeometry {
                span: p.span,
                endpoints: (p.from.min(p.to), p.from.max(p.to)),
            },
            Window {
                start: p.enter,
                end: p.clear,
            },
        ));
        if let Some(next) = passages.get(index + 1) {
            if p.to != next.from
                || next.enter < p.exit
                || next.clear < p.clear
                || p.clear <= next.enter
            {
                return Err(AdmissionError::InvalidPassage { passage: index + 1 });
            }
            uses.turnouts.push((
                p.to,
                Window {
                    start: next.enter,
                    end: p.clear,
                },
            ));
        }
    }
    Ok(uses)
}

fn check_conflict(
    resource: RouteResource,
    proposed: Window,
    windows: &[Window],
) -> Result<(), AdmissionError> {
    // Stored intervals are disjoint, hence both starts and ends are sorted.
    let index = windows.partition_point(|row| row.end <= proposed.start);
    if let Some(&reserved) = windows.get(index)
        && proposed.overlaps(reserved)
    {
        return Err(AdmissionError::Conflict {
            resource,
            proposed: (proposed.start, proposed.end),
            reserved: (reserved.start, reserved.end),
        });
    }
    Ok(())
}

fn forbid(proposed: Window, windows: &[Window], output: &mut Vec<(i128, i128)>) {
    for reserved in windows {
        let start = i128::from(reserved.start.get()) - i128::from(proposed.end.get()) + 1;
        let end = i128::from(reserved.end.get()) - i128::from(proposed.start.get());
        if end > 0 {
            output.push((start, end));
        }
    }
}

fn insert_window(windows: &mut Vec<Window>, window: Window) {
    let at = windows.partition_point(|row| row.start < window.start);
    windows.insert(at, window);
}

fn shift(at: Tick, delay: i128) -> Result<Tick, AdmissionError> {
    let value =
        i64::try_from(i128::from(at.get()) + delay).map_err(|_| AdmissionError::Overflow)?;
    Ok(Tick::new(value))
}

fn write_geometry(bytes: &mut Vec<u8>, geometry: TrackGeometry) {
    let span = geometry.span.canonical_bytes();
    bytes.extend_from_slice(&(span.len() as u64).to_be_bytes());
    bytes.extend_from_slice(&span);
    bytes.extend_from_slice(&geometry.endpoints.0.to_bytes());
    bytes.extend_from_slice(&geometry.endpoints.1.to_bytes());
}

fn write_windows(bytes: &mut Vec<u8>, windows: &[Window]) {
    bytes.extend_from_slice(&(windows.len() as u64).to_be_bytes());
    for window in windows {
        bytes.extend_from_slice(&window.start.to_bytes());
        bytes.extend_from_slice(&window.end.to_bytes());
    }
}

fn write_path(bytes: &mut Vec<u8>, passages: &[Passage]) {
    bytes.extend_from_slice(&(passages.len() as u64).to_be_bytes());
    for p in passages {
        let span = p.span.canonical_bytes();
        bytes.extend_from_slice(&(span.len() as u64).to_be_bytes());
        bytes.extend_from_slice(&span);
        bytes.extend_from_slice(&p.from.to_bytes());
        bytes.extend_from_slice(&p.to.to_bytes());
        for at in [p.enter, p.exit, p.clear] {
            bytes.extend_from_slice(&at.to_bytes());
        }
    }
}
