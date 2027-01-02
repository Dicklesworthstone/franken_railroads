//! Export the exact, authorized inputs of a topology-only NARN record
//! for BD-0066. Stock and demand are drawn on the far side of this seam.
//! The receiving crate depends only on the network schema.

use crate::{
    carrier::link_version,
    facility::{self, RecordProjection},
    linkage::{self, Decision, Form71, LinkedRecord, Position, Witness},
    parity::NarnProjector,
    project::ProjectFault,
};
use frr_core::lane::LicenceLane;
use frr_net_schema::{
    Ledger, Level, LinkVersionRef, NetSelection, ProjectionRequest,
    opening::{self, LinkSupport, MemberRead, MesoOpening, Section},
};
use frr_src::admission::MemberRole;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    Projection(ProjectFault),
    Linkage(linkage::Fault),
    Input(opening::OpeningFault),
    Support,
    Integrity,
}

impl NarnProjector<'_> {
    /// A new authorized read for each export. For a dated record the
    /// resolved instant belongs to this exact selection. Form 71 currently
    /// supports only AsKnown, and cannot be borrowed for a ValidAt record.
    pub fn meso_opening(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
        crossings: Option<Form71<'_>>,
    ) -> Result<MesoOpening, Fault> {
        if req.lane_ceiling != LicenceLane::Open {
            return Err(Fault::Input(opening::OpeningFault::Lane));
        }
        if req.level != Level::Meso || !req.attrs.0.is_empty() {
            return Err(Fault::Input(opening::OpeningFault::Scope));
        }
        if let Some(pin) = crossings {
            let linked = self
                .linkage(ledger, req, Some(pin))
                .map_err(Fault::Linkage)?;
            self.export(req, linked.record(), Some(&linked))
        } else {
            let record = self.record(ledger, req).map_err(Fault::Projection)?;
            self.export(req, &record, None)
        }
    }

    fn export(
        &self,
        req: &ProjectionRequest,
        record: &RecordProjection,
        linked: Option<&LinkedRecord>,
    ) -> Result<MesoOpening, Fault> {
        let p = &self.carrier;
        let member = |role, release| -> Result<MemberRead, Fault> {
            let m = p
                .admitted
                .members
                .get(&role)
                .ok_or(Fault::Projection(ProjectFault::Unadmitted(role)))?;
            Ok(MemberRead {
                admission: m.admission.0,
                interpretation: m.interpretation.0,
                release,
            })
        };
        let packet = MesoOpening {
            request: req.canonical_bytes(),
            receipt: record.receipt.canonical_bytes(),
            graph: record.graph.canonical_bytes(),
            release_set: p.admitted.release_set.0,
            members: [
                member(MemberRole::NarnLines, p.lines.canonical_bytes())?,
                member(MemberRole::NarnNodes, p.nodes.canonical_bytes())?,
            ],
            facilities: facility::digest(&record.facilities),
            linkage: linked.map(LinkedRecord::opening),
            valid_at_ms: match req.selection {
                NetSelection::ValidAt { .. } => p.valid_at.map(|v| v.at.get()),
                _ => None,
            },
            support: self.supports(record, linked)?,
        };
        if packet.graph_root() != record.receipt.merkle_root {
            return Err(Fault::Integrity);
        }
        let pin = packet.commitment().map_err(Fault::Input)?;
        let (request, receipt) = packet.resolve_inputs(pin).map_err(Fault::Input)?;
        packet
            .decode_support(&request, &receipt)
            .map_err(Fault::Input)?;
        Ok(packet)
    }

    fn supports(
        &self,
        record: &RecordProjection,
        linked: Option<&LinkedRecord>,
    ) -> Result<Vec<LinkSupport>, Fault> {
        let arcs = self
            .pin
            .lines
            .rows
            .iter()
            .map(|a| (a.arc, a))
            .collect::<BTreeMap<_, _>>();
        let links = self
            .carrier
            .carrier
            .links
            .iter()
            .map(|l| (l.id, l))
            .collect::<BTreeMap<_, _>>();
        let mut by_link = BTreeMap::<LinkVersionRef, Vec<u64>>::new();
        if let Some(linked) = linked {
            for row in linked.strata().flat_map(|(_, s)| &s.observations) {
                if row.decision == Decision::Unique
                    && matches!(
                        row.witness,
                        Witness::Crossing {
                            position: Position::AtGrade,
                            ..
                        }
                    )
                {
                    // Follow A5's deterministic corridor ranking. A parallel
                    // track is not another observation of the same crossing.
                    let c = row.candidates.first().ok_or(Fault::Support)?;
                    by_link
                        .entry(c.point.link)
                        .or_default()
                        .push(c.point.s.offset().get());
                }
            }
        }
        let mut support = Vec::with_capacity(record.graph.edges().len());
        for (id, _, _) in record.graph.edges() {
            let l = links.get(id).ok_or(Fault::Support)?;
            let (version, len) = link_version(l, self.pin.lines.digest).ok_or(Fault::Support)?;
            let mut crossing_mm = by_link.remove(&version).unwrap_or_default();
            crossing_mm.sort_unstable();
            if crossing_mm.last().is_some_and(|&x| x > len.get()) {
                return Err(Fault::Support);
            }
            let mut sections = Vec::with_capacity(l.arcs.len());
            for (&(arc, forward), m) in l.arcs.iter().zip(&l.measures) {
                let a = arcs.get(&i64::from(arc)).ok_or(Fault::Support)?;
                // V1 supports full native arcs only. Never attribute a whole
                // county's traffic to a clipped piece using the parent length.
                if m.from.get() != 0
                    || a.length_mm.and_then(|x| u64::try_from(x).ok()) != Some(m.to.get())
                {
                    return Err(Fault::Support);
                }
                sections.push(Section {
                    arc,
                    forward,
                    length_mm: m.length().get(),
                    country: a.country.clone(),
                    state: a.state.clone(),
                    county_fips: a.state_county_fips.clone(),
                    net: a.net.clone(),
                    tracks: a.tracks,
                    owners: a.owner_candidates.clone(),
                    rights: a.trackage_rights.clone(),
                });
            }
            support.push(LinkSupport {
                link: id.to_bytes(),
                geometry: version.geometry_version.digest(),
                sections,
                crossing_mm,
            });
        }
        if !by_link.is_empty() {
            return Err(Fault::Support);
        }
        Ok(support)
    }
}
