//! Immutable D0 graph pages over a scoped, admitted record (BD-0036).
//!
//! HYPOTHESIS: one page per nonempty high byte of LinkId. The ranges stay
//! stable when another link splits. Every edge occurs once, in Graph order.
//! Anchor incidence includes links on adjoining pages, never permission to
//! make a turn. The receipt and graph digest describe the *whole* projection.
//!
//! Register dependencies when indexing the authorized graph. Every shard
//! depends on its source and projection scope, all selected claim bodies
//! (including recipe and producer input references), its geometry and the
//! incident links of each of its endpoints. A change to a shared prior or
//! rights input conservatively invalidates every page. A topology change
//! affects its own page and the pages sharing a changed junction. Rebuild
//! the aggregate separately, even when every requested shard is reusable.

use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
    sync::Arc,
};

use frr_core::ContentHash;
use frr_net_schema::{
    AnchorId, Graph, Ledger, Level, LinkId, NetSelection, ProjectionReceipt, ProjectionRequest,
};

use crate::{
    cache::{Entry, ProjectionCache, scope},
    facility::{self, RecordProjection},
    parity::NarnProjector,
    project::{CarrierProjector, ProjectFault},
};

/// A position in a particular projection, carrying no authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Continuation {
    input: ContentHash,
    receipt: ContentHash,
    next: u8,
}

/// Deployment-bound recipient and secret for paged reads (§31.8). Do
/// not take either value from argv. Retention belongs to the session.
/// No world is implied by a twin record. The canonical request already
/// binds the actor anchor, cut and any simulation cursor in AsOf.
pub struct PageAudience<'a> {
    pub principal: frr_core::ids::PrincipalRef,
    pub key: &'a [u8; 32],
}

impl Continuation {
    fn tag(self, audience: &PageAudience<'_>) -> blake3::Hash {
        let mut state = blake3::Hasher::new_keyed(audience.key);
        state.update(b"frr.net.shard.position.v1\0");
        state.update(&audience.principal.to_bytes());
        state.update(self.input.as_bytes());
        state.update(self.receipt.as_bytes());
        state.update(&[self.next]);
        state.finalize()
    }

    /// An opaque, authenticated position. No dependency key, ordering
    /// information or reusable read authority leaves the reader.
    pub fn cursor(self, audience: &PageAudience<'_>) -> ContentHash {
        ContentHash::from_bytes(*self.tag(audience).as_bytes())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageFault {
    Project(ProjectFault),
    StaleContinuation,
}

impl From<ProjectFault> for PageFault {
    fn from(fault: ProjectFault) -> Self {
        Self::Project(fault)
    }
}

/// Physical incidence only. Cross-page neighbours are references, not
/// additional edges of this fragment. No claim about traversal follows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordShard {
    pub graph: Graph,
    pub incident: BTreeMap<AnchorId, Arc<[LinkId]>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordPage {
    pub receipt: ProjectionReceipt,
    pub graph_digest: ContentHash,
    pub shard: Arc<RecordShard>,
    pub next: Option<Continuation>,
    pub reused: bool,
}

#[derive(Debug)]
struct Part {
    range: Range<usize>,
    dependencies: ContentHash,
    anchors: BTreeSet<AnchorId>,
}

#[derive(Debug)]
pub(crate) struct Directory {
    graph: ContentHash,
    receipt: ContentHash,
    parts: BTreeMap<u8, Part>,
    incident: BTreeMap<AnchorId, Arc<[LinkId]>>,
}

/// Retain at most one immutable fragment per prefix, even when a stream
/// changes scope, principals, requests or versions.
#[derive(Clone, Debug, Default)]
pub(crate) struct ShardCache(BTreeMap<u8, (ContentHash, Arc<RecordShard>)>);

fn prefix(id: LinkId) -> u8 {
    id.to_bytes()[0]
}

impl Directory {
    fn build(
        p: &CarrierProjector<'_>,
        record: &RecordProjection,
        ledger: &Ledger,
        req: &ProjectionRequest,
    ) -> Result<Self, ProjectFault> {
        let graph = &record.graph;
        if !graph.spans().is_empty() {
            return Err(ProjectFault::Unsupported("record pages with spans"));
        }
        let carrier = match graph.level() {
            Level::Meso => p.carrier,
            Level::Macro => p.macro_carrier,
            Level::Micro => return Err(ProjectFault::Unsupported("level")),
        };
        let (claims, _) = p.authorized_claims(ledger, req, graph, &record.facilities)?;
        let mut shared = b"frr.net.shard.d0.incidence.v1\0".to_vec();
        shared.extend(scope(p, req).as_bytes());
        if let Some(sites) = facility::digest(&record.facilities) {
            shared.push(1);
            shared.extend(sites.as_bytes());
        } else {
            shared.push(0);
        }
        for claim in claims {
            shared.extend(ContentHash::hash(&claim.canonical_bytes()).as_bytes());
        }
        let common = ContentHash::hash(&shared);
        let mut at = BTreeMap::<AnchorId, Vec<LinkId>>::new();
        for &(link, a, b) in graph.edges() {
            at.entry(a).or_default().push(link);
            if a != b {
                at.entry(b).or_default().push(link);
            }
        }
        // Graph::new orders edges by LinkId. Each neighbourhood is
        // therefore canonical regardless of which page is requested first.
        let incident: BTreeMap<AnchorId, Arc<[LinkId]>> = at
            .into_iter()
            .map(|(id, links)| (id, links.into()))
            .collect();
        let links: BTreeMap<_, _> = carrier.links.iter().map(|l| (l.id, l)).collect();
        let mut parts = BTreeMap::new();
        let mut start = 0;
        for edges in graph.edges().chunk_by(|x, y| prefix(x.0) == prefix(y.0)) {
            let mut bytes = common.to_bytes().to_vec();
            let mut anchors = BTreeSet::new();
            bytes.extend((edges.len() as u64).to_be_bytes());
            for &(link, a, b) in edges {
                anchors.extend([a, b]);
                bytes.extend(link.to_bytes());
                bytes.extend(a.to_bytes());
                bytes.extend(b.to_bytes());
                // The admission binds the canonical NARN geometry. Bind
                // the current intervals separately from the birth identity.
                let l = links[&link];
                bytes.extend((l.arcs.len() as u64).to_be_bytes());
                for (arc, forward) in &l.arcs {
                    bytes.extend(arc.to_be_bytes());
                    bytes.push(u8::from(*forward));
                }
                bytes.extend((l.measures.len() as u64).to_be_bytes());
                for span in &l.measures {
                    bytes.extend(span.from.get().to_be_bytes());
                    bytes.extend(span.to.get().to_be_bytes());
                }
            }
            for anchor in &anchors {
                let neighbours = &incident[anchor];
                bytes.extend(anchor.to_bytes());
                bytes.extend((neighbours.len() as u64).to_be_bytes());
                for neighbour in neighbours.iter() {
                    bytes.extend(neighbour.to_bytes());
                }
            }
            let end = start + edges.len();
            parts.insert(
                prefix(edges[0].0),
                Part {
                    range: start..end,
                    dependencies: ContentHash::hash(&bytes),
                    anchors,
                },
            );
            start = end;
        }
        // An empty scope still has a receipt and one terminal empty page.
        if parts.is_empty() {
            parts.insert(
                0,
                Part {
                    range: 0..0,
                    dependencies: common,
                    anchors: BTreeSet::new(),
                },
            );
        }
        Ok(Self {
            graph: graph.digest(),
            receipt: record.receipt.digest(),
            parts,
            incident,
        })
    }
}

impl ShardCache {
    fn page(
        &mut self,
        directory: &Directory,
        record: &RecordProjection,
        input: ContentHash,
        cursor: Option<Continuation>,
    ) -> Result<RecordPage, PageFault> {
        let mut pages = directory.parts.range(cursor.map_or(0, |c| c.next)..);
        let (&slot, part) = pages.next().ok_or(PageFault::StaleContinuation)?;
        if let Some(c) = cursor
            && (c.input != input || c.receipt != directory.receipt || c.next != slot)
        {
            return Err(PageFault::StaleContinuation);
        }
        let next = pages.next().map(|(&next, _)| Continuation {
            input,
            receipt: directory.receipt,
            next,
        });
        let (shard, reused) = match self.0.get(&slot) {
            Some((dependencies, shard)) if *dependencies == part.dependencies => {
                (Arc::clone(shard), true)
            }
            _ => {
                let graph = Graph::new(
                    record.graph.level(),
                    part.anchors.iter().copied().collect(),
                    record.graph.edges()[part.range.clone()].to_vec(),
                    vec![],
                )
                .map_err(ProjectFault::from)?;
                let incident = part
                    .anchors
                    .iter()
                    .map(|id| (*id, Arc::clone(&directory.incident[id])))
                    .collect();
                let shard = Arc::new(RecordShard { graph, incident });
                self.0.insert(slot, (part.dependencies, Arc::clone(&shard)));
                (shard, false)
            }
        };
        Ok(RecordPage {
            receipt: record.receipt.clone(),
            graph_digest: directory.graph,
            shard,
            next,
            reused,
        })
    }
}

/// A scan over one verified projection. Borrow the exact ledger, projector,
/// request and cache for the scan's lifetime. No continuation can keep this
/// borrow alive or carry it across a change to the underlying inputs.
///
/// AsKnown does not consult a mutable valid-time evidence reader. The live
/// principal and both source grants are still checked on every page.
pub struct RecordPages<'a> {
    projector: &'a NarnProjector<'a>,
    req: &'a ProjectionRequest,
    shards: &'a mut ShardCache,
    input: ContentHash,
    entry: Arc<Entry>,
    directory: Arc<Directory>,
}

impl RecordPages<'_> {
    /// Resume a Cab scan after resolving the current projection. Check
    /// grants even for malformed input and require an actual successor
    /// slot, so a cursor cannot silently restart a scan at the first page.
    pub fn resume(
        &mut self,
        cursor: &str,
        audience: &PageAudience<'_>,
    ) -> Result<RecordPage, PageFault> {
        self.projector.reauthorize_page(self.req)?;
        let supplied = cursor
            .parse::<ContentHash>()
            .map_err(|_| PageFault::StaleContinuation)?;
        let tag = blake3::Hash::from(supplied.to_bytes());
        // At most 255 successors. No wire decoder for private positions,
        // mutable server cursor map, or untrusted offsets into the graph.
        let position = self
            .directory
            .parts
            .keys()
            .skip(1)
            .map(|&next| Continuation {
                input: self.input,
                receipt: self.directory.receipt,
                next,
            })
            .find(|p| p.tag(audience) == tag)
            .ok_or(PageFault::StaleContinuation)?;
        self.read_authorized(Some(position))
    }

    /// Start with no cursor. A failed access check does not advance it.
    pub fn page(&mut self, cursor: Option<Continuation>) -> Result<RecordPage, PageFault> {
        self.projector.reauthorize_page(self.req)?;
        self.read_authorized(cursor)
    }

    fn read_authorized(&mut self, cursor: Option<Continuation>) -> Result<RecordPage, PageFault> {
        self.shards
            .page(&self.directory, &self.entry.record, self.input, cursor)
    }
}

impl ProjectionCache {
    /// Read the first page with `None`, then pass each returned continuation
    /// until it is absent. Reauthorize and re-resolve the inputs on *every*
    /// call, before checking a cursor or accessing any cached fragment.
    pub fn record_page(
        &mut self,
        projector: &NarnProjector<'_>,
        ledger: &Ledger,
        req: &ProjectionRequest,
        cursor: Option<Continuation>,
    ) -> Result<RecordPage, PageFault> {
        self.record_pages(projector, ledger, req)?
            .read_authorized(cursor)
    }

    /// Perform table, geodesic and ledger verification once when reading
    /// multiple shards in-process. Independent calls to `record_page` must
    /// instead resolve any potentially changed inputs from scratch.
    pub fn record_pages<'a>(
        &'a mut self,
        projector: &'a NarnProjector<'a>,
        ledger: &'a Ledger,
        req: &'a ProjectionRequest,
    ) -> Result<RecordPages<'a>, PageFault> {
        let (key, entry, _) = self.admitted(projector, ledger, req)?;
        if !matches!(req.selection, NetSelection::AsKnown) {
            return Err(ProjectFault::Unsupported("only AsKnown records are pageable").into());
        }
        let directory = if let Some(index) = entry.directory.get() {
            index
        } else {
            let index = Directory::build(&projector.carrier, &entry.record, ledger, req)?;
            entry.directory.get_or_init(|| Arc::new(index))
        };
        Ok(RecordPages {
            projector,
            req,
            shards: &mut self.shards,
            input: key,
            directory: Arc::clone(directory),
            entry,
        })
    }
}
