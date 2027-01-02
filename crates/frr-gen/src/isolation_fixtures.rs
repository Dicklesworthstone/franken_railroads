//! Evaluator-only PO-GEN-1 fixtures (BD-0329 and BD-0067). A family supplies
//! two independently sealed handles and a scorer's inspection of each. The
//! probe, delivery path and transcript comparator have no topology dependency.
//! These are synthetic, inspectable trials. They never enroll a candidate.
mod replay;
mod reports;
mod walls;

pub use replay::*;
pub use reports::*;
pub use walls::*;

use crate::{
    disclosure::*,
    generated::{self, BlindedExclusion, GeneratedWorld},
    world::{Audience, Delivery, Denied, Evaluator, Recipient, Role, SealedWorld, WorldStreams},
};
use frr_core::{
    Digest,
    ids::{DeskId, PrincipalId, PrincipalKind, PrincipalRef},
    refusal::{RcFamily, RefusalCode, row},
    time::Tick,
};
use frr_net_schema::{AnchorId, Graph, TopologyLineage};
use serde::Serialize;

pub type Check<T> = Result<T, String>;
fn detail(error: impl std::fmt::Debug) -> String {
    format!("{error:?}")
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub struct ObservedRefusal {
    pub code: u16,
    pub family: RcFamily,
    pub exit: u8,
}

fn registered(code: u16) -> Check<ObservedRefusal> {
    let record = RefusalCode::from_registered(code)
        .and_then(row)
        .ok_or_else(|| format!("unregistered refusal {code}"))?;
    Ok(ObservedRefusal {
        code: record.code.raw(),
        family: record.family,
        exit: record.exit.ok_or("non-public refusal")?.0,
    })
}

/// Install this fixture's mirror before the family draws its two arms.
#[derive(Clone, Copy)]
pub struct Setup {
    pub regime: RegimeVersionId,
    pub firms: [PrincipalRef; 2],
}

/// Only the evaluator constructs this input. The reporter receives the
/// approved facts for a particular window, never this value or the store.
pub struct Arm<'a> {
    pub setup: Setup,
    pub owner: &'a Evaluator,
    pub world: &'a SealedWorld,
    pub asset_count: u32,
    pub defect_ppm: u32,
}

fn principal(n: u32) -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(n),
        kind: PrincipalKind::Heuristic,
        registry_head: Digest::hash(b"frr.isolation.synthetic-firms/v1"),
    }
}

fn actor(desk: DeskId) -> Role {
    Role::Actor {
        desk,
        uses: Vec::new(),
    }
}

impl Arm<'_> {
    fn actor_for<'a>(&self, recipient: &'a Recipient) -> Check<crate::world::ScoringActor<'a>> {
        self.owner
            .scoring_actor(recipient, self.world)
            .map_err(detail)
    }

    fn recipient(&self) -> Recipient {
        self.owner
            .grant(self.setup.firms[0], actor(DeskId::Treasury))
    }
}

/// Generated-family adapter. Only this section uses Shortline-specific data.
pub struct GeneratedPair {
    owner: Evaluator,
    setup: Setup,
    worlds: [GeneratedWorld; 2],
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Draw {
    pub worlds: [Digest; 2],
    pub hidden_differences: usize,
    pub generated: bool,
    pub projections: usize,
    pub unchanged_tables: usize,
}

impl GeneratedPair {
    pub fn draw(card: &str, seed: u64) -> Check<Self> {
        let setup = Setup {
            regime: RegimeVersionId::from_digest(Digest::hash(b"synthetic-local/v1")),
            firms: [principal(1), principal(2)],
        };
        let mirror = setup.mirror()?;
        let mut owner = Evaluator::default();
        let worlds = generated::isolation_pair(&mut owner, card, seed, &mirror).map_err(detail)?;
        Ok(Self {
            owner,
            setup,
            worlds,
        })
    }

    fn scored(
        &self,
        i: usize,
    ) -> Check<(crate::world::AnswerKey<'_>, &generated::GeneratedTables)> {
        let grant = self.owner.grant(principal(3), Role::Scorer);
        let w = &self.worlds[i];
        let key = self.owner.open(&grant, &w.sealed).map_err(detail)?;
        let tables = key.generated.ok_or("missing generated tables")?;
        if key.topology.graph != tables.network.graph.digest()
            || w.report.world_commitment != w.sealed.commitment().digest()
        {
            return Err("generation report and sealed graph disagree".into());
        }
        Ok((key, tables))
    }

    pub fn arms(&self) -> Check<[Arm<'_>; 2]> {
        let firms = self.setup.firms.map(|p| p.id.get());
        let open = |i| {
            let (_, tables) = self.scored(i)?;
            if tables.firms.iter().map(|r| r.value.id.get()).ne(firms) {
                return Err("fixture principals do not match the generated firms".to_owned());
            }
            let condition = tables.condition_ppm.first().ok_or("missing installation")?;
            if tables.assets.first().map(|r| r.key) != Some(condition.key) {
                return Err("condition does not address the selected asset".to_owned());
            }
            Ok(Arm {
                setup: self.setup,
                owner: &self.owner,
                world: &self.worlds[i].sealed,
                asset_count: u32::try_from(tables.assets.len()).map_err(detail)?,
                defect_ppm: 1_000_000_u32
                    .checked_sub(condition.value)
                    .ok_or("invalid condition")?,
            })
        };
        Ok([open(0)?, open(1)?])
    }

    /// Examine both scorer records, not the control supplied to the generator.
    pub fn inspect(&self) -> Check<Draw> {
        let (left, a) = self.scored(0)?;
        let (right, b) = self.scored(1)?;
        let worlds = self.worlds.each_ref().map(|w| w.report.world_commitment);
        let [x, y] = self.worlds.each_ref().map(|w| &w.report.table_digests);
        let changed: Vec<_> = x
            .iter()
            .filter_map(|(&k, v)| (y.get(k) != Some(v)).then_some(k))
            .collect();
        if x.keys().ne(y.keys())
            || changed != ["hidden_condition"]
            || left.roots.namespace != right.roots.namespace
            || left.roots.observations != right.roots.observations
            || left.roots.truth == right.roots.truth
            || worlds[0] == worlds[1]
        {
            return Err(format!(
                "pair differs outside one hidden condition: {changed:?}"
            ));
        }
        let (first, rest) = a.condition_ppm.split_first().ok_or("missing left asset")?;
        let (other, tail) = b.condition_ppm.split_first().ok_or("missing right asset")?;
        if rest != tail || first.key != other.key || first.schema_version != other.schema_version {
            return Err("pair changed rows outside the inspected condition".into());
        }
        let hidden_differences = usize::from(first.value != other.value);
        if hidden_differences == 0 {
            return Err("inspected condition did not change".into());
        }
        let generated = [a, b].iter().zip(&self.worlds).all(|(t, w)| {
            let l = &w.report.lineage;
            t.network.lineage
                == TopologyLineage::Generated {
                    grammar: l.grammar,
                    parameters: l.parameters,
                }
        });
        let projections = [left, right]
            .iter()
            .filter(|k| k.topology.inherited.is_some())
            .count();
        Ok(Draw {
            worlds,
            hidden_differences,
            generated,
            projections,
            unchanged_tables: x.len() - changed.len(),
        })
    }

    /// Substitute archived FRAARCID 300000 in both orientations under a
    /// synthetic link ID. A match is negative evidence only.
    pub fn screen_renamed(&self, reverse: bool) -> Check<Option<BlindedExclusion>> {
        let mut network = self.scored(0)?.1.network.clone();
        self.owner.screen_blinded(&network).map_err(detail)?;
        let (a, b) = (AnchorId::new(348_741), AnchorId::new(348_746));
        let edge = network.links.first_mut().ok_or("missing generated link")?;
        (edge.from, edge.to) = if reverse { (b, a) } else { (a, b) };
        let graph = &network.graph;
        let mut anchors = graph.anchors().to_vec();
        anchors.extend([a, b]);
        let edges = network.links.iter().map(|e| (e.id, e.from, e.to)).collect();
        network.graph =
            Graph::new(graph.level(), anchors, edges, graph.spans().to_vec()).map_err(detail)?;
        Ok(self.owner.screen_blinded(&network).err())
    }
}
