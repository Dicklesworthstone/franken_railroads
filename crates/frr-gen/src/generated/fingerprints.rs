//! Negative evidence only. A hit disqualifies the draft. Absence here says
//! nothing about which public releases, if any, support a network claim.
use super::{Digest, WorldError, invalid};
use crate::GeneratedTopology;
use sha2::{Digest as _, Sha256};

const BYTES: &[u8] = include_bytes!("../../../../registries/generated_topology_fingerprints.bin");

pub(super) struct Index(&'static [[u8; 16]]);

impl Index {
    pub(super) fn from_registry(entries: usize, digest: Digest) -> Result<Self, WorldError> {
        let (keys, tail) = BYTES.as_chunks::<16>();
        if !tail.is_empty()
            || keys.is_empty()
            || entries != keys.len()
            || Digest::hash(BYTES) != digest
            || keys.windows(2).any(|w| w[0] >= w[1])
        {
            return Err(invalid("incomplete generated exclusion index"));
        }
        Ok(Self(keys))
    }

    fn contains(&self, kind: &str, value: &str) -> bool {
        let hash = Sha256::digest(format!("frr.gen.exclusion.v1\0{kind}\0{value}"));
        self.0.binary_search_by(|v| v[..].cmp(&hash[..16])).is_ok()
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
        // Screen the canonical graph that downstream readers receive. A
        // second index of track details cannot substitute for its incidence.
        let edges = network.graph.edges();
        for &(_, from, to) in edges {
            let (a, b) = (from.get(), to.get());
            if self.contains("adjacency", &format!("{}/{}", a.min(b), a.max(b))) {
                return Err(invalid("real adjacency in generated topology"));
            }
        }
        if edges.iter().copied().ne(network
            .links
            .iter()
            .map(|edge| (edge.id, edge.from, edge.to)))
        {
            return Err(invalid("generated graph and track endpoints disagree"));
        }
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
