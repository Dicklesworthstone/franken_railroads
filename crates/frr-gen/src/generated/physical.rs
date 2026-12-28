//! Load the synthetic Shortline-1 physical inputs as one checked set. The
//! input files have byte pins. The world card additionally names the exact
//! RailProfile that a producer puts in its manifest (BD-0327, OR1-09).
use frr_core::ContentHash;
use frr_net_schema::ProfileDigest;
use serde::{Deserialize, Serialize};

use crate::{
    card::{Card, FxPathCard, binding_matches},
    performance::{self, PerformanceError, ShortlinePerformance},
    profile::{self, ProfileError, ShortlineProfile},
    world::{WorldError, invalid},
};

const WORLD: &str = include_str!("../../cards/shortline-v1.toml");
const ID: &str = "gen:shortline/v1";
pub const PROFILE_ID: &str = "profile:sl1-synthetic/v1";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorldCard {
    id: String,
    parameters: ContentHash,
    physical: PhysicalDigests,
    fx: FxPathCard,
    operating: super::shortline::OperatingCard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhysicalDigests {
    #[serde(rename = "davis:sl1-synthetic/v1")]
    pub davis: ContentHash,
    #[serde(rename = "tedb:sl1-synthetic/v1")]
    pub tedb: ContentHash,
    #[serde(rename = "profile:sl1-synthetic/v1", with = "profile_hex")]
    pub profile: ProfileDigest,
}

// Use the canonical digest's existing lowercase hex representation without
// introducing another profile type or changing frr-net-schema's wire format.
mod profile_hex {
    use super::*;
    pub fn serialize<S: serde::Serializer>(value: &ProfileDigest, s: S) -> Result<S::Ok, S::Error> {
        value.to_content_hash().serialize(s)
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<ProfileDigest, D::Error> {
        Ok(ProfileDigest(ContentHash::deserialize(d)?.to_bytes()))
    }
}

/// An accepted set cannot be assembled from individually unchecked parts.
pub struct ShortlineCards {
    model: ShortlinePerformance,
    profile: ShortlineProfile,
    digests: PhysicalDigests,
    pub(super) fx: FxPathCard,
    pub(super) operating: super::shortline::OperatingBinding,
}

impl ShortlineCards {
    pub fn load() -> Result<Self, WorldError> {
        Self::from_card_bytes(performance::DAVIS, performance::TEDB, profile::CARD)
    }

    pub fn from_card_bytes(davis: &str, tedb: &str, profile: &str) -> Result<Self, WorldError> {
        Self::bind(WORLD, davis, tedb, profile)
    }

    fn bind(world: &str, davis: &str, tedb: &str, profile: &str) -> Result<Self, WorldError> {
        Self::checked(world, davis, tedb, profile, super::registry::YARD)
    }

    /// Check an external world and yard against the registered synthetic release.
    pub fn checked(
        source: &str,
        davis: &str,
        tedb: &str,
        profile: &str,
        yard: &str,
    ) -> Result<Self, WorldError> {
        let world: WorldCard =
            toml::from_str(source).map_err(|_| invalid("invalid Shortline world card"))?;
        let card = Card::resolve(ID).ok_or_else(|| invalid("missing Shortline parameters"))?;
        if world.id != card.id || world.parameters != card.digest() {
            return Err(WorldError::CardBindingMismatch { card: ID });
        }
        let model = ShortlinePerformance::from_card_bytes(davis, tedb).map_err(|e| match e {
            PerformanceError::CardMismatch(card) => WorldError::CardBindingMismatch { card },
            _ => invalid("invalid Shortline performance card"),
        })?;
        let profile = ShortlineProfile::from_card_bytes(profile).map_err(|e| match e {
            ProfileError::CardMismatch => WorldError::CardBindingMismatch { card: PROFILE_ID },
            _ => invalid("invalid Shortline rail profile"),
        })?;
        let [davis, tedb] = model.card_digests();
        let digests = PhysicalDigests {
            davis,
            tedb,
            profile: profile.rail_profile().profile_digest(),
        };
        for (card, matches) in [
            (
                "davis:sl1-synthetic/v1",
                world.physical.davis == digests.davis,
            ),
            ("tedb:sl1-synthetic/v1", world.physical.tedb == digests.tedb),
            (PROFILE_ID, world.physical.profile == digests.profile),
        ] {
            if !binding_matches(card, matches) {
                return Err(WorldError::CardBindingMismatch { card });
            }
        }
        let operating = world.operating.bind(card, source, yard)?;
        if source != WORLD || !world.fx.series.is_empty() {
            return Err(WorldError::CardBindingMismatch { card: ID });
        }
        Ok(Self {
            fx: world.fx,
            operating,
            model,
            profile,
            digests,
        })
    }

    pub fn digests(&self) -> PhysicalDigests {
        self.digests
    }

    pub fn digest(&self) -> ContentHash {
        self.operating.digest
    }

    pub fn fx(&self) -> &FxPathCard {
        &self.fx
    }

    pub(super) fn into_inputs(
        self,
    ) -> (
        ShortlineProfile,
        FxPathCard,
        super::shortline::OperatingBinding,
    ) {
        (self.profile, self.fx, self.operating)
    }

    pub fn into_parts(self) -> (ShortlinePerformance, ShortlineProfile) {
        (self.model, self.profile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_world_pin_is_checked_against_the_decoded_inputs() {
        let expected = ShortlineCards::load().unwrap().digests();
        for (name, digest) in [
            ("davis:sl1-synthetic/v1", expected.davis),
            ("tedb:sl1-synthetic/v1", expected.tedb),
            (PROFILE_ID, expected.profile.to_content_hash()),
            (ID, Card::resolve(ID).unwrap().digest()),
        ] {
            let world = WORLD.replacen(&digest.to_string(), &"0".repeat(64), 1);
            assert_ne!(world, WORLD);
            assert!(
                matches!(
                    ShortlineCards::bind(&world, performance::DAVIS, performance::TEDB, profile::CARD),
                    Err(WorldError::CardBindingMismatch { card }) if card == name
                ),
                "accepted a stale {name} pin"
            );
        }
        let missing = WORLD
            .lines()
            .filter(|line| !line.contains(PROFILE_ID))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            ShortlineCards::bind(
                &missing,
                performance::DAVIS,
                performance::TEDB,
                profile::CARD
            )
            .is_err()
        );
        eprintln!("Checked all three physical pins, parameter identity and missing profile.");
    }
}
