//! The layout keeps its original v1 identity. The scenario additionally
//! commits the shared yard, physical profile, deny set and retry rule.
use super::{Card, Digest, PhysicalDigests, ShortlineCards, WorldError, invalid, root};
use crate::{GRAMMAR, profile::ShortlineProfile};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub(super) const REGISTRY: &str = include_str!("../../../../registries/generated_topology.toml");
pub(super) const YARD: &str = include_str!("../../../../fixtures/yard/fx-flat-1.toml");
const PROFILE: &[u8] = include_bytes!("../../cards/profile-sl1-v1.toml");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Registry {
    schema_version: u16,
    grammar: String,
    rules: Digest,
    profile: Digest,
    yard: String,
    yard_digest: Digest,
    exclusions: Exclusions,
    resample: Resample,
    card: Vec<Parameters>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Parameters {
    id: String,
    miles: u32,
    customers: u32,
    siding_every: u32,
    interchanges: u32,
    parameters: Digest,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Exclusions {
    disposition: String,
    entries: usize,
    digest: Digest,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Resample {
    rule: String,
    attempts: u8,
}

pub(super) struct Registered {
    pub card: Card,
    pub yard: Digest,
    pub profile: Digest,
    pub rail: ShortlineProfile,
    pub physical: Option<PhysicalDigests>,
    pub fx: crate::card::FxPathCard,
    pub shortline: Option<super::shortline::OperatingBinding>,
    pub mini: Option<super::mini::MiniCard>,
    pub exclusions: super::fingerprints::Index,
    pub attempts: u8,
    pub policy: Digest,
    pub scenario: Digest,
}

fn checked_registry(text: &str, yard: &str, profile: &[u8]) -> Result<Registry, WorldError> {
    let r: Registry = toml::from_str(text).map_err(|_| invalid("generated registry encoding"))?;
    if r.schema_version != 1
        || r.grammar != "shortline-topology/v1"
        || r.rules != Digest::hash(GRAMMAR)
        || r.card.len() != 2
        || r.resample.rule != "retry-unauthorized-route-by-attempt/v1"
        || r.resample.attempts == 0
        || r.exclusions.disposition != "CapturedUnpinned"
    {
        return Err(invalid("bad generated family inputs"));
    }
    super::shortline::flat_yard(yard, &r.yard, r.yard_digest)?;
    let mut seen = BTreeSet::new();
    for row in &r.card {
        let c = Card::resolve(&row.id).ok_or_else(|| invalid("unrecognized registry card"))?;
        if c.id != row.id
            || !seen.insert(c.id)
            || row.parameters != c.digest()
            || row.miles != c.spine_miles
            || row.customers != c.customers
            || row.siding_every != c.siding_every
            || row.interchanges != 1
        {
            return Err(invalid("physical card and registry differ"));
        }
    }
    if r.profile != Digest::hash(profile) {
        return Err(WorldError::CardBindingMismatch {
            card: super::PROFILE_ID,
        });
    }
    Ok(r)
}

/// Check the caller's checkout, including the complete exclusion index.
/// The compiled-in copies are only for running the registered family.
pub fn validate_registry(
    text: &str,
    yard: &str,
    profile: &str,
    fingerprints: &[u8],
) -> Result<usize, WorldError> {
    let r = checked_registry(text, yard, profile.as_bytes())?;
    ShortlineProfile::from_card_bytes(profile)
        .map_err(|_| invalid("invalid Shortline rail profile"))?;
    super::fingerprints::Index::checked_keys(
        fingerprints,
        r.exclusions.entries,
        r.exclusions.digest,
    )?;
    Ok(r.card.len())
}

pub(super) fn lookup(id: &str) -> Result<Registered, WorldError> {
    registration(id, None)
}

/// Use the same generated geometry, profile and exclusions with a different
/// terminal. The flat yard is not part of the hump scenario's card set.
pub(super) fn hump(id: &str, yard: Digest, variant: Digest) -> Result<Registered, WorldError> {
    registration(id, Some((yard, variant)))
}

fn registration(id: &str, hump: Option<(Digest, Digest)>) -> Result<Registered, WorldError> {
    let card = Card::resolve(id).ok_or_else(|| invalid("unknown generated parameter card"))?;
    let r = checked_registry(REGISTRY, YARD, PROFILE)?;
    let policy = root("frr.gen.resample/v1", &r.resample)?;
    let yard = hump.map_or(r.yard_digest, |(digest, _)| digest);
    let base = root(
        "frr.gen.card-set/v1",
        (
            r.rules,
            card.digest(),
            r.profile,
            yard,
            r.exclusions.digest,
            policy,
        ),
    )?;
    let mini = (card.id == super::mini::ID && hump.is_none())
        .then(|| super::mini::MiniCard::load(card, yard))
        .transpose()?;
    // The parameter identity remains the topology producer's. The world
    // additionally binds its yard, physical inputs and operating choices.
    let (rail, profile, physical, fx, shortline, scenario) = if card.id == "gen:shortline/v1" {
        let bound = ShortlineCards::load()?;
        let digests = bound.digests();
        let (profile, fx, operating) = bound.into_inputs();
        let scenario = root(
            "frr.gen.shortline-operating/v1",
            (base, digests, operating.digest),
        )?;
        (
            profile,
            digests.profile.to_content_hash(),
            Some(digests),
            fx,
            Some(operating),
            scenario,
        )
    } else {
        let profile =
            ShortlineProfile::load().map_err(|_| invalid("invalid Shortline rail profile"))?;
        let scenario = match hump {
            Some((_, variant)) => root("frr.gen.hump-scenario/v1", (base, variant))?,
            None => mini
                .as_ref()
                .ok_or_else(|| invalid("unknown flat-yard layout"))?
                .bind(base)?,
        };
        (
            profile,
            r.profile,
            None,
            mini.as_ref().map_or_else(
                || crate::card::FxPathCard { series: Vec::new() },
                |m| m.fx.clone(),
            ),
            None,
            scenario,
        )
    };
    Ok(Registered {
        card,
        yard,
        profile,
        rail,
        physical,
        fx,
        shortline,
        mini,
        attempts: r.resample.attempts,
        policy,
        exclusions: super::fingerprints::Index::from_registry(
            r.exclusions.entries,
            r.exclusions.digest,
        )?,
        scenario,
    })
}
