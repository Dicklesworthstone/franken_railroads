//! Licence-lane wire values and the monotone taint join (BD-0012.1).
//!
//! Attribution obligations are independent of lane choice. A private input
//! dominates the output lane even when a share-alike input is also present;
//! that combination is internal-only, never publishable as Open.

use crate::digest::Digest;
use core::{fmt, str::FromStr};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LicenceLane {
    Open,
    ShareAlike,
    Private,
}

/// HYPOTHESIS wire-v1 width; Waybill owns partner admission and meaning.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PartnerId(u32);

impl PartnerId {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// Content address of a registered obligation (HYPOTHESIS wire-v1 shape).
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AttributionId(Digest);

impl AttributionId {
    pub const fn new(digest: Digest) -> Self {
        Self(digest)
    }
    pub const fn digest(self) -> Digest {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PrivateScope {
    Partner(PartnerId),
    Internal(SrcId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrcIdError {
    pub value: String,
}

impl fmt::Display for SrcIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "source id {:?} must match SRC-(US|CA|MX|NA|OSM)-[0-9]{{3}}",
            self.value
        )
    }
}

impl std::error::Error for SrcIdError {}

/// Opaque versions shared by the renderer and the custody envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RendererVersion(pub Digest);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SealedRunNamespace(pub Digest);

/// A world, a renderer version and a sealed-run namespace (§14.4); absorbing under NL-9.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyntheticOrigin {
    pub world: Digest,
    pub renderer: RendererVersion,
    pub run_namespace: SealedRunNamespace,
}

/// Cross-layer input to a synthetic importer. The receiver pins the
/// expected origin and schema independently. No marker is added to the
/// ordinary source bytes seen by the parser.
pub trait SyntheticReport {
    fn origin(&self) -> SyntheticOrigin;
    fn schema(&self) -> &SchemaVersion;
    fn reads(&self) -> &Taint;
    fn payload(&self) -> Vec<u8>;
}

/// A source's schema version; a minor bump may only add columns.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemaVersion {
    pub source: SrcId,
    pub major: u16,
    pub minor: u16,
}

/// A syntactically valid source id. The source registry owns never-reuse rules.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SrcId(String);

impl SrcId {
    pub fn new(value: impl Into<String>) -> Result<Self, SrcIdError> {
        let value = value.into();
        let valid = value
            .strip_prefix("SRC-")
            .and_then(|s| s.split_once('-'))
            .is_some_and(|(region, number)| {
                matches!(region, "US" | "CA" | "MX" | "NA" | "OSM")
                    && number.len() == 3
                    && number.bytes().all(|b| b.is_ascii_digit())
            });
        if valid {
            Ok(Self(value))
        } else {
            Err(SrcIdError { value })
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for SrcId {
    type Err = SrcIdError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}
impl fmt::Display for SrcId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Serialize for SrcId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}
impl<'de> Deserialize<'de> for SrcId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(String::deserialize(deserializer)?).map_err(de::Error::custom)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Taint {
    attribution: BTreeSet<AttributionId>,
    share_alike: bool,
    private: BTreeSet<PrivateScope>,
}

impl Taint {
    pub fn new(
        attribution: BTreeSet<AttributionId>,
        share_alike: bool,
        private: BTreeSet<PrivateScope>,
    ) -> Self {
        Self {
            attribution,
            share_alike,
            private,
        }
    }

    pub fn attribution(&self) -> &BTreeSet<AttributionId> {
        &self.attribution
    }
    pub const fn share_alike(&self) -> bool {
        self.share_alike
    }
    pub fn private(&self) -> &BTreeSet<PrivateScope> {
        &self.private
    }

    /// Union of obligations and scopes, and logical OR of the share-alike bit
    /// (monotone, commutative, associative, idempotent: PO-SRC-2, BD-0025.3).
    pub fn join(&self, other: &Taint) -> Taint {
        #[cfg(not(feature = "mut-join-drop-sharealike"))]
        let share_alike = self.share_alike || other.share_alike;
        #[cfg(feature = "mut-join-drop-sharealike")]
        let share_alike = {
            // §39.6 planted potency mutant (BD-0025.3 test 1): AND instead of OR.
            eprintln!(
                "MUTANT_ACTIVATED: mut-join-drop-sharealike (share-alike bits joined with AND)"
            );
            self.share_alike && other.share_alike
        };
        Taint {
            attribution: self
                .attribution
                .union(&other.attribution)
                .copied()
                .collect(),
            share_alike,
            private: self.private.union(&other.private).cloned().collect(),
        }
    }

    pub fn lane(&self) -> LicenceLane {
        if !self.private.is_empty() {
            LicenceLane::Private
        } else if self.share_alike {
            LicenceLane::ShareAlike
        } else {
            LicenceLane::Open
        }
    }

    pub fn publishable_open(&self) -> bool {
        !self.share_alike && self.private.is_empty()
    }

    pub fn internal_only(&self) -> bool {
        self.share_alike && !self.private.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::digest::Blake3;

    #[test]
    fn src_id_and_private_scope() {
        for accepted in [
            "SRC-US-001",
            "SRC-CA-002",
            "SRC-MX-003",
            "SRC-NA-004",
            "SRC-OSM-123",
        ] {
            let value: SrcId = accepted.parse().unwrap();
            assert_eq!(value.as_str(), accepted);
            let encoded = serde_json::to_string(&value).unwrap();
            assert_eq!(serde_json::from_str::<SrcId>(&encoded).unwrap(), value);
        }
        for rejected in [
            "SRC-XX-001",
            "SRC-US-01",
            "src-us-001",
            "SRC-US-0001",
            "SRC-US-001\n",
            "SRC-US-１２３",
            "SRC--001",
        ] {
            assert!(
                rejected.parse::<SrcId>().is_err(),
                "must reject {rejected:?}"
            );
            assert!(
                serde_json::from_str::<SrcId>(&serde_json::to_string(rejected).unwrap()).is_err()
            );
        }
        let partner = PrivateScope::Partner(PartnerId::new(3));
        let internal = PrivateScope::Internal("SRC-CA-002".parse().unwrap());
        assert_ne!(partner, internal);
        for scope in [partner, internal] {
            let bytes = serde_json::to_vec(&scope).unwrap();
            assert_eq!(
                serde_json::from_slice::<PrivateScope>(&bytes).unwrap(),
                scope
            );
        }
        eprintln!(
            "src_id_and_private_scope: region grammar, case, width and distinct private scopes checked"
        );
    }

    fn generated_taint(seed: &mut u64) -> Taint {
        // A fixed fixture generator, never ambient entropy or a production RNG.
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        let bits = *seed;
        let attribution = (0..4)
            .filter(|i| bits & (1 << i) != 0)
            .map(|i| AttributionId::new(Blake3::from_bytes([i as u8; 32])))
            .collect();
        let mut private = BTreeSet::new();
        if bits & 16 != 0 {
            private.insert(PrivateScope::Partner(PartnerId::new(3)));
        }
        if bits & 32 != 0 {
            private.insert(PrivateScope::Internal("SRC-CA-002".parse().unwrap()));
        }
        Taint::new(attribution, bits & 64 != 0, private)
    }

    #[test]
    fn taint_join_props() {
        const SEED: u64 = 0xbd00_1201;
        let mut seed = SEED;
        for case in 0..128 {
            let a = generated_taint(&mut seed);
            let b = generated_taint(&mut seed);
            let c = generated_taint(&mut seed);
            let joined = a.join(&b);
            assert_eq!(joined, b.join(&a), "commutativity at case {case}");
            assert_eq!(a.join(&a), a, "idempotence at case {case}");
            assert_eq!(
                joined.join(&c),
                a.join(&b.join(&c)),
                "associativity at case {case}"
            );
            assert!(a.attribution.is_subset(&joined.attribution));
            assert!(b.attribution.is_subset(&joined.attribution));
            assert!(a.private.is_subset(&joined.private));
            assert!(b.private.is_subset(&joined.private));
            assert!(!a.share_alike || joined.share_alike);
            assert!(!b.share_alike || joined.share_alike);
            let expected = if !joined.private.is_empty() {
                LicenceLane::Private
            } else if joined.share_alike {
                LicenceLane::ShareAlike
            } else {
                LicenceLane::Open
            };
            assert_eq!(joined.lane(), expected, "lane at case {case}");
            assert_eq!(
                joined.publishable_open(),
                !joined.share_alike && joined.private.is_empty()
            );
            assert_eq!(
                joined.internal_only(),
                joined.share_alike && !joined.private.is_empty()
            );
            let bytes = serde_json::to_vec(&joined).unwrap();
            assert_eq!(
                serde_json::to_vec(&serde_json::from_slice::<Taint>(&bytes).unwrap()).unwrap(),
                bytes
            );
        }
        eprintln!(
            "taint_join_props: seed={SEED:#x}; 128 three-set cases; commutative, associative, idempotent, monotone"
        );
    }

    #[test]
    fn attribution_survives_open_and_private_share_alike_joins() {
        let obligation = AttributionId::new(Blake3::from_bytes([7; 32]));
        let open = Taint::new(BTreeSet::from([obligation]), false, BTreeSet::new());
        assert_eq!(open.lane(), LicenceLane::Open);
        assert!(open.publishable_open());
        let share_alike = Taint::new(BTreeSet::new(), true, BTreeSet::new());
        assert_eq!(share_alike.lane(), LicenceLane::ShareAlike);
        assert!(!share_alike.publishable_open() && !share_alike.internal_only());
        assert_eq!(open.join(&share_alike).lane(), LicenceLane::ShareAlike);
        let private = Taint::new(
            BTreeSet::new(),
            false,
            BTreeSet::from([PrivateScope::Partner(PartnerId::new(4))]),
        );
        let joined = open.join(&share_alike).join(&private);
        assert_eq!(joined.lane(), LicenceLane::Private);
        assert!(joined.internal_only());
        assert!(!joined.publishable_open());
        assert!(joined.attribution().contains(&obligation));
        assert!(
            serde_json::from_str::<Taint>(r#"{"attribution":[],"private":[]}"#).is_err(),
            "omitted share-alike information must not default to Open"
        );
    }
}
