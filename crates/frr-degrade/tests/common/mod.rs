use frr_core::key::{EntityKey, EntityKindRegistry, Phase};
use frr_degrade::*;

pub fn hash(k: u64) -> ContentHash {
    ContentHash::hash(&k.to_be_bytes())
}

pub fn event(ms: i64, order: u64) -> EventKey {
    let kind = EntityKindRegistry::built_in().unwrap().kind(2).unwrap();
    let train = EntityKey::new_checked(kind, 333).unwrap();
    EventKey {
        t: Tick::new(ms),
        round: 0,
        phase: Phase::Movement,
        target: train,
        origin: train,
        oseq: order,
    }
}

pub fn installation(k: u64) -> InstallationId {
    InstallationId::new_checked(k)
}

pub fn asset(k: u64) -> AssetId {
    AssetId::new_checked(k)
}

pub fn query(prior: &CompiledPrior, timing: Timing) -> CardQuery {
    let kind = prior.kind();
    assert_eq!(prior.card.object, AssetSelector::Kind(kind));
    CardQuery {
        version: prior.card.version,
        asset: asset(1),
        kind,
        installation: installation(1),
        world: 42,
        scope: WorkScopeRef::new_checked(hash(3)),
        regime: Regime::Reference,
        history: History::Original,
        timing,
        drivers: prior.card.drivers.iter().map(|axis| (*axis, 0)).collect(),
    }
}

pub struct Inspection {
    pub target: InstallationId,
    pub effect: Effect,
    pub at: EventKey,
}

impl InterventionView for Inspection {
    fn work(&self) -> CompletedWorkId {
        CompletedWorkId::new_checked(20)
    }
    fn asset(&self) -> AssetId {
        asset(1)
    }
    fn installation(&self) -> Option<InstallationId> {
        Some(self.target)
    }
    fn category(&self) -> MowCategory {
        match self.effect {
            Effect::Inspect => MowCategory::Inspection,
            Effect::Grind100Um | Effect::Repair => MowCategory::Rail,
            Effect::Tamp => MowCategory::Surfacing,
        }
    }
    fn effect(&self) -> InterventionEffectRef {
        self.effect.reference(WorkScopeRef::new_checked(hash(3)))
    }
    fn at(&self) -> EventKey {
        self.at
    }
}
