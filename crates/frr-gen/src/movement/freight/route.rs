//! Force-checked movement between any two anchors in a generated network.
use super::{FreightSetupError, FreightTrain};
use crate::{
    GeneratedTopology, LinkKind,
    movement::{
        corridor::{Corridor, MeetError, Passage, RouteDwell},
        sampling::OperatingSetup,
    },
    performance::{RailCondition, ShortlinePerformance},
    routes::{PhysicalPath, PhysicalRoutes},
};
use frr_core::{ContentHash, quantity::Mm};
use frr_net_schema::{AnchorId, LinkId, Measure, TrackSlot};
use std::collections::{BTreeMap, BTreeSet};

const RULE: &[u8] = b"frr.gen.freight-route.v1\0shortest-distance;stable-anchor-link-ties;constant-speed;ceil-ms-per-link;rear-clear-through-terminal-staging\0";

/// One isolated physical journey. The input digest binds the network, pinned
/// force cards, consist, endpoints, selected path and timing rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreightRoute {
    pub origin: AnchorId,
    pub destination: AnchorId,
    /// Traversal order, oriented from `origin` to `destination` by `passages`.
    pub links: Vec<LinkId>,
    pub distance_mm: u128,
    pub setup: OperatingSetup,
    pub passages: Vec<Passage>,
    pub input: ContentHash,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FreightRouteError {
    UnknownAnchor(AnchorId),
    ZeroLengthRoute(AnchorId),
    Disconnected {
        origin: AnchorId,
        destination: AnchorId,
    },
    InvalidNetwork {
        link: Option<LinkId>,
        field: &'static str,
    },
    Setup(FreightSetupError),
    Motion(MeetError),
}

impl std::fmt::Display for FreightRouteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "freight route: {self:?}")
    }
}
impl std::error::Error for FreightRouteError {}

/// Select the deterministic shortest physical path and run one freight train
/// at a speed supported by the pinned force model and the requested limit.
/// Both directions of each link are available to this geometric search.
///
/// The caller supplies the uphill governing grade and off-path terminal space
/// for rear clearance. Traffic conflicts, switch settings, rights, crew and
/// terminal capacity remain operating-layer decisions.
pub fn schedule_freight_route(
    topology: &GeneratedTopology,
    model: &ShortlinePerformance,
    origin: AnchorId,
    destination: AnchorId,
    train: FreightTrain,
) -> Result<FreightRoute, FreightRouteError> {
    for anchor in [origin, destination] {
        if topology.graph.anchors().binary_search(&anchor).is_err() {
            return Err(FreightRouteError::UnknownAnchor(anchor));
        }
    }
    if origin == destination {
        return Err(FreightRouteError::ZeroLengthRoute(origin));
    }
    validate_network(topology)?;
    let path = PhysicalRoutes::from_topology(topology, origin)
        .ok_or(FreightRouteError::UnknownAnchor(origin))?
        .path_to(destination)
        .ok_or(FreightRouteError::Disconnected {
            origin,
            destination,
        })?;
    let setup = train
        .checked_setup(model)
        .map_err(FreightRouteError::Setup)?;
    let passages = Corridor::new(&topology.graph, origin, &path.links, &[])
        .and_then(|corridor| corridor.schedule_one(setup.train))
        .map_err(FreightRouteError::Motion)?;
    let input = bind_input(topology, model, origin, destination, train, &path);
    Ok(FreightRoute {
        origin,
        destination,
        links: path.links,
        distance_mm: path.distance_mm,
        setup,
        passages,
        input,
    })
}

/// Schedule the same force-checked shortest path with explicitly authored
/// internal stops. Dwell anchors must already lie on that path; this does not
/// reroute to collect a relief crew. Traffic admission must reserve the returned
/// full occupations, including the rear retained through each dwell.
pub fn schedule_freight_route_with_dwells(
    topology: &GeneratedTopology,
    model: &ShortlinePerformance,
    origin: AnchorId,
    destination: AnchorId,
    train: FreightTrain,
    dwells: &[RouteDwell],
) -> Result<FreightRoute, FreightRouteError> {
    let mut route = schedule_freight_route(topology, model, origin, destination, train)?;
    if dwells.is_empty() {
        return Ok(route);
    }
    route.passages = Corridor::new(&topology.graph, origin, &route.links, &[])
        .and_then(|corridor| corridor.schedule_one_with_dwells(route.setup.train, dwells))
        .map_err(FreightRouteError::Motion)?;
    let durations: BTreeMap<_, _> = dwells.iter().map(|row| (row.at, row.duration_ms)).collect();
    let mut bytes = b"frr.gen.freight-route-dwells/v1\0fixed-internal-anchor-durations;rear-clear-in-distance-space\0".to_vec();
    bytes.extend_from_slice(route.input.as_bytes());
    bytes.extend_from_slice(&(dwells.len() as u64).to_be_bytes());
    // Bind in route order so source array order cannot alter an identical
    // physical program. The motion constructor has refused all duplicates.
    for passage in &route.passages {
        if let Some(duration) = durations.get(&passage.from) {
            bytes.extend_from_slice(&passage.from.to_bytes());
            bytes.extend_from_slice(&duration.to_be_bytes());
        }
    }
    route.input = ContentHash::hash(&bytes);
    Ok(route)
}

/// Route search uses metadata lengths, while motion uses graph spans. Check
/// their complete one-to-one binding before searching, including links which
/// might otherwise win a path selection using a stale or zero length.
fn validate_network(topology: &GeneratedTopology) -> Result<(), FreightRouteError> {
    let invalid = |link, field| FreightRouteError::InvalidNetwork { link, field };
    if topology.graph.edges().len() != topology.links.len()
        || topology.graph.spans().len() != topology.links.len()
    {
        return Err(invalid(None, "link, edge and span cardinality"));
    }
    let mut spans = BTreeMap::new();
    for &span in topology.graph.spans() {
        let id = span.link().link;
        if spans.insert(id, span).is_some()
            || !matches!(span.start(), Measure::Linear { s } if s == Mm::ZERO)
            || !matches!(span.end(), Measure::Linear { .. })
        {
            return Err(invalid(Some(id), "one complete linear span per link"));
        }
    }
    let mut seen = BTreeSet::new();
    for link in &topology.links {
        if !seen.insert(link.id) {
            return Err(invalid(Some(link.id), "duplicate generated link"));
        }
        let span = spans
            .get(&link.id)
            .ok_or_else(|| invalid(Some(link.id), "missing span"))?;
        let edge_index = topology
            .graph
            .edges()
            .binary_search_by_key(&link.id, |edge| edge.0)
            .map_err(|_| invalid(Some(link.id), "missing edge"))?;
        let (_, from, to) = topology.graph.edges()[edge_index];
        let track_kind = matches!(
            (link.kind, link.track),
            (LinkKind::Main, TrackSlot::Main(_))
                | (LinkKind::PassingSiding, TrackSlot::Siding(_))
                | (LinkKind::CustomerSpur, TrackSlot::Industry(_))
                | (LinkKind::YardLead, TrackSlot::Yard(_))
                | (LinkKind::InterchangeLead, TrackSlot::Corridor)
        );
        if link.length == Mm::ZERO
            || (from, to) != (link.from, link.to)
            || from == to
            || span.length() != link.length
            || span.track() != link.track
            || !track_kind
        {
            return Err(invalid(Some(link.id), "link metadata differs from graph"));
        }
    }
    Ok(())
}

fn bind_input(
    topology: &GeneratedTopology,
    model: &ShortlinePerformance,
    origin: AnchorId,
    destination: AnchorId,
    train: FreightTrain,
    path: &PhysicalPath,
) -> ContentHash {
    let mut bytes = RULE.to_vec();
    bytes.extend_from_slice(topology.digest().as_bytes());
    for card in model.card_digests() {
        bytes.extend_from_slice(card.as_bytes());
    }
    bytes.extend_from_slice(&origin.to_bytes());
    bytes.extend_from_slice(&destination.to_bytes());
    for count in [
        train.makeup.loaded_cars,
        train.makeup.empty_cars,
        train.makeup.locomotives,
        train.makeup.powered_locomotives,
    ] {
        bytes.extend_from_slice(&count.to_be_bytes());
    }
    bytes.extend_from_slice(&train.length.get().to_be_bytes());
    bytes.extend_from_slice(&train.ready.to_bytes());
    bytes.extend_from_slice(&train.speed_limit_mm_s.to_be_bytes());
    bytes.push(train.notch);
    bytes.push(match train.rail {
        RailCondition::Dry => 0,
        RailCondition::Wet => 1,
        RailCondition::LowAdhesion => 2,
    });
    bytes.extend_from_slice(&train.ruling_grade_ppm.to_be_bytes());
    bytes.extend_from_slice(&path.distance_mm.to_be_bytes());
    bytes.extend_from_slice(&(path.links.len() as u64).to_be_bytes());
    for link in &path.links {
        bytes.extend_from_slice(&link.to_bytes());
    }
    ContentHash::hash(&bytes)
}
