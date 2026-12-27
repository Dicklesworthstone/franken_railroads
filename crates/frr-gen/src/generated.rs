//! Assemble an inspectable, synthetic Shortline world without any source
//! adapters (BD-0328). This path opens no run and confers no qualification.
mod fingerprints;
pub mod hump;
mod layers;
pub mod mini;
mod permissions;
mod physical;
mod registry;
pub mod shortline;
mod tables;

#[cfg(test)]
mod tests;

pub(crate) use fingerprints::check_enrollment;
pub use fingerprints::{BlindedExclusion, check_blinded_topology};
pub use physical::{PROFILE_ID, PhysicalDigests, ShortlineCards};
pub use registry::validate_registry;
pub use tables::*;

use crate::{Card, world::*};
use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::{EntityKey, FirmId, InterchangeId, PartyId, RailroadId, TruthFamilyId},
    money::Jurisdiction,
    quantity::Determinism,
    time::{ScenarioEpoch, Tick, TickInterval, UtcMillis},
};
use frr_net_schema::TopologyLineage;
use serde::Serialize;
use std::collections::BTreeMap;

const DAY: i64 = 86_400_000;
const GRANT_END: i64 = 16 * 3_600_000;

struct Identities {
    family: TruthFamilyId,
    railroad: RailroadId,
    parties: [PartyId; 2],
    firms: [FirmId; 2],
    interchange: InterchangeId,
}

// Stable role identities within the family. Individual sites, trains, crews,
// vehicles and installations use the store's lifecycle mint.
fn identities(family: &'static str) -> Result<Identities, WorldError> {
    Ok(Identities {
        family: TruthFamilyId::new_checked(family)
            .map_err(|_| invalid("generated truth family"))?,
        railroad: RailroadId::new_checked(1),
        parties: [PartyId::new_checked(1), PartyId::new_checked(2)],
        firms: [FirmId::new_checked(1), FirmId::new_checked(2)],
        interchange: InterchangeId::new_checked(1),
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GeneratedLineage {
    pub grammar: Digest,
    pub parameters: Digest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FailedAttempt {
    pub attempt: u8,
    pub cause: String,
}

/// No store handles, stream keys, hidden state or source receipts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GenerationReport {
    pub schema_version: u16,
    pub card: &'static str,
    pub world_commitment: Digest,
    pub lineage: GeneratedLineage,
    pub yard_digest: Digest,
    pub world_card_digest: Digest,
    pub fx_path_digest: Digest,
    /// The full world binds the Shortline-1 models. The mini is a separate layout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub physical_cards: Option<PhysicalDigests>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hump: Option<hump::HumpReport>,
    pub table_digests: BTreeMap<&'static str, Digest>,
    pub resampling_rule: Digest,
    pub failed_generation_count: usize,
    pub failures: Vec<FailedAttempt>,
}

pub struct GeneratedWorld {
    pub sealed: SealedWorld,
    pub report: GenerationReport,
}

struct Family {
    registered: registry::Registered,
    ids: Identities,
    manifest: FamilyManifest,
    grant_end: Tick,
    /// Controlled intervention for the paired known-answer fixture only.
    first_condition_ppm: Option<u32>,
    hump: Option<hump::HumpCard>,
}

impl TruthFamily for Family {
    fn manifest(&self) -> &FamilyManifest {
        &self.manifest
    }

    fn draw(
        &self,
        spec: &WorldSpec,
        _: &GenerationInputs,
        streams: &WorldStreams,
    ) -> Result<TruthWorld, WorldError> {
        let net = streams.shortline(spec, self.registered.card.id)?;
        let expected = TopologyLineage::Generated {
            grammar: Digest::hash(crate::GRAMMAR),
            parameters: self.registered.card.digest(),
        };
        if net.lineage != expected {
            return Err(invalid("generated declaration differs from sealed recipe"));
        }
        layers::draw(self, spec, net, streams)
    }
}

/// An evaluator with a sealed Shortline law generates discovery worlds.
/// An ordinary inspectable build is an inference-only known answer.
pub fn generate_world(
    store: &mut Evaluator,
    card: &str,
    seed: u64,
) -> Result<GeneratedWorld, WorldError> {
    if matches!(card, hump::ID | "hump-fixture/v1") {
        return hump::HumpCard::load(None)?.generate(store, seed);
    }
    build(store, registry::lookup(card)?, seed, Tick::new(GRANT_END))
}

fn build(
    store: &mut Evaluator,
    registered: registry::Registered,
    seed: u64,
    grant_end: Tick,
) -> Result<GeneratedWorld, WorldError> {
    assemble(store, registered, seed, grant_end, None, None, None)
}

/// Generate an inspectable synthetic world for exposure scoring using the
/// evaluator's already compiled family draw. A legacy table cannot enter
/// this lane. Only the opaque world commitment goes into the public report.
pub fn generate_with_hazard(
    store: &mut Evaluator,
    card: &str,
    seed: u64,
    hazard: &HazardCard,
) -> Result<GeneratedWorld, WorldError> {
    assemble(
        store,
        registry::lookup(card)?,
        seed,
        Tick::new(GRANT_END),
        None,
        Some(hazard),
        None,
    )
}

/// The same controlled intervention as the disclosure twins, with one
/// family law across both arms. No resampling when the condition changes.
pub fn generate_hazard_pair(
    store: &mut Evaluator,
    card: &str,
    seed: u64,
    mirror: &crate::disclosure::DisclosureMirror,
    hazard: &HazardCard,
) -> Result<[GeneratedWorld; 2], WorldError> {
    twins(store, card, seed, mirror, Some(hazard))
}

/// Draw both inspectable arms afresh from their registered parameter card.
/// This never accepts a sealed handle or a blind enrollment. The arms use
/// common random numbers. Their differing condition enters the table digest
/// and truth commitment before either world is exposed.
pub(crate) fn isolation_pair(
    store: &mut Evaluator,
    card: &str,
    seed: u64,
    mirror: &crate::disclosure::DisclosureMirror,
) -> Result<[GeneratedWorld; 2], WorldError> {
    twins(store, card, seed, mirror, None)
}

fn twins(
    store: &mut Evaluator,
    card: &str,
    seed: u64,
    mirror: &crate::disclosure::DisclosureMirror,
    hazard: Option<&HazardCard>,
) -> Result<[GeneratedWorld; 2], WorldError> {
    let mut draw = |condition| {
        assemble(
            store,
            registry::lookup(card)?,
            seed,
            Tick::new(GRANT_END),
            Some((mirror, condition)),
            hazard,
            None,
        )
    };
    Ok([draw(980_000)?, draw(820_000)?])
}

fn assemble(
    store: &mut Evaluator,
    registered: registry::Registered,
    seed: u64,
    grant_end: Tick,
    pair: Option<(&crate::disclosure::DisclosureMirror, u32)>,
    hazard: Option<&HazardCard>,
    hump: Option<hump::HumpCard>,
) -> Result<GeneratedWorld, WorldError> {
    let ids = identities(if hump.is_some() {
        hump::ID
    } else {
        "gen:shortline/v1"
    })?;
    let card = registered.card;
    let context = DrawContext {
        records: vec![("grant-window".into(), root("frr.gen.window/v1", grant_end)?)],
        reports: pair.map_or_else(Vec::new, |(mirror, _)| mirror.report_processes()),
    };
    // A synthetic service date. Only the full local uses the pinned yard zone.
    let day = 50_000 + (seed % 3650) as i64;
    let first = frr_core::time::CivilDate::from_unix_day(day)
        .map_err(|_| invalid("world day outside calendar"))?;
    let (epoch, days) = if let Some(sl) = &registered.shortline {
        let epoch = sl.calendar.epoch(first)?;
        let end = epoch
            .at(Tick::new(DAY - 1))
            .map_err(|_| invalid("world horizon overflow"))?;
        let last = sl
            .calendar
            .rules
            .local_at(end, &sl.calendar.operating)
            .map_err(|_| invalid("world end outside yard calendar"))?
            .date();
        let days = u32::try_from(last.days_since_unix_epoch() - day + 1)
            .map_err(|_| invalid("negative world date interval"))?;
        (epoch, days)
    } else {
        (
            ScenarioEpoch::new(UtcMillis::new(day * DAY), Digest::hash(b"fixed-day/v1")),
            1,
        )
    };
    let days = registered.mini.as_ref().map_or(days, |m| u32::from(m.days));
    let horizon_ms = registered
        .mini
        .as_ref()
        .map_or(DAY, |m| i64::from(m.days) * DAY);
    let fx_path_digest = registered
        .fx
        .validate(first, days, &[])
        .map_err(|_| invalid("invalid USD-only FX path"))?;
    let world_card_digest = root(
        "frr.gen.world-cards/v1",
        (registered.scenario, fx_path_digest),
    )?;
    let cards = ScenarioCardSetId::from_digest(world_card_digest);
    let cut = EvidenceCutId::from_digest(Digest::hash(registry::REGISTRY.as_bytes()));
    // The full local, mini, disruptions and both paired arms use one
    // precommitted law. Hump qualification is a separate family.
    let enrolled = if hump.is_none() {
        store.shortline_law()
    } else {
        None
    };
    let hazard = hazard.or(enrolled.as_deref());
    let hazard_card = hazard.map(HazardCard::compiled_commitment).transpose()?;
    let use_case = if hazard_card.is_some() {
        WorldUse::Discovery
    } else {
        WorldUse::InferenceKnownAnswers
    };
    let manifest = FamilyManifest {
        id: ids.family.clone(),
        implementation: if hump.is_some() {
            Digest::hash(b"frr.gen.hump-writer/v1")
        } else if pair.is_some() {
            Digest::hash(b"frr.gen.shortline-condition-pair/v1")
        } else {
            Digest::hash(b"frr.gen.shortline-writer/v1")
        },
        equations: world_card_digest,
        fitted_parameters: None,
        parameter_evidence: cut,
        eligible_uses: vec![use_case],
        independence_review: None,
        determinism: Determinism::D0,
        hazard_card,
    };
    let spec = WorldSpec {
        topology: TopologySpec::shortline(card.id)?,
        truth_family: ids.family.clone(),
        use_case,
        scenario_cards: cards,
        condition_on: cut,
        jurisdictions: vec![Jurisdiction::Us],
        regimes: vec![RegimeVersionId::from_digest(Digest::hash(
            b"synthetic-local/v1",
        ))],
        epoch,
        horizon_ms,
        disclosure: pair.map_or_else(
            || DisclosureMirrorId::from_digest(Digest::hash(b"synthetic-no-reports/v1")),
            |(mirror, _)| mirror.id(),
        ),
    };
    let inputs = GenerationInputs {
        cut,
        cards,
        fitted: None,
    };
    let family = Family {
        registered,
        ids,
        manifest,
        grant_end,
        first_condition_ppm: pair.map(|(_, ppm)| ppm),
        hump,
    };
    let carrier_start = match &family.registered.shortline {
        Some(bound) => bound.booking_start()?,
        None => Tick::ZERO,
    };
    let mut failures = Vec::new();
    let policy = family.registered.policy;
    for attempt in 0..family.registered.attempts {
        let mut carriers = CarrierRegistry::default();
        carriers.insert(CarrierBinding {
            railroad: family.ids.railroad,
            party: family.ids.parties[0],
            firm: family.ids.firms[0],
            valid: TickInterval {
                start: carrier_start,
                end: Tick::new(horizon_ms),
            },
        })?;
        if let Some(bound) = &family.registered.shortline {
            carriers.insert(CarrierBinding {
                railroad: bound.card.exchange.receiver,
                party: family.ids.parties[1],
                firm: family.ids.firms[1],
                valid: TickInterval {
                    start: Tick::ZERO,
                    end: Tick::new(DAY),
                },
            })?;
        }
        let request = DrawRequest {
            family: &family,
            spec: &spec,
            inputs: &inputs,
            hazard,
            carriers,
            observations: &[],
        };
        let namespace = root("frr.gen.draw/v1", (seed, policy, attempt))?;
        let sealed = match store.generate(request, &context, namespace) {
            Ok(result) => result,
            Err(WorldError::Unsatisfiable { constraint })
                if matches!(
                    constraint.as_str(),
                    permissions::UNROUTABLE | permissions::UNAUTHORIZED
                ) =>
            {
                failures.push(FailedAttempt {
                    attempt,
                    cause: constraint,
                });
                continue;
            }
            Err(error) => return Err(error),
        };
        let (truth, _) = store
            .mirror_scope(&sealed)
            .map_err(|_| invalid("missing sealed record"))?;
        let written = truth
            .generated
            .as_ref()
            .ok_or_else(|| invalid("missing generated inputs"))?;
        let TopologyLineage::Generated {
            grammar,
            parameters,
        } = &written.tables.network.lineage
        else {
            return Err(invalid(
                "inherited or projected topology in generated world",
            ));
        };
        let report = GenerationReport {
            schema_version: SCHEMA_VERSION,
            card: if family.hump.is_some() {
                hump::ID
            } else {
                card.id
            },
            world_commitment: sealed.commitment().digest(),
            lineage: GeneratedLineage {
                grammar: *grammar,
                parameters: *parameters,
            },
            yard_digest: written.tables.yard,
            world_card_digest,
            fx_path_digest,
            physical_cards: family.registered.physical,
            hump: written.tables.hump.as_ref().map(|setup| setup.report),
            table_digests: written.digests.clone(),
            resampling_rule: policy,
            failed_generation_count: failures.len(),
            failures,
        };
        return Ok(GeneratedWorld { sealed, report });
    }
    Err(invalid(&format!(
        "generated attempts exhausted under {policy}: {failures:?}"
    )))
}
