//! The standing and two witness identities travel with lower-layer data
//! (including yard specifications). Gauge owns their meaning and admission.
//! These are the existing §8.6 envelope fields, with no outer wire header.

use crate::digest::ContentHash;
use serde::{Deserialize, Serialize};

/// Opaque versioned reference carrying a content hash and schema/object version.
///
/// Fields are private so callers cannot forge or mutate inner bytes directly.
macro_rules! versioned_ref {
    ($($(#[$meta:meta])* $name:ident),+ $(,)?) => {$(
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct $name {
            digest: ContentHash,
            version: u32,
        }

        impl $name {
            pub const fn new(digest: ContentHash, version: u32) -> Self {
                Self { digest, version }
            }

            pub const fn from_digest(digest: ContentHash) -> Self {
                Self { digest, version: 1 }
            }

            pub const fn digest(self) -> ContentHash {
                self.digest
            }

            pub const fn version(self) -> u32 {
                self.version
            }

            pub fn to_bytes(self) -> [u8; 36] {
                let mut out = [0u8; 36];
                out[..32].copy_from_slice(self.digest.as_bytes());
                out[32..].copy_from_slice(&self.version.to_be_bytes());
                out
            }

            pub fn encode_canonical(&self, out: &mut Vec<u8>) {
                out.extend_from_slice(&self.to_bytes());
            }
        }
    )+};
}

versioned_ref!(
    /// Independent qualification receipt reference (§7.3, §8.6).
    QualificationRef,
    /// Certified verification witness reference (§7.3, §8.6).
    VerificationRef,
);

/// The single workspace definition of `EvidenceColour` (§7.3, §8.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EvidenceColour {
    Verified { witness: VerificationRef },
    Validated { receipt: QualificationRef },
    Estimated,
    Unrated,
}

impl EvidenceColour {
    /// Rank for monotone provenance floor computation (higher = stronger standing).
    pub const fn rank(self) -> u8 {
        match self {
            Self::Unrated => 0,
            Self::Estimated => 1,
            Self::Validated { .. } => 2,
            Self::Verified { .. } => 3,
        }
    }

    pub fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Verified { witness } => {
                out.push(0);
                witness.encode_canonical(out);
            }
            Self::Validated { receipt } => {
                out.push(1);
                receipt.encode_canonical(out);
            }
            Self::Estimated => out.push(2),
            Self::Unrated => out.push(3),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gauge_standing_keeps_envelope_encoding_and_rank() {
        let digest = ContentHash::hash(b"yard");
        let version = 0x12345678_u32;
        let witness = VerificationRef::new(digest, version);
        let receipt = QualificationRef::new(digest, version);
        for (tag, colour) in [
            EvidenceColour::Verified { witness },
            EvidenceColour::Validated { receipt },
            EvidenceColour::Estimated,
            EvidenceColour::Unrated,
        ]
        .into_iter()
        .enumerate()
        {
            let mut actual = vec![55];
            colour.encode_canonical(&mut actual);
            let mut expected = vec![55, tag as u8];
            if tag < 2 {
                expected.extend_from_slice(digest.as_bytes());
                expected.extend_from_slice(&version.to_be_bytes());
            }
            assert_eq!(colour.rank(), 3 - tag as u8);
            assert_eq!(actual, expected, "{colour:?}");
            let json = serde_json::to_string(&colour).unwrap();
            assert_eq!(
                serde_json::from_str::<EvidenceColour>(&json).unwrap(),
                colour
            );
        }
        eprintln!("all four Gauge standings keep tags, ranks and 36-byte proof references");
    }
}
