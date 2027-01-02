//! BD-0067. The driver owns the sealed handles and scorer grant. The same
//! family-independent inspection policy drives both Shortline and Iowa.
#[path = "../../../../fixtures/net/linkage/iowa_service.rs"]
mod iowa;
use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    refusal::CV6_PENDING_NOTE,
};
use frr_gen::{
    generated::{self, BlindedExclusion},
    isolation_fixtures::{Arm, Check, Plant, Setup},
    world::*,
};
use frr_net_schema::{AttestationRef, Graph, opening::OpeningFault};
pub use iowa::CARD;
use iowa::{OPENING, Trial};
use serde::Serialize;
use serde_json::{Value, json};

fn detail(e: impl std::fmt::Debug) -> String {
    format!("{e:?}")
}

fn hash(record: impl Serialize) -> Check<Digest> {
    Ok(Digest::hash(&serde_json::to_vec(&record).map_err(detail)?))
}

fn principal(id: u32) -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(id),
        kind: PrincipalKind::Heuristic,
        registry_head: Digest::hash(b"frr.isolation.iowa-firms/v1"),
    }
}

struct Drawn {
    trial: Trial,
    world: SealedWorld,
}

impl Drawn {
    fn draw(owner: &mut Evaluator, setup: Setup, mut trial: Trial) -> Check<Self> {
        let mirror = setup.mirror()?;
        trial.spec.disclosure = mirror.id();
        let context = DrawContext {
            reports: mirror.report_processes(),
            records: Vec::new(),
        };
        let seed = Digest::hash(&42_u64.to_be_bytes());
        let world = trial
            .with_request(|req| owner.generate(req, &context, seed))
            .map_err(detail)?;
        Ok(Self { trial, world })
    }

    /// Verify the private preimage before feeding a fact to the mirror.
    /// The first typed resource is the subject of the inspection in both arms.
    fn open<'a>(&self, owner: &'a Evaluator) -> Check<AnswerKey<'a>> {
        let grant = owner.grant(principal(3), Role::Scorer);
        let answer = owner.open(&grant, &self.world).map_err(detail)?;
        let TopologySpec::NarnInference {
            projection,
            footprint,
            ..
        } = &self.trial.spec.topology
        else {
            return Err("expected inherited topology".into());
        };
        let rows = &self.trial.condition_ppm;
        let roots = answer.roots.roadbed.ok_or("missing Roadbed seal")?;
        let report = answer.roadbed.ok_or("missing scorer alignment")?;
        if rows.len() != self.trial.graph.spans().len()
            || rows
                .iter()
                .enumerate()
                .any(|(i, row)| row.key != iowa::key(1, 100 + i as u64))
            || answer.assets.hidden_condition != hash(("frr.gen.condition/v1", (1_u16, rows)))?
            || answer.generated.is_some()
            || answer.topology.inherited.as_ref() != Some(projection)
            || roots.inherited != footprint.digest()
            || answer.topology.graph != self.trial.graph.digest()
            || report.graph.canonical_bytes() != self.trial.observations
            || report.graph.digest() != answer.roots.observations
            || answer.movements.is_none()
        {
            return Err("Roadbed scorer could not resolve the inspection inputs".into());
        }
        Ok(answer)
    }

    fn arm<'a>(&'a self, setup: Setup, owner: &'a Evaluator) -> Check<Arm<'a>> {
        self.open(owner)?;
        let rows = &self.trial.condition_ppm;
        Ok(Arm {
            setup,
            owner,
            world: &self.world,
            asset_count: u32::try_from(rows.len()).map_err(detail)?,
            defect_ppm: rows.first().ok_or("missing resource condition")?.value,
        })
    }
}

pub struct Twins {
    owner: Evaluator,
    setup: Setup,
    pair: [Drawn; 2],
}

#[derive(Debug, Serialize)]
pub struct Inspection {
    pub worlds: [Digest; 2],
    pub projections: usize,
    pub hidden_differences: usize,
    pub namespace: Digest,
    pub observations: Digest,
    pub movements: Digest,
    pub receipt: Digest,
}

fn open(split: bool) -> Check<Trial> {
    Trial::open(OPENING, split).map_err(detail)
}

impl Twins {
    pub fn draw() -> Check<Self> {
        let left = open(false)?;
        let mut right = open(false)?;
        let setup = Setup {
            regime: left.spec.regimes[0],
            firms: [principal(1), principal(2)],
        };
        // Cross the impairment threshold used by all seven BD-0329 plants.
        right.condition_ppm[0].value = 730_000;
        let mut owner = Evaluator::default();
        let pair = [
            Drawn::draw(&mut owner, setup, left)?,
            Drawn::draw(&mut owner, setup, right)?,
        ];
        Ok(Self { owner, setup, pair })
    }

    pub fn arms(&self) -> Check<[Arm<'_>; 2]> {
        let [a, b] = &self.pair;
        Ok([
            a.arm(self.setup, &self.owner)?,
            b.arm(self.setup, &self.owner)?,
        ])
    }

    pub fn inspect(&self) -> Check<Inspection> {
        let [a, b] = &self.pair;
        let left = a.open(&self.owner)?;
        let right = b.open(&self.owner)?;
        let worlds = self.pair.each_ref().map(|w| w.world.commitment().digest());
        let (x, y) = (&a.trial.condition_ppm, &b.trial.condition_ppm);
        let hidden_differences = x.iter().zip(y).filter(|(p, q)| p.value != q.value).count();
        let movement = |key: &AnswerKey<'_>| {
            key.movements
                .ok_or("missing movement table".to_owned())?
                .digest()
                .map_err(detail)
        };
        let movements = movement(&left)?;
        let stable = |key: &AnswerKey<'_>| {
            hash((
                key.roots.manifest,
                key.roots.roster,
                key.roots.roadbed,
                key.topology.infra,
                key.operating,
                key.traffic,
                key.shippers,
                key.assets.assets,
                key.crews,
                key.firm_types,
            ))
        };
        if a.trial.spec != b.trial.spec
            || a.trial.source != b.trial.source
            || x.len() != y.len()
            || x.first() == y.first()
            || hidden_differences != 1
            || x.iter()
                .map(|r| (r.key, r.schema_version))
                .ne(y.iter().map(|r| (r.key, r.schema_version)))
            || stable(&left)? != stable(&right)?
            || movements != movement(&right)?
            || left.roots.namespace != right.roots.namespace
            || left.roots.observations != right.roots.observations
            || left.assets.hidden_condition == right.assets.hidden_condition
            || left.roots.truth == right.roots.truth
            || worlds[0] == worlds[1]
        {
            return Err(
                "twins must differ only in the inspected impairment and its commitments".into(),
            );
        }
        let projections = [&left, &right]
            .iter()
            .filter(|key| key.topology.inherited.is_some())
            .count();
        let receipt = left
            .topology
            .inherited
            .as_ref()
            .ok_or("missing receipt")?
            .digest();
        Ok(Inspection {
            worlds,
            hidden_differences,
            projections,
            movements,
            receipt,
            namespace: left.roots.namespace,
            observations: left.roots.observations,
        })
    }
}

/// Relabel the physical Iowa edges as generated links. Keep both copies of
/// incidence consistent and use the actual Shortline grammar and track IDs.
/// A missed endpoint in the delivered graph must not erase the physical one.
pub fn renamed() -> Check<Value> {
    let missed = open(true)?;
    let setup = Setup {
        regime: missed.spec.regimes[0],
        firms: [principal(1), principal(2)],
    };
    let mut owner = Evaluator::default();
    let drawn = Drawn::draw(&mut owner, setup, missed)?;
    let key = drawn.open(&owner)?;
    let physical = &drawn.trial.graph;
    let delivered = &key.roadbed.ok_or("missing reported graph")?.graph;
    let template = frr_gen::generate_topology("shortline-mini/v1", 42).map_err(detail)?;
    owner.screen_blinded(&template).map_err(detail)?;
    let mut denied = Vec::new();
    let mut drafts = Vec::new();
    for count in [physical.edges().len(), 1] {
        for reverse in [false, true] {
            let mut draft = template.clone();
            draft.links.truncate(count);
            if draft.links.len() != count {
                return Err("too few generated IDs for Iowa".into());
            }
            let mut edges = Vec::new();
            for (link, &(_, u, v)) in draft.links.iter_mut().zip(physical.edges()) {
                (link.from, link.to) = if reverse { (v, u) } else { (u, v) };
                edges.push((link.id, link.from, link.to));
            }
            let spans = draft
                .graph
                .spans()
                .iter()
                .copied()
                .filter(|s| draft.links.iter().any(|link| link.id == s.link().link))
                .collect();
            draft.graph = Graph::new(
                template.graph.level(),
                physical.anchors().to_vec(),
                edges,
                spans,
            )
            .map_err(detail)?;
            // The standalone archive filter checks raw numbers, grammar
            // and track agreement. Only the issuer has seen these anchors.
            generated::check_blinded_topology(&draft).map_err(detail)?;
            drafts.push(draft.graph.digest());
            denied.push(owner.screen_blinded(&draft) == Err(BlindedExclusion::RealAdjacency));
        }
    }
    let refused = denied.iter().all(|&r| r);
    Ok(json!({
        "requested_use":WorldUse::BlindedPolicyQualification,
        "physical":physical.digest(), "delivered":delivered.digest(),
        "original_links":physical.edges().len(), "drafts":drafts, "refused":denied,
        "refused_by_fingerprint":refused, "refusal":refused.then_some(CV6_PENDING_NOTE)
    }))
}

/// Two synthetic decisions about the endpoint of arc 351729. Reuse
/// every Waybill input of the verified Iowa record. Only the decision
/// changes, along with the derived incidence, root and receipt. The
/// alternate decision has no status outside this fixture.
pub fn substitute() -> Check<Value> {
    let trial = open(false)?;
    let (request, receipt) = trial.source.resolve_inputs(trial.pin).map_err(detail)?;
    let raw = Graph::from_bytes(&trial.source.graph).map_err(detail)?;
    let (_, junction, _) = raw.edges()[0];
    let (link, from, original) = raw.edges()[2];
    let (_, alternative, _) = raw.edges()[5];
    if original != junction
        || alternative == junction
        || alternative == from
        || trial.source.support[2].sections[0].arc != 351729
    {
        return Err("unexpected Iowa incidence at 351729".into());
    }
    let decision = hash((
        "frr.test.junction/v1",
        trial.source.release_set,
        link.to_bytes(),
    ))?;
    let reading = |version, end| {
        let mut packet = trial.source.clone();
        let mut edges = raw.edges().to_vec();
        edges[2].2 = end;
        let graph = Graph::new(
            raw.level(),
            raw.anchors().to_vec(),
            edges,
            raw.spans().to_vec(),
        )
        .map_err(detail)?;
        packet.graph = graph.canonical_bytes();
        let mut signed = receipt.clone();
        signed
            .attestations
            .push(AttestationRef::new(decision, version));
        signed.merkle_root = packet.graph_root();
        packet.receipt = signed.canonical_bytes();
        let pin = packet.commitment().map_err(detail)?;
        let (_, resolved) = packet.resolve_inputs(pin).map_err(detail)?;
        let (recipe, checked) = TopologySpec::narn(&packet, pin).map_err(detail)?;
        if checked != graph
            || resolved.snapshots != receipt.snapshots
            || resolved.admitted_inputs != receipt.admitted_inputs
        {
            return Err("junction reading did not reopen its own graph".to_owned());
        }
        Ok((packet, resolved, pin, recipe))
    };
    let (mut old, a, first, left) = reading(1, junction)?;
    let (new, b, second, right) = reading(2, alternative)?;
    if a.merkle_root != receipt.merkle_root
        || left == right
        || first == second
        || a.attestations == b.attestations
        || a.merkle_root == b.merkle_root
        || old.members != new.members
        || old.support != new.support
        || old.request != new.request
        || old.linkage != new.linkage
        || TopologySpec::narn(&new, first) != Err(OpeningFault::InputCommitment)
    {
        return Err("the two readings did not isolate a junction change".into());
    }
    // Leave every old receipt and admission byte pinned. A cover, lane,
    // shape or decode error would not prove the graph commitment mattered.
    old.graph = new.graph;
    old.resolve_inputs(first).map_err(detail)?;
    old.decode_support(&request, &a).map_err(detail)?;
    let refusal = TopologySpec::narn(&old, first).err();
    Ok(json!({
        "fixture_attestations":true, "versions":[1,2], "snapshots":a.snapshots,
        "same_inputs":a.admitted_inputs==b.admitted_inputs, "changed_endpoints":raw.edges().iter()
            .zip(Graph::from_bytes(&old.graph).map_err(detail)?.edges())
            .map(|(x,y)|usize::from(x.1!=y.1)+usize::from(x.2!=y.2)).sum::<usize>(),
        "receipts":[a.digest(),b.digest()], "roots":[a.merkle_root,b.merkle_root],
        "presented":old.graph_root(), "expected":a.merkle_root,
        "refused":refusal.is_some(), "failure":refusal.map(detail),
        "receipt_mismatch":old.graph_root()!=a.merkle_root
    }))
}

// The manifest reader spells out the wire order independently. Deserializing
// and reserializing SealRoots with the producer would hide the same omission.
#[derive(Serialize)]
struct Seal {
    manifest: Digest,
    namespace: Digest,
    observations: Digest,
    truth: Digest,
    roster: Option<Digest>,
    roadbed: Projection,
}

#[derive(Serialize)]
struct Projection {
    inherited: Digest,
    delivered: Digest,
    #[serde(skip_serializing_if = "Option::is_none")]
    alignment: Option<Digest>,
}

#[derive(Debug, Serialize)]
pub struct Witness {
    pub world: Digest,
    pub with_alignment: Digest,
    pub without_alignment: Digest,
    pub inherited: Digest,
    pub delivered: Digest,
    pub alignment: Digest,
    pub receipt: Digest,
    pub physical: Digest,
    pub namespace: Digest,
    pub truth: Digest,
    pub changed: usize,
}

fn witness(drawn: &Drawn, owner: &Evaluator) -> Check<Witness> {
    let key = drawn.open(owner)?;
    let report = key.roadbed.ok_or("missing reported graph")?;
    let roots = key.roots;
    let sealed = roots.roadbed.ok_or("missing inherited root")?;
    let physical = &drawn.trial.graph;
    let delivered = report.graph.digest();
    let alignment = hash((
        "frr.net.alignment/v1",
        physical.digest(),
        delivered,
        &report.endpoints,
    ))?;
    if report.endpoints.len() != physical.edges().len()
        || report.endpoints.len() != report.graph.edges().len()
    {
        return Err("incomplete alignment".into());
    }
    let mut changed = 0;
    for (i, endpoint) in report.endpoints.iter().enumerate() {
        let (link, a, b) = physical.edges()[i];
        let (reported, x, y) = report.graph.edges()[i];
        if link != reported
            || endpoint.link != link.to_bytes()
            || endpoint.physical != [a.to_bytes(), b.to_bytes()]
            || endpoint.reported != [x.to_bytes(), y.to_bytes()]
        {
            return Err(format!("unbound alignment row {i}"));
        }
        if a != x || b != y {
            if drawn.trial.missed != Some((link, a)) || b != y || physical.anchors().contains(&x) {
                return Err("split changed the wrong physical endpoint".into());
            }
            changed += 1;
        }
    }
    if sealed.alignment != alignment
        || report.alignment != alignment
        || sealed.delivered != delivered
        || changed != usize::from(drawn.trial.missed.is_some())
    {
        return Err("pinned alignment does not cover the observed split".into());
    }
    let spec = drawn.trial.spec.digest().map_err(detail)?;
    let inputs = drawn
        .trial
        .with_request(|r| Ok(r.inputs.clone()))
        .map_err(detail)?;
    let commitment = |alignment| {
        hash((
            "frr.seal/v1",
            (
                spec,
                &inputs,
                Seal {
                    manifest: roots.manifest,
                    namespace: roots.namespace,
                    observations: delivered,
                    truth: roots.truth,
                    roster: roots.roster,
                    roadbed: Projection {
                        inherited: sealed.inherited,
                        delivered,
                        alignment,
                    },
                },
            ),
        ))
    };
    Ok(Witness {
        world: drawn.world.commitment().digest(),
        with_alignment: commitment(Some(alignment))?,
        without_alignment: commitment(None)?,
        inherited: sealed.inherited,
        delivered,
        alignment,
        physical: physical.digest(),
        receipt: key
            .topology
            .inherited
            .as_ref()
            .ok_or("missing receipt")?
            .digest(),
        namespace: roots.namespace,
        truth: roots.truth,
        changed,
    })
}

pub fn junction() -> Check<[Witness; 2]> {
    let mut twins = Twins::draw()?;
    let missed = Drawn::draw(&mut twins.owner, twins.setup, open(true)?)?;
    Ok([
        witness(&twins.pair[0], &twins.owner)?,
        witness(&missed, &twins.owner)?,
    ])
}

pub fn measure(case: &str) -> Check<Value> {
    let row = match case {
        "draw_twins" => json!(Twins::draw()?.inspect()?),
        "twin_bytes" => {
            let twins = Twins::draw()?;
            let inspection = twins.inspect()?;
            let [a, b] = twins.arms()?;
            let comparison = a.replay(Plant::None)?.compare(&b.replay(Plant::None)?)?;
            json!({"worlds":inspection.worlds, "comparison":comparison})
        }
        "substitute_graph" => substitute()?,
        "renamed_real_graph" => renamed()?,
        "missed_junction" => json!(junction()?),
        _ => return Err(format!("unknown Roadbed case {case}")),
    };
    Ok(
        json!({"world":CARD,"family":"NarnInference","synthetic":true,"reality":"no-claim","trial":row}),
    )
}
