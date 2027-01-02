//! Store ownership is a capability. Matching a digest in another store
//! never entitles that store's scorer to resolve this handle.
mod mini;
use super::*;
use crate::generated::{BlindedExclusion, check_blinded_topology};
pub use mini::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Weak},
};

pub struct SealedWorld {
    id: WorldCommitment,
    handle: PrivateWorldRef,
}
struct PrivateWorldRef(Weak<Stored>);

impl SealedWorld {
    pub const fn commitment(&self) -> WorldCommitment {
        self.id
    }

    #[cfg(feature = "mut-seal-truth-accessor")]
    pub fn private_shippers(&self) -> Option<Digest> {
        eprintln!("MUTANT_ACTIVATED: mut-seal-truth-accessor (public private-shipper root)");
        self.handle
            .0
            .upgrade()
            .map(|data| data.truth.data.shippers.private)
    }
}

pub(super) struct Stored {
    truth: TruthWorld,
    hazard: Option<HazardCard>,
    carriers: CarrierRegistry,
    roots: SealRoots,
    disclosure: MirrorScope,
}

/// This immutable evaluator-side binding survives a report restart. No part
/// of it, including the draw namespace, is exported on the public handle.
pub(crate) struct MirrorScope {
    pub mirror: DisclosureMirrorId,
    pub regimes: Vec<RegimeVersionId>,
    pub cut: EvidenceCutId,
    pub horizon_ms: i64,
    pub use_case: WorldUse,
    pub streams: WorldStreams,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct RoadbedRoots {
    pub inherited: Digest,
    pub delivered: Digest,
    #[cfg_attr(feature = "mut-narn-drop-alignment", serde(skip))]
    pub alignment: Digest,
}

/// Opaque commitments for the evaluator's audit. No realized table is
/// serialized into the external handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SealRoots {
    pub manifest: Digest,
    pub namespace: Digest,
    pub observations: Digest,
    pub truth: Digest,
    pub roster: Option<Digest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roadbed: Option<RoadbedRoots>,
}

pub struct AnswerKey<'a> {
    pub roadbed: Option<&'a ReportedGraph>,
    pub generated: Option<&'a crate::generated::GeneratedTables>,
    pub movements: Option<&'a crate::movement::inference::MovementTable>,
    pub topology: &'a NetworkRealization,
    pub rights: &'a RightsRealization,
    pub operating: &'a OperatingSetup,
    pub traffic: &'a TrafficScenario,
    pub shippers: &'a ShipperPopulation,
    pub assets: &'a AssetAndConditionState,
    pub crews: &'a CrewScenario,
    pub firm_types: Digest,
    pub initial_cash: &'a InitialCashState,
    pub hazard: Option<&'a HazardCard>,
    pub carriers: &'a CarrierRegistry,
    pub roots: SealRoots,
}

/// One authority-side draw, including the actual bytes of its initial
/// projection. The seed, family implementation and answer key stay here.
pub struct DrawRequest<'a> {
    pub family: &'a dyn TruthFamily,
    pub spec: &'a WorldSpec,
    pub inputs: &'a GenerationInputs,
    pub hazard: Option<&'a HazardCard>,
    pub carriers: CarrierRegistry,
    pub observations: &'a [u8],
}

struct ShortlineLaw {
    family: TruthFamilyId,
    commitment: HazardCardCommitment,
    card: Arc<HazardCard>,
}

#[derive(Default)]
pub struct Evaluator {
    pub(super) reviews: BTreeMap<Digest, Bet7Review>,
    shortline: Option<ShortlineLaw>,
    pub(super) issuer: Arc<()>,
    records: BTreeMap<WorldCommitment, Arc<Stored>>,
    confirmed: BTreeMap<(Digest, WorldAddress), WorldCommitment>,
    retired: BTreeSet<TruthFamilyId>,
    training: BTreeSet<(Digest, u32)>,
    physical_edges: BTreeSet<[[u8; 16]; 2]>,
    /// Mini, parent, paired arms and disruptions share one registered draw.
    /// No window or exposure limit belongs to this key.
    hazard_draws: BTreeMap<(TruthFamilyId, u64), (Digest, HazardCardCommitment)>,
}

// Evaluation-only projection of an inference start, after the draw and
// before its single seal. No mutable access to the drawn movement rows.
pub(crate) type StartRenderer<'a> =
    &'a mut dyn FnMut(&crate::movement::inference::MovementTable) -> Result<Vec<u8>, WorldError>;

impl Evaluator {
    /// Monotone exclusions on the issuing authority, outside candidate input.
    /// Preserve old handles for audit even when confirmation is no longer legal.
    pub fn retire_family(&mut self, family: TruthFamilyId) {
        self.retired.insert(family);
    }

    /// Cluster numbers are meaningful only within a committed roster.
    pub fn mark_training_cluster(&mut self, roster: Digest, cluster: u32) {
        self.training.insert((roster, cluster));
    }

    /// The offline index contains FRA numbers. Also check physical anchors
    /// from authenticated Roadbed openings, even behind a missed junction.
    pub fn screen_blinded(&self, draft: &crate::GeneratedTopology) -> Result<(), BlindedExclusion> {
        check_blinded_topology(draft)?;
        for &(_, a, b) in draft.graph.edges() {
            let pair = [a.min(b), a.max(b)].map(AnchorId::to_bytes);
            if self.physical_edges.contains(&pair) {
                #[cfg(feature = "mut-narn-allow-renamed")]
                eprintln!("MUTANT_ACTIVATED: mut-narn-allow-renamed (ignored physical adjacency)");
                #[cfg(not(feature = "mut-narn-allow-renamed"))]
                return Err(BlindedExclusion::RealAdjacency);
            }
        }
        Ok(())
    }

    fn check_draw(
        &self,
        family_id: &TruthFamilyId,
        rotation: u64,
        draw: Digest,
        commitment: HazardCardCommitment,
    ) -> Result<(), WorldError> {
        for ((family, epoch), prior) in &self.hazard_draws {
            if family != family_id {
                continue;
            }
            if *epoch == rotation && *prior != (draw, commitment) {
                return Err(invalid("hazard law changed within a family rotation"));
            }
            if *epoch != rotation && prior.0 == draw {
                return Err(invalid("family rotation reused a hazard draw"));
            }
        }
        Ok(())
    }

    /// Enroll the Shortline-family law before drawing any worlds. The
    /// evaluator owns the material. A world seed must never be used here.
    /// A failed seal leaves the prior rotation and stored answers intact.
    /// This synthetic prior is available for discovery only.
    pub fn seal_shortline(&mut self, rotation: u64, material: [u8; 32]) -> Result<(), WorldError> {
        let (family, card) = crate::generated::shortline::draw_hazard(rotation, &material)?;
        let commitment = card.compiled_commitment()?;
        let (registered, draw) = card
            .enrollment()
            .ok_or_else(|| invalid("missing family draw"))?;
        if registered != rotation {
            return Err(invalid("wrong Shortline rotation"));
        }
        self.check_draw(&family, rotation, draw, commitment)?;
        self.hazard_draws
            .insert((family.clone(), rotation), (draw, commitment));
        self.shortline = Some(ShortlineLaw {
            family,
            commitment,
            card: Arc::new(card),
        });
        Ok(())
    }

    pub(crate) fn shortline_law(&self) -> Option<Arc<HazardCard>> {
        self.shortline.as_ref().map(|law| Arc::clone(&law.card))
    }

    /// Inspectable seeds are excluded from blinded confirmation.
    pub fn generate(
        &mut self,
        request: DrawRequest<'_>,
        context: &DrawContext,
        seed: Digest,
    ) -> Result<SealedWorld, WorldError> {
        self.generate_start(request, context, seed, None)
    }

    pub(crate) fn generate_start(
        &mut self,
        request: DrawRequest<'_>,
        context: &DrawContext,
        seed: Digest,
        render: Option<StartRenderer<'_>>,
    ) -> Result<SealedWorld, WorldError> {
        if render.is_some()
            && (request.spec.use_case != WorldUse::InferenceKnownAnswers
                || !request.observations.is_empty())
        {
            return Err(invalid("conflicting initial inference observations"));
        }
        if request.spec.use_case == WorldUse::BlindedPolicyQualification {
            return Err(WorldError::IneligibleUse(request.spec.use_case));
        }
        let manifest = request.family.manifest().clone();
        let address = WorldAddress::derive(request.spec, &manifest, context, seed)?;
        let streams = WorldStreams::enroll(address, request.inputs.cards, &context.reports)?;
        self.store(request, manifest, &streams, None, render)
    }

    pub fn confirm(
        &mut self,
        request: DrawRequest<'_>,
        campaign: &Campaign,
        cluster: u32,
    ) -> Result<SealedWorld, WorldError> {
        let manifest = request.family.manifest().clone();
        let (roster, streams) = campaign.enrolled(cluster, request.spec, &manifest)?;
        if self.retired.contains(&manifest.id) {
            return Err(invalid("retired truth family"));
        }
        if self.training.contains(&(roster, cluster)) {
            return Err(invalid("training-derived cluster"));
        }
        self.store(request, manifest, streams, Some(roster), None)
    }

    fn store(
        &mut self,
        request: DrawRequest<'_>,
        manifest: FamilyManifest,
        streams: &WorldStreams,
        roster: Option<Digest>,
        render: Option<StartRenderer<'_>>,
    ) -> Result<SealedWorld, WorldError> {
        let DrawRequest {
            family,
            spec,
            inputs,
            hazard,
            carriers,
            observations,
        } = request;
        if manifest.id != spec.truth_family
            || !manifest.eligible_uses.contains(&spec.use_case)
            || (hazard.is_none() && spec.use_case != WorldUse::InferenceKnownAnswers)
        {
            return Err(WorldError::IneligibleUse(spec.use_case));
        }
        if inputs.cut != spec.condition_on
            || inputs.cards != spec.scenario_cards
            || inputs.fitted != manifest.fitted_parameters
        {
            return Err(invalid(
                "generation inputs do not match world or fitted family",
            ));
        }
        let card = hazard.map(|h| h.bind(&manifest.id)).transpose()?;
        if manifest.hazard_card != card {
            return Err(invalid("uncommitted hazard card"));
        }
        if let Some(law) = &self.shortline
            && law.family == manifest.id
            && (card != Some(law.commitment) || spec.use_case != WorldUse::Discovery)
        {
            return Err(invalid("world differs from the sealed discovery family"));
        }
        let enrollment = hazard.and_then(HazardCard::enrollment).zip(card);
        if let Some(((rotation, draw), commitment)) = enrollment {
            self.check_draw(&manifest.id, rotation, draw, commitment)?;
        }
        // A family iterating these rows must see the very same order used
        // for addressing. Otherwise two equal addresses could draw different worlds.
        let mut ordered = spec.clone();
        ordered.jurisdictions.sort();
        ordered.regimes.sort();
        let truth = family.draw(&ordered, inputs, streams)?;
        if family.manifest() != &manifest
            || truth.world != streams.world
            || truth.data.operating.epoch != spec.epoch
        {
            return Err(invalid("family, epoch or namespace changed during draw"));
        }
        let initial = match render {
            Some(render) => {
                let table = truth
                    .movements
                    .as_deref()
                    .ok_or_else(|| invalid("missing movement truth"))?;
                Digest::hash(&render(table)?)
            }
            None => Digest::hash(observations),
        };
        let recipe = spec.digest()?;
        let network = &truth.data.topology;
        let roadbed = match (&spec.topology, &network.inherited, truth.roadbed.as_deref()) {
            (TopologySpec::Generated { .. }, None, None) => {
                if spec.use_case == WorldUse::BlindedPolicyQualification {
                    crate::generated::check_enrollment(self, spec, streams, network.graph)?;
                }
                None
            }
            (
                TopologySpec::NarnInference {
                    projection,
                    footprint,
                    ..
                },
                Some(receipt),
                Some((bound, report)),
            ) if projection == receipt && recipe == *bound && initial == report.graph.digest() => {
                #[cfg(not(feature = "mut-narn-merge-roots"))]
                let delivered = initial;
                #[cfg(feature = "mut-narn-merge-roots")]
                let delivered = {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-narn-merge-roots (delivered replaced by inherited)"
                    );
                    footprint.digest()
                };
                #[cfg(feature = "mut-narn-drop-alignment")]
                eprintln!(
                    "MUTANT_ACTIVATED: mut-narn-drop-alignment (alignment omitted from seal)"
                );
                Some(RoadbedRoots {
                    inherited: footprint.digest(),
                    delivered,
                    alignment: report.alignment,
                })
            }
            _ => return Err(invalid("inherited topology does not match specification")),
        };
        let roots = SealRoots {
            roadbed,
            manifest: manifest_commitment(&manifest, card)?,
            namespace: root("frr.namespace/v1", (streams.world.0, &streams.streams))?,
            observations: initial,
            truth: truth.commitment(&carriers)?,
            roster,
        };
        let id = WorldCommitment(root("frr.seal/v1", (recipe, inputs, roots))?);
        // Replaying an enrolled cluster may recover the same answer key.
        // A second answer for either arm of a comparison is inadmissible.
        if let Some(roster) = roster
            && *self.confirmed.entry((roster, streams.world)).or_insert(id) != id
        {
            return Err(invalid("confirmed cluster changed after sealing"));
        }
        // All fallible draw, manifest and roster checks precede enrollment.
        // A rejected attempt cannot reserve a rotation or poison a retry.
        if let Some(((rotation, draw), commitment)) = enrollment {
            self.hazard_draws
                .insert((manifest.id, rotation), (draw, commitment));
        }
        if let Some((_, report)) = truth.roadbed.as_deref() {
            for endpoint in &report.endpoints {
                let [a, b] = endpoint.physical;
                self.physical_edges.insert([a.min(b), a.max(b)]);
            }
        }
        let stored = self.records.entry(id).or_insert_with(|| {
            Arc::new(Stored {
                truth,
                hazard: hazard.cloned(),
                carriers,
                roots,
                disclosure: MirrorScope {
                    mirror: spec.disclosure,
                    regimes: spec.regimes.clone(),
                    cut: spec.condition_on,
                    horizon_ms: spec.horizon_ms,
                    use_case: spec.use_case,
                    streams: WorldStreams {
                        world: streams.world,
                        streams: streams.streams.clone(),
                    },
                },
            })
        });
        Ok(SealedWorld {
            id,
            handle: PrivateWorldRef(Arc::downgrade(stored)),
        })
    }

    pub(super) fn record(&self, world: &SealedWorld) -> Result<&Stored, Denied> {
        let row = self.records.get(&world.id).ok_or(Denied::WrongWorld)?;
        if !Weak::ptr_eq(&world.handle.0, &Arc::downgrade(row)) {
            return Err(Denied::WrongWorld);
        }
        Ok(row)
    }

    pub(crate) fn mirror_scope(
        &self,
        world: &SealedWorld,
    ) -> Result<(&TruthWorld, &MirrorScope), Denied> {
        let row = self.record(world)?;
        Ok((&row.truth, &row.disclosure))
    }

    /// Replay the registered demand process in the scorer lane. Neither
    /// the other streams nor the evaluator's seed leave the store.
    pub fn demand_draws(
        &self,
        grant: &Recipient,
        world: &SealedWorld,
    ) -> Result<ProcessDraws, WorldError> {
        let row = self
            .scorer_record(grant, world)
            .map_err(|_| invalid("scorer and matching world required"))?;
        row.disclosure.streams.draws(Process::Demand)
    }

    fn scorer_record(&self, grant: &Recipient, world: &SealedWorld) -> Result<&Stored, Denied> {
        if !grant.issued_by(self) || !grant.scorer() {
            return Err(Denied::Access);
        }
        self.record(world)
    }

    pub fn open(&self, grant: &Recipient, world: &SealedWorld) -> Result<AnswerKey<'_>, Denied> {
        let row = self.scorer_record(grant, world)?;
        let t = &row.truth;
        Ok(AnswerKey {
            roadbed: t.roadbed.as_deref().map(|(_, report)| report),
            generated: t.generated.as_ref().map(|written| &written.tables),
            movements: t.movements.as_deref(),
            topology: &t.data.topology,
            rights: &t.data.rights,
            operating: &t.data.operating,
            traffic: &t.data.traffic,
            shippers: &t.data.shippers,
            assets: &t.data.assets,
            crews: &t.data.crews,
            firm_types: t.data.firms.0,
            initial_cash: &t.data.initial_cash,
            hazard: row.hazard.as_ref(),
            carriers: &row.carriers,
            roots: row.roots,
        })
    }
}

fn manifest_commitment(
    manifest: &FamilyManifest,
    card: Option<HazardCardCommitment>,
) -> Result<Digest, WorldError> {
    #[cfg(feature = "mut-seal-skip-hazard")]
    let card = card.filter(|_| {
        eprintln!("MUTANT_ACTIVATED: mut-seal-skip-hazard (hazard removed from seal)");
        false
    });
    root("frr.manifest/v1", (manifest.recipe()?, card))
}

impl NetworkRealization {
    pub fn generated(topology: &crate::GeneratedTopology) -> Self {
        Self {
            graph: topology.graph.digest(),
            inherited: None,
            infra: topology.digest(),
        }
    }
}

impl TruthWorld {
    fn commitment(&self, carriers: &CarrierRegistry) -> Result<Digest, WorldError> {
        let data = &self.data;
        let topology = &data.topology;
        let inherited = topology.inherited.as_ref().map(ProjectionReceipt::digest);
        let network = root(
            "frr.network/v1",
            (topology.graph, topology.infra, inherited, &carriers.0),
        )?;
        let rows = &data.rights;
        let grants = table(&rows.rights, |r| r.id, Right::canonical_bytes)?;
        let exchanges = table(&rows.interchanges, |r| r.id, Interchange::canonical_bytes)?;
        let borders = table(&rows.crossings, |r| r.id, BorderCrossing::canonical_bytes)?;
        let rights = root("frr.rights/v1", (grants, exchanges, borders))?;
        let mut cash = BTreeMap::new();
        for &(firm, money) in &data.initial_cash.opening_cash {
            if cash
                .insert((firm, money.currency()), money.to_bytes())
                .is_some()
            {
                return Err(invalid("duplicate opening balance"));
            }
        }
        let balances: Vec<_> = cash
            .into_iter()
            .map(|((firm, _), bytes)| (firm, bytes))
            .collect();
        let base = root(
            "frr.truth/v1",
            (
                self.world.0,
                network,
                rights,
                &data.operating,
                &data.traffic,
                &data.shippers,
                &data.assets,
                &data.crews,
                data.firms.0,
                balances,
            ),
        )?;
        // The v1 store predates materialized scenario inputs. Bind every
        // additional table, including the scenario-only operating grants,
        // without changing the commitments of other truth families.
        let inputs = match &self.generated {
            Some(written) => root("frr.gen.truth/v1", (base, &written.digests))?,
            None => base,
        };
        match &self.movements {
            Some(table) => root("frr.truth.movements/v1", (inputs, table.digest()?)),
            None => Ok(inputs),
        }
    }
}

fn table<T, K: Ord>(
    rows: &[T],
    key: impl Fn(&T) -> K,
    bytes: impl Fn(&T) -> Vec<u8>,
) -> Result<Vec<Digest>, WorldError> {
    let mut map = BTreeMap::new();
    for row in rows {
        if map.insert(key(row), Digest::hash(&bytes(row))).is_some() {
            return Err(invalid("duplicate network identity"));
        }
    }
    Ok(map.into_values().collect())
}
