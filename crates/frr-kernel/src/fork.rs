//! Intervention placement for a trusted adapter already holding the private
//! scheduler. The world layer owns truth/belief access and branch lineage.

use crate::frontier::{Frontier, OriginCounter};
use crate::scheduler::{Payload, Request, Scheduler};
use crate::{EntityKey, KernelFault, Phase, Tick};
use frr_core::key::EntityKindRegistry;

/// Registered pseudo-entity kind and §15.5 EventKind::Intervention index.
pub(crate) const INTERVENTION_ORIGIN: u8 = 4;
const INTERVENTION_EVENT: u8 = 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InjectAt {
    NextRound,
    AtTick(Tick),
}

/// A manifest selects a body and time. Only the scheduler assigns the key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Intervention<B> {
    pub id: u64,
    pub at: InjectAt,
    pub body: B,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ForkRefusal {
    InjectionBeforeFrontier {
        intervention: u64,
        requested: Tick,
        frontier: Frontier,
    },
    DuplicateIntervention {
        intervention: u64,
    },
    IllTypedIntervention {
        intervention: u64,
    },
    Kernel(KernelFault),
}

impl ForkRefusal {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InjectionBeforeFrontier { .. } => Some(610),
            Self::DuplicateIntervention { .. } | Self::IllTypedIntervention { .. } => Some(604),
            Self::Kernel(fault) => fault.refusal_code(),
        }
    }
}

impl<P: Payload> Scheduler<P> {
    /// Fork an admitted private cut. The domain adapter checks each body against
    /// its parameter and entity types, returning the target (None for world-level
    /// changes) and canonical intervention payload. Entity targets must have a
    /// record in the cut. Validate every manifest before cloning any branch.
    pub fn fork_interventions<B>(
        &self,
        manifests: Vec<Vec<Intervention<B>>>,
        admit: impl Fn(u64, B) -> Option<(Option<EntityKey>, P)>,
    ) -> Result<Vec<Self>, ForkRefusal> {
        if manifests.is_empty() {
            return Ok(Vec::new());
        }
        let registry = EntityKindRegistry::built_in()
            .map_err(|_| ForkRefusal::Kernel(KernelFault::InvalidInput("entity kind registry")))?;
        let kind = registry.kind(INTERVENTION_ORIGIN).map_err(|_| {
            ForkRefusal::Kernel(KernelFault::InvalidInput("intervention entity kind"))
        })?;
        // Each allocated pseudo-origin stays in this lineage's ordered counter
        // map, including control branches whose origin emitted no events.
        let largest = EntityKey::new_checked(kind, EntityKey::MAX_SERIAL)
            .expect("registered kind and bounded serial");
        // Older checkpoints and ordinary scheduler inputs may reference a
        // pseudo-entity only as an event target. Its missing origin counter
        // means it has emitted no children, not that its serial is available.
        let targets = self
            .queue
            .targets()
            .chain(self.frontier.last().map(|key| key.target))
            .chain(
                self.observations
                    .iter()
                    .chain(&self.usage)
                    .map(|output| output.source.target),
            );
        let serial = [
            self.origins
                .range(..=largest)
                .next_back()
                .map(|(key, _)| key),
            self.records
                .range(..=largest)
                .next_back()
                .map(|(key, _)| key),
        ]
        .into_iter()
        .flatten()
        .copied()
        .chain(targets)
        .filter(|key| key.kind() == kind)
        .map(|key| key.serial() + 1)
        .max()
        .unwrap_or(0);
        let origin = EntityKey::new_checked(kind, serial).map_err(|_| {
            ForkRefusal::Kernel(KernelFault::InvalidInput(
                "intervention origin space exhausted",
            ))
        })?;
        let last = self.frontier.last();
        let mut prepared = Vec::with_capacity(manifests.len());
        for mut manifest in manifests {
            manifest.sort_unstable_by_key(|row| row.id);
            let mut requests = Vec::with_capacity(manifest.len());
            let mut previous = None;
            for row in manifest {
                if previous == Some(row.id) {
                    return Err(ForkRefusal::DuplicateIntervention {
                        intervention: row.id,
                    });
                }
                previous = Some(row.id);
                let at = match row.at {
                    InjectAt::AtTick(tick) if last.is_some_and(|key| tick <= key.t) => {
                        return Err(ForkRefusal::InjectionBeforeFrontier {
                            intervention: row.id,
                            requested: tick,
                            frontier: self.frontier,
                        });
                    }
                    InjectAt::AtTick(tick) => tick,
                    InjectAt::NextRound => {
                        let key = last.ok_or(ForkRefusal::Kernel(KernelFault::InvalidInput(
                            "next-round intervention requires a committed frontier",
                        )))?;
                        if key.round >= self.config.limits().r_max {
                            return Err(ForkRefusal::Kernel(KernelFault::ZeroTimeCycle {
                                tick: key.t,
                            }));
                        }
                        key.t
                    }
                };
                let invalid = ForkRefusal::IllTypedIntervention {
                    intervention: row.id,
                };
                let (target, payload) = admit(row.id, row.body).ok_or_else(|| invalid.clone())?;
                if payload.kind() != INTERVENTION_EVENT
                    || target.is_some_and(|entity| !self.records.contains_key(&entity))
                {
                    return Err(invalid);
                }
                requests.push(Request {
                    at,
                    phase: Phase::Exogenous,
                    target: target.unwrap_or(origin),
                    payload,
                });
            }
            prepared.push(requests);
        }

        let mut branches = Vec::with_capacity(prepared.len());
        for requests in prepared {
            let mut branch = self.clone();
            branch.origins.insert(origin, OriginCounter::new(origin));
            branch
                .enqueue(self.frontier, origin, requests)
                .map_err(ForkRefusal::Kernel)?;
            branches.push(branch);
        }
        Ok(branches)
    }
}
