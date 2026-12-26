#![cfg(test)]
use super::*;
use frr_core::key::EntityKindRegistry;
use frr_core::service::{PlanId, ServiceDate, ServiceSymbol};
use std::collections::BTreeMap;

fn entity(kind: u8, n: u64) -> EntityKey {
    let kind = EntityKindRegistry::built_in().unwrap().kind(kind).unwrap();
    EntityKey::new_checked(kind, n).unwrap()
}
pub fn car(n: u64) -> EntityKey {
    entity(3, n)
}
pub fn train(n: u64) -> EntityKey {
    entity(2, n)
}
pub fn track(n: u32) -> TrackId {
    TrackId::new_checked(n)
}
pub fn grant(n: u64) -> GrantId {
    GrantId::new_checked(n)
}
pub fn plan() -> BlockToTrackPlanRef {
    BlockToTrackPlanRef { id: 12, version: 3 }
}
pub fn at(t: i64) -> EventKey {
    EventKey {
        t: Tick::new(t),
        round: 0,
        phase: Phase::Yard,
        target: entity(1, 7),
        origin: entity(1, 1),
        oseq: 1,
    }
}
pub fn flat() -> YardSpec {
    FixtureYard::flat(YardId::new(1), plan()).unwrap().spec
}
pub fn hump() -> YardSpec {
    FixtureYard::hump(YardId::new(2), plan()).unwrap().spec
}
pub fn state(layout: YardSpec) -> YardState {
    YardState::new(layout, 9, 0x1234_5678_90ab_cdef, 0).unwrap()
}

#[derive(Clone, Default)]
pub struct Inputs {
    pub cars: BTreeMap<EntityKey, CarFacts>,
    pub runs: BTreeMap<ServiceRun, ConsistRevision>,
    pub grants: BTreeMap<(EntityKey, TrackId), GrantId>,
    pub plans: BTreeMap<JobId, LocalWorkPlanRef>,
}
impl YardInputs for Inputs {
    fn car(&self, k: EntityKey) -> Option<CarFacts> {
        self.cars.get(&k).cloned()
    }
    fn train_consist(&self, run: ServiceRun) -> Option<ConsistRevision> {
        self.runs.get(&run).copied()
    }
    fn receiving_grant(&self, train: EntityKey, track: TrackId) -> Option<GrantId> {
        self.grants.get(&(train, track)).copied()
    }
    fn checked_local_plan(&self, job: JobId) -> Option<LocalWorkPlanRef> {
        self.plans.get(&job).copied()
    }
}

impl Inputs {
    pub fn add(&mut self, state: &mut YardState, n: u32, rows: &[(u64, u64)]) -> EntityKey {
        let train = train(u64::from(n));
        let run = ServiceRun {
            plan: PlanId::new(1),
            version: 3,
            service: ServiceSymbol::new(n),
            date: ServiceDate::new(14),
            section: 0,
        };
        let mut order = Vec::new();
        let mut bytes = Vec::new();
        for &(id, length_mm) in rows {
            let key = car(id);
            order.push(key);
            bytes.extend_from_slice(&key.to_bytes());
            self.cars.insert(
                key,
                CarFacts {
                    length_mm,
                    gross_kg: 100_000,
                    block: Some(BlockId::new_checked(12)),
                    mechanical: MechanicalDisposition::InService,
                    customs: None,
                },
            );
        }
        let consist = ConsistRevision {
            train,
            rev: 7,
            digest: Blake3::hash(&bytes),
        };
        self.runs.insert(run, consist);
        state
            .offer(Inbound {
                run,
                consist,
                cars: order,
            })
            .unwrap();
        train
    }

    pub fn reserve(
        &mut self,
        state: &mut YardState,
        train: EntityKey,
        track: TrackId,
        id: u64,
    ) -> YardEvent {
        let dest = state.tracks.iter_mut().find(|t| t.track == track).unwrap();
        dest.reserved_by = Some(grant(id));
        self.grants.insert((train, track), grant(id));
        YardEvent::ReceivingAssigned { train, track }
    }
}

pub fn completion(out: &YardOutputs) -> (EventKey, YardEvent) {
    let [(t, phase, target, ev)] = out.schedule.as_slice() else {
        panic!("expected a single completion, got {:?}", out.schedule)
    };
    assert_eq!(*phase, Phase::Yard);
    assert!(matches!(ev, YardEvent::InspectDone { .. }));
    let mut key = at(t.get());
    key.target = *target;
    (key, ev.clone())
}

#[path = "operations.rs"]
pub mod operations;
