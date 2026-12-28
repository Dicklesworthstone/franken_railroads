//! Supply exactly the facts and named grants the kernel would provide.
//! The yard, including its inspection clock and commits, is the real leaf.
use frr_core::{
    key::EntityKindRegistry,
    service::{PlanId, ServiceDate, ServiceSymbol},
};
use frr_yard::*;
use std::collections::{BTreeMap, BTreeSet};

pub const MIN: i64 = 60_000;

pub fn key(kind: u8, n: u64) -> EntityKey {
    let kinds = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(kinds.kind(kind).unwrap(), n).unwrap()
}
pub fn car(n: u64) -> EntityKey {
    key(3, n)
}
pub fn track(n: u32) -> TrackId {
    TrackId::new_checked(n)
}
pub fn lead(n: u32) -> LeadId {
    LeadId::new_checked(n)
}
pub fn block() -> BlockId {
    BlockId::new_checked(12)
}
pub fn run(n: u32) -> ServiceRun {
    ServiceRun {
        plan: PlanId::new(1),
        version: 1,
        service: ServiceSymbol::new(n),
        date: ServiceDate::new(14),
        section: 0,
    }
}
pub fn at(ms: i64) -> EventKey {
    EventKey {
        t: Tick::new(ms),
        round: 0,
        phase: Phase::Yard,
        target: key(1, 7),
        origin: key(1, 1),
        oseq: 1,
    }
}

pub fn next(out: &YardOutputs) -> (EventKey, YardEvent) {
    let [(t, phase, target, event)] = out.schedule.as_slice() else {
        panic!("expected one follow-up, got {:?}", out.schedule);
    };
    assert_eq!(*phase, Phase::Yard);
    (
        EventKey {
            target: *target,
            ..at(t.get())
        },
        event.clone(),
    )
}

#[derive(Default, Clone)]
pub struct Inputs {
    cars: BTreeMap<EntityKey, CarFacts>,
    consists: BTreeMap<ServiceRun, ConsistRevision>,
    pub grants: BTreeMap<(EntityKey, TrackId), GrantId>,
}

impl YardInputs for Inputs {
    fn car(&self, k: EntityKey) -> Option<CarFacts> {
        self.cars.get(&k).cloned()
    }
    fn train_consist(&self, run: ServiceRun) -> Option<ConsistRevision> {
        self.consists.get(&run).copied()
    }
    fn receiving_grant(&self, train: EntityKey, track: TrackId) -> Option<GrantId> {
        self.grants.get(&(train, track)).copied()
    }
}

#[derive(Clone)]
pub struct Desk {
    pub state: YardState,
    pub inputs: Inputs,
    pub inventory: Vec<(i64, i64)>,
}

impl Desk {
    pub fn new(spec: YardSpec) -> Self {
        Self {
            state: YardState::new(spec, 1, 42, 0).unwrap(),
            inputs: Inputs::default(),
            inventory: Vec::new(),
        }
    }
    pub fn approach(&mut self, n: u32, cars: &[(u64, u64)]) -> EntityKey {
        let train = key(2, u64::from(n));
        let mut order = Vec::new();
        let mut bytes = Vec::new();
        for &(id, length_mm) in cars {
            let k = car(id);
            assert!(
                self.inputs
                    .cars
                    .insert(
                        k,
                        CarFacts {
                            length_mm,
                            gross_kg: 100_000,
                            block: Some(block()),
                            mechanical: MechanicalDisposition::InService,
                            customs: None
                        }
                    )
                    .is_none()
            );
            bytes.extend_from_slice(&k.to_bytes());
            order.push(k);
        }
        let consist = ConsistRevision {
            train,
            rev: 1,
            digest: Blake3::hash(&bytes),
        };
        assert!(self.inputs.consists.insert(run(n), consist).is_none());
        self.state
            .offer(Inbound {
                run: run(n),
                consist,
                cars: order,
            })
            .unwrap();
        train
    }
    pub fn reserve(&mut self, train: EntityKey, dest: TrackId, id: u64) {
        let slot = self
            .state
            .tracks
            .iter_mut()
            .find(|t| t.track == dest)
            .unwrap();
        let grant = GrantId::new_checked(id);
        assert!(slot.reserved_by.replace(grant).is_none());
        assert!(self.inputs.grants.insert((train, dest), grant).is_none());
    }
    pub fn slot(&self, id: TrackId) -> &TrackState {
        self.state.tracks.iter().find(|t| t.track == id).unwrap()
    }
    pub fn audit(&self) {
        let mut seen = BTreeSet::new();
        for spec in self.state.layout().tracks() {
            let slot = self.slot(spec.id);
            let mut total = 0u64;
            for id in &slot.cars {
                assert!(seen.insert(*id), "two placements of {id:?}");
                total = total
                    .checked_add(self.inputs.car(*id).unwrap().length_mm)
                    .unwrap();
            }
            assert_eq!(total, slot.used_mm, "occupancy drift on {:?}", spec.id);
            assert!(total <= spec.clear_mm, "overfull {:?}", spec.id);
        }
    }
    // A car under pull is between tracks but still in the yard. Observe
    // the live visit map after each commit, independently of exit records.
    pub fn count(&mut self, when: EventKey) {
        let count = self
            .inputs
            .cars
            .keys()
            .filter(|c| self.state.dwell(**c).is_some())
            .count();
        self.inventory
            .push((when.t.get(), i64::try_from(count).unwrap()));
        self.audit();
    }
    pub fn fire(&mut self, when: EventKey, event: YardEvent) -> YardOutputs {
        let (state, out) = transition(&self.state, &self.inputs, when, &event)
            .unwrap_or_else(|fault| panic!("{when:?} {event:?}: {fault:?}"));
        self.state = state;
        self.count(when);
        out
    }
    pub fn advance(&mut self, out: &YardOutputs) -> YardOutputs {
        let (k, e) = next(out);
        self.fire(k, e)
    }
    pub fn receive(&mut self, train: EntityKey, dest: TrackId, ms: i64, grant: u64) -> YardOutputs {
        self.reserve(train, dest, grant);
        let offer = self.fire(at(ms), YardEvent::InboundOffered { train });
        assert_eq!(
            next(&offer).1,
            YardEvent::ReceivingAssigned { train, track: dest }
        );
        let receipt = self.advance(&offer);
        assert!(receipt.obs.contains(&YardObs::Received {
            train,
            track: dest,
            grant: GrantId::new_checked(grant)
        }));
        assert_eq!(self.slot(dest).reserved_by, None);
        receipt
    }

    pub fn assignments(&mut self, assign: Vec<BlockTrackAssignment>) {
        self.state
            .install_plan(BlockToTrackPlan {
                version: self.state.plan.version,
                assign,
                overflow: OverflowRule::MultiStage,
                formulation: TrackFormulation::Dated,
            })
            .unwrap();
    }
    pub fn sort(&mut self, train: EntityKey, start: i64) -> YardOutputs {
        let order = SortOrder {
            train,
            cut: CutId(key(5, 88)),
            lead: lead(1),
            from: TrackEnd::A,
            overflow: self
                .state
                .layout()
                .staging
                .first()
                .map(|s| (s.id, TrackEnd::A)),
            observe: vec![],
        };
        let event = self.state.plan_sort(order).unwrap();
        self.fire(at(start), event)
    }
}

pub fn assignment(dest: u32, start: i64, end: i64) -> BlockTrackAssignment {
    BlockTrackAssignment::new(
        block(),
        track(dest),
        Tick::new(start),
        Tick::new(end),
        AssignmentPurpose::Classify,
        TrackEnd::A,
        lead(1),
        None,
    )
    .unwrap()
}

pub fn book(n: u32, cutoff: i64, departure: i64) -> Opportunity {
    Opportunity {
        boarding: Boarding {
            outbound: run(n),
            stop: 1,
            block: block(),
        },
        cutoff: Tick::new(cutoff),
        departure: Tick::new(departure),
        standard: Blake3::hash(b"BD-0101 synthetic connection"),
    }
}

impl Desk {
    pub fn pull_order(
        &mut self,
        cars: Vec<EntityKey>,
        to: u32,
        end: TrackEnd,
        train: u32,
    ) -> PullOrder {
        let from = self.state.layout().bowl[0].id;
        let to = track(to);
        let cut = CutId(key(5, cars[0].serial()));
        let expected_order = self.state.name_cut(cut, cars).unwrap();
        let grant = GrantId::new_checked(u64::from(to.get()) + 100);
        let dest = self
            .state
            .tracks
            .iter_mut()
            .find(|t| t.track == to)
            .unwrap();
        assert!(dest.reserved_by.replace(grant).is_none());
        PullOrder {
            from: [CutAccess {
                track: from,
                end,
                cut,
                expected_order,
            }]
            .into_iter()
            .collect(),
            to,
            enter: TrackEnd::A,
            lead: lead(if end == TrackEnd::B { 2 } else { 1 }),
            grant,
            outbound: run(train),
            stop: 1,
            securement: Vec::new(),
            wait_cause: WaitCause::AwaitingCrew,
        }
    }
    pub fn pull(&mut self, order: PullOrder, start: i64) -> i64 {
        let t = at(start);
        let event = self.state.plan_pull(&self.inputs, t, order).unwrap();
        let moving = self.fire(t, event);
        let end = next(&moving).0.t.get();
        assert!(self.advance(&moving).schedule.is_empty());
        end
    }

    /// Test the actual assembled order, discharge its obligation, move the
    /// consist and return only visits published by the committed departure.
    pub fn depart(&mut self, number: u32, dest: u32, begin: i64) -> Vec<CompletedVisit> {
        use frr_core::service::EvidenceId;
        let outbound = run(number);
        let sorted = self.slot(track(dest)).cars.clone();
        let tested = ConsistRevision {
            train: key(2, u64::from(number)),
            rev: 1,
            digest: cut_order(&sorted),
        };
        self.inputs.consists.insert(outbound, tested);
        let test = BrakeTestId(u64::from(number));
        let (state, out) = self
            .state
            .start_air_test(&self.inputs, at(begin), outbound, test)
            .unwrap();
        self.state = state;
        self.count(at(begin));
        let (when, event) = next(&out);
        let YardEvent::AirTestDone { done, .. } = event else {
            panic!("missing test completion")
        };
        let rule = BrakeTestRuleRef::new_checked(Blake3::hash(b"synthetic air test"));
        let role = QualifiedRoleRef::new_checked(Blake3::hash(b"synthetic tester"));
        self.state
            .supply_test(
                done,
                BrakeTestRecord {
                    id: test,
                    kind: BrakeTestKind::Rule(rule),
                    scope: TestedScope::WholeConsist,
                    result: TestResult::Pass,
                    role,
                    location: self.state.spec,
                    key: when,
                    evidence: EvidenceRef {
                        id: EvidenceId::new(1),
                        version: 1,
                    },
                    tested,
                },
            )
            .unwrap();
        self.fire(when, event);
        let obligation = ObligationRef::new_checked(Blake3::hash(b"entire departing cut"));
        let requirements = vec![BrakeRequirement {
            obligation,
            scope: TestedScope::WholeConsist,
            test: rule,
            role,
            carryover: None,
            exception: None,
        }];
        let id = BrakeReadinessId(u64::from(number));
        let ready = at(when.t.get() + 1);
        let release = BrakeReadiness {
            id,
            consist: tested,
            at: ready,
            obligations: [(obligation, Discharge::ByTest(test))]
                .into_iter()
                .collect(),
        };
        let action = self
            .state
            .plan_readiness(&self.inputs, outbound, requirements, release)
            .unwrap();
        self.fire(ready, action);
        let (state, out, visits) = self
            .state
            .departed(&self.inputs, at(ready.t.get() + 1), outbound, id)
            .unwrap();
        self.state = state;
        self.count(at(ready.t.get() + 1));
        assert!(self.slot(track(dest)).cars.is_empty());
        assert_eq!(out.cars.len(), sorted.len());
        assert_eq!(visits.len(), sorted.len());
        for c in sorted {
            assert!(out.cars.contains(&(c, CarMove::ToTrain(tested.train))));
            assert!(visits.iter().any(|v| v.dwell.car == c));
        }
        visits
    }
}
