//! Split the generated links exactly at changes of curvature or structural
//! support. Profile chainage excludes the yard and interchange approaches.
use super::{
    Bridge, Digest, GeneratedTables, RouteBook, Terms, WorldError, invalid, permissions, rectangle,
};
use crate::{LinkKind, profile::ShortlineProfile, routes::PhysicalRoutes};
use frr_core::quantity::Mm;
use frr_net_schema::{
    ClearanceProfile, ClearanceStatus, CurveGeometry, EnvelopeBasis, EnvelopeSide, ProfileSupport,
    SpanRef, StructureKind, rights::TravelDirection,
};
use serde::{Serialize, Serializer};

#[derive(Clone, Debug)]
pub struct Section {
    pub span: SpanRef,
    pub clearance: ClearanceProfile,
}

impl Serialize for Section {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        (
            Digest::hash(&self.span.canonical_bytes()),
            self.clearance.reference().0,
        )
            .serialize(s)
    }
}

impl RouteBook {
    pub(in crate::generated::shortline) fn build(
        t: &GeneratedTables,
        rail: &ShortlineProfile,
        terms: Terms,
        card: Digest,
    ) -> Result<Self, WorldError> {
        let net = &t.network;
        let distances = PhysicalRoutes::from_topology(net, net.yard)
            .ok_or_else(|| invalid(permissions::UNROUTABLE))?;
        let approach = net
            .links
            .iter()
            .find(|l| l.kind == LinkKind::YardLead)
            .ok_or_else(|| invalid("missing Shortline approach"))?
            .length
            .get();
        let profile = rail.rail_profile();
        let mut source = None;
        for step in &profile.support {
            match &step.value {
                ProfileSupport::AtGrade { .. } => (),
                ProfileSupport::Structure(b)
                    if b.kind == StructureKind::Bridge
                        && b.key.span == profile.span
                        && b.key.s0 == step.s0
                        && b.key.s1 == step.s1
                        && source.is_none() =>
                {
                    source = Some(b.key)
                }
                _ => {
                    return Err(invalid(
                        "unrated Shortline structure or unsupported interval",
                    ));
                }
            }
        }
        let source = source.ok_or_else(|| invalid("missing Shortline profile bridge"))?;
        let low = source.s0.offset().get();
        let high = source.s1.offset().get();
        let mut sections = Vec::new();
        let mut bridge = None;
        for (index, link) in net.links.iter().enumerate() {
            let full = permissions::span(net, link.id)?;
            let length = link.length.get();
            let main = link.kind == LinkKind::Main;
            let at = if main {
                distances
                    .path_to(link.from)
                    .and_then(|p| u64::try_from(p.distance_mm).ok())
                    .and_then(|d| d.checked_sub(approach))
                    .ok_or_else(|| invalid("unlocated Shortline main track"))?
            } else {
                0
            };
            let mut cuts = vec![0, length];
            if main {
                for change in rail.curve_changes().chain([low, high]) {
                    if let Some(x) = change.checked_sub(at)
                        && x > 0
                        && x < length
                    {
                        cuts.push(x);
                    }
                }
                cuts.sort_unstable();
                cuts.dedup();
            }
            for pair in cuts.windows(2) {
                let span = SpanRef::linear(
                    full.link(),
                    Mm::new(pair[0]),
                    Mm::new(pair[1]),
                    full.track(),
                )
                .map_err(|_| invalid("bad Shortline clearance interval"))?;
                let start = at + pair[0];
                let end = at + pair[1];
                let curve = if main {
                    rail.sample(start)
                        .map_err(|_| invalid("missing Shortline curvature"))?
                        .curve_radius_m
                        .map(|m| CurveGeometry {
                            radius_mm: u64::from(m) * 1000,
                            superelevation_mm: terms.cant_mm,
                            rail_centres_mm: terms.rail_centres_mm,
                        })
                } else {
                    None
                };
                let outline = if main && start < high && low < end {
                    // The authored 10.0–10.4 km level bridge is between the
                    // first two customers in every admitted layout.
                    if start != low || end != high || bridge.is_some() {
                        return Err(invalid("unresolved split of the Shortline bridge"));
                    }
                    let asset = t
                        .assets
                        .get(index)
                        .filter(|a| {
                            t.resources.get(index).is_some_and(|r| {
                                a.value.resource == r.key
                                    && r.value.span == Digest::hash(&full.canonical_bytes())
                            })
                        })
                        .ok_or_else(|| invalid("unmapped bridge track"))?;
                    bridge = Some(Bridge::project(source, full, span, asset.key)?);
                    terms.bridge_mm
                } else if link.kind == LinkKind::CustomerSpur {
                    terms.industry_mm
                } else {
                    terms.free_mm
                };
                sections.push(Section {
                    span,
                    clearance: ClearanceProfile {
                        side: EnvelopeSide::RouteFreeSpace,
                        basis: EnvelopeBasis::Static,
                        outline: rectangle(outline)?,
                        support: Some((span, span.start(), span.end())),
                        curve,
                        evidence: vec![],
                        status: ClearanceStatus::ScenarioEnvelope { card },
                    },
                });
            }
        }
        let book = Self {
            card,
            network: net.digest(),
            terms,
            sections,
            bridge: bridge.ok_or_else(|| invalid("no track carries the profile bridge"))?,
        };
        for &span in net.graph.spans() {
            book.coverage(span, TravelDirection::Increasing)?;
        }
        Ok(book)
    }
}
