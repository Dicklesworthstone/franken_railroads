//! A compiled network shares one physical resource ledger across decisions.
//! All IDs in a candidate route must resolve against this pinned version.
use super::*;
use frr_core::{ids::ScenarioEpochId, time::UtcMillis};
use frr_net_schema::{SpanSet, SpanSetBasis};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct IlId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VersionRange {
    pub from: u32,
    pub to: Option<u32>,
}
impl VersionRange {
    pub fn contains(self, network: TwinVersionRef) -> bool {
        u64::from(self.from) <= network.seq
            && self.to.is_none_or(|end| network.seq < u64::from(end))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackUse {
    Through,
    Siding,
    Receiving,
    Yard,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    pub unit: AuthorityUnit,
    pub clear_length: Mm,
    pub usage: TrackUse,
}
impl Track {
    pub fn far_end(&self) -> bool {
        self.usage == TrackUse::Siding || self.unit.tracks > 1
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentLayout {
    pub ends: SegmentSpec,
    /// In increasing order along the declared traffic segment. The exit
    /// siding is downstream of the final block in the direction of travel.
    pub units: Vec<UnitId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatingClock {
    pub epoch: ScenarioEpochId,
    pub tick_zero: UtcMillis,
}
impl OperatingClock {
    pub fn utc(self, at: Tick) -> Option<UtcMillis> {
        self.tick_zero
            .get()
            .checked_add(at.get())
            .map(UtcMillis::new)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorityRules {
    pub(crate) network: TwinVersionRef,
    pub(crate) clock: OperatingClock,
    pub(crate) tracks: BTreeMap<UnitId, Track>,
    pub(crate) segments: BTreeMap<SegId, SegmentLayout>,
    pub(crate) locks: BTreeMap<UnitId, BTreeSet<IlId>>,
    pub(crate) empty: PhysicalAuthority,
    binding: ContentHash,
}

impl AuthorityRules {
    pub fn new(
        network: TwinVersionRef,
        clock: OperatingClock,
        tracks: Vec<Track>,
        segments: Vec<SegmentLayout>,
        locks: Vec<RouteLock>,
    ) -> Result<Self, AuthorityError> {
        let bad = AuthorityError::InvalidSpec;
        let mut map = BTreeMap::new();
        let mut specs = BTreeMap::new();
        for track in tracks {
            let u = &track.unit;
            if u.tracks == 0
                || u.capacity == 0
                || u.length_mm == 0
                || track.clear_length.get() > u.length_mm
                || (track.usage != TrackUse::Through && track.clear_length == Mm::ZERO)
                || !u.coverage.valid.contains(network)
                || u.coverage.spans.is_empty()
                || SpanSet::new(u.coverage.spans.clone(), SpanSetBasis::Explicit).is_err()
            {
                return Err(bad);
            }
            let id = u.id;
            specs.insert(
                id,
                UnitSpec {
                    id,
                    capacity: u32::from(u.capacity),
                    clear_length: track.clear_length,
                    segment: None,
                    conflicts: Vec::new(),
                },
            );
            if map.insert(id, track).is_some() {
                return Err(bad);
            }
        }
        if map.is_empty() {
            return Err(bad);
        }
        let mut layouts = BTreeMap::new();
        for layout in segments {
            let spec = layout.ends;
            if layout.units.is_empty()
                || layout.units.contains(&spec.forward_exit)
                || layout.units.contains(&spec.reverse_exit)
                || ![spec.forward_exit, spec.reverse_exit]
                    .into_iter()
                    .all(|u| map.get(&u).is_some_and(Track::far_end))
            {
                return Err(bad);
            }
            for id in &layout.units {
                let unit = specs.get_mut(id).ok_or(AuthorityError::UnknownUnit(*id))?;
                if unit.capacity != 1 || unit.segment.replace(spec.id).is_some() {
                    return Err(bad);
                }
            }
            if layouts.insert(spec.id, layout).is_some() {
                return Err(bad);
            }
        }
        // A route consumes every conflict resource in its set. Two routes
        // sharing a diamond exclude each other even when neither request
        // physically enters the other route's approach unit.
        let mut routes = BTreeMap::<UnitId, BTreeSet<IlId>>::new();
        let mut uses = BTreeMap::<UnitId, BTreeSet<UnitId>>::new();
        for lock in locks {
            if lock.conflict_set.is_empty() {
                return Err(bad);
            }
            for &id in &lock.conflict_set {
                let unit = specs.get(&id).ok_or(AuthorityError::UnknownUnit(id))?;
                if unit.capacity != 1 {
                    return Err(bad);
                }
                routes.entry(id).or_default().insert(lock.interlocking);
                uses.entry(id).or_default().extend(&lock.conflict_set);
            }
        }
        for group in uses.values() {
            for id in group {
                specs
                    .get_mut(id)
                    .expect("validated lock member")
                    .conflicts
                    .extend(group.iter().filter(|other| *other != id).copied());
            }
        }
        let empty = PhysicalAuthority::new(
            specs.into_values().collect(),
            layouts.values().map(|s| s.ends).collect(),
        )?;
        let binding = Self::bind(network, clock, &empty, &map, &layouts, &routes);
        Ok(Self {
            binding,
            network,
            clock,
            tracks: map,
            segments: layouts,
            locks: routes,
            empty,
        })
    }

    pub fn binding(&self) -> ContentHash {
        self.binding
    }
    pub fn network(&self) -> TwinVersionRef {
        self.network
    }
    pub fn track(&self, id: UnitId) -> Option<&Track> {
        self.tracks.get(&id)
    }
    pub fn segment(&self, id: UnitId) -> Option<&SegmentLayout> {
        self.segments.get(&self.empty.specs.get(&id)?.segment?)
    }
    pub fn conflicts(&self, id: UnitId) -> impl Iterator<Item = UnitId> + '_ {
        self.empty
            .specs
            .get(&id)
            .into_iter()
            .flat_map(|s| s.conflicts.iter().copied())
    }
}

impl PhysicalAuthority {
    pub fn traffic_segment(&self, layout: &SegmentLayout) -> Option<TrafficSegment> {
        let id = layout.ends.id;
        if self.segment_specs.get(&id) != Some(&layout.ends)
            || layout
                .units
                .iter()
                .any(|u| self.specs.get(u).and_then(|s| s.segment) != Some(id))
        {
            return None;
        }
        Some(TrafficSegment {
            units: layout.units.clone(),
            direction_lock: self.directions.get(&id).cloned(),
        })
    }
}
