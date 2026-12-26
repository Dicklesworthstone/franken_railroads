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

    fn scorer(&self) -> Recipient {
        self.owner.grant(principal(3), Role::Scorer)
    }

    pub fn arms(&self) -> Check<[Arm<'_>; 2]> {
        let scorer = self.scorer();
        let open = |i: usize| {
            let world = &self.worlds[i].sealed;
            let key = self.owner.open(&scorer, world).map_err(detail)?;
            let tables = key.generated.ok_or("missing generated tables")?;
            if tables
                .firms
                .iter()
                .map(|r| r.value.id.get())
                .ne(self.setup.firms.map(|p| p.id.get()))
            {
                return Err("fixture principals do not match the generated firms".to_owned());
            }
            let condition = tables.condition_ppm.first().ok_or("missing installation")?;
            if tables.assets.first().map(|r| r.key) != Some(condition.key) {
                return Err("condition does not address the selected asset".to_owned());
            }
            Ok(Arm {
                setup: self.setup,
                owner: &self.owner,
                world,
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
        let scorer = self.scorer();
        let [a, b] = &self.worlds;
        let left = self.owner.open(&scorer, &a.sealed).map_err(detail)?;
        let right = self.owner.open(&scorer, &b.sealed).map_err(detail)?;
        let mut generated = true;
        let mut projections = 0;
        for (key, w) in [(&left, a), (&right, b)] {
            let tables = key.generated.ok_or("missing answer key")?;
            generated &= tables.network.lineage
                == (TopologyLineage::Generated {
                    grammar: w.report.lineage.grammar,
                    parameters: w.report.lineage.parameters,
                });
            projections += usize::from(key.topology.inherited.is_some());
            if key.topology.graph != tables.network.graph.digest()
                || w.report.world_commitment != w.sealed.commitment().digest()
            {
                return Err("generation report and sealed graph disagree".into());
            }
        }
        let roots = [&a.report.table_digests, &b.report.table_digests];
        let changed: Vec<_> = roots[0]
            .iter()
            .filter_map(|(&name, value)| (roots[1].get(name) != Some(value)).then_some(name))
            .collect();
        let a_rows = &left.generated.ok_or("missing left arm")?.condition_ppm;
        let b_rows = &right.generated.ok_or("missing right arm")?.condition_ppm;
        if a_rows
            .iter()
            .map(|r| r.key)
            .ne(b_rows.iter().map(|r| r.key))
            || roots[0].keys().ne(roots[1].keys())
            || changed != ["hidden_condition"]
            || left.roots.namespace != right.roots.namespace
            || left.roots.observations != right.roots.observations
            || left.roots.truth == right.roots.truth
            || a.report.world_commitment == b.report.world_commitment
        {
            return Err(format!(
                "pair differs outside one hidden condition: {changed:?}"
            ));
        }
        let hidden_differences = a_rows
            .iter()
            .zip(b_rows)
            .filter(|(x, y)| x.value != y.value)
            .count();
        if hidden_differences != 1 || a_rows.first() == b_rows.first() {
            return Err("pair must change exactly the inspected installation".into());
        }
        Ok(Draw {
            worlds: [a.report.world_commitment, b.report.world_commitment],
            hidden_differences,
            generated,
            projections,
            unchanged_tables: roots[0].len() - changed.len(),
        })
    }

    /// Reuse the graph from the scorer, then substitute a recorded NARN
    /// edge (na001-lines-data FRAARCID 300000) under a synthetic link ID.
    /// This is negative evidence only. Both endpoint orders are exercised.
    pub fn screen_renamed(&self, reverse: bool) -> Check<Option<BlindedExclusion>> {
        let scorer = self.scorer();
        let key = self
            .owner
            .open(&scorer, &self.worlds[0].sealed)
            .map_err(detail)?;
        let mut network = key.generated.ok_or("missing input graph")?.network.clone();
        generated::check_blinded_topology(&network).map_err(detail)?;
        let (a, b) = (AnchorId::new(348_741), AnchorId::new(348_746));
        let (from, to) = if reverse { (b, a) } else { (a, b) };
        let selected = network.links.first_mut().ok_or("missing generated link")?;
        selected.from = from;
        selected.to = to;
        let id = selected.id;
        network.links.truncate(1);
        network.graph = Graph::new(
            network.graph.level(),
            vec![a, b],
            vec![(id, from, to)],
            network
                .graph
                .spans()
                .iter()
                .filter(|s| s.link().link == id)
                .copied()
                .collect(),
        )
        .map_err(detail)?;
        Ok(generated::check_blinded_topology(&network).err())
    }
}
