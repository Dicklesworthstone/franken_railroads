use std::collections::{BTreeMap, btree_map::Entry};

use crate::SchemaError;
use frr_core::{ContentHash, key::SnapshotId, quantity::Mm};

/// Internal, scenario or twin-minted identity. No external ID contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnchorId(u128);

impl AnchorId {
    pub const fn new(value: u128) -> Self {
        Self(value)
    }
    pub const fn get(self) -> u128 {
        self.0
    }
    pub const fn to_bytes(self) -> [u8; 16] {
        self.0.to_be_bytes()
    }
}

/// Internal carrier identity. A geometry revision keeps this ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LinkId(u128);

impl LinkId {
    pub const fn to_bytes(self) -> [u8; 16] {
        self.0.to_be_bytes()
    }
    pub const fn get(self) -> u128 {
        self.0
    }
    pub(crate) fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(u128::from_be_bytes(bytes))
    }
}

/// Birth evidence of an Open, generated carrier under a synthetic release.
/// A grammar row can be split into multiple carriers at internal anchors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkBirthKey {
    release: SnapshotId,
    endpoints: [AnchorId; 2],
    row: u64,
    source_start: Mm,
    source_end: Mm,
}

impl LinkBirthKey {
    pub fn generated(
        release: SnapshotId,
        from: AnchorId,
        to: AnchorId,
        row: u64,
        source_start: Mm,
        source_end: Mm,
    ) -> Result<Self, SchemaError> {
        if source_start >= source_end {
            return Err(SchemaError::InvalidInterval);
        }
        Ok(Self {
            release,
            endpoints: [from.min(to), from.max(to)],
            row,
            source_start,
            source_end,
        })
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        // The two tags identify the Open lane and synthetic row release.
        // A future publisher footprint gets a different release discriminator.
        let mut out = vec![0, 0];
        out.extend_from_slice(&self.release.0.to_bytes());
        for endpoint in self.endpoints {
            out.extend_from_slice(&endpoint.to_bytes());
        }
        out.extend_from_slice(&1u64.to_be_bytes()); // one ordered source interval
        out.extend_from_slice(&self.row.to_be_bytes());
        out.extend_from_slice(&self.source_start.get().to_be_bytes());
        out.extend_from_slice(&self.source_end.get().to_be_bytes());
        out
    }
}

/// Keeps each minted ID's birth key to distinguish a retry from a collision.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkIdRegistry(BTreeMap<LinkId, LinkBirthKey>);

impl LinkIdRegistry {
    pub fn mint(&mut self, key: &LinkBirthKey) -> Result<LinkId, SchemaError> {
        let mut bytes = b"frr.link.v2".to_vec();
        bytes.extend_from_slice(&key.canonical_bytes());
        let hash = ContentHash::hash(&bytes);
        let mut prefix = [0; 16];
        prefix.copy_from_slice(&hash.as_bytes()[..16]);
        self.record(LinkId::from_bytes(prefix), key)
    }

    fn record(&mut self, id: LinkId, key: &LinkBirthKey) -> Result<LinkId, SchemaError> {
        match self.0.entry(id) {
            Entry::Occupied(entry) if entry.get() != key => Err(SchemaError::IdentityCollision(id)),
            Entry::Occupied(_) => Ok(id),
            Entry::Vacant(entry) => {
                entry.insert(key.clone());
                Ok(id)
            }
        }
    }

    pub fn birth_key(&self, id: LinkId) -> Option<&LinkBirthKey> {
        self.0.get(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linkid_collision_typed_failure() {
        let mut registry = LinkIdRegistry::default();
        let mut first = LinkBirthKey::generated(
            SnapshotId(frr_core::key::Sha256([3; 32])),
            AnchorId(1),
            AnchorId(2),
            0,
            Mm::ZERO,
            Mm::new(10),
        )
        .unwrap();
        let id = registry.mint(&first).unwrap();
        first.row = 1;
        assert_eq!(
            registry.record(id, &first),
            Err(SchemaError::IdentityCollision(id))
        );
        assert_eq!(registry.birth_key(id).unwrap().row, 0);
    }
}
