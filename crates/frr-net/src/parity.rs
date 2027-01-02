//! BD-0036 case 13. An exact source view carries the original features,
//! indexed by their one-arc graph edges. The receipt still measures the
//! junction carrier's footprints. It can report a gap even if every native
//! feature replays exactly (PO-NET-13). Native incidence grants no turn.

use std::collections::BTreeMap;

use frr_core::{ContentHash, lane::LicenceLane, quantity::Mm, refusal::Refusal};
use frr_ingest::narn_replay::NarnMirror;
use frr_net_schema::{
    Determinism, Graph, Ledger, Level, LinkBirthKey, LinkId, LinkIdRegistry, NativeKey,
    NetSelection, ProjectionReceipt, ProjectionRequest, Projector, ReleaseId, SchemaError,
    SourceKey, SourceMeasureRange, ViewMode,
};
use frr_src::custody::UpstreamMeta;

use crate::{
    cache::Access,
    carrier::{SourceArc, anchor_id},
    coverage::{
        self, Attribution, CoverageFault, CoverageReport, NarnParity, ParentArc, ReleasePin,
        country_code,
    },
    facility::RecordProjection,
    project::{CarrierProjector, ProjectFault, Projected},
};

pub const READ_SCOPE: &str = "net.project";

/// Reconstruct native incidence in digitized order, including endpoints
/// hidden by contraction. This alone says nothing about admission or parity.
pub fn native_graph(
    lines: &ReleaseId,
    nodes: &ReleaseId,
    arcs: &[SourceArc],
) -> Result<Graph, SchemaError> {
    Ok(native_edges(lines, nodes, arcs)?.0)
}

fn native_edges(
    lines: &ReleaseId,
    nodes: &ReleaseId,
    arcs: &[SourceArc],
) -> Result<(Graph, BTreeMap<i64, LinkId>), SchemaError> {
    let mut anchors = BTreeMap::new();
    let mut edges = Vec::with_capacity(arcs.len());
    let mut registry = LinkIdRegistry::default();
    let mut links = BTreeMap::new();
    for arc in arcs {
        let [from, to] = [arc.from, arc.to].map(|node| {
            *anchors
                .entry(node)
                .or_insert_with(|| anchor_id(nodes, node))
        });
        let source = SourceKey {
            release: lines.clone(),
            key: NativeKey::FraArc(arc.key),
        };
        let span = SourceMeasureRange::new(Mm::ZERO, arc.length)?;
        let birth = LinkBirthKey::from_sources(
            LicenceLane::Open,
            None,
            lines.clone(),
            from,
            to,
            vec![(source, span)],
        )?;
        let id = registry.mint(&birth)?;
        if links.insert(i64::from(arc.key), id).is_some() {
            return Err(SchemaError::DuplicateLink(id));
        }
        edges.push((id, from, to));
    }
    let graph = Graph::new(Level::Meso, anchors.into_values().collect(), edges, vec![])?;
    Ok((graph, links))
}

/// A graph, its receipt and a lossless feature stream. The stream borrows
/// immutable capture bytes. Each feature has exactly one internal edge ID.
pub struct NarnProjection<'a> {
    graph: Graph,
    receipt: ProjectionReceipt,
    mirror: &'a NarnMirror,
    links: BTreeMap<i64, LinkId>,
}

impl NarnProjection<'_> {
    pub fn graph(&self) -> &Graph {
        &self.graph
    }

    pub fn receipt(&self) -> &ProjectionReceipt {
        &self.receipt
    }

    pub fn feature_root(&self) -> ContentHash {
        self.mirror.digest()
    }

    /// (FRAARCID, internal link, original JSON object), in capture order.
    pub fn features(&self) -> impl ExactSizeIterator<Item = (i64, LinkId, &[u8])> {
        self.mirror
            .features()
            .map(|(arc, raw)| (arc, self.links[&arc], raw))
    }
}

/// The caller binds the principal's live access check to this resolved
/// evidence cut and release set. Every retrieval rechecks the principal and
/// both members. The carrier-only cache cannot supply a release view.
pub struct NarnProjector<'a> {
    pub carrier: CarrierProjector<'a>,
    pub pin: ReleasePin<'a>,
    /// Required only for a source replay. The record can be served from
    /// the authorized interpreted members alone.
    pub mirror: Option<&'a NarnMirror>,
    pub access: &'a dyn Access,
}

impl Projector for NarnProjector<'_> {
    fn project(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
    ) -> Result<(Graph, ProjectionReceipt), Box<Refusal>> {
        if matches!(req.mode, ViewMode::Record) {
            self.record(ledger, req).map(RecordProjection::into_parts)
        } else {
            self.replay(ledger, req)
                .map(|view| (view.graph, view.receipt))
        }
        .map_err(|error| error.refusal())
    }
}

pub(crate) fn release_fault(fault: CoverageFault) -> ProjectFault {
    match fault {
        CoverageFault::Read(role, _) => ProjectFault::UseDenied(role),
        CoverageFault::Projection(error) => error,
        CoverageFault::UnsupportedProjection => ProjectFault::Unsupported("level"),
        _ => ProjectFault::ReleaseMismatch,
    }
}

pub(crate) fn check_parity_request(
    req: &ProjectionRequest,
    lines: &ReleaseId,
) -> Result<(), ProjectFault> {
    let (ViewMode::NarnParity(mode), NetSelection::SourceRelease(selection)) =
        (&req.mode, &req.selection)
    else {
        return Err(ProjectFault::Unsupported(
            "expected NarnParity and SourceRelease",
        ));
    };
    if mode != lines || selection != lines {
        return Err(ProjectFault::ReleaseMismatch);
    }
    let mut codes: Vec<_> = req.region.0.split(',').collect();
    codes.sort_unstable();
    if req.level != Level::Meso
        || codes != ["CA", "MX", "US"]
        || !req.attrs.0.is_empty()
        || req.det != Determinism::D0
        || req.as_of.simulation().is_some()
    {
        return Err(ProjectFault::Unsupported(
            "expected complete D0 source release",
        ));
    }
    Ok(())
}

impl NarnProjector<'_> {
    fn resolve(&self, req: &ProjectionRequest) -> Result<(), ProjectFault> {
        self.pin
            .resolve_for(&self.carrier, req, READ_SCOPE)
            .map_err(release_fault)?;
        Ok(())
    }

    /// Only for the unchanged inputs borrowed by a live record reader.
    /// The grant can change independently of those immutable inputs.
    pub(crate) fn reauthorize_page(&self, req: &ProjectionRequest) -> Result<(), ProjectFault> {
        self.access
            .authorize(req)
            .map_err(|_| ProjectFault::AccessDenied)?;
        self.pin
            .authorize_members(&self.carrier, req, READ_SCOPE)
            .map_err(release_fault)?;
        Ok(())
    }

    /// Read the admitted record and its source-local facility identities.
    /// The raw feature mirror is only needed for the separate replay mode.
    pub fn record(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
    ) -> Result<RecordProjection, ProjectFault> {
        self.authorize_record(req)?;
        self.carrier.record(ledger, req, Some(&self.pin))
    }

    /// Always re-resolve both member reads, including on warm retrieval.
    pub(crate) fn authorize_record(&self, req: &ProjectionRequest) -> Result<(), ProjectFault> {
        self.access
            .authorize(req)
            .map_err(|_| ProjectFault::AccessDenied)?;
        if !matches!(req.mode, ViewMode::Record) || req.det != Determinism::D0 {
            return Err(ProjectFault::Unsupported("expected D0 record"));
        }
        self.resolve(req)
    }

    /// HYPOTHESIS: the full release uses an empty attribute filter (all
    /// source fields, no derived claims) and the complete three-country scope.
    pub fn replay(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
    ) -> Result<NarnProjection<'_>, ProjectFault> {
        self.access
            .authorize(req)
            .map_err(|_| ProjectFault::AccessDenied)?;
        let p = &self.carrier;
        check_parity_request(req, p.lines)?;
        self.resolve(req)?;

        let mirror = self.mirror.ok_or(ProjectFault::ReleaseMismatch)?;
        let manifest = mirror.manifest();
        if mirror.snapshot() != p.lines.snapshot
            || mirror.table() != self.pin.lines.digest
            || manifest.published != p.lines.published
            || manifest.retrieved_at.get() != self.pin.receipt.lines.retrieved_at_ms
            || !matches!(manifest.upstream, UpstreamMeta::ArcGisEditDate(edit)
                if Some(edit) == p.lines.data_edit)
            || mirror.features().len() != p.arcs.len()
        {
            return Err(ProjectFault::ReleaseMismatch);
        }

        let (graph, links) = native_edges(p.lines, p.nodes, p.arcs)?;
        if !mirror.features().all(|(arc, _)| links.contains_key(&arc)) {
            return Err(ProjectFault::ReleaseMismatch);
        }
        let (graph, receipt) = p.finish(
            ledger,
            req,
            Projected {
                graph,
                carrier: p.carrier,
                arcs: p.arcs,
                span_table: None,
                read: vec![],
                refused: 0,
                feature_root: Some(mirror.digest()),
                facility_root: None,
                taint: p.carrier_taint.clone(),
            },
        )?;
        Ok(NarnProjection {
            graph,
            receipt,
            mirror,
            links,
        })
    }

    /// BD-0039's optional second measurement. Require both scopes on this
    /// exact pair. No caller-supplied parity bit, carrier length or stale
    /// receipt can authorize a pass. Preserve coverage failures unchanged.
    pub fn coverage(
        &self,
        ledger: &Ledger,
        record: &ProjectionRequest,
        parents: &[ParentArc],
        assignments: &[Attribution],
    ) -> Result<(CoverageReport, NarnProjection<'_>), CoverageFault> {
        self.access
            .authorize(record)
            .map_err(|_| CoverageFault::Projection(ProjectFault::AccessDenied))?;
        let mut report = coverage::project(
            &self.carrier,
            ledger,
            record,
            &self.pin,
            parents,
            assignments,
        )?;
        let mut request = record.clone();
        request.mode = ViewMode::NarnParity(self.carrier.lines.clone());
        request.selection = NetSelection::SourceRelease(self.carrier.lines.clone());
        request.attrs.0.clear();
        let view = self
            .replay(ledger, &request)
            .map_err(CoverageFault::Projection)?;
        let receipt = report
            .projection
            .as_ref()
            .ok_or(CoverageFault::ProjectionMismatch)?;
        if view.receipt.coverage != receipt.coverage
            || view.receipt.admitted_inputs != receipt.admitted_inputs
            || view.receipt.coherence != receipt.coherence
            || view.receipt.evidence_cut != receipt.evidence_cut
        {
            return Err(CoverageFault::ProjectionMismatch);
        }
        for (&country, row) in &mut report.rows {
            let mut arcs = self
                .pin
                .lines
                .rows
                .iter()
                .filter(|a| a.country == country_code(country))
                .peekable();
            row.parity = if arcs.peek().is_none() {
                NarnParity::Unavailable
            } else if arcs.all(|a| view.links.contains_key(&a.arc)) {
                NarnParity::Pass
            } else {
                NarnParity::Fail
            };
        }
        Ok((report, view))
    }
}
