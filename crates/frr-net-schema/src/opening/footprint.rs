//! Route measures on the exact section order supplied by Roadbed. The
//! recorded incidence graph has no spans. Retain it byte for byte, then
//! materialize one corridor span per link and a partition by native arc.
//! No new observation or operating permission is inferred here.
use super::{Hash, MesoOpening, OpeningFault, Section};
use crate::{AnchorId, GeometryVersionId, Graph, LinkId, LinkVersionRef, SpanRef, TrackSlot};
use frr_core::quantity::Mm;
use std::collections::BTreeSet;

/// Offsets are in increasing carrier measure. At a seam the higher
/// interval owns the observation. The final interval includes the endpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval<'a> {
    pub link: LinkVersionRef,
    pub start: Mm,
    pub end: Mm,
    pub native: &'a Section,
    pub observations: &'a [u64],
}

impl Interval<'_> {
    /// A non-positive or unavailable main-track count does not establish
    /// track miles. Route miles still have their measured length.
    pub fn tracks(&self) -> Option<u16> {
        u16::try_from(self.native.tracks?).ok().filter(|&k| k > 0)
    }

    pub fn native_offset(&self, carrier: Mm) -> Option<Mm> {
        if !(self.start..=self.end).contains(&carrier) {
            return None;
        }
        let offset = if self.native.forward {
            carrier.get() - self.start.get()
        } else {
            self.end.get() - carrier.get()
        };
        Some(Mm::new(offset))
    }
}

#[derive(Debug)]
pub struct Measured<'a> {
    graph: Graph,
    intervals: Vec<Interval<'a>>,
    crossing_read: bool,
}

impl MesoOpening {
    /// Materialize the incidence returned by decode_support. This is a
    /// coordinate conversion. Its caller still verifies the input pin and
    /// projection Merkle root before relying on any delivered graph.
    pub(super) fn measure(&self, incidence: &Graph) -> Result<Measured<'_>, OpeningFault> {
        if incidence.canonical_bytes() != self.graph
            || !incidence.spans().is_empty()
            || incidence.level() != crate::Level::Meso
            || incidence.edges().len() != self.support.len()
            || self.support.is_empty()
        {
            return Err(OpeningFault::Coverage);
        }
        let mut intervals = Vec::new();
        let mut spans = Vec::with_capacity(self.support.len());
        let mut arcs = BTreeSet::new();
        for (s, &(id, a, b)) in self.support.iter().zip(incidence.edges()) {
            if s.link != id.to_bytes() || s.sections.is_empty() || !s.crossing_mm.is_sorted() {
                return Err(OpeningFault::Coverage);
            }
            let link = LinkVersionRef {
                link: id,
                geometry_version: GeometryVersionId::new(s.geometry),
            };
            let mut remaining = s.crossing_mm.as_slice();
            let mut start = 0_u64;
            for (i, native) in s.sections.iter().enumerate() {
                if native.length_mm == 0 || !arcs.insert(native.arc) {
                    return Err(OpeningFault::Coverage);
                }
                let end = start
                    .checked_add(native.length_mm)
                    .ok_or(OpeningFault::Coverage)?;
                let last = i + 1 == s.sections.len();
                let split = remaining.partition_point(|x| *x < end || (last && *x == end));
                let (observations, tail) = remaining.split_at(split);
                remaining = tail;
                intervals.push(Interval {
                    link,
                    start: Mm::new(start),
                    end: Mm::new(end),
                    native,
                    observations,
                });
                start = end;
            }
            if !remaining.is_empty() {
                return Err(OpeningFault::Coverage);
            }
            let length = Mm::new(start);
            let span = if a == b {
                SpanRef::circular(link, Mm::ZERO, length, length, TrackSlot::Corridor)
            } else {
                SpanRef::linear(link, Mm::ZERO, length, TrackSlot::Corridor)
            }
            .map_err(|_| OpeningFault::Coverage)?;
            spans.push(span);
        }
        let graph = Graph::new(
            incidence.level(),
            incidence.anchors().to_vec(),
            incidence.edges().to_vec(),
            spans,
        )
        .map_err(|_| OpeningFault::Coverage)?;
        let crossing_read = self.linkage.as_ref().is_some_and(|l| l.crossings.is_some());
        Ok(Measured {
            graph,
            intervals,
            crossing_read,
        })
    }
}

/// An observed incidence graph and the scorer's private, oriented
/// endpoint correspondences. A one-to-many split cannot be represented
/// by a map keyed only by the physical anchor.
#[derive(Debug, PartialEq, Eq)]
pub struct ReportedGraph {
    pub graph: Graph,
    pub alignment: Hash,
    pub endpoints: Vec<ReportedEndpoint>,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct ReportedEndpoint {
    pub link: [u8; 16],
    pub physical: [[u8; 16]; 2],
    pub reported: [[u8; 16]; 2],
}

/// Filters on recorded marks and uniquely linked observations. Ownership
/// and rights columns are candidates, never operating authority. A roster
/// (for example, a proposed list of short lines) is a caller's assumption.
#[derive(Clone, Copy, Debug)]
pub enum LinkFilter<'a> {
    Shared,
    SingleOwnerMain {
        min_observations: std::num::NonZeroU32,
    },
    Owners(&'a [&'a str]),
    Sparse {
        max_observations: u32,
    },
}

impl LinkFilter<'_> {
    fn matches(self, slices: &[Interval<'_>]) -> bool {
        fn marks<'a>(s: &Interval<'a>) -> impl Iterator<Item = &'a String> {
            let row = s.native;
            row.owners
                .iter()
                .chain(&row.rights)
                .filter(|m| !m.trim().is_empty())
        }
        let count = || slices.iter().map(|s| s.observations.len()).sum::<usize>();
        match self {
            Self::Shared => slices.iter().any(|s| {
                let mut candidates = marks(s);
                candidates
                    .next()
                    .is_some_and(|first| candidates.any(|m| m != first))
            }),
            Self::SingleOwnerMain { min_observations } => {
                let Some(owner) = slices[0].native.owners.first() else {
                    return false;
                };
                !owner.trim().is_empty()
                    && slices.iter().all(|s| {
                        s.native.net.as_deref() == Some("M")
                            && s.native.owners.contains(owner)
                            && marks(s).all(|m| m == owner)
                    })
                    && count() >= min_observations.get() as usize
            }
            Self::Owners(roster) => slices.iter().all(|s| {
                !s.native.owners.is_empty()
                    && s.native
                        .owners
                        .iter()
                        .all(|o| !o.trim().is_empty() && roster.contains(&o.as_str()))
            }),
            Self::Sparse { max_observations } => count() <= max_observations as usize,
        }
    }
}

impl<'a> Measured<'a> {
    /// Return each qualifying physical link once, in canonical order.
    /// A missing observation source cannot establish sparse coverage.
    pub fn eligible(&self, filter: LinkFilter<'_>) -> Result<Vec<LinkVersionRef>, OpeningFault> {
        if !self.crossing_read
            && matches!(
                filter,
                LinkFilter::Sparse { .. } | LinkFilter::SingleOwnerMain { .. }
            )
        {
            return Err(OpeningFault::Coverage);
        }
        Ok(self
            .intervals
            .chunk_by(|a, b| a.link == b.link)
            .filter(|group| filter.matches(group))
            .map(|group| group[0].link)
            .collect())
    }

    pub fn graph(&self) -> &Graph {
        &self.graph
    }

    pub fn intervals(&self) -> &[Interval<'a>] {
        &self.intervals
    }

    /// Model an omitted junction in the observations by detaching
    /// exactly one leg. Preserve the physical graph, geometry versions,
    /// path lengths, parallel links, direction and all other endpoints.
    pub fn report(
        &self,
        missed: Option<(LinkId, AnchorId)>,
    ) -> Result<ReportedGraph, OpeningFault> {
        let mut anchors = self.graph.anchors().to_vec();
        let mut edges = self.graph.edges().to_vec();
        if let Some((id, at)) = missed {
            let degree = edges
                .iter()
                .filter(|(_, a, b)| *a == at || *b == at)
                .count();
            let idx = edges
                .binary_search_by_key(&id, |e| e.0)
                .map_err(|_| OpeningFault::Scope)?;
            let (_, a, b) = &mut edges[idx];
            if degree < 3 || a == b || (*a != at && *b != at) {
                return Err(OpeningFault::Scope);
            }
            let mut input = b"frr.net.separate-endpoint/v1\0".to_vec();
            input.extend(self.graph.digest().to_bytes());
            input.extend(id.to_bytes());
            input.extend(at.to_bytes());
            let mut bytes = [0; 16];
            bytes.copy_from_slice(&Hash::hash(&input).as_bytes()[..16]);
            let new = AnchorId::from_bytes(bytes);
            anchors.push(new);
            if *a == at {
                *a = new;
            } else {
                *b = new;
            }
        }
        let graph = Graph::new(
            self.graph.level(),
            anchors,
            edges,
            self.graph.spans().to_vec(),
        )
        .map_err(|_| OpeningFault::Coverage)?;
        let endpoints: Vec<_> = self
            .graph
            .edges()
            .iter()
            .zip(graph.edges())
            .map(|(&(id, a, b), &(_, u, v))| ReportedEndpoint {
                link: id.to_bytes(),
                physical: [a.to_bytes(), b.to_bytes()],
                reported: [u.to_bytes(), v.to_bytes()],
            })
            .collect();
        let bytes = serde_json::to_vec(&(
            "frr.net.alignment/v1",
            self.graph.digest(),
            graph.digest(),
            &endpoints,
        ))
        .map_err(|_| OpeningFault::Encoding)?;
        Ok(ReportedGraph {
            graph,
            alignment: Hash::hash(&bytes),
            endpoints,
        })
    }
}
