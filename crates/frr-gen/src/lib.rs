//! Deterministic synthetic physical topologies for the Shortline cards (BD-0328).
//! Each graph is a versioned input for downstream simulation. Incidence alone
//! carries no legal-turn, occupancy, access-right or operating-plan decision.
pub mod card;
pub mod disclosure;
mod draw;
pub mod generated;
pub mod isolation_fixtures;
pub mod movement;
pub mod performance;
pub mod profile;
pub mod routes;
pub mod tyc5;
pub mod world;

use card::Card;
use draw::Placement;
use frr_core::{
    ContentHash,
    key::{KeyError, Sha256, SnapshotId},
    quantity::Mm,
    rng::{DrawFault, RegistryFault},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, Graph, Level, LinkBirthKey, LinkId, LinkIdRegistry,
    LinkVersionRef, SchemaError, SidingKey, SpanRef, TopologyLineage, TrackKey, TrackSlot,
};
use sha2::{Digest as _, Sha256 as Sha256Hasher};

const GRAMMAR: &[u8] = include_bytes!("../cards/shortline-grammar-v1.txt");
const MILE_MM: u64 = 1_609_344;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenerationError {
    UnknownCard(String),
    Key(KeyError),
    Registry(RegistryFault),
    Draw(DrawFault),
    Schema(SchemaError),
}
impl From<SchemaError> for GenerationError {
    fn from(error: SchemaError) -> Self {
        Self::Schema(error)
    }
}
impl std::fmt::Display for GenerationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownCard(name) => write!(f, "unknown topology card {name:?}"),
            Self::Key(e) => write!(f, "{e}"),
            Self::Registry(e) => write!(f, "{e}"),
            Self::Draw(e) => write!(f, "{e}"),
            Self::Schema(e) => write!(f, "{e}"),
        }
    }
}
impl std::error::Error for GenerationError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkKind {
    Main,
    PassingSiding,
    CustomerSpur,
    YardLead,
    InterchangeLead,
}

impl LinkKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::PassingSiding => "passing_siding",
            Self::CustomerSpur => "customer_spur",
            Self::YardLead => "yard_lead",
            Self::InterchangeLead => "interchange_lead",
        }
    }
}

/// Approach to the spur switch for a local moving toward the interchange.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpurApproach {
    Facing,
    Trailing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeneratedLink {
    pub id: LinkId,
    pub from: AnchorId,
    pub to: AnchorId,
    pub length: Mm,
    pub kind: LinkKind,
    pub track: TrackSlot,
    pub spur_approach: Option<SpurApproach>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedTopology {
    pub card: &'static str,
    pub seed: u64,
    pub graph: Graph,
    pub lineage: TopologyLineage,
    pub yard: AnchorId,
    pub interchange: AnchorId,
    /// Customer 1 is at index 0, independent of position along the spine.
    pub customers: Vec<AnchorId>,
    /// Canonical LinkId order; the same IDs appear in the graph and its spans.
    pub links: Vec<GeneratedLink>,
}

impl GeneratedTopology {
    /// Includes facility roles and switching geometry as well as incidence.
    pub fn digest(&self) -> ContentHash {
        let mut bytes = b"frr.gen.physical-topology.v1\0".to_vec();
        bytes.extend_from_slice(&(self.card.len() as u64).to_be_bytes());
        bytes.extend_from_slice(self.card.as_bytes());
        bytes.extend_from_slice(self.lineage.digest().as_bytes());
        bytes.extend_from_slice(&self.seed.to_be_bytes());
        bytes.extend_from_slice(self.graph.digest().as_bytes());
        bytes.extend_from_slice(&self.yard.to_bytes());
        bytes.extend_from_slice(&self.interchange.to_bytes());
        bytes.extend_from_slice(&(self.customers.len() as u64).to_be_bytes());
        for customer in &self.customers {
            bytes.extend_from_slice(&customer.to_bytes());
        }
        bytes.extend_from_slice(&(self.links.len() as u64).to_be_bytes());
        for link in &self.links {
            bytes.extend_from_slice(&link.id.to_bytes());
            bytes.extend_from_slice(&link.from.to_bytes());
            bytes.extend_from_slice(&link.to.to_bytes());
            bytes.extend_from_slice(&link.length.get().to_be_bytes());
            match link.track {
                TrackSlot::Corridor => bytes.push(0),
                TrackSlot::Main(n) => bytes.extend_from_slice(&[1, n]),
                TrackSlot::Siding(key) => {
                    bytes.push(2);
                    bytes.extend_from_slice(&key.0.to_be_bytes());
                }
                TrackSlot::Yard(key) => {
                    bytes.push(3);
                    bytes.extend_from_slice(&key.0.to_be_bytes());
                }
                TrackSlot::Industry(key) => {
                    bytes.push(4);
                    bytes.extend_from_slice(&key.0.to_be_bytes());
                }
            }
            bytes.extend_from_slice(link.kind.as_str().as_bytes());
            bytes.push(0);
            bytes.push(match link.spur_approach {
                None => 0,
                Some(SpurApproach::Facing) => 1,
                Some(SpurApproach::Trailing) => 2,
            });
        }
        ContentHash::hash(&bytes)
    }
}

struct Layout {
    release: SnapshotId,
    namespace: u128,
    ids: LinkIdRegistry,
    anchors: Vec<AnchorId>,
    links: Vec<GeneratedLink>,
    spans: Vec<SpanRef>,
}

impl Layout {
    fn new(grammar: ContentHash, parameters: ContentHash, seed: u64) -> Self {
        let digest: [u8; 32] = Sha256Hasher::new()
            .chain_update(b"frr.gen.topology-release.v1\0")
            .chain_update(grammar.as_bytes())
            .chain_update(parameters.as_bytes())
            .chain_update(seed.to_be_bytes())
            .finalize()
            .into();
        let mut prefix = [0; 16];
        prefix.copy_from_slice(&digest[..16]);
        Self {
            release: SnapshotId(Sha256(digest)),
            namespace: u128::from_be_bytes(prefix),
            ids: LinkIdRegistry::default(),
            anchors: Vec::new(),
            links: Vec::new(),
            spans: Vec::new(),
        }
    }

    fn anchor(&mut self, role: u32, serial: u32) -> AnchorId {
        let id = AnchorId::new(self.namespace ^ (u128::from(role) << 32) ^ u128::from(serial));
        self.anchors.push(id);
        id
    }

    fn link(
        &mut self,
        row: u64,
        ends: (AnchorId, AnchorId),
        length: u64,
        kind: LinkKind,
        track: TrackSlot,
        approach: Option<SpurApproach>,
    ) -> Result<(), SchemaError> {
        let (from, to) = ends;
        let length = Mm::new(length);
        let key = LinkBirthKey::generated(self.release, from, to, row, Mm::ZERO, length)?;
        let id = self.ids.mint(&key)?;
        // The synthetic coordinate system is one linear interval, oriented
        // from this endpoint to that endpoint, in millimetres.
        let mut geometry = b"frr.gen.linear-geometry.v1\0".to_vec();
        geometry.extend_from_slice(&from.to_bytes());
        geometry.extend_from_slice(&to.to_bytes());
        geometry.extend_from_slice(&length.get().to_be_bytes());
        let link = LinkVersionRef {
            link: id,
            geometry_version: GeometryVersionId::new(ContentHash::hash(&geometry)),
        };
        self.spans
            .push(SpanRef::linear(link, Mm::ZERO, length, track)?);
        self.links.push(GeneratedLink {
            id,
            from,
            to,
            length,
            kind,
            track,
            spur_approach: approach,
        });
        Ok(())
    }
}

fn row(kind: u32, index: u32) -> u64 {
    (u64::from(kind) << 32) | u64::from(index)
}

/// Build the physical network from a registered parameter card and address.
/// The card may include the canonical "gen:" prefix.
pub fn generate_topology(card: &str, seed: u64) -> Result<GeneratedTopology, GenerationError> {
    let card = Card::resolve(card).ok_or_else(|| GenerationError::UnknownCard(card.into()))?;
    let grammar = ContentHash::hash(GRAMMAR);
    let parameters = card.digest();
    let lineage = TopologyLineage::Generated {
        grammar,
        parameters,
    };
    let placement = Placement::new(seed, parameters)?;
    let mut layout = Layout::new(grammar, parameters, seed);

    let yard = layout.anchor(1, 0);
    let interchange = layout.anchor(2, 0);
    let origin = layout.anchor(3, 0);
    let end = layout.anchor(3, card.customers + 1);
    layout.link(
        row(1, 0),
        (yard, origin),
        400_000,
        LinkKind::YardLead,
        TrackSlot::Yard(TrackKey(1)),
        None,
    )?;
    layout.link(
        row(2, 0),
        (end, interchange),
        500_000,
        LinkKind::InterchangeLead,
        TrackSlot::Corridor,
        None,
    )?;

    let spine_length = u64::from(card.spine_miles) * MILE_MM;
    let bays = u64::from(card.customers + 1);
    let jitter = spine_length / bays / 6;
    let mut chainage = vec![(0u64, origin), (spine_length, end)];
    let mut customers = Vec::new();
    let mut rank = Vec::new();
    for customer in 1..=card.customers {
        customers.push(layout.anchor(4, customer));
        rank.push((placement.word(customer, 1)?, customer));
    }
    rank.sort_unstable();
    // The C4 maneuver fixture has no runaround at the customer. Keep the
    // drawn customer roster and move C4 one stop toward the yard if needed.
    if let Some(i) = rank.iter().position(|&(_, customer)| customer == 4)
        && ((i + 1) as u32).is_multiple_of(card.siding_every)
    {
        rank.swap(i, i - 1);
    }

    for (i, &(_, customer)) in rank.iter().enumerate() {
        let stop = i as u32 + 1;
        let center = spine_length * u64::from(stop) / bays - jitter
            + placement.offset(stop, 0, 2 * jitter)?;
        let junction = layout.anchor(3, stop);
        chainage.push((center, junction));
        let approach =
            if (card.customers >= 4 && customer == 4) || placement.word(customer, 3)? & 1 == 0 {
                SpurApproach::Facing
            } else {
                SpurApproach::Trailing
            };
        let terminal = customers[(customer - 1) as usize];
        layout.link(
            row(3, customer),
            (junction, terminal),
            150_000 + placement.offset(customer, 2, 350_000)?,
            LinkKind::CustomerSpur,
            TrackSlot::Industry(TrackKey(u64::from(customer))),
            Some(approach),
        )?;

        if stop.is_multiple_of(card.siding_every) {
            let half = 350_000 + placement.offset(stop, 4, 200_000)?;
            let entry = layout.anchor(5, stop);
            let exit = layout.anchor(6, stop);
            chainage.extend([(center - half, entry), (center + half, exit)]);
            layout.link(
                row(4, stop),
                (entry, exit),
                2 * half + 10_000,
                LinkKind::PassingSiding,
                TrackSlot::Siding(SidingKey(u64::from(stop))),
                None,
            )?;
        }
    }

    chainage.sort_unstable();
    for (i, pair) in chainage.windows(2).enumerate() {
        let (start, from) = pair[0];
        let (finish, to) = pair[1];
        layout.link(
            row(5, i as u32),
            (from, to),
            finish - start,
            LinkKind::Main,
            TrackSlot::Main(1),
            None,
        )?;
    }
    layout.links.sort_unstable_by_key(|link| link.id);
    let edges = layout
        .links
        .iter()
        .map(|link| (link.id, link.from, link.to))
        .collect();
    let graph = Graph::new(Level::Meso, layout.anchors, edges, layout.spans)?;
    Ok(GeneratedTopology {
        card: card.id,
        seed,
        graph,
        lineage,
        yard,
        interchange,
        customers,
        links: layout.links,
    })
}
