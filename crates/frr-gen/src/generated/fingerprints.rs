//! Negative evidence only. A hit disqualifies the draft. Absence here says
//! nothing about which public releases, if any, support a network claim.
use super::{
    Digest, TopologySpec, WorldError, WorldSpec, WorldStreams, WorldUse, invalid, registry,
};
use crate::GeneratedTopology;
use frr_net_schema::TopologyLineage;
use sha2::{Digest as _, Sha256};

const BYTES: &[u8] = include_bytes!("../../../../registries/generated_topology_fingerprints.bin");

/// Exclusion only. Passing this check is never sufficient to open a sealed
/// run, establish rights, or issue a qualification receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlindedExclusion {
    Unregistered,
    RealAdjacency,
    Lineage,
    InconsistentGraph,
}

/// Check a draft before accepting it as a generated topology for a blind
/// campaign. Names never stand in for a lookup of the actual incidence.
pub fn check_blinded_topology(network: &GeneratedTopology) -> Result<(), BlindedExclusion> {
    let registered = registry::lookup(network.card).map_err(|_| BlindedExclusion::Unregistered)?;
    let expected = TopologyLineage::Generated {
        grammar: Digest::hash(crate::GRAMMAR),
        parameters: registered.card.digest(),
    };
    if network.lineage != expected {
        return Err(BlindedExclusion::Lineage);
    }
    registered.exclusions.check_graph(network)
}

/// Even a third-party family may supply only a digest in its realization.
/// An unrecognized recipe or substituted graph cannot clear the exclusion
/// check by dropping the underlying graph and claiming Generated lineage.
pub(crate) fn check_enrollment(
    owner: &crate::world::Evaluator,
    spec: &WorldSpec,
    streams: &WorldStreams,
    supplied: Digest,
) -> Result<(), WorldError> {
    let rejected = || WorldError::IneligibleUse(WorldUse::BlindedPolicyQualification);
    let card = ["gen:shortline-mini/v1", "gen:shortline/v1"]
        .into_iter()
        .find(|id| TopologySpec::shortline(id).as_ref() == Ok(&spec.topology))
        .ok_or_else(rejected)?;
    let drawn = streams.shortline(spec, card)?;
    owner.screen_blinded(&drawn).map_err(|_| rejected())?;
    if drawn.graph.digest() != supplied {
        return Err(rejected());
    }
    Ok(())
}

pub(super) struct Index(&'static [[u8; 16]]);

impl Index {
    pub(super) fn from_registry(entries: usize, digest: Digest) -> Result<Self, WorldError> {
        Ok(Self(Self::checked_keys(BYTES, entries, digest)?))
    }

    pub(super) fn checked_keys(
        bytes: &[u8],
        entries: usize,
        digest: Digest,
    ) -> Result<&[[u8; 16]], WorldError> {
        let (keys, tail) = bytes.as_chunks::<16>();
        if !tail.is_empty()
            || keys.is_empty()
            || entries != keys.len()
            || Digest::hash(bytes) != digest
            || keys.windows(2).any(|w| w[0] >= w[1])
        {
            return Err(invalid("incomplete generated exclusion index"));
        }
        Ok(keys)
    }

    fn contains(&self, kind: &str, value: &str) -> bool {
        let hash = Sha256::digest(format!("frr.gen.exclusion.v1\0{kind}\0{value}"));
        self.0.binary_search_by(|v| v[..].cmp(&hash[..16])).is_ok()
    }

    fn check_graph(&self, network: &GeneratedTopology) -> Result<(), BlindedExclusion> {
        // Screen the canonical graph that downstream readers receive. A
        // second index of track details cannot substitute for its incidence.
        let edges = network.graph.edges();
        for &(_, from, to) in edges {
            let (a, b) = (from.get(), to.get());
            if self.contains("adjacency", &format!("{}/{}", a.min(b), a.max(b))) {
                return Err(BlindedExclusion::RealAdjacency);
            }
        }
        if edges.iter().copied().ne(network
            .links
            .iter()
            .map(|edge| (edge.id, edge.from, edge.to)))
        {
            return Err(BlindedExclusion::InconsistentGraph);
        }
        Ok(())
    }

    /// Anchor incidence is tested independently of link id, direction,
    /// coordinates and the name of the scenario. No foreign key or location
    /// is permitted, even if it was absent from the archived reference cut.
    pub(super) fn screen(
        &self,
        network: &GeneratedTopology,
        names: impl IntoIterator<Item = impl AsRef<str>>,
        coordinates_e4: &[[i32; 2]],
        filing_keys: &[String],
    ) -> Result<(), WorldError> {
        self.check_graph(network).map_err(|error| match error {
            BlindedExclusion::RealAdjacency => invalid("real adjacency in generated topology"),
            _ => invalid("generated graph and track endpoints disagree"),
        })?;
        for [lon, lat] in coordinates_e4 {
            if self.contains("coordinate", &format!("{lon}/{lat}")) {
                return Err(invalid("real coordinate in generated topology"));
            }
        }
        for name in names {
            if self.contains("name", &name.as_ref().trim().to_uppercase()) {
                return Err(invalid("real operating name in generated topology"));
            }
        }
        for key in filing_keys {
            if self.contains("name", &key.trim().to_uppercase()) {
                return Err(invalid("real company identifier in generated topology"));
            }
        }
        if !coordinates_e4.is_empty() || !filing_keys.is_empty() {
            return Err(invalid(
                "external geography or company key in generated topology",
            ));
        }
        Ok(())
    }
}
