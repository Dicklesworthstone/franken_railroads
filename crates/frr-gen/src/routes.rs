//! Physical shortest paths on a generated railroad. Each carrier can be walked
//! in either direction. Permissions, switch settings and timetables belong to
//! the operating layers.
use crate::GeneratedTopology;
use frr_net_schema::{AnchorId, LinkId};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

#[derive(Debug, PartialEq, Eq)]
pub struct PhysicalPath {
    pub distance_mm: u128,
    /// Traversal order, starting at the search origin.
    pub links: Vec<LinkId>,
}

pub struct PhysicalRoutes {
    origin: AnchorId,
    distances: BTreeMap<AnchorId, u128>,
    previous: BTreeMap<AnchorId, (AnchorId, LinkId)>,
}

impl PhysicalRoutes {
    /// Compute paths to every reachable site in a single search. For equal
    /// distances, the first predecessor visited wins: the heap orders anchors
    /// by ID on a tie, and each anchor visits its links in ID order.
    pub fn from_topology(topology: &GeneratedTopology, origin: AnchorId) -> Option<Self> {
        topology.graph.anchors().binary_search(&origin).ok()?;
        let mut adjacency = BTreeMap::new();
        for link in &topology.links {
            for (at, next) in [(link.from, link.to), (link.to, link.from)] {
                adjacency.entry(at).or_insert_with(Vec::new).push((
                    link.id,
                    next,
                    link.length.get(),
                ));
            }
        }
        for links in adjacency.values_mut() {
            links.sort_unstable_by_key(|edge| edge.0);
        }

        let mut distances = BTreeMap::from([(origin, 0_u128)]);
        let mut previous = BTreeMap::new();
        let mut pending = BinaryHeap::from([Reverse((0_u128, origin))]);
        while let Some(Reverse((distance, at))) = pending.pop() {
            if distances[&at] != distance {
                continue;
            }
            if let Some(edges) = adjacency.get(&at) {
                for &(link, next, length) in edges {
                    let candidate = distance + u128::from(length);
                    if distances.get(&next).is_none_or(|&known| candidate < known) {
                        distances.insert(next, candidate);
                        previous.insert(next, (at, link));
                        pending.push(Reverse((candidate, next)));
                    }
                }
            }
        }
        Some(Self {
            origin,
            distances,
            previous,
        })
    }

    pub fn path_to(&self, destination: AnchorId) -> Option<PhysicalPath> {
        let &distance_mm = self.distances.get(&destination)?;
        let mut at = destination;
        let mut links = Vec::new();
        while at != self.origin {
            let &(parent, link) = self.previous.get(&at)?;
            links.push(link);
            at = parent;
        }
        links.reverse();
        Some(PhysicalPath { distance_mm, links })
    }
}
