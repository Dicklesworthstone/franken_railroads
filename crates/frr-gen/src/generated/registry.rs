//! The layout keeps its original v1 identity. The scenario additionally
//! commits the shared yard, physical profile, deny set and retry rule.
use super::{Card, Digest, PhysicalDigests, ShortlineCards, WorldError, invalid, root};
use crate::{GRAMMAR, profile::ShortlineProfile};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub(super) const REGISTRY: &str = include_str!("../../../../registries/generated_topology.toml");
const YARD: &str = include_str!("../../../../fixtures/yard/fx-flat-1.toml");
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

// Project the resource fields. The yard model owns the sort and service times.
#[derive(Deserialize)]
struct Yard {
    schema_version: u16,
    id: String,
    kind: String,
    basis: String,
    jobs_by_shift: [u8; 3],
    receiving: Vec<Track>,
    bowl: Vec<Track>,
    departure: Vec<Track>,
    interchange: Vec<Track>,
    rip: Vec<Track>,
    staging: Vec<Track>,
    leads: Vec<Lead>,
}

#[derive(Deserialize)]
struct Lead {
    id: u32,
    serves: BTreeSet<u32>,
}

#[derive(Deserialize)]
struct Track {
    id: u32,
    role: String,
    unit: u32,
    clear_mm: u64,
    access: Vec<(String, u32)>,
}

impl Yard {
    fn check(&self, id: &str) -> Result<(), WorldError> {
        let [lead] = &self.leads[..] else {
            return Err(invalid("flat yard needs one switching lead"));
        };
        if self.id != id
            || id != "fx-flat-1"
            || self.kind != "Flat"
            || self.schema_version != 1
            || self.basis != "Synthetic"
            || self.jobs_by_shift != [1; 3]
            || !self.staging.is_empty()
        {
            return Err(invalid("unexpected flat yard identity or jobs"));
        }
        let mut ids = BTreeSet::new();
        let mut units = BTreeSet::new();
        for (role, rows, count) in [
            ("Receiving", &self.receiving, 2),
            ("Bowl", &self.bowl, 6),
            ("Departure", &self.departure, 2),
            ("Interchange", &self.interchange, 1),
            ("Rip", &self.rip, 1),
        ] {
            if rows.len() != count
                || rows.iter().any(|track| {
                    track.role != role
                        || track.clear_mm == 0
                        || !ids.insert(track.id)
                        || !units.insert(track.unit)
                        || track.access.is_empty()
                        || track
                            .access
                            .iter()
                            .any(|(end, key)| *key != lead.id || !matches!(end.as_str(), "A" | "B"))
                })
            {
                return Err(invalid("bad flat yard resource or access"));
            }
        }
        if ids != lead.serves {
            return Err(invalid("switching lead does not reach every track"));
        }
        Ok(())
    }
}

pub(super) struct Registered {
    pub card: Card,
    pub yard: Digest,
    pub profile: Digest,
    pub rail: ShortlineProfile,
    pub physical: Option<PhysicalDigests>,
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
        || r.yard_digest != Digest::hash(yard.as_bytes())
        || r.card.len() != 2
        || r.resample.rule != "retry-unauthorized-route-by-attempt/v1"
        || r.resample.attempts == 0
        || r.exclusions.disposition != "CapturedUnpinned"
    {
        return Err(invalid("bad generated family inputs"));
    }
    let yard: Yard = toml::from_str(yard).map_err(|_| invalid("unreadable flat yard"))?;
    yard.check(&r.yard)?;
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
    // Preserve the original parameter and Mini world identities. Only the
    // full Shortline world commits the extra physical inputs into the seal.
    let (rail, profile, physical, scenario) = if card.id == "gen:shortline/v1" {
        let bound = ShortlineCards::load()?;
        let digests = bound.digests();
        let (_, profile) = bound.into_parts();
        let scenario = root("frr.gen.shortline-physical/v1", (base, digests))?;
        (
            profile,
            digests.profile.to_content_hash(),
            Some(digests),
            scenario,
        )
    } else {
        let profile =
            ShortlineProfile::load().map_err(|_| invalid("invalid Shortline rail profile"))?;
        let scenario = match hump {
            Some((_, variant)) => root("frr.gen.hump-scenario/v1", (base, variant))?,
            None => base,
        };
        (profile, r.profile, None, scenario)
    };
    Ok(Registered {
        card,
        yard,
        profile,
        rail,
        physical,
        attempts: r.resample.attempts,
        policy,
        exclusions: super::fingerprints::Index::from_registry(
            r.exclusions.entries,
            r.exclusions.digest,
        )?,
        scenario,
    })
}
